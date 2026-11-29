//! Le dessin de la page « Agents IA » (interrupteur, résumé des droits, agents, « Retirer tous les
//! agents ») et de la feuille « Droits des agents sur vos appareils ». La logique est dans
//! `ostal_server_app::agents`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};
use ostal_server::hub::Hub;
use ostal_server::net::Auth;
use ostal_server_app::accounts;
use ostal_server_app::agents::{self, Row};
use ostal_server_app::confirm::{self, Confirmation};
use ostal_server_app::controller::Notice;
use ostal_theme as theme;

use crate::ui::{sheet, widgets};

const RELOAD_EVERY: Duration = Duration::from_secs(2);

/// Les deux listes pendant qu'on les choisit.
struct ListsEdit {
    never: BTreeSet<u64>,
    sensitive: BTreeSet<u64>,
    /// Les cases viennent des propositions (d'après les noms), pas d'un choix déjà enregistré.
    from_suggestion: bool,
}

/// Ce que la page demande à la fenêtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    Lists,
    History,
}

#[derive(Default)]
pub struct AgentsUi {
    owners: Vec<(String, String)>,
    /// Les prises, lampes et volets de la maison : (identifiant, nom).
    devices: Vec<(u64, String)>,
    rows: Vec<Row>,
    enabled: bool,
    never: Vec<u64>,
    sensitive: Vec<u64>,
    /// Une entrée écrite à la main est illisible : tout est bloqué ou « sensible ».
    broken: bool,
    loaded_at: Option<Instant>,
    editing: Option<ListsEdit>,
    notice: Option<Notice>,
}

