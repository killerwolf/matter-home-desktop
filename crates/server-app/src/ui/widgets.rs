//! Les briques de la fenêtre, dessinées avec les tokens partagés avec le client (crate
//! `ostal-theme`) : carte, ligne d'état, étape numérotée, texte d'aide. Des aplats et des
//! traits fins, comme dans le client : ni ombre, ni animation.

use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, RichText, Sense, Stroke, Vec2};
use ostal_server_app::overview::Level;
use ostal_theme as theme;

pub fn level_color(ui: &egui::Ui, level: Level) -> Color32 {
    let p = theme::palette(ui);
    match level {
        Level::Ok => p.ok,
        Level::Info => p.text_secondary,
        Level::Warn => p.warn,
        Level::Error => p.error,
    }
}

/// Un point de couleur (état d'une ligne).
pub fn dot(ui: &mut egui::Ui, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(rect.center(), size / 2.0, color);
}

fn framed<R>(ui: &mut egui::Ui, fill: Color32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = theme::tokens();
    let inner = theme::card_frame(ui)
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner;
    ui.add_space(t.space.md);
    inner
}

/// Une carte : fond `surface`, trait fin, sur toute la largeur.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let fill = theme::palette(ui).surface;
    framed(ui, fill, add)
}

/// Une carte avec son titre.
pub fn section<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card(ui, |ui| {
        section_title(ui, title);
        add(ui)
    })
}

pub fn section_title(ui: &mut egui::Ui, title: &str) {
    let t = theme::tokens();
    ui.label(RichText::new(title).size(super::text::title()).strong());
    ui.add_space(t.space.xs);
}

/// Un texte d'aide, discret.
pub fn hint(ui: &mut egui::Ui, text: &str) {
    let p = theme::palette(ui);
    ui.add(egui::Label::new(RichText::new(text).small().color(p.text_secondary)).wrap());
}

/// L'icône d'un état, dessinée (aucune police ne garantit les symboles) : cercle coché, triangle,
/// cercle « ! » ou anneau, de la couleur de l'état. La forme dit l'état sans la couleur.
pub fn state_icon(ui: &mut egui::Ui, level: Level, size: f32) {
    let color = level_color(ui, level);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_state(ui.painter(), rect, level, color);
}

pub fn paint_state(painter: &egui::Painter, rect: egui::Rect, level: Level, color: Color32) {
    let k = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * k;
    let stroke = Stroke::new((2.0 * k).clamp(1.5, 2.0), color);
    let mark = |painter: &egui::Painter, top: f32, bottom: f32, dot: f32| {
        painter.line_segment([at(12.0, top), at(12.0, bottom)], stroke);
        painter.circle_filled(at(12.0, dot), stroke.width * 0.7, color);
    };
    match level {
        Level::Ok => {
            painter.circle_stroke(rect.center(), 10.0 * k, stroke);
            painter.add(egui::Shape::line(
                vec![at(7.5, 12.5), at(10.8, 15.8), at(16.5, 9.0)],
                stroke,
            ));
        }
        Level::Warn => {
            painter.add(egui::Shape::closed_line(
                vec![at(12.0, 3.0), at(22.0, 20.5), at(2.0, 20.5)],
                stroke,
            ));
            mark(painter, 9.0, 13.5, 17.0);
        }
        Level::Error => {
            painter.circle_stroke(rect.center(), 10.0 * k, stroke);
            mark(painter, 7.5, 13.0, 16.5);
        }
        Level::Info => {
            painter.circle_stroke(rect.center(), 9.0 * k, stroke);
        }
    }
}

/// Un chevron dessiné : « › » (fermé) ou « ⌄ » (ouvert).
pub fn chevron(ui: &egui::Ui, at: egui::Pos2, open: bool, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    let painter = ui.painter();
    if open {
        painter.line_segment(
            [at + Vec2::new(-4.0, -2.0), at + Vec2::new(0.0, 2.0)],
            stroke,
        );
        painter.line_segment(
            [at + Vec2::new(0.0, 2.0), at + Vec2::new(4.0, -2.0)],
            stroke,
        );
    } else {
        painter.line_segment(
            [at + Vec2::new(-2.0, -4.0), at + Vec2::new(2.0, 0.0)],
            stroke,
        );
        painter.line_segment(
            [at + Vec2::new(2.0, 0.0), at + Vec2::new(-2.0, 4.0)],
            stroke,
        );
    }
}

