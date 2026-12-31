// =============================================================================
// EH3D-GERBERVIEWER - tests/compose.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A layer composed in the order of its file: clear polarity takes copper away, block apertures are drawn where they are flashed, and holes, polygon apertures and macro
//! primitives that clear are made as they are.

use eh3d_gerberviewer::compose::{gerber_scene, needs_composition, Compose, CUT_NOT_DRAWN};
use eh3d_gerberviewer::draw::{fill_region, DEFAULT_FILL_MAX_WORK};
use eh3d_gerberviewer::gap::Prim;
use eh3d_gerberviewer::scene::{Scene, SceneOptions, Shape};
use eh3d_gerberviewer::settings::Settings;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-gerberview");
const HEAD: &str = "%FSLAX46Y46*%\n%MOMM*%\n";
/// A square of copper from (0, 0) to (10, 10).
const POUR: &str =
    "G36*\nX0Y0D02*\nX10000000Y0D01*\nX10000000Y10000000D01*\nX0Y10000000D01*\nX0Y0D01*\nG37*\n";

fn text(body: &str) -> String {
    format!("{HEAD}{body}M02*\n")
}

fn scene_with(body: &str, compose: &Compose) -> Scene {
    let file = eh3d_parser_gerber::parse(&text(body));
    gerber_scene(&file, &SceneOptions::default(), compose)
}

fn scene(body: &str) -> Scene {
    let s = scene_with(body, &Compose::default());
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    s
}

fn copper(s: &Scene, x: f64, y: f64) -> bool {
    s.shapes
        .iter()
        .any(|shape| Prim::of(shape).is_ok_and(|p| p.contains((x, y))))
}

fn ring_area(pts: &[(f64, f64)]) -> f64 {
    (0..pts.len())
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .abs()
        / 2.0
}

fn region_area(s: &Scene) -> f64 {
    s.shapes
        .iter()
        .map(|shape| match shape {
            Shape::Region { pts } => ring_area(pts),
            other => panic!("not a region: {other:?}"),
        })
        .sum()
}

#[test]
fn a_clear_flash_makes_a_hole_in_the_copper() {
    let s = scene(&format!(
        "%ADD10C,2.000*%\n{POUR}%LPC*%\nD10*\nX5000000Y5000000D03*\n"
    ));
    assert_eq!(s.shapes.len(), 1, "{:?}", s.shapes);
    assert!(!copper(&s, 5.0, 5.0));
    assert!(!copper(&s, 4.2, 5.0));
    assert!(copper(&s, 3.8, 5.0) && copper(&s, 1.0, 1.0) && copper(&s, 8.0, 5.0));
    // the polygon of the circle lies inside it, so a little less than the disc is taken
    let area = region_area(&s);
    assert!(
        (area - (100.0 - std::f64::consts::PI)).abs() < 0.05,
        "{area}"
    );
}

#[test]
fn two_holes_stay_holes_and_the_window_fills_the_rest() {
    let s = scene(&format!(
        "%ADD11R,2.0X2.0*%\n{POUR}%LPC*%\nD11*\nX3000000Y3000000D03*\nX7000000Y6000000D03*\n"
    ));
    assert!(!copper(&s, 3.0, 3.0) && !copper(&s, 7.0, 6.0));
    assert!(copper(&s, 5.0, 5.0) && copper(&s, 9.0, 9.0) && copper(&s, 1.0, 8.0));
    assert!((region_area(&s) - 92.0).abs() < 1e-3);
    let Shape::Region { pts } = &s.shapes[0] else {
        panic!("{:?}", s.shapes);
    };
    let mut work = DEFAULT_FILL_MAX_WORK;
    let fill = fill_region(pts, &mut work).expect("within the limit");
    let filled: f64 = fill
        .tris
        .iter()
        .map(|t| ring_area(&t.map(|i| fill.pts[i as usize])))
        .sum();
    assert!((filled - 92.0).abs() < 1e-3, "{filled}");
}

