// =============================================================================
// EH3D-GERBERVIEWER - src/ruler.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The ruler: the distance, the angle and the two differences between two points of a layer, in the unit of the person. A point that is clicked is caught by the nearest vertex or pad
//! centre within a tolerance (snap) and says which pad, track or region it caught. This is the logic of a click on the picture; the window only has to give it the point.

use crate::gap::kind_name;
use crate::scene::{Scene, Shape};
use crate::settings::Settings;

/// The unit a measure is written in. A layer is always in millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
    /// A thousandth of an inch.
    Mil,
}

impl Unit {
    pub fn parse(text: &str) -> Option<Unit> {
        match text.trim().to_ascii_lowercase().as_str() {
            "mm" => Some(Unit::Mm),
            "in" | "inch" => Some(Unit::Inch),
            "mil" | "thou" => Some(Unit::Mil),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Inch => "in",
            Unit::Mil => "mil",
        }
    }

    /// A length in millimetres written in this unit.
    pub fn from_mm(self, mm: f64) -> f64 {
        match self {
            Unit::Mm => mm,
            Unit::Inch => mm / 25.4,
            Unit::Mil => mm / 0.0254,
        }
    }

    fn decimals(self) -> usize {
        match self {
            Unit::Mm => 3,
            Unit::Inch => 5,
            Unit::Mil => 2,
        }
    }
}

/// What caught a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapKind {
    /// Nothing was near: the point is where it was clicked.
    Free,
    PadCentre,
    Vertex,
}

/// A point after the snap.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapped {
    pub point: (f64, f64),
    pub kind: SnapKind,
    /// The number of the shape that caught the click, in the scene.
    pub shape: Option<usize>,
    /// What that shape is (`round pad`, `track`...).
    pub what: Option<&'static str>,
}

/// Every point of a shape that can catch a click, in a fixed order, whatever the settings say.
fn each_candidate(shape: &Shape, mut found: impl FnMut((f64, f64), SnapKind)) {
    let mut point = |x: f64, y: f64, kind: SnapKind| {
        if x.is_finite() && y.is_finite() {
            found((x, y), kind);
        }
    };
    match shape {
        Shape::Disc { x, y, .. } | Shape::Obround { x, y, .. } => {
            point(*x, *y, SnapKind::PadCentre)
        }
        Shape::Rect { x, y, w, h } => {
            point(*x, *y, SnapKind::PadCentre);
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                point(x + sx * w / 2.0, y + sy * h / 2.0, SnapKind::Vertex);
            }
        }
        Shape::Stroke { x0, y0, x1, y1, .. } => {
            point(*x0, *y0, SnapKind::Vertex);
            point(*x1, *y1, SnapKind::Vertex);
        }
        Shape::Region { pts } => pts
            .iter()
            .for_each(|(x, y)| point(*x, *y, SnapKind::Vertex)),
    }
}

/// The nearest point found so far: the distance, the rank of the kind (a pad centre before a vertex), the shape and the place of the point in its shape; the smallest wins.
struct Best {
    key: (f64, u8, u32, u32),
    point: (f64, f64),
    kind: SnapKind,
}

/// Keeps `point` in `best` when the settings let its kind catch, it is within the tolerance and it beats what is there.
fn consider(
    best: &mut Option<Best>,
    point: (f64, f64),
    kind: SnapKind,
    shape: u32,
    place: u32,
    click: (f64, f64),
    settings: &Settings,
) {
    let wanted = match kind {
        SnapKind::PadCentre => settings.snap_pad_centres,
        SnapKind::Vertex => settings.snap_vertices,
        SnapKind::Free => false,
    };
    let d = (point.0 - click.0).hypot(point.1 - click.1);
    if !wanted || d > settings.snap_tolerance_mm {
        return;
    }
    let key = (d, u8::from(kind != SnapKind::PadCentre), shape, place);
    if best.as_ref().is_none_or(|b| key < b.key) {
        *best = Some(Best { key, point, kind });
    }
}

fn finite(click: (f64, f64)) -> Result<(), String> {
    if click.0.is_finite() && click.1.is_finite() {
        Ok(())
    } else {
        Err("the point is not a finite number".into())
    }
}

fn caught(scene: &Scene, click: (f64, f64), best: Option<Best>) -> Snapped {
    let shape = best.as_ref().map(|b| b.key.2 as usize);
    match best {
        Some(b) => Snapped {
            point: b.point,
            kind: b.kind,
            shape,
            what: shape.and_then(|i| scene.shapes.get(i)).map(kind_name),
        },
        None => Snapped {
            point: click,
            kind: SnapKind::Free,
            shape: None,
            what: None,
        },
    }
}

