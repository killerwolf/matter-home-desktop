//! La première installation, en pleine fenêtre et sans barre latérale : votre maison (ou la
//! reprise d'une sauvegarde), votre compte, ce Mac, puis « c'est prêt ». La fenêtre ne disparaît
//! plus à la fin : elle passe à la Vue d'ensemble.

use eframe::egui::{self, RichText};
use ostal_server::backup;
use ostal_server::setup::{self, IdentityState};
use ostal_server_app::confirm::{self, Confirmation};
use ostal_server_app::controller::{Cmd, Notice, State};
use ostal_server_app::dest::{Dest, Page};
use ostal_server_app::{agent, welcome};
use ostal_theme as theme;
use std::sync::mpsc;

use super::pages::notice_label;
use super::widgets;
use super::{inspect_backup, App, Setup, SLEEP_NOTE};

/// Les étapes de la première installation.
const SETUP_STEPS: usize = 4;

/// L'en-tête d'une étape.
fn setup_header(ui: &mut egui::Ui, step: usize, title: &str) {
    let p = theme::palette(ui);
    ui.label(
        RichText::new(format!(
            "Première installation · étape {step} sur {SETUP_STEPS}"
        ))
        .small()
        .color(p.text_secondary),
    );
    ui.heading(title);
    ui.add_space(8.0);
}

