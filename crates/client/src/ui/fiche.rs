//! La fiche d'un appareil : son état, sa commande, sa courbe s'il en a une et ses derniers
//! changements. Elle remplace la page (la barre dit « ‹ Appareils » ou « ‹ Plan ») et se met à
//! droite, sur 300 px, à partir de 900 px de large ; la fenêtre ne s'élargit jamais seule.
//! Aucun geste rare à l'écran : ils sont dans « ⋯ », au clic droit et dans le menu « Appareil ».
//!
//! « Quoi écrire » (`headline`, `subline`, `changes`) est pur et testé.

use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke};
use egui_plot::{HoverPosition, Line, Plot, PlotPoints};
use ostal_client::series::{compute_stats, DeviceSeries, Sample, Series, TimeWindow};
use protocol::events::{now_unix, CoverMotion};
use protocol::format::format_energy;
use protocol::wire::Metric;

use super::*;

/// Au-delà, on dit de quand date la mesure.
const OLD_MEASURE_S: f64 = 600.0;
/// Hauteur d'une courbe.
const CHART_H: f32 = 130.0;
/// Derniers changements montrés.
const CHANGES: usize = 4;

pub(super) fn local_time(t: f64, with_seconds: bool) -> String {
    chrono::DateTime::from_timestamp(t as i64, 0)
        .map(|d| {
            let fmt = if with_seconds { "%H:%M:%S" } else { "%H:%M" };
            d.with_timezone(&chrono::Local).format(fmt).to_string()
        })
        .unwrap_or_default()
}

/// « 17:42 » aujourd'hui, « 28/11 17:42 » sinon.
fn when(t: f64, now: f64) -> String {
    let local = |t: f64| {
        chrono::DateTime::from_timestamp(t as i64, 0).map(|d| d.with_timezone(&chrono::Local))
    };
    match (local(t), local(now)) {
        (Some(at), Some(now)) if at.date_naive() != now.date_naive() => {
            at.format("%d/%m %H:%M").to_string()
        }
        _ => local_time(t, false),
    }
}

/// L'état en grand. `on` : l'état attendu ou connu d'un marche/arrêt. `None` : rien à dire en
/// grand (un pont, un appareil sans mesure).
pub(super) fn headline(d: &Device, on: Option<bool>) -> Option<String> {
    let caps = d.info.caps;
    let text = if caps.cover {
        let position = d.position().map(|s| s.value);
        if devices::is_assumed_cover(d) {
            match position {
                Some(p) if p > 0.0 => "Ouvert".into(),
                Some(_) => "Fermé".into(),
                None => "État inconnu".into(),
            }
        } else if !caps.cover_position {
            "Volet".into()
        } else {
            match position {
                Some(p) if p <= 0.0 => "Fermé".into(),
                Some(p) if p >= 100.0 => "Ouvert".into(),
                Some(p) => format!("Ouvert à {p:.0} %"),
                None => "Position inconnue".into(),
            }
        }
    } else if caps.temperature {
        d.temperature()
            .map_or_else(|| "— °C".into(), |t| devices::one_decimal(t.value))
    } else if caps.contact {
        d.open().map_or_else(
            || "État inconnu".into(),
            |open| devices::open_label(open).into(),
        )
    } else if caps.on_off {
        match on {
            Some(true) => d
                .power()
                .map_or_else(|| "Allumée".into(), |p| devices::watts(p.value)),
            Some(false) => "Éteinte".into(),
            None => devices::NO_VALUE.into(),
        }
    } else if caps.power {
        d.power()
            .map_or_else(|| "— W".into(), |p| devices::watts(p.value))
    } else if caps.humidity {
        d.humidity()
            .map_or_else(|| "— %".into(), |h| format!("{:.0} %", h.value))
    } else if caps.energy {
        d.energy()
            .map_or_else(|| "— kWh".into(), |e| compteur(e.value))
    } else if plan::icon_of(d) == Some(Symbol::Button) {
        "Bouton".into()
    } else {
        return None;
    };
    Some(text)
}

/// « 12,4 kWh ».
fn compteur(kwh: f64) -> String {
    format!("{kwh:.1} kWh").replace('.', ",")
}

