//! Les deux fenêtres à part : « Modifier le plan » (⌘E, 900 × 600) et « Automatismes » (⌥⌘A,
//! 760 × 520). Sur le modèle des Réglages : la commande Édition les attend quand elles sont au
//! premier plan, ⌘W et Échap les ferment, macOS garde leur place.
//!
//! Fermer l'une d'elles ne perd rien : le document vit dans l'application, son envoi continue.
//! Ce qui ouvre une alerte est déposé ([`WindowRequest`]) et traité par la logique de l'app, une
//! fois la fenêtre dessinée.

use eframe::egui::{
    self, Align, Layout, RichText, ViewportBuilder, ViewportClass, ViewportCommand, ViewportId,
};

use super::commands::Front;
use super::*;

pub const PLAN_TITLE: &str = "Modifier le plan";
pub const RULES_TITLE: &str = "Automatismes";

/// Une fenêtre à part, ouverte.
#[derive(Debug, Default)]
pub struct Secondary {
    /// La place gardée n'est pas encore reprise (la fenêtre vient d'être créée).
    frame_pending: bool,
    /// Relevés à son dernier dessin.
    pub(super) focused: bool,
    pub(super) text_focus: bool,
    pub(super) holding: bool,
}

impl Secondary {
    pub(super) fn new() -> Self {
        Self {
            frame_pending: true,
            ..Default::default()
        }
    }
}

/// Ce qu'une de ces fenêtres demande à l'application (une alerte suit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowRequest {
    DeleteFloor,
    DeleteRule(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Plan,
    Rules,
}

impl Which {
    pub fn viewport_id(self) -> ViewportId {
        ViewportId::from_hash_of(match self {
            Which::Plan => "ostal-plan",
            Which::Rules => "ostal-rules",
        })
    }

    /// (titre, nom de la place gardée, taille, taille minimale)
    fn window(self) -> (&'static str, &'static str, [f32; 2], [f32; 2]) {
        match self {
            Which::Plan => (PLAN_TITLE, "OstalPlan", [900.0, 600.0], [620.0, 420.0]),
            Which::Rules => (
                RULES_TITLE,
                "OstalAutomatismes",
                [760.0, 520.0],
                [620.0, 400.0],
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictChoice {
    Theirs,
    Mine,
}

/// « Modifié ailleurs » : voir l'autre version, ou garder la sienne.
pub fn conflict_banner(ui: &mut egui::Ui) -> Option<ConflictChoice> {
    let mut choice = None;
    ui.horizontal_wrapped(|ui| {
        ui.label("Modifié ailleurs");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Garder la mienne").clicked() {
                choice = Some(ConflictChoice::Mine);
            }
            if ui.button("Voir l'autre").clicked() {
                choice = Some(ConflictChoice::Theirs);
            }
        });
    });
    choice
}

/// Un brouillon qui n'est pas (encore) parti, avec de quoi en sortir. `true` : l'abandonner.
pub fn draft_banner(ui: &mut egui::Ui, text: &str, can_revert: bool) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.label(text);
        ui.add_enabled(can_revert, egui::Button::new("Annuler mes changements"))
            .on_disabled_hover_text("Un envoi est en cours : réessayez dans un instant.")
            .clicked()
    })
    .inner
}

impl MatterApp {
    fn secondary(&self, which: Which) -> Option<&Secondary> {
        match which {
            Which::Plan => self.plan_window.as_ref(),
            Which::Rules => self.rules_window.as_ref(),
        }
    }

    fn secondary_mut(&mut self, which: Which) -> Option<&mut Secondary> {
        match which {
            Which::Plan => self.plan_window.as_mut(),
            Which::Rules => self.rules_window.as_mut(),
        }
    }

    /// La fenêtre au premier plan, pour les menus.
    pub(super) fn front(&self) -> Front {
        if self.plan_window.as_ref().is_some_and(|w| w.focused) {
            Front::Plan
        } else if self.rules_window.as_ref().is_some_and(|w| w.focused) {
            Front::Rules
        } else {
            Front::Main
        }
    }

    /// Le pointeur est enfoncé dans une fenêtre à part (glisser en cours : rien ne part).
    pub(super) fn window_holding(&self) -> bool {
        [&self.plan_window, &self.rules_window]
            .into_iter()
            .flatten()
            .any(|w| w.focused && w.holding)
    }

