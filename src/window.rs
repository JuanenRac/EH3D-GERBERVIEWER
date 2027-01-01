// =============================================================================
// EH3D-GERBERVIEWER - src/window.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The state of the window, without any screen: the layers that are open (each with its colour and whether it is shown), the parameters being edited, the results of measuring and
//! checking, what was last said to the person and the zoom of the picture. The screen (`gui`, built with the `gui` feature) only draws this and passes on what the person does,
//! so everything here is tested as plain code.

use crate::align::{
    all_empty, compare_boxes, copper_index, holes_outside, holes_without_copper, no_holes, role_of,
    slots_outside, Role, What,
};
use crate::compose::{gerber_scene, Compose};
use crate::diff::{compare, Difference, DEFAULT_RESOLUTION_MM};
use crate::draw::{paint_layers, Drawing, Map, Paint, Painted, DEFAULT_FILL_MAX_WORK};
use crate::eh3dfile::{self, JobFile};
use crate::function::Function;
use crate::lang::{fill, note_text, Lang, Msg};
use crate::layers::{Layer as StackLayer, Stack, Warning};
use crate::looks_like_drill;
use crate::measure::{min_clearance, narrowest_track, pad_centres};
use crate::remember;
use crate::ruler::{measure_points, Measurement, SnapIndex, SnapKind, Snapped, Unit};
use crate::scene::{drill_scene, Bounds, Scene, SceneOptions, Shape};
use crate::settings::Settings;
use crate::svg::{attribute_color, attribute_label, default_color, render, Layer as SvgLayer};
use crate::viewport::Viewport;
use eh3d_parser_gerber::{
    read_file_limited, Diagnostic, InputError, InputLimits, ReadError, Severity,
};
use std::cell::OnceCell;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// The extensions of the files the window offers to open.
pub const LAYER_EXTENSIONS: [&str; 20] = [
    "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gtp", "gbp", "gko", "gm1", "gbr", "ger", "pho",
    "art", "drl", "ncd", "xln", "exc", "drd", "eh3d",
];

/// A parameter of the window: the sentence that names it and the text being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: &'static str,
    pub label: Msg,
    pub text: String,
}

/// The parameters the window offers, in the order they are shown.
pub fn default_fields() -> Vec<Field> {
    let f = |key: &'static str, label: Msg, text: &str| Field {
        key,
        label,
        text: text.to_string(),
    };
    vec![
        f("opacity", Msg::Opacity, "0.85"),
        f("margin", Msg::Margin, "2"),
        f("tolerance", Msg::Tolerance, "0.5"),
        f("arc_tolerance", Msg::ArcTolerance, "0.005"),
    ]
}

/// The values of the parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Values {
    pub opacity: f64,
    pub margin_mm: f64,
    pub tolerance_mm: f64,
    pub arc_tolerance_mm: f64,
}

/// Why a value typed in the parameters is not taken.
#[derive(Debug, Clone, PartialEq)]
pub enum BadWhy {
    NotANumber(String),
    OutOfRange { n: f64, lo: f64, hi: f64 },
}

/// What the window last said to the person.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ready,
    Opened {
        name: String,
        shapes: usize,
        width_mm: f64,
        height_mm: f64,
    },
    Exported {
        file: String,
    },
    NoLayer,
    Failed(String),
    BadValue {
        label: Msg,
        why: BadWhy,
    },
    SameFile,
    NotSvg,
    /// The picture is there already; asking for it again writes over it.
    FileExists {
        file: String,
    },
    /// The layers of the job of a project were opened.
    ProjectOpened {
        name: String,
        layers: usize,
    },
    /// The result was kept in the branch of the viewer.
    ProjectSaved {
        name: String,
    },
    /// The project was opened and the result in it was made from an older job.
    ProjectStale {
        name: String,
    },
    NoProject,
    SettingsLoaded {
        name: String,
    },
    /// A file is being read, away from the window.
    Reading {
        name: String,
    },
}

impl Status {
    /// The sentence, in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Status::Ready => Msg::Ready.tr(lang).to_string(),
            Status::Opened {
                name,
                shapes,
                width_mm,
                height_mm,
            } => {
                let (shapes, width, height) = (
                    shapes.to_string(),
                    format!("{width_mm:.2}"),
                    format!("{height_mm:.2}"),
                );
                fill(
                    Msg::Opened.tr(lang),
                    &[
                        name.as_str(),
                        shapes.as_str(),
                        width.as_str(),
                        height.as_str(),
                    ],
                )
            }
            Status::Exported { file } => fill(Msg::Exported.tr(lang), &[file.as_str()]),
            Status::NoLayer => Msg::NoLayer.tr(lang).to_string(),
            Status::Failed(why) => fill(Msg::Failed.tr(lang), &[why.as_str()]),
            Status::BadValue { label, why } => {
                let why = match why {
                    BadWhy::NotANumber(text) => fill(Msg::NotANumber.tr(lang), &[text.as_str()]),
                    BadWhy::OutOfRange { n, lo, hi } => fill(
                        Msg::OutOfRange.tr(lang),
                        &[
                            n.to_string().as_str(),
                            lo.to_string().as_str(),
                            hi.to_string().as_str(),
                        ],
                    ),
                };
                fill(Msg::BadValue.tr(lang), &[label.tr(lang), why.as_str()])
            }
            Status::SameFile => Msg::SameFile.tr(lang).to_string(),
            Status::NotSvg => Msg::NotSvg.tr(lang).to_string(),
            Status::FileExists { file } => fill(Msg::FileExists.tr(lang), &[file.as_str()]),
            Status::ProjectOpened { name, layers } => fill(
                Msg::ProjectOpened.tr(lang),
                &[name.as_str(), layers.to_string().as_str()],
            ),
            Status::ProjectSaved { name } => fill(Msg::ProjectSaved.tr(lang), &[name.as_str()]),
            Status::ProjectStale { name } => fill(Msg::ProjectStale.tr(lang), &[name.as_str()]),
            Status::NoProject => Msg::NoProject.tr(lang).to_string(),
            Status::SettingsLoaded { name } => fill(Msg::SettingsLoaded.tr(lang), &[name.as_str()]),
            Status::Reading { name } => fill(Msg::Reading.tr(lang), &[name.as_str()]),
        }
    }

    /// Whether the sentence is a problem or a warning (the window shows it in another colour).
    pub fn is_problem(&self) -> bool {
        !matches!(
            self,
            Status::Ready
                | Status::Opened { .. }
                | Status::Exported { .. }
                | Status::ProjectOpened { .. }
                | Status::ProjectSaved { .. }
                | Status::SettingsLoaded { .. }
                | Status::Reading { .. }
        )
    }
}

/// One line of the results of measuring or checking.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    Narrowest(f64),
    NoTracks,
    Gap {
        gap_mm: f64,
        a: usize,
        b: usize,
    },
    FewShapes,
    Pads(usize),
    /// How many shapes the narrowest track and the smallest gap did not look at.
    NotCompared(usize),
    Lined,
    HolesInside,
    NothingChecked,
    /// Nothing was found, but part of the files could not be looked at.
    Inconclusive,
    Finding {
        layer: String,
        message: String,
    },
    /// What the check of the layers found, told in the language of the person when it is shown.
    Check {
        layer: String,
        what: What,
    },
    /// Something the project says after a save (a signature that no longer holds).
    Notice(String),
    /// What two revisions differ in.
    Compared {
        removed_mm2: f64,
        added_mm2: f64,
        resolution_mm: f64,
    },
    /// The two revisions are the same, at this pixel.
    SameRevision(f64),
    /// The shapes differ by less than this pixel.
    BelowPixel(f64),
}

impl Report {
    /// The sentence, in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Report::Narrowest(w) => {
                fill(Msg::ReportNarrowest.tr(lang), &[format!("{w:.3}").as_str()])
            }
            Report::NoTracks => Msg::ReportNoTracks.tr(lang).to_string(),
            Report::Gap { gap_mm, a, b } => fill(
                Msg::ReportGap.tr(lang),
                &[
                    format!("{gap_mm:.3}").as_str(),
                    a.to_string().as_str(),
                    b.to_string().as_str(),
                ],
            ),
            Report::FewShapes => Msg::ReportFew.tr(lang).to_string(),
            Report::Pads(n) => fill(Msg::ReportPads.tr(lang), &[n.to_string().as_str()]),
            Report::NotCompared(n) => {
                fill(Msg::ReportNotCompared.tr(lang), &[n.to_string().as_str()])
            }
            Report::Lined => Msg::ReportLined.tr(lang).to_string(),
            Report::HolesInside => Msg::ReportHoles.tr(lang).to_string(),
            Report::NothingChecked => Msg::ReportNothing.tr(lang).to_string(),
            Report::Inconclusive => Msg::ReportInconclusive.tr(lang).to_string(),
            Report::Finding { layer, message } => fill(
                Msg::ReportFinding.tr(lang),
                &[layer.as_str(), message.as_str()],
            ),
            Report::Check { layer, what } => fill(
                Msg::ReportFinding.tr(lang),
                &[layer.as_str(), finding_text(what, lang).as_str()],
            ),
            Report::Notice(text) => text.clone(),
            Report::Compared {
                removed_mm2,
                added_mm2,
                resolution_mm,
            } => fill(
                Msg::CompareResult.tr(lang),
                &[
                    format!("{removed_mm2:.3}").as_str(),
                    format!("{added_mm2:.3}").as_str(),
                    format!("{resolution_mm:.3}").as_str(),
                ],
            ),
            Report::SameRevision(r) => {
                fill(Msg::CompareSame.tr(lang), &[format!("{r:.3}").as_str()])
            }
            Report::BelowPixel(r) => {
                fill(Msg::CompareBelow.tr(lang), &[format!("{r:.3}").as_str()])
            }
        }
    }

    /// Whether the line reports something wrong (the window shows it in another colour).
    pub fn is_problem(&self) -> bool {
        matches!(
            self,
            Report::Finding { .. }
                | Report::Check { .. }
                | Report::NothingChecked
                | Report::Inconclusive
                | Report::NotCompared(_)
                | Report::Notice(_)
                | Report::Compared { .. }
                | Report::BelowPixel(_)
        )
    }
}

