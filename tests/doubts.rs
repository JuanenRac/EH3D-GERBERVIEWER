// =============================================================================
// EH3D-GERBERVIEWER - tests/doubts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What must not pass in silence: a file that may be cut or has no units, a check with nothing to look at, a slot outside the copper, and a gap that is only big because
//! something was not drawn.

use eh3d_gerberviewer::lang::Lang;
use eh3d_gerberviewer::window::{Report, Window};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-gerberview");
const BOARD: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.4*%\nD10*\nX00000Y00000D02*\nX400000Y00000D01*\nX400000Y250000D01*\nM02*\n";
// the same layer with no end command, as a file that was cut between two lines
const CUT: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.4*%\nD10*\nX00000Y00000D02*\nX400000Y00000D01*\nX400000Y250000D01*\n";
const EMPTY: &str = "%FSLAX24Y24*%\n%MOMM*%\nM02*\n";
const FAR_SLOT: &str = "M48\nMETRIC\nT1C0.8\n%\nT1\nX90.000Y90.000G85X95.000Y90.000\nM30\n";
const NO_HOLE: &str = "M48\nMETRIC\nT1C0.8\n%\nM30\n";
const PAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.4*%\nD10*\nX500000Y500000D03*\nM02*\n";
// a pad far away and a flash of a macro aperture that is not drawn
const MACRO_LOST: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%AMODD*99,1,1.0*%\n%ADD10C,0.4*%\n%ADD11ODD*%\nD10*\nX00000Y00000D03*\nD11*\nX495000Y500000D03*\nM02*\n";

fn file(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("doubts-{name}"));
    std::fs::write(&path, text).unwrap();
    path
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(BIN).args(args).output().expect("it runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn text(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn the_window_says_that_a_file_may_be_cut() {
    let mut w = Window::new(Lang::Es);
    assert!(w.add_layer(&file("cut.gtl", CUT)));
    assert!(
        w.report
            .iter()
            .any(|r| r.is_problem() && r.text(Lang::Es).contains("end-missing")),
        "{:?}",
        w.report
    );
    // measuring and checking keep saying it
    assert!(w.measure());
    assert!(w
        .report
        .iter()
        .any(|r| r.text(Lang::Es).contains("end-missing")));
    assert!(w.check());
    assert!(w
        .report
        .iter()
        .any(|r| r.text(Lang::Es).contains("end-missing")));
}

#[test]
fn render_and_check_with_exact_refuse_a_file_that_may_be_cut() {
    let cut = file("cut-exact.gtl", CUT);
    let svg = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("doubts-cut-exact.svg");
    let _ = std::fs::remove_file(&svg);
    let (code, _, e) = run(&["render", text(&svg), text(&cut), "--exact"]);
    assert_eq!(code, Some(1), "{e}");
    assert!(e.contains("may be cut short"), "{e}");
    assert_eq!(run(&["check", text(&cut), "--exact"]).0, Some(1));
    // without --exact they go on and say it
    let (code, _, e) = run(&["render", text(&svg), text(&cut), "--replace"]);
    assert_eq!(code, Some(0), "{e}");
    assert!(e.contains("may be cut short"), "{e}");
}

#[test]
fn two_empty_layers_do_not_line_up() {
    let (a, b) = (file("empty-a.gtl", EMPTY), file("empty-b.gbl", EMPTY));
    let (code, out, e) = run(&["check", text(&a), text(&b)]);
    assert_eq!(code, Some(1), "{out}{e}");
    assert!(
        e.contains("has nothing to draw") && !out.contains("line up"),
        "{out}{e}"
    );
}

#[test]
fn a_slot_outside_the_copper_and_a_drill_file_with_no_hole_are_findings() {
    let board = file("board.gtl", BOARD);
    let slot = file("slot.drl", FAR_SLOT);
    let (code, out, e) = run(&["check", text(&board), text(&slot)]);
    assert_eq!(code, Some(1), "{out}{e}");
    assert!(e.contains("the slot of 0.80 mm"), "{e}");
    let none = file("none.drl", NO_HOLE);
    let (code, out, e) = run(&["check", text(&board), text(&none)]);
    assert_eq!(code, Some(1), "{out}{e}");
    assert!(e.contains("has no hole and no slot"), "{e}");
    let mut w = Window::new(Lang::En);
    assert!(w.add_layer(&board));
    assert!(w.add_layer(&slot));
    assert!(w.check());
    assert!(!w.report.contains(&Report::HolesInside), "{:?}", w.report);
}

#[test]
fn a_gap_that_is_big_only_because_something_was_left_out_does_not_pass() {
    let (a, b) = (file("lost.gtl", MACRO_LOST), file("pad.gbl", PAD));
    let (code, out, e) = run(&["gap", text(&a), text(&b), "--min", "1"]);
    assert_eq!(code, Some(1), "{out}{e}");
    assert!(e.contains("not conclusive"), "{e}");
    // without a minimum it is a measure, and the note is said
    let (code, _, e) = run(&["gap", text(&a), text(&b)]);
    assert_eq!(code, Some(0), "{e}");
    assert!(e.contains("a macro aperture is not drawn"), "{e}");
}

