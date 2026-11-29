//! Les feuilles de l'app : « Ajouter un appareil », « Renommer », « Informations techniques » et
//! celles de la sauvegarde.
//! Même grammaire que celles d'Ostal Server (`crates/server-app/src/ui/sheet.rs`) : titre, corps,
//! boutons en bas à droite [Annuler] [Action] ; Entrée déclenche l'action, Échap annule, un clic
//! à côté ne ferme rien.

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Sense, Stroke};
use protocol::events::now_unix;

use super::*;

const WIDTH: f32 = 380.0;

/// Ce qu'une feuille montre en bas.
struct Sheet<'a> {
    title: &'a str,
    cancel: Option<&'a str>,
    primary: Option<&'a str>,
    /// L'action principale est possible.
    enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Open,
    Cancel,
    Primary,
}

fn sheet(ctx: &egui::Context, sheet: Sheet<'_>, body: impl FnOnce(&mut egui::Ui)) -> Answer {
    sheet_with(ctx, sheet, false, body)
}

/// `danger` : l'action détruit quelque chose. Elle est en rouge, « Annuler » est le bouton plein
/// et Entrée annule.
fn sheet_with(
    ctx: &egui::Context,
    sheet: Sheet<'_>,
    danger: bool,
    body: impl FnOnce(&mut egui::Ui),
) -> Answer {
    let t = theme::tokens();
    let p = *t.palette(ctx.global_style().visuals.dark_mode);
    let screen = ctx.content_rect();
    let mut answer = Answer::Open;
    // Lu avant le dessin : un champ rend le focus à Entrée. Un bouton au focus garde Entrée.
    let on_button = ctx.memory(|m| m.focused()).is_some() && !ctx.text_edit_focused();
    let out = egui::Modal::new(egui::Id::unique(("sheet", sheet.title)))
        .backdrop_color(Color32::from_black_alpha(150))
        .frame(
            egui::Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.line))
                .corner_radius(egui::CornerRadius::same(t.radius.card))
                .inner_margin(Margin::symmetric(18, 16)),
        )
        .show(ctx, |ui| {
            ui.set_width(WIDTH.min(screen.width() - 40.0) - 36.0);
            if !sheet.title.is_empty() {
                ui.label(RichText::new(sheet.title).size(t.font.size.title).strong());
                ui.add_space(t.space.sm);
            }
            egui::ScrollArea::vertical()
                .max_height((screen.height() - 150.0).max(120.0))
                .auto_shrink([false, true])
                .show(ui, body);
            ui.add_space(t.space.md);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 28.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    if let Some(primary) = sheet.primary {
                        let clicked = if danger {
                            ui.add_enabled_ui(sheet.enabled, |ui| {
                                theme::destructive_button(ui, primary)
                            })
                            .inner
                            .clicked()
                        } else {
                            theme::primary_button_wide(ui, primary, sheet.enabled, 0.0).clicked()
                        };
                        if clicked {
                            answer = Answer::Primary;
                        }
                    }
                    if let Some(cancel) = sheet.cancel {
                        let button = if danger {
                            theme::primary_button(ui, cancel)
                        } else {
                            theme::secondary_button(ui, cancel)
                        };
                        if button.clicked() {
                            answer = Answer::Cancel;
                        }
                    }
                },
            );
        });
    if answer != Answer::Open || !out.is_top_modal || out.any_popup_open {
        return answer;
    }
    let (enter, escape) = ctx.input_mut(|i| {
        (
            !on_button && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
        )
    });
    if enter && danger {
        Answer::Cancel
    } else if enter && sheet.primary.is_some() && sheet.enabled {
        Answer::Primary
    } else if escape {
        // « Annuler », « Fermer » ou le seul « OK ».
        Answer::Cancel
    } else {
        Answer::Open
    }
}

