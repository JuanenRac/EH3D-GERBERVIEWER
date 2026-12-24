// =============================================================================
// EH3D-GERBERVIEWER - src/draw.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the window draws for the shapes of a layer: the shapes themselves and, for each filled region, the triangles that cover it (the screen fills triangles, and a region of copper
//! is often not convex: a pour that was cut has thousands of corners and its holes are joined to its outline by slits of no width). Nothing here needs a screen.

use std::collections::BTreeMap;

use crate::scene::Shape;

/// Three corners, as places in the list of points of a filled region.
pub type Tri = [u32; 3];

/// The work the regions of one layer may ask for, when the settings say nothing: a corner costs 1, each side that a horizontal strip of a region crosses costs 1 and each piece
/// that is made costs `PIECE_WORK`.
pub const DEFAULT_FILL_MAX_WORK: usize = 20_000_000;
/// What one piece of the filling costs; it bounds the memory the triangles take.
const PIECE_WORK: usize = 8;
/// A side of a piece shorter than this (in millimetres) is no side: the two sides of a slit.
const NO_WIDTH: f64 = 1e-9;

/// The triangles that cover a region, with their own corners.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fill {
    pub pts: Vec<(f64, f64)>,
    pub tris: Vec<Tri>,
}

/// The shapes of a layer with the filling of each region (empty for the other shapes).
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub fills: Vec<Fill>,
    /// How many regions are drawn as an outline only, because filling them would pass the limit of work.
    pub outlined: usize,
}

impl Drawing {
    pub fn new(shapes: &[Shape]) -> Drawing {
        Drawing::with_limit(shapes, DEFAULT_FILL_MAX_WORK)
    }

    /// The same with another limit for the work of filling all the regions together.
    pub fn with_limit(shapes: &[Shape], max_work: usize) -> Drawing {
        let mut work = max_work;
        let mut outlined = 0;
        let fills = shapes
            .iter()
            .map(|s| match s {
                Shape::Region { pts } => fill_region(pts, &mut work).unwrap_or_else(|| {
                    outlined += 1;
                    Fill::default()
                }),
                _ => Fill::default(),
            })
            .collect();
        Drawing {
            shapes: shapes.to_vec(),
            fills,
            outlined,
        }
    }

    /// The box round every shape as its two corners, or `None` when there is nothing.
    pub fn extent(&self) -> Option<((f64, f64), (f64, f64))> {
        let mut lo = (f64::INFINITY, f64::INFINITY);
        let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut put = |x: f64, y: f64, pad: f64| {
            lo = (lo.0.min(x - pad), lo.1.min(y - pad));
            hi = (hi.0.max(x + pad), hi.1.max(y + pad));
        };
        for s in &self.shapes {
            match s {
                Shape::Disc { x, y, r } => put(*x, *y, *r),
                Shape::Rect { x, y, w, h } | Shape::Obround { x, y, w, h } => {
                    put(*x, *y, w.max(*h) / 2.0)
                }
                Shape::Stroke { x0, y0, x1, y1, w } => {
                    put(*x0, *y0, w / 2.0);
                    put(*x1, *y1, w / 2.0);
                }
                Shape::Region { pts } => pts.iter().for_each(|p| put(p.0, p.1, 0.0)),
            }
        }
        (lo.0.is_finite() && hi.0.is_finite() && lo.1.is_finite() && hi.1.is_finite())
            .then_some((lo, hi))
    }
}

