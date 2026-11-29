//! La fenêtre « Modifier le plan » : barre de 36 px (étages, + Étage, + Pièce), canevas et
//! colonne de 200 px (sélection, appareils et caméras à placer, décor). Elle enregistre seule ;
//! ⌘Z annule.

use std::time::Instant;

use eframe::egui::{self, Margin, RichText, Sense, Stroke, StrokeKind, Vec2};
use ostal_client::model::Model;
use protocol::home::{
    self, snap, FovShape, Item, ItemKind, OpeningKind, Symbol, ITEM_SNAP, MAX_CAMERA_RANGE,
    MAX_FOV, MIN_CAMERA_RANGE, MIN_FOV, MIN_ROOM_SIZE, ROOM_SNAP,
};

use super::super::theme;
use super::super::tile_icons;
use super::super::windows::{conflict_banner, draft_banner, ConflictChoice};
use super::canvas::{floor_segments, Drag, Scene};
use super::view::empty_state;
use super::{camera, icon_of, is_opening_item, short, shutter_picker, PlanView, Selection};

const COLUMN_W: f32 = 200.0;
const BAR_H: f32 = 36.0;
const MARGIN: f32 = 1.2;

/// Ce que l'on fait glisser depuis la colonne vers le plan.
#[derive(Debug, Clone, Copy)]
enum Payload {
    Device(u64),
    Decor(Symbol),
    Camera(u64),
}

/// Ce que la fenêtre demande à l'application (une feuille ou une alerte suit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    None,
    /// « Renommer… » l'appareil.
    Rename(u64),
    RenameFloor,
    DeleteFloor,
}

