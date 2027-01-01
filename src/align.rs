// =============================================================================
// EH3D-GERBERVIEWER - src/align.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Do the layers of a board line up? The boxes of the layers are compared, and the holes of the drill file must lie inside the copper.

use crate::gap::Prim;
use crate::scene::{Bounds, Scene, Shape};

/// How far past the rim of a hole copper is still taken to be its own, in millimetres: a pad drawn with the hole cut out of it is
/// only there round the hole.
const RIM_MM: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub layer: String,
    /// The sentence in English, as the command line writes it.
    pub message: String,
    /// What was found and its numbers, for a sentence in another language.
    pub what: What,
}

/// What a check can find. Lengths are millimetres.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    NothingToDraw,
    OffCentre {
        dx: f64,
        dy: f64,
        first: String,
        tolerance_mm: f64,
    },
    NoHole,
    SlotOutside {
        w: f64,
        from: (f64, f64),
        to: (f64, f64),
    },
    HoleOutside {
        diameter: f64,
        at: (f64, f64),
    },
    HoleWithoutCopper {
        diameter: f64,
        at: (f64, f64),
    },
}

impl What {
    fn english(&self) -> String {
        match self {
            What::NothingToDraw => "has nothing to draw".into(),
            What::OffCentre {
                dx,
                dy,
                first,
                tolerance_mm,
            } => format!("its centre is {dx:+.3} mm in x and {dy:+.3} mm in y from the centre of {first} (more than {tolerance_mm} mm)"),
            What::NoHole => "has no hole and no slot to check".into(),
            What::SlotOutside { w, from, to } => format!(
                "the slot of {w:.2} mm from ({:.3}, {:.3}) to ({:.3}, {:.3}) is not inside the copper",
                from.0, from.1, to.0, to.1
            ),
            What::HoleOutside { diameter, at } => format!(
                "the hole of {diameter:.2} mm at ({:.3}, {:.3}) is not inside the copper",
                at.0, at.1
            ),
            What::HoleWithoutCopper { diameter, at } => format!(
                "the hole of {diameter:.2} mm at ({:.3}, {:.3}) has no copper under it",
                at.0, at.1
            ),
        }
    }
}

impl Finding {
    fn new(layer: &str, what: What) -> Finding {
        Finding {
            layer: layer.to_string(),
            message: what.english(),
            what,
        }
    }
}

/// Compares the centre of every layer with the centre of the first one (the sizes are not compared). `tolerance_mm` is how much a centre may differ.
pub fn compare_boxes(layers: &[(String, Bounds)], tolerance_mm: f64) -> Vec<Finding> {
    let mut out = Vec::new();
    let Some((first_at, (first_name, first))) =
        layers.iter().enumerate().find(|(_, (_, b))| !b.is_empty())
    else {
        return out;
    };
    for (at, (name, b)) in layers.iter().enumerate() {
        if b.is_empty() {
            out.push(Finding::new(name, What::NothingToDraw));
            continue;
        }
        // the reference is skipped by its place in the list: two layers can have the same name
        if at == first_at {
            continue;
        }
        let (c0, c1) = (first.center(), b.center());
        let (dx, dy) = (c1.0 - c0.0, c1.1 - c0.1);
        if dx.abs() > tolerance_mm || dy.abs() > tolerance_mm {
            let what = What::OffCentre {
                dx,
                dy,
                first: first_name.clone(),
                tolerance_mm,
            };
            out.push(Finding::new(name, what));
        }
    }
    out
}

/// The layers (copper, mask, outline...) when none of them has anything to draw: `compare_boxes` has no box to compare then and would find nothing wrong with them.
pub fn all_empty(layers: &[(String, Bounds)]) -> Vec<Finding> {
    if layers.iter().any(|(_, b)| !b.is_empty()) {
        return Vec::new();
    }
    layers
        .iter()
        .map(|(name, _)| Finding::new(name, What::NothingToDraw))
        .collect()
}

/// A drill file with neither a hole nor a slot: there is nothing that could be inside the copper.
pub fn no_holes(holes: &Scene, layer: &str) -> Option<Finding> {
    let any = holes
        .shapes
        .iter()
        .any(|s| matches!(s, Shape::Disc { .. } | Shape::Stroke { .. }));
    (!any).then(|| Finding::new(layer, What::NoHole))
}

/// The slots (the strokes of a drill file) that lie outside the box of `copper`, as one finding each.
pub fn slots_outside(copper: &Scene, holes: &Scene, layer: &str) -> Vec<Finding> {
    let b = copper.bounds();
    holes
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Stroke { x0, y0, x1, y1, w } => Some((*x0, *y0, *x1, *y1, *w)),
            _ => None,
        })
        .filter(|(x0, y0, x1, y1, w)| {
            let r = w / 2.0;
            b.is_empty()
                || x0.min(*x1) - r < b.min_x
                || x0.max(*x1) + r > b.max_x
                || y0.min(*y1) - r < b.min_y
                || y0.max(*y1) + r > b.max_y
        })
        .map(|(x0, y0, x1, y1, w)| {
            let what = What::SlotOutside {
                w,
                from: (x0, y0),
                to: (x1, y1),
            };
            Finding::new(layer, what)
        })
        .collect()
}

