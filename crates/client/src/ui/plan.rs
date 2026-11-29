//! Le plan de la maison : étages, pièces rectangulaires, objets placés, avec l'état des
//! appareils en direct. Un seul document ([`PlanView`]), dessiné à deux endroits qui gardent
//! chacun leur étage, leur zoom et leur place ([`canvas::Canvas`]) : la vue « Plan » de la
//! fenêtre principale (`view.rs`) et la fenêtre « Modifier le plan » (`editor.rs`).

mod camera;
mod canvas;
mod editor;
pub(super) mod opening;
mod view;

pub use canvas::Canvas;
pub use editor::EditorAction;
pub use view::PlanAction;

use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use eframe::egui::{self, Color32};

use super::sync::{Failure, Incoming, SyncState};
use super::theme::{self, Palette};
use super::Device;
use protocol::format::{format_position, format_power};
use protocol::home::{
    self, snap, HomePlan, Item, ItemKind, OpeningKind, Room, Symbol, MAX_CAMERA_RANGE, MAX_FOV,
    MIN_CAMERA_RANGE, MIN_FOV, ROOM_SNAP,
};
use protocol::wire::{CameraView, WireStatus};

/// Les gestes du plan (Aide › Gestes du plan).
pub const GESTURES: &str = "Fenêtre « Modifier le plan » (⌘E) : glissez un appareil, une caméra \
    ou un décor de la colonne sur le plan. Déplacez une pièce en la faisant glisser ; \
    redimensionnez-la par son coin bas-droit. Les objets posés dans une pièce la suivent. \
    Caméra sélectionnée : la poignée ronde l'oriente (Maj : sans aimantation), la poignée carrée \
    règle sa portée. ⌫ retire la sélection, ⌘Z annule. Partout : molette ou pincement pour \
    zoomer, glisser dans le vide pour déplacer la vue, double-clic dans le vide ou ⌘0 pour \
    ajuster.";

/// Au plus ce nombre de modifications du plan s'annulent.
const MAX_UNDO: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Selection {
    Room(u64),
    Item(u64),
}

pub struct PlanView {
    plan: HomePlan,
    /// La vue « Plan » de la fenêtre principale.
    view: Canvas,
    /// La fenêtre « Modifier le plan ».
    editor: Canvas,
    /// Une feuille est ouverte sur « Modifier le plan » : ⌫ et ⌘Z ne visent pas le plan.
    pub(super) keys_blocked: bool,
    /// La sélection de la fenêtre « Modifier le plan ».
    selection: Option<Selection>,
    /// Ce que vise le menu contextuel ouvert (relevé au clic droit : ensuite la souris est sur
    /// le menu).
    context: Option<Selection>,
    context_view: Option<u64>,
    /// « Renommer… » d'une pièce ou d'un décor : donner le focus à son champ.
    focus_name: bool,
    /// Suivi de la synchronisation avec le serveur (dernière modification gagnante).
    sync: SyncState<HomePlan>,
    /// Les versions précédentes (⌘Z) et celles qu'on vient d'annuler (⇧⌘Z).
    undo: Vec<HomePlan>,
    redo: Vec<HomePlan>,
    /// Le geste en cours (glisser, saisie) : il ne fait qu'une entrée dans l'historique.
    gesture: Option<egui::Id>,
}

/// Ce que montre un appareil placé : pictogramme, couleur, lignes de texte.
struct Look {
    symbol: Option<Symbol>,
    fill: Color32,
    name: String,
    value: Option<String>,
    battery_low: bool,
    /// Couleur de la valeur écrite sous le nom : discrète, sauf l'anormal (ouvert, injoignable).
    value_color: Color32,
    /// Caméras et volets : petit disque, pas de couleur vive.
    discreet: bool,
    /// Capteur d'ouverture : porte ou fenêtre, ouverte ou fermée (dessinée à part du pictogramme).
    opening: Option<opening::OpeningIcon>,
}

fn short(name: &str) -> String {
    if name.chars().count() > 22 {
        format!("{}…", name.chars().take(21).collect::<String>())
    } else {
        name.to_string()
    }
}

/// Pictogramme par défaut d'un appareil, d'après ce qu'il mesure.
/// Icône d'un appareil : celle choisie par l'utilisateur, sinon déduite.
pub(super) fn icon_of(d: &Device) -> Option<Symbol> {
    d.info.icon.or_else(|| default_symbol(d))
}

fn default_symbol(d: &Device) -> Option<Symbol> {
    let caps = d.info.caps;
    let types = d.info.device_types.join(" ");
    if caps.contact {
        Some(Symbol::Door)
    } else if caps.cover {
        Some(Symbol::Shutter)
    } else if caps.temperature {
        Some(Symbol::Thermometer)
    } else if caps.power || caps.on_off && types.contains("Prise") {
        Some(Symbol::Plug)
    } else if types.contains("Lampe") {
        Some(Symbol::Light)
    } else if types.contains("Interrupteur") {
        Some(Symbol::Button)
    } else {
        None
    }
}

