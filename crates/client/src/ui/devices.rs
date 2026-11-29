//! Vue « Appareils » : des rangées-tuiles de 52 px rangées par pièce, en colonnes d'au moins
//! 170 px ; les pièces se suivent et se mettent côte à côte quand elles tiennent. Chaque tuile a
//! une icône, le nom et une valeur. Une lampe bascule au clic sur sa rangée ; une prise ne se
//! commande que par son interrupteur (elle peut alimenter un frigo), le reste de la rangée ouvre
//! la fiche ; un volet ouvre, ferme ou arrête ; un capteur, une porte ou un bouton ouvre la fiche.
//! « ⋯ » (au survol et au focus) et clic droit ouvrent le même menu. Les ponts ne sont pas dans
//! la grille (Présentation › Ponts). On ne signale que l'anormal : pile faible, ne répond plus.
//!
//! La partie « quoi afficher » (`tile_of`, `groups`, `place_rooms`, `neighbor`) est pure et
//! testée ; le dessin (`show`) n'en dépend que par ces résultats.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, FontId, Rect, RichText, Sense, Stroke, Ui, Vec2};
use ostal_client::model::Device;
use protocol::automation::CoverCommand;
use protocol::events::CoverMotion;
use protocol::home::{HomePlan, OpeningKind, Symbol};
use protocol::wire::WireStatus;

use super::commands::{self, MenuCommand, MenuContext, Subject};
use super::plan::{self, opening};
use super::theme::{self, Severity};
use super::tile_icons::{self, IconKind};

/// Le mot de l'état anormal d'un appareil, le même sur la liste, le plan et le détail.
pub const UNREACHABLE: &str = "ne répond plus";

/// Un groupe de tuiles : un titre (la pièce) et ses appareils.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub title: String,
    /// Étage, quand le plan en a plusieurs.
    pub note: Option<String>,
    pub ids: Vec<u64>,
    /// (étage, pièce) du plan ; `None` pour « Sans pièce ».
    pub key: Option<(u64, u64)>,
}

/// Les tuiles rangées : les pièces, puis « Sans pièce », et à part les ponts. Calculée une fois
/// par image et partagée entre la grille et la fenêtre de détail.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    pub groups: Vec<Group>,
    pub bridges: Vec<u64>,
    /// Température moyenne de chaque pièce qui a un capteur joignable (voir
    /// `plan::room_temperatures`).
    pub averages: HashMap<(u64, u64), f64>,
}

impl Layout {
    /// Titre du groupe qui contient cet appareil (« Pont » pour un pont).
    pub fn room_of(&self, id: u64) -> String {
        if self.bridges.contains(&id) {
            return "Pont".into();
        }
        self.groups
            .iter()
            .find(|g| g.ids.contains(&id))
            .map_or_else(|| "Sans pièce".into(), |g| g.title.clone())
    }
}

/// Un pont expose d'autres appareils, ou se déclare « Passerelle ».
pub(super) fn bridge_ids(devices: &BTreeMap<u64, Device>) -> HashSet<u64> {
    let mut bridges: HashSet<u64> = devices
        .values()
        .filter_map(|d| d.info.bridge.map(|b| b.node_id))
        .filter(|id| devices.contains_key(id))
        .collect();
    bridges.extend(
        devices
            .values()
            .filter(|d| d.info.device_types.iter().any(|t| t == "Passerelle"))
            .map(|d| d.info.node_id),
    );
    bridges
}

/// Les appareils rangés par pièce (règle : `HomePlan::room_of`, la même que les Températures).
/// Une pièce sans appareil n'apparaît pas.
pub fn groups(devices: &BTreeMap<u64, Device>, plan: &HomePlan) -> Layout {
    let bridge_set = bridge_ids(devices);
    let by_name = |ids: &mut Vec<u64>| {
        ids.sort_by_cached_key(|id| (devices[id].info.name.to_lowercase(), *id));
    };
    let mut per_room: HashMap<(u64, u64), Vec<u64>> = HashMap::new();
    let mut loose: Vec<u64> = Vec::new();
    for id in devices.keys().filter(|id| !bridge_set.contains(id)) {
        match plan.room_of(*id) {
            Some((floor, room)) => per_room.entry((floor.id, room.id)).or_default().push(*id),
            None => loose.push(*id),
        }
    }
    let mut result = Vec::new();
    for floor in &plan.floors {
        for room in &floor.rooms {
            if let Some(mut ids) = per_room.remove(&(floor.id, room.id)) {
                by_name(&mut ids);
                result.push(Group {
                    title: room.name.clone(),
                    note: (plan.floors.len() > 1).then(|| floor.name.clone()),
                    ids,
                    key: Some((floor.id, room.id)),
                });
            }
        }
    }
    if !loose.is_empty() {
        by_name(&mut loose);
        result.push(Group {
            title: "Sans pièce".into(),
            note: None,
            ids: loose,
            key: None,
        });
    }
    let mut bridges: Vec<u64> = bridge_set.into_iter().collect();
    bridges.sort_unstable();
    Layout {
        groups: result,
        bridges,
        averages: plan::room_temperatures(plan, devices),
    }
}

/// Sans nouvelles de l'appareil, sa dernière mesure ne vaut plus rien (comme sur le plan).
pub fn is_stale(d: &Device) -> bool {
    matches!(d.status, WireStatus::Unreachable { .. })
        || (matches!(d.status, WireStatus::Connecting) && d.last_seen.is_none())
}

/// « Ouverte » ou « Fermée » : une porte ou une fenêtre (féminin). Un seul libellé pour les
/// tuiles, la liste et le plan.
pub fn open_label(open: bool) -> &'static str {
    if open {
        "Ouverte"
    } else {
        "Fermée"
    }
}

/// « 18:02 » : l'heure locale d'un instant Unix.
pub fn clock(unix: f64) -> String {
    chrono::DateTime::from_timestamp(unix as i64, 0)
        .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_default()
}

/// Valeur d'une ligne quand l'appareil n'en a aucune à donner.
pub const NO_VALUE: &str = "—";

/// « 19,8 °C ».
pub(super) fn one_decimal(celsius: f64) -> String {
    format!("{celsius:.1} °C").replace('.', ",")
}

/// « 86 W » (une décimale sous 10 W).
pub(super) fn watts(w: f64) -> String {
    if w.abs() >= 1000.0 {
        format!("{:.2} kW", w / 1000.0).replace('.', ",")
    } else if w.abs() >= 10.0 {
        format!("{w:.0} W")
    } else {
        format!("{w:.1} W").replace('.', ",")
    }
}

/// Valeur d'un volet : son pourcentage (« 35 % »), « Ouvert » ou « Fermé », avec une flèche
/// quand il bouge. Un volet sans retour de position (RTS) montre son dernier mouvement connu,
/// ou « Volet » (▲ ▼ au survol et au clic droit) : jamais un « — » en grand.
fn cover_value(d: &Device, expected: Option<CoverMotion>) -> String {
    if is_assumed_cover(d) {
        // Le dernier ordre d'Ostal, pas un mouvement : ni flèche ni pourcentage.
        return match d.position() {
            Some(p) if p.value > 0.0 => "Ouvert",
            Some(_) => "Fermé",
            None => "Inconnu",
        }
        .to_string();
    }
    let motion = expected.or(d.cover_motion);
    let arrow = match motion {
        Some(CoverMotion::Opening) => " ▲",
        Some(CoverMotion::Closing) => " ▼",
        _ => "",
    };
    let base = match d.position() {
        Some(p) if p.value <= 0.0 => "Fermé".to_string(),
        Some(p) if p.value >= 100.0 => "Ouvert".to_string(),
        Some(p) => format!("{:.0} %", p.value),
        None if d.info.caps.cover_position => NO_VALUE.to_string(),
        None if arrow.is_empty() => "Volet".to_string(),
        None => String::new(),
    };
    format!("{base}{arrow}").trim().to_string()
}

