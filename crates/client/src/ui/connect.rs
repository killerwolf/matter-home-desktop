//! Écran de connexion : le serveur trouvé (ou son adresse), identifiant, mot de passe ; le code
//! de vérification à approuver à la première connexion ; refus clair s'il a changé. Ce qui ouvre
//! une alerte est rendu à l'application ([`Request`]).
//!
//! Le mot de passe n'est gardé en mémoire que le temps de la saisie, puis effacé dès qu'il est
//! envoyé ; il n'est jamais écrit sur disque ni dans le journal.

use eframe::egui::{self, RichText};
use protocol::wire::ErrorCode;

use super::settings::{verification_code, Request};
use super::theme;
use ostal_client::net::discovery::{Finder, Found};
use ostal_client::net::tls::normalize_fingerprint;
use ostal_client::net::{Backend, Link, NetError, ServerAddr};

enum Stage {
    Form,
    /// Lecture de l'empreinte du certificat en cours.
    Probing,
    /// Empreinte lue, à approuver par l'utilisateur avant d'envoyer le mot de passe.
    Confirm {
        url: String,
        fingerprint: String,
    },
    LoggingIn,
}

/// Largeur du formulaire, et des écrans de code de vérification (maquettes App-Connexion*).
const FORM_W: f32 = 320.0;
const WIDE_W: f32 = 380.0;

pub struct ConnectScreen {
    url: String,
    /// Autres adresses du même serveur (à distance : nom Tailscale, IP 100.x), facultatif.
    remote: String,
    /// Le champ `remote` a été rempli depuis le fichier de connexion (une fois par écran).
    remote_loaded: bool,
    /// Adresse principale et texte du champ « à distance » tels que chargés depuis le fichier :
    /// si l'adresse change sans que le champ soit touché, les anciennes alternatives sont celles
    /// d'un autre serveur (voir [`alts_for_submit`]).
    loaded_primary: Option<String>,
    loaded_remote: String,
    username: String,
    password: String,
    /// Adresse déjà approuvée (fichier de connexion) : pas de nouvelle empreinte à confirmer.
    pinned_url: Option<String>,
    stage: Stage,
    /// Empreinte attendue, collée par l'utilisateur pour la comparer (facultatif).
    expected: String,
    message: Option<(bool, String)>,
    /// Sous quel champ s'affiche le message (`General` : en tête, pour tout message, même `ok`).
    message_field: Field,
    /// Case à cocher avant de réinitialiser l'empreinte épinglée.
    confirm_reset: bool,
    /// « Chercher sur le réseau » : chercher même si un serveur est déjà approuvé.
    search: bool,
    /// La recherche d'Ostal Server sur le réseau de la maison (Bonjour), lancée à la première
    /// ouverture, quand aucun serveur n'est encore connu.
    finder: Option<Finder>,
    /// L'adresse est saisie à la main : plus de serveur trouvé proposé.
    manual: bool,
    /// Lequel des serveurs trouvés est choisi (s'il y en a plusieurs).
    found_choice: usize,
    /// Le prochain retour à l'écran de connexion vient de « Changer de serveur » : la session
    /// est restée ouverte, on peut y revenir.
    resume_armed: bool,
    /// « Revenir à ce serveur » est proposé (annule un « Changer de serveur » fait par erreur).
    resume: bool,
}

/// Sous quel champ s'affiche un message d'erreur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Sous l'adresse du serveur.
    Server,
    /// Sous le mot de passe (identifiants refusés).
    Password,
    /// Sous l'adresse à distance.
    Remote,
    /// Pas de champ en cause : en tête du formulaire.
    General,
}

/// Forme canonique d'une adresse saisie (`None` si elle est illisible).
fn canonical(text: &str) -> Option<String> {
    ServerAddr::parse(text).ok().map(|a| a.url())
}

/// Texte du champ « à distance » à envoyer. Quand l'adresse principale a changé pour une adresse
/// pas encore épinglée (première connexion, changement de serveur) et que le champ est resté
/// celui qui avait été chargé, il décrivait un autre serveur : il est vidé. Un champ que
/// l'utilisateur a modifié est gardé tel quel.
fn alts_for_submit(
    primary: Option<&str>,
    loaded_primary: Option<&str>,
    loaded_remote: &str,
    remote: &str,
    pinned: bool,
) -> String {
    if !pinned && primary != loaded_primary && remote == loaded_remote {
        String::new()
    } else {
        remote.to_string()
    }
}

