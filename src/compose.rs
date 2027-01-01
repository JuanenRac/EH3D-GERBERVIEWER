// =============================================================================
// EH3D-GERBERVIEWER - src/compose.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A layer composed in the order of its file: clear polarity takes copper away, block apertures are drawn where they are flashed, and the apertures that are not one solid shape
//! (a hole, a regular polygon, a macro that clears, a moire or a thermal) are made as they are. The shared geometry crate only adds shapes, so a file that needs any of this was
//! drawn with copper it does not have, or with pads that were missing. A file that needs none of it is drawn by that crate as before.
//!
//! A shape that is cut becomes a region. A region with holes is one outline with a slit of no width from the outline to each hole, so that the even-odd rule and the non-zero rule
//! both see the hole.

use crate::gap::Prim as Object;
use crate::scene::{
    arc_points_with, from_gerber_with, swept_rectangle, Scene, SceneOptions, Shape,
    SHAPE_LIMIT_NOTE,
};
use eh3d_geometry::boolean::{combine, BooleanOptions, Operation as Boolean};
use eh3d_geometry::polygon::{ring_contains, signed_area, Containment, Region};
use eh3d_parser_gerber::image::{resolve_with, Affine, Image, ResolveLimits, Segment};
use eh3d_parser_gerber::macros::{evaluate, Primitive};
use eh3d_parser_gerber::{
    codes, image::Shape as Item, Aperture, Command, GerberFile, Mirror, Operation, Polarity,
    QuadrantMode, Units,
};

type Pt = (f64, f64);

use std::collections::HashMap;
use std::rc::Rc;

/// The most objects the flashes of block apertures and the repeats may make, when the settings say nothing.
pub const DEFAULT_MAX_ITEMS: usize = 1_000_000;
/// The most times a clear shape cuts a shape of the layer, when the settings say nothing.
pub const DEFAULT_MAX_CUTS: usize = 100_000;
/// The work all the flashes of a composed layer may ask for, for each object of `max_items`: a shape of an aperture counts one, or one for each of its
/// points. An aperture of a macro of a real board asks for a few dozen.
const FLASH_WORK_PER_ITEM: usize = 20;

/// The edges one cut may have for each cut of `max_cuts`: with the usual setting a plane can take clearances of a million edges at once.
const EDGES_PER_CUT: usize = 10;
/// The least edges one cut may have, however small `max_cuts` is.
const MIN_CUT_EDGES: usize = 100_000;
/// The most clear shapes taken away in one operation, and the most groups of them that are still open to one more.
const GROUP_SHAPES: usize = 4_000;
const OPEN_GROUPS: usize = 8;

/// The note of a layer where something could not be taken away from a shape (the limit of cuts, or a cut that the
/// booleans refused): that shape is left out, so nothing is drawn as copper where copper may have been removed.
pub const CUT_NOT_DRAWN: &str = "a shape that could not be cut is not drawn";
const MACRO_NOT_DRAWN: &str = "a macro aperture is not drawn";
const BLOCK_NOT_DRAWN: &str = "a block aperture is not drawn";
const NO_PEN: &str = "a track with no usable aperture is not drawn";
const NO_ROUND_PEN: &str = "an arc with no round pen is not drawn";
const OBROUND_PEN: &str =
    "a track with an obround pen is drawn with the rectangle that holds the pen";
const NEGATIVE_AS_POSITIVE: &str = "a negative image is drawn as positive";
const IMAGE_NOT_APPLIED: &str =
    "the offset, scale, mirror, turn or axis exchange of the whole image is not applied";
const STRETCHED_NOT_DRAWN: &str =
    "an image scale that differs between the axes is not drawn on tracks and arcs";

/// How a layer is composed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compose {
    /// With false every layer is drawn by the shared geometry crate alone and what it leaves out is listed.
    pub enabled: bool,
    /// The most commands a file may have once its step and repeat blocks are written out.
    pub max_repeated: usize,
    /// The most objects of a composed layer.
    pub max_items: usize,
    /// The most times a clear shape cuts a shape.
    pub max_cuts: usize,
}

impl Default for Compose {
    fn default() -> Self {
        Compose {
            enabled: true,
            max_repeated: crate::repeat::DEFAULT_MAX_COMMANDS,
            max_items: DEFAULT_MAX_ITEMS,
            max_cuts: DEFAULT_MAX_CUTS,
        }
    }
}

fn note(scene: &mut Scene, text: &str) {
    if !scene.notes.iter().any(|n| n == text) {
        scene.notes.push(text.to_string());
    }
}

