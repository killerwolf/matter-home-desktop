//! Le cadre de la fenêtre : une barre unique de 44 px fondue dans la barre de titre du Mac (feux,
//! segments « Appareils · Plan · Caméras », mode de la maison), puis, seulement s'il y a un point,
//! la ligne d'alerte de 30 px. Le message d'erreur se pose par-dessus le bas de la page, qui ne
//! bouge pas. Le journal, l'adresse et la version sont dans les Réglages.
//! Conception : `docs/refonte-app/archi.md` § 2, maquettes `canvas/project/App-*.dc.html`.
//!
//! « Quoi dire » dans la ligne d'alerte est pur et testé ; le dessin n'en dépend que par ce
//! résultat.

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Margin, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2,
};
use protocol::status;
use protocol::wire::CameraStatus;

use super::*;

/// Hauteurs du cadre.
pub(super) const BAR_H: f32 = 44.0;
const ALERT_H: f32 = 30.0;
/// La bande de titre des écrans sans barre (connexion, certificat).
const STRIP_H: f32 = 28.0;
/// Place des boutons de la fenêtre du Mac, à gauche de la barre.
const TRAFFIC_W: f32 = 76.0;
/// Marge de la barre et de la ligne d'alerte.
const SIDE: f32 = 10.0;
const SEGMENT_H: f32 = 28.0;

/// Le haut du contenu, sous la barre et la ligne d'alerte (les toasts se posent là).
pub(super) fn content_top(alert: bool) -> f32 {
    BAR_H + if alert { ALERT_H } else { 0.0 }
}

/// Où mène « Voir ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    Device(u64),
    /// La liste des appareils (panne d'ensemble).
    Devices,
    Camera(u64),
    /// La fenêtre d'un brouillon en attente.
    Draft(Document),
}

/// La ligne d'alerte : ce qu'elle dit, le détail au survol et ce que « Voir » peut ouvrir (nom,
/// destination ; plusieurs : on choisit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Alert {
    pub text: String,
    pub detail: String,
    pub targets: Vec<(String, Target)>,
}

/// Un point à regarder : sa ligne, son détail et où « Voir » mène.
struct Item {
    text: String,
    detail: String,
    target: Option<(String, Target)>,
}