/// Phrase sous un champ d'adresses quand l'une d'elles est jugée par un certificat public (nom de
/// domaine sur le 443) : dit clairement à quel nom l'app se connectera, sans empreinte à
/// comparer. `None` s'il n'y en a pas.
fn public_chain_note(text: &str) -> Option<String> {
    let names: Vec<String> = ServerAddr::parse_list(text)
        .ok()?
        .iter()
        .filter(|a| a.is_public_chain())
        .map(|a| a.host.clone())
        .collect();
    if names.is_empty() {
        return None;
    }
    Some(format!(
        "Nom vérifié par une autorité publique : l'app se connectera à {} et refusera tout autre \
         nom.",
        names.join(", ")
    ))
}

/// Texte de l'écran d'approbation quand le nom est vérifié par une autorité publique.
fn public_confirm_text() -> &'static str {
    "Ce nom est vérifié par une autorité publique, sans code à comparer. Approuvez seulement si \
     c'est bien celui de votre serveur."
}

/// Le champ concerné par une erreur, d'après sa nature (jamais d'après son texte).
pub fn field_of(error: &NetError) -> Field {
    match error {
        NetError::BadAddress(_)
        | NetError::Unreachable(_)
        | NetError::Timeout
        | NetError::CertificateChanged { .. }
        | NetError::PublicCertificateRejected(_)
        | NetError::Protocol(_) => Field::Server,
        NetError::Api {
            code: Some(ErrorCode::InvalidCredentials | ErrorCode::TooManyAttempts),
            ..
        } => Field::Password,
        NetError::Api { .. } | NetError::Local(_) => Field::General,
    }
}

