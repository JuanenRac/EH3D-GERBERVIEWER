// =============================================================================
// EH3D-GERBERVIEWER - src/gui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window itself (built with the `gui` feature): it draws the state of `window::Window` and passes on what the person does. Everything that can be decided without a screen is
//! decided there, in code that is tested.

use crate::browse::{self, Browser};
use crate::diff::Pixel;
use crate::function::Function;
use crate::lang::{Lang, Msg};
use crate::ruler::Unit;
use crate::shot::{ShotRequest, ShotTheme, PATIENCE_FRAMES};
use crate::window::{Loader, Picture, Report, Request, Window, LAYER_EXTENSIONS};
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, Pos2, Rect, Stroke, Vec2,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// the colours of the theme Forge, the one the other programs of the suite start with: amber on charcoal
const BACKGROUND: Color32 = Color32::from_rgb(0x0f, 0x0d, 0x0b);
const PANEL: Color32 = Color32::from_rgb(0x17, 0x13, 0x10);
const RAISED: Color32 = Color32::from_rgb(0x22, 0x1c, 0x17);
const TEXT: Color32 = Color32::from_rgb(0xf4, 0xec, 0xe0);
const DIM: Color32 = Color32::from_rgb(0x9c, 0x8d, 0x7a);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const OK: Color32 = Color32::from_rgb(0x9b, 0xe3, 0x4a);
const DANGER: Color32 = Color32::from_rgb(0xff, 0x54, 0x70);
/// The extensions the window offers for the picture.
const OUTPUT_EXTENSIONS: [&str; 1] = ["svg"];

enum Outcome {
    Cancel,
    Pick(PathBuf),
}

/// The window that opens a layer or asks for the name of the file to write.
struct Dialog {
    browser: Browser,
    /// The name being typed when the window asks for a file to write.
    export: Option<String>,
    /// The file picked is the newer revision of the selected layer.
    compare: bool,
}

struct App {
    win: Window,
    /// The picture mode, while the window is there only to be photographed.
    shot: Option<ShotState>,
    dialog: Option<Dialog>,
    /// The files that wait to be read, away from the thread of the screen.
    loader: Loader,
    /// The request the window that opens files was closed for, to put it back when the file is not taken.
    asked: Option<(Request, Dialog)>,
    fit_pending: bool,
    /// The layers as painted the last time, and the texture that holds them with the pixels it has for a point.
    picture: Picture,
    texture: Option<(egui::TextureHandle, f32)>,
    /// The picture of the comparison and the number of the comparison it shows.
    diff_texture: Option<(u64, egui::TextureHandle)>,
}

impl App {
    /// `memory` is the file of the functions chosen by hand; none for a window that keeps nothing.
    fn new(lang: Lang, initial: Vec<PathBuf>, memory: Option<PathBuf>) -> App {
        let mut win = Window::new(lang);
        win.memory = memory;
        let mut loader = Loader::default();
        for p in initial {
            loader.ask(Request::Add(p));
        }
        App {
            win,
            shot: None,
            dialog: None,
            loader,
            asked: None,
            fit_pending: false,
            picture: Picture::default(),
            texture: None,
            diff_texture: None,
        }
    }