    /// Ouvre la fenêtre (ou la ramène devant).
    pub(super) fn open_window(&mut self, ctx: &egui::Context, which: Which) {
        if self.secondary(which).is_some() {
            let id = which.viewport_id();
            ctx.send_viewport_cmd_to(id, ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd_to(id, ViewportCommand::Focus);
        } else {
            self.new_window(which);
            // La fenêtre se dessine avec la principale : réduite, celle-ci ne le ferait pas.
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
        }
        ctx.request_repaint();
    }

    pub(super) fn new_window(&mut self, which: Which) {
        match which {
            Which::Plan => {
                self.plan.open_editor();
                self.plan_window = Some(Secondary::new());
            }
            Which::Rules => self.rules_window = Some(Secondary::new()),
        }
    }

    pub(super) fn close_window(&mut self, which: Which) {
        match which {
            Which::Plan => {
                self.plan_window = None;
                self.plan.close_editor();
                self.floor_rename = None;
                if std::mem::take(&mut self.rename_in_editor) {
                    self.rename = None;
                }
            }
            Which::Rules => self.rules_window = None,
        }
    }

    /// Dessine les fenêtres ouvertes. À appeler à chaque image de la fenêtre principale.
    pub(super) fn secondary_windows(&mut self, ctx: &egui::Context) {
        self.secondary_window(ctx, Which::Plan);
        self.secondary_window(ctx, Which::Rules);
    }

    fn secondary_window(&mut self, ctx: &egui::Context, which: Which) {
        let Some(state) = self.secondary(which) else {
            return;
        };
        let was_typing = state.text_focus;
        let (title, frame_name, size, min) = which.window();
        let builder = ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(size)
            .with_min_inner_size(min);
        let keep = ctx.show_viewport_immediate(which.viewport_id(), builder, |ui, class| {
            let own_window = !matches!(class, ViewportClass::EmbeddedWindow);
            let mut keep = true;
            if own_window {
                self.deliver_edit_events(ui);
                // ⌘W ou le bouton rouge.
                if ui.input(|i| i.viewport().close_requested()) {
                    keep = false;
                }
                let focused = ui.input(|i| i.viewport().focused == Some(true));
                if let Some(state) = self.secondary_mut(which) {
                    state.focused = focused;
                }
            }
            // Relevé avant le dessin : Échap ferme d'abord le menu ou la feuille.
            let busy = egui::Popup::is_any_open(ui.ctx())
                || self.floor_rename.is_some()
                || self.rename_in_editor;
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::palette(ui).bg))
                .show(ui, |ui| self.window_contents(ui, which));
            if which == Which::Plan {
                let ctx = ui.ctx().clone();
                self.editor_sheets(&ctx);
            }
            // « Essayer » et un envoi refusé : le message se voit là où l'on est.
            self.error_overlay(&ui.ctx().clone());
            let typing = ui.ctx().text_edit_focused();
            if own_window
                && !busy
                && !was_typing
                && !typing
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
            {
                // Dans le plan, Échap désélectionne d'abord.
                if which != Which::Plan || !self.plan.clear_selection() {
                    keep = false;
                }
            }
            let holding = ui.input(|i| i.pointer.any_down());
            if let Some(state) = self.secondary_mut(which) {
                state.text_focus = typing;
                state.holding = holding;
            }
            keep
        });
        if !keep {
            self.close_window(which);
            ctx.request_repaint();
            return;
        }
        let native = self.native_menu.is_some();
        if let Some(state) = self.secondary_mut(which) {
            // Sans barre de menus native (essais), pas de fenêtre du système à retrouver.
            if state.frame_pending && native {
                state.frame_pending = !native_menu::remember_frame(title, frame_name);
            }
        }
    }

    /// Le contenu d'une fenêtre. Sans liaison, rien ne se modifie (les brouillons restent).
    pub(super) fn window_contents(&mut self, ui: &mut egui::Ui, which: Which) {
        if !self.connected() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("Plus de connexion à la maison")
                        .color(theme::palette(ui).text_secondary),
                );
            });
            return;
        }
        match which {
            Which::Plan => match self.show_plan_editor(ui) {
                plan::EditorAction::None => {}
                plan::EditorAction::Rename(id) => {
                    let free = self.rename.is_none();
                    if let Some(d) = self.model.devices.get(&id).filter(|_| free) {
                        self.rename = Some(customize::DeviceEdit {
                            name: d.info.name.clone(),
                            ..customize::DeviceEdit::from_info(&d.info)
                        });
                        self.rename_in_editor = true;
                    }
                }
                plan::EditorAction::RenameFloor => self.ask_floor_name(),
                plan::EditorAction::DeleteFloor => {
                    self.ask_window(ui.ctx(), WindowRequest::DeleteFloor)
                }
            },
            Which::Rules => {
                self.rules.cameras = self
                    .model
                    .cameras
                    .iter()
                    .map(|c| (c.id, c.name.clone()))
                    .collect();
                match self
                    .rules
                    .show(ui, &self.model.devices, &self.model.rule_runs)
                {
                    rules::RulesAction::None => {}
                    rules::RulesAction::Test(id) => self.test_rule(id),
                    rules::RulesAction::Delete(id) => {
                        self.ask_window(ui.ctx(), WindowRequest::DeleteRule(id))
                    }
                }
            }
        }
    }

    /// « Renommer l'étage… » : la feuille de la fenêtre du plan.
    /// L'éditeur du plan ; sous une de ses feuilles, ses raccourcis ne touchent pas au plan.
    pub(super) fn show_plan_editor(&mut self, ui: &mut egui::Ui) -> plan::EditorAction {
        self.plan.keys_blocked =
            self.floor_rename.is_some() || (self.rename.is_some() && self.rename_in_editor);
        self.plan.show_editor(ui, &self.model)
    }

    pub(super) fn ask_floor_name(&mut self) {
        if let (Some(id), Some(name)) = (self.plan.floor_id(), self.plan.floor_name()) {
            self.floor_rename = Some((id, name));
        }
    }

    fn ask_window(&mut self, ctx: &egui::Context, request: WindowRequest) {
        self.window_requests.push(request);
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Traite les demandes (alertes comprises). Appelée par la logique de l'app.
    pub(super) fn run_window_requests(&mut self) {
        for request in std::mem::take(&mut self.window_requests) {
            match request {
                WindowRequest::DeleteFloor => self.delete_floor(),
                WindowRequest::DeleteRule(id) => {
                    let Some(name) = self.rules.name_of(id) else {
                        continue;
                    };
                    let question = confirm::Confirmation::DeleteAutomation { name };
                    if (self.ask)(&question.dialog()) {
                        self.rules.delete(id);
                    }
                }
            }
        }
    }

    /// « Supprimer l'étage… » : après confirmation. Le dernier étage reste.
    pub(super) fn delete_floor(&mut self) {
        if self.plan.plan().floors.len() <= 1 {
            return;
        }
        if let Some(name) = self.plan.floor_name() {
            if (self.ask)(&confirm::Confirmation::DeleteFloor { name }.dialog()) {
                self.plan.delete_floor();
            }
        }
    }
}