#[test]
fn a_clear_track_cuts_the_copper_in_two_and_dark_copper_comes_back_over_it() {
    let cut = format!(
        "%ADD10C,1.000*%\n{POUR}%LPC*%\nD10*\nX-2000000Y5000000D02*\nX12000000Y5000000D01*\n"
    );
    let s = scene(&cut);
    assert_eq!(s.shapes.len(), 2, "{:?}", s.shapes);
    assert!(!copper(&s, 5.0, 5.0) && copper(&s, 5.0, 2.0) && copper(&s, 5.0, 8.0));
    let again = scene(&format!("{cut}%LPD*%\nX5000000Y5000000D03*\n"));
    assert!(copper(&again, 5.0, 5.0) && !copper(&again, 2.0, 5.0));
}

#[test]
fn a_clear_shape_that_meets_nothing_leaves_the_shapes_as_they_were() {
    let s = scene("%ADD10C,1.000*%\nD10*\nX0Y0D03*\n%LPC*%\nX5000000Y0D03*\n");
    assert_eq!(
        s.shapes,
        vec![Shape::Disc {
            x: 0.0,
            y: 0.0,
            r: 0.5
        }]
    );
}

#[test]
fn a_block_aperture_is_drawn_at_every_flash_and_a_clear_flash_takes_it_away() {
    let block = "%ADD10C,1.000*%\n%ABD20*%\nD10*\nX0Y0D03*\nX3000000Y0D03*\n%AB*%\n";
    let s = scene(&format!("{block}D20*\nX0Y0D03*\nX0Y5000000D03*\n"));
    assert_eq!(s.shapes.len(), 4, "{:?}", s.shapes);
    assert!(copper(&s, 3.0, 5.0) && copper(&s, 0.0, 0.0));
    let cleared = scene(&format!(
        "{block}{POUR}%LPC*%\nD20*\nX3000000Y5000000D03*\n"
    ));
    assert!(!copper(&cleared, 3.0, 5.0) && !copper(&cleared, 6.0, 5.0));
    assert!(copper(&cleared, 4.5, 5.0));
}

#[test]
fn a_hole_of_a_macro_or_of_an_aperture_does_not_take_the_copper_under_it() {
    let donut = "%AMDONUT*1,1,2.0,0,0*1,0,1.0,0,0*%\n%ADD11DONUT*%\n%ADD12C,2.0X1.0*%\n";
    for pen in ["D11*\n", "D12*\n"] {
        let alone = scene(&format!("{donut}{pen}X5000000Y5000000D03*\n"));
        assert!(!copper(&alone, 5.0, 5.0), "{pen}");
        assert!(copper(&alone, 5.75, 5.0), "{pen}");
        let over = scene(&format!("{donut}{POUR}{pen}X5000000Y5000000D03*\n"));
        assert!(copper(&over, 5.0, 5.0), "{pen}");
    }
}

#[test]
fn a_thermal_is_a_ring_with_its_gaps() {
    let s = scene("%AMTH*7,0,0,4.0,2.0,0.5,0*%\n%ADD11TH*%\nD11*\nX0Y0D03*\n");
    assert!(!copper(&s, 0.0, 0.0), "the middle");
    assert!(!copper(&s, 1.5, 0.0) && !copper(&s, 0.0, -1.5), "the gaps");
    assert!(
        copper(&s, 1.06, 1.06) && copper(&s, -1.06, -1.06),
        "the ring"
    );
}

#[test]
fn a_polygon_aperture_has_its_own_corners_and_not_the_circle_round_them() {
    let s = scene("%ADD12P,2.000X4*%\nD12*\nX0Y0D03*\n");
    assert!(copper(&s, 0.4, 0.4) && copper(&s, 0.95, 0.0));
    assert!(!copper(&s, 0.6, 0.6));
}

#[test]
fn a_scale_of_the_flashes_is_applied() {
    let s = scene("%ADD10C,2.000*%\n%LS2.0*%\nD10*\nX0Y0D03*\n");
    assert!(copper(&s, 1.9, 0.0) && !copper(&s, 2.1, 0.0));
}

const TRACK: &str = "X0Y0D02*\nX10000000Y0D01*\n";

#[test]
fn a_scale_of_the_pen_of_a_track_is_applied() {
    let s = scene(&format!("%ADD10C,1.000*%\n%LS3.0*%\nD10*\n{TRACK}"));
    assert!(copper(&s, 5.0, 1.4) && !copper(&s, 5.0, 1.6));
    let s = scene(&format!("%ADD10C,1.000*%\n%LS0.5*%\nD10*\n{TRACK}"));
    assert!(copper(&s, 5.0, 0.2) && !copper(&s, 5.0, 0.3));
}