/// La ligne sous l'état : la pièce (absente à côté de la grille, déjà sous le nom), l'humidité,
/// le pont, et seulement l'anormal : dernier état connu, jamais joint, mesure ancienne.
pub(super) fn subline(d: &Device, room: Option<&str>, bridge: Option<&str>, now: f64) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.extend(room.map(str::to_string));
    if d.info.caps.temperature {
        if let Some(h) = d.humidity() {
            parts.push(format!("humidité {:.0} %", h.value));
        }
    }
    parts.extend(bridge.map(|b| format!("Par {b}")));
    let unreachable = matches!(d.status, WireStatus::Unreachable { .. });
    let known = d.last_seen.is_some() || d.temperature().is_some() || d.open().is_some();
    if unreachable && known {
        parts.push("dernier état connu".into());
    } else if matches!(d.status, WireStatus::Connecting) && d.last_seen.is_none() {
        parts.push("Connexion…".into());
    } else if let Some(at) = d
        .temperature()
        .or_else(|| d.power())
        .map(|m| m.at)
        .filter(|at| now - at > OLD_MEASURE_S && !unreachable)
    {
        parts.push(format!("Mesure de {}", when(at, now)));
    }
    parts.join(" · ")
}

/// Les derniers changements d'une porte, le plus récent d'abord : (instant, ouverte).
pub(super) fn changes(series: &DeviceSeries) -> Vec<(f64, bool)> {
    series
        .transitions(Metric::Open)
        .into_iter()
        .rev()
        .take(CHANGES)
        .collect()
}

/// Tracé en escalier : la puissance garde sa valeur jusqu'au rapport suivant, puis
/// jusqu'à maintenant. Aucun point n'est répété : deux points identiques à la suite
/// (valeur inchangée) font dessiner à egui un triangle parasite.
fn step_points<'a>(samples: impl Iterator<Item = &'a Sample>, now: f64) -> Vec<[f64; 2]> {
    let mut points: Vec<[f64; 2]> = Vec::new();
    for s in samples {
        if let Some(&[_, y]) = points.last() {
            if s.value == y {
                continue; // même valeur : le palier continue
            }
            let corner = [s.t, y];
            if points.last() != Some(&corner) {
                points.push(corner);
            }
        }
        points.push([s.t, s.value]);
    }
    if let Some(&[x, y]) = points.last() {
        if now > x {
            points.push([now, y]);
        }
    }
    points
}

/// « ⋯ » : le même menu qu'au clic droit. Rend la commande choisie.
pub(super) fn more_button(ui: &mut egui::Ui, subject: Subject) -> Option<MenuCommand> {
    let p = *theme::palette(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 24.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Plus d'options"));
    if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 6.0, theme::tokens().hover(&p));
    }
    tile_icons::paint_more(ui.painter(), rect, p.text);
    let mut chosen = None;
    egui::Popup::menu(&response)
        .show(|ui| chosen = devices::menu_ui(ui, &devices::context_items(subject)));
    chosen
}

/// Le cadre d'une courbe et d'une liste.
fn card(ui: &egui::Ui) -> egui::Frame {
    theme::card_frame(ui).inner_margin(Margin::same(8))
}

/// Les périodes en un seul contrôle : « 1 h · 24 h · 7 j » (la fiche ajoute « 15 min »).
pub(super) fn periods(
    ui: &mut egui::Ui,
    window: &mut TimeWindow,
    choices: &[TimeWindow],
) -> egui::Response {
    let p = *theme::palette(ui);
    egui::Frame::new()
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for &w in choices {
                    let on = *window == w;
                    let fill = if on {
                        p.surface_alt
                    } else {
                        Color32::TRANSPARENT
                    };
                    let color = if on { p.text } else { p.text_secondary };
                    let button = egui::Button::new(RichText::new(w.label()).color(color))
                        .fill(fill)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(5))
                        .min_size(egui::vec2(46.0, 22.0));
                    if ui.add(button).clicked() {
                        *window = w;
                    }
                }
            });
        })
        .response
}

/// Bornes de l'axe vertical : les entiers autour des mesures (et des valeurs à garder), avec au
/// moins un écart de 2.
fn axis_range(points: &[[f64; 2]], include: &[f64]) -> (f64, f64) {
    let values = points.iter().map(|p| p[1]).chain(include.iter().copied());
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(low, high), v| {
        (low.min(v), high.max(v))
    });
    if low > high {
        return (0.0, 2.0);
    }
    let (low, high) = (low.floor(), high.ceil());
    if high - low < 2.0 {
        (low - 1.0, low + 1.0)
    } else {
        (low, high)
    }
}

/// `parts` intervalles égaux de `from` à `to`.
fn marks(from: f64, to: f64, parts: u32) -> Vec<egui_plot::GridMark> {
    let step_size = (to - from) / f64::from(parts);
    (0..=parts)
        .map(|i| egui_plot::GridMark {
            value: from + f64::from(i) * step_size,
            step_size,
        })
        .collect()
}

/// « 28/11 ».
fn day(t: f64) -> String {
    chrono::DateTime::from_timestamp(t as i64, 0)
        .map(|d| d.with_timezone(&chrono::Local).format("%d/%m").to_string())
        .unwrap_or_default()
}

