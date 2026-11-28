//! La fiche « Descriptions par IA » et la feuille de la clé Anthropic (saisie une fois, jamais
//! réaffichée). Les réglages s'enregistrent dès qu'on les change. Les textes sont dans
//! `ostal_server_app::descriptions`.

use std::sync::Arc;

use eframe::egui::{self, RichText};
use ostal_server::descriptions::settings::{CameraFilter, Model, Settings};
use ostal_server::hub::Hub;
use ostal_server_app::confirm::{self, Confirmation};
use ostal_server_app::descriptions::{
    filter_label, model_line, parse_cap, ON_OPEN_NOTE, PRIVACY_NOTE, RULES_NOTE, SPEND_NOTE,
};
use ostal_server_app::system::{self, HelpPage};
use ostal_theme as theme;
use protocol::wire::DetectedClass;

use crate::ui::{sheet, widgets};

#[derive(Default)]
pub struct DescriptionsUi {
    /// La clé saisie : vidée dès qu'elle est enregistrée, jamais affichée en clair.
    key: String,
    /// La saisie du plafond (lue des réglages au premier affichage).
    cap: Option<String>,
    error: Option<String>,
}

/// Ce que la page demande à la fenêtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Back,
    Key,
}

impl DescriptionsUi {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Une clé est en cours de saisie.
    pub fn typing(&self) -> bool {
        !self.key.is_empty()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, hub: &Arc<Hub>) -> Option<Ask> {
        let descriptions = hub.detection().descriptions();
        let has_key = descriptions.has_key();
        let saved = descriptions.settings();
        let mut draft = saved.clone();
        let mut ask = None;
        if ui.link("‹ Caméras").clicked() {
            ask = Some(Ask::Back);
        }
        let status = match (saved.enabled, has_key) {
            (_, false) => "Inactives : il manque la clé Anthropic.",
            (true, true) => "Actives.",
            (false, true) => "Inactives : rien n'est envoyé.",
        };
        if widgets::page_header(
            ui,
            "Descriptions par IA",
            Some(status),
            (!has_key).then_some("Ajouter la clé Anthropic…"),
        ) {
            ask = Some(Ask::Key);
        }
        widgets::card(ui, |ui| {
            ui.add_enabled_ui(has_key, |ui| {
                widgets::switch_row(
                    ui,
                    "Décrire ce que voient les caméras",
                    "Quand une caméra voit quelqu'un, une IA écrit une phrase qui le décrit, par exemple « Une personne dépose un colis ».",
                    &mut draft.enabled,
                );
            });
            widgets::hint(ui, PRIVACY_NOTE);
        });
        let mut change_key = false;
        let mut remove = false;
        widgets::card(ui, |ui| {
            if has_key {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Clé Anthropic").strong());
                    ui.label("enregistrée");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        remove = theme::destructive_button(ui, "Retirer la clé…").clicked();
                        change_key = theme::secondary_button(ui, "Changer…").clicked();
                    });
                });
            } else {
                widgets::value_row(ui, "Clé Anthropic", "Pas de clé enregistrée", None);
            }
        });
        let cameras = hub.camera_admin_list();
        let cap_text = self.cap.get_or_insert_with(|| saved.daily_cap.to_string());
        let mut cap_error = false;
        widgets::section(ui, "Réglages", |ui| {
            if !has_key {
                widgets::hint(ui, "Disponibles avec une clé.");
            }
            ui.add_enabled_ui(has_key, |ui| {
                settings_ui(ui, &mut draft, &cameras);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Pas plus de").strong());
                    ui.add(egui::TextEdit::singleline(cap_text).desired_width(70.0));
                    ui.label("descriptions par jour");
                });
                match parse_cap(cap_text) {
                    Some(cap) => draft.daily_cap = cap,
                    None => cap_error = true,
                }
                if cap_error {
                    widgets::error_line(ui, "Le plafond doit être un nombre entre 1 et 100 000.");
                }
                widgets::hint(ui, "Au-delà, l'événement reste sans description.");
                widgets::hint(ui, SPEND_NOTE);
                widgets::hint(ui, RULES_NOTE);
            });
            widgets::hint(ui, "Chaque réglage est enregistré dès que vous le changez.");
        });
        // Enregistré tout de suite : pas de bouton perdu en bas de page.
        if has_key && draft != saved {
            self.error = descriptions.update(draft).err().map(|e| e.to_string());
        }
        if let Some(e) = &self.error {
            widgets::error_line(ui, e);
        }
        if change_key {
            ask = Some(Ask::Key);
        }
        if remove && confirm::ask(&Confirmation::RemoveApiKey) {
            self.error = descriptions.set_api_key(None).err().map(|e| e.to_string());
        }
        ask
    }

    /// La feuille de la clé. Rend `true` quand elle se ferme.
    pub fn key_sheet(&mut self, ctx: &egui::Context, hub: &Arc<Hub>) -> bool {
        let spec = sheet::Sheet {
            primary: Some("Enregistrer la clé"),
            enabled: !self.key.trim().is_empty(),
            dirty: !self.key.is_empty(),
            ..sheet::Sheet::new("Clé Anthropic")
        };
        let (key, error) = (&mut self.key, self.error.clone());
        let event = sheet::show(ctx, spec, |ui| {
            ui.label("Les descriptions utilisent votre propre compte Anthropic. Créez une clé dans la console, puis collez-la ici.");
            widgets::hint(
                ui,
                &format!(
                    "Sur {} : créez un compte, ajoutez un moyen de paiement, puis « API keys » → « Create key ».",
                    HelpPage::AnthropicConsole.shown()
                ),
            );
            if ui.button("Ouvrir la console Anthropic").clicked() {
                system::open_help(HelpPage::AnthropicConsole);
            }
            ui.add_space(6.0);
            widgets::field(ui, "Votre clé", key, true, "sk-ant-…", error.as_deref());
            widgets::hint(
                ui,
                "Elle reste sur ce Mac et ne s'affiche plus jamais après l'enregistrement.",
            );
        });
        match event {
            sheet::Event::Open => false,
            sheet::Event::Cancel => {
                self.reset();
                true
            }
            sheet::Event::Primary => {
                match hub.detection().descriptions().set_api_key(Some(&self.key)) {
                    Ok(()) => {
                        self.reset();
                        true
                    }
                    Err(e) => {
                        self.error = Some(e.to_string());
                        false
                    }
                }
            }
        }
    }
}

