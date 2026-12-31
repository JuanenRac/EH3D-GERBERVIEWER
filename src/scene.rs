// =============================================================================
// EH3D-GERBERVIEWER - src/scene.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The shapes of a layer. They live in the shared geometry crate; this module keeps the path of the public items.

pub use eh3d_geometry::scene::*;

use eh3d_parser_excellon::{ExcellonFile, Route};
use eh3d_parser_gerber::QuadrantMode;

/// The note the shared crate writes for the routes it does not draw.
const ROUTES_NOTE: &str = "routes of the drill file are not drawn";
/// The note of a route with a piece that cannot be drawn: a tool that is not defined, or an arc with no centre.
pub const ROUTE_NOT_DRAWN: &str = "a part of a route of the drill file is not drawn";

/// The shapes of a drill file: its holes and slots and, as tracks of the width of the tool, the paths of its routes.
pub fn drill_scene(file: &ExcellonFile, arc_tolerance_mm: f64) -> Scene {
    let mut scene = from_excellon(file);
    scene.notes.retain(|n| n != ROUTES_NOTE);
    let k = file.units.map(|u| u.to_mm(1.0)).unwrap_or(1.0);
    let mut complete = true;
    for route in &file.routes {
        complete &= draw_route(&mut scene, file, route, k, arc_tolerance_mm);
    }
    if !complete {
        scene.notes.push(ROUTE_NOT_DRAWN.to_string());
    }
    scene
}

/// The tracks of one route; false when a piece of it is left out.
fn draw_route(
    scene: &mut Scene,
    file: &ExcellonFile,
    route: &Route,
    k: f64,
    tolerance: f64,
) -> bool {
    let Some(tool) = route.tool.and_then(|t| file.tools.get(&t)) else {
        return false;
    };
    let w = tool.diameter * k;
    let mut complete = true;
    for (i, pair) in route.points.windows(2).enumerate() {
        let from = (pair[0].x * k, pair[0].y * k);
        let to = (pair[1].x * k, pair[1].y * k);
        let path = match route.arcs.iter().find(|a| a.to_index == i + 1) {
            None => vec![from, to],
            Some(arc) => {
                let offset = match (arc.center_offset, arc.radius) {
                    (Some((i, j)), _) => Some((i * k, j * k)),
                    (None, Some(r)) => centre_of_radius(from, to, r * k, arc.clockwise),
                    (None, None) => None,
                };
                let Some(offset) = offset else {
                    complete = false;
                    continue;
                };
                arc_points_with(
                    from,
                    to,
                    offset,
                    arc.clockwise,
                    QuadrantMode::Multi,
                    tolerance,
                )
            }
        };
        scene.shapes.extend(path.windows(2).map(|p| Shape::Stroke {
            x0: p[0].0,
            y0: p[0].1,
            x1: p[1].0,
            y1: p[1].1,
            w,
        }));
    }
    complete
}

/// From the start of an arc of radius `r` to its centre, for the arc of half a turn at most; `None` when the two ends are farther
/// apart than twice the radius, or are the same point.
fn centre_of_radius(
    from: (f64, f64),
    to: (f64, f64),
    r: f64,
    clockwise: bool,
) -> Option<(f64, f64)> {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let chord = dx.hypot(dy);
    if chord <= 0.0 || r <= 0.0 || chord > 2.0 * r * 1.001 {
        return None;
    }
    let height = (r * r - chord * chord / 4.0).max(0.0).sqrt();
    // the centre of a counterclockwise arc is on the left of the chord, that of a clockwise one on the right
    let side = if clockwise { -1.0 } else { 1.0 };
    Some((
        dx / 2.0 - side * height * dy / chord,
        dy / 2.0 + side * height * dx / chord,
    ))
}