impl PlanView {
    pub fn show_editor(&mut self, ui: &mut egui::Ui, model: &Model) -> EditorAction {
        let mut action = EditorAction::None;
        let p = *theme::palette(ui);
        if self.plan.floors.is_empty() {
            if empty_state(ui, ui.max_rect(), "Aucun étage", "Créer un étage") {
                self.repair_floors();
            }
            return action;
        }
        self.clamp_floor();
        self.editor_keys(ui);

        self.editor_bar(ui, &mut action);
        if self.sync.remote().is_some() {
            egui::Panel::top("plan-conflict")
                .frame(
                    egui::Frame::new()
                        .fill(p.banner_info)
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| match conflict_banner(ui) {
                    Some(ConflictChoice::Theirs) => self.accept_remote(),
                    Some(ConflictChoice::Mine) => self.sync.keep_mine(Instant::now()),
                    None => {}
                });
        }
        if let Some(text) = self.notice() {
            let can = self.can_revert();
            let revert = egui::Panel::bottom("plan-draft")
                .frame(
                    egui::Frame::new()
                        .fill(p.banner_warn)
                        .inner_margin(Margin::symmetric(12, 4)),
                )
                .show(ui, |ui| draft_banner(ui, &text, can))
                .inner;
            if revert {
                self.revert_to_server();
            }
        }
        if self.plan.floors.is_empty() {
            return action;
        }

        // Ce que la colonne et le canevas changent pendant cette image s'annule d'un seul ⌘Z par
        // geste (glisser, saisie dans un champ).
        let before = self.plan.clone();
        egui::Panel::right("plan-column")
            .resizable(false)
            .exact_size(COLUMN_W)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(10, 8)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        // Rien ne doit élargir la colonne.
                        ui.set_max_width(COLUMN_W - 20.0);
                        self.inspector(ui, model, &mut action);
                        self.palette(ui, model);
                    });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| self.editor_canvas(ui, model, &mut action));

        let group = if ui.input(|i| i.pointer.any_down()) {
            Some(egui::Id::unique("plan-pointer"))
        } else {
            ui.ctx().memory(|m| m.focused())
        };
        if self.plan != before {
            if group.is_none() || group != self.gesture {
                self.remember(before);
            }
            self.gesture = group;
            self.sync.mark_changed(Instant::now());
        } else if group != self.gesture {
            self.gesture = None;
        }
        action
    }

    /// ⌘Z, ⇧⌘Z et ⌫. Dans un champ de texte, les touches restent au texte.
    fn editor_keys(&mut self, ui: &egui::Ui) {
        if self.keys_blocked || ui.ctx().text_edit_focused() {
            return;
        }
        let (redo, undo, delete) = ui.input_mut(|i| {
            let shift = egui::Modifiers {
                shift: true,
                ..egui::Modifiers::COMMAND
            };
            // ⇧⌘Z d'abord : le motif ⌘Z l'accepterait aussi.
            (
                i.consume_key(shift, egui::Key::Z),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)
                    | i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace),
            )
        });
        if redo {
            self.redo();
        }
        if undo {
            self.undo();
        }
        if delete {
            self.delete_selection();
        }
    }

    fn editor_bar(&mut self, ui: &mut egui::Ui, action: &mut EditorAction) {
        let p = *theme::palette(ui);
        egui::Panel::top("plan-bar")
            .exact_size(BAR_H)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(10, 0)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let several = self.plan.floors.len() > 1;
                        let segments = floor_segments(ui, &self.plan, self.editor.floor);
                        let mut chosen = None;
                        for (i, response) in segments.iter().enumerate() {
                            if response.clicked() || response.secondary_clicked() {
                                chosen = Some(i);
                            }
                            response.context_menu(|ui| {
                                ui.set_min_width(160.0);
                                if ui.button("Renommer…").clicked() {
                                    *action = EditorAction::RenameFloor;
                                    ui.close();
                                }
                                // Le dernier étage ne se supprime pas.
                                if several && ui.button("Supprimer").clicked() {
                                    *action = EditorAction::DeleteFloor;
                                    ui.close();
                                }
                            });
                        }
                        if let Some(i) = chosen.filter(|i| *i != self.editor.floor) {
                            self.editor.show_floor(i);
                            self.selection = None;
                        }
                        ui.add_space(4.0);
                        if ui.button("+ Étage").clicked() {
                            self.add_floor();
                        }
                        if ui.button("+ Pièce").clicked() {
                            self.add_room();
                        }
                    });
                });
            });
    }

    /// Les réglages de la sélection, en haut de la colonne.
    fn inspector(&mut self, ui: &mut egui::Ui, model: &Model, action: &mut EditorAction) {
        let p = *theme::palette(ui);
        let floor = self.editor.floor;
        let focus = std::mem::take(&mut self.focus_name);
        let full = ui.available_width();
        let wide = |ui: &mut egui::Ui, text: RichText| {
            ui.add(egui::Button::new(text).min_size(Vec2::new(full, 24.0)))
                .clicked()
        };
        let remove = match self.selection {
            Some(Selection::Room(id)) => {
                let Some(room) = self.plan.floors[floor]
                    .rooms
                    .iter_mut()
                    .find(|r| r.id == id)
                else {
                    return;
                };
                ui.strong("Pièce");
                let field =
                    ui.add(egui::TextEdit::singleline(&mut room.name).desired_width(full - 8.0));
                if focus {
                    field.request_focus();
                }
                let size = format!("{:.1} × {:.1} m", room.w, room.h).replace('.', ",");
                ui.label(RichText::new(size).color(p.text_secondary));
                wide(ui, RichText::new("Supprimer la pièce").color(p.error))
            }
            Some(Selection::Item(id)) => {
                let Some(idx) = self.plan.floors[floor]
                    .items
                    .iter()
                    .position(|i| i.id == id)
                else {
                    return;
                };
                let item = &mut self.plan.floors[floor].items[idx];
                match &mut item.kind {
                    ItemKind::Camera {
                        camera_id,
                        fov,
                        range,
                        shape,
                    } => {
                        let found = model.camera(*camera_id);
                        let state = camera::CameraState::of(found);
                        let title = found.map_or_else(
                            || "Caméra supprimée".to_string(),
                            |c| format!("Caméra {}", c.name),
                        );
                        ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                        if matches!(
                            state,
                            camera::CameraState::Unreachable | camera::CameraState::Unknown
                        ) {
                            ui.colored_label(state.color(&p), state.label());
                        }
                        if found.is_some() {
                            ui.horizontal(|ui| {
                                ui.label("Orientation");
                                // Ni plafond à 359 ni 359,x : on laisse dépasser puis on ramène
                                // dans [0, 360) (359 puis un cran de plus = 0).
                                let turned = ui
                                    .add(
                                        egui::DragValue::new(&mut item.rotation)
                                            .range(-720.0..=720.0)
                                            .speed(1.0)
                                            .fixed_decimals(0)
                                            .suffix(" °"),
                                    )
                                    .on_hover_text(
                                        "0 ° : vers le haut du plan. Ou tirez la poignée ronde \
                                         (Maj : sans aimantation).",
                                    )
                                    .changed();
                                if turned || !(0.0..360.0).contains(&item.rotation) {
                                    item.rotation = home::normalize_rotation(item.rotation);
                                }
                            });
                            ui.spacing_mut().slider_width = full - 70.0;
                            ui.label("Ouverture");
                            ui.add(
                                egui::Slider::new(fov, MIN_FOV..=MAX_FOV)
                                    .suffix(" °")
                                    .fixed_decimals(0),
                            );
                            ui.label("Portée");
                            ui.add(
                                egui::Slider::new(range, MIN_CAMERA_RANGE..=MAX_CAMERA_RANGE)
                                    .logarithmic(true)
                                    .suffix(" m")
                                    .step_by(0.25)
                                    .clamping(egui::SliderClamping::Always),
                            )
                            .on_hover_text("Ou tirez la poignée carrée au bout du champ.");
                            ui.horizontal(|ui| {
                                for s in FovShape::ALL {
                                    ui.selectable_value(shape, s, s.label());
                                }
                            });
                        }
                    }
                    ItemKind::Device {
                        node_id,
                        symbol,
                        opening,
                    } => match model.devices.get(node_id) {
                        Some(d) => {
                            ui.add(egui::Label::new(RichText::new(&d.info.name).strong()).wrap());
                            if d.info.caps.contact {
                                // Matter ne distingue pas une porte d'une fenêtre.
                                let current = opening.unwrap_or(
                                    if d.info.icon.or(*symbol) == Some(Symbol::Window) {
                                        OpeningKind::Window
                                    } else {
                                        OpeningKind::Door
                                    },
                                );
                                ui.label("Type");
                                egui::ComboBox::from_id_salt(("opening-kind", id))
                                    .width(full - 8.0)
                                    .selected_text(current.label())
                                    .show_ui(ui, |ui| {
                                        for k in OpeningKind::ALL {
                                            if ui
                                                .selectable_label(current == k, k.label())
                                                .clicked()
                                                && current != k
                                            {
                                                *opening = Some(k);
                                            }
                                        }
                                    });
                            }
                        }
                        None => {
                            ui.strong("Appareil inconnu");
                            ui.label(
                                RichText::new(format!("{node_id:016X}")).color(p.text_secondary),
                            );
                        }
                    },
                    ItemKind::Decor { symbol, label } => {
                        ui.strong("Décor");
                        let field = ui.add(
                            egui::TextEdit::singleline(label)
                                .hint_text(symbol.label())
                                .desired_width(full - 8.0),
                        );
                        if focus {
                            field.request_focus();
                        }
                        egui::ComboBox::from_id_salt(("decor", id))
                            .width(full - 8.0)
                            .selected_text(symbol.label())
                            .show_ui(ui, |ui| {
                                for s in Symbol::ALL {
                                    ui.selectable_value(symbol, s, s.label());
                                }
                            });
                    }
                }
                // Une porte ou une fenêtre peut être équipée d'un volet roulant (extension
                // Somfy) : il n'est pas posé librement, il est rattaché à l'ouverture.
                if is_opening_item(&self.plan.floors[floor].items[idx], &model.devices) {
                    shutter_picker(ui, &mut self.plan, id, &model.devices);
                }
                if let ItemKind::Device { node_id, .. } = self.plan.floors[floor].items[idx].kind {
                    if model.devices.contains_key(&node_id) && wide(ui, "Renommer…".into()) {
                        *action = EditorAction::Rename(node_id);
                    }
                }
                wide(ui, "Retirer du plan".into())
            }
            None => return,
        };
        if remove {
            self.delete_selection();
        }
        ui.separator();
    }

    /// Ce qui se pose sur le plan.
    fn palette(&mut self, ui: &mut egui::Ui, model: &Model) {
        let p = *theme::palette(ui);
        let title = |ui: &mut egui::Ui, text: &str| {
            ui.label(RichText::new(text).strong().color(p.text_secondary));
        };
        // Une ligne : l'icône dessinée et le nom.
        // `None` : une caméra.
        let row = |ui: &mut egui::Ui, icon: Option<tile_icons::IconKind>, name: &str, dot: bool| {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
            let painter = ui.painter_at(rect);
            let at = egui::pos2(rect.left() + 10.0, rect.center().y);
            match icon {
                Some(icon) => tile_icons::paint(&painter, at, 16.0, icon, &p, 1.0),
                None => paint_camera(&painter, at, p.text_secondary),
            }
            painter.text(
                egui::pos2(rect.left() + 24.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                name,
                egui::FontId::proportional(12.0),
                p.text,
            );
            if dot {
                painter.circle_filled(egui::pos2(rect.right() - 6.0, rect.center().y), 3.5, p.warn);
            }
        };

        title(ui, "Appareils");
        let placed = self.plan.placed_devices();
        let mut any = false;
        for (id, d) in model.devices.iter().filter(|(id, _)| !placed.contains(id)) {
            any = true;
            ui.dnd_drag_source(
                egui::Id::unique(("plan_dev", *id)),
                Payload::Device(*id),
                |ui| {
                    let icon =
                        icon_of(d).map_or(tile_icons::IconKind::Generic, tile_icons::of_symbol);
                    row(ui, Some(icon), &short(&d.info.name), false);
                },
            );
        }
        if !any {
            ui.small("Tous placés");
        }
        ui.add_space(6.0);
        title(ui, "Caméras");
        let placed = self.plan.placed_cameras();
        let mut any = false;
        for c in model.cameras.iter().filter(|c| !placed.contains(&c.id)) {
            any = true;
            ui.dnd_drag_source(
                egui::Id::unique(("plan_cam", c.id)),
                Payload::Camera(c.id),
                |ui| {
                    let down = camera::CameraState::of(Some(c)) == camera::CameraState::Unreachable;
                    row(ui, None, &short(&c.name), down);
                },
            );
        }
        if !any {
            ui.small(if model.cameras.is_empty() {
                "Aucune caméra : ajoutez-en dans Ostal Server."
            } else {
                "Toutes placées"
            });
        }
        ui.add_space(6.0);
        title(ui, "Décor");
        // Quatre par rangée : un objet glissé ne dit pas sa largeur avant d'être posé, une
        // rangée « à la ligne » ne s'en apercevrait pas.
        for row in Symbol::ALL.chunks(4) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for &s in row {
                    ui.dnd_drag_source(
                        egui::Id::unique(("plan_decor", s.label())),
                        Payload::Decor(s),
                        |ui| {
                            let (rect, response) =
                                ui.allocate_exact_size(Vec2::new(40.0, 30.0), Sense::hover());
                            ui.painter().rect_filled(rect, 5.0, p.surface_alt);
                            ui.painter().rect_stroke(
                                rect,
                                5.0,
                                Stroke::new(1.0, p.line),
                                StrokeKind::Inside,
                            );
                            tile_icons::paint(
                                ui.painter(),
                                rect.center(),
                                18.0,
                                tile_icons::of_symbol(s),
                                &p,
                                1.0,
                            );
                            response.on_hover_text(s.label());
                        },
                    );
                }
            });
        }
    }

    /// Pose l'objet glissé depuis la colonne.
    fn drop_at(&mut self, ui: &egui::Ui, resp: &egui::Response) {
        let Some(payload) = resp.dnd_release_payload::<Payload>() else {
            return;
        };
        let Some(p) = ui.input(|i| i.pointer.interact_pos()) else {
            return;
        };
        let w = self.editor.to_world(resp.rect, p);
        let id = self.plan.next_id();
        let kind = match *payload {
            Payload::Device(node_id) => ItemKind::Device {
                node_id,
                symbol: None,
                opening: None,
            },
            Payload::Decor(symbol) => ItemKind::Decor {
                symbol,
                label: String::new(),
            },
            Payload::Camera(camera_id) => ItemKind::camera(camera_id),
        };
        // Une caméra n'a qu'un objet sur le plan : déjà placée, on ignore le dépôt.
        let twice = matches!(kind, ItemKind::Camera { camera_id, .. }
            if self.plan.placed_cameras().contains(&camera_id));
        if !twice {
            self.plan.floors[self.editor.floor].items.push(Item {
                id,
                kind,
                x: snap(w.x, ITEM_SNAP),
                y: snap(w.y, ITEM_SNAP),
                rotation: 0.0,
            });
            self.selection = Some(Selection::Item(id));
        }
    }

    fn editor_canvas(&mut self, ui: &mut egui::Ui, model: &Model, action: &mut EditorAction) {
        let size = ui.available_size().max(Vec2::splat(120.0));
        let (resp, painter) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = resp.rect;
        self.editor.prepare(ui, &self.plan, &resp, MARGIN, 0.0);
        self.drop_at(ui, &resp);
        if resp.drag_started() {
            self.start_drag(ui, &resp);
        }
        if resp.dragged() {
            if let Some(p) = resp.interact_pointer_pos() {
                self.apply_drag(ui, &resp, p);
            }
        }
        if resp.drag_stopped() {
            self.editor.drag = None;
        }

        let under = |view: &PlanView, p: egui::Pos2| {
            view.editor
                .item_at(&view.plan, rect, p)
                .map(Selection::Item)
                .or_else(|| {
                    view.editor
                        .room_at(&view.plan, rect, p)
                        .map(Selection::Room)
                })
        };
        if resp.clicked() || resp.secondary_clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                self.selection = under(self, p);
                if resp.secondary_clicked() {
                    self.context = self.selection;
                }
            }
            // Le champ qui avait le focus le rend : ⌫ revient à la sélection.
            ui.ctx().memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        if resp.double_clicked()
            && resp
                .interact_pointer_pos()
                .is_some_and(|p| self.editor.item_at(&self.plan, rect, p).is_none())
        {
            self.editor.fit_pending = true;
            ui.ctx().request_repaint();
        }
        if let Some(target) = self.context {
            let floor = &self.plan.floors[self.editor.floor];
            // Une caméra ne se renomme pas ici : son nom vient d'Ostal Server.
            let (rename, node) = match target {
                Selection::Room(_) => (true, None),
                Selection::Item(id) => match floor.items.iter().find(|i| i.id == id) {
                    Some(Item {
                        kind: ItemKind::Device { node_id, .. },
                        ..
                    }) => (model.devices.contains_key(node_id), Some(*node_id)),
                    Some(Item {
                        kind: ItemKind::Decor { .. },
                        ..
                    }) => (true, None),
                    _ => (false, None),
                },
            };
            let mut remove = false;
            resp.context_menu(|ui| {
                ui.set_min_width(160.0);
                if rename && ui.button("Renommer…").clicked() {
                    match node {
                        Some(node) => *action = EditorAction::Rename(node),
                        None => self.focus_name = true,
                    }
                    ui.close();
                }
                if ui.button("Supprimer").clicked() {
                    remove = true;
                    ui.close();
                }
            });
            if remove {
                self.selection = Some(target);
                self.delete_selection();
                self.context = None;
            }
        }

        self.editor.paint(
            ui,
            &painter,
            &resp,
            &Scene {
                plan: &self.plan,
                devices: &model.devices,
                cameras: &model.cameras,
                expect: None,
                edit: true,
                selection: self.selection,
                open_device: None,
            },
        );
        // Cadre accentué pendant un glisser-déposer depuis la colonne.
        if resp.dnd_hover_payload::<Payload>().is_some() {
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(3.0, ui.visuals().selection.stroke.color),
                StrokeKind::Inside,
            );
        }
    }

    /// Ce que l'on attrape : poignée d'une caméra, objet, coin d'une pièce, pièce, ou le vide.
    fn start_drag(&mut self, ui: &egui::Ui, resp: &egui::Response) {
        let rect = resp.rect;
        self.editor.drag = Some(Drag::Pan);
        let Some(o) = ui
            .input(|i| i.pointer.press_origin())
            .or(resp.interact_pointer_pos())
        else {
            return;
        };
        let w = self.editor.to_world(rect, o);
        let floor = &self.plan.floors[self.editor.floor];
        let camera_handle = self
            .editor
            .selected_camera(&self.plan, self.selection, rect)
            .and_then(|(id, c, rot, range_px)| {
                if camera::rotate_handle(c, rot).distance(o) <= camera::HANDLE_RADIUS + 4.0 {
                    Some(Drag::RotateCamera { id })
                } else {
                    camera::range_handle(c, rot, range_px)
                        .filter(|h| h.distance(o) <= camera::HANDLE_RADIUS + 4.0)
                        .map(|_| Drag::CameraRange { id })
                }
            });
        if let Some(handle) = camera_handle {
            self.editor.drag = Some(handle);
        } else if let Some(id) = self.editor.item_at(&self.plan, rect, o) {
            let Some(item) = floor.items.iter().find(|i| i.id == id) else {
                return;
            };
            self.editor.drag = Some(Drag::MoveItem {
                id,
                grab: Vec2::new(item.x, item.y) - w,
            });
            self.selection = Some(Selection::Item(id));
        } else if let Some(id) = self.editor.handle_at(&self.plan, rect, o) {
            self.editor.drag = Some(Drag::ResizeRoom { id });
            self.selection = Some(Selection::Room(id));
        } else if let Some(id) = self.editor.room_at(&self.plan, rect, o) {
            let Some(room) = floor.rooms.iter().find(|r| r.id == id) else {
                return;
            };
            let carried = floor
                .items
                .iter()
                .filter(|i| floor.room_at(i.x, i.y).map(|r| r.id) == Some(id))
                .map(|i| (i.id, Vec2::new(i.x - room.x, i.y - room.y)))
                .collect();
            self.editor.drag = Some(Drag::MoveRoom {
                id,
                grab: Vec2::new(room.x, room.y) - w,
                carried,
            });
            self.selection = Some(Selection::Room(id));
        }
    }

    fn apply_drag(&mut self, ui: &egui::Ui, resp: &egui::Response, p: egui::Pos2) {
        if matches!(self.editor.drag, Some(Drag::Pan)) {
            self.editor.pan(resp.drag_delta());
            return;
        }
        let w = self.editor.to_world(resp.rect, p);
        let f = &mut self.plan.floors[self.editor.floor];
        match &self.editor.drag {
            Some(Drag::MoveItem { id, grab }) => {
                if let Some(item) = f.items.iter_mut().find(|i| i.id == *id) {
                    item.x = snap(w.x + grab.x, ITEM_SNAP);
                    item.y = snap(w.y + grab.y, ITEM_SNAP);
                }
            }
            Some(Drag::RotateCamera { id }) => {
                let free = ui.input(|i| i.modifiers.shift);
                if let Some(item) = f.items.iter_mut().find(|i| i.id == *id) {
                    if let Some(r) = camera::rotation_from_pointer(w.x - item.x, w.y - item.y, free)
                    {
                        item.rotation = r;
                    }
                }
            }
            Some(Drag::CameraRange { id }) => {
                if let Some(item) = f.items.iter_mut().find(|i| i.id == *id) {
                    let new = camera::range_from_pointer(w.x - item.x, w.y - item.y);
                    if let ItemKind::Camera { range, .. } = &mut item.kind {
                        *range = new;
                    }
                }
            }
            Some(Drag::MoveRoom { id, grab, carried }) => {
                if let Some(room) = f.rooms.iter_mut().find(|r| r.id == *id) {
                    room.x = snap(w.x + grab.x, ROOM_SNAP);
                    room.y = snap(w.y + grab.y, ROOM_SNAP);
                    let (rx, ry) = (room.x, room.y);
                    for (item_id, off) in carried {
                        if let Some(item) = f.items.iter_mut().find(|i| i.id == *item_id) {
                            item.x = rx + off.x;
                            item.y = ry + off.y;
                        }
                    }
                }
            }
            Some(Drag::ResizeRoom { id }) => {
                if let Some(room) = f.rooms.iter_mut().find(|r| r.id == *id) {
                    room.w = snap(w.x - room.x, ROOM_SNAP).max(MIN_ROOM_SIZE);
                    room.h = snap(w.y - room.y, ROOM_SNAP).max(MIN_ROOM_SIZE);
                }
            }
            Some(Drag::Pan) | None => {}
        }
    }
}

/// Une petite caméra : le boîtier et son objectif.
fn paint_camera(painter: &egui::Painter, at: egui::Pos2, color: egui::Color32) {
    let stroke = Stroke::new(1.2, color);
    let body = egui::Rect::from_min_size(at + Vec2::new(-7.0, -4.5), Vec2::new(9.5, 9.0));
    painter.rect_stroke(body, 2.0, stroke, StrokeKind::Inside);
    painter.add(egui::Shape::closed_line(
        vec![
            at + Vec2::new(3.5, -1.5),
            at + Vec2::new(7.0, -4.0),
            at + Vec2::new(7.0, 4.0),
            at + Vec2::new(3.5, 1.5),
        ],
        stroke,
    ));
}
