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

/// A layer as the picture of the window paints it.
pub struct Paint<'a> {
    pub drawing: &'a Drawing,
    pub rgb: (u8, u8, u8),
    /// From 0 (nothing) to 1 (solid), for the layer as a whole.
    pub opacity: f64,
}

/// Where a point of the board is in the picture: `(x0 + x * scale, y0 - y * scale)` in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map {
    pub x0: f64,
    pub y0: f64,
    pub scale: f64,
}

/// The picture of the layers: rows from the top, four numbers for each pixel (red, green, blue already multiplied by the alpha, and the alpha).
#[derive(Debug, Clone, PartialEq)]
pub struct Painted {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
    /// How many shapes were painted and how many were left out for being outside the picture.
    pub drawn: usize,
    pub outside: usize,
}

/// The lines of samples of a row of pixels of a region.
const SAMPLES: usize = 4;

/// How much of each pixel one layer covers (0 to 255) and the box of the pixels touched.
struct Coverage {
    width: usize,
    height: usize,
    cells: Vec<u8>,
    /// First and last column and row touched, the last one not included.
    touched: Option<(usize, usize, usize, usize)>,
}

impl Coverage {
    /// The pixels of a box given in pixels, or `None` when it is outside the picture or not a number.
    fn clip(&self, lo: (f64, f64), hi: (f64, f64)) -> Option<(usize, usize, usize, usize)> {
        let (w, h) = (self.width as f64, self.height as f64);
        // a comparison with a number that is not one is false, so such a box is left out
        let inside = hi.0 > 0.0 && hi.1 > 0.0 && lo.0 < w && lo.1 < h;
        inside.then(|| {
            (
                lo.0.max(0.0).floor() as usize,
                lo.1.max(0.0).floor() as usize,
                hi.0.min(w).ceil() as usize,
                hi.1.min(h).ceil() as usize,
            )
        })
    }

    fn touch(&mut self, b: (usize, usize, usize, usize)) {
        let t = self.touched.unwrap_or(b);
        self.touched = Some((t.0.min(b.0), t.1.min(b.1), t.2.max(b.2), t.3.max(b.3)));
    }

    /// The most of what was there and the new value: two shapes of one layer do not add up.
    fn put(&mut self, x: usize, y: usize, value: f64) {
        let v = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
        let cell = &mut self.cells[y * self.width + x];
        *cell = (*cell).max(v);
    }

    /// Covers by the value of `at`, taken at the centre of each pixel, the pixels of a box.
    fn area(&mut self, b: (usize, usize, usize, usize), at: impl Fn(f64, f64) -> f64) {
        self.touch(b);
        for y in b.1..b.3 {
            for x in b.0..b.2 {
                self.put(x, y, at(x as f64 + 0.5, y as f64 + 0.5));
            }
        }
    }

    /// A rectangle with its corners rounded; `true` when some of it is in the picture.
    fn rounded(&mut self, c: (f64, f64), half: (f64, f64), round: f64) -> bool {
        let lo = (c.0 - half.0, c.1 - half.1);
        let hi = (c.0 + half.0, c.1 + half.1);
        let Some(b) = self.clip(lo, hi) else {
            return false;
        };
        if round <= 0.0 {
            // the exact part of each pixel that the rectangle holds
            self.area(b, |x, y| {
                let across = (hi.0.min(x + 0.5) - lo.0.max(x - 0.5)).max(0.0);
                let down = (hi.1.min(y + 0.5) - lo.1.max(y - 0.5)).max(0.0);
                across * down
            });
        } else {
            self.area(b, |x, y| {
                let qx = (x - c.0).abs() - (half.0 - round);
                let qy = (y - c.1).abs() - (half.1 - round);
                let distance = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - round;
                0.5 - distance
            });
        }
        true
    }

