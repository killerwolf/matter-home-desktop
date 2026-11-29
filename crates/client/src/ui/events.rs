//! Les événements de détection (ticket n° 18), à la place de la mosaïque des caméras (ou à sa
//! droite sur une grande fenêtre) : capture, classe, caméra, heure. Un clic sur la capture lit le
//! clip sur place (ticket n° 22) ; au clic droit, « Ouvrir dans QuickTime » et « Lire en boucle ».

use std::collections::HashMap;

use eframe::egui::{self, RichText};

use super::theme;
use ostal_client::clip::{format_time, ClipPlayer};
use ostal_client::model::Model;
use ostal_client::net::events::{EventsFeed, Item};
use protocol::wire::DetectionStatusView;

/// L'état de la colonne : la liste (fils réseau) et les textures des captures.
pub struct EventsView {
    feed: Option<EventsFeed>,
    textures: HashMap<String, egui::TextureHandle>,
    /// Ce que le WebSocket a annoncé (voir [`signature`]), pour relire la liste quand un événement
    /// apparaît, passe à « terminé », reçoit une capture plus récente ou sa description.
    last_seen: Vec<Signature>,
    /// Le clip en cours de lecture dans le panneau (un seul à la fois).
    clip: Option<ClipView>,
}

/// Le lecteur d'un clip et la texture de son image courante.
struct ClipView {
    player: ClipPlayer,
    texture: Option<egui::TextureHandle>,
    /// Valeur de la barre pendant qu'on la déplace (le clip n'est déplacé qu'au relâchement).
    dragging: Option<f64>,
}

/// Ce que l'utilisateur a demandé dans la liste, à faire une fois la liste dessinée.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    /// Lire ce clip, en boucle ou non.
    Play(String, bool),
    Close,
    /// Boucler (ou non) le clip en cours.
    Loop(bool),
    QuickTime(String),
}

impl EventsView {
    pub fn new() -> Self {
        ostal_client::net::events::purge_old_clips();
        Self {
            feed: None,
            textures: HashMap::new(),
            last_seen: Vec::new(),
            clip: None,
        }
    }

    /// Relit la liste (si elle a déjà été montrée).
    pub fn refresh(&self) {
        if let Some(feed) = &self.feed {
            feed.refresh();
        }
    }

    /// Déconnexion : tout est oublié.
    pub fn clear(&mut self) {
        if let Some(feed) = &self.feed {
            feed.clear();
        }
        self.textures.clear();
        self.last_seen.clear();
        self.clip = None;
    }

    fn feed(&mut self, ctx: &egui::Context) -> &EventsFeed {
        self.feed.get_or_insert_with(|| {
            let ctx = ctx.clone();
            let feed = EventsFeed::new(move || ctx.request_repaint());
            feed.refresh();
            feed
        })
    }