impl AgentsUi {
    /// Un choix de droits est en cours : on ne le jette pas sans prévenir.
    pub fn editing(&self) -> bool {
        self.editing.is_some()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn reload(&mut self, data_dir: &Path, auth: &Auth, hub: Option<&Arc<Hub>>) {
        self.owners = accounts::list(data_dir)
            .map(|users| users.into_iter().map(|u| (u.id, u.display_name)).collect())
            .unwrap_or_default();
        self.devices = hub.map(|h| agents::controllable(h)).unwrap_or_default();
        let now = ostal_server::events::now_unix();
        self.rows = agents::rows(&auth.agents, &self.owners, &self.devices, now);
        self.enabled = auth.agents.enabled();
        (self.never, self.sensitive) = auth.agents.lists();
        self.broken = auth.agents.lists_are_broken();
        self.loaded_at = Some(Instant::now());
    }

    fn refresh(
        &mut self,
        ctx: &egui::Context,
        data_dir: &Path,
        auth: &Auth,
        hub: Option<&Arc<Hub>>,
    ) {
        if self.loaded_at.is_none_or(|at| at.elapsed() > RELOAD_EVERY) {
            self.reload(data_dir, auth, hub);
        }
        ctx.request_repaint_after(RELOAD_EVERY);
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        data_dir: &Path,
        auth: Option<&Arc<Auth>>,
        hub: Option<&Arc<Hub>>,
    ) -> Option<Ask> {
        let auth = auth?;
        self.refresh(ctx, data_dir, auth, hub);
        let mut ask = None;
        let status = if self.enabled {
            "Les agents IA ont accès à la maison, dans les droits ci-dessous."
        } else {
            "Les agents IA n'ont pas accès à la maison."
        };
        widgets::page_header(ui, "Agents IA", Some(status), None);
        let mut on = self.enabled;
        widgets::card(ui, |ui| {
            if widgets::switch_row(
                ui,
                "Accès des agents",
                agents::switch_text(self.enabled),
                &mut on,
            ) && (!on || confirm::ask(&Confirmation::EnableAgents))
            {
                self.notice = match agents::set_switch(data_dir, on, Some(&auth.confirmations)) {
                    Ok(_) => None,
                    Err(e) => Some(Notice::Err(e)),
                };
                self.enabled = auth.agents.enabled();
                self.loaded_at = None;
                // On allume : si les droits n'ont jamais été choisis, on les propose tout de suite.
                if self.enabled && self.never.is_empty() && self.sensitive.is_empty() {
                    ask = Some(Ask::Lists);
                }
            }
        });
        widgets::card(ui, |ui| {
            if self.broken {
                widgets::error_line(ui, "Une des listes a une entrée illisible (écrite à la main). Par prudence, aucune commande d'agent n'est permise et chaque commande demande votre accord. Enregistrez les droits pour réparer.");
            }
            let summary = format!(
                "{} jamais, {} avec votre accord",
                self.never.len(),
                self.sensitive.len()
            );
            if widgets::value_row(
                ui,
                "Droits des agents sur vos appareils",
                &summary,
                Some("Modifier…"),
            ) {
                ask = Some(Ask::Lists);
            }
        });
        let count = self.rows.len();
        self.agents_card(ui, data_dir);
        // Masqué quand il n'y a rien à couper : accès inactif et aucun agent.
        if (self.enabled || count > 0)
            && theme::destructive_button(ui, "Retirer tous les agents…").clicked()
            && confirm::ask(&Confirmation::CutAllAgents { count })
        {
            self.notice = Some(match agents::cut_all(data_dir, Some(&auth.confirmations)) {
                Ok(n) => Notice::Ok(agents::cut_notice(n)),
                Err(e) => Notice::Err(e),
            });
            self.editing = None;
            self.loaded_at = None;
        }
        ui.add_space(6.0);
        egui::CollapsingHeader::new("À savoir sur les agents").show(ui, |ui| {
            ui.add(egui::Label::new(agents::PROVIDER_WARNING).wrap());
            ui.add_space(4.0);
            ui.add(egui::Label::new(agents::SAME_MAC_WARNING).wrap());
        });
        widgets::hint(ui, "Les agents se créent dans l'app web, « Mes agents ».");
        if ui.link("Voir ce qu'ont fait les agents").clicked() {
            ask = Some(Ask::History);
        }
        match &self.notice {
            Some(Notice::Ok(t)) => widgets::hint(ui, t),
            Some(Notice::Err(t)) => widgets::error_line(ui, t),
            None => {}
        }
        ask
    }

    fn start_lists_edit(&mut self) {
        let empty = self.never.is_empty() && self.sensitive.is_empty();
        let (never, sensitive) = if empty {
            agents::suggestion(&self.devices)
        } else {
            (self.never.clone(), self.sensitive.clone())
        };
        self.editing = Some(ListsEdit {
            never: never.into_iter().collect(),
            sensitive: sensitive.into_iter().collect(),
            from_suggestion: empty,
        });
    }

    /// La feuille des droits : pour chaque appareil, sans demander, avec votre accord ou jamais.
    /// Rend `true` quand elle se ferme.
    pub fn lists_sheet(
        &mut self,
        ctx: &egui::Context,
        data_dir: &Path,
        auth: &Arc<Auth>,
        hub: Option<&Arc<Hub>>,
    ) -> bool {
        self.refresh(ctx, data_dir, auth, hub);
        if self.editing.is_none() {
            self.start_lists_edit();
        }
        let Some(edit) = &mut self.editing else {
            return true;
        };
        let devices = &self.devices;
        let error = match &self.notice {
            Some(Notice::Err(e)) => Some(e.clone()),
            _ => None,
        };
        let mut ids: Vec<u64> = devices.iter().map(|(id, _)| *id).collect();
        // Un appareil retiré qui figure encore dans une liste reste visible, pour pouvoir l'ôter.
        for id in edit.never.iter().chain(edit.sensitive.iter()) {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        let spec = sheet::Sheet {
            primary: Some("Enregistrer"),
            dirty: edit.never != self.never.iter().copied().collect()
                || edit.sensitive != self.sensitive.iter().copied().collect(),
            ..sheet::Sheet::new("Droits des agents sur vos appareils")
        };
        let event = sheet::show(ctx, spec, |ui| {
            widgets::hint(ui, "Jamais : aucun agent ne le commande (congélateur, box, prise du Mac du serveur). Avec votre accord : chaque commande attend votre accord dans l'app (porte de garage, baie vitrée).");
            if edit.from_suggestion {
                widgets::hint(ui, "Propositions d'après le nom de vos appareils : vérifiez, corrigez, puis Enregistrer. Rien n'est écrit avant.");
            }
            if ids.is_empty() {
                widgets::hint(ui, "Aucune prise, lampe ou volet à classer pour l'instant.");
            }
            for id in &ids {
                let name = devices
                    .iter()
                    .find(|(i, _)| i == id)
                    .map_or_else(|| format!("appareil retiré ({id})"), |(_, n)| n.clone());
                // Le nom au-dessus, le choix sur toute la largeur : les trois mots tiennent à la
                // taille de texte d'Ostal Server, quel que soit le nom de l'appareil.
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(name).strong()).truncate());
                    let selected = if edit.never.contains(id) {
                        2
                    } else if edit.sensitive.contains(id) {
                        1
                    } else {
                        0
                    };
                    if let Some(i) = widgets::segmented(
                        ui,
                        &["Sans demander", "Avec votre accord", "Jamais"],
                        selected,
                    ) {
                        edit.never.remove(id);
                        edit.sensitive.remove(id);
                        match i {
                            1 => {
                                edit.sensitive.insert(*id);
                            }
                            2 => {
                                edit.never.insert(*id);
                            }
                            _ => {}
                        }
                    }
                    ui.add_space(4.0);
                });
            }
            if ui.link("Cocher les propositions").clicked() {
                let (never, sensitive) = agents::suggestion(devices);
                edit.never = never.into_iter().collect();
                edit.sensitive = sensitive.into_iter().collect();
                edit.from_suggestion = true;
            }
            if let Some(e) = &error {
                widgets::error_line(ui, e);
            }
        });
        match event {
            sheet::Event::Open => false,
            sheet::Event::Cancel => {
                self.editing = None;
                true
            }
            sheet::Event::Primary => {
                let never: Vec<u64> = edit.never.iter().copied().collect();
                let sensitive: Vec<u64> = edit.sensitive.iter().copied().collect();
                match agents::save_lists(data_dir, &never, &sensitive) {
                    Ok(_) => {
                        self.notice = Some(Notice::Ok("Droits enregistrés.".into()));
                        self.editing = None;
                        self.loaded_at = None;
                        true
                    }
                    Err(e) => {
                        self.notice = Some(Notice::Err(e));
                        false
                    }
                }
            }
        }
    }

    fn agents_card(&mut self, ui: &mut egui::Ui, data_dir: &Path) {
        let p = theme::palette(ui);
        let mut revoke: Option<(String, String)> = None;
        widgets::section(ui, "Tous les agents", |ui| {
            if self.rows.is_empty() {
                ui.label("Aucun agent. Une personne en crée un depuis l'app web, « Mes agents ».");
                return;
            }
            for (i, row) in self.rows.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&row.label).strong());
                            if row.expired {
                                theme::state_word(ui, theme::StateWord::Neutral, "expiré");
                            }
                        });
                        ui.label(
                            RichText::new(format!("{} · {}", row.owner, row.rights))
                                .small()
                                .color(p.text_secondary),
                        );
                        if !row.devices.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&row.devices).small().color(p.text_secondary),
                                )
                                .wrap(),
                            );
                        }
                        ui.label(
                            RichText::new(format!("{} · {}", row.last_use, row.expires))
                                .small()
                                .color(p.text_secondary),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::secondary_button(ui, "Retirer l'accès").clicked() {
                            revoke = Some((row.id.clone(), row.label.clone()));
                        }
                    });
                });
            }
            ui.add_space(4.0);
            widgets::hint(
                ui,
                "La dernière utilisation et les utilisations du jour comptent depuis le démarrage du serveur.",
            );
        });
        if let Some((id, label)) = revoke {
            if confirm::ask(&Confirmation::RevokeAgent { label }) {
                self.notice = Some(match agents::revoke(data_dir, &id) {
                    Ok(Some(a)) => Notice::Ok(format!("Accès de « {} » retiré.", a.label)),
                    Ok(None) => Notice::Ok("Cet agent n'existe plus.".into()),
                    Err(e) => Notice::Err(e),
                });
                self.loaded_at = None;
            }
        }
    }
}