impl MatterApp {
    /// Rien à dire : `None`, et la ligne n'existe pas. Un seul point : sa phrase ; plusieurs :
    /// « 2 points à regarder », le détail au survol. La liaison perdue a son propre écran : il ne
    /// reste alors que les brouillons en attente, sans « Voir ».
    pub(super) fn alert_line(&self) -> Option<Alert> {
        let mut items: Vec<Item> = Vec::new();
        if self.connected() {
            let known = || {
                self.model
                    .devices
                    .values()
                    // Un pont sans appareil exposé n'en est pas un.
                    .filter(|d| d.info.bridge.is_none() || d.info.caps.any())
            };
            let unreachable: Vec<&Device> = known()
                .filter(|d| matches!(d.status, WireStatus::Unreachable { .. }))
                .collect();
            if status::dropped_together(unreachable.len(), known().count()) {
                let phrase = status::dropped_together_phrase(unreachable.len() == known().count());
                items.push(Item {
                    text: phrase.clone(),
                    detail: phrase,
                    target: Some(("Appareils".into(), Target::Devices)),
                });
            } else {
                for d in unreachable {
                    let since = d
                        .last_seen
                        .map(|at| format!(" depuis {}", devices::clock(at)))
                        .unwrap_or_default();
                    let text = format!("{} ne répond plus{since}", d.info.name);
                    items.push(Item {
                        detail: text.clone(),
                        text,
                        target: Some((d.info.name.clone(), Target::Device(d.info.node_id))),
                    });
                }
            }
            for c in &self.model.cameras {
                if matches!(c.status, CameraStatus::Unreachable { .. }) {
                    let text = format!("{} ne répond plus", c.name);
                    items.push(Item {
                        detail: text.clone(),
                        text,
                        target: Some((c.name.clone(), Target::Camera(c.id))),
                    });
                }
            }
        }
        for draft in self.sync_alerts() {
            items.push(Item {
                target: self
                    .connected()
                    .then(|| (draft.label.clone(), Target::Draft(draft.document))),
                detail: format!("{} : {}", draft.label, draft.detail),
                text: draft.label,
            });
        }
        let (text, detail) = match items.as_slice() {
            [] => return None,
            [only] => (only.text.clone(), only.detail.clone()),
            several => (
                format!("{} points à regarder", several.len()),
                several
                    .iter()
                    .map(|i| i.detail.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
        };
        Some(Alert {
            text,
            detail,
            targets: items.into_iter().filter_map(|i| i.target).collect(),
        })
    }

    /// « Voir ».
    pub(super) fn go_to(&mut self, ctx: &egui::Context, target: Target) {
        match target {
            Target::Device(id) => {
                self.set_view(View::Devices);
                self.select(id);
            }
            Target::Devices => {
                self.set_view(View::Devices);
                self.close_detail();
            }
            Target::Camera(id) => {
                self.set_view(View::Cameras);
                // Étroite, la fenêtre montre les événements à la place des caméras.
                if Self::detail_is_narrow(ctx) {
                    self.events_shown = false;
                }
                cameras::open(ctx, id);
            }
            Target::Draft(Document::Plan) => self.open_window(ctx, Which::Plan),
            Target::Draft(Document::Rules) => self.open_window(ctx, Which::Rules),
        }
    }

    /// Hors macOS (et dans les essais sans fenêtre), les menus de la barre du Mac sont dessinés
    /// en haut de la fenêtre, depuis la même table.
    pub(super) fn window_menu(&mut self, ui: &mut egui::Ui) {
        if self.native_menu.is_some() {
            return;
        }
        let ctx = ui.ctx().clone();
        let cx = self.menu_context(&ctx);
        let mut chosen = None;
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                for spec in &commands::MENUS {
                    // Hors de macOS, rien à montrer pour un menu fait d'actions du système ; et
                    // « Édition » au clic prendrait le focus au champ visé (les touches suffisent).
                    let useful = spec.entries.iter().any(|e| {
                        matches!(e, commands::Entry::Item(c) if !matches!(c, MenuCommand::Edit(_)))
                    });
                    if !useful {
                        continue;
                    }
                    ui.menu_button(spec.title, |ui| {
                        for entry in spec.entries {
                            match entry {
                                commands::Entry::Item(command) => {
                                    let item = commands::availability(*command, &cx);
                                    let mut button =
                                        egui::Button::selectable(item.checked, item.title);
                                    if let Some(s) = command.shortcut() {
                                        button = button.shortcut_text(s.label());
                                    }
                                    if ui.add_enabled(item.enabled, button).clicked() {
                                        chosen = Some(*command);
                                        ui.close();
                                    }
                                }
                                commands::Entry::Separator => {
                                    ui.separator();
                                }
                                commands::Entry::Bridges => {
                                    let bridges = devices::bridge_ids(&self.model.devices);
                                    if !bridges.is_empty() {
                                        ui.menu_button("Ponts", |ui| {
                                            let mut bridges: Vec<(&str, u64)> = bridges
                                                .iter()
                                                .filter_map(|id| {
                                                    let d = self.model.devices.get(id)?;
                                                    Some((d.info.name.as_str(), *id))
                                                })
                                                .collect();
                                            bridges.sort_unstable();
                                            for (name, id) in bridges {
                                                if ui.button(name).clicked() {
                                                    chosen = Some(MenuCommand::Bridge(id));
                                                    ui.close();
                                                }
                                            }
                                        });
                                    }
                                }
                                commands::Entry::System(_) => {}
                            }
                        }
                    });
                }
            });
        });
        if let Some(command) = chosen {
            self.run_command(&ctx, command);
        }
    }

    /// Le cadre complet, au-dessus du contenu : menus (hors macOS), barre, ligne d'alerte ; puis
    /// le message d'erreur, par-dessus.
    pub(super) fn chrome(&mut self, ui: &mut egui::Ui) {
        self.window_menu(ui);
        self.bar(ui);
        self.alert_bar(ui);
        self.error_overlay(&ui.ctx().clone());
    }

    /// La barre : à gauche les feux de la fenêtre, au milieu les segments (ou, dans une vue sans
    /// segment, « ‹ vue d'origine » et son titre), à droite le mode de la maison.
    fn bar(&mut self, ui: &mut egui::Ui) {
        let p = *theme::palette(ui);
        let ctx = ui.ctx().clone();
        let connected = self.connected();
        // La fiche à la place de la page : « ‹ vue d'origine », son nom et « ⋯ ».
        let sheet = self.fiche_in_bar(&ctx);
        // De même la caméra en grand et, sur une fenêtre étroite, les événements.
        let camera = self.camera_in_bar(&ctx);
        let segmented = View::SEGMENTS.contains(&self.view) && sheet.is_none() && camera.is_none();
        let mut close_sheet = false;
        let mut camera_back = false;
        let mut chosen_command = None;
        let mut chosen_mode = None;
        let mut chosen_view = None;
        let mut toggle_events = false;
        egui::Panel::top("bar")
            .exact_size(BAR_H)
            .frame(egui::Frame::new().fill(p.surface))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                // Posé avant les boutons : eux gardent leurs clics.
                window_drag(ui, rect);
                let fullscreen = ui.input(|i| i.viewport().fullscreen == Some(true));
                let left = rect.left()
                    + if cfg!(target_os = "macos") && !fullscreen {
                        TRAFFIC_W
                    } else {
                        SIDE
                    };
                let pad = if rect.width() < 560.0 { 10.0 } else { 14.0 };
                let labels = View::SEGMENTS.map(View::title);
                let widths = labels.map(|l| text_width(ui, l, 13.0) + 2.0 * pad);
                let segments_w: f32 = widths.iter().sum::<f32>() + 6.0;

                // La droite d'abord : le reste se place dans ce qu'elle laisse.
                let mut right = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(rect.shrink2(Vec2::new(SIDE, 0.0)))
                        .layout(Layout::right_to_left(Align::Center)),
                );
                right.spacing_mut().item_spacing.x = 8.0;
                self.mode_button(&mut right, &mut chosen_mode);
                if let Some((id, _, subject)) = &sheet {
                    if let Some(command) = fiche::more_button(&mut right, *subject) {
                        chosen_command = Some((command, *id));
                    }
                }
                if connected && self.view == View::Cameras && camera.is_none() {
                    // Sans la place du mot (petite fenêtre) : un signe, le mot au survol.
                    let free = right.available_width() - (left - rect.left() - SIDE);
                    let word = text_width(&right, "Événements", 13.0) + 22.0;
                    toggle_events = events_button(
                        &mut right,
                        self.events_shown,
                        free >= segments_w + 8.0 + word,
                    );
                }
                let busy =
                    matches!(self.pairing, Pairing::InProgress(_)) || self.model.pairing_busy;
                if connected && busy && !self.add_open {
                    right.spinner().on_hover_text("Ajout en cours…");
                }
                let right_edge = right.min_rect().left();

                if segmented {
                    let x = (rect.center().x - segments_w / 2.0)
                        .min(right_edge - 8.0 - segments_w)
                        .max(left);
                    let area = Rect::from_min_size(
                        egui::pos2(x, rect.center().y - (SEGMENT_H + 4.0) / 2.0),
                        Vec2::new(segments_w, SEGMENT_H + 4.0),
                    );
                    chosen_view = segments(ui, area, &widths, self.view, connected);
                } else {
                    let mut back = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(Rect::from_min_max(egui::pos2(left, rect.top()), rect.max))
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    let color = if connected {
                        p.accent_text
                    } else {
                        p.text_faint
                    };
                    let origin = match (&sheet, &camera) {
                        (Some(_), _) => self.view,
                        (None, Some((origin, _))) => *origin,
                        (None, None) => self.back,
                    };
                    let label = format!("‹ {}", origin.title());
                    let button = egui::Button::new(RichText::new(label).color(color)).frame(false);
                    if back.add_enabled(connected, button).clicked() {
                        if sheet.is_some() {
                            close_sheet = true;
                        } else if camera.is_some() {
                            camera_back = true;
                        } else {
                            chosen_view = Some(self.back);
                        }
                    }
                    let title = match (&sheet, &camera) {
                        (Some((_, name, _)), _) => name.clone(),
                        (None, Some((_, title))) => title.clone(),
                        (None, None) => self.view.title().to_owned(),
                    };
                    // Entre « ‹ » et la droite : un nom trop long est coupé.
                    let from = back.min_rect().right() + 8.0;
                    let mut job = egui::text::LayoutJob::single_section(
                        title,
                        egui::TextFormat::simple(FontId::proportional(13.0), p.text),
                    );
                    job.wrap.max_width = (right_edge - 8.0 - from).max(20.0);
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let galley = ui.painter().layout_job(job);
                    let x = (rect.center().x - galley.size().x / 2.0)
                        .min(right_edge - 8.0 - galley.size().x)
                        .max(from);
                    ui.painter().galley(
                        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
                        galley,
                        p.text,
                    );
                }
            });
        if let Some(view) = chosen_view {
            self.set_view(view);
        }
        if close_sheet {
            self.close_detail();
        }
        if camera_back {
            self.camera_back(&ctx);
        }
        if let Some(chosen) = chosen_command {
            self.queued.push(chosen);
        }
        if toggle_events {
            self.run_command(&ctx, MenuCommand::ShowEvents);
        }
        if let Some(mode) = chosen_mode.filter(|m| *m != self.model.mode) {
            self.set_mode(mode);
        }
    }

    /// La caméra en grand, ou les événements à la place de la mosaïque : (vue d'origine, titre).
    pub(super) fn camera_in_bar(&self, ctx: &egui::Context) -> Option<(View, String)> {
        if self.view != View::Cameras || !self.connected() {
            return None;
        }
        if self.events_shown && Self::detail_is_narrow(ctx) {
            return Some((View::Cameras, "Événements".into()));
        }
        let (_, name) = cameras::opened(ctx, &self.model)?;
        let origin = if self.camera_from_plan {
            View::Plan
        } else {
            View::Cameras
        };
        Some((origin, name))
    }

    /// « ‹ vue d'origine » (ou Échap) depuis les événements ou la caméra en grand.
    pub(super) fn camera_back(&mut self, ctx: &egui::Context) {
        if self.events_shown && Self::detail_is_narrow(ctx) {
            self.events_shown = false;
        } else if cameras::opened(ctx, &self.model).is_some() {
            cameras::close(ctx);
            if self.camera_from_plan {
                self.set_view(View::Plan);
            }
        }
        ctx.request_repaint();
    }

    /// La fiche qui remplace la page : (appareil, nom, ce que ses menus savent de lui).
    fn fiche_in_bar(&self, ctx: &egui::Context) -> Option<(u64, String, commands::Subject)> {
        let page = matches!(self.view, View::Devices | View::Plan);
        if !page || !self.connected() || !Self::detail_is_narrow(ctx) {
            return None;
        }
        let id = self.selected_device()?;
        let name = self.model.devices.get(&id)?.info.name.clone();
        let subject = devices::subject_of(&self.model.devices, id, &self.expect, true)?;
        Some((id, name, subject))
    }

    /// La pastille du mode : un clic ouvre les quatre choix avec leur effet, puis qui est à la
    /// maison. Grisée quand la liaison est perdue ; absente d'un serveur sans modes.
    fn mode_button(&mut self, ui: &mut egui::Ui, chosen_mode: &mut Option<HomeMode>) {
        let p = *theme::palette(ui);
        let label = format!("{} ▾", self.model.mode.label());
        if self.connected() && !self.model.has_mode {
            return;
        }
        if !self.connected() {
            ui.add_enabled(
                false,
                egui::Button::new(RichText::new(label).strong().color(p.text_faint))
                    .fill(p.surface_alt)
                    .corner_radius(CornerRadius::same(255)),
            )
            .on_disabled_hover_text("Mode de la maison : indisponible sans connexion");
            return;
        }
        let pill = theme::mode_pill(ui, &label, self.model.mode == HomeMode::Present)
            .on_hover_text("Mode de la maison : commande les caméras et les automatismes");
        egui::Popup::menu(&pill)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
            .show(|ui| {
                ui.set_width(270.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for mode in HomeMode::ALL {
                    if mode_row(ui, mode, mode == self.model.mode) {
                        *chosen_mode = Some(mode);
                        ui.close();
                    }
                }
                self.presence_lines(ui);
            });
    }

    /// Sous les modes : « Mode automatique », puis qui est à la maison. Rien sans box reliée, ni
    /// avec un serveur plus ancien.
    pub(super) fn presence_lines(&self, ui: &mut egui::Ui) {
        let Some(view) = self.people.as_ref().filter(|_| self.connected()) else {
            return;
        };
        let summary = protocol::presence::summary(view, devices::clock);
        if summary.is_none() && !view.auto_mode {
            return;
        }
        let p = *theme::palette(ui);
        let small = theme::tokens().font.size.caption + 1.0;
        let line = |ui: &mut egui::Ui, text: &str, color: Color32| {
            ui.label(RichText::new(text).size(small).color(color));
        };
        ui.separator();
        if view.auto_mode {
            line(ui, "Mode automatique, selon la présence", p.text_secondary);
        }
        if let Some(summary) = summary {
            line(ui, &summary.lead, p.text_secondary);
            if !summary.away.is_empty() {
                line(ui, &summary.away, p.text_secondary);
            }
            if summary.stale {
                line(
                    ui,
                    "La box ne répond pas : présence peut-être dépassée",
                    p.warn,
                );
            }
        }
    }

    /// La ligne d'alerte, 30 px, seulement s'il y a un point.
    fn alert_bar(&mut self, ui: &mut egui::Ui) {
        let Some(alert) = self.alert_line() else {
            return;
        };
        let p = *theme::palette(ui);
        let mut go = None;
        egui::Panel::top("alert")
            .exact_size(ALERT_H)
            .frame(
                egui::Frame::new()
                    .fill(p.banner_warn)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ui, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !alert.targets.is_empty() {
                        let link = egui::Button::new(
                            RichText::new("Voir").strong().underline().color(p.text),
                        )
                        .frame(false);
                        let response = ui.add(link).on_hover_cursor(egui::CursorIcon::PointingHand);
                        match alert.targets.as_slice() {
                            [(_, only)] => {
                                if response.clicked() {
                                    go = Some(*only);
                                }
                            }
                            several => {
                                egui::Popup::menu(&response).show(|ui| {
                                    for (name, target) in several {
                                        if ui.button(name).clicked() {
                                            go = Some(*target);
                                            ui.close();
                                        }
                                    }
                                });
                            }
                        }
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (icon, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        paint_alert(ui.painter(), icon, p.warn);
                        ui.add(
                            egui::Label::new(RichText::new(&alert.text).color(p.text)).truncate(),
                        )
                        .on_hover_text(&alert.detail);
                    });
                });
            });
        if let Some(target) = go {
            let ctx = ui.ctx().clone();
            self.go_to(&ctx, target);
        }
    }

    /// Message d'erreur : posé en bas, par-dessus la page (qui ne bouge pas). Il reste jusqu'au ×
    /// et porte « Réessayer » quand l'erreur vient d'une commande.
    pub(super) fn error_overlay(&mut self, ctx: &egui::Context) {
        let Some((_, text)) = self.error_banner.clone() else {
            return;
        };
        let mut close = false;
        let mut retry = false;
        let can_retry = self.error_retry.is_some() && self.connected();
        let width = ctx.content_rect().width() - 2.0 * SIDE;
        egui::Area::new(egui::Id::unique("error_overlay"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::LEFT_BOTTOM, [SIDE, -SIDE])
            .show(ctx, |ui| {
                let p = *theme::palette(ui);
                egui::Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.error))
                    .corner_radius(CornerRadius::same(theme::tokens().radius.lg))
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        let inner = width - 26.0;
                        ui.set_width(inner);
                        ui.allocate_ui_with_layout(
                            Vec2::new(inner, 28.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let cross =
                                    egui::Button::new(RichText::new("×").color(p.text_secondary))
                                        .frame(false);
                                close = ui.add(cross).on_hover_text("Fermer le message").clicked();
                                if can_retry {
                                    retry = theme::secondary_button(ui, "Réessayer").clicked();
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.add(
                                        egui::Label::new(RichText::new(&text).color(p.text)).wrap(),
                                    );
                                });
                            },
                        );
                    });
            });
        if retry {
            self.retry_last_command();
        }
        if close {
            self.error_banner = None;
            self.error_retry = None;
        }
    }

    /// Renvoie la dernière commande qui a échoué.
    pub(super) fn retry_last_command(&mut self) {
        if let Some((what, request)) = self.error_retry.take() {
            self.error_banner = None;
            self.request(Pending::Command { what, node: None }, request);
        }
    }

    /// La carte du milieu quand la liaison est perdue ou en cours d'ouverture : 480 px au plus,
    /// centrée.
    pub(super) fn lost_panel(&mut self, ui: &mut egui::Ui) {
        let p = *theme::palette(ui);
        let connecting = !matches!(self.link, Link::Reconnecting { .. });
        let retry_in = match &self.link {
            Link::Reconnecting { retry_in_s, .. } => Some(*retry_in_s),
            _ => None,
        };
        let address = self
            .server
            .as_deref()
            .or(self.saved_address.as_deref())
            .map(server_address)
            .unwrap_or_default();
        let never_reached = !self.ever_connected;
        let (mut change, mut again) = (false, false);
        egui::CentralPanel::default().show(ui, |ui| {
            let width = (ui.available_width() - 12.0).min(480.0);
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(theme::tokens().space.xl);
                    ui.vertical_centered(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(width, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                theme::card_frame(ui)
                                    .inner_margin(Margin::symmetric(24, 22))
                                    .show(ui, |ui| {
                                        ui.set_width(width - 50.0);
                                        ui.spacing_mut().item_spacing.y = 10.0;
                                        if connecting {
                                            ui.horizontal(|ui| {
                                                ui.spinner();
                                                ui.label(
                                                    RichText::new("Connexion au serveur…")
                                                        .size(theme::tokens().font.size.heading)
                                                        .strong(),
                                                );
                                            });
                                            if !address.is_empty() {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Ostal essaie de joindre {address}."
                                                    ))
                                                    .color(p.text_secondary),
                                                );
                                            }
                                            return;
                                        }
                                        ui.label(
                                            RichText::new("Plus de connexion à la maison")
                                                .size(theme::tokens().font.size.heading)
                                                .strong(),
                                        );
                                        ui.label(lost_reason_text(never_reached, &address));
                                        ui.label(
                                            RichText::new(
                                                "Le Mac serveur est peut-être en veille ou \
                                                 éteint : vérifiez qu'il est allumé et qu'Ostal \
                                                 Server est ouvert.",
                                            )
                                            .color(p.text_secondary),
                                        );
                                        if let Some(s) = retry_in {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Nouvel essai automatique dans {s} s au plus."
                                                ))
                                                .color(p.text_secondary),
                                            );
                                        }
                                        ui.horizontal_wrapped(|ui| {
                                            change =
                                                theme::secondary_button(ui, "Changer de serveur")
                                                    .clicked();
                                            again =
                                                theme::primary_button(ui, "Réessayer maintenant")
                                                    .clicked();
                                        });
                                        ui.label(
                                            RichText::new(
                                                "Aucune donnée n'est affichée ni modifiable tant \
                                                 que le serveur n'est pas joint.",
                                            )
                                            .size(theme::tokens().font.size.body - 1.0)
                                            .color(p.text_secondary),
                                        );
                                    });
                            },
                        );
                    });
                });
        });
        if change {
            self.change_server();
        }
        if again {
            self.backend.reconnect();
        }
    }
}