    /// `heading` : le titre « Événements » (la colonne de droite ; sinon la barre le dit).
    pub fn show(&mut self, ui: &mut egui::Ui, model: &Model, heading: bool) {
        let seen: Vec<Signature> = model.detections.iter().map(signature).collect();
        let feed = self.feed(ui.ctx()).clone();
        if !seen.is_empty() && seen != self.last_seen {
            self.last_seen = seen;
            feed.refresh();
        }
        let state = feed.state();
        if heading {
            ui.label(RichText::new("Événements").strong());
        }
        let p = *theme::palette(ui);
        if state.server_too_old {
            ui.label("Événements indisponibles sur ce serveur.");
            return;
        }
        // On ne signale que l'anormal : une détection qui marche ne dit rien.
        if let Some(line) = state.status.as_ref().and_then(detection_line) {
            ui.label(RichText::new(line).color(p.warn));
        }
        if state.items.is_empty() {
            ui.add_space((ui.available_height() / 2.0 - 30.0).max(8.0));
            ui.vertical_centered(|ui| match &state.notice {
                Some(notice) => {
                    ui.label(RichText::new(notice).color(p.error));
                }
                None if state.loaded => {
                    ui.label(RichText::new("Rien depuis 7 jours").color(p.text_secondary));
                }
                None => {
                    ui.spinner();
                    ui.label(RichText::new("Chargement…").color(p.text_secondary));
                }
            });
            return;
        }
        if let Some(notice) = &state.notice {
            ui.label(RichText::new(notice).small().color(p.text_secondary));
        }
        // L'événement a disparu de la liste (purge, rafraîchissement) : son clip se ferme.
        if self
            .clip
            .as_ref()
            .is_some_and(|c| !state.items.iter().any(|i| i.event.id == c.player.id))
        {
            self.clip = None;
        }
        let mut action: Option<Action> = None;
        egui::ScrollArea::vertical()
            .id_salt("events-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Une rangée entière répond au clic droit : le texte ne se sélectionne pas.
                ui.style_mut().interaction.selectable_labels = false;
                for (index, item) in state.items.iter().enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    ui.push_id(&item.event.id, |ui| {
                        self.row(ui, item, &mut action);
                    });
                }
            });
        match action {
            Some(Action::Play(id, looping)) => {
                let ctx = ui.ctx().clone();
                let mut player = ClipPlayer::open(&id, move || ctx.request_repaint());
                player.looping = looping;
                self.clip = Some(ClipView {
                    player,
                    texture: None,
                    dragging: None,
                });
            }
            Some(Action::Close) => self.clip = None,
            Some(Action::Loop(looping)) => {
                if let Some(view) = self.clip.as_mut() {
                    view.player.looping = looping;
                }
            }
            Some(Action::QuickTime(id)) => feed.open_clip(&id),
            None => {}
        }
        // Les textures des événements disparus de la liste sont lâchées.
        self.textures
            .retain(|key, _| state.items.iter().any(|i| &texture_key(&i.event) == key));
    }

    /// Un événement : en rangée, ou ouvert avec son clip.
    fn row(&mut self, ui: &mut egui::Ui, item: &Item, action: &mut Option<Action>) {
        let ev = &item.event;
        let p = *theme::palette(ui);
        let playing = self.clip.as_ref().filter(|c| c.player.id == ev.id);
        let looping = playing.map(|c| c.player.looping);
        let mut title: String = ev
            .classes
            .iter()
            .map(|c| c.label())
            .collect::<Vec<_>>()
            .join(", ");
        if ev.in_progress {
            title.push_str(" · en cours");
        }
        let origin = format!("{} · {}", ev.camera_name, when_text(ev.start));
        // La rangée sous ses enfants : la capture et les boutons gardent leurs clics.
        let row = ui
            .scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), |ui| {
                ui.set_width(ui.available_width());
                if looping.is_some() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&title).strong());
                        ui.label(RichText::new(&origin).color(p.text_secondary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("×").on_hover_text("Fermer le clip").clicked() {
                                *action = Some(Action::Close);
                            }
                        });
                    });
                    description(ui, ev);
                    return;
                }
                ui.horizontal(|ui| {
                    let thumb = self.thumb(ui, item);
                    if ev.has_clip {
                        play_sign(ui, thumb.rect);
                        let thumb = thumb
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text("Lire le clip");
                        if thumb.clicked() {
                            *action = Some(Action::Play(ev.id.clone(), false));
                        }
                        clip_menu(&thumb, &ev.id, looping, action);
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&title).strong());
                        ui.label(RichText::new(&origin).small().color(p.text_secondary));
                        description(ui, ev);
                    });
                });
            })
            .response;
        if ev.has_clip {
            clip_menu(&row, &ev.id, looping, action);
        }
        if let Some(view) = self.clip.as_mut().filter(|c| c.player.id == ev.id) {
            clip_panel(ui, view, action);
        }
    }

    /// La capture, 112 × 63 (vide tant qu'elle n'est pas là).
    fn thumb(&mut self, ui: &mut egui::Ui, item: &Item) -> egui::Response {
        let ev = &item.event;
        let size = egui::vec2(112.0, 63.0);
        let sense = if ev.has_clip {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, ev.has_clip, "Lire le clip")
        });
        ui.painter()
            .rect_filled(rect, 5.0, theme::palette(ui).video_bg);
        if let Some(image) = &item.thumb {
            let texture = self.textures.entry(texture_key(ev)).or_insert_with(|| {
                let color = egui::ColorImage::from_rgb(
                    [image.width as usize, image.height as usize],
                    &image.rgb,
                );
                ui.ctx().load_texture(
                    format!("event-{}", ev.id),
                    color,
                    egui::TextureOptions::LINEAR,
                )
            });
            egui::Image::new((texture.id(), size))
                .corner_radius(5.0)
                .paint_at(ui, rect);
        }
        response
    }
}

/// La ligne de détection, seulement si elle ne marche pas comme prévu.
fn detection_line(status: &DetectionStatusView) -> Option<String> {
    if !status.available {
        return Some(format!("Détection {}", status.engine));
    }
    if !status.paused {
        return None;
    }
    let n = status.paused_cameras.len();
    Some(format!(
        "Détection suspendue sur {n} caméra{} : {}",
        if n > 1 { "s" } else { "" },
        status
            .pause_reason
            .as_deref()
            .unwrap_or("serveur surchargé")
    ))
}

/// La description et sa menace éventuelle, en couleur.
fn description(ui: &mut egui::Ui, ev: &protocol::wire::DetectionEventView) {
    let Some((text, niveau)) = description_line(ev) else {
        return;
    };
    let p = theme::palette(ui);
    let color = match niveau {
        Some(2) => p.error,
        Some(1) => p.warn,
        _ => p.text,
    };
    ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap());
}

