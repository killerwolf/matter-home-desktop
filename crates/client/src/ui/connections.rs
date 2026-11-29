//! Réglages › Connexions (maquette App-Reglages-connexions) : les téléphones et ordinateurs où le
//! compte est ouvert, lus sur `GET /api/me/installations`, avec « Couper… » (`DELETE`, après une
//! alerte). La connexion de cette app porte « Cette app », sans bouton. Ici aussi, « Comment ce Mac
//! joint la maison » (Réglages › Serveur). Tout ce qui est « quoi dire » est pur et testé.

use eframe::egui::{self, Align, Layout, RichText};
use protocol::wire::{
    connection_kind_label, last_seen_label, via_label, ConnectionView, ConnectionsResponse,
};

use ostal_client::net::discovery::{Finder, Found};

use super::theme;

/// Comment ce Mac joint la maison.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    /// L'adresse principale (celle de la maison), gardée dans le fichier de connexion.
    pub primary: Option<String>,
    /// Les adresses Tailscale gardées (IP du tailnet ou nom `….ts.net`).
    pub tailscale: Vec<String>,
    /// `Some(true)` : la session passe en ce moment par une adresse à distance.
    pub via_remote: Option<bool>,
}

/// Où en est la liste.
#[derive(Debug, Clone, PartialEq)]
pub enum Load {
    /// Pas encore demandée (ou à redemander).
    Idle,
    Loading,
    Ready(Vec<ConnectionView>),
    Failed(String),
}

/// Ce que la page demande à l'application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    None,
    /// Relire la liste.
    Reload,
    /// Couper la connexion `id` (à confirmer).
    Cut {
        id: String,
        name: String,
    },
}

pub struct Page {
    pub load: Load,
    /// Un message sous la liste (« Connexion coupée. »).
    pub notice: Option<(bool, String)>,
    /// « Chercher à nouveau » : la recherche Bonjour en cours ou finie.
    finder: Option<Finder>,
}

impl Page {
    pub fn new() -> Self {
        Self {
            load: Load::Idle,
            notice: None,
            finder: None,
        }
    }

    /// La réponse du serveur à la liste.
    pub fn loaded(&mut self, result: Result<ConnectionsResponse, String>) {
        self.load = match result {
            Ok(r) => Load::Ready(sorted(r.connections)),
            Err(e) => Load::Failed(e),
        };
    }

    /// Une phrase sous la liste après une demande.
    pub fn say(&mut self, ok: bool, text: String) {
        self.notice = Some((ok, text));
    }

    /// La liste, une rangée par connexion.
    pub fn show(&mut self, ui: &mut egui::Ui, now: f64, utc_offset_s: i64) -> Action {
        let p = *theme::palette(ui);
        let mut action = Action::None;
        if self.load == Load::Idle {
            action = Action::Reload;
        }
        match &self.load {
            Load::Idle | Load::Loading => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Chargement…");
                });
            }
            Load::Failed(text) => {
                ui.colored_label(p.error, text);
                if theme::secondary_button(ui, "Réessayer").clicked() {
                    action = Action::Reload;
                }
            }
            Load::Ready(list) if list.is_empty() => {
                ui.label(RichText::new("Aucune connexion ouverte").color(p.text_secondary));
            }
            Load::Ready(list) => {
                for c in list {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(ui.available_width() - 90.0);
                            ui.label(RichText::new(&c.name).strong());
                            ui.label(
                                RichText::new(detail_line(c, now, utc_offset_s))
                                    .small()
                                    .color(p.text_secondary),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if c.current {
                                ui.label(
                                    RichText::new("Cette app").small().color(p.text_secondary),
                                );
                            } else if theme::secondary_button(ui, "Couper…").clicked() {
                                action = Action::Cut {
                                    id: c.id.clone(),
                                    name: c.name.clone(),
                                };
                            }
                        });
                    });
                    ui.separator();
                }
            }
        }
        if let Some((ok, text)) = &self.notice {
            ui.add_space(8.0);
            ui.colored_label(if *ok { p.ok } else { p.error }, text);
        }
        action
    }

    /// « Comment ce Mac joint la maison » : l'adresse sur le réseau de la maison, l'adresse
    /// Tailscale, chacune avec « Copier », et « Chercher à nouveau ».
    pub fn route_rows(&mut self, ui: &mut egui::Ui, route: &Route, connected: bool) {
        let p = *theme::palette(ui);
        let row = |ui: &mut egui::Ui, what: &str, url: Option<&str>, state: &str, good: bool| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 170.0);
                    ui.label(what);
                    if let Some(url) = url {
                        ui.add(
                            egui::Label::new(
                                RichText::new(super::server_address(url))
                                    .monospace()
                                    .small()
                                    .color(p.text_secondary),
                            )
                            .truncate(),
                        );
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(url) = url {
                        if theme::secondary_button(ui, "Copier").clicked() {
                            ui.ctx().copy_text(super::server_address(url));
                        }
                    }
                    ui.label(RichText::new(state).small().color(if good {
                        p.ok
                    } else {
                        p.text_secondary
                    }));
                });
            });
        };
        let (home, away) = route_words(route, connected);
        row(
            ui,
            "Sur le réseau de la maison",
            route.primary.as_deref(),
            home,
            home == "Répond",
        );
        if route.tailscale.is_empty() {
            row(ui, "À distance, par Tailscale", None, away, false);
        } else {
            for url in &route.tailscale {
                row(ui, "À distance, par Tailscale", Some(url), away, true);
            }
        }
        let searching = self.finder.as_ref().is_some_and(Finder::searching);
        if let Some(finder) = &self.finder {
            let found: Vec<Found> = finder.found();
            for line in super::settings::found_lines(&found) {
                ui.label(RichText::new(line).small().color(p.text_secondary));
            }
            if found.is_empty() && !searching {
                ui.label(
                    RichText::new("Aucun Ostal Server sur ce réseau")
                        .small()
                        .color(p.text_secondary),
                );
            }
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!searching, egui::Button::new("Chercher à nouveau"))
                .clicked()
            {
                let ctx = ui.ctx().clone();
                self.finder = Some(Finder::start(std::sync::Arc::new(move || {
                    ctx.request_repaint()
                })));
            }
            if searching {
                ui.spinner();
            }
        });
    }
}