fn look(item: &Item, devices: &BTreeMap<u64, Device>, p: &Palette) -> Look {
    match &item.kind {
        // Une caméra se dessine à part (`camera_look`, il lui faut la liste des caméras).
        ItemKind::Camera { .. } => Look {
            symbol: None,
            fill: p.text_secondary,
            name: "Caméra".into(),
            value: None,
            battery_low: false,
            value_color: p.text_secondary,
            discreet: true,
            opening: None,
        },
        ItemKind::Decor { symbol, label } => Look {
            symbol: Some(*symbol),
            fill: p.text_secondary,
            name: if label.is_empty() {
                symbol.label().into()
            } else {
                short(label)
            },
            value: None,
            battery_low: false,
            value_color: p.text_secondary,
            discreet: false,
            opening: None,
        },
        ItemKind::Device {
            node_id,
            symbol,
            opening,
        } => {
            let Some(d) = devices.get(node_id) else {
                return Look {
                    symbol: *symbol,
                    fill: p.text_secondary,
                    name: "Appareil inconnu".into(),
                    value: None,
                    battery_low: false,
                    value_color: p.text_secondary,
                    discreet: false,
                    opening: None,
                };
            };
            // L'icône choisie pour l'appareil prime sur un ancien réglage propre au plan.
            let symbol = d.info.icon.or(*symbol).or_else(|| default_symbol(d));
            let (mut fill, mut value) = (p.accent, None);
            let mut value_color = p.text_secondary;
            if let Some(open) = d.open() {
                fill = if open { p.warn } else { p.text_secondary };
                if open {
                    value_color = p.warn;
                }
                value = Some(super::devices::open_label(open).to_string());
            } else if let Some(t) = d.temperature() {
                fill = theme::temperature_color(p, Some(t.value));
                let mut v = format!("{:.1} °C", t.value).replace('.', ",");
                if let Some(h) = d.humidity() {
                    v.push_str(&format!(" · {:.0} %", h.value));
                }
                value = Some(v);
            } else if d.info.caps.cover {
                let mut text = match d.position() {
                    Some(pos) => {
                        // Discret : un gris, la position est écrite en toutes lettres.
                        fill = p.text_secondary;
                        format_position(pos.value)
                    }
                    None => String::new(),
                };
                match d.cover_motion {
                    Some(protocol::events::CoverMotion::Opening) => text.push_str(" ▲"),
                    Some(protocol::events::CoverMotion::Closing) => text.push_str(" ▼"),
                    _ => {}
                }
                let text = text.trim().to_string();
                value = (!text.is_empty()).then_some(text);
            } else if d.info.caps.power || d.info.caps.on_off {
                fill = if d.on_off() == Some(true) {
                    p.accent
                } else {
                    p.text_secondary
                };
                value = d.power().map(|p| format_power(p.value)).or_else(|| {
                    d.on_off()
                        .map(|on| if on { "Allumée" } else { "Éteinte" }.to_string())
                });
            }
            // Sans nouvelles de l'appareil, la dernière mesure ne vaut plus rien : icône neutre.
            let stale = matches!(&d.status, WireStatus::Unreachable { .. })
                || (matches!(&d.status, WireStatus::Connecting) && d.last_seen.is_none());
            match &d.status {
                WireStatus::Unreachable { .. } => {
                    fill = p.text_secondary;
                    value = Some(super::devices::UNREACHABLE.into());
                    value_color = p.warn;
                }
                WireStatus::Connecting if d.last_seen.is_none() => fill = p.text_secondary,
                _ => {}
            }
            Look {
                symbol,
                fill,
                name: short(&d.info.name),
                value,
                battery_low: d.battery_low(),
                value_color,
                discreet: d.info.caps.cover,
                opening: d.info.caps.contact.then(|| {
                    // Porte par défaut ; fenêtre si le plan ou l'appareil le dit.
                    let kind = opening.unwrap_or(if symbol == Some(Symbol::Window) {
                        OpeningKind::Window
                    } else {
                        OpeningKind::Door
                    });
                    opening::opening_icon(kind, if stale { None } else { d.open() })
                }),
            }
        }
    }
}

/// Ce que dit une porte ou une fenêtre équipée d'un volet : « Volet ouvert », « Volet fermé » ou
/// « Volet : état inconnu » (extension éteinte, volet injoignable, jamais commandé). L'état d'un
/// volet RTS est le dernier ordre donné par Ostal. `None` : pas de volet sur cette ouverture.
pub(super) fn shutter_text(
    plan: &HomePlan,
    devices: &BTreeMap<u64, Device>,
    item_id: u64,
) -> Option<String> {
    let node_id = plan.shutter_of(item_id)?;
    let position = devices
        .get(&node_id)
        .filter(|d| {
            !matches!(&d.status, WireStatus::Unreachable { .. })
                && !(matches!(&d.status, WireStatus::Connecting) && d.last_seen.is_none())
        })
        .and_then(|d| d.position())
        .map(|p| p.value);
    Some(
        match position {
            Some(p) if p > 0.0 => "Volet ouvert",
            Some(_) => "Volet fermé",
            None => "Volet : état inconnu",
        }
        .to_string(),
    )
}

/// L'objet est une porte ou une fenêtre : un décor « Porte » ou « Fenêtre », ou un capteur
/// d'ouverture. Seules elles peuvent recevoir un volet.
fn is_opening_item(item: &Item, devices: &BTreeMap<u64, Device>) -> bool {
    match &item.kind {
        ItemKind::Decor { symbol, .. } => matches!(symbol, Symbol::Door | Symbol::Window),
        ItemKind::Device {
            node_id, symbol, ..
        } => {
            devices.get(node_id).is_some_and(|d| d.info.caps.contact)
                || matches!(symbol, Some(Symbol::Door | Symbol::Window))
        }
        ItemKind::Camera { .. } => false,
    }
}

/// Le choix du volet roulant d'une ouverture. `true` : le plan a changé.
fn shutter_picker(
    ui: &mut egui::Ui,
    plan: &mut HomePlan,
    item_id: u64,
    devices: &BTreeMap<u64, Device>,
) -> bool {
    let shutters: Vec<(u64, String)> = devices
        .iter()
        .filter(|(id, d)| protocol::events::is_extension_id(**id) && d.info.caps.cover)
        .map(|(id, d)| (*id, d.info.name.clone()))
        .collect();
    let current = plan.shutter_of(item_id);
    let mut chosen = current;
    let shown = match current {
        None => "Aucun".to_string(),
        Some(id) => shutters.iter().find(|(n, _)| *n == id).map_or_else(
            || "Volet absent (extension éteinte ?)".to_string(),
            |(_, n)| n.clone(),
        ),
    };
    ui.label("Volet roulant");
    egui::ComboBox::from_id_salt(("shutter", item_id))
        .width(ui.available_width() - 8.0)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut chosen, None, "Aucun");
            for (id, name) in &shutters {
                ui.selectable_value(&mut chosen, Some(*id), name);
            }
        });
    if shutters.is_empty() && current.is_none() {
        ui.small("Aucun volet : extension « Volets Somfy » d'Ostal Server.");
    }
    if chosen != current {
        plan.set_shutter(item_id, chosen);
        return true;
    }
    false
}

/// Ce que montre une caméra posée : nom du serveur, état en couleur ; une caméra que le serveur
/// ne connaît plus est grisée et nommée comme telle.
fn camera_look(item: &Item, cameras: &[CameraView], p: &Palette) -> Look {
    let ItemKind::Camera { camera_id, .. } = &item.kind else {
        unreachable!("camera_look ne reçoit que des caméras");
    };
    let camera = cameras.iter().find(|c| c.id == *camera_id);
    let state = camera::CameraState::of(camera);
    Look {
        symbol: None,
        fill: state.color(p),
        name: camera.map_or_else(|| "Caméra supprimée".to_string(), |c| short(&c.name)),
        value: (!matches!(
            state,
            camera::CameraState::Online | camera::CameraState::Missing
        ))
        .then(|| state.label().to_lowercase()),
        battery_low: false,
        value_color: state.color(p),
        discreet: true,
        opening: None,
    }
}

/// Sans nouvelles de l'appareil : sa dernière mesure ne compte plus.
fn is_stale(d: &Device) -> bool {
    super::devices::is_stale(d)
}