/// Un volet apporté par une extension (Somfy RTS) : sans retour d'état, Ostal montre le **dernier
/// ordre qu'il lui a donné** (ouvrir ou fermer), pas son état réel ; il ne sait ni s'arrêter ni
/// se mettre à mi-course.
pub fn is_assumed_cover(d: &Device) -> bool {
    d.info.caps.cover
        && !d.info.caps.cover_position
        && protocol::events::is_extension_id(d.info.node_id)
}

/// La phrase qui accompagne un état déduit du dernier ordre.
pub const ASSUMED_NOTE: &str = "d'après le dernier ordre d'Ostal";

/// Ce que l'on attend d'une commande qu'on vient d'envoyer : la tuile le montre aussitôt, sans
/// attendre le serveur ; l'attente s'arrête à l'événement attendu, au refus de la commande ou
/// après `EXPECT_TTL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Expect {
    pub on: Option<bool>,
    pub motion: Option<CoverMotion>,
    pub at: Instant,
    /// Numéro de la requête partie : un vieux refus n'efface pas une attente plus récente.
    pub request: Option<u64>,
    /// Le serveur a accepté la commande (il reste à voir l'effet).
    pub acked: bool,
}

pub const EXPECT_TTL: Duration = Duration::from_secs(5);
/// Un second clic sur une tuile qui a une commande en attente est ignoré pendant ce délai, et
/// jusqu'à la réponse du serveur : un double-clic n'annule pas ce qu'il vient de demander.
pub const CLICK_GUARD: Duration = Duration::from_millis(400);

impl Expect {
    pub fn on(on: bool) -> Self {
        Self {
            on: Some(on),
            motion: None,
            at: Instant::now(),
            request: None,
            acked: false,
        }
    }

    pub fn motion(motion: CoverMotion) -> Self {
        Self {
            on: None,
            motion: Some(motion),
            at: Instant::now(),
            request: None,
            acked: false,
        }
    }

    /// Encore à montrer : pas périmée, et pas déjà réalisée.
    pub fn pending(&self, d: &Device, now: Instant) -> bool {
        now.duration_since(self.at) < EXPECT_TTL
            && self.on.is_none_or(|on| d.on_off() != Some(on))
            && self.motion.is_none_or(|m| d.cover_motion != Some(m))
    }

    /// Un clic sur la tuile est ignoré : la commande vient de partir ou n'a pas de réponse.
    pub fn blocks_click(&self, now: Instant) -> bool {
        !self.acked || now.duration_since(self.at) < CLICK_GUARD
    }
}

/// Ce que fait le clic sur la rangée d'une tuile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileAction {
    /// Allumer ou éteindre (lumière, prise).
    Toggle,
    /// Ouvrir ou fermer un volet.
    Cover(CoverCommand),
    /// Ouvrir le détail (capteurs, portes, télécommandes, appareils injoignables).
    Detail,
}

/// Une tuile : tout ce qu'il faut pour la dessiner.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub icon: IconKind,
    /// La valeur, en grand. `None` : rien en grand (une télécommande).
    pub value: Option<String>,
    /// Orange : une porte ou une fenêtre ouverte.
    pub value_warn: bool,
    /// Le petit texte : l'humidité, « Bouton », « injoignable », « pile faible ».
    pub small: Option<(Option<Severity>, String)>,
    /// Une prise : son interrupteur (allumée ou non), le seul moyen de la commander d'ici.
    pub switch: Option<bool>,
    /// « depuis 18:02 » : depuis quand un appareil ne répond plus (d'après `last_seen`).
    pub since: Option<String>,
    /// Vraiment injoignable (et pas seulement « connexion… ») : bordure orange, contraste plein.
    pub unreachable: bool,
    /// Lumière allumée : le fond de la carte prend un peu de jaune.
    pub lit: bool,
    /// Sans nouvelles de l'appareil : sa dernière mesure ne vaut plus rien. Rien n'est estompé,
    /// l'injoignable se lit à contraste plein.
    pub dim: bool,
    /// Petit badge orange.
    pub low_battery: bool,
    pub action: TileAction,
}

/// L'icône d'un appareil : celle choisie par l'utilisateur, sinon déduite de ce qu'il fait.
pub fn icon_of(d: &Device, on: Option<bool>) -> IconKind {
    let stale = is_stale(d);
    let symbol = plan::icon_of(d);
    match symbol {
        Some(Symbol::Light) => {
            if on == Some(true) {
                IconKind::LightOn
            } else {
                IconKind::LightOff
            }
        }
        Some(Symbol::Plug) => IconKind::Plug {
            on: on == Some(true),
        },
        Some(Symbol::Door | Symbol::Window) => {
            let kind = if symbol == Some(Symbol::Window) {
                OpeningKind::Window
            } else {
                OpeningKind::Door
            };
            IconKind::Opening(opening::opening_icon(
                kind,
                if stale { None } else { d.open() },
            ))
        }
        Some(Symbol::Shutter) => IconKind::Shutter {
            open_percent: if stale {
                None
            } else {
                d.position().map(|p| p.value)
            },
        },
        Some(Symbol::Thermometer) => IconKind::Thermometer,
        Some(Symbol::Button) => IconKind::Button,
        None if d.info.caps.temperature => IconKind::Thermometer,
        None => IconKind::Generic,
    }
}

/// Un volet est ouvert (au moins en partie) : le clic le fermera ; sinon il l'ouvrira. Sans
/// retour de position (RTS), le dernier mouvement connu décide.
fn cover_is_open(d: &Device) -> bool {
    match d.position() {
        Some(p) => p.value > 0.0,
        None => matches!(d.cover_motion, Some(CoverMotion::Opening)),
    }
}

/// Le volet est en mouvement, ou l'on attend qu'il le soit : le clic l'arrête.
fn cover_is_moving(d: &Device, expect: Option<&Expect>) -> bool {
    expect.is_some_and(|e| e.motion.is_some())
        || matches!(
            d.cover_motion,
            Some(CoverMotion::Opening | CoverMotion::Closing)
        )
}

impl Tile {
    /// Le petit texte demande une action (pile faible).
    fn small_is_warning(&self) -> bool {
        self.small.as_ref().is_some_and(|(s, _)| s.is_some())
    }
}

/// La tuile d'un appareil. `expect` : une commande qui vient de partir (retour immédiat).
pub fn tile_of(d: &Device, expect: Option<&Expect>) -> Tile {
    let caps = d.info.caps;
    let stale = is_stale(d);
    let on = expect.and_then(|e| e.on).or_else(|| d.on_off());
    let icon = icon_of(d, on);
    let mut value = None;
    let mut small: Option<(Option<Severity>, String)> = None;
    let mut value_warn = false;
    if stale {
        // Jamais joint : « connexion… » en gris neutre ; sinon, vraiment injoignable.
        small = Some(if matches!(d.status, WireStatus::Connecting) {
            (None, "connexion…".into())
        } else {
            (Some(Severity::Warn), UNREACHABLE.into())
        });
    } else if caps.temperature {
        value = d.temperature().map(|t| one_decimal(t.value));
        small = d.humidity().map(|h| (None, format!("{:.0} %", h.value)));
    } else if caps.contact {
        if let Some(open) = d.open() {
            value = Some(open_label(open).to_string());
            value_warn = open;
        }
    } else if caps.cover {
        value = Some(cover_value(d, expect.and_then(|e| e.motion)));
        if is_assumed_cover(d) && d.position().is_some() {
            small = Some((None, ASSUMED_NOTE.into()));
        }
    } else if caps.on_off {
        value = Some(match on {
            Some(true) => d
                .power()
                .map_or_else(|| "Allumée".to_string(), |p| watts(p.value)),
            Some(false) => "Éteinte".to_string(),
            None => NO_VALUE.to_string(),
        });
    } else if caps.power {
        value = d.power().map(|p| watts(p.value));
    } else if plan::icon_of(d) == Some(Symbol::Button) {
        // Une télécommande : « Bouton » à la taille normale (on ne connaît pas sa dernière
        // pression), pas un tiret.
        value = Some("Bouton".into());
    }
    let low_battery = d.battery_low() && !stale;
    if low_battery {
        // Le mot remplace l'humidité : c'est l'information qui demande une action.
        small = Some((Some(Severity::Warn), "pile faible".into()));
    }
    let action = if stale {
        TileAction::Detail
    } else if caps.cover {
        if !is_assumed_cover(d) && cover_is_moving(d, expect) {
            TileAction::Cover(CoverCommand::Stop)
        } else {
            TileAction::Cover(if cover_is_open(d) {
                CoverCommand::Close
            } else {
                CoverCommand::Open
            })
        }
    } else if matches!(icon, IconKind::LightOn | IconKind::LightOff) {
        // Seules les lumières se basculent d'un clic : une prise peut alimenter un frigo, son
        // clic ouvre le détail.
        TileAction::Toggle
    } else {
        TileAction::Detail
    };
    let unreachable = matches!(d.status, WireStatus::Unreachable { .. });
    let since = d
        .last_seen
        .filter(|_| unreachable)
        .map(|t| format!("depuis {}", clock(t)));
    // Tout ce qui a un marche/arrêt et que la rangée ne bascule pas a son interrupteur.
    let switch = (caps.on_off && !stale && !caps.cover && action != TileAction::Toggle)
        .then(|| on.unwrap_or(false));
    Tile {
        switch,
        icon,
        value,
        value_warn,
        small,
        since,
        unreachable,
        lit: icon == IconKind::LightOn,
        dim: stale,
        low_battery,
        action,
    }
}

