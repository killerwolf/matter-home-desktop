//! Onglet « Caméras » : la mosaïque de toutes les caméras, et la vue détaillée d'une seule.
//!
//! Règles de charge (voir `docs/cameras-contrat.md` et le ticket n° 7) :
//! - la mosaïque ne lit que le **flux réduit** ; une caméra sans flux réduit n'ouvre **rien**
//!   (une Aqara G100 ne tient pas trois canaux à la fois) : sa tuile invite à ouvrir la caméra ;
//! - une tuile n'appelle `player` que si elle est à l'écran (zone de défilement comprise) et dans
//!   la limite de [`MAX_LIVE_TILES`] : ne plus appeler `player` coupe la connexion ;
//! - une caméra qui n'est pas « joignable » n'ouvre aucun flux : on ne harcèle pas une caméra
//!   injoignable.
//!
//! L'état de la page (caméra ouverte, qualité haute demandée) vit dans la mémoire d'egui, pour ne
//! rien ajouter à l'application : il disparaît avec la caméra (supprimée) ou la session. Le retour
//! (« ‹ Caméras », Échap) et le nom de la caméra en grand sont dans la barre de la fenêtre.

use eframe::egui::{self, RichText};
use protocol::home::HomePlan;
use protocol::mode::HomeMode;
use protocol::wire::{CameraStatus, CameraView, StreamKind};

use super::camera_text::{off_text, offline_since_now, problem_text, since_now};
use super::player::{is_active, player_compact};
use super::theme;
use ostal_client::model::Model;

/// Nombre maximal de tuiles qui lisent un flux en même temps (le décodage se fait sur le client,
/// et chaque flux ouvre une connexion côté serveur). Les suivantes montrent une image d'attente.
/// Le serveur ne garde qu'une session par (caméra, flux) ; la limite borne donc le nombre de caméras
/// distinctes lues à la fois (une Aqara G100 tolère environ deux canaux RTSP).
pub const MAX_LIVE_TILES: usize = 4;

/// Largeur minimale d'une tuile.
const TILE_MIN_WIDTH: f32 = 260.0;
const TILE_GAP: f32 = 10.0;
/// Nom de la pièce quand la caméra n'est posée dans aucune (tests : la vignette n'écrit rien).
#[cfg(test)]
pub const NO_ROOM: &str = "Sans pièce";

/// État de la page : la caméra ouverte en grand et le flux demandé.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct PageState {
    open: Option<u64>,
    main: bool,
}

/// Ouvre une caméra en grand (plan, ligne d'alerte, option `--camera`).
pub fn open(ctx: &egui::Context, id: u64) {
    open_as(ctx, id, false);
}

/// La même, en qualité haute (menu au clic droit).
pub fn open_high(ctx: &egui::Context, id: u64) {
    open_as(ctx, id, true);
}

fn open_as(ctx: &egui::Context, id: u64, main: bool) {
    ctx.data_mut(|d| {
        d.insert_temp(
            page_id(),
            PageState {
                open: Some(id),
                main,
            },
        )
    });
}

/// La caméra ouverte en grand : (identifiant, nom), tant qu'elle existe.
pub fn opened(ctx: &egui::Context, model: &Model) -> Option<(u64, String)> {
    let state: PageState = ctx.data_mut(|d| d.get_temp(page_id()))?;
    let camera = model.camera(state.open?)?;
    Some((camera.id, camera.name.clone()))
}

/// Retour à la mosaïque.
pub fn close(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(page_id(), PageState::default()));
}

/// La caméra ouverte en grand : (qualité haute, elle a aussi une vidéo allégée).
pub fn quality(ctx: &egui::Context, model: &Model) -> Option<(bool, bool)> {
    let state: PageState = ctx.data_mut(|d| d.get_temp(page_id()))?;
    let camera = model.camera(state.open?)?;
    Some((
        detail_stream(camera, state.main) == StreamKind::Main,
        camera.has_sub_stream,
    ))
}