/// Un avertissement sur fond orangé.
fn warning_box(ui: &mut egui::Ui, text: &str) {
    let p = *theme::palette(ui);
    egui::Frame::new()
        .fill(p.banner_warn)
        .corner_radius(egui::CornerRadius::same(theme::tokens().radius.md))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(text).color(p.text)).wrap());
        });
}

/// Raison affichée pour un appareil qui ne répond plus.
pub(super) fn unreachable_text(status: &WireStatus) -> Option<String> {
    match status {
        WireStatus::Unreachable { code, detail, .. } => {
            Some(api_message(*code, detail.as_deref(), None, 0))
        }
        _ => None,
    }
}

/// Une ligne des informations techniques.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TechRow {
    pub key: &'static str,
    pub value: String,
    /// En orange : à regarder.
    pub warn: bool,
}

pub(super) fn tech_rows(d: &Device, now: f64) -> Vec<TechRow> {
    let mut rows: Vec<TechRow> = Vec::new();
    let mut row = |key, value: String, warn| rows.push(TechRow { key, value, warn });
    match &d.status {
        WireStatus::Online => row("État", "Répond".into(), false),
        WireStatus::Connecting => row("État", "Connexion…".into(), false),
        WireStatus::Unreachable { retry_in_s, .. } => {
            let since = d
                .last_seen
                .map(|t| format!(" depuis {}", devices::clock(t)))
                .unwrap_or_default();
            row("État", format!("Ne répond plus{since}"), true);
            if let Some(why) = unreachable_text(&d.status) {
                row("Motif", why, false);
            }
            if *retry_in_s > 0 {
                row(
                    "Nouvel essai",
                    format!("dans {retry_in_s} s au plus"),
                    false,
                );
            }
        }
    }
    if let Some(battery) = d.battery() {
        let low = d.battery_low();
        let note = if low { " · faible, à remplacer" } else { "" };
        row("Pile", format!("{battery:.0} %{note}"), low);
    }
    let kind = if d.info.device_types.is_empty() {
        "Type inconnu".to_string()
    } else {
        d.info.device_types.join(", ")
    };
    row("Type", kind, false);
    let maker: Vec<String> = [d.info.vendor.clone(), d.info.product.clone()]
        .into_iter()
        .flatten()
        .collect();
    if !maker.is_empty() {
        row("Fabricant", maker.join(" · "), false);
    }
    if d.info.custom_name.is_some() {
        row("Nom de l'appareil", d.info.device_name.clone(), false);
    }
    row("Identifiant", format!("{:016X}", d.info.node_id), false);
    row(
        "Dernière communication",
        d.last_seen.map_or("jamais".into(), |t| ago(now - t)),
        false,
    );
    rows
}

/// Un choix d'icône de « Renommer ».
fn icon_choice(ui: &mut egui::Ui, selected: bool, icon: Option<Symbol>) -> egui::Response {
    let p = *theme::palette(ui);
    let label = icon.map_or("Automatique", Symbol::label);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 34.0), Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, label));
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, p.surface_alt);
    let stroke = if selected {
        Stroke::new(1.5, p.accent_text)
    } else if response.has_focus() {
        Stroke::new(1.5, p.text)
    } else {
        Stroke::new(1.0, p.line)
    };
    painter.rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Inside);
    match icon {
        None => {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Auto",
                egui::FontId::proportional(theme::tokens().font.size.caption),
                p.text,
            );
        }
        Some(symbol) => tile_icons::paint(
            painter,
            rect.center(),
            18.0,
            tile_icons::of_symbol(symbol),
            &p,
            1.0,
        ),
    }
    response.on_hover_text(label)
}

impl MatterApp {
    /// Une feuille de saisie ou de lecture est à l'écran : les menus et Échap lui reviennent.
    /// Une feuille est ouverte dans la fenêtre principale.
    pub(super) fn sheet_open(&self) -> bool {
        self.add_open || (self.rename.is_some() && !self.rename_in_editor) || self.tech.is_some()
    }