#[test]
fn a_turn_and_a_mirror_of_the_pen_of_a_track_are_applied() {
    let turned = scene(&format!("%ADD11R,2.000X1.000*%\n%LR90.0*%\nD11*\n{TRACK}"));
    assert!(copper(&turned, 5.0, 0.9) && !copper(&turned, 5.0, 1.1));
    let plain = scene(&format!("%ADD11R,2.000X1.000*%\nD11*\n{TRACK}"));
    assert!(copper(&plain, 5.0, 0.4) && !copper(&plain, 5.0, 0.6));
    let mirrored = scene(&format!("%ADD11R,2.000X1.000*%\n%LMX*%\nD11*\n{TRACK}"));
    assert!(copper(&mirrored, 5.0, 0.4) && !copper(&mirrored, 5.0, 0.6));
    // the scale and the turn of a pen that is a rectangle together
    let both = scene(&format!(
        "%ADD11R,2.000X1.000*%\n%LR90.0*%\n%LS2.0*%\nD11*\n{TRACK}"
    ));
    assert!(copper(&both, 5.0, 1.9) && !copper(&both, 5.0, 2.1));
}

#[test]
fn a_negative_image_is_drawn_as_what_the_box_holds_and_the_image_does_not() {
    // two pads 10 mm apart: the negative is the box round them with the two discs taken out
    let s = scene("%IPNEG*%\n%ADD10C,2.000*%\nD10*\nX0Y0D03*\nX10000000Y0D03*\n");
    assert!(!copper(&s, 0.0, 0.0) && !copper(&s, 10.0, 0.0));
    assert!(copper(&s, 5.0, 0.0) && copper(&s, 5.0, 0.9) && copper(&s, 0.9, 0.9));
    assert!(!copper(&s, 0.0, 0.9) && !copper(&s, -2.0, 0.0));
    let positive = scene("%IPPOS*%\n%ADD10C,2.000*%\nD10*\nX0Y0D03*\nX10000000Y0D03*\n");
    assert!(copper(&positive, 0.0, 0.0) && !copper(&positive, 5.0, 0.0));
}

#[test]
fn a_negative_image_with_nothing_drawn_is_left_as_it_is_and_says_so() {
    let s = scene_with("%IPNEG*%\n", &Compose::default());
    assert!(s.shapes.is_empty());
    assert_eq!(
        s.notes,
        vec!["a negative image is drawn as positive".to_string()]
    );
}

#[test]
fn what_cannot_be_composed_within_the_limits_is_said() {
    let body = format!("%ADD10C,2.000*%\n{POUR}%LPC*%\nD10*\nX5000000Y5000000D03*\n");
    let no_cuts = Compose {
        max_cuts: 0,
        ..Compose::default()
    };
    // what could not be taken away is not drawn as copper: the shape that could not be cut is left out
    let s = scene_with(&body, &no_cuts);
    assert_eq!(s.notes, vec![CUT_NOT_DRAWN.to_string()]);
    assert!(s.shapes.is_empty(), "{:?}", s.shapes);
    assert!(eh3d_gerberviewer::may_widen_gaps(CUT_NOT_DRAWN));
    let off = Compose {
        enabled: false,
        ..Compose::default()
    };
    let s = scene_with(&body, &off);
    assert_eq!(s.notes, vec!["clear polarity is drawn as dark".to_string()]);
    let negative = scene_with("%IPNEG*%\n%ADD10C,1.0*%\nD10*\nX0Y0D03*\n", &off);
    assert!(
        negative.notes.iter().any(|n| n.contains("negative image")),
        "{:?}",
        negative.notes
    );
    assert!(eh3d_gerberviewer::may_widen_gaps(&negative.notes[0]));
}

#[test]
fn only_the_shape_that_could_not_be_cut_is_left_out() {
    let body =
        format!("%ADD10C,2.000*%\n{POUR}D10*\nX20000000Y0D03*\n%LPC*%\nX5000000Y5000000D03*\n");
    let s = scene_with(
        &body,
        &Compose {
            max_cuts: 0,
            ..Compose::default()
        },
    );
    assert!(!copper(&s, 5.0, 5.0) && !copper(&s, 1.0, 1.0));
    assert!(copper(&s, 20.0, 0.0));
}