#[test]
fn measure_and_ruler_say_what_they_could_not_see() {
    let a = file("measure-lost.gtl", MACRO_LOST);
    let (code, _, e) = run(&["measure", text(&a)]);
    assert_eq!(code, Some(0), "{e}");
    assert!(e.contains("a macro aperture is not drawn"), "{e}");
    let (code, _, e) = run(&["ruler", text(&a), "0", "0", "1", "1"]);
    assert_eq!(code, Some(0), "{e}");
    assert!(e.contains("a macro aperture is not drawn"), "{e}");
    // rectangular pads are not in the narrowest track nor the smallest gap, and that is said
    let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/sample.gtl");
    let (code, _, e) = run(&["measure", sample]);
    assert_eq!(code, Some(0), "{e}");
    assert!(e.contains("4 rectangular pads"), "{e}");
}

#[test]
fn a_drill_file_read_by_supposing_its_format_is_doubtful() {
    // a unit with no digits, and digits with no word about the zeros
    for (name, drill) in [
        ("format", "M48\nMETRIC\nT1C0.8\n%\nT1\nX12345Y20000\nM30\n"),
        (
            "zeros",
            "M48\nMETRIC,000.000\nT1C0.8\n%\nT1\nX1000Y2000\nM30\n",
        ),
    ] {
        let read = eh3d_parser_excellon::parse(drill);
        assert!(
            eh3d_gerberviewer::doubtful(&read.diagnostics),
            "{name}: {:?}",
            read.diagnostics
        );
        let svg = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("doubts-{name}.svg"));
        let _ = std::fs::remove_file(&svg);
        let (code, _, e) = run(&[
            "render",
            text(&svg),
            text(&file(&format!("assumed-{name}.drl"), drill)),
            "--exact",
        ]);
        assert_eq!(code, Some(1), "{name}: {e}");
    }
}

#[test]
fn a_check_with_a_part_that_could_not_be_looked_at_is_inconclusive() {
    let cut = file("cut-check.gtl", CUT);
    let mask = file("only-mask.gts", PAD);
    let holes = file(
        "mask-holes.drl",
        "M48\nMETRIC\nT1C0.2\n%\nT1\nX050.000Y050.000\nM30\n",
    );
    let old = file("exit-zero.cfg", "inconclusive_exit_zero = yes\n");
    // a file that may be cut, and holes with no copper layer to hold them against
    for layers in [[text(&cut), text(&cut)], [text(&mask), text(&holes)]] {
        let (code, out, e) = run(&["check", layers[0], layers[1]]);
        assert_eq!(code, Some(1), "{out}{e}");
        assert!(
            out.contains("Inconclusive") || out.contains("No concluyente"),
            "{out}{e}"
        );
        assert!(e.contains("not conclusive"), "{e}");
        let (code, out, e) = run(&["check", layers[0], layers[1], "--config", text(&old)]);
        assert_eq!(code, Some(0), "{out}{e}");
    }
    let mut w = Window::new(Lang::En);
    assert!(w.add_layer(&cut));
    assert!(w.add_layer(&file("cut-check-2.gtl", CUT)));
    assert!(w.check());
    assert!(w.report.contains(&Report::Inconclusive), "{:?}", w.report);
    assert!(!w.report.contains(&Report::Lined), "{:?}", w.report);
}

#[test]
fn a_hole_inside_the_box_of_the_copper_but_with_no_copper_under_it_is_a_finding() {
    let board = file("frame.gtl", BOARD);
    // in the middle of the frame of tracks, where there is nothing
    let holes = file(
        "middle.drl",
        "M48\nMETRIC\nT1C0.8\n%\nT1\nX020.000Y012.000\nM30\n",
    );
    let (code, out, e) = run(&["check", text(&board), text(&holes)]);
    assert_eq!(code, Some(1), "{out}{e}");
    assert!(e.contains("has no copper under it"), "{e}");
    let off = file("no-copper.cfg", "holes_need_copper = no\n");
    let (code, out, e) = run(&["check", text(&board), text(&holes), "--config", text(&off)]);
    assert_eq!(code, Some(0), "{out}{e}");
}

#[test]
fn the_window_does_not_call_two_cut_files_the_same() {
    let mut w = Window::new(Lang::En);
    let old = file("cut-old.gtl", CUT);
    assert!(w.add_layer(&old));
    assert!(w.compare_with(&file("cut-new.gtl", CUT)));
    assert!(w.report.contains(&Report::Inconclusive), "{:?}", w.report);
}

#[test]
fn settings_read_in_the_window_apply_to_the_layers_that_are_open() {
    let mut w = Window::new(Lang::En);
    let clear = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,4.0*%\n%ADD11C,1.0*%\nD10*\nX00000Y00000D03*\n%LPC*%\nD11*\nX00000Y00000D03*\nM02*\n";
    assert!(w.add_layer(&file("reload.gtl", clear)));
    assert!(w.layers[0].scene.notes.is_empty());
    assert!(w.load_settings(&file("reload.cfg", "compose_layers = no\n")));
    assert!(
        !w.layers[0].scene.notes.is_empty(),
        "{:?}",
        w.layers[0].scene
    );
}

#[test]
fn the_routes_of_a_drill_file_are_drawn() {
    // a slot routed 10 mm along x, and half a circle of radius 2 given by its radius
    let text = "M48\nMETRIC\nT1C1.0\n%\nT1\nG00X000.000Y000.000\nM15\nG01X010.000Y000.000\nG03X010.000Y004.000A2.000\nM16\nM30\n";
    let file = eh3d_parser_excellon::parse(text);
    let s = eh3d_gerberviewer::scene::drill_scene(&file, 0.005);
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    let b = s.bounds();
    assert!((b.min_x + 0.5).abs() < 0.01, "{b:?}");
    assert!((b.max_x - 12.5).abs() < 0.01, "{b:?}");
    assert!((b.max_y - 4.5).abs() < 0.01, "{b:?}");
}
