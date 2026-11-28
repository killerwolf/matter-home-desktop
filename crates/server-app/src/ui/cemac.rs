//! Les pages « Extensions » et « Ce Mac ».

use eframe::egui::{self, RichText};
use ostal_server_app::controller::State;
use ostal_server_app::dest::{Dest, Page};
use ostal_server_app::overview::Level;
use ostal_server_app::status::Phase;
use ostal_server_app::{system, version};
use ostal_theme as theme;

use super::pages::TROUBLESHOOTING;
use super::{widgets, App, SLEEP_NOTE};

impl App {
    /// Ce qui sort de la maison : la Bbox se règle ici, les autres dans l'app web.
    pub(super) fn extensions_page(&mut self, ui: &mut egui::Ui, st: &State) {
        let Some(hub) = st.hub.as_ref().map(|h| h.0.clone()) else {
            return;
        };
        widgets::page_header(
            ui,
            "Extensions",
            Some("Ce qui se connecte à d'autres services."),
            None,
        );
        let extensions = hub.extensions();
        for view in extensions.list(false) {
            let box_ = extensions.is_box(view.id);
            let mut state = if view.enabled { "Active" } else { "Inactive" }.to_string();
            let mut level = if view.enabled { Level::Ok } else { Level::Info };
            if view.id == ostal_server::extensions::weather::ID {
                let (enabled, weather) = extensions.weather_status();
                if enabled && weather.failing {
                    level = Level::Warn;
                    state = "La dernière vérification a échoué.".into();
                }
            }
            let mut go = false;
            widgets::section(ui, view.name, |ui| {
                ui.horizontal(|ui| {
                    widgets::state_icon(ui, level, 14.0);
                    ui.label(RichText::new(&state).strong());
                });
                widgets::hint(ui, view.disclosure);
                if box_ {
                    go = ui.link("Elle se règle ici, sur ce Mac").clicked();
                } else if let Some(url) = &st.url {
                    if ui.button("Modifier dans l'app web").clicked() {
                        system::open_url(url);
                    }
                }
            });
            if go {
                self.go(Dest::page(Page::Presence));
            }
        }
    }

    pub(super) fn this_mac_page(&mut self, ui: &mut egui::Ui, st: &State) {
        widgets::page_header(ui, "Ce Mac", None, None);
        if let Some(migrated) = &st.migrated {
            widgets::section(ui, "Ancienne application", |ui| {
                ui.label(migrated);
            });
        }
        // À l'arrêt, le dépannage passe en tête.
        let stopped = st.phase != Phase::Running;
        if stopped {
            self.troubleshooting(ui, st);
        }
        widgets::section(ui, "Démarrage et veille", |ui| {
            self.login_choice(ui);
            ui.add_space(4.0);
            widgets::hint(ui, SLEEP_NOTE);
        });
        widgets::section(ui, "Sauvegarde", |ui| {
            ui.label("La sauvegarde se fait depuis l'app Mac Ostal (pas depuis cette fenêtre) : menu Fichier → « Exporter mes données… ». Elle produit un fichier « .ostal » à garder comme un secret (il contient les clés de la maison et les mots de passe des caméras).");
            widgets::hint(ui, "Pour la reprendre sur un nouveau Mac : installez Ostal Server, et choisissez « Reprendre une sauvegarde » au premier lancement.");
        });
        if !stopped {
            self.troubleshooting(ui, st);
        }
    }

    fn troubleshooting(&mut self, ui: &mut egui::Ui, st: &State) {
        let p = theme::palette(ui);
        widgets::section(ui, "Dépannage", |ui| {
            ui.label("Trois pannes courantes, puis le journal technique.");
            ui.add_space(4.0);
            for (title, text) in TROUBLESHOOTING {
                ui.label(RichText::new(title).strong());
                widgets::hint(ui, text);
                ui.add_space(4.0);
            }
            ui.label(RichText::new("Dans tous les cas").strong());
            widgets::hint(ui, "Le journal technique est le fichier où le serveur note ce qu'il fait. Si rien de ce qui précède ne suffit, c'est lui qu'on vous demandera.");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Ouvrir le journal technique").clicked() {
                    system::open_file(&st.log_path);
                }
                if ui.button("Montrer le dossier des données").clicked() {
                    system::open_folder(&st.data_dir);
                }
            });
            ui.add_space(4.0);
            egui::Grid::new("about").num_columns(2).show(ui, |ui| {
                theme::detail_row(ui, "Version", version::display_version());
                ui.label(RichText::new("Données").color(p.text_secondary));
                ui.add(egui::Label::new(st.data_dir.display().to_string()).wrap());
                ui.end_row();
            });
        });
    }
}