/// Passe la caméra ouverte de la qualité haute à la vidéo allégée, ou l'inverse.
pub fn toggle_quality(ctx: &egui::Context, model: &Model) {
    if let Some((high, _)) = quality(ctx, model) {
        ctx.data_mut(|d| {
            let state: &mut PageState = d.get_temp_mut_or_default(page_id());
            state.main = !high;
        });
    }
}

fn page_id() -> egui::Id {
    egui::Id::unique("cameras-page-state")
}

/// Ce que montre la zone vidéo d'une tuile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileVideo {
    /// Lire ce flux (toujours le réduit dans la mosaïque).
    Live(StreamKind),
    /// Pas de flux réduit : on n'ouvre pas le principal pour une mosaïque.
    NoSubStream,
    /// Caméra injoignable ou pas encore vérifiée : aucune connexion.
    NotOnline,
}

/// Choix du flux d'une tuile, selon l'état de la caméra.
pub fn tile_video(camera: &CameraView) -> TileVideo {
    if !matches!(camera.status, CameraStatus::Online) {
        TileVideo::NotOnline
    } else if camera.has_sub_stream {
        TileVideo::Live(StreamKind::Sub)
    } else {
        TileVideo::NoSubStream
    }
}

/// Le flux qu'une tuile lit : **toujours le réduit** (jamais le principal, trop lourd pour une
/// mosaïque), et rien si la caméra n'en a pas.
pub fn tile_stream(camera: &CameraView) -> Option<StreamKind> {
    camera.has_sub_stream.then_some(StreamKind::Sub)
}

/// Une pièce et ses caméras, triées par nom.
#[derive(Debug, PartialEq)]
pub struct Group<'a> {
    /// `None` : « Sans pièce ».
    pub room: Option<String>,
    pub cameras: Vec<&'a CameraView>,
}

impl Group<'_> {
    #[cfg(test)]
    pub fn title(&self) -> &str {
        self.room.as_deref().unwrap_or(NO_ROOM)
    }
}

/// Regroupe par pièce (ordre alphabétique, sans accent ni casse), puis par nom ; « Sans pièce »
/// en dernier. La pièce vient du plan : l'objet « caméra » posé dans une pièce.
pub fn group_cameras<'a>(cameras: &'a [CameraView], plan: &HomePlan) -> Vec<Group<'a>> {
    let mut groups: Vec<Group<'a>> = Vec::new();
    for camera in cameras {
        let room = plan.camera_room(camera.id).map(|r| r.name.clone());
        match groups.iter_mut().find(|g| g.room == room) {
            Some(group) => group.cameras.push(camera),
            None => groups.push(Group {
                room,
                cameras: vec![camera],
            }),
        }
    }
    for group in &mut groups {
        group
            .cameras
            .sort_by_cached_key(|c| (sort_key(&c.name), c.id));
    }
    groups.sort_by_cached_key(|g| (g.room.is_none(), g.room.as_deref().map(sort_key)));
    groups
}

