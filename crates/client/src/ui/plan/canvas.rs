//! Un canevas du plan : étage montré, zoom, place, et le dessin. La vue « Plan » et la fenêtre
//! « Modifier le plan » ont chacune le leur, sur le même document.

use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Response, Shape, Stroke, StrokeKind, Vec2,
};
use protocol::home::{HomePlan, Item, ItemKind, Room};
use protocol::wire::{CameraView, WireStatus};

use super::super::devices::{self, Expect};
use super::super::theme::{self, Palette};
use super::super::tile_icons::{self, IconKind};
use super::{
    camera, camera_look, look, opening, room_openings, room_temperatures, shutter_text, Device,
    Look, Selection,
};

pub(super) const ITEM_RADIUS: f32 = 15.0;
pub(super) const HANDLE_SIZE: f32 = 10.0;
const MIN_SCALE: f32 = 10.0;
const MAX_SCALE: f32 = 250.0;

pub(super) enum Drag {
    Pan,
    /// `grab` : décalage pointeur → coin de la pièce ; `carried` : objets posés dans la pièce
    /// (décalage par rapport au coin), déplacés avec elle.
    MoveRoom {
        id: u64,
        grab: Vec2,
        carried: Vec<(u64, Vec2)>,
    },
    ResizeRoom {
        id: u64,
    },
    MoveItem {
        id: u64,
        grab: Vec2,
    },
    /// Poignée de rotation d'une caméra.
    RotateCamera {
        id: u64,
    },
    /// Poignée de portée d'une caméra.
    CameraRange {
        id: u64,
    },
}

/// Ce que l'on dessine, en plus du plan.
pub(super) struct Scene<'a> {
    pub plan: &'a HomePlan,
    pub devices: &'a BTreeMap<u64, Device>,
    pub cameras: &'a [CameraView],
    /// Les commandes qui viennent de partir : l'état demandé est montré tout de suite.
    pub expect: Option<&'a HashMap<u64, Expect>>,
    /// La fenêtre de modification : grille, poignées, noms.
    pub edit: bool,
    pub selection: Option<Selection>,
    /// L'appareil dont la fiche est ouverte.
    pub open_device: Option<u64>,
}

pub struct Canvas {
    pub(super) floor: usize,
    /// Pixels par mètre.
    pub(super) scale: f32,
    /// Coordonnée (m) affichée au coin haut-gauche du canevas.
    pub(super) offset: Vec2,
    pub(super) fit_pending: bool,
    /// Taille du canevas à la dernière image : un changement recadre le plan.
    size: Vec2,
    pub(super) drag: Option<Drag>,
}