/// La première ligne de la carte « Plus de connexion à la maison » : la liaison perdue, ou une
/// adresse où aucun serveur n'a encore répondu.
pub(super) fn lost_reason_text(never_reached: bool, address: &str) -> String {
    if never_reached {
        if address.is_empty() {
            "Aucun serveur n'a répondu.".into()
        } else {
            format!("Aucun serveur n'a répondu à {address}.")
        }
    } else {
        "Liaison perdue : le serveur ne répond plus.".into()
    }
}

/// La bande de titre des écrans sans barre : vide sous les feux, elle déplace la fenêtre.
pub(super) fn title_strip(ui: &mut egui::Ui) {
    if !cfg!(target_os = "macos") {
        return;
    }
    let bg = theme::palette(ui).bg;
    egui::Panel::top("title_strip")
        .exact_size(STRIP_H)
        .frame(egui::Frame::new().fill(bg))
        .show_separator_line(false)
        .show(ui, |ui| window_drag(ui, ui.max_rect()));
}

/// La barre de titre est fondue dans l'app : c'est `rect` qui déplace la fenêtre, et un
/// double-clic l'agrandit ou la remet.
fn window_drag(ui: &mut egui::Ui, rect: Rect) {
    let response = ui.interact(
        rect,
        ui.scope_id().with("window_drag"),
        Sense::click_and_drag(),
    );
    if response.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized == Some(true));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if response.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