    /// Takes into the window the files that have been read and starts the next one.
    fn read_tick(&mut self, ctx: &egui::Context) {
        let ended = self.loader.poll(&mut self.win);
        if !ended.is_empty() {
            ctx.request_repaint();
        }
        for (request, taken) in ended {
            if taken && matches!(request, Request::Add(_)) {
                self.fit_pending = true;
            }
            match self.asked.take() {
                // the window that opens files comes back, so that another one can be tried
                Some((asked, dialog)) if asked == request => {
                    if !taken && self.dialog.is_none() {
                        self.dialog = Some(dialog);
                    }
                }
                other => self.asked = other,
            }
        }
        if self.loader.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    fn folder(&self) -> PathBuf {
        self.win
            .layers
            .last()
            .and_then(|l| l.path.parent().map(|p| p.to_path_buf()))
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(browse::start_dir)
    }

    fn open_dialog(&mut self) {
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &LAYER_EXTENSIONS),
            export: None,
            compare: false,
        });
    }

    fn compare_dialog(&mut self) {
        self.open_dialog();
        if let Some(dialog) = self.dialog.as_mut() {
            dialog.compare = true;
        }
    }

    fn export_dialog(&mut self) {
        let name = self
            .win
            .suggested_output()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "layers.svg".to_string());
        self.dialog = Some(Dialog {
            browser: Browser::new(self.folder(), &OUTPUT_EXTENSIONS),
            export: Some(name),
            compare: false,
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EH3D-GERBERVIEWER")
                        .strong()
                        .size(18.0)
                        .color(ACCENT),
                );
                ui.separator();
                if ui.button(Msg::Open.tr(lang)).clicked() {
                    self.open_dialog();
                }
                let has_layers = !self.win.layers.is_empty();
                if ui
                    .add_enabled(has_layers, egui::Button::new(Msg::Export.tr(lang)))
                    .clicked()
                {
                    self.export_dialog();
                }
                if ui
                    .add_enabled(has_layers, egui::Button::new(Msg::Fit.tr(lang)))
                    .clicked()
                {
                    self.fit_pending = true;
                }
                let selected = self.win.selected.is_some();
                if ui
                    .add_enabled(selected, egui::Button::new(Msg::Compare.tr(lang)))
                    .clicked()
                {
                    self.compare_dialog();
                }
                if self.win.comparison.is_some() && ui.button(Msg::CompareClose.tr(lang)).clicked()
                {
                    self.win.comparison = None;
                    self.win.report.clear();
                }
                let has_project = self.win.project.is_some();
                if ui
                    .add_enabled(has_project, egui::Button::new(Msg::SaveProject.tr(lang)))
                    .clicked()
                {
                    self.win.save_project();
                }
                ui.separator();
                let mut ruler = self.win.ruler.on;
                if ui.toggle_value(&mut ruler, Msg::Ruler.tr(lang)).changed() {
                    self.win.set_ruler(ruler);
                }
                let mut unit = self.win.settings.unit;
                egui::ComboBox::from_id_salt("unit")
                    .selected_text(unit.label())
                    .show_ui(ui, |ui| {
                        for u in [Unit::Mm, Unit::Inch, Unit::Mil] {
                            ui.selectable_value(&mut unit, u, u.label());
                        }
                    });
                if unit != self.win.settings.unit {
                    self.win.set_unit(unit);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.win.lang.name())
                        .show_ui(ui, |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.win.lang, l, l.name());
                            }
                        });
                    ui.label(egui::RichText::new(Msg::Language.tr(lang)).color(DIM));
                });
            });
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::left("layers")
            .default_size(300.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(Msg::Layers.tr(lang))
                        .strong()
                        .color(ACCENT),
                );
                ui.separator();
                let mut remove = None;
                for i in 0..self.win.layers.len() {
                    ui.horizontal(|ui| {
                        let (r, g, b) = self.win.layers[i].rgb;
                        let mut shown = self.win.layers[i].visible;
                        if ui.checkbox(&mut shown, "").changed() {
                            self.win.layers[i].visible = shown;
                        }
                        let mut label = self.win.layers[i].name.clone();
                        if self.win.layers[i].drill {
                            label = format!("{label} ({})", Msg::DrillTag.tr(lang));
                        }
                        let text = egui::RichText::new(label).color(Color32::from_rgb(r, g, b));
                        let selected = self.win.selected == Some(i);
                        if ui.selectable_label(selected, text).clicked() {
                            self.win.selected = Some(i);
                            self.win.highlight.clear();
                        }
                        if ui.small_button(Msg::Remove.tr(lang)).clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    self.win.remove_layer(i);
                }
                if let Some(i) = self.win.selected.filter(|i| *i < self.win.layers.len()) {
                    ui.horizontal(|ui| {
                        let below = i.checked_sub(1);
                        let above = Some(i + 1).filter(|j| *j < self.win.layers.len());
                        if ui
                            .add_enabled(above.is_some(), egui::Button::new(Msg::MoveUp.tr(lang)))
                            .clicked()
                        {
                            self.win.move_layer(i, i + 1);
                        }
                        if ui
                            .add_enabled(below.is_some(), egui::Button::new(Msg::MoveDown.tr(lang)))
                            .clicked()
                        {
                            self.win.move_layer(i, i.saturating_sub(1));
                        }
                    });
                    let mut opacity = self.win.opacity_of(self.win.selected.unwrap_or(i));
                    if let Some(layer) = self.win.layers.get(i).filter(|l| !l.drill) {
                        let before = layer.chosen;
                        let mut chosen = before;
                        let name = |f: Option<Function>| {
                            f.map_or(Msg::FunctionAuto, Function::msg).tr(lang)
                        };
                        ui.label(Msg::Function.tr(lang));
                        egui::ComboBox::from_id_salt("function")
                            .selected_text(name(chosen))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut chosen, None, name(None));
                                for f in Function::ALL {
                                    ui.selectable_value(&mut chosen, Some(f), name(Some(f)));
                                }
                            });
                        if chosen != before {
                            self.win.set_function(i, chosen);
                        }
                    }
                    ui.label(Msg::LayerOpacity.tr(lang));
                    if ui.add(egui::Slider::new(&mut opacity, 0.0..=1.0)).changed() {
                        self.win
                            .set_layer_opacity(self.win.selected.unwrap_or(i), opacity);
                    }
                }
                for warning in self.win.stack_warnings() {
                    ui.colored_label(DANGER, warning);
                }
                for line in self.win.ruler_lines() {
                    ui.label(egui::RichText::new(line).color(ACCENT));
                }
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(Msg::Parameters.tr(lang))
                        .strong()
                        .color(ACCENT),
                );
                ui.separator();
                for i in 0..self.win.fields.len() {
                    let label = self.win.fields[i].label.tr(lang);
                    let mut text = self.win.fields[i].text.clone();
                    ui.label(label);
                    let edit = egui::TextEdit::singleline(&mut text).desired_width(f32::INFINITY);
                    if ui.add(edit).changed() {
                        self.win.set_field(i, text);
                    }
                }
                ui.add_space(8.0);
                let has_layers = !self.win.layers.is_empty();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(has_layers, egui::Button::new(Msg::Measure.tr(lang)))
                        .clicked()
                    {
                        self.win.measure();
                    }
                    if ui
                        .add_enabled(has_layers, egui::Button::new(Msg::Check.tr(lang)))
                        .clicked()
                    {
                        self.win.check();
                    }
                });
                if !self.win.report.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(Msg::Results.tr(lang))
                            .strong()
                            .color(ACCENT),
                    );
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for line in &self.win.report {
                            let colour = if Report::is_problem(line) { DANGER } else { OK };
                            ui.label(egui::RichText::new(line.text(lang)).color(colour));
                        }
                    });
                }
            });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.loader.busy() {
                    ui.spinner();
                }
                let text = self.win.status.text(lang);
                let colour = if self.win.status.is_problem() {
                    DANGER
                } else {
                    OK
                };
                ui.label(egui::RichText::new(text).color(colour));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(Msg::ZoomHint.tr(lang)).color(DIM));
                });
            });
        });
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let size = ui.available_size();
            let (response, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
            let rect = response.rect;
            let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
            painter.rect_filled(rect, 0.0, BACKGROUND);
            if self.win.layers.is_empty() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    Msg::DropHint.tr(lang),
                    egui::FontId::proportional(18.0),
                    DIM,
                );
                return;
            }
            if self.fit_pending && w > 40.0 && h > 40.0 {
                self.win.fit(w, h);
                self.fit_pending = false;
            }
            if self.win.ruler.on {
                if let Some(p) = response
                    .interact_pointer_pos()
                    .filter(|_| response.clicked())
                {
                    let at = p - rect.min;
                    let world = self
                        .win
                        .viewport
                        .to_world(f64::from(at.x), f64::from(at.y), w, h);
                    self.win.ruler_click(world);
                }
            } else if response.double_clicked() {
                self.fit_pending = true;
            }
            if response.dragged() {
                let d = response.drag_delta();
                self.win.viewport.pan_px(f64::from(d.x), f64::from(d.y));
            }
            if let Some(p) = response.hover_pos() {
                let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                let factor = (f64::from(scroll) * 0.0015).exp() * f64::from(pinch);
                if (factor - 1.0).abs() > 1e-9 {
                    let at = p - rect.min;
                    self.win
                        .viewport
                        .zoom_at(f64::from(at.x), f64::from(at.y), w, h, factor);
                }
            }
            let mut hover = None;
            if self.win.ruler.on {
                if response.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.win.ruler_cancel();
                }
                hover = response.hover_pos().map(|p| {
                    let at = p - rect.min;
                    self.win
                        .viewport
                        .to_world(f64::from(at.x), f64::from(at.y), w, h)
                });
            }
            if self.win.comparison.is_some() {
                self.paint_comparison(ui.ctx(), &painter, rect);
            } else {
                self.update_picture(ui.ctx(), (w, h));
                self.paint(&painter, rect, hover);
            }
        });
    }

    /// Puts the layers, each one painted as a whole, in the texture when what they show has changed.
    fn update_picture(&mut self, ctx: &egui::Context, size: (f64, f64)) {
        let max_side = ctx.input(|i| i.max_texture_side);
        let ppp = f64::from(ctx.pixels_per_point());
        let Some((painted, ppp)) = self.picture.update(&self.win, size, ppp, max_side) else {
            return;
        };
        let pixels = painted
            .pixels
            .iter()
            .map(|p| Color32::from_rgba_premultiplied(p[0], p[1], p[2], p[3]))
            .collect();
        let image = egui::ColorImage::new([painted.width, painted.height], pixels);
        let options = egui::TextureOptions::LINEAR;
        match &mut self.texture {
            Some((texture, scale)) => {
                texture.set(image, options);
                *scale = ppp as f32;
            }
            None => {
                self.texture = Some((ctx.load_texture("layers", image, options), ppp as f32));
            }
        }
    }

    fn paint(&self, painter: &egui::Painter, rect: Rect, hover: Option<(f64, f64)>) {
        use crate::scene::Shape;
        let vp = self.win.viewport;
        let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
        let scale = vp.px_per_mm;
        let at = |x: f64, y: f64| -> Pos2 {
            let (px, py) = vp.to_screen(x, y, w, h);
            Pos2::new(rect.min.x + px as f32, rect.min.y + py as f32)
        };
        let px = |mm: f64| (mm * scale) as f32;
        let painter = painter.with_clip_rect(rect);
        let marks = self.win.ruler_marks();
        if let Some((texture, scale)) = &self.texture {
            let size = texture.size_vec2() / *scale;
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(
                texture.id(),
                Rect::from_min_size(rect.min, size),
                uv,
                Color32::WHITE,
            );
        }
        // what the last measure found (the narrowest track, the two shapes of the smallest gap) and what the ruler caught, over the layers in the colour of the accent
        for &(li, si) in self.win.highlight.iter().chain(&marks) {
            if let Some((shape, filling)) = self
                .win
                .layers
                .get(li)
                .filter(|l| l.visible)
                .and_then(|l| l.drawing.shapes.get(si).zip(l.drawing.fills.get(si)))
            {
                let colour = ACCENT;
                match shape {
                    Shape::Disc { x, y, r } => {
                        painter.circle_filled(at(*x, *y), px(*r).max(0.6), colour);
                    }
                    Shape::Rect { x, y, w, h } => {
                        let size = Vec2::new(px(*w).max(1.0), px(*h).max(1.0));
                        painter.rect_filled(Rect::from_center_size(at(*x, *y), size), 0.0, colour);
                    }
                    Shape::Obround { x, y, w, h } => {
                        let size = Vec2::new(px(*w).max(1.0), px(*h).max(1.0));
                        let round = px(w.min(*h)) / 2.0;
                        painter.rect_filled(
                            Rect::from_center_size(at(*x, *y), size),
                            round,
                            colour,
                        );
                    }
                    Shape::Stroke { x0, y0, x1, y1, w } => {
                        let width = px(*w).max(1.0);
                        let (a, b) = (at(*x0, *y0), at(*x1, *y1));
                        painter.line_segment([a, b], Stroke::new(width, colour));
                        painter.circle_filled(a, width / 2.0, colour);
                        painter.circle_filled(b, width / 2.0, colour);
                    }
                    Shape::Region { pts } => {
                        if filling.tris.is_empty() {
                            let line: Vec<Pos2> = pts.iter().map(|p| at(p.0, p.1)).collect();
                            painter.add(egui::Shape::closed_line(line, Stroke::new(1.0, colour)));
                        } else {
                            let mut mesh = egui::epaint::Mesh::default();
                            for p in &filling.pts {
                                mesh.vertices.push(egui::epaint::Vertex {
                                    pos: at(p.0, p.1),
                                    uv: egui::epaint::WHITE_UV,
                                    color: colour,
                                });
                            }
                            for t in &filling.tris {
                                mesh.add_triangle(t[0], t[1], t[2]);
                            }
                            painter.add(egui::Shape::mesh(mesh));
                        }
                    }
                }
            }
        }
        // the points of the ruler, the line between them and its length; while the second point is chosen the line follows the pointer
        let ink = Stroke::new(1.5, TEXT);
        let preview = hover.and_then(|p| self.win.ruler_hover(p));
        let shown = self
            .win
            .ruler
            .measured
            .as_ref()
            .or_else(|| preview.as_ref().and_then(|(_, m)| m.as_ref()));
        let ends: Vec<(f64, f64)> = match shown {
            Some(m) => vec![m.from.point, m.to.point],
            None => self.win.ruler.first.iter().map(|p| p.point).collect(),
        };
        for end in &ends {
            painter.circle_stroke(at(end.0, end.1), 5.0, ink);
        }
        if let Some((point, _)) = &preview {
            painter.circle_stroke(
                at(point.point.0, point.point.1),
                3.0,
                Stroke::new(1.0, ACCENT),
            );
        }
        if let (Some(m), [a, b]) = (shown, &ends[..]) {
            let (a, b) = (at(a.0, a.1), at(b.0, b.1));
            painter.line_segment([a, b], ink);
            let text = format!("{:.4} {}", m.distance, m.unit.label());
            let font = egui::FontId::proportional(14.0);
            let galley = painter.layout_no_wrap(text, font, TEXT);
            let middle = a + (b - a) / 2.0;
            let place = Rect::from_center_size(middle - Vec2::new(0.0, 14.0), galley.size());
            painter.rect_filled(place.expand(3.0), 3.0, PANEL);
            painter.galley(place.min, galley, TEXT);
        }
    }

    /// The comparison of two revisions, placed on the board: what stays in grey, what was removed in red and what was added in green.
    fn paint_comparison(&mut self, ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
        let Some(comparison) = &self.win.comparison else {
            return;
        };
        let d = &comparison.difference;
        if self.diff_texture.as_ref().map(|t| t.0) != Some(comparison.serial) {
            let pixels = d
                .pixels
                .iter()
                .map(|p| match p {
                    Pixel::Empty => Color32::TRANSPARENT,
                    Pixel::Same => DIM,
                    Pixel::Removed => DANGER,
                    Pixel::Added => OK,
                })
                .collect();
            let image = egui::ColorImage::new([d.width, d.height], pixels);
            let texture = ctx.load_texture("difference", image, egui::TextureOptions::LINEAR);
            self.diff_texture = Some((comparison.serial, texture));
        }
        let Some((_, texture)) = &self.diff_texture else {
            return;
        };
        let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
        let (x, y) = self.win.viewport.to_screen(d.left, d.top, w, h);
        let scale = self.win.viewport.px_per_mm * d.resolution_mm;
        let size = Vec2::new(
            (d.width as f64 * scale) as f32,
            (d.height as f64 * scale) as f32,
        );
        let place = Rect::from_min_size(rect.min + Vec2::new(x as f32, y as f32), size);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter
            .with_clip_rect(rect)
            .image(texture.id(), place, uv, Color32::WHITE);
    }

    fn dialog_window(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        match show_dialog(ctx, &mut dialog, self.win.lang) {
            None => self.dialog = Some(dialog),
            Some(Outcome::Cancel) => {}
            Some(Outcome::Pick(path)) => {
                if dialog.export.is_some() {
                    if !self.win.export(&path) {
                        // the window stays open so that another name can be tried
                        self.dialog = Some(dialog);
                    }
                } else {
                    let request = if dialog.compare {
                        Request::Compare(path)
                    } else {
                        Request::Add(path)
                    };
                    self.loader.ask(request.clone());
                    self.asked = Some((request, dialog));
                }
            }
        }
    }
}