/// Une courbe de 130 px, ou ce qui l'empêche : lecture en cours, échec.
struct Chart<'a> {
    id: (&'static str, u64),
    name: &'static str,
    points: Vec<[f64; 2]>,
    color: Color32,
    from: f64,
    to: f64,
    /// Bornes gardées dans l'axe vertical.
    include: &'a [f64],
    format: fn(f64) -> String,
}

fn chart(ui: &mut egui::Ui, series: &DeviceSeries, retry: &mut bool, chart: Chart<'_>) {
    let p = *theme::palette(ui);
    card(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let waiting = series.fetched_since.is_none();
        if let (Some(error), true) = (&series.error, waiting) {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), CHART_H),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space(CHART_H / 2.0 - 30.0);
                    ui.label("Historique indisponible")
                        .on_hover_text(error.as_str());
                    *retry |= ui.button("Réessayer").clicked();
                },
            );
            return;
        }
        if waiting && series.loading.is_some() {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), CHART_H),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space(CHART_H / 2.0 - 20.0);
                    ui.spinner();
                    ui.label(RichText::new("Lecture de l'historique…").color(p.text_secondary));
                },
            );
            return;
        }
        let format = chart.format;
        let (from, to) = (chart.from, chart.to);
        let (low, high) = axis_range(&chart.points, chart.include);
        // Au-delà de deux jours, l'axe du temps donne le jour.
        let days = to - from > 2.0 * 86_400.0;
        // À côté de la page (300 px), deux intervalles : quatre ne tiennent pas.
        let parts = if ui.available_width() < 360.0 { 2 } else { 4 };
        let plot = Plot::new(chart.id)
            .height(CHART_H)
            // Peu de repères : trois valeurs, quelques heures.
            .x_grid_spacer(move |_| marks(from, to, parts))
            .y_grid_spacer(move |_| marks(low, high, 2))
            .show_grid([false, true])
            .grid_color(p.line)
            .grid_spacing(1.0..=8.0)
            .allow_drag(false)
            .allow_zoom(false)
            .x_axis_formatter(move |mark, _| {
                if days {
                    day(mark.value)
                } else {
                    local_time(mark.value, false)
                }
            })
            .y_axis_formatter(move |mark, _| format(mark.value))
            .label_formatter(move |pos| {
                let at = match pos {
                    HoverPosition::NearDataPoint { position, .. } => position,
                    HoverPosition::Elsewhere { position } => position,
                };
                Some(format!("{}\n{}", local_time(at.x, true), format(at.y)))
            })
            .include_x(from)
            .include_x(to)
            .include_y(low)
            .include_y(high)
            .allow_scroll(false)
            .show_background(false);
        plot.show(ui, |plot_ui| {
            // `allow_band(false)` : sinon egui_plot remplace les marches verticales (deux points
            // à la même abscisse) par une bande remplie qui déforme le tracé.
            plot_ui.line(
                Line::new(chart.name, PlotPoints::from(chart.points))
                    .color(chart.color)
                    .width(1.5)
                    .allow_band(false),
            );
        });
    });
}

fn note(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    let p = *theme::palette(ui);
    ui.label(
        RichText::new(text.into())
            .size(theme::tokens().font.size.caption + 1.0)
            .color(p.text_secondary),
    )
}

/// Une ligne « à gauche … à droite » d'une liste ; rend la réponse de la ligne.
fn list_row(ui: &mut egui::Ui, left: &str, right: &str, right_color: Color32) -> egui::Response {
    let p = *theme::palette(ui);
    let font = egui::FontId::proportional(theme::tokens().font.size.body);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{left}, {right}"))
    });
    let right = ui
        .painter()
        .layout_no_wrap(right.to_owned(), font.clone(), right_color);
    let mut job = egui::text::LayoutJob::single_section(
        left.to_owned(),
        egui::TextFormat::simple(font, p.text),
    );
    job.wrap.max_width = (rect.width() - right.size().x - 12.0).max(20.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let left = ui.painter().layout_job(job);
    let y = rect.center().y;
    ui.painter().galley(
        egui::pos2(rect.left(), y - left.size().y / 2.0),
        left,
        p.text,
    );
    ui.painter().galley(
        egui::pos2(rect.right() - right.size().x, y - right.size().y / 2.0),
        right,
        right_color,
    );
    response
}

/// Un appareil exposé par le pont dont on montre la fiche.
struct Child {
    id: u64,
    name: String,
    value: String,
    unreachable: bool,
}