fn text_width(ui: &egui::Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(
            text.to_owned(),
            FontId::proportional(size),
            Color32::PLACEHOLDER,
        )
        .size()
        .x
}

/// Les segments « Appareils · Plan · Caméras » ; grisés quand la liaison est perdue. Rend la vue
/// cliquée.
fn segments(
    ui: &mut egui::Ui,
    area: Rect,
    widths: &[f32; 3],
    current: View,
    enabled: bool,
) -> Option<View> {
    let p = *theme::palette(ui);
    ui.painter().rect_stroke(
        area,
        7.0,
        Stroke::new(1.0, p.control_line),
        StrokeKind::Inside,
    );
    let mut chosen = None;
    let mut x = area.left() + 2.0;
    for (view, width) in View::SEGMENTS.into_iter().zip(widths) {
        let rect = Rect::from_min_size(
            egui::pos2(x, area.top() + 2.0),
            Vec2::new(*width, SEGMENT_H),
        );
        x += width + 1.0;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, ui.scope_id().with(("segment", view.title())), sense);
        let selected = current == view;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Tab, enabled, selected, view.title())
        });
        if selected {
            ui.painter().rect_filled(rect, 5.0, p.surface_alt);
        } else if enabled && (response.hovered() || response.has_focus()) {
            ui.painter()
                .rect_filled(rect, 5.0, theme::tokens().hover(&p));
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                5.0,
                Stroke::new(1.5, p.accent_text),
                StrokeKind::Inside,
            );
        }
        let color = match (enabled, selected) {
            (false, _) => p.text_faint,
            (true, true) => p.text,
            (true, false) => p.text_secondary,
        };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            view.title(),
            FontId::proportional(13.0),
            color,
        );
        if enabled && response.clicked() {
            chosen = Some(view);
        }
    }
    chosen
}