fn settings_ui(
    ui: &mut egui::Ui,
    draft: &mut Settings,
    cameras: &[ostal_server::cameras::CameraAdmin],
) {
    ui.label(RichText::new("Modèle").strong());
    for model in Model::ALL {
        ui.radio_value(&mut draft.model, model, model_line(model));
    }
    ui.add_space(6.0);
    ui.checkbox(&mut draft.on_open, "Décrire dès l'ouverture du passage");
    widgets::hint(ui, ON_OPEN_NOTE);
    ui.add_space(6.0);
    ui.label(RichText::new("Caméras décrites").strong());
    let kinds = [
        CameraFilter::All,
        CameraFilter::Exterior,
        CameraFilter::List(Vec::new()),
    ];
    for kind in kinds {
        let selected = std::mem::discriminant(&draft.cameras) == std::mem::discriminant(&kind);
        if ui.radio(selected, filter_label(&kind)).clicked() && !selected {
            draft.cameras = kind;
        }
    }
    if let CameraFilter::List(ids) = &mut draft.cameras {
        for camera in cameras {
            let mut on = ids.contains(&camera.id);
            if ui.checkbox(&mut on, &camera.name).changed() {
                if on {
                    ids.push(camera.id);
                } else {
                    ids.retain(|id| *id != camera.id);
                }
            }
        }
    }
    ui.add_space(6.0);
    ui.label(RichText::new("Ce qui est décrit").strong());
    ui.horizontal(|ui| {
        for class in DetectedClass::ALL {
            let mut on = draft.classes.contains(&class);
            if ui.checkbox(&mut on, class.label()).changed() {
                if on {
                    draft.classes.push(class);
                } else {
                    draft.classes.retain(|c| *c != class);
                }
            }
        }
    });
}