fn sort_key(name: &str) -> String {
    name.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Nombre de colonnes pour une largeur donnée (au moins une).
pub fn columns_for(width: f32) -> usize {
    (((width + TILE_GAP) / (TILE_MIN_WIDTH + TILE_GAP)).floor() as usize).max(1)
}

/// Vrai si la tuile est (au moins en partie) dans la zone visible.
pub fn tile_visible(clip: egui::Rect, tile: egui::Rect) -> bool {
    clip.intersects(tile)
}

/// Une tuile veut un flux si sa caméra est joignable et en a un réduit, ou si elle en lisait déjà
/// un (la caméra devient injoignable : le serveur reprend tout seul, la tuile continue de
/// l'afficher et le message du lecteur dit ce qui se passe).
fn tile_wants_stream(ctx: &egui::Context, camera: &CameraView, off: bool) -> bool {
    !off && matches!(tile_video(camera), TileVideo::Live(_))
        || tile_stream(camera).is_some_and(|kind| is_active(ctx, camera.id, kind))
}

/// Décide, parmi les tuiles de l'image, lesquelles lisent vraiment un flux : celles qui en ont
/// un à lire (`wants`), sont visibles, dans la limite de `max`, dans l'ordre d'affichage.
pub fn live_slots(tiles: &[(bool, bool)], max: usize) -> Vec<bool> {
    let mut used = 0;
    tiles
        .iter()
        .map(|&(wants, visible)| {
            let live = wants && visible && used < max;
            if live {
                used += 1;
            }
            live
        })
        .collect()
}

/// `detail` redit le motif `problem` : ses trois premiers mots s'y trouvent déjà.
fn repeats(detail: &str, problem: &str) -> bool {
    let lead: Vec<&str> = problem.split_whitespace().take(3).collect();
    !lead.is_empty()
        && detail
            .to_lowercase()
            .contains(&lead.join(" ").to_lowercase())
}

/// État d'une caméra : (mot, détail éventuel montré au survol du direct).
pub fn status_text(status: &CameraStatus) -> (&'static str, Option<String>) {
    match status {
        CameraStatus::Online => ("Répond", None),
        CameraStatus::Unreachable {
            problem,
            detail,
            since,
        } => {
            let mut text = since.map_or_else(|| "Ne répond plus".to_string(), offline_since_now);
            text.push_str(&format!(" : {}", problem_text(*problem)));
            // Le détail du serveur répète souvent le motif : on ne le dit qu'une fois.
            if let Some(detail) = detail
                .as_deref()
                .filter(|d| !d.is_empty() && !repeats(d, problem_text(*problem)))
            {
                text.push_str(&format!(" ({detail})"));
            }
            ("Ne répond plus", Some(text))
        }
        CameraStatus::Off => ("Arrêtée", None),
        CameraStatus::Unknown => ("Inconnu", None),
    }
}

/// « H264 · 1920×1080 », ou « H264 », ou rien (au survol du direct).
pub fn stream_summary(camera: &CameraView) -> Option<String> {
    let info = camera.stream.as_ref()?;
    let codec = info.codec.to_uppercase();
    Some(match (info.width, info.height) {
        (Some(w), Some(h)) => format!("{codec} · {w}×{h}"),
        _ => codec,
    })
}

/// Texte de la zone vidéo quand rien n'est lu.
fn placeholder_text(video: TileVideo, camera: &CameraView, capped: bool) -> String {
    match video {
        TileVideo::NoSubStream => "Ouvrez la caméra pour voir le direct".into(),
        TileVideo::NotOnline => match &camera.status {
            CameraStatus::Off => "Arrêtée dans ce mode".into(),
            CameraStatus::Unknown => "Vérification en cours…".into(),
            _ => "Ne répond plus".into(),
        },
        TileVideo::Live(_) if capped => {
            format!("{MAX_LIVE_TILES} directs au maximum : ouvrez la caméra")
        }
        TileVideo::Live(_) => "Hors de l'écran".into(),
    }
}

/// Ce que choisit le menu d'une caméra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Open,
    Quality,
    Events,
}

/// Le menu au clic droit (`archi.md` § 5) : « Voir en grand » (mosaïque), « Qualité haute »,
/// « Événements ». `high` : coché ; une caméra sans vidéo allégée n'a que la qualité haute.
fn camera_menu(
    response: &egui::Response,
    camera: &CameraView,
    high: bool,
    tile: bool,
) -> Option<Choice> {
    let mut choice = None;
    response.context_menu(|ui| {
        ui.set_min_width(190.0);
        if tile && ui.button("Voir en grand").clicked() {
            choice = Some(Choice::Open);
        }
        let mut item = ui
            .add_enabled(
                camera.has_sub_stream,
                egui::Button::selectable(high || !camera.has_sub_stream, "Qualité haute"),
            )
            .on_disabled_hover_text("Cette caméra n'a qu'une vidéo, en haute qualité.");
        if ostal_client::net::stream::is_remote() {
            item = item.on_hover_text("À distance, la qualité haute est lourde.");
        }
        if item.clicked() {
            choice = Some(Choice::Quality);
        }
        if ui.button("Événements").clicked() {
            choice = Some(Choice::Events);
        }
        if choice.is_some() {
            ui.close();
        }
    });
    choice
}