/// The shapes of a Gerber layer: composed when the file needs it, and with the copies of its repeats in any case.
pub fn gerber_scene(file: &GerberFile, options: &SceneOptions, compose: &Compose) -> Scene {
    let expanded = crate::repeat::expand(file, compose.max_repeated);
    let composing = compose.enabled && needs_composition(&expanded);
    let mut scene = if composing {
        composed(&expanded, options, compose)
    } else {
        from_gerber_with(&expanded, options)
    };
    // only the composition puts the offset, scale, mirror, turn and exchange of axes of the image in place
    if !composing && !file.image.is_identity() {
        note(&mut scene, IMAGE_NOT_APPLIED);
    }
    // a negative image is drawn inverted only by the composition, and it says so itself when it cannot
    if file.image.negative && !composing {
        note(&mut scene, NEGATIVE_AS_POSITIVE);
    }
    scene
}

/// Whether a file has anything that adding shapes one over the other does not draw as it is.
pub fn needs_composition(file: &GerberFile) -> bool {
    !file.image.is_identity() || file.image.negative || {
        // what a flash of each aperture needs is asked once: a macro is worked out for the aperture, not for every flash
        let mut known = HashMap::new();
        commands_need(file, &file.commands, &mut known)
            || file.apertures.values().any(|a| match a {
                Aperture::Block { commands } => commands_need(file, commands, &mut known),
                _ => false,
            })
    }
}

fn commands_need(file: &GerberFile, commands: &[Command], known: &mut HashMap<u32, bool>) -> bool {
    let mut aperture = None;
    commands.iter().any(|c| match &c.op {
        Operation::SelectAperture(n) => {
            aperture = file.apertures.get(n).map(|a| (*n, a));
            false
        }
        Operation::Polarity(p) => *p == Polarity::Clear,
        Operation::LoadMirror(m) => *m != Mirror::None,
        Operation::LoadRotation(r) => *r != 0.0,
        Operation::LoadScale(s) => *s != 1.0,
        Operation::Flash { .. } => {
            aperture.is_some_and(|(n, a)| *known.entry(n).or_insert_with(|| flash_needs(file, a)))
        }
        _ => false,
    })
}

fn flash_needs(file: &GerberFile, aperture: &Aperture) -> bool {
    match aperture {
        Aperture::Block { .. } | Aperture::Polygon { .. } => true,
        Aperture::Circle { hole, .. }
        | Aperture::Rectangle { hole, .. }
        | Aperture::Obround { hole, .. } => hole.is_some_and(|h| h > 0.0),
        Aperture::Macro { name, params } => file.macros.get(name).is_some_and(|def| {
            evaluate(def, params).primitives.iter().any(|p| {
                !p.is_dark() || matches!(p, Primitive::Moire { .. } | Primitive::Thermal { .. })
            })
        }),
    }
}

/// What a scale of the image (`SF`) that differs between the axes would change in a track or an arc: a round pen would not stay round, nor an arc part of a circle. The
/// transforms of the apertures (`LM`, `LR`, `LS`) are in the pen of every track and need no note: a round pen is scaled, a rectangular one is turned by a right angle or
/// mirrored, and a pen that cannot be drawn is told by `NO_PEN` when the track is made.
fn tracks_under_transforms(file: &GerberFile, commands: &[Command], scene: &mut Scene) {
    let (mut aperture, mut region) = (None, false);
    let stretched = (file.image.scale.0.abs() - file.image.scale.1.abs()).abs() > 1e-12;
    for c in commands {
        match &c.op {
            Operation::SelectAperture(n) => aperture = file.apertures.get(n),
            Operation::RegionStart => region = true,
            Operation::RegionEnd => region = false,
            Operation::Line { .. } | Operation::Arc { .. } => {
                let round = matches!(aperture, Some(Aperture::Circle { .. }));
                let arc = matches!(c.op, Operation::Arc { .. });
                if stretched && (arc || (!region && round)) {
                    note(scene, STRETCHED_NOT_DRAWN);
                }
            }
            _ => {}
        }
    }
}

/// A shape of the layer as it is, or what is left of one after a cut: its outline first and then its holes.
#[derive(Debug, Clone)]
enum Piece {
    Whole(Shape),
    Cut(Vec<Vec<Pt>>),
}

/// The ring of a circle that stays within the arc tolerance, with the first point not repeated.
fn circle_ring(x: f64, y: f64, r: f64, tolerance: f64) -> Vec<Pt> {
    let mut pts = arc_points_with(
        (x + r, y),
        (x + r, y),
        (-r, 0.0),
        false,
        QuadrantMode::Multi,
        tolerance,
    );
    pts.pop();
    pts
}

/// The ring of a segment drawn with a round pen of radius `r`.
fn capsule_ring(a: Pt, b: Pt, r: f64, tolerance: f64) -> Vec<Pt> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    if len <= 0.0 {
        return circle_ring(a.0, a.1, r, tolerance);
    }
    let (nx, ny) = (-dy / len * r, dx / len * r);
    // half a circle round each end, counterclockwise
    let mut ring = arc_points_with(
        (b.0 - nx, b.1 - ny),
        (b.0 + nx, b.1 + ny),
        (nx, ny),
        false,
        QuadrantMode::Multi,
        tolerance,
    );
    ring.extend(arc_points_with(
        (a.0 + nx, a.1 + ny),
        (a.0 - nx, a.1 - ny),
        (-nx, -ny),
        false,
        QuadrantMode::Multi,
        tolerance,
    ));
    ring
}