/// Draws the window that opens a file (or asks for the name of the file to write) and says what the person chose.
fn show_dialog(ctx: &egui::Context, d: &mut Dialog, lang: Lang) -> Option<Outcome> {
    let mut outcome = None;
    let mut open = true;
    let title = if d.export.is_some() {
        Msg::ExportTitle
    } else if d.compare {
        Msg::CompareTitle
    } else {
        Msg::OpenTitle
    };
    egui::Window::new(title.tr(lang))
        .open(&mut open)
        .collapsible(false)
        .default_size([620.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(Msg::Up.tr(lang)).clicked() {
                    d.browser.up();
                }
                let edit = egui::TextEdit::singleline(&mut d.browser.path_text)
                    .desired_width(ui.available_width());
                let response = ui.add(edit);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(p) = d.browser.go_typed() {
                        if d.export.is_none() {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                }
            });
            if let Some(e) = &d.browser.error {
                ui.colored_label(DANGER, e.as_str());
            }
            if ui
                .checkbox(&mut d.browser.show_all, Msg::AllFiles.tr(lang))
                .changed()
            {
                d.browser.refresh();
            }
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    if d.browser.entries.is_empty() {
                        ui.label(egui::RichText::new(Msg::EmptyFolder.tr(lang)).color(DIM));
                    }
                    for e in d.browser.entries.clone() {
                        let label = if e.is_dir {
                            format!("{}/", e.name)
                        } else {
                            format!("{}    ({})", e.name, browse::size_text(e.size))
                        };
                        if !ui.selectable_label(false, label).clicked() {
                            continue;
                        }
                        if e.is_dir {
                            d.browser.enter(&e.name);
                        } else if d.export.is_some() {
                            d.export = Some(e.name.clone());
                        } else if let Some(p) = d.browser.enter(&e.name) {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if let Some(name) = d.export.as_mut() {
                    ui.label(Msg::FileName.tr(lang));
                    ui.add(egui::TextEdit::singleline(name).desired_width(260.0));
                    if ui.button(Msg::Export.tr(lang)).clicked() && !name.trim().is_empty() {
                        outcome = Some(Outcome::Pick(d.browser.dir.join(name.trim())));
                    }
                }
                if ui.button(Msg::Cancel.tr(lang)).clicked() {
                    outcome = Some(Outcome::Cancel);
                }
            });
        });
    if !open && outcome.is_none() {
        outcome = Some(Outcome::Cancel);
    }
    outcome
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // a file dropped on the window is opened
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for p in dropped {
            self.loader.ask(Request::Add(p));
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
            self.open_dialog();
        }
        self.top_bar(ui);
        self.status_bar(ui);
        self.side_panel(ui);
        self.canvas(ui);
        self.dialog_window(&ctx);
        self.read_tick(&ctx);
        self.shot_tick(&ctx);
    }
}