impl ConnectScreen {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            remote: String::new(),
            remote_loaded: false,
            loaded_primary: None,
            loaded_remote: String::new(),
            username: String::new(),
            password: String::new(),
            pinned_url: None,
            stage: Stage::Form,
            expected: String::new(),
            message: None,
            message_field: Field::General,
            confirm_reset: false,
            search: false,
            finder: None,
            manual: false,
            found_choice: 0,
            resume_armed: false,
            resume: false,
        }
    }

    /// « Changer de serveur » vient d'être demandé : l'écran de connexion qui suit propose de
    /// revenir au serveur quitté.
    pub fn arm_resume(&mut self) {
        self.resume_armed = true;
    }

    #[cfg(test)]
    pub fn can_resume(&self) -> bool {
        self.resume
    }

    /// Retour à l'écran de connexion (démarrage, déconnexion, jeton expiré).
    pub fn logged_out(&mut self, url: Option<String>, pinned: bool, reason: Option<String>) {
        self.password.clear();
        self.stage = Stage::Form;
        self.remote_loaded = false;
        self.pinned_url = url.clone().filter(|_| pinned);
        if let Some(url) = url {
            self.url = url;
        }
        self.message = reason.map(|r| (false, r));
        self.message_field = Field::General;
        self.confirm_reset = false;
        self.search = false;
        self.finder = None;
        self.resume = std::mem::take(&mut self.resume_armed) && self.pinned_url.is_some();
    }

    /// Un message à montrer sur les écrans qui ne passent pas par `logged_out` (certificat
    /// changé, versions incompatibles) : ce que le retour à l'écran de connexion a fait perdre.
    /// `None` efface le message précédent.
    pub fn note(&mut self, text: Option<String>) {
        self.message = text.map(|t| (false, t));
        self.message_field = Field::General;
    }

    #[cfg(test)]
    pub fn message_text(&self) -> Option<&str> {
        self.message.as_ref().map(|(_, t)| t.as_str())
    }

    /// Le message général : accès expiré, modifications abandonnées…
    fn show_message(&self, ui: &mut egui::Ui) {
        let Some((ok, text)) = &self.message else {
            return;
        };
        let p = *theme::palette(ui);
        egui::Frame::new()
            .fill(if *ok { p.banner_info } else { p.banner_warn })
            .corner_radius(egui::CornerRadius::same(theme::tokens().radius.md))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(text).color(p.text)).wrap());
            });
        ui.add_space(8.0);
    }

    /// Connexion réussie : plus rien à garder.
    pub fn connected(&mut self) {
        self.finder = None;
        self.manual = false;
        self.search = false;
        self.password.clear();
        self.expected.clear();
        self.stage = Stage::Form;
        self.message = None;
        self.resume = false;
        self.resume_armed = false;
    }

    pub fn probed(&mut self, url: String, fingerprint: String) {
        self.stage = Stage::Confirm { url, fingerprint };
    }

    pub fn failed(&mut self, error: &NetError) {
        self.password.clear();
        self.stage = Stage::Form;
        self.message = Some((false, error.message()));
        self.message_field = field_of(error);
    }

    /// Oublier le certificat épinglé arrête la session : pas pendant qu'une connexion
    /// (lecture de l'empreinte ou envoi du mot de passe) est en cours.
    pub fn reset_allowed(&self) -> bool {
        !matches!(self.stage, Stage::Probing | Stage::LoggingIn)
    }

    #[cfg(test)]
    pub fn start_logging_in(&mut self) {
        self.stage = Stage::LoggingIn;
    }

    fn url_is_pinned(&self) -> bool {
        self.pinned_url
            .as_deref()
            .is_some_and(|pinned| ServerAddr::parse(&self.url).is_ok_and(|a| a.url() == pinned))
    }

    pub fn show(&mut self, ui: &mut egui::Ui, link: &Link, backend: &Backend) -> Option<Request> {
        let p = *theme::palette(ui);
        let mut request = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| {
                // Les écrans de code de vérification sont un peu plus larges que le formulaire.
                let wide = matches!(link, Link::CertificateChanged { .. })
                    || matches!(self.stage, Stage::Confirm { .. });
                let width = if wide { WIDE_W } else { FORM_W };
                centered_page(ui, width, |ui| {
                    // Les champs gardent un contour lisible (3:1).
                    let line = egui::Stroke::new(1.0, p.control_line);
                    let w = &mut ui.visuals_mut().widgets;
                    w.inactive.bg_stroke = line;
                    w.hovered.bg_stroke = line;
                    ui.spacing_mut().item_spacing.y = 6.0;
                    match link {
                        Link::CertificateChanged {
                            url,
                            expected,
                            found,
                        } => {
                            self.show_message(ui);
                            self.certificate_changed(ui, backend, url, expected, found);
                        }
                        Link::Incompatible { message } => {
                            self.show_message(ui);
                            request = Self::incompatible(ui, backend, message);
                        }
                        _ => request = self.form(ui, backend),
                    }
                });
            });
        request
    }

    fn form(&mut self, ui: &mut egui::Ui, backend: &Backend) -> Option<Request> {
        if !self.remote_loaded {
            self.remote_loaded = true;
            self.remote = backend.alt_urls().join(" ");
            self.loaded_primary = canonical(&self.url);
            self.loaded_remote = self.remote.clone();
        }
        // Un message qui ne vise aucun champ reste en tête ; les autres sont sous leur champ.
        let message = self.message.clone();
        let at = message.as_ref().map(|_| self.message_field);
        if at == Some(Field::General) {
            self.show_message(ui);
        }
        if let Stage::Confirm { url, fingerprint } = &self.stage {
            let (url, fingerprint) = (url.clone(), fingerprint.clone());
            self.confirm(ui, backend, &url, &fingerprint);
            return None;
        }
        let p = *theme::palette(ui);
        let busy = matches!(self.stage, Stage::Probing | Stage::LoggingIn);
        // Aucun serveur connu (ou « Chercher sur le réseau ») : on le cherche sur le réseau de la
        // maison (Bonjour). Un serveur déjà approuvé n'a rien à chercher.
        let discover = !self.manual && (self.search || self.pinned_url.is_none());
        if discover && self.finder.is_none() {
            let ctx = ui.ctx().clone();
            self.finder = Some(Finder::start(std::sync::Arc::new(move || {
                ctx.request_repaint()
            })));
        }
        let found: Vec<Found> = if discover {
            self.finder.as_ref().map(Finder::found).unwrap_or_default()
        } else {
            Vec::new()
        };
        let searching = discover && self.finder.as_ref().is_some_and(Finder::searching);
        if !found.is_empty() {
            self.found_choice = self.found_choice.min(found.len() - 1);
            self.url = found[self.found_choice].url();
        }
        let error_of = |which: Field| {
            message
                .as_ref()
                .filter(|(ok, _)| !ok && at == Some(which))
                .map(|(_, text)| text.as_str())
        };

        if found.is_empty() && searching {
            ui.vertical_centered(|ui| {
                title(ui);
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 190.0).max(0.0) / 2.0);
                    ui.spinner();
                    ui.label("Recherche de la maison…");
                });
                ui.add_space(6.0);
                if text_link(ui, "Saisir une adresse à la main", !busy) {
                    self.type_address();
                }
            });
            return None;
        }

        if found.is_empty() {
            ui.vertical_centered(title);
            ui.add_space(10.0);
            let server = error_of(Field::Server);
            label(ui, "Adresse du serveur");
            field(
                ui,
                &mut self.url,
                "192.168.1.20:8443 ou mac-mini.local",
                !busy,
                server,
            );
            ui.label(
                RichText::new("Sur le Mac serveur : Connecter ▸ Un ordinateur…")
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.add_space(4.0);
            label(ui, "Adresse à distance (facultatif)");
            let remote = error_of(Field::Remote);
            field(
                ui,
                &mut self.remote,
                "maison.exemple.fr ou 100.x.y.z",
                !busy,
                remote,
            )
            .on_hover_text(
                "Le même serveur, joint par Tailscale hors de la maison. Plusieurs : \
                     séparez par un espace.",
            );
            if let Some(note) = public_chain_note(&self.remote) {
                ui.label(RichText::new(note).small().color(p.text_secondary));
            }
            ui.add_space(4.0);
        } else {
            ui.vertical_centered(|ui| {
                theme::logo(ui, 32.0);
                title(ui);
            });
            ui.add_space(10.0);
            // Les erreurs d'adresse n'ont pas de champ ici : elles se lisent sous le serveur.
            let server = error_of(Field::Server).or_else(|| error_of(Field::Remote));
            self.found_cards(ui, &found, busy, server.is_some());
            if let Some(text) = server {
                error_line(ui, text);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if text_link(ui, "Saisir une adresse à la main", !busy) {
                    self.type_address();
                }
            });
        }

        label(ui, "Identifiant");
        field(ui, &mut self.username, "", !busy, None);
        ui.add_space(4.0);
        label(ui, "Mot de passe");
        let password = ui
            .scope(|ui| {
                let wrong = error_of(Field::Password).is_some();
                mark_invalid(ui, wrong);
                ui.add_enabled(
                    !busy,
                    egui::TextEdit::singleline(&mut self.password)
                        .password(true)
                        .margin(FIELD_MARGIN)
                        .desired_width(f32::INFINITY),
                )
            })
            .inner;
        if let Some(text) = error_of(Field::Password) {
            error_line(ui, text);
        }
        ui.add_space(8.0);

        let enter = password.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !self.url.trim().is_empty()
            && !self.username.trim().is_empty()
            && !self.password.is_empty();
        let full = ui.available_width();
        let button = theme::primary_button_wide(ui, "Se connecter", !busy && ready, full);
        if busy {
            let rect = egui::Rect::from_center_size(
                egui::pos2(button.rect.left() + 18.0, button.rect.center().y),
                egui::vec2(14.0, 14.0),
            );
            egui::Spinner::new()
                .color(p.text_secondary)
                .paint_at(ui, rect);
        }
        if button.clicked() || (enter && !busy && ready) {
            self.submit(backend);
        }
        if self.resume && !busy {
            let back = egui::Button::new("Revenir à ce serveur").min_size(egui::vec2(full, 28.0));
            if ui.add(back).clicked() {
                self.resume = false;
                backend.reconnect();
            }
        }
        if self.pinned_url.is_some() && !self.url_is_pinned() {
            ui.small("Autre adresse : son code de vérification sera à approuver.");
        }
        let mut request = None;
        if found.is_empty() {
            ui.horizontal(|ui| {
                if text_link(ui, "Chercher sur le réseau", !busy) {
                    self.manual = false;
                    self.search = true;
                    self.finder = None;
                }
                let pinned = self.pinned_url.clone().filter(|_| self.url_is_pinned());
                if let Some(url) = pinned {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Pas pendant la connexion : cela arrêterait la session qui s'ouvre.
                        if text_link(
                            ui,
                            "Retirer son code de vérification…",
                            self.reset_allowed(),
                        ) {
                            request = Some(Request::ForgetCode(url));
                        }
                    });
                }
            });
        }
        request
    }

    /// « Saisir une adresse à la main ».
    fn type_address(&mut self) {
        self.manual = true;
        self.search = false;
        self.finder = None;
    }

    /// Les serveurs annoncés sur le réseau : le nom du Mac, coché quand il est choisi. Pas
    /// d'adresse affichée : le nom suffit.
    fn found_cards(&mut self, ui: &mut egui::Ui, found: &[Found], busy: bool, failed: bool) {
        let p = *theme::palette(ui);
        for (i, f) in found.iter().enumerate() {
            let selected = i == self.found_choice;
            let (rect, response) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, !busy, selected, &f.name)
            });
            let stroke = match (selected, failed) {
                (true, true) => egui::Stroke::new(1.5, p.error),
                (true, false) => egui::Stroke::new(1.5, p.accent_text),
                (false, _) => egui::Stroke::new(1.0, p.line),
            };
            let fill = if selected { p.accent_soft } else { p.surface };
            ui.painter()
                .rect(rect, 8.0, fill, stroke, egui::StrokeKind::Inside);
            // Un écran de Mac.
            let ink = egui::Stroke::new(1.4, p.text);
            let c = egui::pos2(rect.left() + 22.0, rect.center().y);
            ui.painter().rect_stroke(
                egui::Rect::from_center_size(c - egui::vec2(0.0, 2.0), egui::vec2(16.0, 11.0)),
                2.0,
                ink,
                egui::StrokeKind::Middle,
            );
            ui.painter()
                .line_segment([c + egui::vec2(-4.0, 8.0), c + egui::vec2(4.0, 8.0)], ink);
            ui.painter().text(
                egui::pos2(rect.left() + 42.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                &f.name,
                egui::FontId::proportional(theme::tokens().font.size.body),
                p.text,
            );
            if selected {
                let at = egui::pos2(rect.right() - 20.0, rect.center().y);
                ui.painter().add(egui::Shape::line(
                    vec![
                        at + egui::vec2(-5.0, 0.0),
                        at + egui::vec2(-1.5, 3.5),
                        at + egui::vec2(5.0, -4.0),
                    ],
                    egui::Stroke::new(1.6, p.accent_text),
                ));
            }
            if response.clicked() && !busy {
                self.found_choice = i;
            }
        }
    }

    fn submit(&mut self, backend: &Backend) {
        self.message = None;
        let url = self.url.trim().to_string();
        if let Err(e) = ServerAddr::parse(&url) {
            self.message = Some((false, e.message()));
            self.message_field = Field::Server;
            return;
        }
        // Un autre serveur (adresse principale changée, champ « à distance » laissé tel quel) :
        // les anciennes alternatives ne sont pas les siennes.
        let pinned = self.url_is_pinned();
        self.remote = alts_for_submit(
            canonical(&url).as_deref(),
            self.loaded_primary.as_deref(),
            &self.loaded_remote,
            &self.remote,
            pinned,
        );
        self.loaded_primary = canonical(&url);
        self.loaded_remote = self.remote.clone();
        match ServerAddr::parse_list(&self.remote) {
            Ok(list) => backend.set_alt_urls(list.iter().map(ServerAddr::url).collect()),
            Err(e) => {
                self.message = Some((false, e.message()));
                self.message_field = Field::Remote;
                return;
            }
        }
        if self.url_is_pinned() {
            backend.login_saved(self.username.trim(), &self.password);
            self.password.clear();
            self.stage = Stage::LoggingIn;
        } else {
            // Première connexion à cette adresse : on lit d'abord son code, sans rien envoyer.
            backend.probe(&url);
            self.stage = Stage::Probing;
        }
    }

    fn confirm(&mut self, ui: &mut egui::Ui, backend: &Backend, url: &str, fingerprint: &str) {
        let p = *theme::palette(ui);
        let address = ServerAddr::parse(url).ok();
        let public = address.as_ref().is_some_and(ServerAddr::is_public_chain);
        heading(ui, "Approuver ce serveur ?", p.text);
        ui.add_space(4.0);
        if public {
            // Nom vérifié par une autorité publique : rien à comparer, mais le nom bien visible.
            if let Some(a) = &address {
                ui.label(
                    RichText::new(&a.host)
                        .strong()
                        .size(theme::tokens().font.size.heading),
                );
            }
            ui.label(public_confirm_text());
        } else {
            ui.label("Approuvez seulement si ce code est celui affiché sur le Mac serveur.");
            ui.add_space(4.0);
            label(
                ui,
                &format!(
                    "Code de vérification de {}",
                    url.trim_start_matches("https://")
                ),
            );
            code_box(ui, fingerprint, p.line);
            ui.add_space(4.0);
            label(ui, "Code attendu (facultatif)");
        }
        let typed: String = self.expected.split_whitespace().collect();
        let given = !public && !typed.is_empty();
        let same = normalize_fingerprint(&typed).as_deref() == Some(fingerprint);
        let mismatch = given && !same;
        if !public {
            ui.scope(|ui| {
                if given {
                    let color = if same { p.ok } else { p.error };
                    let w = &mut ui.visuals_mut().widgets;
                    for s in [&mut w.inactive, &mut w.hovered] {
                        s.bg_stroke = egui::Stroke::new(1.5, color);
                    }
                }
                ui.add(
                    egui::TextEdit::multiline(&mut self.expected)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(2)
                        .margin(FIELD_MARGIN)
                        .desired_width(f32::INFINITY),
                );
            });
        }
        if mismatch {
            ui.colored_label(p.error, "Différent du code saisi : n'approuvez pas.");
        } else if given {
            ui.colored_label(p.ok, "Identique au code saisi.");
        }
        ui.add_space(8.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 28.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if ui
                    .add_enabled_ui(!mismatch, |ui| {
                        theme::primary_button(ui, "Approuver et se connecter")
                    })
                    .inner
                    .clicked()
                {
                    backend.login(url, fingerprint, self.username.trim(), &self.password);
                    self.password.clear();
                    self.expected.clear();
                    self.stage = Stage::LoggingIn;
                }
                if theme::secondary_button(ui, "Annuler").clicked() {
                    self.password.clear();
                    self.expected.clear();
                    self.stage = Stage::Form;
                }
            },
        );
    }

    fn certificate_changed(
        &mut self,
        ui: &mut egui::Ui,
        backend: &Backend,
        url: &str,
        expected: &str,
        found: &str,
    ) {
        let p = *theme::palette(ui);
        heading(ui, "Le code de vérification a changé", p.error);
        ui.add_space(4.0);
        ui.label(
            "Rien n'a été envoyé. Le serveur a pu être réinstallé, ou un autre appareil se fait \
             passer pour lui.",
        )
        .on_hover_text(url);
        ui.add_space(4.0);
        label(ui, "Code approuvé");
        code_box(ui, expected, p.line);
        label(ui, "Code présenté");
        code_box(ui, found, p.error);
        ui.add_space(4.0);
        ui.checkbox(
            &mut self.confirm_reset,
            "Je sais pourquoi et je veux approuver le nouveau",
        );
        ui.add_space(4.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), 28.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if theme::primary_button(ui, "Réessayer").clicked() {
                    backend.reconnect();
                }
                let remove = ui
                    .add_enabled_ui(self.confirm_reset, |ui| {
                        theme::destructive_button(ui, "Retirer l'ancien code")
                    })
                    .inner;
                if remove.clicked() {
                    self.confirm_reset = false;
                    backend.reset_pinned_certificate(Some(url.to_string()));
                }
            },
        );
    }

    fn incompatible(ui: &mut egui::Ui, backend: &Backend, message: &str) -> Option<Request> {
        let p = *theme::palette(ui);
        let mut request = None;
        ui.vertical_centered(|ui| {
            heading(ui, "Versions incompatibles", p.text);
            ui.add_space(4.0);
            ui.label(message);
        });
        ui.add_space(8.0);
        centered_row(ui, "versions-buttons", |ui| {
            if theme::secondary_button(ui, "Changer de serveur…").clicked() {
                request = Some(Request::LeaveIncompatible);
            }
            if theme::primary_button(ui, "Réessayer").clicked() {
                backend.reconnect();
            }
        });
        request
    }
}