/// Dessine la page. `plan` donne l'ordre des caméras (par pièce). Rend `true` quand le menu d'une
/// caméra demande les événements.
pub fn show(ui: &mut egui::Ui, model: &Model, plan: &HomePlan) -> bool {
    let id = page_id();
    let mut state: PageState = ui.data_mut(|d| d.get_temp(id)).unwrap_or_default();
    // Une caméra supprimée pendant qu'on la regarde : retour à la mosaïque.
    if state.open.is_some_and(|c| model.camera(c).is_none()) {
        state = PageState::default();
    }
    let before = state;
    let events = match state.open.and_then(|c| model.camera(c)) {
        Some(camera) => detail(ui, model, camera, &mut state),
        None => mosaic(ui, model, plan, &mut state),
    };
    ui.data_mut(|d| d.insert_temp(id, state));
    // La barre (nom, « ‹ Caméras ») est dessinée avant la page : elle suit à l'image suivante.
    if state != before {
        ui.ctx().request_repaint();
    }
    events
}

fn empty_state(ui: &mut egui::Ui) {
    ui.add_space((ui.available_height() / 2.0 - 30.0).max(24.0));
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Aucune caméra").strong());
        ui.add_space(6.0);
        ui.label(
            RichText::new("Elles s'ajoutent dans Ostal Server.")
                .color(theme::palette(ui).text_secondary),
        );
    });
}

/// Les caméras dans l'ordre des pièces.
fn flatten<'a>(groups: &[Group<'a>]) -> Vec<&'a CameraView> {
    groups
        .iter()
        .flat_map(|g| g.cameras.iter().copied())
        .collect()
}

fn mosaic(ui: &mut egui::Ui, model: &Model, plan: &HomePlan, state: &mut PageState) -> bool {
    if model.cameras.is_empty() {
        empty_state(ui);
        return false;
    }
    let groups = group_cameras(&model.cameras, plan);
    let cameras = flatten(&groups);
    let mut events = false;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = TILE_GAP;
            let width = ui.available_width();
            let columns = columns_for(width);
            let tile_w = ((width - TILE_GAP * (columns as f32 - 1.0)) / columns as f32).floor();
            let tile_h = (tile_w * 9.0 / 16.0).round();
            let clip = ui.clip_rect();
            let mut live_budget = MAX_LIVE_TILES;
            for row in cameras.chunks(columns) {
                let (row_rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, tile_h), egui::Sense::hover());
                // Visibilité de toute la rangée d'abord : le plafond se partage dans l'ordre.
                let rects: Vec<egui::Rect> = (0..row.len())
                    .map(|i| {
                        egui::Rect::from_min_size(
                            row_rect.min + egui::vec2(i as f32 * (tile_w + TILE_GAP), 0.0),
                            egui::vec2(tile_w, tile_h),
                        )
                    })
                    .collect();
                let wants: Vec<(bool, bool)> = row
                    .iter()
                    .zip(&rects)
                    .map(|(c, r)| {
                        (
                            tile_wants_stream(ui.ctx(), c, model.camera_is_off(c.id)),
                            tile_visible(clip, *r),
                        )
                    })
                    .collect();
                let live = live_slots(&wants, live_budget);
                live_budget -= live.iter().filter(|l| **l).count();
                for (i, camera) in row.iter().enumerate() {
                    // « Qualité haute » ouvre la caméra : la mosaïque ne lit jamais la
                    // vidéo principale.
                    match tile(ui, model, camera, rects[i], live[i], wants[i].1) {
                        Some(choice @ (Choice::Open | Choice::Quality)) => {
                            *state = PageState {
                                open: Some(camera.id),
                                main: choice == Choice::Quality,
                            };
                        }
                        Some(Choice::Events) => events = true,
                        None => {}
                    }
                }
            }
        });
    events
}