/// The icon of the program for the window, from the file of the brand.
fn window_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../images/brand/icon-256.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// The fonts of the system that draw Japanese and Chinese are added to the ones of egui, which have no such letters.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

/// The colours of the theme Forge for the controls of egui.
fn apply_theme(ctx: &egui::Context, theme: ShotTheme) {
    match theme {
        ShotTheme::Forge => {}
        ShotTheme::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
            return;
        }
        ShotTheme::Light => {
            ctx.set_visuals(egui::Visuals::light());
            return;
        }
    }
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = RAISED;
    v.extreme_bg_color = Color32::from_rgb(0x14, 0x11, 0x0e);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.widgets.inactive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110));
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x28, 0x1c);
    v.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    ctx.set_visuals(v);
}

/// Opens the window. The layers given here are added at once.
pub fn run(initial: Vec<PathBuf>, lang: Lang) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([760.0, 480.0])
        .with_title("EH3D-GERBERVIEWER");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "EH3D-GERBERVIEWER",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, ShotTheme::Forge);
            let memory = crate::remember::default_path();
            Ok(Box::new(App::new(lang, initial, memory)))
        }),
    )
}

/// How the picture mode ended: nothing yet, the file was written, or the reason it was not.
type ShotOutcome = Arc<Mutex<Option<Result<(), String>>>>;

