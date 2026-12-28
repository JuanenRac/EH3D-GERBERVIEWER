// =============================================================================
// EH3D-GERBERVIEWER - tests/revisions.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Two revisions of a layer compared, and the function of a layer chosen by a person: in the library, in the state of the window and in the command line.

use eh3d_gerberviewer::align::Role;
use eh3d_gerberviewer::diff::{compare, Pixel, MAX_PIXELS, MAX_SIDE};
use eh3d_gerberviewer::function::Function;
use eh3d_gerberviewer::lang::Lang;
use eh3d_gerberviewer::scene::Shape;
use eh3d_gerberviewer::window::{Report, Window};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-gerberview");

const OLD: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX00000Y00000D03*\nX100000Y00000D03*\nM02*\n";
const NEW: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX00000Y00000D03*\nX100000Y100000D03*\nM02*\n";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "eh3d-gerberviewer-revisions-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn disc(x: f64, y: f64) -> Shape {
    Shape::Disc { x, y, r: 0.5 }
}

#[test]
fn what_a_revision_adds_and_removes_has_the_area_of_the_shapes() {
    let d = compare(
        &[disc(0.0, 0.0), disc(10.0, 0.0)],
        &[disc(0.0, 0.0), disc(10.0, 10.0)],
        0.02,
    )
    .unwrap();
    let area = std::f64::consts::PI * 0.25;
    assert!((d.removed_mm2() - area).abs() < 0.03, "{}", d.removed_mm2());
    assert!((d.added_mm2() - area).abs() < 0.03, "{}", d.added_mm2());
    assert!(!d.is_same());
    assert!(d.pixels.contains(&Pixel::Same));
    let (lo, hi) = d.changed_box().unwrap();
    assert!(
        (lo.0 - 9.5).abs() < 0.05 && (lo.1 + 0.5).abs() < 0.05,
        "{lo:?}"
    );
    assert!(
        (hi.0 - 10.5).abs() < 0.05 && (hi.1 - 10.5).abs() < 0.05,
        "{hi:?}"
    );
    let svg = d.svg();
    assert!(svg.starts_with("<svg") && svg.contains("#ff5470") && svg.contains("#9be34a"));
}

#[test]
fn the_same_shapes_in_another_order_are_the_same_revision() {
    let d = compare(
        &[disc(0.0, 0.0), disc(3.0, 0.0)],
        &[disc(3.0, 0.0), disc(0.0, 0.0)],
        0.05,
    )
    .unwrap();
    assert!(d.is_same());
    assert_eq!(d.changed_box(), None);
}

#[test]
fn a_change_below_the_pixel_is_never_called_the_same() {
    let d = compare(&[disc(0.0, 0.0)], &[disc(0.000001, 0.0)], 0.5).unwrap();
    assert_eq!((d.removed, d.added), (0, 0));
    assert!(!d.is_same());
}

#[test]
fn a_big_board_gets_a_bigger_pixel_and_a_bad_one_is_refused() {
    let d = compare(&[disc(0.0, 0.0)], &[disc(1000.0, 500.0)], 0.01).unwrap();
    assert!(d.resolution_mm > 0.01);
    assert!(d.width <= MAX_SIDE && d.height <= MAX_SIDE && d.width * d.height <= MAX_PIXELS);
    assert!(compare(&[], &[], 0.05).is_err());
    assert!(compare(&[disc(0.0, 0.0)], &[], 0.0).is_err());
    assert!(compare(&[disc(0.0, 0.0)], &[], f64::NAN).is_err());
}

#[test]
fn the_window_compares_the_selected_layer_with_a_newer_file() {
    let dir = scratch("window");
    let (old, new) = (dir.join("old.gtl"), dir.join("new.gtl"));
    fs::write(&old, OLD).unwrap();
    fs::write(&new, NEW).unwrap();
    let mut w = Window::new(Lang::En);
    assert!(!w.compare_with(&new));
    assert!(w.add_layer(&old));
    assert!(w.compare_with(&new));
    assert_eq!(w.layers.len(), 1);
    assert!(w.comparison.is_some());
    assert!(matches!(w.report[0], Report::Compared { .. }));
    assert!(w.report[0].is_problem());
    assert!(w.compare_with(&old));
    assert!(matches!(w.report[0], Report::SameRevision(_)));
    w.remove_layer(0);
    assert!(w.comparison.is_none());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_function_chosen_by_hand_gives_the_colour_and_the_role_and_can_be_taken_back() {
    let dir = scratch("function");
    let file = dir.join("layer.gbr");
    fs::write(&file, OLD).unwrap();
    let mut w = Window::new(Lang::En);
    assert!(w.add_layer(&file));
    let (role, colour) = (w.layers[0].role, w.layers[0].rgb);
    assert_eq!(role, Role::Unknown);
    assert!(w.set_function(0, Some(Function::CopperBottom)));
    assert_eq!(w.layers[0].role, Role::Copper);
    assert_eq!(w.layers[0].rgb, (0x3c, 0x7b, 0xc8));
    assert!(w.set_function(0, None));
    assert_eq!((w.layers[0].role, w.layers[0].rgb), (role, colour));
    assert!(!w.set_function(1, Some(Function::Paste)));
    for f in Function::ALL {
        assert_eq!(Function::parse(f.code()), Some(f));
    }
    assert_eq!(Function::parse("copper"), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_commands_diff_and_function_say_the_same_as_the_window() {
    let dir = scratch("cli");
    fs::write(dir.join("old.gtl"), OLD).unwrap();
    fs::write(dir.join("new.gtl"), NEW).unwrap();
    fs::write(dir.join("layer.gbr"), OLD).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(BIN)
            .args(args)
            .current_dir(&dir)
            .output()
            .expect("the program runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    let (code, text) = run(&["diff", "old.gtl", "new.gtl", "--out", "diff.svg"]);
    assert_eq!(code, Some(1));
    assert!(
        text.contains("removed: ") && text.contains("changes between"),
        "{text}"
    );
    assert!(dir.join("diff.svg").is_file());
    let (code, text) = run(&["diff", "old.gtl", "old.gtl"]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("no difference"));
    assert_eq!(run(&["diff", "old.gtl"]).0, Some(2));
    assert_eq!(
        run(&["diff", "old.gtl", "new.gtl", "--resolution", "0"]).0,
        Some(2)
    );
    assert_eq!(
        run(&["diff", "old.gtl", "new.gtl", "--out", "new.gtl"]).0,
        Some(1)
    );
    assert_eq!(fs::read_to_string(dir.join("new.gtl")).unwrap(), NEW);
    let (code, _) = run(&[
        "render",
        "out.svg",
        "layer.gbr",
        "--function",
        "layer.gbr=paste",
    ]);
    assert_eq!(code, Some(0));
    let svg = fs::read_to_string(dir.join("out.svg")).unwrap();
    assert!(
        svg.contains("#9aa0a6") && svg.contains("layer.gbr (paste)"),
        "{svg}"
    );
    assert_eq!(
        run(&["check", "layer.gbr", "--function", "other.gbr=paste"]).0,
        Some(2)
    );
    assert_eq!(
        run(&["check", "layer.gbr", "--function", "layer.gbr=gold"]).0,
        Some(2)
    );
    assert_eq!(
        run(&["info", "layer.gbr", "--function", "layer.gbr=paste"]).0,
        Some(2)
    );
    let _ = fs::remove_dir_all(&dir);
}