/// Les lignes écrites au milieu d'une tuile : (texte, en orange). Rien quand une image est là.
fn tile_lines(
    mode: HomeMode,
    camera: &CameraView,
    off: bool,
    picture: bool,
    still_notice: Option<String>,
) -> Vec<(String, bool)> {
    if off {
        return vec![(off_text(mode), false)];
    }
    if picture {
        return Vec::new();
    }
    if let CameraStatus::Unreachable { since, .. } = &camera.status {
        let mut lines = vec![("Ne répond plus".to_string(), true)];
        lines.extend(since.map(|s| (since_now(s), false)));
        return lines;
    }
    let video = tile_video(camera);
    let capped = matches!(video, TileVideo::Live(_));
    let text = still_notice.unwrap_or_else(|| placeholder_text(video, camera, capped));
    vec![(text, false)]
}

/// Une tuile : l'image, et le nom posé dessus. Une caméra qui ne répond plus est cernée d'orange.
fn tile(
    ui: &mut egui::Ui,
    model: &Model,
    camera: &CameraView,
    rect: egui::Rect,
    live: bool,
    visible: bool,
) -> Option<Choice> {
    if !visible {
        // Hors de l'écran : on ne dessine rien et on n'appelle pas `player`.
        return None;
    }
    let response = ui.interact(
        rect,
        ui.scope_id().with(("camera-tile", camera.id)),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            format!("{} : {}", camera.name, status_text(&camera.status).0),
        )
    });
    // Éteinte dans le mode actuel : ni flux ni image fixe (le serveur les refuserait).
    let off = model.camera_is_off(camera.id);
    let stream = tile_stream(camera).filter(|_| live && !off);
    // Pas de flux lu dans cette tuile (pas de flux réduit, ou au-delà de `MAX_LIVE_TILES`) mais la
    // caméra répond : image fixe du serveur, rafraîchie toutes les 20 s (ticket n° 12).
    let still = !off && stream.is_none() && matches!(camera.status, CameraStatus::Online);
    let has_still = still && super::snapshot::poll(ui.ctx(), camera.id);
    let notice = still
        .then(|| super::snapshot::notice(ui.ctx(), camera.id))
        .flatten();
    let picture = stream.is_some() || has_still;
    let lines = tile_lines(model.mode, camera, off, picture, notice);

    let t = theme::tokens();
    let p = *theme::palette(ui);
    // Sur le fond sombre des vidéos, l'orange du thème sombre, quel que soit le thème.
    let warn = t.palette(true).warn;
    let radius = egui::CornerRadius::same(t.radius.md);
    ui.painter().rect_filled(rect, radius, p.video_bg);
    let mut y = rect.center().y - 9.0 * lines.len() as f32;
    for (text, orange) in &lines {
        let color = if *orange { warn } else { p.video_text };
        let mut job = egui::text::LayoutJob::single_section(
            text.clone(),
            egui::TextFormat::simple(egui::FontId::proportional(t.font.size.body - 1.0), color),
        );
        job.wrap.max_width = rect.width() - 2.0 * t.space.md;
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        let height = galley.size().y;
        ui.painter()
            .galley(egui::pos2(rect.center().x, y), galley, color);
        y += height + 2.0;
    }
    if let Some(kind) = stream {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            player_compact(ui, model, camera.id, kind);
        });
    } else if has_still {
        super::snapshot::paint(ui, camera.id, rect, radius);
    }
    name_badge(ui, rect, &camera.name);
    let outline = if response.hovered() || response.has_focus() {
        Some(egui::Stroke::new(1.5, p.accent_text))
    } else {
        matches!(camera.status, CameraStatus::Unreachable { .. })
            .then(|| egui::Stroke::new(1.0, warn))
    };
    if let Some(stroke) = outline {
        ui.painter()
            .rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let chosen = camera_menu(&response, camera, false, true);
    chosen.or_else(|| response.clicked().then_some(Choice::Open))
}

/// Le nom de la caméra, en bas à gauche de l'image, sur un fond sombre.
fn name_badge(ui: &egui::Ui, rect: egui::Rect, name: &str) {
    let mut job = egui::text::LayoutJob::single_section(
        name.to_owned(),
        egui::TextFormat::simple(
            egui::FontId::proportional(theme::tokens().font.size.body),
            egui::Color32::WHITE,
        ),
    );
    job.wrap.max_width = (rect.width() - 32.0).max(20.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let size = galley.size() + egui::vec2(16.0, 4.0);
    let badge = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 8.0, rect.bottom() - 8.0 - size.y),
        size,
    );
    ui.painter()
        .rect_filled(badge, 5.0, egui::Color32::from_black_alpha(180));
    ui.painter().galley(
        badge.min + egui::vec2(8.0, 2.0),
        galley,
        egui::Color32::WHITE,
    );
}