/// Le triangle posé sur une capture qui a un clip.
fn play_sign(ui: &egui::Ui, rect: egui::Rect) {
    let c = rect.center();
    ui.painter()
        .circle_filled(c, 12.0, egui::Color32::from_black_alpha(150));
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            c + egui::vec2(-3.5, -5.0),
            c + egui::vec2(6.0, 0.0),
            c + egui::vec2(-3.5, 5.0),
        ],
        egui::Color32::WHITE,
        egui::Stroke::NONE,
    ));
}

/// Au clic droit d'un événement (`archi.md` § 5). `looping` : le clip est ouvert, et boucle ou non.
fn clip_menu(
    response: &egui::Response,
    id: &str,
    looping: Option<bool>,
    action: &mut Option<Action>,
) {
    response.context_menu(|ui| {
        ui.set_min_width(190.0);
        if ui.button("Ouvrir dans QuickTime").clicked() {
            *action = Some(Action::QuickTime(id.to_owned()));
            ui.close();
        }
        let on = looping == Some(true);
        if ui
            .add(egui::Button::selectable(on, "Lire en boucle"))
            .clicked()
        {
            *action = Some(match looping {
                Some(on) => Action::Loop(!on),
                None => Action::Play(id.to_owned(), true),
            });
            ui.close();
        }
    });
}