/// The sentence of a finding of the check in a language.
fn finding_text(what: &What, lang: Lang) -> String {
    let three = |v: f64| format!("{v:.3}");
    match what {
        What::NothingToDraw => Msg::FindEmpty.tr(lang).to_string(),
        What::OffCentre {
            dx,
            dy,
            first,
            tolerance_mm,
        } => fill(
            Msg::FindOffCentre.tr(lang),
            &[
                format!("{dx:+.3}").as_str(),
                format!("{dy:+.3}").as_str(),
                first.as_str(),
                tolerance_mm.to_string().as_str(),
            ],
        ),
        What::NoHole => Msg::FindNoHole.tr(lang).to_string(),
        What::SlotOutside { w, from, to } => fill(
            Msg::FindSlotOutside.tr(lang),
            &[
                format!("{w:.2}").as_str(),
                three(from.0).as_str(),
                three(from.1).as_str(),
                three(to.0).as_str(),
                three(to.1).as_str(),
            ],
        ),
        What::HoleOutside { diameter, at } | What::HoleWithoutCopper { diameter, at } => {
            let msg = if matches!(what, What::HoleOutside { .. }) {
                Msg::FindHoleOutside
            } else {
                Msg::FindHoleBare
            };
            fill(
                msg.tr(lang),
                &[
                    format!("{diameter:.2}").as_str(),
                    three(at.0).as_str(),
                    three(at.1).as_str(),
                ],
            )
        }
    }
}

/// A layer that is open.
#[derive(Debug, Clone)]
pub struct LayerView {
    pub path: PathBuf,
    pub name: String,
    /// A drill file (its holes are drawn and checked against the copper).
    pub drill: bool,
    /// What the file or its name says the layer is.
    pub role: Role,
    /// The role the file or its name gives, to go back to when the choice of the person is taken away.
    detected_role: Role,
    /// The function a person chose for the layer.
    pub chosen: Option<Function>,
    /// The name the choice is remembered under (see [`crate::remember::key_of`]).
    key: Option<String>,
    pub scene: Scene,
    pub drawing: Drawing,
    pub rgb: (u8, u8, u8),
    /// What the attribute `.FileFunction` of the file says the layer is (`Copper L2 Inr`); none for a drill file or a file without it.
    pub function: Option<String>,
    /// The colour that the attribute `.FileFunction` gives, used when `colour_by_attribute` is on.
    pub function_rgb: Option<(u8, u8, u8)>,
    pub visible: bool,
    /// The opacity of this layer alone; the one of the parameters when there is none.
    pub opacity: Option<f64>,
    /// The file of the job of a project this layer came from.
    pub job: Option<JobFile>,
    /// What the reader warned about: the first warning of each kind and how many there were.
    pub warnings: Vec<(Diagnostic, usize)>,
    /// A number of its own, so that the picture knows when the layers are other ones.
    id: u64,
    /// The points the ruler can catch, made the first time the ruler looks at the layer.
    snaps: OnceCell<SnapIndex>,
    /// The box of the shapes, worked out once: the window asks for it at every frame.
    bounds: OnceCell<Bounds>,
}

impl LayerView {
    fn snap_index(&self) -> &SnapIndex {
        self.snaps.get_or_init(|| SnapIndex::new(&self.scene))
    }

    fn bounds(&self) -> Bounds {
        *self.bounds.get_or_init(|| self.scene.bounds())
    }
}

/// The next number of a layer.
static NEXT_LAYER: AtomicU64 = AtomicU64::new(0);

/// What a picture of the layers depends on: its size and place, the limit of the filling, and each shown layer with its opacity and colour.
#[derive(Debug, Clone, PartialEq)]
struct PictureKey {
    width: usize,
    height: usize,
    map: Map,
    fill_max_work: usize,
    layers: Vec<(u64, f64, (u8, u8, u8))>,
}

/// The picture of the layers of the window, painted again only when something it shows changes: moving the pointer or measuring does not paint the layers again, however big they are.
#[derive(Debug, Default)]
pub struct Picture {
    key: Option<PictureKey>,
    /// How many times it has been painted.
    pub painted: u64,
}

impl Picture {
    /// The new picture of an area of `width` x `height` points of the screen, each of `pixels_per_point` pixels, no side over `max_side` pixels; `None` when the last one still holds.
    /// The number beside it says how many pixels a point of the screen has in the picture.
    pub fn update(
        &mut self,
        win: &Window,
        (width, height): (f64, f64),
        pixels_per_point: f64,
        max_side: usize,
    ) -> Option<(Painted, f64)> {
        let fits = max_side as f64 / width.max(height).max(1.0);
        let ppp = pixels_per_point.min(fits);
        let size = |v: f64| ((v * ppp).ceil().max(1.0) as usize).min(max_side.max(1));
        let origin = win.viewport.to_screen(0.0, 0.0, width, height);
        let usual = win.opacity();
        let shown = || win.layers.iter().filter(|l| l.visible);
        let key = PictureKey {
            width: size(width),
            height: size(height),
            map: Map {
                x0: origin.0 * ppp,
                y0: origin.1 * ppp,
                scale: win.viewport.px_per_mm * ppp,
            },
            fill_max_work: win.settings.window_fill_max_work,
            layers: shown()
                .map(|l| (l.id, l.opacity.unwrap_or(usual), l.rgb))
                .collect(),
        };
        if self.key.as_ref() == Some(&key) {
            return None;
        }
        let layers: Vec<Paint> = shown()
            .map(|l| Paint {
                drawing: &l.drawing,
                rgb: l.rgb,
                opacity: l.opacity.unwrap_or(usual),
            })
            .collect();
        let painted = paint_layers(&layers, key.map, key.width, key.height);
        self.painted += 1;
        self.key = Some(key);
        Some((painted, ppp))
    }
}

/// The first warning of each code with the number of warnings of that code.
fn grouped(diagnostics: &[Diagnostic]) -> Vec<(Diagnostic, usize)> {
    let mut out: Vec<(Diagnostic, usize)> = Vec::new();
    for d in diagnostics {
        if d.severity == Severity::Info {
            continue;
        }
        match out.iter_mut().find(|(first, _)| first.code == d.code) {
            Some((_, n)) => *n += 1,
            None => out.push((d.clone(), 1)),
        }
    }
    out
}

/// What a person has to know about a layer before trusting it: the warnings of its reader (in the language of the person) and what of the file is not drawn exactly.
pub fn layer_warnings(layer: &LayerView, lang: Lang) -> Vec<Report> {
    let language = eh3d_parser_common::Language::from_tag(lang.code())
        .unwrap_or(eh3d_parser_common::Language::En);
    let warned = layer.warnings.iter().map(|(d, n)| {
        let text = eh3d_parser_common::localize(d, language);
        if *n > 1 {
            format!("{text} x{n}")
        } else {
            text
        }
    });
    let noted = layer.scene.notes.iter().map(|note| {
        let said = if note == crate::compose::CUT_NOT_DRAWN {
            Msg::CutNotDrawn.tr(lang)
        } else {
            note_text(note, lang)
        };
        fill(Msg::NotExact.tr(lang), &[said])
    });
    let outlined = (layer.drawing.outlined > 0).then(|| {
        fill(
            Msg::RegionsOutlined.tr(lang),
            &[layer.drawing.outlined.to_string().as_str()],
        )
    });
    warned
        .chain(noted)
        .chain(outlined)
        .map(|message| Report::Finding {
            layer: layer.name.clone(),
            message,
        })
        .collect()
}

/// Whether a layer may not be the whole of what its file means: something is not drawn as it says, or the reader doubts the file.
fn unsure(layer: &LayerView) -> bool {
    let said: Vec<Diagnostic> = layer.warnings.iter().map(|(d, _)| d.clone()).collect();
    !layer.scene.notes.is_empty() || crate::doubtful(&said)
}

/// The ruler of the window: two clicks on the selected layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RulerState {
    pub on: bool,
    pub first: Option<Snapped>,
    pub measured: Option<Measurement>,
    /// The layer the clicks were made on.
    layer: Option<usize>,
}

/// The colour `#rrggbb` as three numbers; a grey for anything else.
pub fn parse_hex(text: &str) -> (u8, u8, u8) {
    let t = text.trim();
    let digits = t.strip_prefix('#').unwrap_or("");
    if digits.len() == 6 && digits.bytes().all(|c| c.is_ascii_hexdigit()) {
        let part = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).unwrap_or(0xb0);
        (part(0), part(2), part(4))
    } else {
        (0xb0, 0xb0, 0xb0)
    }
}

/// Three numbers as `#rrggbb`.
pub fn hex(rgb: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2)
}

/// Whether a file name says it is a drill file (by its extension).
fn drill_name(name: &str) -> bool {
    name.contains('.')
        && matches!(
            name.rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "drl" | "ncd" | "xln" | "exc" | "drd"
        )
}