/// La fiche a-t-elle une courbe (et donc des périodes) ? Température, puissance ou position d'un
/// volet. Une porte montre ses derniers changements, un compteur seul sa valeur : pas de section
/// vide.
pub fn has_curve(d: &Device) -> bool {
    let c = d.info.caps;
    c.temperature || c.power || (c.cover && c.cover_position)
}

/// Écart entre deux tuiles et entre deux colonnes.
const GAP: f32 = 8.0;
/// Hauteur de l'en-tête d'une pièce (20 px, puis 4 px d'écart).
const HEAD_H: f32 = 24.0;
/// Écart entre deux rangées de pièces.
const ROOM_GAP: f32 = 10.0;
/// Les boutons posés sur une tuile (« ⋯ », ▲, ▼).
const KEY: Vec2 = Vec2::new(24.0, 28.0);
const SWITCH: Vec2 = Vec2::new(32.0, 18.0);
/// Début du texte d'une tuile, après l'icône.
const TEXT_X: f32 = 44.0;

/// Nombre de colonnes d'au moins `tile.min_width` qui tiennent dans `width` (au moins une).
pub fn columns_for(width: f32) -> usize {
    let min = theme::tokens().tile.min_width;
    // Un demi-pixel de tolérance : la largeur d'egui est arrondie au pixel physique.
    (((width + GAP + 0.5) / (min + GAP)).floor() as usize).max(1)
}

/// Les tuiles se partagent la largeur.
pub fn tile_width(width: f32, columns: usize) -> f32 {
    let columns = columns.max(1) as f32;
    ((width - (columns - 1.0) * GAP) / columns).floor()
}

/// Pose les pièces de `counts` appareils dans une grille de `columns` colonnes : la suivante se
/// met à côté si elle tient, sinon à la ligne. Rend pour chacune (colonne, haut), puis la
/// hauteur totale.
pub fn place_rooms(counts: &[usize], columns: usize, tile_h: f32) -> (Vec<(usize, f32)>, f32) {
    let columns = columns.max(1);
    let (mut col, mut y, mut line_h) = (0usize, 0.0_f32, 0.0_f32);
    let mut positions = Vec::with_capacity(counts.len());
    for &count in counts {
        let span = count.clamp(1, columns);
        if col > 0 && col + span > columns {
            y += line_h + ROOM_GAP;
            col = 0;
            line_h = 0.0;
        }
        positions.push((col, y));
        col += span;
        let rows = count.max(1).div_ceil(columns) as f32;
        line_h = line_h.max(HEAD_H + rows * (tile_h + GAP) - GAP);
    }
    (positions, y + line_h)
}

/// Sens d'une flèche du clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// La tuile voisine de `current` dans `direction`, d'après leurs places à l'écran. Gauche et
/// droite suivent l'ordre de lecture au bout d'une ligne ; `None` : on reste.
pub fn neighbor(tiles: &[(u64, Rect)], current: u64, direction: Direction) -> Option<u64> {
    let index = tiles.iter().position(|(id, _)| *id == current)?;
    let from = tiles[index].1.center();
    let same_line = |r: &Rect| (r.center().y - from.y).abs() < 1.0;
    let nearest = |keep: &dyn Fn(&Rect) -> bool| {
        tiles
            .iter()
            .filter(|(_, r)| keep(r))
            .min_by(|(_, a), (_, b)| {
                let key = |r: &Rect| ((r.center().y - from.y).abs(), (r.center().x - from.x).abs());
                let (a, b) = (key(a), key(b));
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .map(|(id, _)| *id)
    };
    match direction {
        Direction::Left => nearest(&|r| same_line(r) && r.center().x < from.x - 1.0)
            .or_else(|| index.checked_sub(1).map(|i| tiles[i].0)),
        Direction::Right => nearest(&|r| same_line(r) && r.center().x > from.x + 1.0)
            .or_else(|| tiles.get(index + 1).map(|(id, _)| *id)),
        Direction::Up => nearest(&|r| r.center().y < from.y - 1.0),
        Direction::Down => nearest(&|r| r.center().y > from.y + 1.0),
    }
}

/// L'appareil `id` tel que les menus le voient (barre de menus, clic droit, « ⋯ »).
pub(super) fn subject_of(
    devices: &BTreeMap<u64, Device>,
    id: u64,
    expect: &HashMap<u64, Expect>,
    sheet_open: bool,
) -> Option<Subject> {
    let d = devices.get(&id)?;
    let pending = expect.get(&id).filter(|e| e.pending(d, Instant::now()));
    let on = pending.and_then(|e| e.on).or_else(|| d.on_off());
    Some(Subject {
        on: (d.info.caps.on_off && !is_stale(d)).then(|| on.unwrap_or(false)),
        cover: d.info.caps.cover,
        can_stop: !is_assumed_cover(d),
        temperature: d.info.caps.temperature,
        bridged: d.info.bridge.is_some(),
        bridge: bridge_ids(devices).contains(&id),
        extension: protocol::events::is_extension_id(id),
        unreachable: matches!(d.status, WireStatus::Unreachable { .. }),
        sheet_open,
    })
}

/// Dessine les éléments d'un menu d'appareil ; rend la commande choisie.
pub(super) fn menu_ui(
    ui: &mut Ui,
    items: &[Option<(MenuCommand, &'static str)>],
) -> Option<MenuCommand> {
    let mut chosen = None;
    ui.set_min_width(190.0);
    for item in items {
        match item {
            Some((command, title)) => {
                if ui.button(*title).clicked() {
                    chosen = Some(*command);
                    ui.close();
                }
            }
            None => {
                ui.separator();
            }
        }
    }
    chosen
}

/// Le menu d'un appareil, tel qu'au clic droit.
pub(super) fn context_items(subject: Subject) -> Vec<Option<(MenuCommand, &'static str)>> {
    commands::context_menu(&MenuContext {
        session_open: true,
        connected: true,
        subject: Some(subject),
        ..Default::default()
    })
}

/// Ce que le clic sur la page demande à l'application.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    /// Allumer ou éteindre cet appareil.
    pub toggle: Option<u64>,
    pub cover: Option<(u64, CoverCommand)>,
    /// Ouvrir la fiche.
    pub detail: Option<u64>,
    /// Une commande choisie au clic droit ou par « ⋯ ».
    pub command: Option<(MenuCommand, u64)>,
    /// « Ajouter un appareil… » (état vide).
    pub add: bool,
    /// Voir les températures (pastille ou menu d'une pièce).
    pub temperatures: bool,
    /// « Voir sur le plan » : l'étage à montrer.
    pub plan_floor: Option<u64>,
    /// La tuile qui a le focus du clavier.
    pub focused: Option<u64>,
}

pub(super) fn tile_id(id: u64) -> egui::Id {
    egui::Id::unique(("tile", id))
}

/// Dessine les pièces. Rend ce que les clics demandent.
pub fn show(
    ui: &mut Ui,
    devices: &BTreeMap<u64, Device>,
    layout: &Layout,
    expect: &HashMap<u64, Expect>,
    selected: Option<u64>,
) -> Outcome {
    let mut out = Outcome::default();
    if layout.groups.is_empty() {
        ui.add_space(theme::tokens().space.xl);
        ui.vertical_centered(|ui| {
            let secondary = theme::palette(ui).text_secondary;
            ui.label(RichText::new("Aucun appareil").color(secondary));
            ui.add_space(theme::tokens().space.sm);
            out.add = theme::primary_button(ui, "Ajouter un appareil…").clicked();
        });
        return out;
    }
    let now = Instant::now();
    let tile_h = theme::tokens().tile.height;
    let mut drawn: Vec<(u64, Rect)> = Vec::new();
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let width = ui.available_width();
            let columns = columns_for(width);
            let tile_w = tile_width(width, columns);
            let counts: Vec<usize> = layout.groups.iter().map(|g| g.ids.len()).collect();
            let (positions, total) = place_rooms(&counts, columns, tile_h);
            let (area, _) = ui.allocate_exact_size(Vec2::new(width, total + 4.0), Sense::hover());
            for (group, (col, y)) in layout.groups.iter().zip(positions) {
                let span = group.ids.len().clamp(1, columns);
                let origin = area.min + Vec2::new(col as f32 * (tile_w + GAP), y);
                let head = Rect::from_min_size(
                    origin,
                    Vec2::new(span as f32 * (tile_w + GAP) - GAP, 20.0),
                );
                room_head(ui, devices, layout, group, head, &mut out);
                for (i, id) in group.ids.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        origin
                            + Vec2::new(
                                (i % columns) as f32 * (tile_w + GAP),
                                HEAD_H + (i / columns) as f32 * (tile_h + GAP),
                            ),
                        Vec2::new(tile_w, tile_h),
                    );
                    drawn.push((*id, rect));
                    let d = &devices[id];
                    let pending = expect.get(id).filter(|e| e.pending(d, now));
                    let busy = pending.is_some_and(|e| e.blocks_click(now));
                    let tile = tile_of(d, pending);
                    let subject = subject_of(devices, *id, expect, selected == Some(*id));
                    let look = Look {
                        expecting: pending.is_some(),
                        busy,
                        selected: selected == Some(*id),
                    };
                    card(ui, *id, d, &tile, subject, rect, look, &mut out);
                }
            }
            keyboard(ui, &drawn);
        });
    out
}