/// Température moyenne de chaque pièce, d'après les capteurs qui y sont posés (règle de
/// `HomePlan::room_of`). Un capteur injoignable ne compte pas ; une pièce sans capteur n'a pas
/// d'entrée. Clé : (étage, pièce).
pub(super) fn room_temperatures(
    plan: &HomePlan,
    devices: &BTreeMap<u64, Device>,
) -> HashMap<(u64, u64), f64> {
    let mut sums: HashMap<(u64, u64), (f64, usize)> = HashMap::new();
    for (id, d) in devices {
        let Some(t) = d.temperature().filter(|_| !is_stale(d)) else {
            continue;
        };
        if let Some((floor, room)) = plan.room_of(*id) {
            let e = sums.entry((floor.id, room.id)).or_default();
            e.0 += t.value;
            e.1 += 1;
        }
    }
    // Arrondie à la décimale affichée : la teinte se calcule depuis la valeur écrite.
    sums.into_iter()
        .map(|(k, (sum, n))| (k, (sum / n as f64 * 10.0).round() / 10.0))
        .collect()
}

/// Ouvertures (portes, fenêtres) ouvertes dans une pièce : « 1 ouvert ».
fn room_openings(room: &Room, items: &[Item], devices: &BTreeMap<u64, Device>) -> Option<String> {
    let open = items
        .iter()
        .filter(|i| room.contains(i.x, i.y))
        .filter_map(|i| match i.kind {
            ItemKind::Device { node_id, .. } => devices.get(&node_id),
            _ => None,
        })
        .filter(|d| !is_stale(d) && d.open() == Some(true))
        .count();
    (open > 0).then(|| format!("{open} ouverte{}", if open > 1 { "s" } else { "" }))
}

/// Ce qui empêche d'envoyer un plan : le serveur exige au moins un étage.
fn plan_problem(plan: &HomePlan) -> Option<String> {
    if plan.floors.is_empty() {
        return Some("le plan doit avoir au moins un étage".to_string());
    }
    // Les mêmes bornes que le serveur : une valeur hors plage ne part jamais (le serveur la
    // refuserait en bloc, et tout le plan resterait en brouillon).
    for item in plan.floors.iter().flat_map(|f| &f.items) {
        if let ItemKind::Camera { fov, range, .. } = &item.kind {
            if !(MIN_FOV..=MAX_FOV).contains(fov) {
                return Some(format!(
                    "l'ouverture d'une caméra doit être entre {MIN_FOV:.0} et {MAX_FOV:.0} °"
                ));
            }
            if !(MIN_CAMERA_RANGE..=MAX_CAMERA_RANGE).contains(range) {
                return Some(format!(
                    "la portée d'une caméra doit être entre {MIN_CAMERA_RANGE} et {MAX_CAMERA_RANGE} m"
                ));
            }
        }
        if !(0.0..360.0).contains(&item.rotation) {
            return Some("l'orientation d'un objet doit être entre 0 et 360 °".to_string());
        }
    }
    None
}

impl PlanView {
    /// Plan vide : le vrai plan vient du serveur (état complet à la connexion).
    pub fn new() -> Self {
        Self {
            plan: HomePlan::default(),
            keys_blocked: false,
            view: Canvas::new(),
            editor: Canvas::new(),
            selection: None,
            context: None,
            context_view: None,
            focus_name: false,
            sync: SyncState::with_check(plan_problem),
            undo: Vec::new(),
            redo: Vec::new(),
            gesture: None,
        }
    }

    /// La fenêtre « Modifier le plan » s'ouvre : sur l'étage que montre la vue.
    pub fn open_editor(&mut self) {
        self.editor = Canvas::new();
        self.editor.floor = self.view.floor;
        self.selection = None;
        self.context = None;
        self.gesture = None;
    }

    /// Elle se ferme : plus de sélection. L'envoi de ses modifications continue.
    pub fn close_editor(&mut self) {
        self.selection = None;
        self.context = None;
        self.gesture = None;
        self.editor.drag = None;
    }

    /// Une pièce ou un objet est sélectionné dans la fenêtre de modification.
    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    /// Échap : d'abord désélectionner.
    pub fn clear_selection(&mut self) -> bool {
        self.selection.take().is_some()
    }

    /// « Ajuster le plan » : tout le plan dans la vue, au prochain dessin.
    pub fn fit_view(&mut self) {
        self.view.fit_pending = true;
    }

    pub fn fit_editor(&mut self) {
        self.editor.fit_pending = true;
    }

    /// La vue montre l'étage `id` (« Voir sur le plan »).
    pub fn show_floor(&mut self, id: u64) {
        if let Some(i) = self.plan.floors.iter().position(|f| f.id == id) {
            self.view.show_floor(i);
        }
    }

    /// Le nom de l'étage de la fenêtre de modification.
    pub fn floor_name(&self) -> Option<String> {
        self.plan
            .floors
            .get(self.editor.floor)
            .map(|f| f.name.clone())
    }

    /// Son identifiant.
    pub fn floor_id(&self) -> Option<u64> {
        self.plan.floors.get(self.editor.floor).map(|f| f.id)
    }

    /// « Renommer l'étage… ».
    pub fn set_floor_name(&mut self, id: u64, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let before = self.plan.clone();
        if let Some(floor) = self.plan.floors.iter_mut().find(|f| f.id == id) {
            if floor.name != name {
                floor.name = name.into();
                self.changed(before);
            }
        }
    }

    /// Supprime l'étage de la fenêtre de modification et son contenu (déjà confirmé). Le dernier
    /// reste.
    pub fn delete_floor(&mut self) {
        if self.plan.floors.len() <= 1 || self.editor.floor >= self.plan.floors.len() {
            return;
        }
        let before = self.plan.clone();
        self.plan.floors.remove(self.editor.floor);
        self.editor.show_floor(self.editor.floor.saturating_sub(1));
        self.editor.fit_pending = true;
        self.selection = None;
        self.changed(before);
        self.clamp_floor();
    }

    pub fn add_floor(&mut self) {
        let before = self.plan.clone();
        let id = self.plan.next_id();
        let name = format!("Étage {}", self.plan.floors.len());
        self.plan.floors.push(home::Floor {
            id,
            name,
            rooms: Vec::new(),
            items: Vec::new(),
        });
        self.editor.show_floor(self.plan.floors.len() - 1);
        self.selection = None;
        self.changed(before);
    }

    /// Une pièce de 4 × 3 m près du coin haut-gauche visible, sélectionnée.
    pub fn add_room(&mut self) {
        if self.plan.floors.is_empty() {
            return;
        }
        let before = self.plan.clone();
        let center = self.editor.offset + egui::Vec2::new(4.0, 3.0);
        let id = self.plan.next_id();
        let floor = &mut self.plan.floors[self.editor.floor];
        let n = floor.rooms.len() + 1;
        floor.rooms.push(Room {
            id,
            name: format!("Pièce {n}"),
            x: snap(center.x, ROOM_SNAP),
            y: snap(center.y, ROOM_SNAP),
            w: 4.0,
            h: 3.0,
        });
        self.selection = Some(Selection::Room(id));
        self.changed(before);
    }