/// Ce que la fiche demande à l'application.
#[derive(Default)]
struct Asked {
    close: bool,
    retry: bool,
    reread: bool,
    switch: Option<bool>,
    cover: Option<CoverCommand>,
    open: Option<u64>,
    command: Option<MenuCommand>,
}

impl MatterApp {
    /// Échap ferme la fiche. Il appartient d'abord au menu, à la feuille ou à la fenêtre ouverte
    /// au premier plan.
    pub(super) fn detail_escape(&mut self, ctx: &egui::Context) {
        if self.selected_device().is_none()
            || egui::Popup::is_any_open(ctx)
            || self.sheet_open()
            || self.data_dialog.is_some()
            || self.close_prompt.is_some()
            || !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            return;
        }
        self.close_detail();
    }

    /// La fiche est-elle assez à l'étroit pour remplacer la page plutôt que de se mettre à côté ?
    pub(super) fn detail_is_narrow(ctx: &egui::Context) -> bool {
        ctx.content_rect().width() < theme::tokens().size.detail_narrow
    }

    /// La fiche à droite de la page, à partir de 900 px. Plus étroit, `detail_full` la met à la
    /// place de la page.
    pub(super) fn detail_panel(&mut self, ui: &mut egui::Ui, layout: &devices::Layout) {
        if self.selected_device().is_none() {
            return;
        }
        self.detail_escape(&ui.ctx().clone());
        if self.selected_device().is_none() || Self::detail_is_narrow(ui.ctx()) {
            return;
        }
        let size = theme::tokens().size;
        let fill = theme::palette(ui).bg;
        egui::Panel::right("device_detail")
            .resizable(false)
            .exact_size(size.detail_panel)
            .frame(
                egui::Frame::new()
                    .fill(fill)
                    .inner_margin(Margin::symmetric(14, 12)),
            )
            .show(ui, |ui| {
                // 300 px moins les marges : rien ne doit élargir la fiche.
                ui.set_max_width(size.detail_panel - 28.0);
                self.details(ui, layout, true)
            });
    }

    /// Fenêtre étroite : la fiche prend toute la place. Rend `true` si elle est dessinée.
    pub(super) fn detail_full(&mut self, ui: &mut egui::Ui, layout: &devices::Layout) -> bool {
        if self.selected_device().is_none() || !Self::detail_is_narrow(ui.ctx()) {
            return false;
        }
        self.details(ui, layout, false);
        true
    }

    /// Le contenu de la fiche. `panel` : à côté de la page (elle porte alors son nom, « ⋯ » et
    /// « × » ; sinon la barre les montre).
    fn details(&mut self, ui: &mut egui::Ui, layout: &devices::Layout, panel: bool) {
        let Some(id) = self.selected else {
            return;
        };
        let devices_map = &self.model.devices;
        let Some(device) = devices_map.get(&id) else {
            return;
        };
        let Some(subject) = devices::subject_of(devices_map, id, &self.expect, true) else {
            return;
        };
        let bridge_name = device
            .info
            .bridge
            .and_then(|link| devices_map.get(&link.node_id))
            .map(|b| b.info.name.clone());
        let mut children: Vec<Child> = devices_map
            .values()
            .filter(|d| d.info.bridge.is_some_and(|b| b.node_id == id))
            .map(|d| {
                let unreachable = matches!(d.status, WireStatus::Unreachable { .. });
                Child {
                    id: d.info.node_id,
                    name: d.info.name.clone(),
                    value: if unreachable {
                        "Ne répond plus".into()
                    } else {
                        headline(d, d.on_off()).unwrap_or_default()
                    },
                    unreachable,
                }
            })
            .collect();
        children.sort_by_cached_key(|c| (c.name.to_lowercase(), c.id));
        let room = layout.room_of(id);
        let expect = self.expect.get(&id).copied();
        let mut device = device.clone();
        let export_message = self.export_message.clone();
        let mut window = self.window;
        let empty = DeviceSeries::default();
        let series = self.series.get(&id).unwrap_or(&empty);

        let mut asked = Asked::default();
        let p = *theme::palette(ui);
        let t = theme::tokens();
        let now = now_unix();
        let tile = devices::tile_of(&device, expect.as_ref());
        let caps = device.info.caps;
        let stale = devices::is_stale(&device);

        // Le fond de la fiche répond au clic droit ; posé en premier, les commandes passent devant.
        let background = ui.interact(ui.max_rect(), ui.scope_id().with("fiche"), Sense::CLICK);
        egui::Popup::context_menu(&background)
            .show(|ui| asked.command = devices::menu_ui(ui, &devices::context_items(subject)));

        if panel {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 70.0);
                    ui.add(egui::Label::new(RichText::new(&device.info.name).strong()).truncate());
                    note(ui, room.clone());
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let close = ui
                        .add(egui::Button::new("×").frame(false))
                        .on_hover_text("Fermer la fiche (Échap)");
                    asked.close = close.clicked();
                    if let Some(command) = more_button(ui, subject) {
                        asked.command = Some(command);
                    }
                });
            });
            ui.add_space(t.space.sm);
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                if let WireStatus::Unreachable { retry_in_s, .. } = &device.status {
                    egui::Frame::new()
                        .fill(p.banner_warn)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let since = tile
                                    .since
                                    .as_ref()
                                    .map(|s| format!(" {s}"))
                                    .unwrap_or_default();
                                let mut hover =
                                    sheets::unreachable_text(&device.status).unwrap_or_default();
                                if *retry_in_s > 0 {
                                    hover.push_str(&format!(
                                        "\nNouvel essai dans {retry_in_s} s au plus."
                                    ));
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if !subject.extension {
                                        asked.retry = ui.button("Réessayer").clicked();
                                    }
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        ui.add(
                                            egui::Label::new(format!("Ne répond plus{since}"))
                                                .wrap(),
                                        )
                                        .on_hover_text(hover);
                                    });
                                });
                            });
                        });
                }

                // L'état en grand, et la commande d'une lumière ou d'une prise.
                let on = expect.and_then(|e| e.on).or_else(|| device.on_off());
                let big = if children.is_empty() {
                    headline(&device, on)
                } else {
                    None
                };
                // La fiche d'un pont dit seulement ses appareils.
                let sub = if children.is_empty() {
                    subline(
                        &device,
                        (!panel).then_some(room.as_str()),
                        bridge_name.as_deref(),
                        now,
                    )
                } else {
                    String::new()
                };
                let switch = caps.on_off && !stale && !caps.cover;
                if big.is_some() || switch || tile.low_battery {
                    ui.horizontal(|ui| {
                        if !panel {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::Vec2::splat(40.0), Sense::hover());
                            tile_icons::paint(
                                ui.painter(),
                                rect.center(),
                                36.0,
                                tile.icon,
                                &p,
                                if tile.dim { 0.5 } else { 1.0 },
                            );
                            ui.add_space(6.0);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if switch {
                                let mut state = on.unwrap_or(false);
                                if theme::toggle_switch(ui, &mut state, "Allumée").changed() {
                                    asked.switch = Some(state);
                                }
                            }
                            if tile.low_battery {
                                ui.label(RichText::new("Pile faible").color(p.warn));
                            }
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                if let Some(big) = &big {
                                    let color = if stale {
                                        p.text_secondary
                                    } else if tile.value_warn {
                                        p.warn
                                    } else if tile.lit {
                                        p.lueur_text
                                    } else {
                                        p.text
                                    };
                                    ui.label(RichText::new(big).size(24.0).strong().color(color));
                                }
                                if !sub.is_empty() {
                                    note(ui, sub.clone());
                                }
                            });
                        });
                    });
                } else if !sub.is_empty() {
                    note(ui, sub.clone());
                }
                if let Some((ok, message)) = &export_message {
                    let state = if *ok {
                        theme::StateWord::Ok
                    } else {
                        theme::StateWord::Error
                    };
                    theme::state_word(ui, state, message);
                }

                if caps.cover {
                    cover_controls(ui, &mut device, expect.as_ref(), &mut asked);
                }

                // Les courbes, seulement si l'appareil en a une.
                let curve = devices::has_curve(&device);
                let start = window.start(now);
                if curve {
                    periods(ui, &mut window, &TimeWindow::ALL);
                }
                if caps.temperature {
                    let values = series
                        .get(Metric::Temperature)
                        .map(|s| s.since(start).map(|s| [s.t, s.value]).collect())
                        .unwrap_or_default();
                    chart(
                        ui,
                        series,
                        &mut asked.reread,
                        Chart {
                            id: ("temperature_plot", id),
                            name: "Température (°C)",
                            points: values,
                            color: p.series_temperature,
                            from: start,
                            to: now,
                            include: &[],
                            format: devices::one_decimal,
                        },
                    );
                    let stats = series
                        .get(Metric::Temperature)
                        .and_then(|s| compute_stats(s.since(start)));
                    if let Some(st) = stats {
                        note(
                            ui,
                            format!(
                                "Min {} · Max {}",
                                devices::one_decimal(st.min),
                                devices::one_decimal(st.max)
                            ),
                        )
                        .on_hover_text(format!(
                            "Moyenne {} · {} mesures",
                            devices::one_decimal(st.mean),
                            st.count
                        ));
                    }
                }
                if caps.power {
                    let nothing = Series::default();
                    let power = series.get(Metric::Power).unwrap_or(&nothing);
                    chart(
                        ui,
                        series,
                        &mut asked.reread,
                        Chart {
                            id: ("power_plot", id),
                            name: "Puissance (W)",
                            points: step_points(power.since(start), now),
                            color: p.series_power,
                            from: start,
                            to: now,
                            // 0 à au moins 10 W : pas d'axe symétrique quand rien n'est consommé.
                            include: &[0.0, 10.0],
                            format: devices::watts,
                        },
                    );
                }
                if caps.power || caps.energy {
                    power_note(ui, &device, series, start, now);
                }
                if caps.cover && caps.cover_position {
                    let nothing = Series::default();
                    let position = series.get(Metric::Position).unwrap_or(&nothing);
                    // La position tient depuis son dernier changement : s'il précède la période,
                    // le palier part du début.
                    let carried = position.before(start).map(|s| Sample {
                        t: start,
                        value: s.value,
                    });
                    chart(
                        ui,
                        series,
                        &mut asked.reread,
                        Chart {
                            id: ("cover_plot", id),
                            name: "Ouverture (%)",
                            points: step_points(carried.iter().chain(position.since(start)), now),
                            color: p.series_cover,
                            from: start,
                            to: now,
                            include: &[0.0, 100.0],
                            format: |v| format!("{v:.0} %"),
                        },
                    );
                }
                if series.truncated {
                    note(ui, "Mesures les plus récentes seulement.");
                }
                if caps.contact {
                    door_changes(ui, series, &mut asked.reread, now);
                }

                if !children.is_empty() {
                    note(
                        ui,
                        format!(
                            "{} appareil{}",
                            children.len(),
                            if children.len() > 1 { "s" } else { "" }
                        ),
                    );
                    for child in &children {
                        card(ui).show(ui, |ui| {
                            let color = if child.unreachable {
                                p.warn
                            } else {
                                p.text_secondary
                            };
                            if list_row(ui, &child.name, &child.value, color).clicked() {
                                asked.open = Some(child.id);
                            }
                        });
                    }
                } else if !caps.any() && big.is_none() {
                    if device.info.device_types.is_empty() && device.last_seen.is_none() {
                        note(ui, "Description pas encore lue.");
                    } else {
                        note(ui, "Aucune mesure suivie.");
                    }
                }
            });

        // Le curseur en cours de glissement reste sur l'appareil.
        if let Some(known) = self.model.devices.get_mut(&id) {
            known.cover_slider = device.cover_slider;
        }
        self.window = window;
        if let Some(on) = asked.switch {
            self.set_on(id, on);
        }
        if let Some(command) = asked.cover {
            self.set_cover(id, command);
        }
        if asked.reread {
            if let Some(s) = self.series.get_mut(&id) {
                s.error = None;
            }
        }
        if asked.retry {
            self.retry_device(id);
        }
        if let Some(command) = asked.command {
            self.queued.push((command, id));
        }
        if let Some(other) = asked.open {
            self.select(other);
        }
        if asked.close {
            self.close_detail();
        }
    }
}