    pub(super) fn sheets(&mut self, ctx: &egui::Context) {
        self.add_window(ctx);
        if !self.rename_in_editor {
            self.rename_sheet(ctx);
        }
        self.tech_sheet(ctx);
    }

    /// Les feuilles de la fenêtre « Modifier le plan ».
    pub(super) fn editor_sheets(&mut self, ctx: &egui::Context) {
        if self.rename_in_editor {
            self.rename_sheet(ctx);
        }
        self.floor_sheet(ctx);
    }

    /// « Renommer l'étage… ».
    fn floor_sheet(&mut self, ctx: &egui::Context) {
        let Some((id, name)) = self.floor_rename.as_mut() else {
            return;
        };
        let id = *id;
        let answer = sheet(
            ctx,
            Sheet {
                title: "Renommer l'étage",
                cancel: Some("Annuler"),
                primary: Some("Enregistrer"),
                enabled: !name.trim().is_empty(),
            },
            |ui| {
                let field = ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
                if ui.memory(|m| m.focused()).is_none() {
                    field.request_focus();
                }
            },
        );
        match answer {
            Answer::Primary => {
                if let Some((_, name)) = self.floor_rename.take() {
                    self.plan.set_floor_name(id, &name);
                }
            }
            Answer::Cancel => self.floor_rename = None,
            Answer::Open => {}
        }
    }