    /// Retire la pièce ou l'objet sélectionné (⌫). Les objets d'une pièce restent.
    pub fn delete_selection(&mut self) {
        let floor = self.editor.floor;
        if floor >= self.plan.floors.len() {
            return;
        }
        let before = self.plan.clone();
        match self.selection.take() {
            Some(Selection::Room(id)) => self.plan.floors[floor].rooms.retain(|r| r.id != id),
            Some(Selection::Item(id)) => self.plan.floors[floor].items.retain(|i| i.id != id),
            None => return,
        }
        if self.plan != before {
            self.changed(before);
        }
    }

    /// Un ancien pictogramme propre au plan : retiré quand l'icône de l'appareil est choisie.
    pub fn forget_symbol(&mut self, node: u64) {
        let before = self.plan.clone();
        for item in self.plan.floors.iter_mut().flat_map(|f| &mut f.items) {
            if let ItemKind::Device {
                node_id, symbol, ..
            } = &mut item.kind
            {
                if *node_id == node {
                    *symbol = None;
                }
            }
        }
        if self.plan != before {
            self.changed(before);
        }
    }

    /// Une modification locale, avec la version d'avant : à envoyer, et annulable.
    fn changed(&mut self, before: HomePlan) {
        self.remember(before);
        self.gesture = None;
        self.sync.mark_changed(Instant::now());
    }