#[test]
fn a_negative_image_that_cannot_be_inverted_is_not_drawn_as_positive() {
    let s = scene_with(
        "%IPNEG*%\n%ADD10C,2.000*%\nD10*\nX0Y0D03*\nX10000000Y0D03*\n",
        &Compose {
            max_cuts: 0,
            ..Compose::default()
        },
    );
    assert!(!copper(&s, 0.0, 0.0) && !copper(&s, 5.0, 0.0));
    assert_eq!(s.notes, vec![CUT_NOT_DRAWN.to_string()]);
}

#[test]
fn a_plain_file_is_not_composed() {
    let plain = text(&format!("%ADD10C,1.000*%\n{POUR}D10*\nX0Y0D03*\n"));
    assert!(!needs_composition(&eh3d_parser_gerber::parse(&plain)));
    let clear = text("%LPC*%\n");
    assert!(needs_composition(&eh3d_parser_gerber::parse(&clear)));
}

#[test]
fn the_settings_say_whether_and_how_far_a_layer_is_composed() {
    let d = Settings::default();
    assert!(d.compose_layers);
    assert_eq!(d.compose(), Compose::default());
    let s = Settings::parse("compose_layers = no\ncompose_max_items = 10\ncompose_max_cuts = 0\n")
        .unwrap();
    assert_eq!(
        (
            s.compose().enabled,
            s.compose().max_items,
            s.compose().max_cuts
        ),
        (false, 10, 0)
    );
    assert!(Settings::parse("compose_max_items = 0\n").is_err());
    assert!(Settings::parse("compose_max_cuts = 10000001\n").is_err());
}