fn counterclockwise(mut ring: Vec<Pt>) -> Vec<Pt> {
    if signed_area(&ring) < 0.0 {
        ring.reverse();
    }
    ring
}

/// The rings of a piece, the outline counterclockwise and the holes clockwise.
fn rings(piece: &Piece, tolerance: f64) -> Vec<Vec<Pt>> {
    let shape = match piece {
        Piece::Cut(r) => return r.clone(),
        Piece::Whole(s) => s,
    };
    let ring = match shape {
        Shape::Disc { x, y, r } => circle_ring(*x, *y, *r, tolerance),
        Shape::Rect { x, y, w, h } => {
            Region::rectangle(x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0)
                .rings
                .swap_remove(0)
        }
        Shape::Obround { x, y, w, h } => {
            let (r, half) = (w.min(*h) / 2.0, (w - h).abs() / 2.0);
            let (a, b) = if w >= h {
                ((x - half, *y), (x + half, *y))
            } else {
                ((*x, y - half), (*x, y + half))
            };
            capsule_ring(a, b, r, tolerance)
        }
        Shape::Stroke { x0, y0, x1, y1, w } => {
            capsule_ring((*x0, *y0), (*x1, *y1), w / 2.0, tolerance)
        }
        Shape::Region { pts } => pts.clone(),
    };
    vec![counterclockwise(ring)]
}

/// The box `[min x, min y, max x, max y]` of a piece.
fn bbox(piece: &Piece) -> [f64; 4] {
    let of_points = |pts: &[Pt]| {
        pts.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)],
        )
    };
    match piece {
        Piece::Cut(r) => of_points(r.first().map_or(&[][..], Vec::as_slice)),
        Piece::Whole(Shape::Region { pts }) => of_points(pts),
        Piece::Whole(Shape::Disc { x, y, r }) => [x - r, y - r, x + r, y + r],
        Piece::Whole(Shape::Rect { x, y, w, h } | Shape::Obround { x, y, w, h }) => {
            [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
        }
        Piece::Whole(Shape::Stroke { x0, y0, x1, y1, w }) => {
            let r = w / 2.0;
            [
                x0.min(*x1) - r,
                y0.min(*y1) - r,
                x0.max(*x1) + r,
                y0.max(*y1) + r,
            ]
        }
    }
}

/// Whether two pieces certainly have nothing in common, so that neither has to be cut.
fn apart(a: &Piece, b: &Piece) -> bool {
    let (x, y) = (bbox(a), bbox(b));
    if x[2] <= y[0] || y[2] <= x[0] || x[3] <= y[1] || y[3] <= x[1] {
        return true;
    }
    match (a, b) {
        (Piece::Whole(p), Piece::Whole(q)) => match (Object::of(p), Object::of(q)) {
            (Ok(p), Ok(q)) => p.gap(&q) > 0.0,
            _ => false,
        },
        _ => false,
    }
}