/// The picture being taken.
struct ShotState {
    request: ShotRequest,
    frame: u32,
    outcome: ShotOutcome,
}

impl App {
    /// Counts the frames, asks for the picture after the frames waited, writes it and closes the window when it is written or when it does not come.
    fn shot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frame += 1;
        ctx.request_repaint();
        let due = 3 + shot.request.wait;
        let finished = match shot.outcome.lock() {
            Ok(slot) => slot.is_some(),
            Err(_) => true,
        };
        if finished {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if shot.frame == due {
            let (output, replace) = (shot.request.output.clone(), shot.request.replace);
            let (outcome, repaint) = (shot.outcome.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    let result = save_shot_png(&image, &output, replace);
                    if let Ok(mut slot) = outcome.lock() {
                        *slot = Some(result);
                    }
                    repaint.request_repaint();
                }),
            ));
        } else if shot.frame > due + PATIENCE_FRAMES {
            if let Ok(mut slot) = shot.outcome.lock() {
                *slot = Some(Err(
                    "the picture did not come back from the window".to_owned()
                ));
            }
        }
    }
}

/// Writes the picture the window gave back as a PNG file, a new file unless `replace` is true.
fn save_shot_png(image: &egui::ColorImage, path: &Path, replace: bool) -> Result<(), String> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let file = open
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.size[0] as u32,
        image.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    // the end of the file is written here, so that a failure is reported and not lost in a drop
    writer.finish().map_err(|e| e.to_string())
}