    /// « Ajouter un appareil… » : le code, puis l'avancement et le résultat.
    pub(super) fn add_window(&mut self, ctx: &egui::Context) {
        if !self.add_open {
            return;
        }
        let busy = matches!(self.pairing, Pairing::InProgress(_)) || self.model.pairing_busy;
        let done = matches!(self.pairing, Pairing::Success(_)) && !busy;
        let ready = !busy && !done && !self.code.trim().is_empty();
        let (cancel, primary) = if busy {
            (Some("Fermer"), None)
        } else if done {
            (None, Some("OK"))
        } else {
            (Some("Annuler"), Some("Ajouter"))
        };
        let code = &mut self.code;
        let pairing = &self.pairing;
        let answer = sheet(
            ctx,
            Sheet {
                title: "Ajouter un appareil",
                cancel,
                primary,
                enabled: ready || done,
            },
            |ui| {
                let p = *theme::palette(ui);
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.vertical(|ui| {
                            ui.label("Ajout en cours…");
                            if let Pairing::InProgress(step) = pairing {
                                ui.label(RichText::new(step).color(p.text_secondary));
                            }
                        });
                    });
                    return;
                }
                if let Pairing::Success(message) = pairing {
                    theme::state_word(ui, theme::StateWord::Ok, message);
                    return;
                }
                ui.label(
                    RichText::new("Code de l'app Maison (11 chiffres ou « MT:… »)")
                        .color(p.text_secondary),
                );
                let field = ui.add(
                    egui::TextEdit::singleline(code)
                        .hint_text("1234-567-8901")
                        .desired_width(f32::INFINITY),
                );
                // Le curseur est dans le champ à l'ouverture.
                if ui.memory(|m| m.focused()).is_none() {
                    field.request_focus();
                }
                if let Pairing::Failed(message) = pairing {
                    ui.label(RichText::new(message).color(p.error));
                }
            },
        );
        match answer {
            Answer::Primary if done => self.add_open = false,
            Answer::Primary => {
                let code = self.code.trim().to_string();
                self.pair(code);
            }
            Answer::Cancel => self.add_open = false,
            Answer::Open => {}
        }
    }

    /// Les feuilles de « Enregistrer / Reprendre une sauvegarde… ».
    pub(super) fn data_sheets(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.data_dialog else {
            return;
        };
        let ok = |title| Sheet {
            title,
            cancel: None,
            primary: Some("OK"),
            enabled: true,
        };
        let answer = match dialog {
            DataDialog::Busy(text) => {
                let busy = Sheet {
                    title: "",
                    cancel: Some("Fermer"),
                    primary: None,
                    enabled: true,
                };
                // Fermer n'annule pas la demande : sa réponse rouvre la feuille.
                sheet(ctx, busy, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(text.as_str());
                    });
                })
            }
            DataDialog::Message { title, text } => sheet(ctx, ok(title), |ui| {
                ui.label(text.as_str());
            }),
            DataDialog::Saved(path) => sheet(ctx, ok("Sauvegarde enregistrée"), |ui| {
                ui.add(egui::Label::new(RichText::new(path.as_str()).monospace()).wrap());
                ui.add_space(6.0);
                warning_box(
                    ui,
                    "Elle contient les clés de la maison, les mots de passe des caméras et les \
                     heures d'ouverture des portes. Ne la partagez pas et supprimez-la après usage.",
                );
            }),
            DataDialog::ImportStarted => sheet(ctx, ok("Reprise acceptée"), |ui| {
                ui.label(
                    "Le serveur redémarre : la connexion va se couper puis revenir d'elle-même.",
                );
            }),
            DataDialog::ConfirmImport {
                path,
                summary,
                identity_warning,
                replace_armed,
                ..
            } => {
                let other = identity_warning.is_some();
                let confirm = Sheet {
                    title: "Reprendre cette sauvegarde ?",
                    cancel: Some("Annuler"),
                    primary: Some(if other {
                        "Remplacer et reprendre"
                    } else {
                        "Reprendre"
                    }),
                    enabled: !other || *replace_armed,
                };
                sheet_with(ctx, confirm, true, |ui| {
                    let p = *theme::palette(ui);
                    ui.label(&summary.date)
                        .on_hover_text(path.display().to_string());
                    ui.label(
                        RichText::new(&summary.counts)
                            .small()
                            .color(p.text_secondary),
                    );
                    if let Some(disabled) = &summary.disabled {
                        ui.add_space(6.0);
                        ui.colored_label(p.warn, disabled);
                    }
                    if let Some(warning) = identity_warning {
                        ui.add_space(6.0);
                        warning_box(ui, warning);
                    }
                    ui.add_space(6.0);
                    ui.label("Les données du serveur seront remplacées et il redémarrera.");
                    if other {
                        ui.checkbox(replace_armed, "Remplacer ma maison actuelle");
                    }
                })
            }
        };
        let confirming = match &self.data_dialog {
            Some(DataDialog::ConfirmImport {
                identity_warning, ..
            }) => Some(identity_warning.is_some()),
            _ => None,
        };
        match (answer, confirming) {
            (Answer::Open, _) => {}
            (Answer::Primary, Some(replace)) => self.confirm_import(replace),
            _ => self.data_dialog = None,
        }
    }

    /// « Renommer… » : le nom et l'icône.
    fn rename_sheet(&mut self, ctx: &egui::Context) {
        let Some(edit) = self.rename.as_mut() else {
            return;
        };
        let Some(device) = self.model.devices.get(&edit.node_id) else {
            self.rename = None;
            self.rename_in_editor = false;
            return;
        };
        let device_name = device.info.device_name.clone();
        // Sans nom choisi, le nom affiché laissé tel quel n'en devient pas un.
        let untouched = device
            .info
            .custom_name
            .is_none()
            .then(|| device.info.name.clone());
        let answer = sheet(
            ctx,
            Sheet {
                title: "Renommer",
                cancel: Some("Annuler"),
                primary: Some("Enregistrer"),
                enabled: true,
            },
            |ui| {
                let p = *theme::palette(ui);
                ui.label(RichText::new("Nom").color(p.text_secondary));
                let field = ui.add(
                    egui::TextEdit::singleline(&mut edit.name)
                        .hint_text(&device_name)
                        .desired_width(f32::INFINITY),
                );
                field
                    .clone()
                    .on_hover_text("Vide : le nom annoncé par l'appareil");
                if ui.memory(|m| m.focused()).is_none() {
                    field.request_focus();
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Icône").color(p.text_secondary));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for icon in std::iter::once(None).chain(Symbol::ALL.map(Some)) {
                        if icon_choice(ui, edit.icon == icon, icon).clicked() {
                            edit.icon = icon;
                        }
                    }
                });
            },
        );
        match answer {
            Answer::Primary => {
                if let Some(edit) = self.rename.take() {
                    let name = if untouched.as_ref() == Some(&edit.name) {
                        String::new()
                    } else {
                        edit.name
                    };
                    // Depuis le plan : l'icône devient celle de l'appareil, partout.
                    if std::mem::take(&mut self.rename_in_editor) {
                        self.plan.forget_symbol(edit.node_id);
                    }
                    self.customize(edit.node_id, Some(name), edit.icon);
                }
            }
            Answer::Cancel => {
                self.rename = None;
                self.rename_in_editor = false;
            }
            Answer::Open => {}
        }
    }

    /// « Informations techniques… ».
    fn tech_sheet(&mut self, ctx: &egui::Context) {
        let Some(id) = self.tech else {
            return;
        };
        let Some(device) = self.model.devices.get(&id) else {
            self.tech = None;
            return;
        };
        let rows = tech_rows(device, now_unix());
        let bridge = device
            .info
            .bridge
            .and_then(|link| self.model.devices.get(&link.node_id))
            .map(|b| (b.info.node_id, b.info.name.clone()));
        let mut open_bridge = None;
        let answer = sheet(
            ctx,
            Sheet {
                title: "Informations techniques",
                cancel: None,
                primary: Some("OK"),
                enabled: true,
            },
            |ui| {
                let p = *theme::palette(ui);
                egui::Grid::new(("tech", id))
                    .num_columns(2)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for row in &rows {
                            ui.label(RichText::new(row.key).color(p.text_secondary));
                            let color = if row.warn { p.warn } else { p.text };
                            ui.add(egui::Label::new(RichText::new(&row.value).color(color)).wrap());
                            ui.end_row();
                        }
                    });
                if let Some((bridge_id, name)) = &bridge {
                    ui.add_space(6.0);
                    let button = egui::Button::new(format!("Par {name}  ›"))
                        .min_size(egui::vec2(ui.available_width(), 28.0));
                    if ui.add(button).clicked() {
                        open_bridge = Some(*bridge_id);
                    }
                }
            },
        );
        if let Some(bridge_id) = open_bridge {
            self.tech = None;
            self.show_sheet_of(bridge_id);
        } else if answer != Answer::Open {
            self.tech = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::events::Capabilities;
    use protocol::wire::{ErrorCode, WireNode};

    #[test]
    fn technical_information_says_why_a_device_does_not_answer() {
        let mut d = Device::new(WireNode {
            node_id: 0xC3,
            name: "Volet".into(),
            device_name: "Volet".into(),
            custom_name: None,
            icon: None,
            vendor: Some("Exemple".into()),
            product: Some("V1".into()),
            device_types: vec!["Volet / store".into()],
            caps: Capabilities::default(),
            bridge: None,
        });
        d.status = WireStatus::Unreachable {
            code: ErrorCode::DeviceUnreachable,
            detail: Some("le pont ne le voit plus".into()),
            retry_in_s: 30,
        };
        let rows = tech_rows(&d, 100.0);
        let value = |key: &str| {
            rows.iter()
                .find(|r| r.key == key)
                .map(|r| r.value.clone())
                .unwrap_or_default()
        };
        assert!(value("État").starts_with("Ne répond plus"));
        assert!(rows[0].warn);
        assert!(value("Motif").contains("le pont ne le voit plus"));
        assert_eq!(value("Nouvel essai"), "dans 30 s au plus");
        assert_eq!(value("Identifiant"), "00000000000000C3");
        assert_eq!(value("Fabricant"), "Exemple · V1");
        d.status = WireStatus::Online;
        let rows = tech_rows(&d, 100.0);
        assert_eq!(rows[0].value, "Répond");
        assert!(!rows.iter().any(|r| r.key == "Motif"));
    }
}
