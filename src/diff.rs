// =============================================================================
// EH3D-GERBERVIEWER - src/diff.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What was added and what was removed between two revisions of one layer. Both are painted on the same grid of square pixels and compared pixel by pixel, so the areas are as exact
//! as the pixel is small. A change too thin for the pixel may not show in it: the shapes themselves are compared too, and the two are never called the same when they are not.

use crate::draw::{paint_layers, Drawing, Map, Paint};
use crate::scene::Shape;

/// The side of a pixel when none is asked, in millimetres.
pub const DEFAULT_RESOLUTION_MM: f64 = 0.05;
/// The most pixels of a comparison and the longest side of it: a bigger board gets a bigger pixel.
pub const MAX_PIXELS: usize = 4_000_000;
pub const MAX_SIDE: usize = 4096;

/// What one pixel of the comparison holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pixel {
    Empty,
    /// Covered in both revisions.
    Same,
    /// Covered in the old one only.
    Removed,
    /// Covered in the new one only.
    Added,
}

/// The comparison of two revisions.
#[derive(Debug, Clone, PartialEq)]
pub struct Difference {
    pub width: usize,
    pub height: usize,
    /// The side of a pixel that was used, which is bigger than the one asked when the board is big.
    pub resolution_mm: f64,
    /// The top left corner of the picture, in millimetres.
    pub left: f64,
    pub top: f64,
    /// The rows from the top.
    pub pixels: Vec<Pixel>,
    pub removed: usize,
    pub added: usize,
    /// The shapes of the two revisions are not the same ones (whatever their order).
    pub shapes_changed: bool,
}

impl Difference {
    pub fn removed_mm2(&self) -> f64 {
        self.removed as f64 * self.resolution_mm * self.resolution_mm
    }

    pub fn added_mm2(&self) -> f64 {
        self.added as f64 * self.resolution_mm * self.resolution_mm
    }

    /// Nothing differs, neither in the picture nor in the shapes.
    pub fn is_same(&self) -> bool {
        self.removed == 0 && self.added == 0 && !self.shapes_changed
    }

    /// The box round the pixels that differ, as its lower left and upper right corners in millimetres.
    pub fn changed_box(&self) -> Option<((f64, f64), (f64, f64))> {
        let mut found: Option<(usize, usize, usize, usize)> = None;
        for (i, p) in self.pixels.iter().enumerate() {
            if matches!(p, Pixel::Removed | Pixel::Added) {
                let (x, y) = (i % self.width, i / self.width);
                let b = found.unwrap_or((x, y, x, y));
                found = Some((b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y)));
            }
        }
        let r = self.resolution_mm;
        found.map(|(x0, y0, x1, y1)| {
            (
                (self.left + x0 as f64 * r, self.top - (y1 + 1) as f64 * r),
                (self.left + (x1 + 1) as f64 * r, self.top - y0 as f64 * r),
            )
        })
    }

    /// The comparison as an SVG picture: what stays in grey, what was removed in red and what was added in green.
    pub fn svg(&self) -> String {
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{mw:.3}mm\" height=\"{mh:.3}mm\" shape-rendering=\"crispEdges\">\n<rect width=\"{w}\" height=\"{h}\" fill=\"#101010\"/>\n",
            w = self.width,
            h = self.height,
            mw = self.width as f64 * self.resolution_mm,
            mh = self.height as f64 * self.resolution_mm,
        );
        for (y, row) in self.pixels.chunks(self.width.max(1)).enumerate() {
            let mut x = 0;
            while x < row.len() {
                let kind = row[x];
                let run = row[x..].iter().take_while(|p| **p == kind).count();
                let colour = match kind {
                    Pixel::Empty => None,
                    Pixel::Same => Some("#808080"),
                    Pixel::Removed => Some("#ff5470"),
                    Pixel::Added => Some("#9be34a"),
                };
                if let Some(colour) = colour {
                    out.push_str(&format!(
                        "<rect x=\"{x}\" y=\"{y}\" width=\"{run}\" height=\"1\" fill=\"{colour}\"/>\n"
                    ));
                }
                x += run;
            }
        }
        out.push_str("</svg>\n");
        out
    }
}

/// The shapes as texts in order, to tell whether two lists hold the same ones.
fn sorted(shapes: &[Shape]) -> Vec<String> {
    let mut out: Vec<String> = shapes.iter().map(|s| format!("{s:?}")).collect();
    out.sort_unstable();
    out
}

/// Compares the shapes of the old revision with the ones of the new revision, with pixels of `resolution_mm` or bigger.
pub fn compare(old: &[Shape], new: &[Shape], resolution_mm: f64) -> Result<Difference, String> {
    if !(resolution_mm.is_finite() && resolution_mm > 0.0) {
        return Err(format!("a pixel of {resolution_mm} mm is not valid"));
    }
    let drawings = [Drawing::new(old), Drawing::new(new)];
    if drawings.iter().any(|d| d.outlined > 0) {
        return Err("a region is too big to be filled, so the two cannot be compared".to_string());
    }
    let mut extent: Option<((f64, f64), (f64, f64))> = None;
    for (lo, hi) in drawings.iter().filter_map(Drawing::extent) {
        let (a, b) = extent.unwrap_or((lo, hi));
        extent = Some((
            (a.0.min(lo.0), a.1.min(lo.1)),
            (b.0.max(hi.0), b.1.max(hi.1)),
        ));
    }
    let Some((lo, hi)) = extent else {
        return Err("there is nothing to compare".to_string());
    };
    let (span_x, span_y) = (hi.0 - lo.0, hi.1 - lo.1);
    let mut resolution = resolution_mm;
    let (width, height) = loop {
        let w = (span_x / resolution).ceil() + 2.0;
        let h = (span_y / resolution).ceil() + 2.0;
        if !(w.is_finite() && h.is_finite()) {
            return Err("the layers are too big to be compared".to_string());
        }
        if w <= MAX_SIDE as f64 && h <= MAX_SIDE as f64 && w * h <= MAX_PIXELS as f64 {
            break (w as usize, h as usize);
        }
        resolution *= 1.25;
    };
    // one empty pixel all round
    let (left, top) = (lo.0 - resolution, hi.1 + resolution);
    let map = Map {
        x0: -left / resolution,
        y0: top / resolution,
        scale: 1.0 / resolution,
    };
    let covered = |drawing: &Drawing| -> Vec<bool> {
        let layer = Paint {
            drawing,
            rgb: (255, 255, 255),
            opacity: 1.0,
        };
        paint_layers(&[layer], map, width, height)
            .pixels
            .iter()
            .map(|p| p[3] >= 128)
            .collect()
    };
    let (before, after) = (covered(&drawings[0]), covered(&drawings[1]));
    let (mut removed, mut added) = (0, 0);
    let pixels = before
        .iter()
        .zip(&after)
        .map(|(a, b)| match (a, b) {
            (false, false) => Pixel::Empty,
            (true, true) => Pixel::Same,
            (true, false) => {
                removed += 1;
                Pixel::Removed
            }
            (false, true) => {
                added += 1;
                Pixel::Added
            }
        })
        .collect();
    Ok(Difference {
        width,
        height,
        resolution_mm: resolution,
        left,
        top,
        pixels,
        removed,
        added,
        shapes_changed: sorted(old) != sorted(new),
    })
}