/// The result of a boolean difference as one piece for each outline, with the holes inside it; `None` when a hole has no outline that
/// holds it, so that it would be lost and copper drawn where there is none.
fn split(region: Region) -> Option<Vec<Piece>> {
    let (outers, holes): (Vec<_>, Vec<_>) =
        region.rings.into_iter().partition(|r| signed_area(r) > 0.0);
    let mut pieces: Vec<Vec<Vec<Pt>>> = outers.into_iter().map(|r| vec![r]).collect();
    for hole in holes {
        let probe = ((hole[0].0 + hole[1].0) / 2.0, (hole[0].1 + hole[1].1) / 2.0);
        // the smallest outline that holds the hole
        let owner = pieces
            .iter()
            .enumerate()
            .filter(|(_, p)| ring_contains(&p[0], probe) != Containment::Outside)
            .min_by(|a, b| {
                signed_area(&a.1[0])
                    .partial_cmp(&signed_area(&b.1[0]))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i);
        pieces[owner?].push(hole);
    }
    Some(pieces.into_iter().map(Piece::Cut).collect())
}

/// One outline for a piece with holes: from the rightmost corner of each hole a slit of no width goes right to the first edge of the outline.
///
/// `None` when a hole has no edge to its right to be joined to, so that it would be lost.
fn keyhole(mut rings: Vec<Vec<Pt>>) -> Option<Vec<Pt>> {
    if rings.is_empty() {
        return None;
    }
    let mut outline = rings.remove(0);
    let rightmost = |r: &[Pt]| {
        r.iter()
            .enumerate()
            .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
            .map_or((0, f64::NEG_INFINITY), |(i, p)| (i, p.0))
    };
    // the hole farthest to the right first, so that a slit never has to cross a hole that is not yet part of the outline
    rings.sort_by(|a, b| rightmost(b).1.total_cmp(&rightmost(a).1));
    for hole in rings {
        let (start, _) = rightmost(&hole);
        let m = hole[start];
        let mut best: Option<(usize, f64)> = None;
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            if a.1 == b.1 || (a.1 - m.1) * (b.1 - m.1) > 0.0 {
                continue;
            }
            let x = a.0 + (m.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
            if x >= m.0 - 1e-9 && best.is_none_or(|(_, found)| x < found) {
                best = Some((i, x));
            }
        }
        let (edge, x) = best?;
        let landing = (x, m.1);
        let mut slit = vec![landing];
        slit.extend(hole.iter().cycle().skip(start).take(hole.len() + 1));
        slit.push(landing);
        outline.splice(edge + 1..edge + 1, slit);
    }
    Some(outline)
}

struct Canvas {
    pieces: Vec<Piece>,
}

struct Cutter {
    tolerance: f64,
    left: usize,
    max_edges: usize,
}

/// The shapes of `erasers` in groups whose boxes do not meet each other: each group is one valid region (the rings of a region may not
/// cross), so it is taken away in one operation. What is taken away does not depend on the order of the clear shapes.
fn disjoint_groups(erasers: &[Piece]) -> Vec<Vec<(&Piece, [f64; 4])>> {
    let mut groups: Vec<Vec<(&Piece, [f64; 4])>> = Vec::new();
    for eraser in erasers {
        let b = bbox(eraser);
        let free = |m: &[f64; 4]| b[2] < m[0] || m[2] < b[0] || b[3] < m[1] || m[3] < b[1];
        let start = groups.len().saturating_sub(OPEN_GROUPS);
        let found = groups[start..]
            .iter()
            .position(|g| g.len() < GROUP_SHAPES && g.iter().all(|(_, m)| free(m)));
        match found {
            Some(i) => groups[start + i].push((eraser, b)),
            None => groups.push(vec![(eraser, b)]),
        }
    }
    groups
}

impl Canvas {
    /// Takes `eraser` away from every shape; false when a cut could not be made (that shape is left out).
    fn erase(&mut self, eraser: &Piece, cutter: &mut Cutter) -> bool {
        self.erase_all(std::slice::from_ref(eraser), cutter)
    }

    /// Takes all the shapes of `erasers` away from every shape; false when a cut could not be made (that shape is left out).
    fn erase_all(&mut self, erasers: &[Piece], cutter: &mut Cutter) -> bool {
        let mut complete = true;
        for group in disjoint_groups(erasers) {
            complete &= self.erase_group(&group, cutter);
        }
        complete
    }

    fn erase_group(&mut self, group: &[(&Piece, [f64; 4])], cutter: &mut Cutter) -> bool {
        let mut complete = true;
        let old = std::mem::take(&mut self.pieces);
        for piece in old {
            let near: Vec<&Piece> = group
                .iter()
                .map(|(eraser, _)| *eraser)
                .filter(|eraser| !apart(&piece, eraser))
                .collect();
            if near.is_empty() {
                self.pieces.push(piece);
                continue;
            }
            // each clear shape that meets this one counts as a cut, whether they are taken together or not
            if cutter.left < near.len() {
                complete = false;
                continue;
            }
            cutter.left -= near.len();
            let hole = Region {
                rings: near
                    .iter()
                    .flat_map(|eraser| rings(eraser, cutter.tolerance))
                    .collect(),
            };
            let before = Region {
                rings: rings(&piece, cutter.tolerance),
            };
            let options = BooleanOptions {
                max_edges: cutter.max_edges,
                ..BooleanOptions::default()
            };
            match combine(Boolean::Difference, &before, &hole, &options) {
                Ok(done) if done.dropped_edges == 0 => {
                    let size = |r: &[Vec<Pt>]| r.iter().map(|ring| signed_area(ring)).sum::<f64>();
                    // a shape that only touches the eraser stays as it is
                    if (size(&before.rings) - size(&done.region.rings)).abs() <= 1e-9 {
                        self.pieces.push(piece);
                    } else {
                        match split(done.region) {
                            Some(left) => self.pieces.extend(left),
                            None => complete = false,
                        }
                    }
                }
                _ => complete = false,
            }
        }
        complete
    }
}

/// Whether a transformation keeps circles round, and by how much it grows them.
fn similarity(t: &Affine) -> Option<f64> {
    let s = t.a.hypot(t.b);
    let turned = (t.a - t.d).abs() <= 1e-9 * s && (t.b + t.c).abs() <= 1e-9 * s;
    let mirrored = (t.a + t.d).abs() <= 1e-9 * s && (t.b - t.c).abs() <= 1e-9 * s;
    (turned || mirrored).then_some(s)
}

/// The size along X and Y of a box of `w` by `h` after a transformation that keeps its sides parallel to the axes.
fn upright(t: &Affine, w: f64, h: f64) -> Option<(f64, f64)> {
    if t.b.abs() < 1e-12 && t.c.abs() < 1e-12 {
        Some((w * t.a.abs(), h * t.d.abs()))
    } else if t.a.abs() < 1e-12 && t.d.abs() < 1e-12 {
        Some((h * t.c.abs(), w * t.b.abs()))
    } else {
        None
    }
}

/// A shape given in the coordinates of its aperture, placed by `t` (which ends in millimetres).
fn placed(shape: &Shape, t: &Affine, tolerance: f64) -> Shape {
    let (x, y) = t.apply((0.0, 0.0));
    match shape {
        Shape::Disc { x: cx, y: cy, r } => {
            if let Some(s) = similarity(t) {
                let (x, y) = t.apply((*cx, *cy));
                return Shape::Disc { x, y, r: r * s };
            }
        }
        Shape::Rect { w, h, .. } => {
            if let Some((w, h)) = upright(t, *w, *h) {
                return Shape::Rect { x, y, w, h };
            }
        }
        Shape::Obround { w, h, .. } => {
            if let Some((w, h)) = upright(t, *w, *h) {
                return Shape::Obround { x, y, w, h };
            }
            // a turned obround is a track
            if let Some(s) = similarity(t) {
                let half = (w - h).abs() / 2.0;
                let end = if w >= h { (half, 0.0) } else { (0.0, half) };
                let (a, b) = (t.apply((-end.0, -end.1)), t.apply(end));
                return Shape::Stroke {
                    x0: a.0,
                    y0: a.1,
                    x1: b.0,
                    y1: b.1,
                    w: w.min(*h) * s,
                };
            }
        }
        _ => {}
    }
    // the tolerance is in millimetres and the ring is made in the units of the aperture
    let grow = t.determinant().abs().sqrt().max(1e-9);
    let ring = rings(&Piece::Whole(shape.clone()), tolerance / grow).swap_remove(0);
    Shape::Region {
        pts: ring.into_iter().map(|p| t.apply(p)).collect(),
    }
}

fn turned(p: Pt, degrees: f64) -> Pt {
    Affine::rotate_degrees(degrees).apply(p)
}

fn disc(c: Pt, diameter: f64) -> Shape {
    Shape::Disc {
        x: c.0,
        y: c.1,
        r: diameter / 2.0,
    }
}

/// A rectangle of `w` by `h` centred on `c`, turned about the origin of the macro.
fn bar(c: Pt, w: f64, h: f64, rotation: f64) -> Shape {
    Shape::Region {
        pts: [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|(sx, sy)| turned((c.0 + sx * w / 2.0, c.1 + sy * h / 2.0), rotation))
            .collect(),
    }
}

/// A step of the making of an aperture.
enum Part {
    Add(Shape),
    /// Taken out of what the aperture has so far, never out of the layer.
    Cut(Shape),
    /// A moire or a thermal: made on its own, so that its gaps take nothing away from the primitives before it.
    Own(Vec<Part>),
}

/// The parts of an aperture in its own coordinates, and whether all of the aperture is there.
fn aperture_parts(file: &GerberFile, aperture: &Aperture) -> (Vec<Part>, bool) {
    let origin = (0.0, 0.0);
    let (body, hole) = match aperture {
        Aperture::Circle { diameter, hole } => (disc(origin, *diameter), *hole),
        Aperture::Rectangle { x, y, hole } => (
            Shape::Rect {
                x: 0.0,
                y: 0.0,
                w: *x,
                h: *y,
            },
            *hole,
        ),
        Aperture::Obround { x, y, hole } => (
            Shape::Obround {
                x: 0.0,
                y: 0.0,
                w: *x,
                h: *y,
            },
            *hole,
        ),
        Aperture::Polygon {
            diameter,
            vertices,
            rotation,
            hole,
        } => (
            Shape::Region {
                pts: (0..*vertices)
                    .map(|i| {
                        let a =
                            (rotation + 360.0 * f64::from(i) / f64::from(*vertices)).to_radians();
                        (diameter / 2.0 * a.cos(), diameter / 2.0 * a.sin())
                    })
                    .collect(),
            },
            *hole,
        ),
        Aperture::Macro { name, params } => {
            let Some(def) = file.macros.get(name) else {
                return (Vec::new(), false);
            };
            let read = evaluate(def, params);
            let complete = read.skipped.is_empty() && !read.primitives.is_empty();
            let mut parts = Vec::new();
            for p in &read.primitives {
                macro_parts(p, &mut parts);
            }
            return (parts, complete);
        }
        Aperture::Block { .. } => return (Vec::new(), false),
    };
    let mut parts = vec![Part::Add(body)];
    if let Some(h) = hole.filter(|h| *h > 0.0) {
        parts.push(Part::Cut(disc(origin, h)));
    }
    (parts, true)
}

fn part(add: bool, shape: Shape) -> Part {
    if add {
        Part::Add(shape)
    } else {
        Part::Cut(shape)
    }
}

fn macro_parts(primitive: &Primitive, parts: &mut Vec<Part>) {
    match primitive {
        Primitive::Circle {
            dark,
            diameter,
            center,
            rotation,
        } => parts.push(part(*dark, disc(turned(*center, *rotation), *diameter))),
        Primitive::Moire {
            center,
            outer_diameter,
            ring_thickness,
            gap,
            max_rings,
            crosshair_thickness,
            crosshair_length,
            rotation,
        } => {
            // each ring is made on its own: the hole of a ring is cut before the smaller rings are added
            let at = turned(*center, *rotation);
            let mut outer = *outer_diameter;
            let mut own = Vec::new();
            for _ in 0..*max_rings {
                if outer <= 0.0 {
                    break;
                }
                own.push(Part::Add(disc(at, outer)));
                let inner = outer - 2.0 * ring_thickness;
                if inner <= 0.0 {
                    break;
                }
                own.push(Part::Cut(disc(at, inner)));
                let next = inner - 2.0 * gap;
                if next >= outer {
                    break;
                }
                outer = next;
            }
            if *crosshair_thickness > 0.0 && *crosshair_length > 0.0 {
                let (long, wide) = (*crosshair_length, *crosshair_thickness);
                own.push(Part::Add(bar(*center, long, wide, *rotation)));
                own.push(Part::Add(bar(*center, wide, long, *rotation)));
            }
            parts.push(Part::Own(own));
        }
        Primitive::Thermal {
            center,
            outer_diameter,
            inner_diameter,
            gap,
            rotation,
        } => {
            let at = turned(*center, *rotation);
            let mut own = vec![Part::Add(disc(at, *outer_diameter))];
            if *inner_diameter > 0.0 {
                own.push(Part::Cut(disc(at, *inner_diameter)));
            }
            if *gap > 0.0 {
                let long = outer_diameter * 1.1;
                own.push(Part::Cut(bar(*center, long, *gap, *rotation)));
                own.push(Part::Cut(bar(*center, *gap, long, *rotation)));
            }
            parts.push(Part::Own(own));
        }
        other => {
            if let Some(pts) = other.corners().filter(|p| p.len() >= 3) {
                parts.push(part(other.is_dark(), Shape::Region { pts }));
            }
        }
    }
}

/// The parts of an aperture placed and composed among themselves; false when a cut could not be made.
fn build(parts: &[Part], t: &Affine, cutter: &mut Cutter, own: &mut Canvas) -> bool {
    let mut complete = true;
    for part in parts {
        match part {
            Part::Add(shape) => own
                .pieces
                .push(Piece::Whole(placed(shape, t, cutter.tolerance))),
            Part::Cut(shape) => {
                let eraser = Piece::Whole(placed(shape, t, cutter.tolerance));
                complete &= own.erase(&eraser, cutter);
            }
            Part::Own(inner) => {
                let mut alone = Canvas { pieces: Vec::new() };
                complete &= build(inner, t, cutter, &mut alone);
                own.pieces.append(&mut alone.pieces);
            }
        }
    }
    complete
}

/// What the flashes of a composed layer share: each aperture read once, and the work that is left for them.
struct Flashes {
    read: HashMap<u32, Rc<ReadAperture>>,
    left: usize,
}

struct ReadAperture {
    parts: Vec<Part>,
    complete: bool,
    /// What one flash of it asks for (see [`FLASH_WORK_PER_ITEM`]).
    work: usize,
}

/// The work of making a flash of these parts: the points of what is added, and every cut against every shape added.
fn work_of(parts: &[Part]) -> usize {
    let (mut points, mut adds, mut cuts) = (0usize, 0usize, 0usize);
    for part in parts {
        match part {
            Part::Add(Shape::Region { pts }) => {
                points = points.saturating_add(pts.len());
                adds += 1;
            }
            Part::Add(_) => {
                points = points.saturating_add(1);
                adds += 1;
            }
            Part::Cut(_) => cuts += 1,
            Part::Own(inner) => points = points.saturating_add(work_of(inner)),
        }
    }
    points
        .saturating_add(cuts.saturating_mul(adds.max(1)))
        .max(1)
}

/// The pieces of one flash: a hole of an aperture never takes copper of the layer away.
fn flash(
    file: &GerberFile,
    number: u32,
    t: &Affine,
    cutter: &mut Cutter,
    scene: &mut Scene,
    flashes: &mut Flashes,
) -> Vec<Piece> {
    let Some(aperture) = file.apertures.get(&number) else {
        note(scene, "a flash with no aperture selected is not drawn");
        return Vec::new();
    };
    let read = flashes
        .read
        .entry(number)
        .or_insert_with(|| {
            let (parts, complete) = aperture_parts(file, aperture);
            let work = work_of(&parts);
            Rc::new(ReadAperture {
                parts,
                complete,
                work,
            })
        })
        .clone();
    if read.work > flashes.left {
        flashes.left = 0;
        note(scene, SHAPE_LIMIT_NOTE);
        return Vec::new();
    }
    flashes.left -= read.work;
    if !read.complete {
        note(scene, MACRO_NOT_DRAWN);
    }
    let mut own = Canvas { pieces: Vec::new() };
    if !build(&read.parts, t, cutter, &mut own) {
        note(scene, CUT_NOT_DRAWN);
    }
    own.pieces
}

/// The pieces a thing of the image draws, in millimetres.
fn pieces_of(
    file: &GerberFile,
    item: &Item,
    k: f64,
    cutter: &mut Cutter,
    scene: &mut Scene,
    flashes: &mut Flashes,
) -> Vec<Piece> {
    let mm = |p: Pt| (p.0 * k, p.1 * k);
    let tolerance = cutter.tolerance;
    let track = |a: Pt, b: Pt, w: f64| Shape::Stroke {
        x0: a.0,
        y0: a.1,
        x1: b.0,
        y1: b.1,
        w,
    };
    let arc = |from: Pt, to: Pt, center: Pt, clockwise: bool| {
        arc_points_with(
            from,
            to,
            (center.0 - from.0, center.1 - from.1),
            clockwise,
            QuadrantMode::Multi,
            tolerance,
        )
    };
    match item {
        Item::Flash {
            aperture,
            transform,
        } => flash(
            file,
            *aperture,
            &transform.then(Affine::scale(k, k)),
            cutter,
            scene,
            flashes,
        ),
        Item::Stroke {
            aperture,
            from,
            to,
            pen,
        } => {
            let (a, b) = (mm(*from), mm(*to));
            match file.apertures.get(aperture) {
                Some(Aperture::Circle { diameter, .. }) => {
                    let s = similarity(pen).unwrap_or(1.0);
                    vec![Piece::Whole(track(a, b, diameter * s * k))]
                }
                Some(Aperture::Rectangle { x, y, .. }) | Some(Aperture::Obround { x, y, .. }) => {
                    if matches!(file.apertures.get(aperture), Some(Aperture::Obround { .. })) {
                        note(scene, OBROUND_PEN);
                    }
                    let Some((w, h)) = upright(pen, *x, *y) else {
                        note(scene, NO_PEN);
                        return Vec::new();
                    };
                    vec![Piece::Whole(Shape::Region {
                        pts: swept_rectangle(a, b, w * k, h * k),
                    })]
                }
                _ => {
                    note(scene, NO_PEN);
                    Vec::new()
                }
            }
        }
        Item::ArcStroke {
            aperture,
            from,
            to,
            center,
            clockwise,
            pen,
        } => {
            let Some(Aperture::Circle { diameter, .. }) = file.apertures.get(aperture) else {
                note(scene, NO_ROUND_PEN);
                return Vec::new();
            };
            let w = diameter * similarity(pen).unwrap_or(1.0) * k;
            arc(mm(*from), mm(*to), mm(*center), *clockwise)
                .windows(2)
                .map(|p| Piece::Whole(track(p[0], p[1], w)))
                .collect()
        }
        Item::Region { contours } => contours
            .iter()
            .filter_map(|c| {
                let mut pts = vec![mm(c.start)];
                for s in &c.segments {
                    match s {
                        Segment::Line { to } => pts.push(mm(*to)),
                        Segment::Arc {
                            to,
                            center,
                            clockwise,
                        } => {
                            let from = pts[pts.len() - 1];
                            pts.extend(
                                arc(from, mm(*to), mm(*center), *clockwise)
                                    .into_iter()
                                    .skip(1),
                            );
                        }
                    }
                }
                (pts.len() >= 3).then_some(Piece::Whole(Shape::Region { pts }))
            })
            .collect(),
    }
}

/// Whether the polarity of an item is turned over: a block flashed with clear polarity turns over everything in it, once for each such flash round the item.
fn turned_over(image: &Image, mut group: Option<usize>) -> bool {
    let mut over = false;
    while let Some(g) = group.and_then(|i| image.groups.get(i)) {
        over ^= g.polarity == Polarity::Clear;
        group = g.parent;
    }
    over
}

/// The opposite of a layer, for a negative image (`IPNEG`): what the box of everything the layer draws holds and the layer does not, and whether every cut could be made
/// (what could not be cut is left out). `None` when there is nothing to invert.
fn inverted(layer: &Canvas, cutter: &mut Cutter) -> Option<(Canvas, bool)> {
    let [x0, y0, x1, y1] = layer.pieces.iter().map(bbox).fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[2]),
                b[3].max(p[3]),
            ]
        },
    );
    if ![x0, y0, x1, y1].iter().all(|v| v.is_finite()) || x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut opposite = Canvas {
        pieces: vec![Piece::Whole(Shape::Rect {
            x: (x0 + x1) / 2.0,
            y: (y0 + y1) / 2.0,
            w: x1 - x0,
            h: y1 - y0,
        })],
    };
    let complete = opposite.erase_all(&layer.pieces, cutter);
    Some((opposite, complete))
}