/// Un bandeau d'erreur : la cause, « Réessayer » si on peut reprendre, et « ✕ ». Rend
/// `(réessayer, fermer)`.
pub fn error_notice(ui: &mut egui::Ui, text: &str, retry: bool) -> (bool, bool) {
    let p = theme::palette(ui);
    let (mut again, mut close) = (false, false);
    theme::error_banner(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                close = ui
                    .add(egui::Button::new(RichText::new("✕").color(p.text_secondary)).frame(false))
                    .on_hover_text("Fermer")
                    .clicked();
                if retry {
                    again = theme::primary_button(ui, "Réessayer").clicked();
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(text).color(p.text)).wrap());
                });
            });
        });
    });
    ui.add_space(theme::tokens().space.sm);
    (again, close)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    /// Pas encore.
    Todo,
    /// C'est l'étape à faire maintenant.
    Current,
    Done,
}

/// Une étape numérotée d'une marche à suivre : une pastille (numéro, ou coche quand c'est fait)
/// et son contenu à droite.
pub fn step(ui: &mut egui::Ui, number: usize, state: StepState, add: impl FnOnce(&mut egui::Ui)) {
    let t = theme::tokens();
    let p = theme::palette(ui);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = t.space.sm;
        let size = 20.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let (c, r) = (rect.center(), size / 2.0);
        let painter = ui.painter();
        let number_text = |color: Color32| {
            painter.text(
                c,
                Align2::CENTER_CENTER,
                number.to_string(),
                FontId::proportional(super::text::caption() + 1.0),
                color,
            );
        };
        match state {
            StepState::Done => {
                painter.circle_filled(c, r, p.ok);
                // La coche est dessinée (aucune police ne la garantit).
                let stroke = Stroke::new(1.8, p.on_accent);
                painter.line_segment([c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.5, 3.5)], stroke);
                painter.line_segment([c + Vec2::new(-1.5, 3.5), c + Vec2::new(4.5, -3.5)], stroke);
            }
            StepState::Current => {
                painter.circle_filled(c, r, p.accent);
                number_text(p.on_accent);
            }
            StepState::Todo => {
                painter.circle_stroke(c, r - 0.5, Stroke::new(1.0, p.text_secondary));
                number_text(p.text_secondary);
            }
        }
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    });
    ui.add_space(t.space.sm);
}

/// Une valeur à recopier (adresse, code) : en chasse fixe sur un aplat, qui passe à la ligne.
pub fn value_box(ui: &mut egui::Ui, value: &str) {
    let t = theme::tokens();
    let p = theme::palette(ui);
    egui::Frame::new()
        .fill(p.surface_alt)
        .corner_radius(egui::CornerRadius::same(t.radius.sm))
        .inner_margin(egui::Margin::symmetric(t.space.sm as i8, t.space.xs as i8))
        .show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(value).monospace().color(p.text)).wrap());
        });
}

/// L'en-tête d'une page : le titre, une phrase d'état et, à droite, l'action principale (une
/// seule par écran). Rend `true` quand elle est cliquée.
pub fn page_header(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: Option<&str>,
    action: Option<&str>,
) -> bool {
    let t = theme::tokens();
    let p = theme::palette(ui);
    let mut clicked = false;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 44.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            if let Some(action) = action {
                let button = egui::Button::new(RichText::new(action).color(p.on_accent).strong())
                    .fill(p.accent)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(0.0, 32.0))
                    .corner_radius(egui::CornerRadius::same(t.radius.md));
                clicked = ui.add(button).clicked();
                ui.add_space(t.space.md);
            }
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    egui::Label::new(RichText::new(title).size(super::text::heading()).strong())
                        .wrap(),
                );
                if let Some(subtitle) = subtitle {
                    ui.add(
                        egui::Label::new(RichText::new(subtitle).color(p.text_secondary)).wrap(),
                    );
                }
            });
        },
    );
    ui.add_space(t.space.md);
    clicked
}

/// Une rangée qui mène ailleurs : un titre, sa valeur (avec l'icône de son état) et un chevron.
/// La rangée entière est cliquable.
pub fn nav_row(ui: &mut egui::Ui, level: Level, title: &str, value: &str) -> bool {
    let p = theme::palette(ui);
    let id = ui.next_auto_id();
    let top = ui.cursor().min;
    let hover = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.hovered() || r.has_focus());
    let background = ui.painter().add(egui::Shape::Noop);
    let inner = ui.horizontal_top(|ui| {
        ui.set_min_height(22.0);
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.allocate_ui_with_layout(Vec2::new(152.0, 18.0), Layout::top_down(Align::Min), |ui| {
            ui.set_min_width(152.0);
            ui.label(RichText::new(title).strong());
        });
        ui.vertical(|ui| {
            ui.add_space(2.0);
            state_icon(ui, level, 14.0);
        });
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 18.0).max(80.0));
            ui.add(egui::Label::new(RichText::new(value).color(p.text)).wrap());
        });
    });
    let rect = egui::Rect::from_min_max(
        top,
        egui::pos2(top.x + ui.available_width(), inner.response.rect.bottom()),
    );
    let response = ui.interact(rect, id, Sense::click());
    ui.skip_ahead_auto_ids(1);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{title} : {value}"))
    });
    if hover {
        ui.painter().set(
            background,
            egui::Shape::rect_filled(rect.expand2(Vec2::new(6.0, 3.0)), 6.0, p.surface_alt),
        );
    }
    chevron(
        ui,
        egui::pos2(rect.right() - 6.0, rect.center().y),
        false,
        p.text_secondary,
    );
    ui.add_space(6.0);
    response.clicked()
}