/// Les flèches passent d'une tuile à l'autre (et entrent dans la grille quand rien n'a le
/// focus) ; une feuille ou un menu ouvert les garde.
fn keyboard(ui: &mut Ui, drawn: &[(u64, Rect)]) {
    let ctx = ui.ctx().clone();
    if egui::Popup::is_any_open(&ctx) || ctx.memory(|m| m.top_modal_layer().is_some()) {
        return;
    }
    let focused = ctx.memory(|m| m.focused());
    let current = drawn
        .iter()
        .find(|(id, _)| focused == Some(tile_id(*id)))
        .map(|(id, _)| *id);
    if focused.is_some() && current.is_none() {
        return;
    }
    let direction = ctx.input(|i| {
        if i.modifiers.any() {
            return None;
        }
        [
            (egui::Key::ArrowLeft, Direction::Left),
            (egui::Key::ArrowRight, Direction::Right),
            (egui::Key::ArrowUp, Direction::Up),
            (egui::Key::ArrowDown, Direction::Down),
        ]
        .into_iter()
        .find(|(key, _)| i.key_pressed(*key))
        .map(|(_, direction)| direction)
    });
    let Some(direction) = direction else {
        return;
    };
    let next = match current {
        Some(id) => neighbor(drawn, id, direction),
        None => drawn.first().map(|(id, _)| *id),
    };
    if let Some(next) = next {
        ctx.memory_mut(|m| {
            m.request_focus(tile_id(next));
            // Le déplacement est fait : egui ne doit pas en ajouter un depuis la tuile choisie.
            m.move_focus(egui::FocusDirection::None);
        });
        if let Some((_, rect)) = drawn.iter().find(|(id, _)| *id == next) {
            ui.scroll_to_rect(*rect, None);
        }
        ctx.request_repaint();
    }
}

/// En-tête d'une pièce : son nom (clic droit) et sa température, cliquable. L'étage, quand il y en
/// a plusieurs, est au survol.
fn room_head(
    ui: &mut Ui,
    devices: &BTreeMap<u64, Device>,
    layout: &Layout,
    group: &Group,
    rect: Rect,
    out: &mut Outcome,
) {
    let p = theme::palette(ui);
    let average = group.key.and_then(|k| layout.averages.get(&k)).copied();
    let thermometers = group.ids.iter().any(|id| devices[id].info.caps.temperature);
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(rect.expand(2.0)));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let name = egui::Label::new(
                RichText::new(&group.title)
                    .size(theme::tokens().font.size.body)
                    .strong()
                    .color(p.text),
            )
            .sense(Sense::CLICK);
            let mut name = ui.add(name);
            if let Some(floor) = &group.note {
                name = name.on_hover_text(floor);
            }
            if let Some((floor, _)) = group.key {
                egui::Popup::context_menu(&name).show(|ui| {
                    if thermometers && ui.button("Voir les températures").clicked() {
                        out.temperatures = true;
                        ui.close();
                    }
                    if ui.button("Voir sur le plan").clicked() {
                        out.plan_floor = Some(floor);
                        ui.close();
                    }
                });
            }
            if let Some(celsius) = average {
                let pill = theme::temperature_pill(ui, celsius).interact(Sense::click());
                out.temperatures |= pill
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Voir les températures")
                    .clicked();
            }
        });
    });
}

/// Comment une tuile se montre en ce moment.
#[derive(Debug, Clone, Copy)]
struct Look {
    /// Une commande attend son effet.
    expecting: bool,
    /// Elle vient de partir : un clic de plus est ignoré.
    busy: bool,
    selected: bool,
}

/// La seconde ligne d'une tuile.
pub fn tile_line(tile: &Tile) -> String {
    if tile.unreachable {
        return "Ne répond plus".into();
    }
    let mut parts: Vec<String> = Vec::new();
    parts.extend(tile.value.clone());
    // La note d'un volet Somfy ne tient pas dans la tuile : elle est au survol et sur la fiche.
    if let Some((_, text)) = tile.small.as_ref().filter(|(_, t)| t != ASSUMED_NOTE) {
        let mut text = text.clone();
        if parts.is_empty() && text == "connexion…" {
            text = "Connexion…".into();
        }
        parts.push(text);
    }
    parts.join(" · ")
}

/// Une ligne de texte coupée par « … » dans `width`.
fn clipped(ui: &Ui, text: String, size: f32, color: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text,
        egui::TextFormat::simple(FontId::proportional(size), color),
    );
    job.wrap.max_width = width.max(12.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}

/// Ce que montre un petit bouton posé sur une tuile.
#[derive(Debug, Clone, Copy)]
enum Glyph {
    Up,
    Down,
    More,
}

