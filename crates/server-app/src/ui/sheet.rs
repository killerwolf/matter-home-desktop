//! Les feuilles : une saisie ou une marche à suivre posée sur la page (`egui::Modal`), en aplat
//! sur un voile plein, sans ombre. Une grammaire : titre, corps, boutons en bas à droite
//! [Annuler] [Action principale] ; Entrée déclenche l'action, Échap annule. Une feuille ne se
//! ferme que par ses boutons (ou Échap tant que rien n'est saisi), jamais par un clic à côté.

use eframe::egui::{self, Align, Color32, Layout, RichText};
use ostal_theme as theme;

/// 600 px : les 520 px des maquettes, agrandis avec le texte (voir `text.rs`).
const WIDTH: f32 = 600.0;

pub struct Sheet<'a> {
    pub title: &'a str,
    /// « Étape n sur m ».
    pub step: Option<(usize, usize)>,
    /// Le bouton secondaire (« Annuler », « Fermer »).
    pub cancel: Option<&'a str>,
    /// L'action principale.
    pub primary: Option<&'a str>,
    /// L'action principale est possible.
    pub enabled: bool,
    /// Une saisie est commencée : Échap ne ferme plus la feuille.
    pub dirty: bool,
}

impl<'a> Sheet<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            step: None,
            cancel: Some("Annuler"),
            primary: None,
            enabled: true,
            dirty: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Open,
    Cancel,
    Primary,
}

pub fn show(ctx: &egui::Context, sheet: Sheet<'_>, body: impl FnOnce(&mut egui::Ui)) -> Event {
    let p = theme::tokens().palette(ctx.global_style().visuals.dark_mode);
    let height = ctx.content_rect().height();
    let mut event = Event::Open;
    // Lu avant le dessin : un champ rend le focus à Entrée.
    let elsewhere = super::button_focused(ctx);
    let out = egui::Modal::new(egui::Id::unique(("sheet", sheet.title)))
        .backdrop_color(Color32::from_black_alpha(160))
        .frame(
            egui::Frame::new()
                .fill(p.surface)
                .stroke(egui::Stroke::new(1.0, p.line))
                .corner_radius(egui::CornerRadius::same(theme::tokens().radius.card))
                .inner_margin(egui::Margin::symmetric(20, 16)),
        )
        .show(ctx, |ui| {
            ui.set_width(WIDTH - 40.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(sheet.title)
                        .size(super::text::title())
                        .strong(),
                );
                if let Some((n, m)) = sheet.step {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Étape {n} sur {m}"))
                                .small()
                                .color(p.text_secondary),
                        );
                    });
                }
            });
            ui.add_space(theme::tokens().space.sm);
            egui::ScrollArea::vertical()
                .max_height((height - 150.0).max(120.0))
                .auto_shrink([false, true])
                .show(ui, body);
            ui.add_space(theme::tokens().space.md);
            ui.separator();
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 32.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if let Some(primary) = sheet.primary {
                        if theme::primary_button_wide(ui, primary, sheet.enabled, 0.0).clicked() {
                            event = Event::Primary;
                        }
                    }
                    if let Some(cancel) = sheet.cancel {
                        if theme::secondary_button(ui, cancel).clicked() {
                            event = Event::Cancel;
                        }
                    }
                },
            );
        });
    if event != Event::Open || !out.is_top_modal || out.any_popup_open {
        return event;
    }
    let (enter, escape) = ctx.input_mut(|i| {
        (
            !elsewhere && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
        )
    });
    if enter && !elsewhere && sheet.primary.is_some() && sheet.enabled {
        Event::Primary
    } else if escape && sheet.cancel.is_some() && !sheet.dirty {
        Event::Cancel
    } else {
        Event::Open
    }
}