/// « Événements » (Caméras) : le mot, ou à défaut de place trois traits et le mot au survol.
fn events_button(ui: &mut egui::Ui, shown: bool, word: bool) -> bool {
    let p = *theme::palette(ui);
    let text = if word { "Événements" } else { "" };
    let button = egui::Button::new(RichText::new(text).color(p.text))
        .fill(if shown { p.accent_soft } else { p.surface_alt })
        .stroke(Stroke::new(1.0, if shown { p.accent } else { p.line }))
        .corner_radius(CornerRadius::same(theme::tokens().radius.md))
        .min_size(Vec2::new(28.0, SEGMENT_H));
    let response = ui.add(button);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, shown, "Événements"));
    if !word {
        let c = response.rect.center();
        for dy in [-4.0, 0.0, 4.0] {
            ui.painter().line_segment(
                [c + Vec2::new(-6.0, dy), c + Vec2::new(6.0, dy)],
                Stroke::new(1.5, p.text),
            );
        }
    }
    response
        .on_hover_text(if shown {
            "Masquer les événements (⌥⌘E)"
        } else {
            "Afficher les événements (⌥⌘E)"
        })
        .clicked()
}

/// Ce que fait un mode, avec les mots d'Ostal Server (« arrêtées », « en direct »).
pub(super) fn mode_effect(mode: HomeMode) -> String {
    mode.effect()
        .replace("éteintes", "arrêtées")
        .replace("en diffusion", "en direct")
}