fn human(n: usize) -> String {
    if n >= 1_048_576 {
        format!("{} MiB", n / 1_048_576)
    } else {
        format!("{n} bytes")
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// Reads a layer the way the command line does: with the size limit (refused in the language of the person), a drill file told by its name or its header, and a layer refused when the
/// reader found errors in it (a layer drawn half is not the layer of the board).
pub fn read_layer(
    path: &Path,
    lang: Lang,
    arc_tolerance_mm: f64,
    compose: Compose,
) -> Result<LayerView, String> {
    let name = file_name(path);
    let bytes = read_file_limited(path, &InputLimits::default()).map_err(|e| match e {
        ReadError::TooLarge(InputError::TooLarge { size, limit }) => fill(
            Msg::TooLarge.tr(lang),
            &[name.as_str(), human(size).as_str(), human(limit).as_str()],
        ),
        other => format!("{name}: {other}"),
    })?;
    let drill = drill_name(&name);
    layer_from_bytes(path, name, &bytes, drill, lang, arc_tolerance_mm, compose)
}

/// The layer drawn from the bytes of a file; `drill` says that the name or the job already tell that it is a drill file.
pub fn layer_from_bytes(
    path: &Path,
    name: String,
    bytes: &[u8],
    drill: bool,
    lang: Lang,
    arc_tolerance_mm: f64,
    compose: Compose,
) -> Result<LayerView, String> {
    let text = String::from_utf8_lossy(bytes);
    let mut role = Role::Other;
    let mut function = None;
    let mut function_rgb = None;
    let (scene, drill, errors, warnings) = if drill || looks_like_drill(&text) {
        let file = eh3d_parser_excellon::parse(&text);
        let errors = file
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        (
            drill_scene(&file, arc_tolerance_mm),
            true,
            errors,
            grouped(&file.diagnostics),
        )
    } else {
        let file = eh3d_parser_gerber::parse(&text);
        role = role_of(&name, &file.attributes);
        function = attribute_label(&file.attributes);
        function_rgb = attribute_color(&file.attributes).map(parse_hex);
        let errors = file
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count();
        (
            gerber_scene(&file, &SceneOptions { arc_tolerance_mm }, &compose),
            false,
            errors,
            grouped(&file.diagnostics),
        )
    };
    if errors > 0 {
        return Err(fill(
            Msg::Incomplete.tr(lang),
            &[name.as_str(), errors.to_string().as_str()],
        ));
    }
    if scene.shapes.is_empty() {
        return Err(fill(Msg::NothingToDraw.tr(lang), &[name.as_str()]));
    }
    let drawing = Drawing::new(&scene.shapes);
    let rgb = parse_hex(default_color(&name));
    Ok(LayerView {
        path: path.to_path_buf(),
        name,
        drill,
        role,
        detected_role: role,
        chosen: None,
        key: None,
        scene,
        drawing,
        rgb,
        function,
        function_rgb,
        visible: true,
        opacity: None,
        job: None,
        warnings,
        id: NEXT_LAYER.fetch_add(1, Ordering::Relaxed),
        snaps: OnceCell::new(),
        bounds: OnceCell::new(),
    })
}

/// Puts in the place of a layer the same file read again, keeping what the person chose for it.
fn take_reading(layer: &mut LayerView, mut new: LayerView) {
    new.chosen = layer.chosen;
    new.role = layer.role;
    new.key = layer.key.take();
    new.visible = layer.visible;
    new.opacity = layer.opacity;
    *layer = new;
}

/// Whether the filling of a drawing has to be made again under a limit of the settings.
fn needs_filling(drawing: &Drawing, limit: usize) -> bool {
    limit != DEFAULT_FILL_MAX_WORK || drawing.outlined > 0
}

/// Fills the regions of a layer within the limit of the settings.
fn fill_within(layer: &mut LayerView, limit: usize) {
    if needs_filling(&layer.drawing, limit) {
        layer.drawing = Drawing::with_limit(&layer.scene.shapes, limit);
    }
}

/// A file asked of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// A layer, a drill file, a project or a configuration file.
    Add(PathBuf),
    /// A newer revision of the selected layer.
    Compare(PathBuf),
}

impl Request {
    fn path(&self) -> &Path {
        match self {
            Request::Add(p) | Request::Compare(p) => p,
        }
    }
}

/// A reading of files with all it needs, so that it can be done away from the thread of the screen. It does not touch the window: [`Window::finish`] takes what it read.
pub struct Job {
    work: Work,
    lang: Lang,
    arc_tolerance_mm: f64,
    compose: Compose,
    fill_max_work: usize,
}

enum Work {
    Layer(PathBuf),
    Project(PathBuf),
    Compare {
        path: PathBuf,
        old: u64,
        shapes: Vec<Shape>,
        before: Status,
    },
    Settings {
        path: PathBuf,
        /// The layers are composed in another way, so their files are read again.
        again: bool,
        layers: Vec<Source>,
    },
}

/// What a reading after new settings needs of an open layer.
struct Source {
    id: u64,
    path: PathBuf,
    job: Option<JobFile>,
    /// The shapes, when the filling of the open drawing has to be made again.
    refill: Option<Vec<Shape>>,
}

/// What a [`Job`] read.
pub struct Done(Outcome);

enum Outcome {
    Layer {
        path: PathBuf,
        read: Result<Box<LayerView>, String>,
    },
    Project {
        path: PathBuf,
        /// The layers, and whether the result kept in the project is out of date.
        read: Result<(Vec<LayerView>, bool), String>,
    },
    Compare {
        old: u64,
        before: Status,
        read: Result<(Box<LayerView>, Difference), String>,
    },
    Settings {
        path: PathBuf,
        again: bool,
        layers: Vec<Refreshed>,
    },
}

struct Refreshed {
    id: u64,
    read: Option<Result<Box<LayerView>, String>>,
    drawing: Option<Drawing>,
}

/// What a request needs after the window looked at it.
pub enum Step {
    /// Nothing is left to read; whether the request was taken.
    Finished(bool),
    Read(Box<Job>),
}

impl Job {
    /// Reads the files. This is the slow part.
    pub fn run(self) -> Done {
        let (lang, arc, compose) = (self.lang, self.arc_tolerance_mm, self.compose);
        let limit = self.fill_max_work;
        let filled = |mut layer: LayerView| {
            fill_within(&mut layer, limit);
            layer
        };
        Done(match self.work {
            Work::Layer(path) => {
                let read = read_layer(&path, lang, arc, compose).map(|l| Box::new(filled(l)));
                Outcome::Layer { path, read }
            }
            Work::Project(path) => {
                let kinds = [
                    "copper",
                    "solder_mask",
                    "silkscreen",
                    "paste",
                    "outline",
                    "drill",
                ];
                let read = eh3dfile::read_job(&path, &kinds).and_then(|job| {
                    let layers = job
                        .iter()
                        .map(|f| job_layer(f, lang, arc, compose).map(filled))
                        .collect::<Result<Vec<_>, _>>()?;
                    let state = eh3dfile::state(&eh3dfile::KIT, &path)?;
                    Ok((layers, state.out_of_date))
                });
                Outcome::Project { path, read }
            }
            Work::Compare {
                path,
                old,
                shapes,
                before,
            } => {
                let read = read_layer(&path, lang, arc, compose).and_then(|new| {
                    let difference = compare(&shapes, &new.scene.shapes, DEFAULT_RESOLUTION_MM)?;
                    Ok((Box::new(new), difference))
                });
                Outcome::Compare { old, before, read }
            }
            Work::Settings {
                path,
                again,
                layers,
            } => {
                let layers = layers
                    .into_iter()
                    .map(|source| {
                        let read = again.then(|| {
                            match &source.job {
                                Some(job) => job_layer(job, lang, arc, compose),
                                None => read_layer(&source.path, lang, arc, compose),
                            }
                            .map(|l| Box::new(filled(l)))
                        });
                        // a layer that stays as it was read still has its filling made under the new limit
                        let drawing = source
                            .refill
                            .filter(|_| !matches!(read, Some(Ok(_))))
                            .map(|shapes| Drawing::with_limit(&shapes, limit));
                        Refreshed {
                            id: source.id,
                            read,
                            drawing,
                        }
                    })
                    .collect();
                Outcome::Settings {
                    path,
                    again,
                    layers,
                }
            }
        })
    }
}

/// Reads the files asked of a window one after another, each one on a thread of its own, so that the window answers while a big file is read.
#[derive(Default)]
pub struct Loader {
    waiting: VecDeque<Request>,
    running: Option<(Request, Receiver<Done>)>,
}

impl Loader {
    /// Puts a file in the line.
    pub fn ask(&mut self, request: Request) {
        self.waiting.push_back(request);
    }

    /// Whether something is still to be read or taken.
    pub fn busy(&self) -> bool {
        self.running.is_some() || !self.waiting.is_empty()
    }

    /// Gives the window what has been read and starts the next reading, without waiting. The answer is each request that ended, with whether it was taken.
    pub fn poll(&mut self, window: &mut Window) -> Vec<(Request, bool)> {
        let mut ended = Vec::new();
        if let Some((request, receiver)) = self.running.take() {
            match receiver.try_recv() {
                Ok(done) => ended.push((request, window.finish(done))),
                Err(TryRecvError::Empty) => {
                    self.running = Some((request, receiver));
                    return ended;
                }
                // the reading stopped without an answer
                Err(TryRecvError::Disconnected) => {
                    window.status = Status::Failed(file_name(request.path()));
                    ended.push((request, false));
                }
            }
        }
        while self.running.is_none() {
            let Some(request) = self.waiting.pop_front() else {
                break;
            };
            match window.start(request.clone()) {
                Step::Finished(taken) => ended.push((request, taken)),
                Step::Read(job) => {
                    let name = file_name(request.path());
                    let (sender, receiver) = channel();
                    let spawned =
                        std::thread::Builder::new()
                            .name("read".into())
                            .spawn(move || {
                                // the window may be gone by now
                                let _ = sender.send(job.run());
                            });
                    match spawned {
                        Ok(_) => {
                            window.status = Status::Reading { name };
                            self.running = Some((request, receiver));
                        }
                        Err(e) => {
                            window.status = Status::Failed(format!("{name}: {e}"));
                            ended.push((request, false));
                        }
                    }
                }
            }
        }
        ended
    }
}

/// The name a layer of a job is coloured by: its own when its extension says what it is, or one that says what the job says it is.
fn colour_name<'a>(name: &'a str, kind: &str) -> &'a str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if name.contains('.') && !matches!(ext.as_str(), "gbr" | "ger" | "pho" | "art") {
        return name;
    }
    match kind {
        "copper" => "layer.gtl",
        "solder_mask" => "layer.gts",
        "silkscreen" => "layer.gto",
        "paste" => "layer.gtp",
        "outline" => "layer.gko",
        "drill" => "layer.drl",
        _ => name,
    }
}