/// The point a click at `click` becomes: the nearest vertex or pad centre of the layer that is no further than the tolerance (a distance equal to the tolerance catches), or the click
/// itself. A tie in distance goes to a pad centre and then to the lower shape. It looks at every shape; the window, which asks again each time the pointer moves, uses a `SnapIndex`.
pub fn snap(scene: &Scene, click: (f64, f64), settings: &Settings) -> Result<Snapped, String> {
    finite(click)?;
    let mut best = None;
    for (i, shape) in scene.shapes.iter().enumerate() {
        let mut place = 0;
        each_candidate(shape, |p, kind| {
            consider(&mut best, p, kind, i as u32, place, click, settings);
            place += 1;
        });
    }
    Ok(caught(scene, click, best))
}

/// The side of a cell of the index, in millimetres.
const CELL_MM: f64 = 0.5;

fn cell(v: f64) -> i32 {
    // the conversion stops at the ends of the range, so a point very far away stays in the last cell
    (v / CELL_MM).floor() as i32
}

#[derive(Debug, Clone)]
struct Entry {
    cell: (i32, i32),
    point: (f64, f64),
    kind: SnapKind,
    shape: u32,
    place: u32,
}

/// The points of a layer that can catch a click, ordered by the cell of the board they are in, so that a click only looks at the cells the tolerance reaches. It gives the same answer as
/// `snap` for the scene it was made from.
#[derive(Debug, Clone, Default)]
pub struct SnapIndex {
    entries: Vec<Entry>,
}

impl SnapIndex {
    pub fn new(scene: &Scene) -> SnapIndex {
        let mut entries = Vec::new();
        for (i, shape) in scene.shapes.iter().enumerate() {
            let mut place = 0;
            each_candidate(shape, |point, kind| {
                entries.push(Entry {
                    cell: (cell(point.0), cell(point.1)),
                    point,
                    kind,
                    shape: i as u32,
                    place,
                });
                place += 1;
            });
        }
        entries.sort_unstable_by_key(|e| (e.cell, e.shape, e.place));
        SnapIndex { entries }
    }

    /// How many points the index holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The same as `snap`; `scene` is the one the index was made from. The second number is how many points were looked at.
    pub fn snap_counted(
        &self,
        scene: &Scene,
        click: (f64, f64),
        settings: &Settings,
    ) -> Result<(Snapped, usize), String> {
        finite(click)?;
        // a hair wider than the tolerance, for the rounding of the sums
        let reach = settings.snap_tolerance_mm + 1e-9;
        let (low, high) = (cell(click.1 - reach), cell(click.1 + reach));
        let mut best = None;
        let mut looked = 0;
        for column in cell(click.0 - reach)..=cell(click.0 + reach) {
            let from = self.entries.partition_point(|e| e.cell < (column, low));
            for e in self.entries[from..]
                .iter()
                .take_while(|e| e.cell <= (column, high))
            {
                looked += 1;
                consider(
                    &mut best, e.point, e.kind, e.shape, e.place, click, settings,
                );
            }
        }
        Ok((caught(scene, click, best), looked))
    }

    pub fn snap(
        &self,
        scene: &Scene,
        click: (f64, f64),
        settings: &Settings,
    ) -> Result<Snapped, String> {
        self.snap_counted(scene, click, settings).map(|(p, _)| p)
    }
}

/// A measure between two points.
#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub from: Snapped,
    pub to: Snapped,
    pub unit: Unit,
    pub dx: f64,
    pub dy: f64,
    pub distance: f64,
    /// From 0 (inclusive) to 360 (exclusive) degrees, anticlockwise from the x axis; 0 when the two points are the same.
    pub angle_deg: f64,
}

/// The measure from `a` to `b` (both are the points after the snap), written in `unit`.
pub fn measure_points(from: Snapped, to: Snapped, unit: Unit) -> Measurement {
    let (dx, dy) = (to.point.0 - from.point.0, to.point.1 - from.point.1);
    let mut angle = dy.atan2(dx).to_degrees();
    if angle < 0.0 {
        angle += 360.0;
    }
    if angle >= 360.0 || dx == 0.0 && dy == 0.0 {
        angle = 0.0;
    }
    Measurement {
        unit,
        dx: unit.from_mm(dx),
        dy: unit.from_mm(dy),
        distance: unit.from_mm(dx.hypot(dy)),
        angle_deg: angle,
        from,
        to,
    }
}

/// Two clicks on a layer: both are snapped with the settings and measured in their unit.
pub fn ruler(
    scene: &Scene,
    a: (f64, f64),
    b: (f64, f64),
    settings: &Settings,
) -> Result<Measurement, String> {
    Ok(measure_points(
        snap(scene, a, settings)?,
        snap(scene, b, settings)?,
        settings.unit,
    ))
}