/// Le lecteur sous l'événement : image à la largeur du panneau, puis lecture / pause, barre de
/// progression, temps écoulé et total, boucle ; un message en français si le clip ne se lit pas.
fn clip_panel(ui: &mut egui::Ui, view: &mut ClipView, action: &mut Option<Action>) {
    let ctx = ui.ctx().clone();
    if let Some(image) = view.player.update() {
        let color =
            egui::ColorImage::from_rgb([image.width as usize, image.height as usize], &image.rgb);
        match &mut view.texture {
            Some(texture) => texture.set(color, egui::TextureOptions::LINEAR),
            None => {
                view.texture =
                    Some(ctx.load_texture("clip-courant", color, egui::TextureOptions::LINEAR));
            }
        }
    }
    let p = theme::palette(ui);
    if let Some(error) = view.player.error() {
        ui.label(RichText::new(error).color(p.error));
        return;
    }
    let width = ui.available_width().min(288.0);
    match &view.texture {
        Some(texture) => {
            let size = texture.size_vec2();
            let height = if size.x > 0.0 {
                width * size.y / size.x
            } else {
                width * 0.5625
            };
            let (id, looping) = (view.player.id.clone(), view.player.looping);
            ui.vertical_centered(|ui| {
                let image = egui::Image::new((texture.id(), egui::vec2(width, height)))
                    .sense(egui::Sense::click());
                clip_menu(&ui.add(image), &id, Some(looping), action);
            });
        }
        None => {
            let text = if view.player.loading() {
                "Téléchargement du clip…"
            } else {
                "Décodage…"
            };
            ui.label(RichText::new(text).small().color(p.text_secondary));
        }
    }
    let duration = view.player.duration_ms();
    if duration == 0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        return;
    }
    ui.horizontal(|ui| {
        let label = if view.player.playing() { "⏸" } else { "▶" };
        if ui
            .button(label)
            .on_hover_text(if view.player.playing() {
                "Pause"
            } else {
                "Lecture"
            })
            .clicked()
        {
            view.player.toggle_play();
        }
        let mut value = view.dragging.unwrap_or(view.player.position_ms() as f64);
        ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(60.0);
        let response = ui.add(
            egui::Slider::new(&mut value, 0.0..=duration as f64)
                .show_value(false)
                .trailing_fill(true),
        );
        if response.dragged() {
            view.dragging = Some(value);
        }
        if response.drag_stopped() || (response.changed() && !response.dragged()) {
            view.dragging = None;
            view.player.seek(value as u64);
        }
        let shown = view
            .dragging
            .map_or_else(|| view.player.position_ms(), |v| v as u64);
        ui.label(
            RichText::new(format!(
                "{} / {}",
                format_time(shown),
                format_time(duration)
            ))
            .small()
            .monospace(),
        );
    });
    if view.player.playing() {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

/// Ce qui change dans un événement quand il faut relire la liste : identifiant, « en cours », fin du
/// passage (une capture plus récente à chaque mise à jour d'un passage en cours), description.
type Signature = (String, bool, u64, bool);

fn signature(ev: &protocol::wire::DetectionEventView) -> Signature {
    (
        ev.id.clone(),
        ev.in_progress,
        ev.end.to_bits(),
        ev.description.is_some(),
    )
}

/// La capture d'un passage en cours n'est pas la finale, et change à chaque mise à jour du passage :
/// clé différente (sinon la vignette resterait périmée).
fn texture_key(ev: &protocol::wire::DetectionEventView) -> String {
    format!(
        "{}-{:x}{}",
        ev.id,
        ev.end.to_bits(),
        if ev.in_progress { "-encours" } else { "" }
    )
}

/// La description (ticket n° 19) et son niveau : « Un livreur dépose un colis. », avec « (menace :
/// suspect) » pour un niveau non nul.
fn description_line(ev: &protocol::wire::DetectionEventView) -> Option<(String, Option<u8>)> {
    let text = ev.description.as_deref().filter(|d| !d.is_empty())?;
    Some(match ev.niveau {
        Some(n @ 1..) => (
            format!("{text} (menace : {})", protocol::wire::niveau_label(n)),
            Some(n),
        ),
        other => (text.to_string(), other),
    })
}

/// « 14:05 » aujourd'hui, sinon « 03/11 14:05 » (heure locale).
fn when_text(at: f64) -> String {
    use chrono::{Local, TimeZone};
    let Some(t) = Local.timestamp_opt(at as i64, 0).single() else {
        return String::new();
    };
    if t.date_naive() == Local::now().date_naive() {
        t.format("%H:%M").to_string()
    } else {
        t.format("%d/%m %H:%M").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::wire::{DetectedClass, DetectionEventView};

    fn event() -> DetectionEventView {
        DetectionEventView {
            id: "1000-7".into(),
            camera_id: 7,
            camera_name: "Allée".into(),
            classes: vec![DetectedClass::Personne],
            score: 0.8,
            start: 1000.0,
            end: 1005.0,
            has_clip: false,
            clip_s: 0.0,
            in_progress: true,
            description: None,
            niveau: None,
        }
    }

    #[test]
    fn an_update_of_a_passage_in_progress_changes_the_texture_and_the_signature() {
        let first = event();
        let mut update = event();
        update.end = 1012.0;
        assert_ne!(texture_key(&first), texture_key(&update));
        assert_ne!(signature(&first), signature(&update));
        // La description seule change la signature (la liste est relue) mais pas la capture.
        let mut described = update.clone();
        described.description = Some("Une personne.".into());
        assert_ne!(signature(&update), signature(&described));
        assert_eq!(texture_key(&update), texture_key(&described));
        let mut closed = described.clone();
        closed.in_progress = false;
        assert_ne!(texture_key(&described), texture_key(&closed));
    }

    /// Un clic sur la capture lit le clip ; un clic ailleurs sur la rangée ne fait rien.
    #[test]
    fn a_click_on_the_capture_plays_the_clip() {
        let ctx = egui::Context::default();
        let mut view = EventsView {
            feed: None,
            textures: HashMap::new(),
            last_seen: Vec::new(),
            clip: None,
        };
        let mut ev = event();
        ev.has_clip = true;
        let item = Item {
            event: ev,
            thumb: None,
        };
        let mut click = |at: egui::Pos2| {
            let mut asked = None;
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            for events in [
                vec![egui::Event::PointerMoved(at)],
                vec![egui::Event::PointerMoved(at)],
                vec![button(true)],
                vec![button(false)],
            ] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(600.0, 400.0),
                    )),
                    events,
                    ..Default::default()
                };
                ctx.run_ui(input, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.style_mut().interaction.selectable_labels = false;
                            ui.push_id(&item.event.id, |ui| view.row(ui, &item, &mut asked));
                        });
                })
                .drop_without_applying_deltas();
            }
            asked
        };
        assert_eq!(click(egui::pos2(500.0, 300.0)), None);
        assert_eq!(
            click(egui::pos2(60.0, 30.0)),
            Some(Action::Play("1000-7".into(), false))
        );
    }

    #[test]
    fn only_a_detection_that_does_not_work_is_reported() {
        let mut status = DetectionStatusView {
            available: true,
            paused: false,
            ..Default::default()
        };
        assert_eq!(detection_line(&status), None);
        status.paused = true;
        status.paused_cameras = vec![1];
        assert_eq!(
            detection_line(&status).as_deref(),
            Some("Détection suspendue sur 1 caméra : serveur surchargé")
        );
    }

    #[test]
    fn the_description_line_shows_the_threat_level_when_not_normal() {
        assert_eq!(description_line(&event()), None);
        let mut ev = event();
        ev.description = Some("Un livreur dépose un colis.".into());
        ev.niveau = Some(0);
        assert_eq!(
            description_line(&ev),
            Some(("Un livreur dépose un colis.".into(), Some(0)))
        );
        ev.niveau = Some(2);
        assert_eq!(
            description_line(&ev),
            Some((
                "Un livreur dépose un colis. (menace : critique)".into(),
                Some(2)
            ))
        );
        ev.description = Some("description indisponible".into());
        ev.niveau = None;
        assert_eq!(
            description_line(&ev),
            Some(("description indisponible".into(), None))
        );
    }
}