/// The layer of a file of a job.
pub fn job_layer(
    file: &JobFile,
    lang: Lang,
    arc_tolerance_mm: f64,
    compose: Compose,
) -> Result<LayerView, String> {
    let name = file.file_name().to_string();
    let drill = file.kind == "drill" || drill_name(&name);
    let rgb = parse_hex(default_color(colour_name(&name, &file.kind)));
    let mut layer = layer_from_bytes(
        Path::new(&file.rel),
        name,
        &file.bytes,
        drill,
        lang,
        arc_tolerance_mm,
        compose,
    )?;
    layer.rgb = rgb;
    layer.job = Some(file.clone());
    Ok(layer)
}

/// A layer as the SVG picture draws it, with its own opacity or the usual one.
fn picture(l: &LayerView, usual: f64) -> SvgLayer {
    SvgLayer {
        name: l.name.clone(),
        scene: l.scene.clone(),
        color: hex(l.rgb),
        opacity: l.opacity.unwrap_or(usual),
    }
}

/// The window.
pub struct Window {
    pub lang: Lang,
    pub fields: Vec<Field>,
    pub layers: Vec<LayerView>,
    /// The layer that measuring works on.
    pub selected: Option<usize>,
    pub report: Vec<Report>,
    pub status: Status,
    pub viewport: Viewport,
    /// The values read from a configuration file (`gerberview.cfg`).
    pub settings: Settings,
    /// The project whose job is open.
    pub project: Option<PathBuf>,
    pub ruler: RulerState,
    /// The shapes the last measure points at, as (layer, shape): the narrowest track and the two shapes of the smallest gap. The picture draws them in the colour of the accent.
    pub highlight: Vec<(usize, usize)>,
    /// The comparison that is shown in place of the layers.
    pub comparison: Option<Comparison>,
    /// The file where the functions chosen by hand are remembered (see [`crate::remember`]); with none, the default, nothing is read or written.
    pub memory: Option<PathBuf>,
    /// The picture that was there when it was last asked for: asked for again, it is written over.
    replace_asked: Option<PathBuf>,
}

/// Two revisions compared.
#[derive(Debug, Clone)]
pub struct Comparison {
    /// The number of the newer file, its own, so that the screen knows when to make its picture again.
    pub serial: u64,
    pub difference: Difference,
}

impl Window {
    pub fn new(lang: Lang) -> Window {
        Window {
            lang,
            fields: default_fields(),
            layers: Vec::new(),
            selected: None,
            report: Vec::new(),
            status: Status::Ready,
            viewport: Viewport::default(),
            settings: Settings::default(),
            project: None,
            ruler: RulerState::default(),
            highlight: Vec::new(),
            comparison: None,
            memory: None,
            replace_asked: None,
        }
    }

    /// Gives a layer that was just read, kept under `key`, the function that was chosen for it before, if it still makes sense; the answer is what has to be said about it. A choice
    /// that no longer makes sense is forgotten and the layer stays as its file says.
    fn recall(&self, layer: &mut LayerView, key: Option<String>) -> Option<Report> {
        layer.key = key;
        let (memory, key) = (self.memory.as_deref()?, layer.key.as_deref()?);
        let Ok(choices) = remember::load(memory) else {
            return Some(Report::Notice(
                Msg::FunctionsDamaged.tr(self.lang).to_string(),
            ));
        };
        let choice = choices.into_iter().find(|c| c.key == key)?;
        if layer.drill || choice.said != remember::said(layer.function.as_deref()) {
            // a failure to forget it only means that this is said again the next time
            let _ = remember::store(memory, key, "", None);
            return Some(Report::Notice(fill(
                Msg::FunctionDropped.tr(self.lang),
                &[layer.name.as_str()],
            )));
        }
        layer.chosen = Some(choice.function);
        layer.role = choice.function.role();
        None
    }