const FIELD_MARGIN: egui::Margin = egui::Margin {
    left: 8,
    right: 8,
    top: 5,
    bottom: 5,
};

fn title(ui: &mut egui::Ui) {
    ui.label(
        RichText::new("Ostal")
            .size(theme::tokens().font.size.heading)
            .strong(),
    );
}

fn heading(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.label(
        RichText::new(text)
            .size(theme::tokens().font.size.title)
            .strong()
            .color(color),
    );
}

fn label(ui: &mut egui::Ui, text: &str) {
    let color = theme::palette(ui).text_secondary;
    ui.label(RichText::new(text).size(12.0).color(color));
}

/// Le champ en erreur garde sa valeur, avec une bordure de 1,5 px en `error`.
fn mark_invalid(ui: &mut egui::Ui, wrong: bool) {
    if !wrong {
        return;
    }
    let error = theme::palette(ui).error;
    let w = &mut ui.visuals_mut().widgets;
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active] {
        s.bg_stroke = egui::Stroke::new(1.5, error);
    }
}

/// Un champ sur toute la largeur, avec son erreur dessous.
fn field(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    enabled: bool,
    error: Option<&str>,
) -> egui::Response {
    let response = ui
        .scope(|ui| {
            mark_invalid(ui, error.is_some());
            ui.add_enabled(
                enabled,
                egui::TextEdit::singleline(value)
                    .hint_text(hint)
                    .margin(FIELD_MARGIN)
                    .desired_width(f32::INFINITY),
            )
        })
        .inner;
    if let Some(text) = error {
        error_line(ui, text);
    }
    response
}