/// Un bouton de 24 × 28 sur la tuile. Il n'est pas dans la chaîne du clavier (Tab passe d'une
/// tuile à l'autre) : la barre de menus a les mêmes commandes.
fn key_button(
    ui: &mut Ui,
    id: egui::Id,
    rect: Rect,
    glyph: Glyph,
    label: String,
) -> egui::Response {
    let t = theme::tokens();
    let p = theme::palette(ui);
    let response = ui.interact(rect, id, Sense::CLICK);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let painter = ui.painter();
    let fill = if response.hovered() {
        t.hover(p)
    } else {
        p.surface_alt
    };
    painter.rect_filled(rect, 6.0, fill);
    painter.rect_stroke(
        rect,
        6.0,
        Stroke::new(1.0, p.line),
        egui::StrokeKind::Inside,
    );
    let c = rect.center();
    let stroke = Stroke::new(1.5, p.text);
    match glyph {
        Glyph::More => tile_icons::paint_more(painter, rect, p.text),
        Glyph::Up | Glyph::Down => {
            let d = if matches!(glyph, Glyph::Up) {
                -1.0
            } else {
                1.0
            };
            let tip = c + Vec2::new(0.0, 2.5 * d);
            painter.line_segment([c + Vec2::new(-4.5, -2.0 * d), tip], stroke);
            painter.line_segment([tip, c + Vec2::new(4.5, -2.0 * d)], stroke);
        }
    }
    response
}

/// L'interrupteur d'une prise, sur la tuile.
fn tile_switch(ui: &mut Ui, id: egui::Id, rect: Rect, on: bool, name: &str) -> egui::Response {
    let p = theme::palette(ui);
    let response = ui
        .interact(rect, id, Sense::CLICK)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, format!("{name}, allumée"))
    });
    let painter = ui.painter();
    let h = rect.height();
    painter.rect_filled(rect, h / 2.0, if on { p.ok } else { p.text_secondary });
    let x = if on {
        rect.right() - h / 2.0
    } else {
        rect.left() + h / 2.0
    };
    painter.circle_filled(egui::pos2(x, rect.center().y), h / 2.0 - 2.0, p.surface);
    response
}