/// Un volet : ce qu'il fait, ses boutons sur toute la largeur et, s'il connaît sa position, un
/// curseur qui agit au relâchement.
fn cover_controls(
    ui: &mut egui::Ui,
    device: &mut Device,
    expect: Option<&devices::Expect>,
    asked: &mut Asked,
) {
    let p = *theme::palette(ui);
    let assumed = devices::is_assumed_cover(device);
    let motion = expect.and_then(|e| e.motion).or(device.cover_motion);
    match motion {
        Some(CoverMotion::Opening) if !assumed => {
            ui.label(RichText::new("Ouverture en cours").color(p.accent_text));
        }
        Some(CoverMotion::Closing) if !assumed => {
            ui.label(RichText::new("Fermeture en cours").color(p.accent_text));
        }
        _ => {}
    }
    let moving = !assumed && matches!(motion, Some(CoverMotion::Opening | CoverMotion::Closing));
    let mut buttons = vec![("Ouvrir", CoverCommand::Open)];
    if !assumed {
        buttons.push(("Arrêter", CoverCommand::Stop));
    }
    buttons.push(("Fermer", CoverCommand::Close));
    ui.horizontal(|ui| {
        let gap = 8.0;
        ui.spacing_mut().item_spacing.x = gap;
        let n = buttons.len() as f32;
        let width = ((ui.available_width() - (n - 1.0) * gap) / n).floor();
        for (label, command) in buttons {
            let mut button = egui::Button::new(label).min_size(egui::vec2(width, 28.0));
            if moving && command == CoverCommand::Stop {
                button = button.stroke(Stroke::new(1.5, p.accent));
            }
            if ui.add(button).clicked() {
                asked.cover = Some(command);
            }
        }
    });
    if device.info.caps.cover_position {
        ui.horizontal(|ui| {
            let known = device
                .position()
                .map_or(100, |s| s.value.round().clamp(0.0, 100.0) as u8);
            let mut value = device.cover_slider.unwrap_or(known);
            note(ui, "Fermé");
            ui.spacing_mut().slider_width = (ui.available_width() - 56.0).max(60.0);
            let slider = ui
                .add(egui::Slider::new(&mut value, 0..=100).show_value(false))
                .on_hover_text(format!("{value} %"));
            note(ui, "Ouvert");
            if slider.changed() {
                device.cover_slider = Some(value);
            }
            // Au relâchement (ou à la flèche du clavier), pas pendant le glissement.
            let released = slider.drag_stopped() || (slider.changed() && !slider.dragged());
            if released && device.cover_slider.is_some() {
                asked.cover = Some(CoverCommand::Position(value));
            }
        });
    }
    if asked.cover.is_some() {
        device.cover_slider = None;
    }
    if assumed {
        note(ui, "État d'après le dernier ordre d'Ostal.");
    } else if !device.info.caps.cover_position {
        note(ui, "Ce volet ne dit pas sa position.");
    }
}