/// Un contrôle segmenté (contour de contrôle à 3:1). Rend l'indice cliqué.
pub fn segmented(ui: &mut egui::Ui, labels: &[&str], selected: usize) -> Option<usize> {
    let t = theme::tokens();
    let p = theme::palette(ui);
    let mut clicked = None;
    egui::Frame::new()
        .stroke(Stroke::new(1.0, p.control_line))
        .corner_radius(egui::CornerRadius::same(t.radius.md))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let width = (ui.available_width() - 2.0 * (labels.len() as f32 - 1.0))
                    / labels.len() as f32;
                for (i, label) in labels.iter().enumerate() {
                    let mut word = RichText::new(*label);
                    let fill = if i == selected {
                        word = word.strong().color(p.on_accent);
                        p.accent
                    } else {
                        word = word.color(p.text);
                        Color32::TRANSPARENT
                    };
                    let button = egui::Button::selectable(i == selected, word)
                        .fill(fill)
                        .min_size(Vec2::new(width, 26.0))
                        .corner_radius(egui::CornerRadius::same(t.radius.sm));
                    if ui.add(button).clicked() {
                        clicked = Some(i);
                    }
                }
            });
        });
    clicked
}

/// Un réglage à deux états : son nom et ce qu'il fait à gauche, l'état écrit (« Actif » ou
/// « Inactif ») et l'interrupteur à droite. Rend `true` quand on vient de le basculer.
pub fn switch_row(ui: &mut egui::Ui, title: &str, help: &str, on: &mut bool) -> bool {
    let p = theme::palette(ui);
    let mut changed = false;
    ui.horizontal_top(|ui| {
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            ui.add_space(2.0);
            changed = theme::toggle_switch(ui, on, title).changed();
            ui.label(RichText::new(if *on { "Actif" } else { "Inactif" }).color(p.text_secondary));
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                if !help.is_empty() {
                    hint(ui, help);
                }
            });
        });
    });
    changed
}

/// Un champ nommé sur toute la largeur, avec son erreur dessous (contour et texte `error`).
pub fn field(
    ui: &mut egui::Ui,
    label: &str,
    text: &mut String,
    password: bool,
    hint_text: &str,
    error: Option<&str>,
) -> egui::Response {
    let p = theme::palette(ui);
    let name = ui.label(label);
    let response = ui
        .add(
            egui::TextEdit::singleline(text)
                .desired_width(f32::INFINITY)
                .password(password)
                .hint_text(hint_text),
        )
        .labelled_by(name.id);
    if let Some(error) = error {
        ui.painter().rect_stroke(
            response.rect,
            4.0,
            Stroke::new(1.0, p.error),
            egui::StrokeKind::Outside,
        );
        error_line(ui, error);
    }
    ui.add_space(6.0);
    response
}

/// Une erreur sous ce qu'elle concerne : l'icône et la phrase.
pub fn error_line(ui: &mut egui::Ui, text: &str) {
    let p = theme::palette(ui);
    ui.horizontal(|ui| {
        state_icon(ui, Level::Error, 13.0);
        ui.add(egui::Label::new(RichText::new(text).color(p.error)).wrap());
    });
}

/// Le fil d'une fiche : « ‹ Caméras », puis son titre et sa phrase. Rend `true` pour revenir.
pub fn fiche_header(ui: &mut egui::Ui, parent: &str, title: &str, subtitle: &str) -> bool {
    let back = ui.link(format!("‹ {parent}")).clicked();
    page_header(ui, title, (!subtitle.is_empty()).then_some(subtitle), None);
    back
}

/// Une ligne « nom : valeur » avec, à droite, un bouton secondaire. Rend `true` au clic.
pub fn value_row(ui: &mut egui::Ui, title: &str, value: &str, action: Option<&str>) -> bool {
    let p = theme::palette(ui);
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(action) = action {
                clicked = theme::secondary_button(ui, action).clicked();
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                    if !value.is_empty() {
                        ui.add(
                            egui::Label::new(RichText::new(value).color(p.text_secondary)).wrap(),
                        );
                    }
                });
            });
        });
    });
    ui.add_space(4.0);
    clicked
}