    /// A line of this half width with round ends; `true` when some of it is in the picture.
    fn capsule(&mut self, a: (f64, f64), b: (f64, f64), half: f64) -> bool {
        let reach = half + 1.0;
        let Some(clip) = self.clip(
            (a.0.min(b.0) - reach, a.1.min(b.1) - reach),
            (a.0.max(b.0) + reach, a.1.max(b.1) + reach),
        ) else {
            return false;
        };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length2 = dx * dx + dy * dy;
        self.touch(clip);
        for y in clip.1..clip.3 {
            let py = y as f64 + 0.5;
            let (mut from, mut to) = (clip.0, clip.2);
            // a long slanted line has a big box: each row looks only at the pixels near the line
            if dy.abs() > 1e-9 {
                let middle = a.0 + dx * ((py - a.1) / dy);
                let across = reach * length2.sqrt() / dy.abs();
                from = from.max((middle - across).floor().max(0.0) as usize);
                to = to.min((middle + across).ceil().max(0.0) as usize);
            }
            for x in from..to {
                let px = x as f64 + 0.5;
                let t = if length2 > 0.0 {
                    (((px - a.0) * dx + (py - a.1) * dy) / length2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let distance = (px - a.0 - t * dx).hypot(py - a.1 - t * dy);
                self.put(x, y, half + 0.5 - distance);
            }
        }
        true
    }

    /// What is inside a polygon by the even-odd rule, the same rule as `fill_region`.
    fn polygon(&mut self, pts: &[(f64, f64)]) -> bool {
        let mut lo = (f64::INFINITY, f64::INFINITY);
        let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in pts {
            if !(p.0.is_finite() && p.1.is_finite()) {
                return false;
            }
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let Some(b) = self.clip(lo, hi) else {
            return false;
        };
        // the sides that are not horizontal, from their upper end, in the order they begin
        let mut sides: Vec<((f64, f64), (f64, f64))> = pts
            .iter()
            .zip(pts.iter().cycle().skip(1))
            .filter(|(p, q)| p.1 != q.1)
            .map(|(&p, &q)| if p.1 < q.1 { (p, q) } else { (q, p) })
            .collect();
        sides.sort_by(|a, c| a.0 .1.total_cmp(&c.0 .1));
        self.touch(b);
        let mut next = 0;
        let mut active: Vec<usize> = Vec::new();
        let mut crossings: Vec<f64> = Vec::new();
        let mut row = vec![0.0_f64; b.2 - b.0];
        for y in b.1..b.3 {
            row.fill(0.0);
            for sample in 0..SAMPLES {
                let at = y as f64 + (sample as f64 + 0.5) / SAMPLES as f64;
                while next < sides.len() && sides[next].0 .1 <= at {
                    active.push(next);
                    next += 1;
                }
                active.retain(|&s| sides[s].1 .1 > at);
                crossings.clear();
                crossings.extend(active.iter().map(|&s| {
                    let (p, q) = sides[s];
                    p.0 + (q.0 - p.0) * ((at - p.1) / (q.1 - p.1))
                }));
                crossings.sort_by(f64::total_cmp);
                for span in crossings.as_chunks::<2>().0 {
                    let from = span[0].max(b.0 as f64);
                    let to = span[1].min(b.2 as f64);
                    let mut x = from;
                    while x < to {
                        let column = x.floor();
                        let end = (column + 1.0).min(to);
                        row[column as usize - b.0] += (end - x) / SAMPLES as f64;
                        x = end;
                    }
                }
            }
            for (i, &value) in row.iter().enumerate() {
                self.put(b.0 + i, y, value);
            }
        }
        true
    }

    /// Paints what is covered over the picture with the colour and the opacity of the layer, and empties the coverage.
    fn lay(&mut self, pixels: &mut [[u8; 4]], rgb: (u8, u8, u8), opacity: f64) {
        let Some((x0, y0, x1, y1)) = self.touched.take() else {
            return;
        };
        let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
        let part = |v: u32, of: u32| (v * of + 127) / 255;
        for y in y0..y1 {
            let row = y * self.width + x0..y * self.width + x1;
            for (cell, pixel) in self.cells[row.clone()].iter_mut().zip(&mut pixels[row]) {
                let covered = u32::from(std::mem::take(cell));
                let a = part(alpha, covered);
                if a == 0 {
                    continue;
                }
                let over = [u32::from(rgb.0), u32::from(rgb.1), u32::from(rgb.2), 255];
                for (below, c) in pixel.iter_mut().zip(over) {
                    *below = (part(c, a) + part(u32::from(*below), 255 - a)).min(255) as u8;
                }
            }
        }
    }
}

/// Paints the layers in order, each one as a whole: the shapes of a layer are gathered first and the opacity is applied once, so it does not add up where they overlap. A pad or a track
/// thinner than a pixel is widened to be seen, and a region past the limit of work of its drawing is an outline.
pub fn paint_layers(layers: &[Paint<'_>], map: Map, width: usize, height: usize) -> Painted {
    let mut out = Painted {
        width,
        height,
        pixels: vec![[0; 4]; width * height],
        drawn: 0,
        outside: 0,
    };
    let mut cover = Coverage {
        width,
        height,
        cells: vec![0; width * height],
        touched: None,
    };
    let at = |x: f64, y: f64| (map.x0 + x * map.scale, map.y0 - y * map.scale);
    for layer in layers {
        for (shape, filling) in layer.drawing.shapes.iter().zip(&layer.drawing.fills) {
            let seen = match shape {
                Shape::Disc { x, y, r } => {
                    let r = (r * map.scale).max(0.6);
                    cover.rounded(at(*x, *y), (r, r), r)
                }
                Shape::Rect { x, y, w, h } => {
                    let half = (
                        (w * map.scale).max(1.0) / 2.0,
                        (h * map.scale).max(1.0) / 2.0,
                    );
                    cover.rounded(at(*x, *y), half, 0.0)
                }
                Shape::Obround { x, y, w, h } => {
                    let half = (
                        (w * map.scale).max(1.0) / 2.0,
                        (h * map.scale).max(1.0) / 2.0,
                    );
                    cover.rounded(at(*x, *y), half, half.0.min(half.1))
                }
                Shape::Stroke { x0, y0, x1, y1, w } => {
                    let half = (w * map.scale).max(1.0) / 2.0;
                    cover.capsule(at(*x0, *y0), at(*x1, *y1), half)
                }
                Shape::Region { pts } => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(|p| at(p.0, p.1)).collect();
                    if filling.tris.is_empty() {
                        let mut seen = false;
                        for (p, q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
                            seen |= cover.capsule(*p, *q, 0.5);
                        }
                        seen
                    } else {
                        cover.polygon(&pts)
                    }
                }
            };
            if seen {
                out.drawn += 1;
            } else {
                out.outside += 1;
            }
        }
        cover.lay(&mut out.pixels, layer.rgb, layer.opacity);
    }
    out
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

    const MAP: Map = Map {
        x0: 0.0,
        y0: 40.0,
        scale: 4.0,
    };

    fn painted(layers: &[(&Drawing, (u8, u8, u8), f64)]) -> Painted {
        let layers: Vec<Paint> = layers
            .iter()
            .map(|&(drawing, rgb, opacity)| Paint {
                drawing,
                rgb,
                opacity,
            })
            .collect();
        paint_layers(&layers, MAP, 40, 40)
    }

    /// The pixel of a point of the board.
    fn pixel(p: &Painted, x: f64, y: f64) -> [u8; 4] {
        p.pixels[(40.0 - y * 4.0) as usize * p.width + (x * 4.0) as usize]
    }

    #[test]
    fn the_shapes_of_a_layer_do_not_add_up_where_they_overlap() {
        let square = vec![(1.0, 1.0), (7.0, 1.0), (7.0, 7.0), (1.0, 7.0)];
        let d = Drawing::new(&[
            Shape::Region { pts: square },
            Shape::Disc {
                x: 4.0,
                y: 4.0,
                r: 2.0,
            },
            Shape::Stroke {
                x0: 2.0,
                y0: 4.0,
                x1: 9.0,
                y1: 4.0,
                w: 1.0,
            },
            Shape::Rect {
                x: 4.0,
                y: 4.0,
                w: 2.0,
                h: 2.0,
            },
            Shape::Obround {
                x: 4.0,
                y: 4.0,
                w: 3.0,
                h: 1.0,
            },
        ]);
        let p = painted(&[(&d, (200, 100, 0), 0.5)]);
        // five shapes on top of one another in the middle, one alone near the corner and one past the square
        for at in [(4.0, 4.0), (1.5, 1.5), (8.5, 4.0)] {
            assert_eq!(pixel(&p, at.0, at.1), [100, 50, 0, 128], "{at:?}");
        }
        assert_eq!(pixel(&p, 9.0, 9.0), [0, 0, 0, 0]);
        assert_eq!((p.drawn, p.outside), (5, 0));
    }

    #[test]
    fn two_layers_add_up_and_the_upper_one_is_over_the_lower_one() {
        let d = Drawing::new(&[Shape::Disc {
            x: 4.0,
            y: 4.0,
            r: 3.0,
        }]);
        let p = painted(&[(&d, (255, 0, 0), 1.0), (&d, (0, 0, 255), 0.5)]);
        assert_eq!(pixel(&p, 4.0, 4.0), [127, 0, 128, 255]);
    }

    #[test]
    fn a_hole_joined_by_a_slit_is_not_painted() {
        let d = Drawing::new(&[Shape::Region {
            pts: vec![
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
            ],
        }]);
        let p = painted(&[(&d, (10, 20, 30), 1.0)]);
        assert_eq!(pixel(&p, 2.0, 2.0), [10, 20, 30, 255]);
        assert_eq!(pixel(&p, 2.0, 4.0), [10, 20, 30, 255]);
        assert_eq!(pixel(&p, 5.0, 5.0), [0, 0, 0, 0]);
    }

    #[test]
    fn a_region_past_the_limit_is_painted_as_an_outline() {
        let d = Drawing::with_limit(
            &[Shape::Region {
                pts: vec![(1.0, 1.0), (9.0, 1.0), (9.0, 9.0), (1.0, 9.0)],
            }],
            0,
        );
        let p = painted(&[(&d, (10, 20, 30), 1.0)]);
        assert_eq!(pixel(&p, 5.0, 5.0), [0, 0, 0, 0]);
        assert!(pixel(&p, 5.0, 1.0)[3] > 0);
    }

    #[test]
    fn what_is_outside_the_picture_is_left_out_and_counted() {
        let d = Drawing::new(&[
            Shape::Disc {
                x: 500.0,
                y: 4.0,
                r: 1.0,
            },
            Shape::Stroke {
                x0: -90.0,
                y0: -90.0,
                x1: -80.0,
                y1: -80.0,
                w: 1.0,
            },
            Shape::Rect {
                x: f64::NAN,
                y: 0.0,
                w: 1.0,
                h: 1.0,
            },
            Shape::Region {
                pts: vec![(50.0, 50.0), (60.0, 50.0), (55.0, 60.0)],
            },
            // a long slanted track that crosses the whole picture
            Shape::Stroke {
                x0: -100.0,
                y0: -100.0,
                x1: 100.0,
                y1: 100.0,
                w: 1.0,
            },
        ]);
        let p = painted(&[(&d, (10, 20, 30), 1.0)]);
        assert_eq!((p.drawn, p.outside), (1, 4));
        for k in 1..9 {
            let at = f64::from(k);
            assert_eq!(pixel(&p, at, at)[3], 255, "{k}");
        }
        assert_eq!(pixel(&p, 2.0, 8.0), [0, 0, 0, 0]);
    }

    /// Prints the time of painting a big layer; run with `cargo test --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measure of time, not a check"]
    fn time_of_the_picture_of_a_big_layer() {
        let mut shapes = Vec::new();
        for i in 0..400 {
            for j in 0..400 {
                let (x, y) = (f64::from(i) * 0.25, f64::from(j) * 0.25);
                shapes.push(Shape::Disc { x, y, r: 0.08 });
                shapes.push(Shape::Stroke {
                    x0: x,
                    y0: y,
                    x1: x + 0.2,
                    y1: y + 0.1,
                    w: 0.05,
                });
            }
        }
        shapes.push(Shape::Region {
            pts: ring(20_000)
                .iter()
                .map(|p| (50.0 + 45.0 * p.0, 50.0 + 45.0 * p.1))
                .collect(),
        });
        let d = Drawing::new(&shapes);
        for (name, scale) in [("whole board", 9.0), ("zoomed x10", 90.0)] {
            let map = Map {
                x0: 800.0 - 50.0 * scale,
                y0: 450.0 + 50.0 * scale,
                scale,
            };
            let start = std::time::Instant::now();
            let p = paint_layers(
                &[Paint {
                    drawing: &d,
                    rgb: (200, 100, 0),
                    opacity: 0.85,
                }],
                map,
                1600,
                900,
            );
            println!(
                "picture {name}: {} shapes, {} painted, {} outside, 1600x900 in {:?}",
                shapes.len(),
                p.drawn,
                p.outside,
                start.elapsed()
            );
        }
    }
}
