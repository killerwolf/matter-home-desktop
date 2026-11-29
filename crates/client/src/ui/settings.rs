//! La fenêtre « Réglages » (⌘,) : volets Serveur, Connexions et Journal (maquettes
//! `App-Reglages-*.dc.html`). C'est une fenêtre à part ; elle sert aussi sans connexion.
//!
//! Elle ne fait rien elle-même de ce qui ouvre une alerte ou coupe la liaison : elle dépose une
//! demande ([`Request`]), traitée par la logique de l'app une fois la fenêtre dessinée.

use eframe::egui::{self, Align, Layout, RichText, ViewportBuilder, ViewportCommand, ViewportId};
use ostal_client::net::discovery::Found;

use super::*;

pub const TITLE: &str = "Réglages";
const SIZE: [f32; 2] = [520.0, 420.0];
/// Nom sous lequel macOS garde la place de la fenêtre.
const FRAME_NAME: &str = "OstalReglages";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Server,
    Connections,
    Journal,
}

impl Pane {
    const ALL: [Pane; 3] = [Pane::Server, Pane::Connections, Pane::Journal];

    fn title(self) -> &'static str {
        match self {
            Pane::Server => "Serveur",
            Pane::Connections => "Connexions",
            Pane::Journal => "Journal",
        }
    }
}

/// La fenêtre ouverte.
#[derive(Debug)]
pub struct Settings {
    pub pane: Pane,
    /// La fenêtre des Réglages est au premier plan.
    pub(super) focused: bool,
    /// La place gardée n'est pas encore reprise (la fenêtre vient d'être créée).
    frame_pending: bool,
}

/// Ce que la fenêtre demande à l'application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// « Changer de serveur… » depuis « Versions incompatibles » : l'accès est retiré.
    LeaveIncompatible,
    /// « Retirer son code de vérification… » (écran de connexion) : l'adresse.
    ForgetCode(String),
    Logout,
    ChangeServer,
    /// Couper une connexion (pas encore confirmé).
    Cut {
        id: String,
        name: String,
    },
}

pub fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("ostal-settings")
}