/// Zone vidéo du lecteur (16:9), en px.
pub const PLAYER_W: f32 = 832.0;
pub const PLAYER_H: f32 = 468.0;

/// La caméra en grand : la vidéo seule, au milieu. Rend `true` si le menu demande les événements.
fn detail(ui: &mut egui::Ui, model: &Model, camera: &CameraView, state: &mut PageState) -> bool {
    let p = theme::palette(ui);
    let kind = detail_stream(camera, state.main);
    let warning = remote_warning(kind, camera, ostal_client::net::stream::is_remote());
    // 832 × 468 au plus (16:9) : l'image y est centrée, avec des bandes noires si elle n'est pas
    // en 16:9. Fenêtre plus étroite ou plus basse, la zone rétrécit en gardant son rapport.
    let area = ui.available_rect_before_wrap();
    let high = (area.height() - if warning { 22.0 } else { 0.0 }).max(120.0);
    let w = PLAYER_W.min(area.width()).min(high * PLAYER_W / PLAYER_H);
    let size = egui::vec2(w, w * PLAYER_H / PLAYER_W);
    let rect =
        egui::Rect::from_center_size(egui::pos2(area.center().x, area.top() + high / 2.0), size);
    // Posé avant le lecteur : son bouton « Réessayer » garde ses clics.
    let mut response = ui.interact(
        rect,
        ui.scope_id().with(("camera-detail", camera.id)),
        egui::Sense::click(),
    );
    ui.painter().rect_filled(rect, 4.0, p.video_bg);
    // Toujours appelé, même sans réponse : le lecteur dit l'état une fois, et le serveur reprend
    // la caméra tout seul.
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        player_compact(ui, model, camera.id, kind);
    });
    if warning {
        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() + 12.0),
            egui::Align2::CENTER_CENTER,
            "À distance, la qualité haute est lourde.",
            egui::FontId::proportional(theme::tokens().font.size.caption),
            p.text_secondary,
        );
    }
    // Au survol : le format de la vidéo et, s'il y en a un, le motif de la panne.
    let hover: Vec<String> = [stream_summary(camera), status_text(&camera.status).1]
        .into_iter()
        .flatten()
        .collect();
    if !hover.is_empty() {
        response = response.on_hover_text(hover.join("\n"));
    }
    let choice = camera_menu(&response, camera, kind == StreamKind::Main, false);
    if choice == Some(Choice::Quality) {
        state.main = kind != StreamKind::Main;
    }
    choice == Some(Choice::Events)
}

/// Hors du réseau de la maison, l'ouverture d'une caméra reste sur le flux réduit (`Fluide`) ;
/// choisir « Haute » reste possible, avec ce rappel quand une alternative réduite existe.
pub fn remote_warning(kind: StreamKind, camera: &CameraView, remote: bool) -> bool {
    remote && kind == StreamKind::Main && camera.has_sub_stream
}