/// Sous la courbe d'une prise : son compteur ; le reste au survol.
fn power_note(ui: &mut egui::Ui, device: &Device, series: &DeviceSeries, start: f64, now: f64) {
    let mut hover: Vec<String> = Vec::new();
    let nothing = Series::default();
    let power = series.get(Metric::Power).unwrap_or(&nothing);
    if let Some(st) = compute_stats(power.since(start)) {
        hover.push(format!(
            "Min {} · Max {} · Moyenne {}",
            devices::watts(st.min),
            devices::watts(st.max),
            devices::watts(st.mean)
        ));
        // Énergie estimée sur la période, par la méthode des trapèzes. `+ 0.0` : une somme
        // vide vaut -0.0, qui s'afficherait « -0,0 ».
        let points: Vec<_> = power.since(start).collect();
        if points.len() >= 2 {
            let wh: f64 = points
                .windows(2)
                .map(|w| (w[0].value + w[1].value) / 2.0 * (w[1].t - w[0].t) / 3600.0)
                .sum::<f64>()
                + 0.0;
            hover.push(format!("Énergie estimée sur la période : {wh:.1} Wh").replace('.', ","));
        }
    }
    let line = match device.energy() {
        Some(e) => {
            hover.push(format!(
                "Compteur : {}, relevé {}",
                format_energy(e.value),
                ago(now - e.at)
            ));
            format!("Compteur : {}", compteur(e.value))
        }
        None => match compute_stats(power.since(start)) {
            Some(st) => format!(
                "Min {} · Max {}",
                devices::watts(st.min),
                devices::watts(st.max)
            ),
            None => return,
        },
    };
    let response = note(ui, line);
    if !hover.is_empty() {
        response.on_hover_text(hover.join("\n"));
    }
}