fn error_line(ui: &mut egui::Ui, text: &str) {
    let color = theme::palette(ui).error;
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).wrap());
}

fn text_link(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    let color = theme::palette(ui).accent_text;
    let button = egui::Button::new(RichText::new(text).size(12.0).color(color)).frame(false);
    ui.add_enabled(enabled, button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// Les groupes de quatre du code, huit par ligne, pour le comparer à l'œil.
fn code_lines(fingerprint: &str) -> String {
    let code = verification_code(&format!("#{fingerprint}")).unwrap_or_default();
    code.split(' ')
        .collect::<Vec<_>>()
        .chunks(8)
        .map(|line| line.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn code_box(ui: &mut egui::Ui, fingerprint: &str, line: egui::Color32) {
    let p = *theme::palette(ui);
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, line))
        .corner_radius(egui::CornerRadius::same(theme::tokens().radius.md))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(
                RichText::new(code_lines(fingerprint)).monospace(),
            ));
        });
}

/// Une colonne de `width` au plus, au milieu de la fenêtre ; plus haute que la fenêtre, elle
/// défile.
pub(super) fn centered_page(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let room = ui.available_size();
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            // La hauteur du dessin précédent sert à centrer celui-ci.
            let id = ui.scope_id().with("centered-height");
            let known: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
            ui.add_space(((room.y - known) / 2.0).max(8.0));
            let width = width.min(room.x - 28.0);
            let height = ui
                .vertical_centered(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(width);
                            add(ui);
                        },
                    )
                    .response
                    .rect
                    .height()
                })
                .inner;
            if (height - known).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(id, height));
                ui.ctx().request_repaint();
            }
            ui.add_space(8.0);
        });
}