/// Flux du détail : le principal si demandé, ou s'il n'y a que lui.
pub fn detail_stream(camera: &CameraView, main_requested: bool) -> StreamKind {
    if main_requested || !camera.has_sub_stream {
        StreamKind::Main
    } else {
        StreamKind::Sub
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::home::{Floor, Item, ItemKind, Room};
    use protocol::wire::CameraProblem;
    use protocol::wire::StreamInfo;

    const A: u64 = 0xFFFF_FFF8_0000_0001;
    const B: u64 = 0xFFFF_FFF8_0000_0002;
    const C: u64 = 0xFFFF_FFF8_0000_0003;
    const D: u64 = 0xFFFF_FFF8_0000_0004;

    fn cam(id: u64, name: &str, status: CameraStatus, sub: bool) -> CameraView {
        CameraView {
            id,
            name: name.into(),
            status,
            has_sub_stream: sub,
            stream: None,
            emplacement: Default::default(),
            modes: Default::default(),
        }
    }

    fn online(id: u64, name: &str) -> CameraView {
        cam(id, name, CameraStatus::Online, true)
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

    fn placed(camera_id: u64, x: f32) -> Item {
        Item {
            id: camera_id,
            kind: ItemKind::camera(camera_id),
            x,
            y: 50.0,
            rotation: 0.0,
        }
    }

    fn floor0() -> Floor {
        Floor {
            id: 1,
            name: "RdC".into(),
            rooms: vec![],
            items: vec![],
        }
    }

    fn plan() -> HomePlan {
        let mut plan = HomePlan::default();
        plan.floors.push(Floor {
            rooms: vec![room(1, "Salon", 0.0), room(2, "Éntrée", 200.0)],
            items: vec![placed(A, 10.0), placed(B, 210.0), placed(C, 20.0)],
            ..floor0()
        });
        plan
    }

    #[test]
    fn the_player_area_is_16_by_9_and_832_wide() {
        assert_eq!((PLAYER_W, PLAYER_H), (832.0, 468.0));
        assert!((PLAYER_W / PLAYER_H - 16.0 / 9.0).abs() < 0.01);
    }

    #[test]
    fn cameras_are_grouped_by_room_then_sorted_by_name_with_no_room_last() {
        let cameras = vec![
            online(D, "Garage"),
            online(A, "Zoom"),
            online(B, "Porte"),
            online(C, "alcôve"),
        ];
        let groups = group_cameras(&cameras, &plan());
        let shape: Vec<(&str, Vec<&str>)> = groups
            .iter()
            .map(|g| {
                (
                    g.title(),
                    g.cameras.iter().map(|c| c.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            shape,
            vec![
                ("Éntrée", vec!["Porte"]),
                ("Salon", vec!["alcôve", "Zoom"]),
                ("Sans pièce", vec!["Garage"]),
            ]
        );
    }

    #[test]
    fn a_camera_not_in_the_plan_has_no_room_and_no_plan_means_one_group() {
        let cameras = vec![online(B, "b"), online(A, "a")];
        let groups = group_cameras(&cameras, &HomePlan::default());
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].room, None);
        assert_eq!(groups[0].title(), NO_ROOM);
        assert_eq!(groups[0].cameras[0].name, "a");
        assert!(group_cameras(&[], &plan()).is_empty());
    }

    #[test]
    fn the_mosaic_only_ever_picks_the_sub_stream_and_never_wakes_a_dead_camera() {
        assert_eq!(
            tile_video(&online(A, "a")),
            TileVideo::Live(StreamKind::Sub)
        );
        assert_eq!(
            tile_video(&cam(A, "a", CameraStatus::Online, false)),
            TileVideo::NoSubStream
        );
        let down = CameraStatus::Unreachable {
            problem: CameraProblem::Unreachable,
            detail: None,
            since: None,
        };
        assert_eq!(tile_video(&cam(A, "a", down, true)), TileVideo::NotOnline);
        assert_eq!(
            tile_video(&cam(A, "a", CameraStatus::Unknown, true)),
            TileVideo::NotOnline
        );
    }

    #[test]
    fn only_visible_tiles_play_within_the_cap() {
        // (veut un flux, visible)
        let tiles = [
            (true, true),
            (true, false),
            (false, true),
            (true, true),
            (true, true),
        ];
        assert_eq!(live_slots(&tiles, 2), vec![true, false, false, true, false]);
        assert_eq!(live_slots(&tiles, 0), vec![false; 5]);
        assert!(live_slots(&[], 3).is_empty());
    }

    #[test]
    fn visibility_follows_the_scroll_area() {
        let clip = egui::Rect::from_min_size(egui::pos2(0.0, 100.0), egui::vec2(500.0, 300.0));
        let tile = |y| egui::Rect::from_min_size(egui::pos2(0.0, y), egui::vec2(200.0, 150.0));
        assert!(!tile_visible(clip, tile(-100.0)));
        assert!(tile_visible(clip, tile(0.0)));
        assert!(tile_visible(clip, tile(350.0)));
        assert!(!tile_visible(clip, tile(450.0)));
    }

    #[test]
    fn a_tile_can_never_request_the_main_stream() {
        for has_sub in [true, false] {
            for status in [
                CameraStatus::Online,
                CameraStatus::Unknown,
                CameraStatus::Unreachable {
                    problem: CameraProblem::Failed,
                    detail: None,
                    since: None,
                },
            ] {
                let c = cam(A, "a", status, has_sub);
                assert_ne!(tile_stream(&c), Some(StreamKind::Main));
                assert_eq!(tile_stream(&c).is_some(), has_sub);
                assert_ne!(tile_video(&c), TileVideo::Live(StreamKind::Main));
            }
        }
    }

    #[test]
    fn the_grid_always_has_a_column() {
        assert_eq!(columns_for(10.0), 1);
        assert_eq!(columns_for(260.0), 1);
        assert_eq!(columns_for(540.0), 2);
        assert_eq!(columns_for(1200.0), 4);
    }

    #[test]
    fn statuses_read_in_french_with_the_reason() {
        assert_eq!(status_text(&CameraStatus::Online).0, "Répond");
        let (label, text) = status_text(&CameraStatus::Unreachable {
            problem: CameraProblem::Unauthorized,
            detail: Some("401".into()),
            since: None,
        });
        assert_eq!(label, "Ne répond plus");
        let text = text.unwrap();
        assert!(
            text.contains("mot de passe refusé") && text.contains("401"),
            "{text}"
        );
        assert_eq!(status_text(&CameraStatus::Unknown).0, "Inconnu");
        // Avec l'heure de la panne, la vignette et le détail disent depuis quand.
        let (_, text) = status_text(&CameraStatus::Unreachable {
            problem: CameraProblem::Unreachable,
            detail: None,
            since: Some(1_700_000_000),
        });
        assert!(text.unwrap().contains("Ne répond plus depuis"));
    }

    #[test]
    fn the_stream_summary_and_the_detail_stream() {
        let mut c = online(A, "a");
        assert_eq!(stream_summary(&c), None);
        c.stream = Some(StreamInfo {
            codec: "h264".into(),
            width: Some(640),
            height: Some(360),
        });
        assert_eq!(stream_summary(&c).as_deref(), Some("H264 · 640×360"));
        c.stream = Some(StreamInfo {
            codec: "h265".into(),
            width: None,
            height: None,
        });
        assert_eq!(stream_summary(&c).as_deref(), Some("H265"));
        assert_eq!(detail_stream(&c, false), StreamKind::Sub);
        assert_eq!(detail_stream(&c, true), StreamKind::Main);
        c.has_sub_stream = false;
        assert_eq!(detail_stream(&c, false), StreamKind::Main);
        // Le rappel « à distance » : seulement le principal, avec une alternative réduite.
        assert!(!remote_warning(StreamKind::Main, &c, true));
        c.has_sub_stream = true;
        assert!(remote_warning(StreamKind::Main, &c, true));
        assert!(!remote_warning(StreamKind::Main, &c, false));
        assert!(!remote_warning(StreamKind::Sub, &c, true));
    }

    #[test]
    fn the_page_draws_empty_with_cameras_and_in_detail_without_a_window() {
        let ctx = egui::Context::default();
        let mut model = Model::default();
        let run = |model: &Model| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(!show(ui, model, &plan()));
            });
            out.textures_delta.clear();
        };
        run(&model);
        model.cameras = vec![
            online(A, "Entrée"),
            cam(B, "Jardin", CameraStatus::Online, false),
            cam(C, "Cave", CameraStatus::Unknown, true),
        ];
        run(&model);
        // Ouverture en grand, puis suppression de la caméra : retour à la mosaïque.
        ctx.data_mut(|d| {
            d.insert_temp(
                page_id(),
                PageState {
                    open: Some(A),
                    main: true,
                },
            )
        });
        run(&model);
        model.cameras.retain(|c| c.id != A);
        run(&model);
        let state: PageState = ctx.data_mut(|d| d.get_temp(page_id())).unwrap();
        assert_eq!(state, PageState::default());
    }
}