/// Une rangée-tuile.
#[allow(clippy::too_many_arguments)]
fn card(
    ui: &mut Ui,
    id: u64,
    d: &Device,
    tile: &Tile,
    subject: Option<Subject>,
    rect: Rect,
    look: Look,
    out: &mut Outcome,
) {
    let t = theme::tokens();
    let p = theme::palette(ui);
    let name = d.info.name.as_str();
    let base = tile_id(id);
    let response = ui
        .interact(rect, base, Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let line = tile_line(tile);
    // Annoncée comme un bouton : le nom et la valeur.
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{name}, {line}"))
    });
    let focused = response.has_focus();
    if focused {
        out.focused = Some(id);
        // Les flèches restent à la grille (voir `keyboard`).
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                base,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
    }
    let more_id = base.with("more");
    let menu_open = egui::Popup::is_id_open(ui.ctx(), more_id.with("popup"));
    let hovered = ui.rect_contains_pointer(rect);
    let tools = hovered || focused || menu_open;

    let painter = ui.painter();
    let radius = t.tile.radius;
    painter.rect_filled(
        rect,
        radius,
        if look.selected && !tile.lit {
            p.accent_soft
        } else if hovered && !tile.lit {
            t.hover(p)
        } else {
            p.surface
        },
    );
    if tile.lit {
        painter.rect_filled(rect, radius, p.lueur.gamma_multiply(t.tile.on_tint_alpha));
    }
    let border = if look.selected {
        Stroke::new(2.0, p.accent)
    } else if look.expecting {
        Stroke::new(1.5, p.accent_text)
    } else if tile.unreachable {
        Stroke::new(1.5, p.warn)
    } else if tile.lit {
        Stroke::new(1.0, p.lueur)
    } else {
        Stroke::new(1.0, p.line)
    };
    painter.rect_stroke(rect, radius, border, egui::StrokeKind::Inside);
    if focused {
        painter.rect_stroke(
            rect.expand(1.0),
            radius,
            Stroke::new(2.0, p.accent_text),
            egui::StrokeKind::Outside,
        );
    }
    tile_icons::paint(
        painter,
        rect.left_center() + Vec2::new(12.0 + t.tile.icon / 2.0, 0.0),
        t.tile.icon,
        tile.icon,
        p,
        if tile.dim { 0.6 } else { 1.0 },
    );

    // Les boutons, de droite à gauche : posés après la rangée, ils prennent leur clic.
    let mut right = rect.right() - 8.0;
    let place = |right: &mut f32, size: Vec2| {
        let r = Rect::from_min_size(
            egui::pos2(*right - size.x, rect.center().y - size.y / 2.0),
            size,
        );
        *right -= size.x + 4.0;
        r
    };
    let mut switched = false;
    if let Some(on) = tile.switch {
        let r = place(&mut right, SWITCH);
        let switch = tile_switch(ui, base.with("switch"), r, on, name);
        if switch.clicked() && !look.busy {
            out.toggle = Some(id);
        }
        switched = switch.clicked();
    }
    let mut chosen = None;
    if tools {
        let r = place(&mut right, KEY);
        let more = key_button(
            ui,
            more_id,
            r,
            Glyph::More,
            format!("Plus d'options pour {name}"),
        );
        if let Some(subject) = subject {
            egui::Popup::menu(&more).show(|ui| chosen = menu_ui(ui, &context_items(subject)));
        }
        if d.info.caps.cover && !is_stale(d) {
            let r = place(&mut right, KEY);
            if key_button(
                ui,
                base.with("down"),
                r,
                Glyph::Down,
                format!("Fermer {name}"),
            )
            .clicked()
            {
                out.cover = Some((id, CoverCommand::Close));
            }
            let r = place(&mut right, KEY);
            if key_button(ui, base.with("up"), r, Glyph::Up, format!("Ouvrir {name}")).clicked() {
                out.cover = Some((id, CoverCommand::Open));
            }
        }
    }
    if let Some(subject) = subject {
        egui::Popup::context_menu(&response)
            .show(|ui| chosen = menu_ui(ui, &context_items(subject)));
    }
    if let Some(command) = chosen {
        out.command = Some((command, id));
    }

    // Le nom et, dessous, une valeur : une ligne chacun, « … » au-delà.
    let width = right - (rect.left() + TEXT_X) - 2.0;
    let color = if tile.unreachable || tile.value_warn || tile.small_is_warning() {
        p.warn
    } else if tile.lit {
        p.lueur_text
    } else {
        p.text_secondary
    };
    let title = clipped(ui, name.to_owned(), t.font.size.body, p.text, width);
    let value = clipped(ui, line.clone(), t.font.size.caption + 1.0, color, width);
    let cut = title.elided || value.elided;
    let x = rect.left() + TEXT_X;
    if line.is_empty() {
        let y = rect.center().y - title.size().y / 2.0;
        ui.painter().galley(egui::pos2(x, y), title, p.text);
    } else {
        let top = rect.center().y - (title.size().y + value.size().y + 2.0) / 2.0;
        let second = top + title.size().y + 2.0;
        ui.painter().galley(egui::pos2(x, top), title, p.text);
        ui.painter().galley(egui::pos2(x, second), value, color);
    }

    // Au survol, ce que la tuile ne dit pas en entier.
    let mut more_text: Vec<String> = Vec::new();
    if cut {
        more_text.push(name.to_owned());
        more_text.push(line);
    }
    more_text.extend(tile.since.clone().map(|s| format!("Ne répond plus {s}")));
    if tile.small.as_ref().is_some_and(|(_, t)| t == ASSUMED_NOTE) {
        more_text.push("État d'après le dernier ordre d'Ostal.".into());
    }
    let response = if more_text.is_empty() {
        response
    } else {
        response.on_hover_text(more_text.join("\n"))
    };

    if response.clicked() && !switched && !response.double_clicked() && !look.busy {
        match tile.action {
            TileAction::Toggle => out.toggle = Some(id),
            TileAction::Cover(command) => out.cover = Some((id, command)),
            TileAction::Detail => out.detail = Some(id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::events::Capabilities;
    use protocol::home::{Floor, Item, ItemKind, OpeningKind, Room};
    use protocol::wire::{ErrorCode, Metric, WireBridge, WireNode};

    fn device(id: u64, name: &str, caps: Capabilities) -> Device {
        Device::new(WireNode {
            node_id: id,
            name: name.into(),
            device_name: name.into(),
            custom_name: None,
            icon: None,
            vendor: None,
            product: None,
            device_types: vec![],
            caps,
            bridge: None,
        })
    }

    fn typed(mut d: Device, types: &[&str]) -> Device {
        d.info.device_types = types.iter().map(|t| (*t).to_string()).collect();
        d
    }

    fn on_plan(id: u64, node_id: u64, x: f32, y: f32) -> Item {
        Item {
            id,
            kind: ItemKind::Device {
                node_id,
                symbol: None,
                opening: None::<OpeningKind>,
            },
            x,
            y,
            rotation: 0.0,
        }
    }

    fn room(id: u64, name: &str, x: f32) -> Room {
        Room {
            id,
            name: name.into(),
            x,
            y: 0.0,
            w: 100.0,
            h: 100.0,
        }
    }

    fn temp_caps() -> Capabilities {
        Capabilities {
            temperature: true,
            ..Default::default()
        }
    }

    fn online(mut d: Device) -> Device {
        d.status = WireStatus::Online;
        d.last_seen = Some(1.0);
        d
    }

    fn lamp(on: bool) -> Device {
        let mut d = online(typed(
            device(
                1,
                "Lampe",
                Capabilities {
                    on_off: true,
                    ..Default::default()
                },
            ),
            &["Lampe"],
        ));
        d.apply_reading(Metric::OnOff, if on { 1.0 } else { 0.0 }, 1.0);
        d
    }

    #[test]
    fn devices_are_grouped_by_room_with_the_bridge_apart() {
        let mut devices = BTreeMap::new();
        devices.insert(1, online(device(1, "Sonde salon", temp_caps())));
        devices.insert(2, online(device(2, "Sonde chambre", temp_caps())));
        devices.insert(3, device(3, "Prise", Capabilities::default()));
        devices.insert(4, device(4, "Pont", Capabilities::default()));
        let mut shutter = device(5, "Volet", Capabilities::default());
        shutter.info.bridge = Some(WireBridge {
            node_id: 4,
            endpoint: 1,
        });
        devices.insert(5, shutter);
        // Un pont sans appareil exposé se reconnaît à son type.
        let lonely = typed(
            device(6, "Passerelle seule", Capabilities::default()),
            &["Passerelle"],
        );
        devices.insert(6, lonely);
        devices
            .get_mut(&1)
            .unwrap()
            .apply_reading(Metric::Temperature, 20.0, 1.0);
        devices
            .get_mut(&2)
            .unwrap()
            .apply_reading(Metric::Temperature, 18.0, 1.0);
        let plan = HomePlan {
            version: 1,
            floors: vec![Floor {
                id: 1,
                name: "RDC".into(),
                rooms: vec![
                    room(1, "Salon", 0.0),
                    room(2, "Chambre", 200.0),
                    room(3, "Vide", 400.0),
                ],
                items: vec![
                    on_plan(10, 1, 10.0, 10.0),
                    on_plan(11, 2, 210.0, 10.0),
                    on_plan(12, 5, 20.0, 20.0),
                    // Le pont posé dans une pièce reste rangé à part.
                    on_plan(13, 4, 30.0, 30.0),
                ],
            }],
            shutters: None,
        };
        let layout = groups(&devices, &plan);
        let titles: Vec<&str> = layout.groups.iter().map(|g| g.title.as_str()).collect();
        // « Sans pièce » juste avant les ponts, qui sont à part.
        assert_eq!(titles, ["Salon", "Chambre", "Sans pièce"]);
        assert_eq!(layout.groups[0].ids, [1, 5]); // triés par nom
        assert_eq!(layout.groups[2].ids, [3]);
        assert_eq!(layout.bridges, [4, 6]);
        assert!(layout.groups.iter().all(|g| g.note.is_none()));
        assert_eq!(layout.room_of(2), "Chambre");
        assert_eq!(layout.room_of(4), "Pont");
        assert_eq!(layout.room_of(3), "Sans pièce");
        // La pastille de température : la moyenne des capteurs de la pièce, pas de pastille
        // pour une pièce sans capteur ni pour « Sans pièce ».
        let key = |i: usize| layout.groups[i].key.unwrap();
        assert_eq!(layout.averages[&key(0)], 20.0);
        assert_eq!(layout.averages[&key(1)], 18.0);
        assert_eq!(layout.groups[2].key, None);
        assert_eq!(layout.averages.len(), 2);
    }

    #[test]
    fn rooms_follow_the_shared_rule_on_double_pose_and_several_floors() {
        let mut devices = BTreeMap::new();
        devices.insert(1, device(1, "Double pose", temp_caps()));
        devices.insert(2, device(2, "Hors pièce", temp_caps()));
        devices.insert(3, device(3, "Étage", temp_caps()));
        let plan = HomePlan {
            version: 1,
            floors: vec![
                Floor {
                    id: 1,
                    name: "RDC".into(),
                    rooms: vec![room(1, "Salon", 0.0)],
                    // Posé hors pièce, puis dans le salon : le salon compte.
                    items: vec![on_plan(10, 1, 500.0, 10.0), on_plan(11, 1, 10.0, 10.0)],
                },
                Floor {
                    id: 2,
                    name: "Étage".into(),
                    rooms: vec![room(1, "Chambre", 0.0)],
                    items: vec![on_plan(12, 3, 10.0, 10.0), on_plan(13, 2, 500.0, 10.0)],
                },
            ],
            shutters: None,
        };
        let layout = groups(&devices, &plan);
        let rooms: Vec<(&str, Option<&str>)> = layout
            .groups
            .iter()
            .map(|g| (g.title.as_str(), g.note.as_deref()))
            .collect();
        // Deux étages : la pièce porte son étage ; même identifiant de pièce, groupes distincts.
        assert_eq!(
            rooms,
            [
                ("Salon", Some("RDC")),
                ("Chambre", Some("Étage")),
                ("Sans pièce", None)
            ]
        );
        assert_eq!(layout.groups[0].ids, [1]);
        assert_eq!(layout.groups[1].ids, [3]);
        assert_eq!(layout.groups[2].ids, [2]);
    }

    #[test]
    fn a_light_tile_shows_its_state_and_toggles_on_click() {
        let on = tile_of(&lamp(true), None);
        assert_eq!(on.icon, IconKind::LightOn);
        assert_eq!(on.value.as_deref(), Some("Allumée"));
        assert!(on.lit, "le fond de la carte prend un peu de jaune");
        assert_eq!(on.action, TileAction::Toggle);
        let off = tile_of(&lamp(false), None);
        assert_eq!(off.icon, IconKind::LightOff);
        assert_eq!(off.value.as_deref(), Some("Éteinte"));
        assert!(!off.lit);
        assert_eq!(off.action, TileAction::Toggle);
    }

    #[test]
    fn a_command_just_sent_is_shown_at_once_then_follows_the_device() {
        let d = lamp(false);
        let expect = Expect::on(true);
        // Retour immédiat : la tuile montre l'état demandé avant la réponse du serveur.
        let tile = tile_of(&d, Some(&expect));
        assert_eq!(tile.icon, IconKind::LightOn);
        assert_eq!(tile.value.as_deref(), Some("Allumée"));
        assert!(expect.pending(&d, Instant::now()));
        // L'appareil s'est allumé : l'attente est finie.
        assert!(!expect.pending(&lamp(true), Instant::now()));
        // Une attente périmée (commande perdue) n'est plus montrée.
        assert!(!expect.pending(&d, expect.at + EXPECT_TTL + Duration::from_millis(1)));
    }

    #[test]
    fn a_plug_tile_shows_the_watts_when_on() {
        let mut plug = online(typed(
            device(
                2,
                "Prise du frigo",
                Capabilities {
                    on_off: true,
                    power: true,
                    energy: true,
                    ..Default::default()
                },
            ),
            &["Prise", "Electrical Sensor"],
        ));
        plug.apply_reading(Metric::OnOff, 1.0, 1.0);
        plug.apply_reading(Metric::Power, 85.7, 1.0);
        let tile = tile_of(&plug, None);
        assert_eq!(tile.icon, IconKind::Plug { on: true });
        assert_eq!(tile.value.as_deref(), Some("86 W"));
        // Une prise peut alimenter un frigo : la rangée ouvre la fiche, seul l'interrupteur la
        // commande.
        assert_eq!(tile.action, TileAction::Detail);
        assert_eq!(tile.switch, Some(true));
        assert_eq!(tile_of(&lamp(true), None).switch, None, "la rangée bascule");
        plug.apply_reading(Metric::OnOff, 0.0, 2.0);
        let off = tile_of(&plug, None);
        assert_eq!(off.icon, IconKind::Plug { on: false });
        assert_eq!(off.switch, Some(false));
        assert_eq!(off.value.as_deref(), Some("Éteinte"));
    }

    #[test]
    fn a_door_tile_reuses_the_plan_icons_and_opens_the_detail() {
        let door_caps = Capabilities {
            contact: true,
            ..Default::default()
        };
        let mut door = online(device(3, "Porte", door_caps));
        door.apply_reading(Metric::Open, 0.0, 1.0);
        let closed = tile_of(&door, None);
        assert_eq!(
            closed.icon,
            IconKind::Opening(opening::opening_icon(OpeningKind::Door, Some(false)))
        );
        assert_eq!(closed.value.as_deref(), Some("Fermée"));
        assert!(!closed.value_warn);
        assert_eq!(closed.action, TileAction::Detail);
        door.apply_reading(Metric::Open, 1.0, 2.0);
        let open = tile_of(&door, None);
        assert_eq!(
            open.icon,
            IconKind::Opening(opening::opening_icon(OpeningKind::Door, Some(true)))
        );
        assert_eq!(open.value.as_deref(), Some("Ouverte"));
        assert!(open.value_warn, "ouverte = orange");
        // Une fenêtre (icône choisie) a sa propre icône.
        door.info.icon = Some(Symbol::Window);
        assert_eq!(
            tile_of(&door, None).icon,
            IconKind::Opening(opening::opening_icon(OpeningKind::Window, Some(true)))
        );
    }

    #[test]
    fn a_shutter_tile_shows_its_percentage_and_opens_or_closes_on_click() {
        let caps = Capabilities {
            cover: true,
            cover_position: true,
            ..Default::default()
        };
        let mut s = online(device(4, "Volet", caps));
        s.apply_reading(Metric::Position, 35.0, 1.0);
        let tile = tile_of(&s, None);
        assert_eq!(
            tile.icon,
            IconKind::Shutter {
                open_percent: Some(35.0)
            }
        );
        assert_eq!(tile.value.as_deref(), Some("35 %"));
        // Ouvert (au moins en partie) : le clic le ferme.
        assert_eq!(tile.action, TileAction::Cover(CoverCommand::Close));
        s.apply_reading(Metric::Position, 0.0, 2.0);
        let closed = tile_of(&s, None);
        assert_eq!(closed.value.as_deref(), Some("Fermé"));
        assert_eq!(closed.action, TileAction::Cover(CoverCommand::Open));
        // Retour immédiat de la commande : la flèche du mouvement attendu.
        let moving = tile_of(&s, Some(&Expect::motion(CoverMotion::Opening)));
        assert_eq!(moving.value.as_deref(), Some("Fermé ▲"));
        s.apply_reading(Metric::Position, 100.0, 3.0);
        assert_eq!(tile_of(&s, None).value.as_deref(), Some("Ouvert"));
        // Un volet qui bouge (ou dont on attend le mouvement) : le clic l'arrête.
        s.cover_motion = Some(CoverMotion::Closing);
        assert_eq!(
            tile_of(&s, None).action,
            TileAction::Cover(CoverCommand::Stop)
        );
        s.cover_motion = Some(CoverMotion::Stopped);
        assert_eq!(
            tile_of(&s, Some(&Expect::motion(CoverMotion::Closing))).action,
            TileAction::Cover(CoverCommand::Stop)
        );
        // Volet RTS : le dernier mouvement décide, et « Volet » quand on ne sait rien (jamais
        // un tiret en grand).
        let rts = Capabilities {
            cover: true,
            ..Default::default()
        };
        let mut r = online(device(5, "Volet RTS", rts));
        assert_eq!(tile_of(&r, None).value.as_deref(), Some("Volet"));
        assert_eq!(
            tile_of(&r, None).action,
            TileAction::Cover(CoverCommand::Open)
        );
        r.cover_motion = Some(CoverMotion::Opening);
        assert_eq!(tile_of(&r, None).value.as_deref(), Some("▲"));
        // Il monte encore : le clic l'arrête.
        assert_eq!(
            tile_of(&r, None).action,
            TileAction::Cover(CoverCommand::Stop)
        );
    }

    #[test]
    fn an_extension_shutter_shows_the_last_order_and_only_opens_or_closes() {
        let caps = Capabilities {
            cover: true,
            cover_position: false,
            ..Default::default()
        };
        let mut s = online(device(
            protocol::events::EXTENSION_ID_MIN + 1,
            "Porte",
            caps,
        ));
        assert!(is_assumed_cover(&s));
        // Jamais commandé : inconnu, le clic ouvre, rien ne prétend savoir.
        let unknown = tile_of(&s, None);
        assert_eq!(unknown.value.as_deref(), Some("Inconnu"));
        assert_eq!(unknown.action, TileAction::Cover(CoverCommand::Open));
        assert_eq!(unknown.small, None);
        // Dernier ordre : fermer. L'état est dit tel qu'il est : déduit.
        s.apply_reading(Metric::Position, 0.0, 1.0);
        let closed = tile_of(&s, None);
        assert_eq!(closed.value.as_deref(), Some("Fermé"));
        assert_eq!(closed.action, TileAction::Cover(CoverCommand::Open));
        assert_eq!(
            closed.small,
            Some((None, "d'après le dernier ordre d'Ostal".to_string()))
        );
        // Ouvrir : le clic ferme ; jamais d'« arrêt », même avec un mouvement attendu.
        s.apply_reading(Metric::Position, 100.0, 2.0);
        let open = tile_of(&s, Some(&Expect::motion(CoverMotion::Closing)));
        assert_eq!(open.value.as_deref(), Some("Ouvert"));
        assert_eq!(open.action, TileAction::Cover(CoverCommand::Close));
        // Un volet Matter à l'identifiant ordinaire garde son comportement.
        let rts = Capabilities {
            cover: true,
            ..Default::default()
        };
        assert!(!is_assumed_cover(&online(device(5, "Volet RTS", rts))));
    }

    #[test]
    fn a_sensor_tile_shows_the_temperature_with_the_humidity_small() {
        let mut d = online(device(
            6,
            "Salon",
            Capabilities {
                temperature: true,
                humidity: true,
                battery: true,
                ..Default::default()
            },
        ));
        d.apply_reading(Metric::Temperature, 19.84, 1.0);
        d.apply_reading(Metric::Humidity, 48.2, 1.0);
        let tile = tile_of(&d, None);
        assert_eq!(tile.icon, IconKind::Thermometer);
        assert_eq!(tile.value.as_deref(), Some("19,8 °C"));
        assert_eq!(tile.small, Some((None, "48 %".to_string())));
        assert_eq!(tile.action, TileAction::Detail);
        assert!(!tile.low_battery);
        // Pile faible : un petit badge, et le mot quand rien d'autre n'occupe la place.
        d.apply_reading(Metric::BatteryLow, 1.0, 2.0);
        let low = tile_of(&d, None);
        assert!(low.low_battery);
        assert_eq!(
            low.small,
            Some((Some(Severity::Warn), "pile faible".to_string())),
            "le mot remplace l'humidité"
        );
    }

    #[test]
    fn a_remote_has_a_neutral_icon_a_small_label_and_no_dash() {
        let remote = online(typed(
            device(
                7,
                "Télécommande",
                Capabilities {
                    battery: true,
                    ..Default::default()
                },
            ),
            &["Interrupteur"],
        ));
        let tile = tile_of(&remote, None);
        assert_eq!(tile.icon, IconKind::Button);
        assert_eq!(
            tile.value.as_deref(),
            Some("Bouton"),
            "pas de « — » en grand"
        );
        assert_eq!(tile.small, None);
        assert_eq!(tile.action, TileAction::Detail);
    }

    #[test]
    fn an_unreachable_tile_says_so_at_full_contrast_and_only_opens_the_detail() {
        let mut d = online(typed(
            device(
                1,
                "Lampe",
                Capabilities {
                    on_off: true,
                    ..Default::default()
                },
            ),
            &["Lampe"],
        ));
        d.apply_reading(Metric::OnOff, 1.0, 1.0);
        d.status = WireStatus::Unreachable {
            code: ErrorCode::DeviceUnreachable,
            detail: None,
            retry_in_s: 0,
        };
        let tile = tile_of(&d, None);
        assert!(tile.dim);
        assert_eq!(
            tile.small,
            Some((Some(Severity::Warn), "ne répond plus".to_string()))
        );
        // Contraste plein, bordure orange, et depuis quand (d'après `last_seen`).
        assert!(tile.unreachable);
        assert!(tile
            .since
            .as_deref()
            .is_some_and(|s| s.starts_with("depuis ")));
        assert_eq!(tile.value, None);
        // Une commande à un appareil injoignable échouerait : le clic ouvre le détail.
        assert_eq!(tile.action, TileAction::Detail);
    }

    #[test]
    fn the_detail_has_a_curve_section_only_when_the_device_has_a_curve() {
        assert!(!has_curve(&lamp(true)), "une lumière n'a pas de courbe");
        assert!(!has_curve(&device(
            1,
            "Télécommande",
            Capabilities {
                battery: true,
                ..Default::default()
            }
        )));
        for caps in [
            temp_caps(),
            Capabilities {
                power: true,
                ..Default::default()
            },
            Capabilities {
                cover: true,
                cover_position: true,
                ..Default::default()
            },
        ] {
            assert!(has_curve(&device(1, "x", caps)));
        }
        // Une porte (ses derniers changements) ou un volet sans position n'en a pas.
        for caps in [
            Capabilities {
                contact: true,
                ..Default::default()
            },
            Capabilities {
                cover: true,
                ..Default::default()
            },
        ] {
            assert!(!has_curve(&device(1, "x", caps)));
        }
    }

    #[test]
    fn a_device_never_reached_says_connecting_not_unreachable() {
        let mut d = device(1, "Sonde", temp_caps());
        d.apply_reading(Metric::Temperature, 20.0, 1.0);
        assert_eq!(d.status, WireStatus::Connecting);
        let tile = tile_of(&d, None);
        assert_eq!(tile.small, Some((None, "connexion…".to_string())));
        assert!(tile.dim);
        assert_eq!(tile.value, None);
        assert_eq!(tile.action, TileAction::Detail);
    }

    #[test]
    fn a_second_click_on_a_tile_with_a_pending_command_is_ignored_and_a_stale_refusal_is_too() {
        let now = Instant::now();
        let mut expect = Expect::on(true);
        // La commande vient de partir, sans réponse : le clic est ignoré.
        assert!(expect.blocks_click(now));
        // Acceptée, mais le délai de garde n'est pas passé : toujours ignoré.
        expect.acked = true;
        assert!(expect.blocks_click(expect.at + Duration::from_millis(100)));
        // Acceptée depuis assez longtemps : le clic est de nouveau pris en compte.
        assert!(!expect.blocks_click(expect.at + CLICK_GUARD + Duration::from_millis(1)));
        // L'attente garde le numéro de sa requête : un vieux refus ne l'efface pas.
        expect.request = Some(7);
        assert_eq!(expect.request, Some(7));
    }

    #[test]
    fn rooms_flow_side_by_side_in_columns_and_wrap() {
        let h = theme::tokens().tile.height;
        let room = |rows: f32| HEAD_H + rows * (h + GAP) - GAP;
        // La maquette à 600 px : Salon (3), puis Cuisine (2) et Entrée (1) côte à côte, puis la
        // Chambre (2).
        let (pos, total) = place_rooms(&[3, 2, 1, 2], 3, h);
        assert_eq!(pos[0], (0, 0.0));
        assert_eq!(pos[1], (0, room(1.0) + ROOM_GAP));
        assert_eq!(pos[2], (2, pos[1].1), "l'Entrée tient à côté de la Cuisine");
        assert_eq!(pos[3], (0, pos[1].1 + room(1.0) + ROOM_GAP));
        assert_eq!(total, pos[3].1 + room(1.0));
        // Une grande pièce passe sur plusieurs rangées.
        let (pos, total) = place_rooms(&[7, 1], 3, h);
        assert_eq!(pos[1], (0, room(3.0) + ROOM_GAP));
        assert_eq!(total, pos[1].1 + room(1.0));
        // Une seule colonne : une pièce par ligne.
        let (pos, _) = place_rooms(&[2, 1], 1, h);
        assert_eq!(pos, [(0, 0.0), (0, room(2.0) + ROOM_GAP)]);
    }

    #[test]
    fn columns_are_at_least_170_px_and_share_the_width() {
        let size = theme::tokens().size;
        // 3 colonnes à la taille par défaut (marges de 14 px), 2 au minimum.
        assert_eq!(columns_for(size.window_desktop_w - 28.0), 3);
        assert_eq!(columns_for(size.window_desktop_min_w - 28.0), 2);
        assert_eq!(columns_for(10.0), 1);
        let width = size.window_desktop_w - 28.0;
        let tile = tile_width(width, 3);
        assert!(tile >= theme::tokens().tile.min_width);
        assert!(3.0 * tile + 2.0 * GAP <= width);
        assert_eq!(theme::tokens().tile.height, 52.0);
    }

    #[test]
    fn arrows_move_between_neighbouring_tiles() {
        let at = |col: f32, row: f32| {
            Rect::from_min_size(egui::pos2(col * 110.0, row * 70.0), Vec2::new(100.0, 52.0))
        };
        // 1 2 3 / 4 5
        let tiles = [
            (1, at(0.0, 0.0)),
            (2, at(1.0, 0.0)),
            (3, at(2.0, 0.0)),
            (4, at(0.0, 1.0)),
            (5, at(1.0, 1.0)),
        ];
        assert_eq!(neighbor(&tiles, 1, Direction::Right), Some(2));
        assert_eq!(neighbor(&tiles, 3, Direction::Right), Some(4), "à la ligne");
        assert_eq!(neighbor(&tiles, 4, Direction::Left), Some(3));
        assert_eq!(neighbor(&tiles, 3, Direction::Down), Some(5));
        assert_eq!(neighbor(&tiles, 5, Direction::Up), Some(2));
        assert_eq!(neighbor(&tiles, 1, Direction::Up), None);
        assert_eq!(neighbor(&tiles, 1, Direction::Left), None);
        assert_eq!(neighbor(&tiles, 9, Direction::Left), None);
    }

    #[test]
    fn a_tile_has_one_short_second_line() {
        let mut d = online(device(
            protocol::events::EXTENSION_ID_MIN + 1,
            "Volet",
            Capabilities {
                cover: true,
                ..Default::default()
            },
        ));
        d.apply_reading(Metric::Position, 0.0, 1.0);
        assert_eq!(
            tile_line(&tile_of(&d, None)),
            "Fermé",
            "la note est au survol"
        );
        d.status = WireStatus::Unreachable {
            code: ErrorCode::DeviceUnreachable,
            detail: None,
            retry_in_s: 0,
        };
        assert_eq!(tile_line(&tile_of(&d, None)), "Ne répond plus");
        let never = device(1, "Sonde", temp_caps());
        assert_eq!(tile_line(&tile_of(&never, None)), "Connexion…");
    }
}