/// Des boutons côte à côte, au milieu.
pub(super) fn centered_row(ui: &mut egui::Ui, salt: &str, add: impl FnOnce(&mut egui::Ui)) {
    let id = ui.scope_id().with(salt);
    let known: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - known) / 2.0).max(0.0));
        let width = ui.horizontal(add).response.rect.width();
        if (width - known).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(id, width));
            ui.ctx().request_repaint();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_user_is_told_which_name_a_public_certificate_will_check() {
        let note = public_chain_note("https://maison.exemple.fr 100.64.0.5").unwrap();
        assert!(note.contains("maison.exemple.fr") && !note.contains("100.64.0.5"));
        let two = public_chain_note("a.exemple.fr:443, b.exemple.fr:443").unwrap();
        assert!(two.contains("a.exemple.fr, b.exemple.fr"));
        // Rien à dire pour une IP, un nom .local, un autre port, une liste illisible ou vide.
        for none in [
            "",
            "192.168.1.20:443",
            "mac.local:443",
            "maison.exemple.fr:8443",
            "maison.exemple.fr",
            "http://x",
        ] {
            assert_eq!(public_chain_note(none), None, "{none:?}");
        }
        // L'écran d'approbation d'un nom public ne demande aucune empreinte.
        assert!(public_confirm_text().contains("sans code à comparer"));
        // Le code se compare en groupes de quatre, huit par ligne.
        let code = code_lines(&["AB"; 32].join(":"));
        assert_eq!(code.lines().count(), 2);
        assert!(code.starts_with("ABAB ABAB ABAB"), "{code}");
    }

    #[test]
    fn changing_the_primary_address_does_not_keep_the_old_alternatives() {
        let old = "https://192.168.1.20:8443";
        let new = "https://autre.local:8443";
        let alts = "https://mac.tailnet-xxxx.ts.net:8443";
        // Autre serveur, pas encore épinglé, champ resté tel quel : vidé.
        assert_eq!(alts_for_submit(Some(new), Some(old), alts, alts, false), "");
        // Même serveur : gardé.
        assert_eq!(
            alts_for_submit(Some(old), Some(old), alts, alts, false),
            alts
        );
        // Adresse changée mais champ rempli par l'utilisateur : gardé.
        let typed = "https://autre.tailnet-xxxx.ts.net:8443";
        assert_eq!(
            alts_for_submit(Some(new), Some(old), alts, typed, false),
            typed
        );
        // Adresse déjà épinglée : gardé.
        assert_eq!(
            alts_for_submit(Some(new), Some(old), alts, alts, true),
            alts
        );
    }

    #[test]
    fn an_error_goes_under_the_field_it_is_about_by_its_kind_not_its_text() {
        let api = |code| NetError::Api {
            status: 401,
            code,
            detail: None,
            retry_after_s: None,
        };
        assert_eq!(
            field_of(&api(Some(ErrorCode::InvalidCredentials))),
            Field::Password
        );
        assert_eq!(
            field_of(&api(Some(ErrorCode::TooManyAttempts))),
            Field::Password
        );
        assert_eq!(field_of(&api(Some(ErrorCode::BadRequest))), Field::General);
        assert_eq!(field_of(&api(None)), Field::General);
        assert_eq!(
            field_of(&NetError::Unreachable("refusée".into())),
            Field::Server
        );
        assert_eq!(field_of(&NetError::Timeout), Field::Server);
        assert_eq!(field_of(&NetError::BadAddress("x".into())), Field::Server);
        assert_eq!(field_of(&NetError::Local("fichier".into())), Field::General);
    }

    #[test]
    fn a_failure_keeps_its_field_and_a_note_is_general() {
        let mut screen = ConnectScreen::new();
        screen.failed(&NetError::Timeout);
        assert_eq!(screen.message_field, Field::Server);
        screen.note(Some("Version incompatible.".into()));
        assert_eq!(screen.message_field, Field::General);
        screen.logged_out(None, false, Some("Votre session a expiré.".into()));
        assert_eq!(screen.message_field, Field::General);
        assert_eq!(screen.message_text(), Some("Votre session a expiré."));
    }
}