    fn remember(&mut self, before: HomePlan) {
        // Une suppression depuis la colonne ou le menu est déjà enregistrée quand le dessin la
        // constate : un seul pas.
        if self.undo.last() == Some(&before) {
            return;
        }
        self.undo.push(before);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Le plan a été remplacé par une autre version : l'historique ne vaut plus.
    fn forget_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.gesture = None;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// ⌘Z : la version d'avant la dernière modification.
    pub fn undo(&mut self) {
        if let Some(previous) = self.undo.pop() {
            let current = std::mem::replace(&mut self.plan, previous);
            self.redo.push(current);
            self.after_history();
        }
    }

    /// ⇧⌘Z.
    pub fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            let current = std::mem::replace(&mut self.plan, next);
            self.undo.push(current);
            self.after_history();
        }
    }

    fn after_history(&mut self) {
        self.gesture = None;
        self.sync.mark_changed(Instant::now());
        self.clamp_floor();
        let floor = self.plan.floors.get(self.editor.floor);
        let there = match self.selection {
            Some(Selection::Room(id)) => floor.is_some_and(|f| f.rooms.iter().any(|r| r.id == id)),
            Some(Selection::Item(id)) => floor.is_some_and(|f| f.items.iter().any(|i| i.id == id)),
            None => true,
        };
        if !there {
            self.selection = None;
        }
    }

    /// Le plan tel qu'il est affiché (brouillon local compris).
    pub fn plan(&self) -> &HomePlan {
        &self.plan
    }

    /// Une modification locale n'est pas encore arrivée au serveur.
    pub fn editing(&self) -> bool {
        self.sync.editing()
    }

    #[cfg(test)]
    pub fn show_name(&self) -> &str {
        &self.plan.floors[0].name
    }

    /// Simule une modification locale du nom du premier étage (tests).
    #[cfg(test)]
    pub fn edit_name(&mut self, name: &str) {
        self.plan.floors[0].name = name.into();
        self.sync.mark_changed(Instant::now());
    }

    /// Force un plan sans étage, comme si un état incohérent atteignait l'affichage (tests).
    #[cfg(test)]
    pub fn force_no_floor(&mut self) {
        self.plan.floors.clear();
    }

    #[cfg(test)]
    pub fn keep_mine(&mut self) {
        self.sync.keep_mine(Instant::now());
    }

    #[cfg(test)]
    pub fn has_remote_banner(&self) -> bool {
        self.sync.remote().is_some()
    }

    /// Déconnexion : le plan affiché n'est plus celui du serveur, on l'oublie.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Plan reçu du serveur (état complet ou `plan_changed`). Une édition en cours n'est
    /// jamais écrasée : voir `SyncState`. Un plan sans étage est remplacé par le plan par
    /// défaut : l'affichage suppose qu'il y en a toujours un.
    pub fn on_server(&mut self, mut incoming: HomePlan) {
        incoming.ensure_floor();
        let before = self.plan.clone();
        if self.sync.on_server(incoming, &mut self.plan) == Incoming::Adopted && self.plan != before
        {
            self.selection = None;
            self.forget_history();
        }
        self.clamp_floor();
    }

    /// Les étages montrés existent toujours (le plan a pu être remplacé par une autre version).
    fn clamp_floor(&mut self) {
        let last = self.plan.floors.len().saturating_sub(1);
        self.view.floor = self.view.floor.min(last);
        self.editor.floor = self.editor.floor.min(last);
    }

    /// Modification à envoyer maintenant, s'il y en a une. `holding` : le pointeur est
    /// enfoncé (glisser en cours), on n'envoie rien avant le relâchement.
    pub fn poll_save(&self, now: Instant, holding: bool) -> Option<HomePlan> {
        self.sync.due(now, holding, &self.plan)
    }

    /// Modification à envoyer sans attendre le délai de calme (fermeture de la fenêtre).
    pub fn poll_save_now(&self) -> Option<HomePlan> {
        self.sync.due_now(&self.plan)
    }

    pub fn sent(&mut self, request_id: u64, content: HomePlan) {
        self.sync.sent(request_id, content);
    }

    pub fn saved(&mut self, request_id: u64, mut stored: Option<HomePlan>) {
        if let Some(stored) = stored.as_mut() {
            stored.ensure_floor();
        }
        let before = self.plan.clone();
        self.sync.on_saved(request_id, stored, &mut self.plan);
        if self.plan != before {
            self.forget_history();
        }
        self.clamp_floor();
    }

    /// Envoi échoué. `true` si c'était un envoi du plan. Selon la panne, le brouillon reste
    /// (refus du contenu, panne passagère) ou le plan revient à la version du serveur.
    pub fn failed(&mut self, request_id: u64, failure: Failure, now: Instant) -> bool {
        let reverted = matches!(failure, Failure::Rejected);
        let was_ours = self
            .sync
            .on_failed(request_id, failure, now, &mut self.plan);
        if was_ours && reverted {
            self.selection = None;
            self.forget_history();
        }
        self.clamp_floor();
        was_ours
    }

    /// La liaison est coupée : un brouillon est gardé pour la reprise, sinon tout est oublié.
    pub fn suspend(&mut self, now: Instant) {
        if !self.sync.suspend(now) {
            self.reset();
        }
    }

    /// Un envoi est à faire ou en vol (réveil de l'interface).
    pub fn needs_tick(&self) -> bool {
        self.sync.needs_tick(&self.plan)
    }

    /// Ce qu'il faut dire d'un plan qui n'est pas (encore) parti.
    pub fn notice(&self) -> Option<String> {
        self.sync.notice(&self.plan)
    }

    /// Peut-on abandonner le brouillon ?
    pub fn can_revert(&self) -> bool {
        self.sync.can_revert()
    }

    /// Abandonne le brouillon : le plan affiché redevient celui du serveur. `false` si c'est
    /// impossible pour l'instant (envoi en cours, liaison coupée).
    pub fn revert_to_server(&mut self) -> bool {
        if !self.sync.revert(&mut self.plan) {
            return false;
        }
        self.selection = None;
        self.forget_history();
        self.plan.ensure_floor();
        self.clamp_floor();
        true
    }

    /// « Voir l'autre ».
    fn accept_remote(&mut self) {
        self.sync.accept_remote(&mut self.plan);
        self.selection = None;
        self.forget_history();
        self.plan.ensure_floor();
        self.clamp_floor();
    }

    /// Pourquoi le plan affiché ne peut pas être enregistré tel quel (rien ne partira avant
    /// que l'utilisateur agisse), s'il y a lieu.
    pub fn blocked(&self) -> Option<String> {
        self.sync.blocked(&self.plan)
    }

    /// Un autre client a modifié le plan pendant l'édition : un choix attend.
    pub fn conflict_pending(&self) -> bool {
        self.sync.remote().is_some()
    }

    /// Garde de l'affichage : il y a au moins un étage.
    fn repair_floors(&mut self) {
        let before = self.plan.clone();
        self.plan = HomePlan::default();
        self.clamp_floor();
        self.changed(before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pal() -> &'static Palette {
        theme::tokens().palette(true)
    }

    use ostal_client::model::Model;
    use protocol::events::Capabilities;
    use protocol::home::FovShape;
    use protocol::wire::{Metric, WireNode};

    fn device(caps: Capabilities) -> Device {
        Device::new(WireNode {
            node_id: 1,
            name: "Capteur".into(),
            device_name: "Capteur".into(),
            custom_name: None,
            icon: None,
            vendor: None,
            product: None,
            device_types: vec![],
            caps,
            bridge: None,
        })
    }

    #[test]
    fn default_symbols() {
        assert_eq!(
            default_symbol(&device(Capabilities {
                contact: true,
                battery: true,
                ..Default::default()
            })),
            Some(Symbol::Door)
        );
        assert_eq!(
            default_symbol(&device(Capabilities {
                temperature: true,
                ..Default::default()
            })),
            Some(Symbol::Thermometer)
        );
        assert_eq!(
            default_symbol(&device(Capabilities {
                power: true,
                ..Default::default()
            })),
            Some(Symbol::Plug)
        );
        assert_eq!(
            default_symbol(&device(Capabilities {
                cover: true,
                ..Default::default()
            })),
            Some(Symbol::Shutter)
        );
    }

    #[test]
    fn a_shutter_on_an_opening_says_open_closed_or_unknown() {
        const SHUTTER: u64 = protocol::events::EXTENSION_ID_MIN + 1;
        let mut plan = HomePlan::default();
        plan.floors[0].items.push(Item {
            id: 7,
            kind: ItemKind::Decor {
                symbol: Symbol::Window,
                label: "Baie".into(),
            },
            x: 1.0,
            y: 1.0,
            rotation: 0.0,
        });
        let opening = |item: &Item| item.clone();
        assert!(is_opening_item(
            &opening(&plan.floors[0].items[0]),
            &BTreeMap::new()
        ));
        let mut devices = BTreeMap::new();
        // Sans lien : rien à dire.
        assert_eq!(shutter_text(&plan, &devices, 7), None);
        plan.set_shutter(7, Some(SHUTTER));
        // Volet absent (extension éteinte) : état inconnu, le lien reste.
        assert_eq!(
            shutter_text(&plan, &devices, 7).as_deref(),
            Some("Volet : état inconnu")
        );
        let mut shutter = device(Capabilities {
            cover: true,
            cover_position: false,
            ..Default::default()
        });
        shutter.info.node_id = SHUTTER;
        shutter.status = WireStatus::Online;
        shutter.last_seen = Some(1.0);
        devices.insert(SHUTTER, shutter);
        // Jamais commandé : inconnu ; puis le dernier ordre décide.
        assert_eq!(
            shutter_text(&plan, &devices, 7).as_deref(),
            Some("Volet : état inconnu")
        );
        devices
            .get_mut(&SHUTTER)
            .unwrap()
            .apply_reading(Metric::Position, 0.0, 2.0);
        assert_eq!(
            shutter_text(&plan, &devices, 7).as_deref(),
            Some("Volet fermé")
        );
        devices
            .get_mut(&SHUTTER)
            .unwrap()
            .apply_reading(Metric::Position, 100.0, 3.0);
        assert_eq!(
            shutter_text(&plan, &devices, 7).as_deref(),
            Some("Volet ouvert")
        );
        // Volet injoignable (compte refusé) : on ne prétend rien savoir.
        devices.get_mut(&SHUTTER).unwrap().status = WireStatus::Unreachable {
            code: protocol::wire::ErrorCode::Unavailable,
            detail: Some("refusé".into()),
            retry_in_s: 0,
        };
        assert_eq!(
            shutter_text(&plan, &devices, 7).as_deref(),
            Some("Volet : état inconnu")
        );
        // Une caméra ne reçoit pas de volet.
        let camera = Item {
            id: 8,
            kind: ItemKind::Camera {
                camera_id: protocol::wire::CAMERA_ID_MIN,
                fov: 90.0,
                range: 3.0,
                shape: FovShape::Cone,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        assert!(!is_opening_item(&camera, &devices));
    }

    #[test]
    fn cover_look_shows_position_and_motion() {
        let mut devices = BTreeMap::new();
        let mut shutter = device(Capabilities {
            cover: true,
            cover_position: true,
            ..Default::default()
        });
        shutter.status = WireStatus::Online;
        shutter.apply_reading(Metric::Position, 0.0, 0.0);
        devices.insert(1, shutter);
        let item = Item {
            id: 5,
            kind: ItemKind::Device {
                node_id: 1,
                symbol: None,
                opening: None,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        let lk = look(&item, &devices, pal());
        assert_eq!(
            (lk.symbol, lk.value.as_deref()),
            (Some(Symbol::Shutter), Some("Fermé"))
        );
        let d = devices.get_mut(&1).unwrap();
        d.apply_reading(Metric::Position, 65.0, 1.0);
        d.cover_motion = Some(protocol::events::CoverMotion::Opening);
        let lk = look(&item, &devices, pal());
        assert_eq!(
            (lk.fill, lk.value.as_deref()),
            (pal().text_secondary, Some("Ouvert à 65 % ▲"))
        );
    }

    #[test]
    fn a_contact_sensor_is_a_door_or_a_window_open_or_closed() {
        use opening::OpeningIcon::*;
        let mut devices = BTreeMap::new();
        let mut sensor = device(Capabilities {
            contact: true,
            ..Default::default()
        });
        sensor.status = WireStatus::Online;
        devices.insert(1, sensor);
        let item = |opening, symbol| Item {
            id: 5,
            kind: ItemKind::Device {
                node_id: 1,
                symbol,
                opening,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        let icon = |devices: &BTreeMap<u64, Device>, opening, symbol| {
            look(&item(opening, symbol), devices, pal()).opening
        };
        // Pas encore de mesure : neutre. Porte par défaut.
        assert_eq!(icon(&devices, None, None), Some(DoorUnknown));
        devices
            .get_mut(&1)
            .unwrap()
            .apply_reading(Metric::Open, 0.0, 1.0);
        assert_eq!(icon(&devices, None, None), Some(DoorClosed));
        assert_eq!(
            icon(&devices, Some(OpeningKind::Window), None),
            Some(WindowClosed)
        );
        // Un ancien réglage « fenêtre » du plan reste une fenêtre.
        assert_eq!(
            icon(&devices, None, Some(Symbol::Window)),
            Some(WindowClosed)
        );
        devices
            .get_mut(&1)
            .unwrap()
            .apply_reading(Metric::Open, 1.0, 2.0);
        assert_eq!(icon(&devices, None, None), Some(DoorOpen));
        assert_eq!(
            icon(&devices, Some(OpeningKind::Window), None),
            Some(WindowOpen)
        );
        // Injoignable (ou jamais joint) : la dernière mesure ne vaut plus rien, icône neutre,
        // jamais une porte orange à côté de « injoignable ».
        devices.get_mut(&1).unwrap().status = WireStatus::Unreachable {
            code: protocol::wire::ErrorCode::DeviceUnreachable,
            detail: None,
            retry_in_s: 5,
        };
        assert_eq!(icon(&devices, None, None), Some(DoorUnknown));
        assert_eq!(
            icon(&devices, Some(OpeningKind::Window), None),
            Some(WindowUnknown)
        );
        devices.get_mut(&1).unwrap().status = WireStatus::Connecting;
        assert!(devices[&1].last_seen.is_none());
        assert_eq!(icon(&devices, None, None), Some(DoorUnknown));
        devices.get_mut(&1).unwrap().status = WireStatus::Online;
        assert_eq!(icon(&devices, None, None), Some(DoorOpen));
        // Un appareil qui n'est pas un capteur d'ouverture garde son pictogramme.
        devices.insert(2, device(Capabilities::default()));
        let other = Item {
            kind: ItemKind::Device {
                node_id: 2,
                symbol: None,
                opening: Some(OpeningKind::Window),
            },
            ..item(None, None)
        };
        assert_eq!(look(&other, &devices, pal()).opening, None);
    }

    #[test]
    fn device_look_follows_live_state() {
        let mut devices = BTreeMap::new();
        let mut door = device(Capabilities {
            contact: true,
            battery: true,
            ..Default::default()
        });
        door.status = WireStatus::Online;
        door.apply_reading(Metric::Open, 1.0, 1.0);
        door.apply_reading(Metric::BatteryLow, 1.0, 1.0);
        devices.insert(1, door);
        let item = Item {
            id: 5,
            kind: ItemKind::Device {
                node_id: 1,
                symbol: None,
                opening: None,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        let lk = look(&item, &devices, pal());
        assert_eq!(
            (lk.symbol, lk.fill, lk.value.as_deref(), lk.battery_low),
            (Some(Symbol::Door), pal().warn, Some("Ouverte"), true)
        );

        devices
            .get_mut(&1)
            .unwrap()
            .apply_reading(Metric::Open, 0.0, 2.0);
        assert_eq!(look(&item, &devices, pal()).fill, pal().text_secondary);

        devices.get_mut(&1).unwrap().status = WireStatus::Unreachable {
            code: protocol::wire::ErrorCode::DeviceUnreachable,
            detail: Some("x".into()),
            retry_in_s: 5,
        };
        let lk = look(&item, &devices, pal());
        assert_eq!(
            (lk.fill, lk.value.as_deref()),
            (pal().text_secondary, Some("ne répond plus"))
        );

        // L'icône de l'appareil prime sur un ancien pictogramme propre au plan.
        devices.get_mut(&1).unwrap().info.icon = Some(Symbol::Light);
        let legacy = Item {
            id: 7,
            kind: ItemKind::Device {
                node_id: 1,
                symbol: Some(Symbol::Window),
                opening: None,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        assert_eq!(look(&legacy, &devices, pal()).symbol, Some(Symbol::Light));

        // Pictogramme choisi par l'utilisateur, appareil inconnu.
        let window = Item {
            id: 6,
            kind: ItemKind::Device {
                node_id: 99,
                symbol: Some(Symbol::Window),
                opening: None,
            },
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
        };
        let lk = look(&window, &devices, pal());
        assert_eq!(
            (lk.symbol, lk.name.as_str(), lk.value.as_deref()),
            (Some(Symbol::Window), "Appareil inconnu", None)
        );
    }

    fn online(mut d: Device, id: u64) -> Device {
        d.info.node_id = id;
        d.status = WireStatus::Online;
        d.last_seen = Some(1.0);
        d
    }

    fn at(id: u64, node_id: u64, x: f32) -> Item {
        Item {
            id,
            kind: ItemKind::Device {
                node_id,
                symbol: None,
                opening: None,
            },
            x,
            y: 1.0,
            rotation: 0.0,
        }
    }

    fn salon_plan(items: Vec<Item>) -> (HomePlan, Room) {
        let room = Room {
            id: 1,
            name: "Salon".into(),
            x: 0.0,
            y: 0.0,
            w: 5.0,
            h: 4.0,
        };
        let mut plan = HomePlan::default();
        plan.floors[0].rooms.push(room.clone());
        plan.floors[0].items = items;
        (plan, room)
    }

    fn thermometer(id: u64, celsius: f64) -> Device {
        let mut d = online(
            device(Capabilities {
                temperature: true,
                ..Default::default()
            }),
            id,
        );
        d.apply_reading(Metric::Temperature, celsius, 0.0);
        d
    }

    #[test]
    fn a_room_is_tinted_by_the_average_of_its_sensors() {
        let mut devices = BTreeMap::new();
        devices.insert(1, thermometer(1, 20.0));
        devices.insert(2, thermometer(2, 22.0));
        let mut door = online(
            device(Capabilities {
                contact: true,
                ..Default::default()
            }),
            3,
        );
        door.apply_reading(Metric::Open, 1.0, 0.0);
        devices.insert(3, door);
        // Un capteur hors de la pièce ne compte pas.
        devices.insert(4, thermometer(4, 30.0));
        let (plan, room) = salon_plan(vec![
            at(10, 1, 1.0),
            at(11, 2, 2.0),
            at(12, 3, 3.0),
            at(13, 4, 9.0),
        ]);
        let averages = room_temperatures(&plan, &devices);
        assert_eq!(averages.len(), 1);
        assert_eq!(averages[&(plan.floors[0].id, room.id)], 21.0);
        assert_eq!(
            room_openings(&room, &plan.floors[0].items, &devices).as_deref(),
            Some("1 ouverte")
        );
        assert_eq!(room_openings(&room, &[], &devices), None);
        // 21 °C tombe sur le palier de 20 ou de 22 : jamais le gris des pièces sans capteur.
        let p = pal();
        assert_ne!(theme::temperature_fill(p, Some(21.0)), p.no_sensor);
    }

    #[test]
    fn an_unreachable_sensor_does_not_count_and_a_room_without_sensor_stays_grey() {
        let mut devices = BTreeMap::new();
        devices.insert(1, thermometer(1, 20.0));
        let mut lost = thermometer(2, 30.0);
        lost.status = WireStatus::Unreachable {
            code: protocol::wire::ErrorCode::DeviceUnreachable,
            detail: None,
            retry_in_s: 5,
        };
        devices.insert(2, lost);
        let (plan, room) = salon_plan(vec![at(10, 1, 1.0), at(11, 2, 2.0)]);
        let key = (plan.floors[0].id, room.id);
        assert_eq!(room_temperatures(&plan, &devices)[&key], 20.0);

        // Le seul capteur devient injoignable : plus de moyenne, la pièce est grise.
        devices.remove(&1);
        assert!(room_temperatures(&plan, &devices).is_empty());
        let p = pal();
        assert_eq!(theme::temperature_fill(p, None), p.no_sensor);
        // Jamais joint (en connexion, sans dernière communication) : ne compte pas non plus.
        let mut fresh = thermometer(5, 25.0);
        fresh.status = WireStatus::Connecting;
        fresh.last_seen = None;
        devices.insert(5, fresh);
        let (plan, _) = salon_plan(vec![at(10, 5, 1.0)]);
        assert!(room_temperatures(&plan, &devices).is_empty());
    }

    #[test]
    fn the_room_tint_uses_the_step_colour_of_the_average() {
        let p = pal();
        let stops = &theme::tokens().temperature.stops;
        assert_eq!(theme::temperature_color(p, Some(16.0)), stops[0].color);
        assert_eq!(theme::temperature_color(p, Some(23.4)), stops[4].color);
        // Le même aplat, à peine plus froid, change de palier : paliers de 2 °C.
        assert_ne!(
            theme::temperature_color(p, Some(18.9)),
            theme::temperature_color(p, Some(19.1)),
        );
    }

    #[test]
    fn the_plan_is_fitted_again_when_the_canvas_width_changes() {
        use canvas::width_changed;
        assert!(width_changed(0.0, 1180.0), "première image");
        assert!(width_changed(1180.0, 720.0), "le panneau s'ouvre");
        assert!(width_changed(720.0, 1180.0), "le panneau se ferme");
        assert!(
            !width_changed(1180.0, 1180.4),
            "pas de recadrage pour un demi-pixel"
        );
        // La fenêtre de modification a son propre cadrage et son étage, ceux de la vue ne
        // bougent pas.
        let mut view = PlanView::new();
        view.view.fit_pending = false;
        view.add_floor();
        view.open_editor();
        assert!(view.editor.fit_pending && !view.view.fit_pending);
        assert_eq!((view.view.floor, view.editor.floor), (0, 0));
    }

    /// ⌘Z et ⇧⌘Z : chaque modification se défait ; une version venue d'ailleurs vide
    /// l'historique.
    #[test]
    fn plan_changes_can_be_undone_and_redone() {
        let mut view = PlanView::new();
        view.on_server(HomePlan::default());
        assert!(!view.can_undo() && !view.can_redo());
        view.add_room();
        let id = view.floor_id().expect("étage");
        view.set_floor_name(id, "Bas");
        view.selection = view.plan.floors[0]
            .rooms
            .first()
            .map(|r| Selection::Room(r.id));
        view.delete_selection();
        assert!(view.plan.floors[0].rooms.is_empty() && view.editing());
        view.undo();
        assert_eq!(view.plan.floors[0].rooms.len(), 1, "la pièce revient");
        view.undo();
        assert_eq!(view.floor_name().as_deref(), Some("Rez-de-chaussée"));
        view.redo();
        assert_eq!(view.floor_name().as_deref(), Some("Bas"));
        assert!(view.can_redo());
        view.add_floor();
        assert!(
            !view.can_redo(),
            "une nouvelle modification oublie le rétabli"
        );
        view.delete_floor();
        assert_eq!(view.plan.floors.len(), 1);
        view.undo();
        assert_eq!(view.plan.floors.len(), 2, "un étage supprimé revient");
        // Supprimer depuis la colonne, puis le constat en fin de dessin : un seul ⌘Z.
        let mut view = PlanView::new();
        view.add_room();
        view.forget_history();
        view.selection = view.plan.floors[0]
            .rooms
            .first()
            .map(|r| Selection::Room(r.id));
        let before = view.plan.clone();
        view.delete_selection();
        view.remember(before);
        view.undo();
        assert_eq!(view.plan.floors[0].rooms.len(), 1);
        assert!(!view.can_undo());
        // Sans modification en attente, la version du serveur remplace tout.
        let mut view = PlanView::new();
        view.add_room();
        view.revert_to_server();
        let mut other = HomePlan::default();
        other.floors[0].name = "Ailleurs".into();
        let mut view2 = PlanView::new();
        view2.on_server(HomePlan::default());
        view2.undo.push(HomePlan::default());
        view2.on_server(other);
        assert!(!view2.can_undo());
    }

    #[test]
    fn a_shutter_is_a_discreet_grey_and_labels_follow_the_discreet_rule() {
        let mut devices = BTreeMap::new();
        let mut shutter = online(
            device(Capabilities {
                cover: true,
                cover_position: true,
                ..Default::default()
            }),
            1,
        );
        shutter.apply_reading(Metric::Position, 65.0, 1.0);
        devices.insert(1, shutter);
        let lk = look(&at(5, 1, 0.0), &devices, pal());
        assert!(lk.discreet);
        assert_eq!(lk.fill, pal().text_secondary, "plus de bleu vif");
        assert_eq!(lk.value_color, pal().text_secondary);
        // Un thermomètre n'est pas discret : son étiquette reste visible, à une décimale.
        let mut t = thermometer(2, 20.86);
        t.apply_reading(Metric::Humidity, 49.0, 1.0);
        devices.insert(2, t);
        let lk = look(&at(6, 2, 0.0), &devices, pal());
        assert!(!lk.discreet);
        assert_eq!(lk.value.as_deref(), Some("20,9 °C · 49 %"));
    }

    #[test]
    fn the_tint_follows_the_displayed_rounded_average() {
        let mut devices = BTreeMap::new();
        devices.insert(1, thermometer(1, 18.96));
        devices.insert(2, thermometer(2, 18.96));
        let (plan, room) = salon_plan(vec![at(10, 1, 1.0), at(11, 2, 2.0)]);
        let key = (plan.floors[0].id, room.id);
        // 18,96 est écrit « 19,0 » : la teinte est celle de 19,0, pas de 18,96.
        assert_eq!(room_temperatures(&plan, &devices)[&key], 19.0);
    }

    #[test]
    fn a_plan_with_a_bad_camera_value_is_never_sent() {
        let mut plan = HomePlan::default();
        assert_eq!(plan_problem(&plan), None);
        let with = |fov: f32, range: f32, rotation: f32| {
            let mut plan = HomePlan::default();
            plan.floors[0].items.push(Item {
                id: 1,
                kind: ItemKind::Camera {
                    camera_id: 5,
                    fov,
                    range,
                    shape: FovShape::Cone,
                },
                x: 0.0,
                y: 0.0,
                rotation,
            });
            plan
        };
        assert_eq!(plan_problem(&with(90.0, 3.0, 0.0)), None);
        assert_eq!(plan_problem(&with(180.0, 50.0, 359.9)), None);
        assert!(plan_problem(&with(5.0, 3.0, 0.0))
            .unwrap()
            .contains("ouverture"));
        assert!(plan_problem(&with(90.0, 51.0, 0.0))
            .unwrap()
            .contains("portée"));
        assert!(plan_problem(&with(90.0, 0.1, 0.0)).is_some());
        assert!(plan_problem(&with(f32::NAN, 3.0, 0.0)).is_some());
        assert!(plan_problem(&with(90.0, 3.0, 360.0)).is_some());
        plan.floors.clear();
        assert!(plan_problem(&plan).is_some());
    }

    fn camera_item(id: u64, camera_id: u64, x: f32, rotation: f32) -> Item {
        Item {
            id,
            kind: ItemKind::camera(camera_id),
            x,
            y: 1.0,
            rotation,
        }
    }

    fn camera_view(id: u64, name: &str, status: protocol::wire::CameraStatus) -> CameraView {
        CameraView {
            id,
            name: name.into(),
            status,
            has_sub_stream: false,
            stream: None,
            emplacement: Default::default(),
            modes: Default::default(),
        }
    }

    #[test]
    fn camera_look_follows_status_and_greys_out_orphans() {
        let cam = protocol::wire::CAMERA_ID_MIN + 1;
        let item = camera_item(5, cam, 1.0, 0.0);
        let mut cameras = vec![camera_view(
            cam,
            "Entrée",
            protocol::wire::CameraStatus::Online,
        )];
        let lk = camera_look(&item, &cameras, pal());
        assert_eq!(
            (lk.name.as_str(), lk.value.as_deref(), lk.fill),
            ("Entrée", None, pal().ok)
        );
        cameras[0].status = protocol::wire::CameraStatus::Unreachable {
            problem: protocol::wire::CameraProblem::Unreachable,
            detail: None,
            since: None,
        };
        let lk = camera_look(&item, &cameras, pal());
        assert_eq!(
            (lk.value.as_deref(), lk.fill),
            (Some("ne répond plus"), pal().error)
        );
        cameras[0].status = protocol::wire::CameraStatus::Unknown;
        assert_eq!(
            camera_look(&item, &cameras, pal()).value.as_deref(),
            Some("état inconnu")
        );
        // Caméra supprimée du serveur : grisée, nommée comme telle, rien à ouvrir.
        let lk = camera_look(&item, &[], pal());
        assert_eq!(lk.name, "Caméra supprimée");
        assert_eq!(lk.fill, pal().text_secondary);
    }

    #[test]
    fn the_plan_draws_and_selects_cameras_including_orphans() {
        let cam = protocol::wire::CAMERA_ID_MIN + 1;
        let gone = protocol::wire::CAMERA_ID_MIN + 2;
        let model = Model {
            cameras: vec![camera_view(
                cam,
                "Entrée",
                protocol::wire::CameraStatus::Online,
            )],
            ..Model::default()
        };
        let mut view = PlanView::new();
        let mut plan = HomePlan::default();
        plan.floors[0].rooms.push(Room {
            id: 2,
            name: "Salon".into(),
            x: 0.0,
            y: 0.0,
            w: 5.0,
            h: 4.0,
        });
        plan.floors[0].items.push(camera_item(5, cam, 1.0, 45.0));
        plan.floors[0].items.push(camera_item(6, gone, 3.0, 300.0));
        view.on_server(plan);
        let ctx = egui::Context::default();
        let run = |view: &mut PlanView, edit: bool| {
            ctx.run_ui(egui::RawInput::default(), |ui| {
                if edit {
                    let _ = view.show_editor(ui, &model);
                } else {
                    let _ = view.show_view(ui, &model, &Default::default(), None);
                }
            })
            .textures_delta
            .clear();
        };
        // Consultation : dessin sans panique.
        run(&mut view, false);
        // Modification : la caméra sélectionnée a ses poignées, l'orpheline aussi (à retirer).
        view.open_editor();
        for id in [5, 6] {
            view.selection = Some(Selection::Item(id));
            run(&mut view, true);
            let (sel, _, rot, range_px) = view
                .editor
                .selected_camera(
                    &view.plan,
                    view.selection,
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(400.0)),
                )
                .unwrap();
            assert_eq!(sel, id);
            assert!(rot > 0.0 && range_px > 0.0);
        }
        // Une pièce sélectionnée n'a pas de poignée de caméra.
        view.selection = Some(Selection::Room(2));
        assert!(view
            .editor
            .selected_camera(&view.plan, view.selection, egui::Rect::ZERO)
            .is_none());
        assert!(!view.editing(), "dessiner ne modifie rien");
        // La caméra posée est dans la pièce (même règle que pour les appareils).
        assert_eq!(
            view.plan().camera_room(cam).map(|r| r.name.as_str()),
            Some("Salon")
        );
    }
}