/// « Derniers changements » d'une porte ou d'une fenêtre.
fn door_changes(ui: &mut egui::Ui, series: &DeviceSeries, retry: &mut bool, now: f64) {
    let p = *theme::palette(ui);
    ui.label(RichText::new("Derniers changements").strong());
    let recent = changes(series);
    if series.fetched_since.is_none() {
        if let Some(error) = &series.error {
            ui.label("Historique indisponible")
                .on_hover_text(error.as_str());
            *retry |= ui.button("Réessayer").clicked();
        } else if series.loading.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                note(ui, "Lecture de l'historique…");
            });
        }
        return;
    }
    if recent.is_empty() {
        note(ui, "Aucun changement");
        return;
    }
    card(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, (t, open)) in recent.iter().enumerate() {
            if i > 0 {
                ui.separator();
            }
            let what = if *open { "Ouverture" } else { "Fermeture" };
            list_row(ui, what, &when(*t, now), p.text_secondary);
        }
    });
}

/// Où l'on lit l'historique pour la fiche : les changements d'une porte remontent à une semaine,
/// le reste suit la période choisie.
pub(super) fn history_window(
    caps: protocol::events::Capabilities,
    chosen: TimeWindow,
) -> TimeWindow {
    if caps.contact {
        TimeWindow::All
    } else {
        chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::events::Capabilities;
    use protocol::wire::{ErrorCode, HistoryPoint, WireNode};

    fn s(t: f64, value: f64) -> Sample {
        Sample { t, value }
    }

    fn device(caps: Capabilities) -> Device {
        let mut d = Device::new(WireNode {
            node_id: 1,
            name: "Appareil".into(),
            device_name: "Appareil".into(),
            custom_name: None,
            icon: None,
            vendor: None,
            product: None,
            device_types: vec![],
            caps,
            bridge: None,
        });
        d.status = WireStatus::Online;
        d.last_seen = Some(1.0);
        d
    }

    #[test]
    fn step_points_without_duplicates() {
        // Cas réel : 0 W, puis 7,1 W répété trois fois.
        let data = [
            s(10.0, 0.0),
            s(20.0, 7.1),
            s(30.0, 7.1),
            s(30.0, 7.1),
            s(50.0, 7.1),
        ];
        let pts = step_points(data.iter(), 60.0);
        assert_eq!(
            pts,
            vec![[10.0, 0.0], [20.0, 0.0], [20.0, 7.1], [60.0, 7.1]]
        );
        assert!(pts.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn step_points_edge_cases() {
        assert!(step_points([].iter(), 10.0).is_empty());
        assert_eq!(step_points([s(10.0, 3.0)].iter(), 10.0), vec![[10.0, 3.0]]);
        // Deux valeurs au même instant : coin non dupliqué.
        let pts = step_points([s(10.0, 1.0), s(10.0, 2.0)].iter(), 20.0);
        assert_eq!(pts, vec![[10.0, 1.0], [10.0, 2.0], [20.0, 2.0]]);
    }

    #[test]
    fn the_headline_and_the_line_under_it_say_only_what_matters() {
        let mut sensor = device(Capabilities {
            temperature: true,
            humidity: true,
            ..Default::default()
        });
        sensor.apply_reading(Metric::Temperature, 19.34, 1000.0);
        sensor.apply_reading(Metric::Humidity, 51.0, 1000.0);
        assert_eq!(headline(&sensor, None).as_deref(), Some("19,3 °C"));
        assert_eq!(
            subline(&sensor, Some("Chambre"), None, 1010.0),
            "Chambre · humidité 51 %"
        );
        // Mesure de plus de 10 minutes : on dit de quand.
        assert!(subline(&sensor, None, None, 1000.0 + 601.0).contains("Mesure de "));
        sensor.status = WireStatus::Unreachable {
            code: ErrorCode::DeviceUnreachable,
            detail: None,
            retry_in_s: 30,
        };
        assert_eq!(
            subline(&sensor, Some("Chambre"), Some("TaHoma"), 5000.0),
            "Chambre · humidité 51 % · Par TaHoma · dernier état connu"
        );

        let mut shutter = device(Capabilities {
            cover: true,
            cover_position: true,
            ..Default::default()
        });
        assert_eq!(
            headline(&shutter, None).as_deref(),
            Some("Position inconnue")
        );
        shutter.apply_reading(Metric::Position, 35.0, 1.0);
        assert_eq!(headline(&shutter, None).as_deref(), Some("Ouvert à 35 %"));
        let plug = device(Capabilities {
            on_off: true,
            ..Default::default()
        });
        assert_eq!(headline(&plug, Some(false)).as_deref(), Some("Éteinte"));
        assert_eq!(headline(&device(Capabilities::default()), None), None);
    }

    #[test]
    fn the_chart_axis_stays_readable_even_with_a_single_point() {
        assert_eq!(axis_range(&[[0.0, 19.4]], &[]), (18.0, 20.0));
        assert_eq!(axis_range(&[[0.0, 18.6], [1.0, 20.5]], &[]), (18.0, 21.0));
        assert_eq!(axis_range(&[[0.0, 86.0]], &[0.0, 10.0]), (0.0, 86.0));
        assert_eq!(axis_range(&[], &[]), (0.0, 2.0));
        let values: Vec<f64> = marks(18.0, 21.0, 2).iter().map(|m| m.value).collect();
        assert_eq!(values, [18.0, 19.5, 21.0]);
    }

    #[test]
    fn a_door_shows_its_four_last_changes_read_over_a_week() {
        let points: Vec<HistoryPoint> = (0..8)
            .map(|i| HistoryPoint {
                at: f64::from(i) * 10.0,
                metric: Metric::Open,
                value: f64::from(i % 2),
            })
            .collect();
        let mut series = DeviceSeries::default();
        series.load(0.0, false, &points);
        let last = changes(&series);
        assert_eq!(last.len(), 4);
        assert_eq!(last[0], (70.0, true), "le plus récent d'abord");
        assert_eq!(last[3], (40.0, false));
        let door = Capabilities {
            contact: true,
            ..Default::default()
        };
        assert_eq!(history_window(door, TimeWindow::Min15), TimeWindow::All);
        assert_eq!(
            history_window(Capabilities::default(), TimeWindow::Hour1),
            TimeWindow::Hour1
        );
    }
}