/// L'empreinte du certificat (« adresse#AA:BB:… ») en groupes de quatre, comme on la compare.
pub fn verification_code(server: &str) -> Option<String> {
    let (_, fingerprint) = server.split_once('#')?;
    let hex: Vec<char> = fingerprint
        .chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (!hex.is_empty()).then(|| {
        hex.chunks(4)
            .map(|c| c.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ")
    })
}

impl MatterApp {
    /// Ouvre les Réglages (ou les ramène devant), sur le volet `pane` s'il est donné.
    pub(super) fn open_settings(&mut self, ctx: &egui::Context, pane: Option<Pane>) {
        match &mut self.settings {
            Some(open) => {
                if let Some(pane) = pane {
                    open.pane = pane;
                }
                ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd_to(viewport_id(), ViewportCommand::Focus);
            }
            None => {
                self.settings = Some(Settings {
                    focused: false,
                    pane: pane.unwrap_or_default(),
                    frame_pending: true,
                });
                // La fenêtre se dessine avec la principale : réduite, celle-ci ne le ferait pas.
                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
                // La liste des connexions se relit à chaque ouverture.
                self.connections.load = connections::Load::Idle;
                self.connections.notice = None;
            }
        }
        ctx.request_repaint();
    }

    /// Dessine la fenêtre si elle est ouverte. À appeler à chaque image de la fenêtre principale.
    pub(super) fn settings_window(&mut self, ctx: &egui::Context) {
        if self.settings.is_none() {
            return;
        }
        let builder = ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_maximize_button(false);
        let keep = ctx.show_viewport_immediate(viewport_id(), builder, |ui, class| {
            let own_window = !matches!(class, egui::ViewportClass::EmbeddedWindow);
            if own_window {
                self.deliver_edit_events(ui);
            }
            let mut keep = true;
            if own_window {
                let focused = ui.input(|i| i.viewport().focused).unwrap_or(false);
                if let Some(open) = &mut self.settings {
                    open.focused = focused;
                }
                // ⌘W ou le bouton rouge ; Échap, sauf si un menu est ouvert.
                if ui.input(|i| i.viewport().close_requested()) {
                    keep = false;
                }
                if !egui::Popup::is_any_open(ui.ctx())
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                {
                    keep = false;
                }
            }
            let frame = egui::Frame::new()
                .fill(theme::palette(ui).bg)
                .inner_margin(egui::Margin::symmetric(18, 14));
            egui::CentralPanel::default()
                .frame(frame)
                .show(ui, |ui| self.settings_contents(ui));
            keep
        });
        if !keep {
            self.settings = None;
            return;
        }
        if let Some(open) = &mut self.settings {
            // Sans barre de menus native (essais), pas de fenêtre du système à retrouver.
            if open.frame_pending && self.native_menu.is_some() {
                open.frame_pending = !native_menu::remember_frame(TITLE, FRAME_NAME);
            }
        }
    }

    pub(super) fn settings_contents(&mut self, ui: &mut egui::Ui) {
        let Some(mut pane) = self.settings.as_ref().map(|s| s.pane) else {
            return;
        };
        ui.vertical_centered(|ui| {
            // Trois segments, centrés.
            ui.allocate_ui_with_layout(
                egui::vec2(300.0, 24.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for p in Pane::ALL {
                        let button = egui::Button::selectable(pane == p, p.title())
                            .min_size([96.0, 22.0].into());
                        if ui.add(button).clicked() {
                            pane = p;
                        }
                    }
                },
            );
        });
        if let Some(open) = &mut self.settings {
            open.pane = pane;
        }
        ui.add_space(10.0);
        egui::ScrollArea::vertical()
            .id_salt(pane.title())
            .auto_shrink(false)
            .stick_to_bottom(pane == Pane::Journal)
            .show(ui, |ui| match pane {
                Pane::Server => self.server_pane(ui),
                Pane::Connections => self.connections_pane(ui),
                Pane::Journal => self.journal_pane(ui),
            });
    }

    fn server_pane(&mut self, ui: &mut egui::Ui) {
        let p = *theme::palette(ui);
        let session = self.session_open();
        let (version, code) = match &self.link {
            Link::Connected {
                server_version,
                server,
            } => (Some(server_version.clone()), verification_code(server)),
            _ => (None, self.server.as_deref().and_then(verification_code)),
        };
        egui::Grid::new("settings-server")
            .num_columns(2)
            .spacing([18.0, 8.0])
            .show(ui, |ui| {
                let row = |ui: &mut egui::Ui, what: &str, value: RichText| {
                    ui.label(RichText::new(what).color(p.text_secondary));
                    ui.add(egui::Label::new(value).wrap());
                    ui.end_row();
                };
                if let Some(account) = &self.account {
                    row(ui, "Compte", RichText::new(account.trim()));
                }
                if let Some(version) = &version {
                    row(ui, "Version", RichText::new(version));
                }
                if let Some(code) = &code {
                    ui.label(RichText::new("Code de vérification").color(p.text_secondary));
                    ui.vertical(|ui| {
                        ui.set_max_width(320.0);
                        ui.add(egui::Label::new(RichText::new(code).monospace()).wrap());
                    });
                    ui.end_row();
                }
            });
        ui.add_space(12.0);
        ui.label(RichText::new("Comment ce Mac joint la maison").strong());
        ui.add_space(4.0);
        let route = self.route();
        self.connections.route_rows(ui, &route, self.connected());
        ui.add_space(14.0);
        if session {
            ui.horizontal(|ui| {
                if theme::secondary_button(ui, "Changer de serveur…").clicked() {
                    self.ask_settings(ui, Request::ChangeServer);
                }
                if theme::secondary_button(ui, "Se déconnecter…").clicked() {
                    self.ask_settings(ui, Request::Logout);
                }
            });
        }
    }

    pub(super) fn route(&self) -> connections::Route {
        connections::Route {
            primary: self.backend.saved_url(),
            tailscale: self
                .backend
                .alt_urls()
                .into_iter()
                .filter(|u| ostal_client::net::ServerAddr::parse(u).is_ok_and(|a| a.is_tailscale()))
                .collect(),
            via_remote: self.backend.route().map(|(_, remote)| remote),
        }
    }

    fn connections_pane(&mut self, ui: &mut egui::Ui) {
        if !self.connected() {
            ui.label(
                RichText::new("Plus de connexion à la maison")
                    .color(theme::palette(ui).text_secondary),
            );
            return;
        }
        let (now, offset) = connections::clock();
        match self.connections.show(ui, now, offset) {
            connections::Action::None => {}
            connections::Action::Reload => self.load_connections(),
            connections::Action::Cut { id, name } => {
                self.ask_settings(ui, Request::Cut { id, name })
            }
        }
    }

    fn journal_pane(&mut self, ui: &mut egui::Ui) {
        let p = *theme::palette(ui);
        if self.log.is_empty() {
            ui.label(RichText::new("Rien pour l'instant").color(p.text_secondary));
            return;
        }
        for line in &self.log {
            ui.add(
                egui::Label::new(
                    RichText::new(line)
                        .size(theme::tokens().font.size.caption + 1.0)
                        .color(p.text_secondary),
                )
                .wrap(),
            );
        }
    }

    /// Dépose la demande ; la logique de la fenêtre principale la traite aussitôt.
    fn ask_settings(&mut self, ui: &egui::Ui, request: Request) {
        self.settings_requests.push(request);
        ui.ctx().request_repaint_of(ViewportId::ROOT);
    }

    /// Traite les demandes de la fenêtre (alertes comprises). Appelée par la logique de l'app.
    pub(super) fn run_settings_requests(&mut self) {
        for request in std::mem::take(&mut self.settings_requests) {
            match request {
                Request::Logout => self.log_out(),
                Request::ChangeServer => self.change_server(),
                Request::LeaveIncompatible => {
                    let question = confirm::Confirmation::ChangeServerForgetting;
                    if (self.ask)(&question.dialog()) {
                        self.backend.logout();
                    }
                }
                Request::ForgetCode(url) => {
                    if (self.ask)(&confirm::Confirmation::ForgetCode.dialog()) {
                        self.backend.reset_pinned_certificate(Some(url));
                    }
                }
                Request::Cut { id, name } => {
                    let what = confirm::Confirmation::CutConnection { name: name.clone() };
                    if (self.ask)(&what.dialog()) {
                        self.cut_connection(&id, name);
                    }
                }
            }
        }
    }
}

/// Les lignes trouvées par « Chercher à nouveau ».
pub(super) fn found_lines(found: &[Found]) -> Vec<String> {
    found
        .iter()
        .map(|f| format!("Trouvé : {} · {}", f.name, f.url()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_verification_code_is_read_from_the_fingerprint() {
        assert_eq!(
            verification_code("https://127.0.0.1:18443#aa:bb:cc:dd:ee:0f").as_deref(),
            Some("AABB CCDD EE0F")
        );
        assert_eq!(verification_code("https://127.0.0.1:18443"), None);
    }
}