#[test]
fn exact_accepts_a_composed_layer_and_the_gap_sees_the_cut() {
    let write = |name: &str, body: &str| {
        let path = format!("{}/compose-{name}", env!("CARGO_TARGET_TMPDIR"));
        std::fs::write(&path, text(body)).unwrap();
        path
    };
    let ring = write(
        "ring.gtl",
        &format!("%ADD10C,4.000*%\n{POUR}%LPC*%\nD10*\nX5000000Y5000000D03*\n"),
    );
    let dot = write("dot.gbl", "%ADD10C,1.000*%\nD10*\nX5000000Y5000000D03*\n");
    let run = |args: &[&str]| {
        let out = Command::new(BIN).args(args).output().expect("it runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    // the dot of 1 mm is in the middle of the hole of 4 mm: 1.5 mm to its edge
    let (code, out, err) = run(&["gap", &ring, &dot, "--min", "1"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("smallest gap: 1.4") || out.contains("smallest gap: 1.5"),
        "{out}"
    );
    let svg = format!("{}/compose-ring.svg", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_file(&svg);
    let (code, _, err) = run(&["render", &svg, &ring, "--exact"]);
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn the_offset_of_the_image_is_applied_when_composing_and_said_when_not() {
    let body = "%OFA1.0B2.0*%\n%ADD10C,1.000*%\nD10*\nX0Y0D03*\n";
    assert_eq!(
        scene(body).shapes,
        vec![Shape::Disc {
            x: 1.0,
            y: 2.0,
            r: 0.5
        }]
    );
    let off = Compose {
        enabled: false,
        ..Compose::default()
    };
    assert_eq!(
        scene_with(body, &off).notes,
        vec![
            "the offset, scale, mirror, turn or axis exchange of the whole image is not applied"
                .to_string()
        ]
    );
}

#[test]
fn a_scale_of_the_image_that_differs_between_the_axes_is_said_on_tracks() {
    let head = "%ADD10C,1.000*%\nD10*\n";
    let track = "X0Y0D02*\nX1000000Y0D01*\n";
    let stretched = scene_with(
        &format!("%SFA2.0B1.0*%\n{head}{track}"),
        &Compose::default(),
    );
    assert_eq!(
        stretched.notes,
        vec!["an image scale that differs between the axes is not drawn on tracks and arcs"]
    );
    assert!(eh3d_gerberviewer::may_widen_gaps(&stretched.notes[0]));
    // the same scale on both axes, or flashes only, are drawn as they are
    scene(&format!("%SFA2.0B2.0*%\n{head}{track}"));
    scene(&format!("%SFA2.0B1.0*%\n{head}X0Y0D03*\n"));
}

#[test]
fn a_clear_object_inside_a_block_takes_away_what_was_drawn_outside_it() {
    // the block holds only a clear disc; flashed over a pour it makes a hole in the pour, the pour having been drawn before and outside the block
    let block = "%ADD10C,2.000*%\n%ABD20*%\n%LPC*%\nD10*\nX0Y0D03*\n%AB*%\n%LPD*%\n";
    let s = scene(&format!("{block}{POUR}D20*\nX5000000Y5000000D03*\n"));
    assert!(!copper(&s, 5.0, 5.0), "the hole of the clear object");
    assert!(
        copper(&s, 8.0, 8.0) && copper(&s, 2.0, 2.0),
        "the rest of the pour"
    );
    // the same disc flashed twice takes away both places
    let twice = scene(&format!(
        "{block}{POUR}D20*\nX2500000Y5000000D03*\nX7500000Y5000000D03*\n"
    ));
    assert!(!copper(&twice, 2.5, 5.0) && !copper(&twice, 7.5, 5.0));
    assert!(copper(&twice, 5.0, 5.0));
}

/// A macro of this many round pads, flashed this many times, turned so that the layer is composed.
fn many_pads(pads: usize, flashes: usize, turn: &str) -> String {
    format!(
        "%FSLAX24Y24*%\n%MOMM*%\n%AMPADS*\n{}%\n%ADD10PADS*%\n{turn}D10*\n{}M02*\n",
        "1,1,0.1,0,0*\n".repeat(pads),
        "X0Y0D03*\n".repeat(flashes)
    )
}

#[test]
fn the_flashes_of_a_big_macro_stop_at_the_work_of_the_limit() {
    let file = eh3d_parser_gerber::parse(&many_pads(500, 100, "%LR90*%\n"));
    let compose = Compose {
        max_items: 100,
        ..Compose::default()
    };
    let scene = gerber_scene(&file, &Default::default(), &compose);
    assert!(scene.shapes.len() <= 2000, "{}", scene.shapes.len());
    assert!(scene.is_truncated(), "{:?}", scene.notes);
    // the same macro with room for it is drawn whole
    let scene = gerber_scene(&file, &Default::default(), &Compose::default());
    assert_eq!(scene.shapes.len(), 50_000);
    assert!(!scene.is_truncated(), "{:?}", scene.notes);
}

#[test]
fn a_macro_is_worked_out_once_for_all_its_flashes() {
    let file = eh3d_parser_gerber::parse(&many_pads(4000, 20_000, ""));
    let start = std::time::Instant::now();
    assert!(!needs_composition(&file));
    assert!(
        start.elapsed() < std::time::Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn a_plane_with_thousands_of_clear_flashes_is_cut() {
    let mut body = String::from("%ADD10C,0.600*%\n");
    body.push_str(
        "G36*\nX0Y0D02*\nX100000000Y0D01*\nX100000000Y100000000D01*\nX0Y100000000D01*\nX0Y0D01*\nG37*\n%LPC*%\nD10*\n",
    );
    for i in 0..50 {
        for j in 0..50 {
            body.push_str(&format!(
                "X{}Y{}D03*\n",
                (2 * i + 1) * 1_000_000,
                (2 * j + 1) * 1_000_000
            ));
        }
    }
    let s = scene(&body);
    assert!(!copper(&s, 1.0, 1.0) && !copper(&s, 99.0, 99.0) && !copper(&s, 51.0, 37.0));
    assert!(copper(&s, 2.0, 2.0) && copper(&s, 98.0, 50.0));
    let expected = 10_000.0 - 2_500.0 * std::f64::consts::PI * 0.09;
    assert!(
        (region_area(&s) - expected).abs() < 10.0,
        "{}",
        region_area(&s)
    );
}

#[test]
fn clear_shapes_that_overlap_each_other_are_all_taken_away() {
    let s = scene(&format!(
        "%ADD10C,2.000*%\n{POUR}%LPC*%\nD10*\nX4000000Y5000000D03*\nX5000000Y5000000D03*\nX6000000Y5000000D03*\n"
    ));
    for x in [3.5, 4.5, 5.0, 5.5, 6.5] {
        assert!(!copper(&s, x, 5.0), "{x}");
    }
    assert!(copper(&s, 2.0, 5.0) && copper(&s, 8.0, 5.0));
}