    /// The values typed in the parameters. A value that is not valid says which parameter it is.
    pub fn values(&self) -> Result<Values, Status> {
        let mut v = Values {
            opacity: 0.85,
            margin_mm: 2.0,
            tolerance_mm: 0.5,
            arc_tolerance_mm: 0.005,
        };
        for f in &self.fields {
            let bad = |why: BadWhy| Status::BadValue {
                label: f.label,
                why,
            };
            let n = f
                .text
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| bad(BadWhy::NotANumber(f.text.trim().to_string())))?;
            let (lo, hi) = match f.key {
                "opacity" => (0.0, 1.0),
                "margin" | "tolerance" => (0.0, 1.0e6),
                _ => (0.0001, 1.0),
            };
            if !(lo..=hi).contains(&n) {
                return Err(bad(BadWhy::OutOfRange { n, lo, hi }));
            }
            match f.key {
                "opacity" => v.opacity = n,
                "margin" => v.margin_mm = n,
                "tolerance" => v.tolerance_mm = n,
                _ => v.arc_tolerance_mm = n,
            }
        }
        Ok(v)
    }

    /// The opacity to draw with: the one typed, or the usual one while the text is not a valid number.
    pub fn opacity(&self) -> f64 {
        self.values().map_or(0.85, |v| v.opacity)
    }

    /// Changes the text of a parameter.
    pub fn set_field(&mut self, index: usize, text: String) {
        if let Some(f) = self.fields.get_mut(index) {
            f.text = text;
        }
    }

    /// The box of the picture: every layer that is shown.
    fn extent(&self) -> Option<((f64, f64), (f64, f64))> {
        let mut lo = (f64::INFINITY, f64::INFINITY);
        let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for l in self.layers.iter().filter(|l| l.visible) {
            if let Some((a, b)) = l.drawing.extent() {
                lo = (lo.0.min(a.0), lo.1.min(a.1));
                hi = (hi.0.max(b.0), hi.1.max(b.1));
            }
        }
        (lo.0 <= hi.0 && lo.1 <= hi.1).then_some((lo, hi))
    }

    /// Shows every layer that is shown in a picture of this size.
    pub fn fit(&mut self, width_px: f64, height_px: f64) {
        if let Some((lo, hi)) = self.extent() {
            self.viewport = Viewport::fit(lo, hi, width_px, height_px, 24.0);
        }
    }

    /// Adds a layer or a drill file. The layers that are open stay as they are when it cannot be read. A project of the suite (`.eh3d`) opens the layers of its job, and a configuration file
    /// (`.cfg`) gives the settings. The file is read before this returns: the screen asks through a [`Loader`] instead.
    pub fn add_layer(&mut self, path: &Path) -> bool {
        self.perform(Request::Add(path.to_path_buf()))
    }

    fn perform(&mut self, request: Request) -> bool {
        let step = self.start(request);
        self.complete(step)
    }

    fn complete(&mut self, step: Step) -> bool {
        match step {
            Step::Finished(taken) => taken,
            Step::Read(job) => self.finish(job.run()),
        }
    }

    /// Looks at a request without reading the files it names: either it is over, or there is a [`Job`] whose result goes to [`Window::finish`].
    pub fn start(&mut self, request: Request) -> Step {
        match request {
            Request::Add(path) if eh3dfile::is_project(&path) => {
                self.start_reading(Work::Project(path))
            }
            Request::Add(path)
                if path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("cfg")) =>
            {
                self.start_settings(&path)
            }
            Request::Add(path) => self.start_reading(Work::Layer(path)),
            Request::Compare(path) => {
                let Some(old) = self.selected.and_then(|s| self.layers.get(s)) else {
                    self.status = Status::NoLayer;
                    return Step::Finished(false);
                };
                let work = Work::Compare {
                    path,
                    old: old.id,
                    shapes: old.scene.shapes.clone(),
                    before: self.status.clone(),
                };
                self.start_reading(work)
            }
        }
    }

    /// A job for a piece of work, unless a parameter it depends on is not valid.
    fn start_reading(&mut self, work: Work) -> Step {
        match self.values() {
            Ok(v) => Step::Read(Box::new(self.job(work, v.arc_tolerance_mm))),
            Err(st) => {
                self.status = st;
                Step::Finished(false)
            }
        }
    }

    fn job(&self, work: Work, arc_tolerance_mm: f64) -> Job {
        Job {
            work,
            lang: self.lang,
            arc_tolerance_mm,
            compose: self.settings.compose(),
            fill_max_work: self.settings.window_fill_max_work,
        }
    }

    /// Takes what a job read into the window. Says whether it was taken.
    pub fn finish(&mut self, done: Done) -> bool {
        match done.0 {
            Outcome::Layer { path, read } => self.finish_layer(&path, read),
            Outcome::Project { path, read } => self.finish_project(&path, read),
            Outcome::Compare { old, before, read } => self.finish_compare(old, before, read),
            Outcome::Settings {
                path,
                again,
                layers,
            } => self.finish_settings(&path, again, layers),
        }
    }

    fn finish_layer(&mut self, path: &Path, read: Result<Box<LayerView>, String>) -> bool {
        match read {
            Ok(layer) => {
                let mut layer = *layer;
                let told = self.recall(&mut layer, remember::key_of(path, None));
                self.apply_colour(&mut layer);
                let b = layer.scene.bounds();
                self.status = Status::Opened {
                    name: layer.name.clone(),
                    shapes: layer.scene.shapes.len(),
                    width_mm: b.width(),
                    height_mm: b.height(),
                };
                let mut warnings = layer_warnings(&layer, self.lang);
                warnings.splice(0..0, told);
                self.layers.push(layer);
                self.selected = Some(self.layers.len() - 1);
                self.report = warnings;
                self.highlight.clear();
                self.comparison = None;
                self.clear_ruler();
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Says what a layer is, or (with none) goes back to what its file says: its colour and its role in `check` follow. A drill file has no other function.
    pub fn set_function(&mut self, index: usize, function: Option<Function>) -> bool {
        if self.layers.get(index).is_none_or(|l| l.drill) {
            return false;
        }
        let mut layer = self.layers.remove(index);
        layer.chosen = function;
        layer.role = function.map_or(layer.detected_role, Function::role);
        self.apply_settings(&mut layer);
        self.report.clear();
        if let (Some(memory), Some(key)) = (self.memory.as_deref(), layer.key.as_deref()) {
            let said = remember::said(layer.function.as_deref());
            if let Err(why) = remember::store(memory, key, &said, function) {
                let text = fill(Msg::FunctionNotKept.tr(self.lang), &[why.as_str()]);
                self.report.push(Report::Notice(text));
            }
        }
        self.layers.insert(index, layer);
        true
    }

    /// Compares the selected layer (the old revision) with a file (the new one). The layers that are open do not change.
    pub fn compare_with(&mut self, path: &Path) -> bool {
        self.perform(Request::Compare(path.to_path_buf()))
    }

    fn finish_compare(
        &mut self,
        old: u64,
        before: Status,
        read: Result<(Box<LayerView>, Difference), String>,
    ) -> bool {
        if matches!(self.status, Status::Reading { .. }) {
            self.status = before;
        }
        let (new, difference) = match read {
            Ok(pair) => pair,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        // the layer may have been taken out while the file was read
        let Some(old) = self.layers.iter().find(|l| l.id == old) else {
            return false;
        };
        let resolution_mm = difference.resolution_mm;
        let first = if difference.is_same() {
            Report::SameRevision(resolution_mm)
        } else if difference.removed == 0 && difference.added == 0 {
            Report::BelowPixel(resolution_mm)
        } else {
            Report::Compared {
                removed_mm2: difference.removed_mm2(),
                added_mm2: difference.added_mm2(),
                resolution_mm,
            }
        };
        let mut report = vec![first];
        report.extend(layer_warnings(old, self.lang));
        report.extend(layer_warnings(&new, self.lang));
        // nothing found in files that are not drawn as they say, or that may be cut short, proves nothing
        if difference.is_same() && (unsure(old) || unsure(&new)) {
            report.push(Report::Inconclusive);
        }
        self.report = report;
        self.highlight.clear();
        self.comparison = Some(Comparison {
            serial: new.id,
            difference,
        });
        true
    }

    /// Gives a layer what the settings say: the colour of its attribute `.FileFunction` (or, with `colour_by_attribute` off or no attribute, the colour of its name) and the filling
    /// of its regions within `window_fill_max_work`.
    fn apply_settings(&self, layer: &mut LayerView) {
        self.apply_colour(layer);
        fill_within(layer, self.settings.window_fill_max_work);
    }

    fn apply_colour(&self, layer: &mut LayerView) {
        let by_name = match &layer.job {
            Some(job) => colour_name(&layer.name, &job.kind),
            None => layer.name.as_str(),
        };
        layer.rgb = match layer.chosen {
            Some(function) => parse_hex(function.colour()),
            None => layer
                .function_rgb
                .filter(|_| self.settings.colour_by_attribute)
                .unwrap_or_else(|| parse_hex(default_color(by_name))),
        };
    }

    /// Takes a layer out.
    pub fn remove_layer(&mut self, index: usize) {
        if index < self.layers.len() {
            self.layers.remove(index);
            self.comparison = None;
            self.report.clear();
            self.highlight.clear();
            self.clear_ruler();
            let last = self.layers.len().saturating_sub(1);
            self.selected = if self.layers.is_empty() {
                None
            } else {
                self.selected
                    .map(|s| if s > index { s - 1 } else { s.min(last) })
            };
        }
    }

    /// Reads the settings of a configuration file; the opacity of the parameters takes the one of the file.
    pub fn load_settings(&mut self, path: &Path) -> bool {
        let step = self.start_settings(path);
        self.complete(step)
    }

    /// Takes the settings of a file at once (it is small); what has to be done again on the open layers because of them is the job.
    fn start_settings(&mut self, path: &Path) -> Step {
        let settings = match Settings::load(path) {
            Ok(settings) => settings,
            Err(why) => {
                self.status = Status::Failed(why);
                return Step::Finished(false);
            }
        };
        if let Some(field) = self.fields.iter_mut().find(|f| f.key == "opacity") {
            field.text = settings.default_opacity.to_string();
        }
        let composed_before = self.settings.compose();
        self.settings = settings;
        self.set_unit(self.settings.unit);
        let again = self.settings.compose() != composed_before;
        let limit = self.settings.window_fill_max_work;
        let layers: Vec<Source> = self
            .layers
            .iter()
            .map(|l| Source {
                id: l.id,
                path: l.path.clone(),
                job: l.job.clone(),
                refill: needs_filling(&l.drawing, limit).then(|| l.scene.shapes.clone()),
            })
            .collect();
        let slow = !layers.is_empty() && (again || layers.iter().any(|s| s.refill.is_some()));
        let arc = self.values().map_or(0.005, |v| v.arc_tolerance_mm);
        let job = self.job(
            Work::Settings {
                path: path.to_path_buf(),
                again,
                layers,
            },
            arc,
        );
        if slow {
            Step::Read(Box::new(job))
        } else {
            Step::Finished(self.finish(job.run()))
        }
    }

    fn finish_settings(&mut self, path: &Path, again: bool, refreshed: Vec<Refreshed>) -> bool {
        let mut told = Vec::new();
        let mut layers = std::mem::take(&mut self.layers);
        for done in refreshed {
            // a layer taken out while its file was read does not come back
            let Some(layer) = layers.iter_mut().find(|l| l.id == done.id) else {
                continue;
            };
            // the shapes of a layer depend on how it is composed: it is read again, or said when it cannot be
            match done.read {
                Some(Ok(new)) => take_reading(layer, *new),
                Some(Err(why)) => told.push(Report::Finding {
                    layer: layer.name.clone(),
                    message: why,
                }),
                None => {}
            }
            if let Some(drawing) = done.drawing {
                layer.drawing = drawing;
            }
        }
        for layer in &mut layers {
            self.apply_colour(layer);
        }
        self.layers = layers;
        if again {
            told.extend(self.all_warnings());
            self.report = told;
            self.highlight.clear();
            self.comparison = None;
            self.clear_ruler();
        }
        self.status = Status::SettingsLoaded {
            name: file_name(path),
        };
        true
    }

    /// Opens the layers of the job of a project (the branch `manufacturing/`) in place of the ones that are open, and says when the result kept in the project is out of date. Nothing
    /// changes when a layer cannot be drawn.
    pub fn open_project(&mut self, path: &Path) -> bool {
        let step = self.start_reading(Work::Project(path.to_path_buf()));
        self.complete(step)
    }

    fn finish_project(
        &mut self,
        path: &Path,
        read: Result<(Vec<LayerView>, bool), String>,
    ) -> bool {
        let name = file_name(path);
        match read {
            Ok((layers, _)) if layers.is_empty() => {
                self.status =
                    Status::Failed(fill(Msg::NothingToDraw.tr(self.lang), &[name.as_str()]));
                false
            }
            Ok((mut layers, out_of_date)) => {
                let mut told: Vec<Report> = Vec::new();
                for layer in &mut layers {
                    let inside = layer.job.as_ref().map(|j| j.rel.clone());
                    let key = remember::key_of(path, inside.as_deref());
                    if let Some(notice) = self.recall(layer, key) {
                        // a damaged file of choices is said once, not for every layer
                        if !told.contains(&notice) {
                            told.push(notice);
                        }
                    }
                    self.apply_colour(layer);
                }
                let count = layers.len();
                self.layers = layers;
                self.selected = Some(count - 1);
                self.project = Some(path.to_path_buf());
                self.comparison = None;
                told.extend(self.all_warnings());
                self.report = told;
                self.highlight.clear();
                self.clear_ruler();
                self.status = if out_of_date {
                    Status::ProjectStale { name }
                } else {
                    Status::ProjectOpened {
                        name,
                        layers: count,
                    }
                };
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Keeps the picture of the shown layers of the job in the branch `gerberviewer/` of the open project, with the reference to the job it was made from.
    pub fn save_project(&mut self) -> bool {
        let Some(project) = self.project.clone() else {
            self.status = Status::NoProject;
            return false;
        };
        let values = match self.values() {
            Ok(v) => v,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        let shown: Vec<&LayerView> = self
            .layers
            .iter()
            .filter(|l| l.visible && l.job.is_some())
            .collect();
        if shown.is_empty() {
            self.status = Status::NoLayer;
            return false;
        }
        let inputs: Vec<JobFile> = shown.iter().filter_map(|l| l.job.clone()).collect();
        // what the picture does not show goes with it
        let mut said = Vec::new();
        for l in self.layers.iter().filter(|l| l.job.is_some()) {
            if !l.visible {
                said.push(format!("{}: hidden, not in the picture", l.name));
                continue;
            }
            let doubts: Vec<Diagnostic> = l.warnings.iter().map(|(d, _)| d.clone()).collect();
            if crate::doubtful(&doubts) {
                said.push(format!("{}: may be cut short or in other units", l.name));
            }
            said.extend(l.scene.notes.iter().map(|n| format!("{}: {n}", l.name)));
        }
        let pictures: Vec<SvgLayer> = shown.iter().map(|l| picture(l, values.opacity)).collect();
        let svg = render(&pictures, values.margin_mm).into_bytes();
        match eh3dfile::save_result(
            &eh3dfile::KIT,
            &project,
            &inputs,
            &eh3dfile::results(svg, &said),
        ) {
            Ok(notices) => {
                self.report = notices.into_iter().map(Report::Notice).collect();
                self.highlight.clear();
                let warnings = self.all_warnings();
                self.report.extend(warnings);
                self.status = Status::ProjectSaved {
                    name: file_name(&project),
                };
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// The warnings of every layer that is open.
    fn all_warnings(&self) -> Vec<Report> {
        self.layers
            .iter()
            .flat_map(|l| layer_warnings(l, self.lang))
            .collect()
    }

    /// The opacity a layer is drawn with: its own, or the one of the parameters.
    pub fn opacity_of(&self, index: usize) -> f64 {
        self.layers
            .get(index)
            .and_then(|l| l.opacity)
            .unwrap_or_else(|| self.opacity())
    }

    /// Gives a layer its own opacity; a value outside 0 to 1 is refused and the layer stays as it was.
    pub fn set_layer_opacity(&mut self, index: usize, opacity: f64) -> bool {
        match self.layers.get_mut(index) {
            Some(layer) if opacity.is_finite() && (0.0..=1.0).contains(&opacity) => {
                layer.opacity = Some(opacity);
                true
            }
            _ => false,
        }
    }

    /// Moves a layer to another place of the stack (0 is drawn first, under the others); the selection follows its layer.
    pub fn move_layer(&mut self, from: usize, to: usize) -> bool {
        let n = self.layers.len();
        if from >= n || to >= n || from == to {
            return false;
        }
        let layer = self.layers.remove(from);
        self.layers.insert(to, layer);
        self.comparison = None;
        self.selected = self.selected.map(|s| {
            if s == from {
                to
            } else if from < s && s <= to {
                s - 1
            } else if to <= s && s < from {
                s + 1
            } else {
                s
            }
        });
        self.report.clear();
        self.highlight.clear();
        self.clear_ruler();
        true
    }

    /// What is odd about the stack as it is drawn: a shown layer that can hardly be seen, or one that a solid layer above may hide.
    pub fn stack_warnings(&self) -> Vec<String> {
        let mut stack = Stack::new(&self.settings);
        let mut bounds = Vec::new();
        for (i, l) in self.layers.iter().enumerate() {
            let layer = StackLayer {
                name: l.name.clone(),
                rgb: [l.rgb.0, l.rgb.1, l.rgb.2],
                opacity: self.opacity_of(i),
                visible: l.visible,
            };
            if stack.push(layer).is_err() {
                break;
            }
            bounds.push(l.bounds());
        }
        let name = |i: usize| self.layers.get(i).map_or("", |l| l.name.as_str());
        stack
            .warnings(&bounds, &self.settings)
            .unwrap_or_default()
            .into_iter()
            .map(|w| match w {
                Warning::AlmostInvisible { layer, .. } => {
                    fill(Msg::WarnInvisible.tr(self.lang), &[name(layer)])
                }
                Warning::MayBeHidden { layer, by } => {
                    fill(Msg::WarnHidden.tr(self.lang), &[name(layer), name(by)])
                }
            })
            .collect()
    }

    /// Switches the ruler on or off; a measure that was there goes.
    pub fn set_ruler(&mut self, on: bool) {
        self.ruler = RulerState {
            on,
            ..RulerState::default()
        };
    }

    fn clear_ruler(&mut self) {
        self.set_ruler(self.ruler.on);
    }

    /// The unit the ruler writes in; a measure that is there is written again.
    pub fn set_unit(&mut self, unit: Unit) {
        self.settings.unit = unit;
        if let Some(m) = self.ruler.measured.take() {
            self.ruler.measured = Some(measure_points(m.from, m.to, unit));
        }
    }

    /// A click of the ruler at a point of the board in millimetres: the first one starts a measure, the second one ends it. The point is caught by the pad or vertex of the selected layer
    /// that is within the snap tolerance. Says whether the click was taken.
    pub fn ruler_click(&mut self, at: (f64, f64)) -> bool {
        if !self.ruler.on {
            return false;
        }
        let Some((index, layer)) = self
            .selected
            .and_then(|s| self.layers.get(s).map(|l| (s, l)))
        else {
            self.status = Status::NoLayer;
            return false;
        };
        let point = match layer.snap_index().snap(&layer.scene, at, &self.settings) {
            Ok(p) => p,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let open = self.ruler.measured.is_none() && self.ruler.layer == Some(index);
        match self.ruler.first.clone() {
            Some(from) if open => {
                self.ruler.measured = Some(measure_points(from, point, self.settings.unit));
            }
            _ => {
                self.ruler.first = Some(point);
                self.ruler.measured = None;
                self.ruler.layer = Some(index);
            }
        }
        true
    }

    /// What a click at `at` would catch, and the measure it would end when the first point is there; nothing while the ruler is off or no layer is selected.
    pub fn ruler_hover(&self, at: (f64, f64)) -> Option<(Snapped, Option<Measurement>)> {
        if !self.ruler.on {
            return None;
        }
        let index = self.selected?;
        let layer = self.layers.get(index)?;
        let point = layer
            .snap_index()
            .snap(&layer.scene, at, &self.settings)
            .ok()?;
        let open = self.ruler.measured.is_none() && self.ruler.layer == Some(index);
        let measure = self
            .ruler
            .first
            .clone()
            .filter(|_| open)
            .map(|from| measure_points(from, point.clone(), self.settings.unit));
        Some((point, measure))
    }

    /// The pads and tracks the ruler has caught, as (layer, shape). A region is not marked: the whole pour would light up for one of its corners.
    pub fn ruler_marks(&self) -> Vec<(usize, usize)> {
        let Some((index, layer)) = self
            .ruler
            .layer
            .and_then(|i| self.layers.get(i).map(|l| (i, l)))
        else {
            return Vec::new();
        };
        let second = self.ruler.measured.as_ref().map(|m| &m.to);
        self.ruler
            .first
            .iter()
            .chain(second)
            .filter_map(|p| p.shape)
            .filter(|&n| !matches!(layer.scene.shapes.get(n), None | Some(Shape::Region { .. })))
            .map(|n| (index, n))
            .collect()
    }

    /// Forgets the points of the ruler and leaves it on. Says whether there was any.
    pub fn ruler_cancel(&mut self) -> bool {
        let had = self.ruler.first.is_some();
        self.clear_ruler();
        had
    }

    /// What the ruler says, in the language of the person; nothing while it is off.
    pub fn ruler_lines(&self) -> Vec<String> {
        let lang = self.lang;
        if !self.ruler.on {
            return Vec::new();
        }
        let at = |p: &Snapped| {
            let kind = match p.kind {
                SnapKind::Free => Msg::SnapFree,
                SnapKind::PadCentre => Msg::SnapPad,
                SnapKind::Vertex => Msg::SnapVertex,
            };
            let unit = self.settings.unit;
            fill(
                Msg::RulerAt.tr(lang),
                &[
                    format!("{:.3}", unit.from_mm(p.point.0)).as_str(),
                    format!("{:.3}", unit.from_mm(p.point.1)).as_str(),
                    kind.tr(lang),
                ],
            )
        };
        match (&self.ruler.first, &self.ruler.measured) {
            (_, Some(m)) => vec![
                at(&m.from),
                at(&m.to),
                fill(
                    Msg::RulerResult.tr(lang),
                    &[
                        format!("{:.4}", m.distance).as_str(),
                        m.unit.label(),
                        format!("{:+.4}", m.dx).as_str(),
                        format!("{:+.4}", m.dy).as_str(),
                        format!("{:.2}", m.angle_deg).as_str(),
                    ],
                ),
            ],
            (Some(first), None) => vec![at(first), Msg::RulerSecond.tr(lang).to_string()],
            (None, None) => vec![Msg::RulerFirst.tr(lang).to_string()],
        }
    }

    /// The narrowest track, the smallest gap and the number of pads of the selected layer.
    pub fn measure(&mut self) -> bool {
        let Some(layer) = self.selected.and_then(|s| self.layers.get(s)) else {
            self.status = Status::NoLayer;
            return false;
        };
        let scene = &layer.scene;
        let index = self.selected.unwrap_or(0);
        let mut marked = Vec::new();
        let mut out = vec![match narrowest_track(scene) {
            Some((w, shape)) => {
                marked.push((index, shape));
                Report::Narrowest(w)
            }
            None => Report::NoTracks,
        }];
        match min_clearance(scene) {
            Ok(Some((gap_mm, a, b))) => {
                marked.push((index, a));
                marked.push((index, b));
                out.push(Report::Gap { gap_mm, a, b });
            }
            Ok(None) => out.push(Report::FewShapes),
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        }
        out.push(Report::Pads(pad_centres(scene).len()));
        let left = scene
            .shapes
            .iter()
            .filter(|s| !matches!(s, Shape::Disc { .. } | Shape::Stroke { .. }))
            .count();
        if left > 0 {
            out.push(Report::NotCompared(left));
        }
        out.extend(layer_warnings(layer, self.lang));
        self.report = out;
        self.highlight = marked;
        true
    }

    /// Do the layers line up, and are the holes inside the copper? (as `check` of the command line)
    pub fn check(&mut self) -> bool {
        if self.layers.is_empty() {
            self.status = Status::NoLayer;
            return false;
        }
        let tolerance = match self.values() {
            Ok(v) => v.tolerance_mm,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        let boxes: Vec<(String, Bounds)> = self
            .layers
            .iter()
            .filter(|l| !l.drill)
            .map(|l| (l.name.clone(), l.scene.bounds()))
            .collect();
        let mut findings = compare_boxes(&boxes, tolerance);
        findings.extend(all_empty(&boxes));
        for holes in self.layers.iter().filter(|l| l.drill) {
            findings.extend(no_holes(&holes.scene, &holes.name));
        }
        let mut holes_checked = false;
        let layers: Vec<&LayerView> = self.layers.iter().filter(|l| !l.drill).collect();
        let roles: Vec<Role> = layers.iter().map(|l| l.role).collect();
        if let Some(i) = copper_index(&roles, self.settings.copper_layer_by_role) {
            let copper = layers[i];
            // the layer the holes are held against first, then every other copper layer
            let mut coppers: Vec<&Scene> = vec![&copper.scene];
            coppers.extend(
                layers
                    .iter()
                    .enumerate()
                    .filter(|(n, l)| *n != i && l.role == Role::Copper)
                    .map(|(_, l)| &l.scene),
            );
            for holes in self.layers.iter().filter(|l| l.drill) {
                holes_checked = true;
                findings.extend(holes_outside(&copper.scene, &holes.scene, &holes.name));
                findings.extend(slots_outside(&copper.scene, &holes.scene, &holes.name));
                if self.settings.holes_need_copper {
                    findings.extend(holes_without_copper(&coppers, &holes.scene, &holes.name));
                }
            }
        }
        // a layer that is not drawn as its file says, or whose file may be cut short, proves nothing about the others
        let lossy = self.layers.iter().any(unsure);
        let holes_left = !holes_checked && self.layers.iter().any(|l| l.drill);
        let mut out = Vec::new();
        if findings.is_empty() {
            if !lossy {
                if boxes.len() >= 2 {
                    out.push(Report::Lined);
                }
                if holes_checked {
                    out.push(Report::HolesInside);
                }
                if out.is_empty() {
                    out.push(Report::NothingChecked);
                }
            }
            if lossy || (holes_left && !out.contains(&Report::NothingChecked)) {
                out.push(Report::Inconclusive);
            }
        } else {
            out.extend(findings.into_iter().map(|f| Report::Check {
                layer: f.layer,
                what: f.what,
            }));
        }
        out.extend(self.all_warnings());
        self.report = out;
        self.highlight.clear();
        true
    }

    /// The name suggested for the picture: `layers.svg` in the folder of the first layer.
    pub fn suggested_output(&self) -> Option<PathBuf> {
        self.layers
            .first()
            .map(|l| l.path.with_file_name("layers.svg"))
    }

    /// Writes the layers that are shown as one SVG picture, with the opacity and the margin of the parameters.
    pub fn export(&mut self, out: &Path) -> bool {
        let values = match self.values() {
            Ok(v) => v,
            Err(st) => {
                self.status = st;
                return false;
            }
        };
        if !self.layers.iter().any(|l| l.visible) {
            self.status = Status::NoLayer;
            return false;
        }
        if !out
            .extension()
            .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("svg"))
        {
            self.status = Status::NotSvg;
            return false;
        }
        let same =
            self.layers.iter().any(
                |l| match (fs::canonicalize(&l.path), fs::canonicalize(out)) {
                    (Ok(a), Ok(b)) => a == b,
                    _ => l.path == out,
                },
            );
        if same {
            self.status = Status::SameFile;
            return false;
        }
        if out.exists() && self.replace_asked.as_deref() != Some(out) {
            self.replace_asked = Some(out.to_path_buf());
            self.status = Status::FileExists {
                file: file_name(out),
            };
            return false;
        }
        self.replace_asked = None;
        let pictures: Vec<SvgLayer> = self
            .layers
            .iter()
            .filter(|l| l.visible)
            .map(|l| picture(l, values.opacity))
            .collect();
        match crate::write_atomic(out, &render(&pictures, values.margin_mm)) {
            Ok(()) => {
                self.status = Status::Exported {
                    file: file_name(out),
                };
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COPPER: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.5*%\n%ADD11R,2.0X1.0*%\nD10*\nX00000Y00000D02*\nX100000Y00000D01*\nX100000Y100000D01*\nD11*\nX50000Y50000D03*\nM02*\n";
    const SHIFTED: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.5*%\nD10*\nX300000Y300000D02*\nX400000Y300000D01*\nM02*\n";
    // one hole on the upright track and one on the rectangular pad
    const DRILL: &str = "M48\nMETRIC\nT1C0.8\n%\nT1\nX009.800Y009.000\nX005.000Y005.000\nM30\n";
    const FAR_DRILL: &str = "M48\nMETRIC\nT1C0.8\n%\nT1\nX090.000Y090.000\nM30\n";

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "eh3d-gerberviewer-window-{}-{tag}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file_in(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn the_parameters_start_with_the_values_of_the_command_line() {
        let w = Window::new(Lang::En);
        let v = w.values().unwrap();
        assert_eq!(
            v,
            Values {
                opacity: 0.85,
                margin_mm: 2.0,
                tolerance_mm: 0.5,
                arc_tolerance_mm: 0.005
            }
        );
        assert_eq!(w.opacity(), 0.85);
    }

    #[test]
    fn a_value_that_is_not_valid_names_its_parameter() {
        let mut w = Window::new(Lang::En);
        w.set_field(0, "2".into());
        match w.values() {
            Err(Status::BadValue { label, .. }) => assert_eq!(label, Msg::Opacity),
            other => panic!("{other:?}"),
        }
        assert_eq!(w.opacity(), 0.85);
        w.set_field(0, "0.5".into());
        w.set_field(3, "abc".into());
        match w.values() {
            Err(Status::BadValue { label, .. }) => assert_eq!(label, Msg::ArcTolerance),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn colours_go_from_text_to_numbers_and_back() {
        assert_eq!(parse_hex("#c8a33c"), (0xc8, 0xa3, 0x3c));
        assert_eq!(hex((0xc8, 0xa3, 0x3c)), "#c8a33c");
        assert_eq!(parse_hex("red"), (0xb0, 0xb0, 0xb0));
        assert_eq!(parse_hex("#12345"), (0xb0, 0xb0, 0xb0));
        assert_eq!(parse_hex("#12345g"), (0xb0, 0xb0, 0xb0));
        assert_eq!(parse_hex(default_color("top.gtl")), (0xc8, 0xa3, 0x3c));
    }

    #[test]
    fn adding_a_layer_draws_it_and_says_what_it_is() {
        let dir = scratch("add");
        let top = file_in(&dir, "top.gtl", COPPER);
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&top));
        assert_eq!(w.layers.len(), 1);
        assert_eq!(w.selected, Some(0));
        assert!(!w.layers[0].drill);
        assert!(matches!(w.status, Status::Opened { shapes, .. } if shapes > 0));
        w.fit(800.0, 600.0);
        assert!(w.viewport.px_per_mm > 1.0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_drill_file_is_told_by_its_name_or_by_its_header() {
        let dir = scratch("drill");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "holes.drl", DRILL)));
        assert!(w.add_layer(&file_in(&dir, "holes.txt", DRILL)));
        assert!(w.layers.iter().all(|l| l.drill));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_cannot_be_drawn_is_refused_and_the_layers_stay() {
        let dir = scratch("refuse");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(!w.add_layer(&file_in(
            &dir,
            "empty.gtl",
            "%FSLAX24Y24*%\n%MOMM*%\nM02*\n"
        )));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(w.status.is_problem());
        assert!(!w.add_layer(Path::new("/this/file/does/not/exist.gtl")));
        assert_eq!(w.layers.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn taking_a_layer_out_keeps_a_sensible_selection() {
        let dir = scratch("remove");
        let mut w = Window::new(Lang::En);
        for n in ["a.gtl", "b.gbl", "c.gts"] {
            assert!(w.add_layer(&file_in(&dir, n, COPPER)));
        }
        assert_eq!(w.selected, Some(2));
        w.remove_layer(0);
        assert_eq!(w.selected, Some(1));
        w.remove_layer(1);
        assert_eq!(w.selected, Some(0));
        w.remove_layer(0);
        assert_eq!(w.selected, None);
        w.remove_layer(5);
        assert!(w.layers.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn measuring_gives_the_narrowest_track_the_gap_and_the_pads() {
        let dir = scratch("measure");
        let mut w = Window::new(Lang::En);
        assert!(!w.measure());
        assert_eq!(w.status, Status::NoLayer);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.measure());
        assert_eq!(w.report[0], Report::Narrowest(0.5));
        assert!(matches!(w.report[2], Report::Pads(_)));
        assert!(w.report[0]
            .text(Lang::En)
            .starts_with("Narrowest track: 0.500"));
        assert!(w.report[0].text(Lang::Es).starts_with("Pista más estrecha"));
        // the narrowest track is marked, and a new layer or a new report takes the mark away
        assert!(!w.highlight.is_empty());
        for (layer, shape) in w.highlight.clone() {
            assert_eq!(layer, 0);
            assert!(shape < w.layers[0].scene.shapes.len());
        }
        let (width, shape) = narrowest_track(&w.layers[0].scene).unwrap();
        assert_eq!(width, 0.5);
        assert!(w.highlight.contains(&(0, shape)));
        assert!(w.add_layer(&file_in(&dir, "bottom.gbl", COPPER)));
        assert!(w.highlight.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_ruler_previews_the_measure_marks_the_pads_it_caught_and_can_be_cancelled() {
        let dir = scratch("ruler-preview");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.ruler_hover((5.0, 5.0)).is_none());
        w.set_ruler(true);
        let (point, measure) = w.ruler_hover((5.05, 5.0)).unwrap();
        assert_eq!((point.point, point.kind), ((5.0, 5.0), SnapKind::PadCentre));
        assert!(measure.is_none());
        assert!(w.ruler_marks().is_empty());
        assert!(w.ruler_click((5.0, 5.0)));
        assert_eq!(w.ruler_marks().len(), 1);
        let (_, measure) = w.ruler_hover((8.0, 9.0)).unwrap();
        assert!((measure.unwrap().distance - 5.0).abs() < 1e-9);
        assert!(w.ruler_click((10.0, 10.0)));
        assert_eq!(w.ruler_marks().len(), 2);
        assert!(w.ruler_hover((8.0, 9.0)).unwrap().1.is_none());
        assert!(w.ruler_cancel());
        assert!(w.ruler.on && w.ruler.first.is_none() && w.ruler_marks().is_empty());
        assert!(!w.ruler_cancel());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_layers_are_painted_again_only_when_what_they_show_changes() {
        let dir = scratch("picture");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        w.fit(400.0, 300.0);
        let mut picture = Picture::default();
        let (first, ppp) = picture.update(&w, (400.0, 300.0), 2.0, 8192).unwrap();
        assert_eq!((first.width, first.height, ppp), (800, 600, 2.0));
        assert!(first.pixels.iter().any(|p| p[3] > 0));
        // the ruler follows the pointer and catches points without painting the layers again
        w.set_ruler(true);
        assert!(w.ruler_click((0.0, 0.0)));
        for k in 0..50 {
            assert!(w.ruler_hover((f64::from(k) * 0.1, 1.0)).is_some());
            assert!(picture.update(&w, (400.0, 300.0), 2.0, 8192).is_none());
        }
        assert_eq!(picture.painted, 1);
        // the opacity, the zoom, hiding the layer, another layer and a smaller largest side each paint again
        assert!(w.set_layer_opacity(0, 0.5));
        assert!(picture.update(&w, (400.0, 300.0), 2.0, 8192).is_some());
        w.viewport.pan_px(3.0, 0.0);
        assert!(picture.update(&w, (400.0, 300.0), 2.0, 8192).is_some());
        w.layers[0].visible = false;
        let (empty, _) = picture.update(&w, (400.0, 300.0), 2.0, 8192).unwrap();
        assert!(empty.pixels.iter().all(|p| p[3] == 0));
        assert!(w.add_layer(&file_in(&dir, "bottom.gbl", COPPER)));
        assert!(picture.update(&w, (400.0, 300.0), 2.0, 8192).is_some());
        let (small, ppp) = picture.update(&w, (400.0, 300.0), 2.0, 200).unwrap();
        assert_eq!((small.width, small.height, ppp), (200, 150, 0.5));
        assert_eq!(picture.painted, 6);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_loaded_after_the_layers_change_their_colour_and_filling() {
        let dir = scratch("settings-after");
        let region = "%FSLAX24Y24*%\n%MOMM*%\n%TF.FileFunction,Copper,L2,Bot*%\nG36*\nX00000Y00000D02*\nX100000Y00000D01*\nX100000Y100000D01*\nX00000Y00000D01*\nG37*\nM02*\n";
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", region)));
        assert_eq!(w.layers[0].rgb, (0x3c, 0x7b, 0xc8));
        assert_eq!(w.layers[0].drawing.outlined, 0);
        let cfg = file_in(
            &dir,
            "a.cfg",
            "colour_by_attribute = no\nwindow_fill_max_work = 0\n",
        );
        assert!(w.add_layer(&cfg));
        assert_eq!(w.layers[0].rgb, (0xc8, 0xa3, 0x3c));
        assert_eq!(w.layers[0].drawing.outlined, 1);
        assert!(layer_warnings(&w.layers[0], Lang::En)
            .iter()
            .any(|r| r.text(Lang::En).contains("window_fill_max_work")));
        assert!(w.add_layer(&file_in(&dir, "b.cfg", "")));
        assert_eq!(w.layers[0].rgb, (0x3c, 0x7b, 0xc8));
        assert_eq!(w.layers[0].drawing.outlined, 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn layers_that_line_up_and_holes_inside_the_copper_are_good_news() {
        let dir = scratch("lined");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "bottom.gbl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "holes.drl", DRILL)));
        assert!(w.check());
        assert_eq!(w.report, [Report::Lined, Report::HolesInside]);
        assert!(!w.report[0].is_problem());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_shifted_layer_and_a_hole_outside_the_copper_are_findings() {
        let dir = scratch("findings");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "bottom.gbl", SHIFTED)));
        assert!(w.add_layer(&file_in(&dir, "far.drl", FAR_DRILL)));
        assert!(w.check());
        assert!(w.report.len() >= 2);
        assert!(w
            .report
            .iter()
            .all(|r| matches!(r, Report::Check { .. }) && r.is_problem()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_the_check_finds_and_the_bad_values_are_told_in_the_language() {
        let dir = scratch("findings-es");
        let mut w = Window::new(Lang::Es);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "far.drl", FAR_DRILL)));
        assert!(w.check());
        let told: Vec<String> = w.report.iter().map(|r| r.text(Lang::Es)).collect();
        assert!(
            told.iter().all(|t| !t.contains("inside the copper")),
            "{told:?}"
        );
        assert!(told.iter().any(|t| t.contains("del cobre")), "{told:?}");
        w.set_field(0, "abc".into());
        let Err(status) = w.values() else {
            panic!("a value that is not a number was taken");
        };
        assert!(!status.text(Lang::Es).contains("is not a number"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_layer_alone_has_nothing_to_compare() {
        let dir = scratch("alone");
        let mut w = Window::new(Lang::En);
        assert!(!w.check());
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.check());
        assert_eq!(w.report, [Report::NothingChecked]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exporting_writes_the_picture_of_the_layers_that_are_shown() {
        let dir = scratch("export");
        let out = dir.join("layers.svg");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "holes.drl", DRILL)));
        w.layers[1].visible = false;
        assert!(w.export(&out));
        let svg = fs::read_to_string(&out).unwrap();
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("id=\"top.gtl\""));
        assert!(!svg.contains("id=\"holes.drl\""));
        assert!(svg.contains("fill=\"#c8a33c\""));
        assert_eq!(
            w.status,
            Status::Exported {
                file: "layers.svg".into()
            }
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_picture_that_is_there_is_written_over_only_when_asked_for_again() {
        let dir = scratch("export-again");
        let out = file_in(&dir, "layers.svg", "kept");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(!w.export(&out));
        assert!(matches!(w.status, Status::FileExists { .. }));
        assert_eq!(fs::read_to_string(&out).unwrap(), "kept");
        assert!(w.export(&out));
        assert!(fs::read_to_string(&out).unwrap().starts_with("<svg"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_picture_may_not_be_a_layer_nor_a_file_that_is_not_an_svg() {
        let dir = scratch("refuse-out");
        let top = file_in(&dir, "top.svg", COPPER);
        let mut w = Window::new(Lang::En);
        assert!(!w.export(&dir.join("x.svg")));
        assert_eq!(w.status, Status::NoLayer);
        assert!(w.add_layer(&top));
        assert!(!w.export(&dir.join("picture.txt")));
        assert_eq!(w.status, Status::NotSvg);
        assert!(!w.export(&top));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(fs::read_to_string(&top).unwrap(), COPPER);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sample_files_of_the_repository_open_together() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&root.join("sample.gtl")));
        assert!(w.add_layer(&root.join("sample.ncd")));
        assert_eq!(w.layers.len(), 2);
        assert!(w.layers[1].drill);
    }

    #[test]
    fn the_sentences_of_the_status_are_in_the_language_chosen() {
        let st = Status::Opened {
            name: "top.gtl".into(),
            shapes: 5,
            width_mm: 10.0,
            height_mm: 2.5,
        };
        assert_eq!(st.text(Lang::En), "top.gtl: 5 shapes, 10.00 x 2.50 mm");
        assert_eq!(st.text(Lang::De), "top.gtl: 5 Formen, 10.00 x 2.50 mm");
        assert_eq!(Status::Ready.text(Lang::Fr), "Prêt");
        assert!(!st.is_problem());
        assert!(Status::NotSvg.is_problem());
    }

    /// Polls until the loader has nothing left; the answers of all the requests.
    fn read_all(loader: &mut Loader, w: &mut Window) -> Vec<(Request, bool)> {
        let mut ended = Vec::new();
        for _ in 0..6000 {
            ended.extend(loader.poll(w));
            if !loader.busy() {
                return ended;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the reading did not end");
    }

    #[test]
    fn a_file_asked_is_read_away_from_the_window_and_in_the_order_asked() {
        let dir = scratch("loader");
        let top = file_in(&dir, "top.gtl", COPPER);
        let bottom = file_in(&dir, "bottom.gbl", COPPER);
        let missing = dir.join("missing.gtl");
        let mut w = Window::new(Lang::En);
        let mut loader = Loader::default();
        loader.ask(Request::Add(top.clone()));
        loader.ask(Request::Add(missing.clone()));
        loader.ask(Request::Add(bottom.clone()));
        // the first call only starts the reading: the window is free while it goes on
        assert!(loader.poll(&mut w).is_empty());
        assert!(loader.busy());
        assert!(w.layers.is_empty());
        assert_eq!(
            w.status,
            Status::Reading {
                name: "top.gtl".into()
            }
        );
        assert_eq!(
            read_all(&mut loader, &mut w),
            [
                (Request::Add(top), true),
                (Request::Add(missing), false),
                (Request::Add(bottom), true)
            ]
        );
        let names: Vec<&str> = w.layers.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["top.gtl", "bottom.gbl"]);
        assert!(matches!(w.status, Status::Opened { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_done_while_the_layers_are_read_again_stays() {
        let dir = scratch("loader-again");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        assert!(w.add_layer(&file_in(&dir, "bottom.gbl", COPPER)));
        let cfg = file_in(&dir, "a.cfg", "compose_layers = no\n");
        let Step::Read(job) = w.start(Request::Add(cfg)) else {
            panic!("the layers are to be read again");
        };
        // meanwhile one layer is taken out and the other is hidden
        w.remove_layer(0);
        w.layers[0].visible = false;
        assert!(w.finish(job.run()));
        assert_eq!(w.layers.len(), 1);
        assert_eq!(w.layers[0].name, "bottom.gbl");
        assert!(!w.layers[0].visible);
        assert!(matches!(w.status, Status::SettingsLoaded { .. }));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_comparison_with_a_layer_that_was_taken_out_meanwhile_is_dropped() {
        let dir = scratch("loader-compare");
        let mut w = Window::new(Lang::En);
        assert!(w.add_layer(&file_in(&dir, "top.gtl", COPPER)));
        let newer = file_in(&dir, "newer.gtl", SHIFTED);
        let Step::Read(job) = w.start(Request::Compare(newer)) else {
            panic!("the newer file is to be read");
        };
        w.remove_layer(0);
        assert!(!w.finish(job.run()));
        assert!(w.comparison.is_none() && w.report.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