impl App {
    pub(super) fn identity_page(
        &mut self,
        ui: &mut egui::Ui,
        st: &State,
        unreadable: Option<&str>,
    ) {
        let restoring = matches!(self.setup_page, Setup::Restore(_));
        setup_header(
            ui,
            1,
            if restoring {
                "Reprendre une sauvegarde"
            } else {
                "Votre maison"
            },
        );
        if let Some(n) = &st.notice {
            notice_label(ui, n);
            ui.add_space(6.0);
        }
        if restoring {
            self.restore_page(ui);
            return;
        }
        ui.label("Ce Mac va devenir le serveur de votre maison : il pilote vos appareils Matter, exécute les automatismes et garde l'historique des capteurs, jour et nuit.");
        ui.add_space(8.0);
        if let Some(reason) = unreadable {
            widgets::error_line(ui, &format!("Les données de la maison présentes sur ce Mac sont illisibles ({reason}). Rien n'a été modifié. Vous pouvez reprendre une sauvegarde pour les remplacer."));
        }
        let new_home = matches!(self.setup_page, Setup::NewHome);
        if unreadable.is_none() {
            let (mut open, mut go, mut back) = (false, false, false);
            widgets::card(ui, |ui| {
                ui.label(RichText::new("Nouvelle maison").strong());
                ui.label("Vous partez de zéro : vous ajouterez ensuite vos appareils depuis l'app Ostal.");
                if new_home {
                    ui.add_space(4.0);
                    ui.label("Une nouvelle maison repart de zéro. Les appareils ajoutés à une autre installation ne seront pas reconnus : il faudra les ajouter de nouveau. Si vous avez une sauvegarde, reprenez-la.");
                    ui.horizontal(|ui| {
                        go = theme::primary_button(ui, "Créer la maison").clicked();
                        back = ui.button("Annuler").clicked();
                    });
                } else {
                    open = theme::primary_button(ui, "Nouvelle maison").clicked();
                }
            });
            if open {
                self.setup_page = Setup::NewHome;
            }
            if go {
                let _ = self.handle.tx.send(Cmd::NewHome);
            }
            if go || back {
                self.setup_page = Setup::Start;
            }
        }
        let (mut pick, mut abandon) = (false, false);
        let picking = self.picking.is_some();
        widgets::card(ui, |ui| {
            ui.label(RichText::new("J'ai une sauvegarde").strong());
            ui.label("Un fichier « .ostal » (ou « .matterhome ») : vos appareils, pièces et automatismes reviennent, rien n'est à réinstaller.");
            if picking {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Lecture de la sauvegarde…");
                });
            } else {
                pick = theme::secondary_button(ui, "J'ai une sauvegarde…").clicked();
            }
            if setup::import_in_progress(&st.data_dir) {
                ui.add_space(6.0);
                ui.label("Une reprise de sauvegarde précédente n'est pas terminée.");
                abandon = theme::destructive_button(ui, "Abandonner la reprise de sauvegarde…")
                    .clicked()
                    && confirm::ask(&Confirmation::AbandonImport);
            }
        });
        if pick {
            self.pick_backup(&ui.ctx().clone(), st);
        }
        if abandon {
            let _ = self.handle.tx.send(Cmd::AbandonImport);
        }
        self.demo_trial(ui);
        widgets::section(ui, "Avant de commencer", |ui| {
            for line in welcome::PREREQUISITES {
                ui.label(format!("•  {line}"));
            }
        });
        egui::CollapsingHeader::new("Ce qui sort de ce Mac").show(ui, |ui| {
            widgets::hint(ui, welcome::PRIVACY_PROMISE);
            for line in welcome::PRIVACY_EXCEPTIONS {
                widgets::hint(ui, &format!("•  {line}"));
            }
        });
    }

    fn restore_page(&mut self, ui: &mut egui::Ui) {
        let Setup::Restore(r) = &mut self.setup_page else {
            return;
        };
        let (mut back, mut go) = (false, false);
        widgets::card(ui, |ui| {
            egui::Grid::new("restore_summary")
                .num_columns(2)
                .show(ui, |ui| {
                    theme::detail_row(
                        ui,
                        "Fichier",
                        r.file
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                    );
                });
            ui.label(format!("Contenu : {}", r.summary));
            ui.label(format!(
                "Maison de la sauvegarde : {}",
                r.comparison.incoming.describe()
            ));
            ui.label(match &r.comparison.current {
                IdentityState::Missing => {
                    "Maison actuelle de ce Mac : aucune (rien n'est remplacé).".to_string()
                }
                IdentityState::Present(c) => {
                    format!("Maison actuelle de ce Mac : {}", c.describe())
                }
                IdentityState::Unreadable(e) => {
                    format!("Maison actuelle de ce Mac : illisible ({e})")
                }
            });
            if r.comparison.differs {
                ui.add_space(6.0);
                let p = theme::palette(ui);
                ui.colored_label(p.warn, setup::replace_refusal_for_app());
                ui.checkbox(
                    &mut r.replace_ack,
                    "Je veux bien remplacer la maison actuelle (l'ancien dossier est conservé)",
                );
            } else if matches!(r.comparison.current, IdentityState::Present(_)) {
                ui.label("C'est la même maison : vos appareils restent reconnus.");
            }
            ui.add_space(6.0);
            ui.label(setup::OTHER_INSTANCES_REMINDER);
            ui.checkbox(
                &mut r.stopped_ack,
                "L'ancienne app est arrêtée sur tous mes Mac",
            );
        });
        let ready = r.stopped_ack && (!r.comparison.differs || r.replace_ack);
        if !ready {
            widgets::hint(ui, "Cochez les cases pour continuer.");
        }
        ui.horizontal(|ui| {
            back = ui.button("Retour").clicked();
            go = theme::primary_button_wide(ui, "Reprendre cette sauvegarde", ready, 0.0).clicked();
        });
        if go {
            let _ = self.handle.tx.send(Cmd::Import {
                file: r.file.clone(),
                replace_identity: r.comparison.differs && r.replace_ack,
            });
        }
        if go || back {
            self.setup_page = Setup::Start;
        }
    }

    /// « Essayer avec des appareils simulés » : lance la démonstration dans un autre processus.
    fn demo_trial(&mut self, ui: &mut egui::Ui) {
        let open = self.demo_session.is_open();
        let mut start = false;
        let mut stop = false;
        widgets::section(ui, "Pas encore d'appareils ? Essayez d'abord", |ui| {
            ui.label("Une démonstration s'ouvre dans une autre fenêtre, avec des appareils simulés (thermomètres, porte, prise, volets). Elle n'utilise ni vos appareils ni les données de ce Mac, et ne laisse rien derrière elle.");
            ui.add_space(4.0);
            if open {
                ui.label("La démonstration est ouverte : son icône est dans la barre de menus.");
                stop = theme::secondary_button(ui, "Fermer la démonstration").clicked();
            } else {
                start = theme::secondary_button(ui, "Essayer avec des appareils simulés").clicked();
            }
            if let Some(e) = &self.demo_error {
                ui.colored_label(theme::palette(ui).error, e);
            }
        });
        if start {
            self.demo_error = std::env::current_exe()
                .and_then(|exe| self.demo_session.start(&exe))
                .err()
                .map(|e| {
                    log::warn!("démonstration impossible : {e}");
                    "La démonstration n'a pas pu s'ouvrir. Quittez puis rouvrez Ostal Server, et réessayez.".to_string()
                });
        }
        if stop {
            self.demo_session.stop();
        }
        ui.add_space(8.0);
    }

    /// Le sélecteur de fichier reste sur le fil principal ; la lecture et l'analyse du fichier
    /// (qui peut être gros) se font dans un fil, le résultat revient par `picking`.
    fn pick_backup(&mut self, ctx: &egui::Context, st: &State) {
        let Some(file) = rfd::FileDialog::new()
            .set_title("Choisir une sauvegarde Ostal")
            .add_filter("Sauvegarde Ostal", &backup::OPEN_EXTENSIONS)
            .pick_file()
        else {
            return;
        };
        let (tx, rx) = mpsc::channel();
        let (ctx, data_dir) = (ctx.clone(), st.data_dir.clone());
        std::thread::spawn(move || {
            let _ = tx.send(inspect_backup(&data_dir, file));
            ctx.request_repaint();
        });
        self.local_notice = None;
        self.picking = Some(rx);
    }

    /// Reçoit le résultat de l'analyse, s'il est arrivé.
    pub(super) fn poll_picking(&mut self) {
        let Some(rx) = &self.picking else { return };
        match rx.try_recv() {
            Ok(Ok(restore)) => {
                self.setup_page = Setup::Restore(Box::new(restore));
                self.picking = None;
            }
            Ok(Err(message)) => {
                self.local_notice = Some(Notice::Err(message));
                self.local_retry = None;
                self.picking = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => self.picking = None,
        }
    }

    /// Le premier compte. Les autres se créent ensuite dans la page Comptes.
    pub(super) fn account_page(&mut self, ui: &mut egui::Ui, st: &State) {
        setup_header(ui, 2, "Votre compte");
        ui.label("C'est avec cet identifiant et ce mot de passe que vous ouvrirez Ostal sur vos autres appareils (ordinateur, iPhone). Notez-les : vous ajouterez les comptes des autres personnes ensuite, dans la page Comptes.");
        if let Some(n) = &st.notice {
            ui.add_space(6.0);
            notice_label(ui, n);
        }
        ui.add_space(8.0);
        widgets::field(ui, "Identifiant", &mut self.form.username, false, "", None);
        widgets::field(
            ui,
            "Mot de passe",
            &mut self.form.password,
            true,
            "10 caractères au minimum",
            None,
        );
        widgets::field(
            ui,
            "Confirmez le mot de passe",
            &mut self.form.confirm,
            true,
            "",
            None,
        );
        let check = self.form.check();
        // La raison du bouton grisé se lit dès l'ouverture : en erreur une fois qu'on a écrit.
        if let Err(e) = &check {
            if self.form.password.is_empty() && self.form.username.is_empty() {
                widgets::hint(ui, e);
            } else {
                widgets::error_line(ui, e);
            }
        }
        ui.add_space(8.0);
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let clicked =
            theme::primary_button_wide(ui, "Créer le compte", check.is_ok(), 0.0).clicked();
        if check.is_ok() && (clicked || enter) {
            let (username, password) = (
                self.form.username.clone(),
                std::mem::take(&mut self.form.password),
            );
            self.form.confirm.clear();
            let _ = self
                .handle
                .tx
                .send(Cmd::CreateAccount { username, password });
        }
    }

    /// Les deux dernières étapes : ce Mac, puis « c'est prêt ».
    pub(super) fn done_page(&mut self, ui: &mut egui::Ui, st: &State) {
        if !self.setup_ready {
            setup_header(ui, 3, "Ce Mac");
            widgets::card(ui, |ui| self.login_choice(ui));
            widgets::card(ui, |ui| widgets::hint(ui, SLEEP_NOTE));
            if theme::primary_button(ui, "Continuer").clicked() {
                self.setup_ready = true;
            }
            return;
        }
        setup_header(ui, 4, "C'est prêt");
        ui.horizontal(|ui| {
            ui.label("Ostal Server vit dans la barre de menus, ici :");
            theme::logo(ui, 20.0);
        });
        ui.add_space(8.0);
        widgets::section(ui, "Connecter votre ordinateur", |ui| {
            self.desktop_steps(ui, st);
        });
        if theme::primary_button(ui, "Aller à la maison").clicked() {
            self.show_done = false;
            self.setup_session = false;
            self.setup_ready = false;
            self.go(Dest::page(Page::Overview));
        }
    }

    /// « Lancer à l'ouverture de session », ou la raison de son absence.
    pub(super) fn login_choice(&mut self, ui: &mut egui::Ui) {
        if self.login_available() {
            let mut on = self.login_enabled;
            if ui
                .checkbox(
                    &mut on,
                    "Lancer Ostal Server à l'ouverture de session de ce Mac",
                )
                .changed()
            {
                self.set_login(on);
            }
            widgets::hint(ui, "Conseillé : après une coupure de courant ou un redémarrage, le serveur repart tout seul.");
        } else if self.demo {
            ui.label("Mode démo : le lancement à l'ouverture de session est désactivé.");
        } else if let Ok(exe) = std::env::current_exe() {
            if agent::is_temporary_location(&exe) {
                ui.label(agent::refusal(&exe));
            }
        }
    }
}