/// A side of a region that is not horizontal, from its lower end to its upper end.
struct Side {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

impl Side {
    fn x_at(&self, y: f64) -> f64 {
        if y == self.y1 {
            self.x1
        } else {
            self.x0 + (self.x1 - self.x0) * ((y - self.y0) / (self.y1 - self.y0))
        }
    }
}

fn spend(work: &mut usize, cost: usize) -> Option<()> {
    *work = work.checked_sub(cost)?;
    Some(())
}

/// The piece between two sides from the height `from` to the height `to`, as one or two triangles that turn anticlockwise.
fn piece(
    out: &mut Fill,
    left: &Side,
    right: &Side,
    from: f64,
    to: f64,
    work: &mut usize,
) -> Option<()> {
    let (a, b) = (left.x_at(from), right.x_at(from));
    let (d, c) = (left.x_at(to), right.x_at(to));
    let (bottom, top) = (b - a > NO_WIDTH, c - d > NO_WIDTH);
    if !(bottom || top) {
        return Some(());
    }
    spend(work, PIECE_WORK)?;
    let n = u32::try_from(out.pts.len()).ok()?;
    out.pts.extend([(a, from), (b, from), (c, to), (d, to)]);
    if bottom {
        out.tris.push([n, n + 1, n + 2]);
    }
    if top {
        out.tris.push([n, n + 2, n + 3]);
    }
    Some(())
}

/// The triangles that cover what is inside a region by the even-odd rule, cut in horizontal strips between the heights of its corners; a piece that goes on between the same two
/// sides is one piece. A region with fewer than three corners, with no area or with a number that is not finite has none. `None` when it asks for more work than is left, which is
/// taken from `work`.
pub fn fill_region(pts: &[(f64, f64)], work: &mut usize) -> Option<Fill> {
    let mut out = Fill::default();
    if pts.len() < 3 || pts.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Some(out);
    }
    spend(work, pts.len())?;
    let mut sides: Vec<Side> = Vec::with_capacity(pts.len());
    for (i, &p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        if p.1 != q.1 {
            let (lo, hi) = if p.1 < q.1 { (p, q) } else { (q, p) };
            sides.push(Side {
                x0: lo.0,
                y0: lo.1,
                x1: hi.0,
                y1: hi.1,
            });
        }
    }
    sides.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    let mut heights: Vec<f64> = sides.iter().flat_map(|s| [s.y0, s.y1]).collect();
    heights.sort_by(f64::total_cmp);
    heights.dedup();
    let mut next = 0;
    let mut active: Vec<usize> = Vec::new();
    // the pieces that are still growing: the two sides and the height each one started at
    let mut open: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for strip in heights.windows(2) {
        let (from, to) = (strip[0], strip[1]);
        active.retain(|&s| sides[s].y1 > from);
        while next < sides.len() && sides[next].y0 <= from {
            active.push(next);
            next += 1;
        }
        spend(work, active.len())?;
        let middle = from + (to - from) / 2.0;
        active.sort_by(|&a, &b| sides[a].x_at(middle).total_cmp(&sides[b].x_at(middle)));
        let mut still = BTreeMap::new();
        for pair in active.as_chunks::<2>().0 {
            let key = (pair[0], pair[1]);
            still.insert(key, open.remove(&key).unwrap_or(from));
        }
        for ((l, r), start) in std::mem::replace(&mut open, still) {
            piece(&mut out, &sides[l], &sides[r], start, from, work)?;
        }
    }
    if let Some(&end) = heights.last() {
        for ((l, r), start) in open {
            piece(&mut out, &sides[l], &sides[r], start, end, work)?;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(pts: &[(f64, f64)]) -> Fill {
        let mut work = DEFAULT_FILL_MAX_WORK;
        fill_region(pts, &mut work).expect("within the limit")
    }

    fn area_of(f: &Fill) -> f64 {
        f.tris
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| f.pts[i as usize]);
                let area = ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)) / 2.0;
                assert!(area >= 0.0, "a triangle turns the wrong way");
                area
            })
            .sum()
    }

    fn ring(n: usize) -> Vec<(f64, f64)> {
        (0..n)
            .map(|k| {
                let a = k as f64 / n as f64 * std::f64::consts::TAU;
                (a.cos(), a.sin())
            })
            .collect()
    }

    fn ring_area(n: usize) -> f64 {
        n as f64 / 2.0 * (std::f64::consts::TAU / n as f64).sin()
    }

    #[test]
    fn a_square_in_either_direction_is_two_triangles_with_its_area() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let mut other = square;
        other.reverse();
        for pts in [square, other] {
            let f = filled(&pts);
            assert_eq!(f.tris.len(), 2);
            assert!((area_of(&f) - 4.0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_concave_l_is_covered_exactly() {
        // an L: 3 x 3 with the corner of 2 x 2 taken out, area 5
        let l = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ];
        assert!((area_of(&filled(&l)) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_hole_joined_by_a_slit_stays_empty() {
        // a square of 10 with a square hole of 2, the slit goes from the left side to the hole
        let pts = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
            (0.0, 4.0),
            (4.0, 4.0),
            (4.0, 6.0),
            (6.0, 6.0),
            (6.0, 4.0),
            (4.0, 4.0),
            (0.0, 4.0),
        ];
        assert!((area_of(&filled(&pts)) - 96.0).abs() < 1e-9);
    }

    #[test]
    fn what_cannot_be_filled_gives_no_triangles() {
        assert!(filled(&[]).tris.is_empty());
        assert!(filled(&[(0.0, 0.0), (1.0, 1.0)]).tris.is_empty());
        assert!(filled(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)])
            .tris
            .is_empty());
        assert!(filled(&[(0.0, 0.0), (f64::NAN, 1.0), (2.0, 0.0)])
            .tris
            .is_empty());
    }

    #[test]
    fn a_region_of_many_more_than_400_corners_is_covered() {
        for n in [401, 5_000, 60_000] {
            let f = filled(&ring(n));
            assert!((area_of(&f) - ring_area(n)).abs() < 1e-6, "{n}");
            assert!(f.tris.len() <= 2 * n, "{n}: {}", f.tris.len());
        }
    }

    #[test]
    fn a_region_past_the_limit_of_work_is_counted_as_outlined() {
        let shapes = [
            Shape::Region { pts: ring(1_000) },
            Shape::Region {
                pts: vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            },
        ];
        let small = Drawing::with_limit(&shapes, 100);
        assert_eq!(small.outlined, 1);
        assert!(small.fills[0].tris.is_empty());
        assert!(!small.fills[1].tris.is_empty());
        assert_eq!(Drawing::with_limit(&shapes, 0).outlined, 2);
        assert_eq!(Drawing::new(&shapes).outlined, 0);
    }

    #[test]
    fn the_drawing_keeps_a_filling_for_each_shape() {
        let d = Drawing::new(&[
            Shape::Disc {
                x: 0.0,
                y: 0.0,
                r: 1.0,
            },
            Shape::Region {
                pts: vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            },
        ]);
        assert_eq!(d.shapes.len(), 2);
        assert!(d.fills[0].tris.is_empty());
        assert!(!d.fills[1].tris.is_empty());
    }

    #[test]
    fn the_extent_covers_the_width_of_the_tracks() {
        let d = Drawing::new(&[Shape::Stroke {
            x0: 0.0,
            y0: 0.0,
            x1: 10.0,
            y1: 0.0,
            w: 2.0,
        }]);
        let (lo, hi) = d.extent().unwrap();
        assert_eq!(lo, (-1.0, -1.0));
        assert_eq!(hi, (11.0, 1.0));
        assert!(Drawing::default().extent().is_none());
    }
}
