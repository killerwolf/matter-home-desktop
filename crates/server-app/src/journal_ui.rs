//! Le dessin de la page « Historique » : les filtres, puis deux lignes par entrée (quoi, puis
//! heure, qui et depuis quel appareil), par jour. La logique est dans `ostal_server_app::journal`.
//! Le journal se relit toutes les deux secondes tant que la page est ouverte.

use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui::{self, RichText};
use ostal_server::audit::{AuditLog, Tone};
use ostal_server_app::{accounts, journal};
use ostal_theme as theme;

use crate::ui::widgets;

const RELOAD_EVERY: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct JournalUi {
    /// Identifiant du compte choisi ; `None` : toutes les personnes.
    person: Option<String>,
    period: journal::Period,
    source: journal::Source,
    search: String,
    /// (identifiant, nom affiché) de chaque compte.
    people: Vec<(String, String)>,
    log: Option<AuditLog>,
    days: Vec<journal::Day>,
    count: usize,
    /// Pages de [`journal::MAX_ROWS`] demandées en plus (« Afficher plus »).
    more: usize,
    loaded_at: Option<Instant>,
}

impl JournalUi {
    /// Arriver filtré sur les agents IA (depuis leur page).
    pub fn only_agents(&mut self) {
        self.source = journal::Source::Agents;
        self.loaded_at = None;
    }

    fn limit(&self) -> usize {
        journal::MAX_ROWS * (1 + self.more)
    }

    fn reload(&mut self, data_dir: &Path) {
        let limit = self.limit();
        let log = self.log.get_or_insert_with(|| journal::open(data_dir));
        let now = ostal_server::events::now_unix();
        let entries = journal::load_up_to(
            log,
            self.person.as_deref(),
            self.period,
            self.source,
            now,
            limit,
        );
        self.count = entries.len();
        self.days = journal::days_of(&entries, journal::today());
        self.people = accounts::list(data_dir)
            .map(|users| users.into_iter().map(|u| (u.id, u.display_name)).collect())
            .unwrap_or_default();
        // Un compte qui n'existe plus ne reste pas choisi.
        if let Some(id) = &self.person {
            if !self.people.iter().any(|(p, _)| p == id) {
                self.person = None;
            }
        }
        self.loaded_at = Some(Instant::now());
    }

    fn filters(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let current = self
                .person
                .as_ref()
                .and_then(|id| self.people.iter().find(|(p, _)| p == id))
                .map_or("Tout le monde", |(_, name)| name.as_str())
                .to_string();
            egui::ComboBox::from_id_salt("journal_person")
                .selected_text(format!("Personne : {current}"))
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut self.person, None, "Tout le monde")
                        .changed();
                    for (id, name) in &self.people {
                        changed |= ui
                            .selectable_value(&mut self.person, Some(id.clone()), name)
                            .changed();
                    }
                });
            egui::ComboBox::from_id_salt("journal_period")
                .selected_text(format!("Période : {}", self.period.label()))
                .show_ui(ui, |ui| {
                    for period in journal::Period::ALL {
                        changed |= ui
                            .selectable_value(&mut self.period, period, period.label())
                            .changed();
                    }
                });
            for source in journal::Source::ALL {
                changed |= ui
                    .selectable_value(&mut self.source, source, source.label())
                    .changed();
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .desired_width(f32::INFINITY)
                .hint_text("Rechercher : une lampe, une personne, une caméra"),
        );
        changed
    }

    pub fn show(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, data_dir: &Path) {
        if self.loaded_at.is_none_or(|at| at.elapsed() > RELOAD_EVERY) {
            self.reload(data_dir);
        }
        ctx.request_repaint_after(RELOAD_EVERY);
        let p = theme::palette(ui);
        widgets::page_header(
            ui,
            "Historique",
            Some("Ce qui a été fait sur la maison. Les 6 derniers mois sont gardés."),
            None,
        );
        if self.filters(ui) {
            self.more = 0;
            self.reload(data_dir);
        }
        ui.add_space(8.0);
        let mut shown = 0;
        for day in &self.days {
            let rows: Vec<&journal::Row> = day
                .rows
                .iter()
                .filter(|r| journal::matches(r, &self.search))
                .collect();
            if rows.is_empty() {
                continue;
            }
            shown += rows.len();
            widgets::section(ui, &day.title, |ui| {
                for row in rows {
                    line(ui, row);
                }
            });
        }
        if shown == 0 {
            widgets::card(ui, |ui| {
                let text = if self.search.trim().is_empty() {
                    journal::empty_text(self.period, self.person.is_some(), self.source)
                } else {
                    "Rien ne correspond à cette recherche.".into()
                };
                ui.label(RichText::new(text).color(p.text_secondary));
            });
        }
        // La limite est atteinte : il y en a peut-être d'autres.
        if self.count >= self.limit() && ui.button("Afficher plus").clicked() {
            self.more += 1;
            self.reload(data_dir);
        }
        widgets::hint(ui, &format!("{shown} affichées sur {}.", self.count));
        if self.count >= self.limit() && !self.search.trim().is_empty() {
            widgets::hint(ui, "La recherche ne porte que sur les entrées chargées.");
        }
    }
}

fn line(ui: &mut egui::Ui, row: &journal::Row) {
    let p = theme::palette(ui);
    let color = match row.tone {
        Tone::Info => p.accent_text,
        Tone::Device => p.lueur_text,
        Tone::Warn => p.warn,
    };
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            // La forme s'ajoute à la couleur : triangle pour ce qui est à regarder.
            if row.tone == Tone::Warn {
                widgets::state_icon(ui, ostal_server_app::overview::Level::Warn, 12.0);
            } else {
                widgets::dot(ui, color, 8.0);
            }
        });
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(egui::Label::new(RichText::new(&row.what).strong()).wrap());
            widgets::hint(ui, &format!("{} · {} · {}", row.time, row.who, row.from));
        });
    });
    ui.add_space(6.0);
}