/// Opens the window at the size asked, shows the files, saves the picture as the request says and closes by itself. The window keeps no settings. The answer is the reason when the
/// picture could not be written.
pub fn run_shot(files: Vec<PathBuf>, lang: Lang, request: ShotRequest) -> Result<(), String> {
    if !request.replace && request.output.exists() {
        return Err(format!(
            "{} exists; give --replace to write over it",
            request.output.display()
        ));
    }
    let folder = request
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    if folder.is_some_and(|dir| !dir.is_dir()) {
        return Err(format!(
            "the folder of {} does not exist",
            request.output.display()
        ));
    }
    if let Some(missing) = files.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not a file", missing.display()));
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([request.size.0 as f32, request.size.1 as f32])
        .with_title("EH3D-GERBERVIEWER");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let outcome: ShotOutcome = Arc::new(Mutex::new(None));
    let outcome_for_app = outcome.clone();
    let theme = request.theme;
    eframe::run_native(
        "EH3D-GERBERVIEWER",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, theme);
            // the picture is taken of the files already read, so here they are read at once
            let mut app = App::new(lang, Vec::new(), None);
            for p in &files {
                if app.win.add_layer(p) {
                    app.fit_pending = true;
                }
            }
            app.shot = Some(ShotState {
                request,
                frame: 0,
                outcome: outcome_for_app,
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())?;
    let taken = outcome.lock().map_err(|e| e.to_string())?.take();
    match taken {
        Some(result) => result,
        None => Err("the window closed before the picture was taken".to_owned()),
    }
}