fn composed(file: &GerberFile, options: &SceneOptions, compose: &Compose) -> Scene {
    let mut scene = Scene::default();
    let mut file = std::borrow::Cow::Borrowed(file);
    let repeats = |c: &Command| matches!(c.op, Operation::StepRepeat(_));
    // a repeat left by the limit is drawn once, as the layer that is not composed draws it
    if file
        .commands
        .iter()
        .any(|c| matches!(c.op, Operation::StepRepeat(Some(_))))
    {
        note(&mut scene, "step and repeat is not drawn");
        file.to_mut().commands.retain(|c| !repeats(c));
    }
    let file = file.as_ref();
    tracks_under_transforms(file, &file.commands, &mut scene);
    for a in file.apertures.values() {
        if let Aperture::Block { commands } = a {
            tracks_under_transforms(file, commands, &mut scene);
        }
    }
    let image = resolve_with(
        file,
        &ResolveLimits {
            max_items: compose.max_items,
            ..ResolveLimits::default()
        },
    );
    for d in &image.diagnostics {
        let text = match d.code {
            c if c == codes::IMAGE_TOO_LARGE
                || c == codes::BLOCK_APERTURE_CYCLE
                || c == codes::BLOCK_APERTURE_INVALID =>
            {
                BLOCK_NOT_DRAWN
            }
            c if c == codes::ARC_CENTRE_MISSING => NO_ROUND_PEN,
            _ => "a flash with no aperture selected is not drawn",
        };
        note(&mut scene, text);
    }
    let k = file.units.unwrap_or(Units::Millimetres).to_mm(1.0);
    let mut cutter = Cutter {
        tolerance: options.arc_tolerance_mm,
        left: compose.max_cuts,
        max_edges: compose
            .max_cuts
            .saturating_mul(EDGES_PER_CUT)
            .max(MIN_CUT_EDGES),
    };
    let mut layer = Canvas { pieces: Vec::new() };
    // the clear shapes since the last dark one, taken away together
    let mut clears: Vec<Piece> = Vec::new();
    let mut flashes = Flashes {
        read: HashMap::new(),
        left: compose.max_items.saturating_mul(FLASH_WORK_PER_ITEM),
    };
    for item in &image.items {
        let clear = (item.polarity == Polarity::Clear) != turned_over(&image, item.group);
        let pieces = pieces_of(file, &item.shape, k, &mut cutter, &mut scene, &mut flashes);
        if clear {
            clears.extend(pieces);
            continue;
        }
        if pieces.is_empty() {
            continue;
        }
        if !layer.erase_all(&clears, &mut cutter) {
            note(&mut scene, CUT_NOT_DRAWN);
        }
        clears.clear();
        layer.pieces.extend(pieces);
    }
    if !layer.erase_all(&clears, &mut cutter) {
        note(&mut scene, CUT_NOT_DRAWN);
    }
    if file.image.negative {
        match inverted(&layer, &mut cutter) {
            Some((opposite, complete)) => {
                layer = opposite;
                if !complete {
                    note(&mut scene, CUT_NOT_DRAWN);
                }
            }
            None => note(&mut scene, NEGATIVE_AS_POSITIVE),
        }
    }
    let mut lost = false;
    scene.shapes = layer
        .pieces
        .into_iter()
        .filter_map(|p| match p {
            Piece::Whole(s) => Some(s),
            Piece::Cut(r) => {
                let pts = keyhole(r);
                lost |= pts.is_none();
                pts.map(|pts| Shape::Region { pts })
            }
        })
        .collect();
    if lost {
        note(&mut scene, CUT_NOT_DRAWN);
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, side: f64, clockwise: bool) -> Vec<Pt> {
        let mut ring = vec![(x, 0.0), (x + side, 0.0), (x + side, side), (x, side)];
        if clockwise {
            ring.reverse();
        }
        ring
    }

    #[test]
    fn a_hole_with_no_outline_that_holds_it_is_told_and_not_lost() {
        let outside = Region {
            rings: vec![square(0.0, 10.0, false), square(20.0, 1.0, true)],
        };
        assert!(split(outside).is_none());
        assert!(keyhole(vec![square(0.0, 10.0, false), square(20.0, 1.0, true)]).is_none());
        let inside = Region {
            rings: vec![square(0.0, 10.0, false), square(2.0, 1.0, true)],
        };
        assert_eq!(split(inside).map(|p| p.len()), Some(1));
    }
}