/// Le canevas a changé de largeur (fiche ouverte, fenêtre redimensionnée) : le plan se recadre.
pub(super) fn width_changed(before: f32, now: f32) -> bool {
    (now - before).abs() > 1.0
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            floor: 0,
            scale: 50.0,
            offset: Vec2::new(-1.0, -1.0),
            fit_pending: true,
            size: Vec2::ZERO,
            drag: None,
        }
    }

    pub(super) fn show_floor(&mut self, floor: usize) {
        if floor != self.floor {
            self.floor = floor;
            self.drag = None;
            self.fit_pending = true;
        }
    }

    /// Recadre au besoin (autour du contenu, `margin` mètres ; `bottom` pixels réservés en bas),
    /// puis applique le zoom de la molette et du pincement autour du pointeur.
    pub(super) fn prepare(
        &mut self,
        ui: &egui::Ui,
        plan: &HomePlan,
        resp: &Response,
        margin: f32,
        bottom: f32,
    ) {
        let rect = resp.rect;
        if width_changed(self.size.x, rect.width()) || width_changed(self.size.y, rect.height()) {
            self.size = rect.size();
            self.fit_pending = true;
        }
        if self.fit_pending {
            let mut inside = rect;
            inside.max.y -= bottom;
            self.fit(plan, inside, margin);
            self.fit_pending = false;
        }
        if let Some(hover) = resp.hover_pos() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
            let factor = pinch * (scroll * 0.002).exp();
            if (factor - 1.0).abs() > 1e-4 {
                let world = self.to_world(rect, hover);
                self.scale = (self.scale * factor).clamp(MIN_SCALE, MAX_SCALE);
                self.offset = world - (hover - rect.min) / self.scale;
            }
        }
    }

    /// Glisser dans le vide : déplacer la vue.
    pub(super) fn pan(&mut self, delta: Vec2) {
        self.offset -= delta / self.scale;
    }

    fn fit(&mut self, plan: &HomePlan, rect: Rect, margin: f32) {
        let Some(f) = plan.floors.get(self.floor) else {
            return;
        };
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        for r in &f.rooms {
            min = min.min(Vec2::new(r.x, r.y));
            max = max.max(Vec2::new(r.x + r.w, r.y + r.h));
        }
        for i in &f.items {
            min = min.min(Vec2::new(i.x, i.y));
            max = max.max(Vec2::new(i.x, i.y));
        }
        if !min.x.is_finite() {
            min = Vec2::ZERO;
            max = Vec2::new(10.0, 8.0);
        }
        let margin = Vec2::splat(margin);
        let world = (max - min) + margin * 2.0;
        let scale = (rect.width() / world.x).min(rect.height() / world.y);
        self.scale = scale.clamp(MIN_SCALE, MAX_SCALE);
        // Centre le contenu dans le canevas.
        let visible = rect.size() / self.scale;
        self.offset = min - margin - (visible - world) / 2.0;
    }

    pub(super) fn to_world(&self, rect: Rect, p: Pos2) -> Vec2 {
        (p - rect.min) / self.scale + self.offset
    }

    pub(super) fn to_screen(&self, rect: Rect, x: f32, y: f32) -> Pos2 {
        rect.min + (Vec2::new(x, y) - self.offset) * self.scale
    }

    pub(super) fn item_at(&self, plan: &HomePlan, rect: Rect, p: Pos2) -> Option<u64> {
        let f = plan.floors.get(self.floor)?;
        f.items
            .iter()
            .rev()
            .find(|i| self.to_screen(rect, i.x, i.y).distance(p) <= ITEM_RADIUS + 3.0)
            .map(|i| i.id)
    }

    /// La poignée de redimensionnement d'une pièce (coin bas-droit).
    pub(super) fn handle_at(&self, plan: &HomePlan, rect: Rect, p: Pos2) -> Option<u64> {
        let f = plan.floors.get(self.floor)?;
        f.rooms
            .iter()
            .rev()
            .find(|r| self.to_screen(rect, r.x + r.w, r.y + r.h).distance(p) <= HANDLE_SIZE)
            .map(|r| r.id)
    }

    pub(super) fn room_at(&self, plan: &HomePlan, rect: Rect, p: Pos2) -> Option<u64> {
        let w = self.to_world(rect, p);
        plan.floors.get(self.floor)?.room_at(w.x, w.y).map(|r| r.id)
    }

    /// Caméra sélectionnée : `(id, centre écran, rotation, portée en px)`.
    pub(super) fn selected_camera(
        &self,
        plan: &HomePlan,
        selection: Option<Selection>,
        rect: Rect,
    ) -> Option<(u64, Pos2, f32, f32)> {
        let Some(Selection::Item(id)) = selection else {
            return None;
        };
        let item = plan
            .floors
            .get(self.floor)?
            .items
            .iter()
            .find(|i| i.id == id)?;
        let ItemKind::Camera { range, .. } = item.kind else {
            return None;
        };
        Some((
            id,
            self.to_screen(rect, item.x, item.y),
            item.rotation,
            range * self.scale,
        ))
    }

    pub(super) fn paint(&self, ui: &egui::Ui, painter: &Painter, resp: &Response, scene: &Scene) {
        let rect = resp.rect;
        let visuals = ui.visuals();
        let pal = theme::palette(ui);
        painter.rect_filled(rect, 0.0, pal.bg);
        let painter = painter.with_clip_rect(rect);
        let hover = resp.hover_pos();
        if scene.edit {
            self.paint_grid(&painter, rect, pal);
        }
        let Some(floor) = scene.plan.floors.get(self.floor) else {
            return;
        };

        // Pièces, teintées selon la température moyenne de leurs capteurs.
        let averages = room_temperatures(scene.plan, scene.devices);
        for room in &floor.rooms {
            let average = averages.get(&(floor.id, room.id)).copied();
            let selected = scene.selection == Some(Selection::Room(room.id));
            self.paint_room(ui, &painter, rect, room, average, selected, scene.edit);
            if let Some(open) = room_openings(room, &floor.items, scene.devices) {
                let top = if average.is_some() { 54.0 } else { 28.0 };
                let at = self.to_screen(rect, room.x, room.y) + Vec2::new(10.0, top);
                let galley = painter.layout_no_wrap(open, FontId::proportional(11.0), pal.on_warn);
                let pill = Rect::from_min_size(at, galley.size() + Vec2::new(12.0, 4.0));
                painter.rect_filled(pill, 8.0, pal.warn);
                painter.galley(pill.min + Vec2::new(6.0, 2.0), galley, pal.on_warn);
            }
        }

        // Champs filmés des caméras, sous les objets : au survol, à la sélection ou en
        // modification.
        for item in &floor.items {
            let ItemKind::Camera {
                camera_id,
                fov,
                range,
                shape,
            } = &item.kind
            else {
                continue;
            };
            let selected = scene.selection == Some(Selection::Item(item.id));
            let c = self.to_screen(rect, item.x, item.y);
            let hovered = hover.is_some_and(|h| h.distance(c) <= ITEM_RADIUS + 3.0);
            if !(scene.edit || selected || hovered) {
                continue;
            }
            let state = camera::CameraState::of(scene.cameras.iter().find(|c| c.id == *camera_id));
            let field = camera::Field {
                rotation: item.rotation,
                fov: *fov,
                range_px: range * self.scale,
                shape: *shape,
            };
            camera::paint_fov(&painter, c, field, state, selected, pal);
        }

        let mut hovered: Option<(&Item, Look)> = None;
        for item in &floor.items {
            let c = self.to_screen(rect, item.x, item.y);
            let lk = self.paint_item(ui, &painter, c, item, floor.id, scene, &averages);
            if hover.is_some_and(|h| h.distance(c) <= ITEM_RADIUS + 3.0) {
                hovered = Some((item, lk));
            }
        }

        if scene.edit {
            if let Some((_, c, rot, range_px)) =
                self.selected_camera(scene.plan, scene.selection, rect)
            {
                camera::paint_handles(
                    &painter,
                    c,
                    rot,
                    range_px,
                    visuals.selection.stroke.color,
                    pal,
                );
            }
        }

        // Survol en consultation : le nom et la valeur.
        if let (false, Some((item, lk)), Some(h)) = (scene.edit, hovered, hover) {
            let mut text = lk.name.clone();
            if let Some(v) = &lk.value {
                text.push_str(&format!("\n{v}"));
            }
            if let ItemKind::Camera { camera_id, .. } = &item.kind {
                text = camera::tooltip(scene.cameras.iter().find(|c| c.id == *camera_id));
            }
            let galley = painter.layout_no_wrap(text, FontId::proportional(12.0), pal.text);
            let size = galley.size() + Vec2::splat(12.0);
            let mut at = h + Vec2::splat(14.0);
            // La bulle reste dans le canevas.
            at.x = at.x.min(rect.right() - size.x).max(rect.left());
            at.y = at.y.min(rect.bottom() - size.y).max(rect.top());
            let bubble = Rect::from_min_size(at, size);
            painter.rect_filled(bubble, 4.0, visuals.window_fill);
            painter.rect_stroke(bubble, 4.0, visuals.window_stroke, StrokeKind::Inside);
            painter.galley(bubble.min + Vec2::splat(6.0), galley, pal.text);
        }
    }

    /// Grille d'un mètre.
    fn paint_grid(&self, painter: &Painter, rect: Rect, pal: &Palette) {
        let stroke = Stroke::new(1.0, pal.line.gamma_multiply(0.6));
        let tl = self.to_world(rect, rect.min);
        let br = self.to_world(rect, rect.max);
        let mut x = tl.x.floor();
        while x <= br.x {
            let sx = self.to_screen(rect, x, 0.0).x;
            painter.line_segment(
                [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                stroke,
            );
            x += 1.0;
        }
        let mut y = tl.y.floor();
        while y <= br.y {
            let sy = self.to_screen(rect, 0.0, y).y;
            painter.line_segment(
                [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                stroke,
            );
            y += 1.0;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_room(
        &self,
        ui: &egui::Ui,
        painter: &Painter,
        rect: Rect,
        room: &Room,
        average: Option<f64>,
        selected: bool,
        edit: bool,
    ) {
        let pal = theme::palette(ui);
        let selection = ui.visuals().selection;
        let r = Rect::from_min_max(
            self.to_screen(rect, room.x, room.y),
            self.to_screen(rect, room.x + room.w, room.y + room.h),
        );
        painter.rect_filled(r, 2.0, pal.surface);
        painter.rect_filled(r, 2.0, theme::temperature_fill(pal, average));
        if selected {
            painter.rect_filled(r, 2.0, selection.bg_fill.linear_multiply(0.35));
        }
        let wall = pal.text_secondary;
        painter.rect_stroke(r, 2.0, Stroke::new(3.0, wall), StrokeKind::Inside);
        let inside = painter.with_clip_rect(r.intersect(painter.clip_rect()));
        inside.text(
            r.min + Vec2::new(10.0, 8.0),
            Align2::LEFT_TOP,
            &room.name,
            FontId::proportional(13.0),
            pal.text,
        );
        if let (Some(t), false) = (average, edit) {
            inside.text(
                r.min + Vec2::new(10.0, 26.0),
                Align2::LEFT_TOP,
                format!("{t:.1} °C").replace('.', ","),
                FontId::proportional(theme::tokens().font.size.heading + 2.0),
                pal.text,
            );
        }
        if edit {
            let h = Rect::from_center_size(r.max, Vec2::splat(HANDLE_SIZE));
            let color = if selected {
                selection.stroke.color
            } else {
                pal.text
            };
            painter.rect_filled(h, 1.0, color);
        }
    }

    /// Un objet : son disque, et ce qui s'écrit dessous (la valeur en consultation, le nom en
    /// modification ; les deux quand il y a quelque chose à regarder).
    #[allow(clippy::too_many_arguments)]
    fn paint_item(
        &self,
        ui: &egui::Ui,
        painter: &Painter,
        c: Pos2,
        item: &Item,
        floor_id: u64,
        scene: &Scene,
        averages: &HashMap<(u64, u64), f64>,
    ) -> Look {
        let pal = theme::palette(ui);
        let selection = ui.visuals().selection.stroke.color;
        let is_camera = matches!(item.kind, ItemKind::Camera { .. });
        let mut lk = if is_camera {
            camera_look(item, scene.cameras, pal)
        } else {
            look(item, scene.devices, pal)
        };
        let device = match item.kind {
            ItemKind::Device { node_id, .. } => Some((node_id, scene.devices.get(&node_id))),
            _ => None,
        };
        let unknown = matches!(device, Some((_, None)));
        let unreachable = match device {
            Some((_, Some(d))) => matches!(d.status, WireStatus::Unreachable { .. }),
            _ => is_camera && lk.fill == pal.error,
        };
        if let Some(shutter) = shutter_text(scene.plan, scene.devices, item.id) {
            lk.value = Some(match lk.value.take() {
                Some(v) => format!("{v} · {}", shutter.to_lowercase()),
                None => shutter,
            });
        }
        let radius = if lk.discreet {
            ITEM_RADIUS * 0.85
        } else {
            ITEM_RADIUS
        };
        let decor = matches!(item.kind, ItemKind::Decor { .. });
        let opened = device.is_some_and(|(id, _)| scene.open_device == Some(id));
        let selected = scene.selection == Some(Selection::Item(item.id)) || opened;
        let ring = if selected {
            Stroke::new(3.0, selection)
        } else if unreachable && !is_camera {
            Stroke::new(1.5, pal.warn)
        } else {
            Stroke::new(
                1.0,
                if decor {
                    pal.control_line
                } else {
                    pal.text_secondary
                },
            )
        };
        if let ItemKind::Camera { camera_id, .. } = &item.kind {
            let state = camera::CameraState::of(scene.cameras.iter().find(|c| c.id == *camera_id));
            camera::paint_icon(painter, c, radius, item.rotation, state, ring, pal);
        } else if unknown {
            let circle: Vec<Pos2> = (0..=32)
                .map(|i| c + Vec2::angled(i as f32 / 32.0 * std::f32::consts::TAU) * radius)
                .collect();
            painter.extend(Shape::dashed_line(&circle, ring, 3.0, 3.0));
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "?",
                FontId::proportional(13.0),
                pal.text_secondary,
            );
        } else if let Some(icon) = lk.opening {
            painter.circle_filled(c, radius, icon.disc(pal));
            painter.circle_stroke(c, radius, ring);
            opening::paint(painter, c, radius, icon);
        } else {
            let icon = match (&item.kind, device) {
                (_, Some((id, Some(d)))) => {
                    let pending = scene
                        .expect
                        .and_then(|e| e.get(&id))
                        .filter(|e| e.pending(d, Instant::now()));
                    let on = pending.and_then(|e| e.on).or_else(|| d.on_off());
                    // Un ancien pictogramme propre au plan reste montré.
                    match lk.symbol {
                        Some(own) if lk.symbol != super::icon_of(d) => tile_icons::of_symbol(own),
                        _ => devices::icon_of(d, on.filter(|_| !devices::is_stale(d))),
                    }
                }
                _ => lk.symbol.map_or(IconKind::Generic, tile_icons::of_symbol),
            };
            paint_disc(painter, c, radius, icon, ring, unreachable, pal);
        }
        if lk.battery_low {
            painter.circle_filled(c + Vec2::new(radius * 0.75, -radius * 0.75), 5.0, pal.warn);
        }

        let anomaly = unreachable || unknown;
        let mut lines: Vec<(String, Color32)> = Vec::new();
        if scene.edit || anomaly {
            // En modification, un appareil inconnu ou muet se reconnaît à son nom.
            if !lk.discreet || scene.edit || anomaly {
                let color = if unknown {
                    pal.text_secondary
                } else {
                    pal.text
                };
                lines.push((lk.name.clone(), color));
            }
        } else if decor && !matches!(&item.kind, ItemKind::Decor { label, .. } if label.is_empty())
        {
            lines.push((lk.name.clone(), pal.text_secondary));
        }
        if !scene.edit {
            if let Some(v) = value_under(&lk, device, floor_id, item, scene, averages) {
                let color = if lk.value_color == pal.text_secondary {
                    pal.text
                } else {
                    lk.value_color
                };
                lines.push((v, color));
            }
        }
        let mut y = c.y + radius + 3.0;
        for (text, color) in lines {
            let galley = painter.layout_no_wrap(text, FontId::proportional(11.0), color);
            let r = Align2::CENTER_TOP.anchor_size(Pos2::new(c.x, y), galley.size());
            painter.rect_filled(
                r.expand2(Vec2::new(3.0, 0.0)),
                3.0,
                pal.bg.gamma_multiply(0.55),
            );
            painter.galley(r.min, galley, color);
            y = r.bottom();
        }
        lk
    }
}

/// La valeur écrite sous un objet en consultation. L'icône dit déjà qu'une lumière est allumée ;
/// la température d'un thermomètre seul dans sa pièce est déjà écrite en grand : il ne reste que
/// l'humidité.
fn value_under(
    lk: &Look,
    device: Option<(u64, Option<&Device>)>,
    floor_id: u64,
    item: &Item,
    scene: &Scene,
    averages: &HashMap<(u64, u64), f64>,
) -> Option<String> {
    let value = lk.value.clone()?;
    if value == "Allumée" || value == "Éteinte" {
        return None;
    }
    let Some((_, Some(d))) = device else {
        return Some(value);
    };
    let Some(t) = d.temperature().filter(|_| !devices::is_stale(d)) else {
        return Some(value);
    };
    let room = scene
        .plan
        .floors
        .iter()
        .find(|f| f.id == floor_id)
        .and_then(|f| f.room_at(item.x, item.y))
        .map(|r| r.id);
    let said = room
        .and_then(|r| averages.get(&(floor_id, r)))
        .is_some_and(|a| (a - t.value).abs() < 0.05);
    if said {
        d.humidity().map(|h| format!("{:.0} %", h.value))
    } else {
        Some(value)
    }
}

/// Le disque d'un objet et son icône : lueur pour une lampe allumée, accent pour une prise.
fn paint_disc(
    painter: &Painter,
    c: Pos2,
    radius: f32,
    icon: IconKind,
    ring: Stroke,
    unreachable: bool,
    pal: &Palette,
) {
    let mut ink = *pal;
    let fill = match icon {
        IconKind::LightOn => {
            ink.lueur = pal.on_lueur;
            ink.text_secondary = pal.on_lueur;
            pal.lueur
        }
        IconKind::Plug { on: true } => {
            ink.accent_text = pal.on_accent;
            ink.text_secondary = pal.on_accent;
            pal.accent
        }
        _ => {
            ink.text_secondary = if unreachable { pal.warn } else { pal.text };
            pal.surface
        }
    };
    painter.circle_filled(c, radius, fill);
    painter.circle_stroke(c, radius, ring);
    tile_icons::paint(painter, c, radius * 1.35, icon, &ink, 1.0);
}

/// Les étages en segments (deux au moins, ou la fenêtre de modification). Rend les réponses,
/// dans l'ordre des étages.
pub(super) fn floor_segments(ui: &mut egui::Ui, plan: &HomePlan, current: usize) -> Vec<Response> {
    let pal = *theme::palette(ui);
    egui::Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.control_line))
        .corner_radius(7)
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 1.0;
                plan.floors
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let selected = i == current;
                        let button = egui::Button::new(
                            egui::RichText::new(&f.name).size(12.0).color(if selected {
                                pal.text
                            } else {
                                pal.text_secondary
                            }),
                        )
                        .fill(if selected {
                            pal.surface_alt
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .corner_radius(5)
                        .min_size(Vec2::new(0.0, 22.0));
                        let response = ui.add(button);
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(egui::Role::Tab, true, selected, &f.name)
                        });
                        response
                    })
                    .collect()
            })
            .inner
        })
        .inner
}