/// L'état de chaque chemin : (réseau de la maison, Tailscale).
fn route_words(route: &Route, connected: bool) -> (&'static str, &'static str) {
    let used = route.via_remote.filter(|_| connected);
    let home = match used {
        Some(false) => "Répond",
        Some(true) => "Pas en ce moment",
        None if route.primary.is_some() => "Ne répond plus",
        None => "",
    };
    let away = match (route.tailscale.is_empty(), used) {
        (true, _) => "Pas encore",
        (false, Some(true)) => "Utilisé",
        (false, _) => "Actif",
    };
    (home, away)
}

/// « App web · 18:31 · sur place ».
fn detail_line(c: &ConnectionView, now: f64, utc_offset_s: i64) -> String {
    format!(
        "{} · {} · {}",
        connection_kind_label(c.kind, c.device, c.unknown),
        last_seen_label(c.last_seen, now, utc_offset_s),
        via_label(c.via)
    )
}

/// Cette app d'abord, puis la plus récente.
fn sorted(mut list: Vec<ConnectionView>) -> Vec<ConnectionView> {
    list.sort_by(|a, b| {
        b.current
            .cmp(&a.current)
            .then(b.last_seen.total_cmp(&a.last_seen))
    });
    list
}

/// L'heure et le décalage locaux d'aujourd'hui, pour écrire « Hier, 22:10 ».
pub fn clock() -> (f64, i64) {
    use chrono::Offset;
    let local = chrono::Local::now();
    (
        local.timestamp() as f64,
        i64::from(local.offset().fix().local_minus_utc()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::wire::{ConnectionKind, DeviceClass, Via};

    fn view(id: &str, current: bool, seen: f64) -> ConnectionView {
        ConnectionView {
            id: id.into(),
            name: id.into(),
            kind: ConnectionKind::Web,
            device: DeviceClass::Iphone,
            last_seen: seen,
            via: Via::Local,
            current,
            unknown: false,
        }
    }

    #[test]
    fn this_app_comes_first_then_the_most_recent() {
        let out = sorted(vec![
            view("a", false, 5.0),
            view("b", false, 9.0),
            view("c", true, 1.0),
        ]);
        let ids: Vec<&str> = out.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
    }

    #[test]
    fn the_route_words_follow_the_path_in_use() {
        let mut route = Route {
            primary: Some("https://192.168.1.20:8443".into()),
            tailscale: Vec::new(),
            via_remote: Some(false),
        };
        assert_eq!(route_words(&route, true), ("Répond", "Pas encore"));
        route.tailscale = vec!["https://maison.exemple.ts.net".into()];
        assert_eq!(route_words(&route, true), ("Répond", "Actif"));
        route.via_remote = Some(true);
        assert_eq!(route_words(&route, true), ("Pas en ce moment", "Utilisé"));
        assert_eq!(route_words(&route, false), ("Ne répond plus", "Actif"));
    }

    #[test]
    fn a_failed_load_keeps_its_sentence_and_a_new_one_replaces_it() {
        let mut page = Page::new();
        page.loaded(Err("Plus de connexion.".into()));
        assert_eq!(page.load, Load::Failed("Plus de connexion.".into()));
        page.loaded(Ok(ConnectionsResponse {
            connections: vec![view("a", true, 1.0)],
        }));
        assert!(matches!(&page.load, Load::Ready(l) if l.len() == 1));
    }
}