fn end(p: &Snapped) -> String {
    match (p.what, p.shape) {
        (Some(what), Some(n)) => format!(
            "({:.3}, {:.3}) on {what} {n}{}",
            p.point.0,
            p.point.1,
            if p.kind == SnapKind::PadCentre {
                " (centre)"
            } else {
                " (vertex)"
            }
        ),
        _ => format!("({:.3}, {:.3}) free", p.point.0, p.point.1),
    }
}

impl Measurement {
    /// The lines the command prints.
    pub fn lines(&self) -> Vec<String> {
        let d = self.unit.decimals();
        let u = self.unit.label();
        vec![
            format!("from {}", end(&self.from)),
            format!("to {}", end(&self.to)),
            format!(
                "distance {:.d$} {u}  dx {:+.d$} {u}  dy {:+.d$} {u}  angle {:.2} deg",
                self.distance, self.dx, self.dy, self.angle_deg
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layer of `side` x `side` cells of 1 mm, each with a pad, a track and a rectangle.
    fn board(side: usize) -> Scene {
        let mut shapes = Vec::new();
        for i in 0..side {
            for j in 0..side {
                let (x, y) = (i as f64, j as f64);
                shapes.push(Shape::Disc { x, y, r: 0.2 });
                shapes.push(Shape::Stroke {
                    x0: x,
                    y0: y,
                    x1: x + 0.6,
                    y1: y + 0.3,
                    w: 0.1,
                });
                shapes.push(Shape::Rect {
                    x: x + 0.5,
                    y: y + 0.5,
                    w: 0.2,
                    h: 0.2,
                });
            }
        }
        Scene {
            shapes,
            notes: Vec::new(),
        }
    }

    /// Points all over the board and a bit outside it, the same every time.
    fn clicks(n: usize, side: f64) -> impl Iterator<Item = (f64, f64)> {
        (0..n).map(move |k| {
            let a = (k as f64 * 0.618_033_988_749).fract();
            let b = (k as f64 * 0.754_877_666_247).fract();
            (a * (side + 2.0) - 1.0, b * (side + 2.0) - 1.0)
        })
    }

    #[test]
    fn the_index_catches_what_a_look_at_every_shape_catches() {
        let scene = board(8);
        let index = SnapIndex::new(&scene);
        assert_eq!(index.len(), 64 * 8);
        for tolerance in [0.0, 0.15, 0.8, 10.0] {
            for (pads, vertices) in [(true, true), (true, false), (false, true)] {
                let settings = Settings {
                    snap_tolerance_mm: tolerance,
                    snap_pad_centres: pads,
                    snap_vertices: vertices,
                    ..Settings::default()
                };
                // the random clicks and the exact places where two points tie
                let ties = [(0.0, 0.0), (0.5, 0.0), (0.3, 0.15), (3.0, 3.0), (2.5, 2.5)];
                for at in clicks(300, 8.0).chain(ties) {
                    assert_eq!(
                        index.snap(&scene, at, &settings),
                        snap(&scene, at, &settings),
                        "{at:?} {tolerance} {pads} {vertices}"
                    );
                }
            }
        }
        assert!(index
            .snap(&scene, (f64::NAN, 0.0), &Settings::default())
            .is_err());
        let none = SnapIndex::new(&Scene {
            shapes: Vec::new(),
            notes: Vec::new(),
        });
        assert!(none.is_empty());
    }

    #[test]
    fn a_click_looks_at_the_points_near_it_and_not_at_the_whole_layer() {
        let scene = board(100);
        let index = SnapIndex::new(&scene);
        assert_eq!(index.len(), 80_000);
        for at in clicks(200, 100.0) {
            let (_, looked) = index
                .snap_counted(&scene, at, &Settings::default())
                .unwrap();
            assert!(looked <= 40, "{at:?}: {looked}");
        }
    }

    /// Prints the time of the two ways; run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measure of time, not a check"]
    fn time_of_the_snap_on_a_big_layer() {
        let scene = board(400);
        let settings = Settings::default();
        let at: Vec<(f64, f64)> = clicks(200, 400.0).collect();
        let start = std::time::Instant::now();
        let index = SnapIndex::new(&scene);
        let build = start.elapsed();
        let start = std::time::Instant::now();
        for p in &at {
            std::hint::black_box(snap(&scene, *p, &settings).unwrap());
        }
        let linear = start.elapsed() / at.len() as u32;
        let start = std::time::Instant::now();
        for p in &at {
            std::hint::black_box(index.snap(&scene, *p, &settings).unwrap());
        }
        let indexed = start.elapsed() / at.len() as u32;
        println!(
            "snap: {} shapes, {} points; index built in {build:?}; per click: every shape {linear:?}, index {indexed:?}",
            scene.shapes.len(),
            index.len()
        );
    }
}