/// Une ligne du menu du mode : coche, nom, effet. Rend `true` au clic.
fn mode_row(ui: &mut egui::Ui, mode: HomeMode, current: bool) -> bool {
    let p = *theme::palette(ui);
    let width = ui.available_width();
    let effect = mode_effect(mode);
    let name = ui.painter().layout_no_wrap(
        mode.label().to_owned(),
        FontId::proportional(13.0),
        Color32::PLACEHOLDER,
    );
    let note = ui.painter().layout(
        effect.clone(),
        FontId::proportional(12.0),
        Color32::PLACEHOLDER,
        width - 32.0,
    );
    let height = name.size().y + note.size().y + 10.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            true,
            current,
            format!("{} : {effect}", mode.label()),
        )
    });
    let active = response.hovered() || response.has_focus();
    let (strong, soft) = if active {
        (p.on_accent, p.on_accent)
    } else {
        (p.text, p.text_secondary)
    };
    if active {
        ui.painter().rect_filled(rect, 6.0, p.accent);
    }
    let top = rect.top() + 5.0;
    let x = rect.left() + 26.0;
    if current {
        let at = |dx: f32, dy: f32| egui::pos2(rect.left() + 8.0 + dx, top + dy);
        ui.painter().add(egui::Shape::line(
            vec![at(0.0, 8.0), at(3.5, 11.5), at(10.0, 4.5)],
            Stroke::new(1.6, strong),
        ));
    }
    let name_h = name.size().y;
    ui.painter().galley(egui::pos2(x, top), name, strong);
    ui.painter().galley(egui::pos2(x, top + name_h), note, soft);
    response.clicked()
}

/// Triangle d'alerte du kit (§16), dans `rect`.
fn paint_alert(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let k = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * k;
    let stroke = Stroke::new(1.8 * (k * 1.5).clamp(1.0, 1.4), color);
    painter.add(egui::Shape::closed_line(
        vec![at(12.0, 4.0), at(21.5, 20.0), at(2.5, 20.0)],
        stroke,
    ));
    painter.line_segment([at(12.0, 10.0), at(12.0, 14.0)], stroke);
    painter.circle_filled(at(12.0, 17.0), 1.1, color);
}
