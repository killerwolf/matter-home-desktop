//! La vue « Plan » de la fenêtre principale : le plan seul, plein cadre, avec les mêmes gestes
//! qu'aux Appareils. Elle ne modifie rien : « Modifier le plan » est une fenêtre à part.

use std::collections::HashMap;

use eframe::egui::{self, Sense, Vec2};
use ostal_client::model::Model;
use protocol::home::ItemKind;

use super::super::commands::MenuCommand;
use super::super::devices::{self, Expect};
use super::super::theme;
use super::canvas::{floor_segments, Scene};
use super::PlanView;

/// Place gardée sous le plan pour les segments d'étage.
const FLOORS_H: f32 = 36.0;
/// Marge autour du plan, en mètres.
const MARGIN: f32 = 0.25;

/// Ce que la vue demande à l'application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanAction {
    None,
    /// Clic sur un appareil : comme sur sa tuile (basculer, ouvrir, fermer, fiche).
    Click(u64),
    /// Une commande du menu au clic droit.
    Command(MenuCommand, u64),
    /// La caméra en grand, dans la vue Caméras.
    Camera(u64),
    /// La même, en qualité haute.
    CameraHigh(u64),
    /// La vue Caméras, avec les événements.
    Events,
    /// La fenêtre « Modifier le plan ».
    Edit,
}

impl PlanView {
    pub fn show_view(
        &mut self,
        ui: &mut egui::Ui,
        model: &Model,
        expect: &HashMap<u64, Expect>,
        open_device: Option<u64>,
    ) -> PlanAction {
        let mut action = PlanAction::None;
        if self.plan.floors.is_empty() {
            if empty_state(ui, ui.max_rect(), "Aucun étage", "Créer un étage") {
                self.repair_floors();
                action = PlanAction::Edit;
            }
            return action;
        }
        self.clamp_floor();
        let size = ui.available_size().max(Vec2::splat(120.0));
        let (resp, painter) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        let several = self.plan.floors.len() > 1;
        let bottom = if several { FLOORS_H } else { 0.0 };
        self.view.prepare(ui, &self.plan, &resp, MARGIN, bottom);
        if resp.dragged() {
            self.view.pan(resp.drag_delta());
        }

        let under = resp
            .hover_pos()
            .and_then(|p| self.view.item_at(&self.plan, rect, p));
        let kind = |id: u64| {
            self.plan.floors[self.view.floor]
                .items
                .iter()
                .find(|i| i.id == id)
                .map(|i| i.kind.clone())
        };
        // Ce qu'un clic peut ouvrir : un appareil connu, une caméra que le serveur connaît.
        let target = |id: u64| match kind(id)? {
            ItemKind::Device { node_id, .. } if model.devices.contains_key(&node_id) => {
                Some(PlanAction::Click(node_id))
            }
            ItemKind::Camera { camera_id, .. } if model.camera(camera_id).is_some() => {
                Some(PlanAction::Camera(camera_id))
            }
            _ => None,
        };
        let clickable = under.and_then(target);
        let mut fit = false;
        if resp.double_clicked() && under.is_none() {
            fit = true;
        } else if resp.clicked() {
            if let Some(chosen) = clickable {
                action = chosen;
            }
        }
        if resp.secondary_clicked() {
            self.context_view = under;
        }
        let context = self.context_view.and_then(target);
        resp.context_menu(|ui| match context {
            Some(PlanAction::Click(node)) => {
                let sheet_open = open_device == Some(node);
                if let Some(subject) = devices::subject_of(&model.devices, node, expect, sheet_open)
                {
                    let items = devices::context_items(subject);
                    if let Some(command) = devices::menu_ui(ui, &items) {
                        action = PlanAction::Command(command, node);
                    }
                }
            }
            Some(PlanAction::Camera(id)) => {
                ui.set_min_width(190.0);
                if ui.button("Voir en grand").clicked() {
                    action = PlanAction::Camera(id);
                    ui.close();
                }
                let sub = model.camera(id).is_some_and(|c| c.has_sub_stream);
                let high = ui
                    .add_enabled(sub, egui::Button::selectable(!sub, "Qualité haute"))
                    .on_disabled_hover_text("Cette caméra n'a qu'une vidéo, en haute qualité.");
                if high.clicked() {
                    action = PlanAction::CameraHigh(id);
                    ui.close();
                }
                if ui.button("Événements").clicked() {
                    action = PlanAction::Events;
                    ui.close();
                }
            }
            _ => {
                ui.set_min_width(190.0);
                if ui.button("Modifier le plan…").clicked() {
                    action = PlanAction::Edit;
                    ui.close();
                }
                if ui.button("Ajuster le plan").clicked() {
                    fit = true;
                    ui.close();
                }
            }
        });
        if fit {
            self.view.fit_pending = true;
            ui.ctx().request_repaint();
        }

        self.view.paint(
            ui,
            &painter,
            &resp,
            &Scene {
                plan: &self.plan,
                devices: &model.devices,
                cameras: &model.cameras,
                expect: Some(expect),
                edit: false,
                selection: None,
                open_device,
            },
        );
        if clickable.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let floor = &self.plan.floors[self.view.floor];
        if floor.rooms.is_empty()
            && floor.items.is_empty()
            && empty_state(ui, rect, "Plan vide", "Dessiner le plan")
        {
            action = PlanAction::Edit;
        }
        if several {
            let area =
                egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 28.0), rect.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
            let chosen = floor_segments(&mut child, &self.plan, self.view.floor)
                .iter()
                .position(egui::Response::clicked);
            if let Some(i) = chosen {
                self.view.show_floor(i);
                ui.ctx().request_repaint();
            }
        }
        action
    }
}

/// Un mot au centre et un bouton. Rend `true` au clic.
pub(super) fn empty_state(ui: &mut egui::Ui, rect: egui::Rect, text: &str, button: &str) -> bool {
    let area = egui::Rect::from_center_size(rect.center(), Vec2::new(240.0, 60.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(area)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    child.label(text);
    child.add_space(4.0);
    theme::primary_button(&mut child, button).clicked()
}