/// The holes (discs) of `holes` that lie outside the box of `copper`, as one finding each; a layer of copper with nothing in it makes every hole a finding.
pub fn holes_outside(copper: &Scene, holes: &Scene, layer: &str) -> Vec<Finding> {
    let b = copper.bounds();
    holes
        .shapes
        .iter()
        .filter_map(|s| {
            if let Shape::Disc { x, y, r } = s {
                Some((*x, *y, *r))
            } else {
                None
            }
        })
        .filter(|(x, y, r)| {
            b.is_empty() || x - r < b.min_x || x + r > b.max_x || y - r < b.min_y || y + r > b.max_y
        })
        .map(|(x, y, r)| {
            let what = What::HoleOutside {
                diameter: r * 2.0,
                at: (x, y),
            };
            Finding::new(layer, what)
        })
        .collect()
}

/// The holes (discs) that lie inside the box of the first layer of `copper` and yet touch no copper of any of its layers, at their
/// centre or round their rim, as one finding each: a drill file that is shifted or mirrored fits in the box. The holes outside the
/// box are told by [`holes_outside`]. A hole with no copper may be a mounting hole.
pub fn holes_without_copper(copper: &[&Scene], holes: &Scene, layer: &str) -> Vec<Finding> {
    let Some(first) = copper.first() else {
        return Vec::new();
    };
    let area = first.bounds();
    let shapes: Vec<(Prim, [f64; 4])> = copper
        .iter()
        .flat_map(|scene| scene.shapes.iter())
        .filter_map(|shape| Prim::of(shape).ok())
        .map(|p| {
            let b = p.bbox();
            (p, b)
        })
        .collect();
    let on_copper = |x: f64, y: f64, r: f64| {
        let reach = r + RIM_MM;
        let near: Vec<&Prim> = shapes
            .iter()
            .filter(|(_, b)| {
                x + reach >= b[0] && x - reach <= b[2] && y + reach >= b[1] && y - reach <= b[3]
            })
            .map(|(p, _)| p)
            .collect();
        let rim = (0..8).map(|k| {
            let a = std::f64::consts::TAU * f64::from(k) / 8.0;
            (x + reach * a.cos(), y + reach * a.sin())
        });
        std::iter::once((x, y))
            .chain(rim)
            .any(|point| near.iter().any(|p| p.contains(point)))
    };
    holes
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Disc { x, y, r } => Some((*x, *y, *r)),
            _ => None,
        })
        .filter(|(x, y, r)| {
            !area.is_empty()
                && x - r >= area.min_x
                && x + r <= area.max_x
                && y - r >= area.min_y
                && y + r <= area.max_y
                && !on_copper(*x, *y, *r)
        })
        .map(|(x, y, r)| {
            let what = What::HoleWithoutCopper {
                diameter: r * 2.0,
                at: (x, y),
            };
            Finding::new(layer, what)
        })
        .collect()
}

/// What a layer is, as far as its file or its name says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Copper,
    /// A solder mask, a legend, a paste, an outline: not copper.
    Other,
    /// Nothing says what it is.
    Unknown,
}

/// The role of a Gerber layer: what its attribute `.FileFunction` says and, without it, what its name says (the extensions of the usual programs and the names KiCad writes).
pub fn role_of(name: &str, attributes: &[eh3d_parser_gerber::Attribute]) -> Role {
    let function = attributes
        .iter()
        .find(|a| a.kind == "TF" && a.name == ".FileFunction")
        .and_then(|a| a.values.first());
    if let Some(function) = function {
        return match function.trim() {
            "Copper" => Role::Copper,
            "Soldermask" | "Legend" | "Paste" | "Profile" | "Glue" => Role::Other,
            _ => Role::Unknown,
        };
    }
    let lower = name.to_ascii_lowercase();
    let extension = lower.rsplit_once('.').map_or("", |(_, e)| e);
    let inner = extension
        .strip_prefix('g')
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if matches!(extension, "gtl" | "gbl") || inner || lower.contains("_cu.") {
        return Role::Copper;
    }
    let other = ["_mask.", "_silks.", "_silkscreen.", "_paste.", "edge_cuts."];
    if matches!(
        extension,
        "gts" | "gbs" | "gto" | "gbo" | "gtp" | "gbp" | "gko" | "gm1"
    ) || other.iter().any(|o| lower.contains(o))
    {
        return Role::Other;
    }
    Role::Unknown
}

/// The layer the holes are held against, among the layers that are not drill files: the first one that is copper, or the first one that nothing identifies. None when every layer
/// is known to be something else. With `by_role` off it is the first layer, whatever it is.
pub fn copper_index(roles: &[Role], by_role: bool) -> Option<usize> {
    if !by_role {
        return (!roles.is_empty()).then_some(0);
    }
    roles
        .iter()
        .position(|r| *r == Role::Copper)
        .or_else(|| roles.iter().position(|r| *r == Role::Unknown))
}
