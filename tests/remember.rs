// =============================================================================
// EH3D-GERBERVIEWER - tests/remember.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The function of a layer chosen by hand is remembered for its file, forgotten when the person goes back to automatic or the file says something else, and a damaged file of choices is
//! not used. Every file is made here from invented data.

use eh3d_gerberviewer::align::Role;
use eh3d_gerberviewer::function::Function;
use eh3d_gerberviewer::lang::Lang;
use eh3d_gerberviewer::remember::{self, FILE_NAME, MAX_CHOICES};
use eh3d_gerberviewer::window::{Report, Window};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

const PLAIN: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX00000Y00000D03*\nX100000Y00000D03*\nM02*\n";
const DRILL: &str = "M48\nMETRIC\nT1C0.8\n%\nT1\nX005.000Y005.000\nM30\n";

fn window(memory: &Path) -> Window {
    let mut w = Window::new(Lang::En);
    w.memory = Some(memory.to_path_buf());
    w
}

fn opened(memory: &Path, file: &Path) -> Window {
    let mut w = window(memory);
    assert!(w.add_layer(file), "{:?}", w.status);
    w
}

fn told(w: &Window, what: &str) -> bool {
    w.report
        .iter()
        .any(|r| matches!(r, Report::Notice(text) if text.contains(what)))
}

#[test]
fn a_choice_comes_back_when_the_file_is_opened_again_until_it_is_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layer.gbr");
    fs::write(&file, PLAIN).unwrap();
    // the folder of the file of choices is made when it is needed
    let memory = dir.path().join("settings").join(FILE_NAME);
    let mut w = opened(&memory, &file);
    let colour = w.layers[0].rgb;
    assert!(!memory.exists());
    assert!(w.set_function(0, Some(Function::CopperBottom)));
    let again = opened(&memory, &file);
    assert_eq!(again.layers[0].chosen, Some(Function::CopperBottom));
    assert_eq!(again.layers[0].role, Role::Copper);
    assert_eq!(again.layers[0].rgb, (0x3c, 0x7b, 0xc8));
    // another file takes nothing from it
    let other = dir.path().join("other.gbr");
    fs::write(&other, PLAIN).unwrap();
    assert_eq!(opened(&memory, &other).layers[0].chosen, None);
    // a new revision that says the same keeps the choice
    fs::write(&file, PLAIN.replace("X100000Y00000", "X200000Y00000")).unwrap();
    let mut revised = opened(&memory, &file);
    assert_eq!(revised.layers[0].chosen, Some(Function::CopperBottom));
    assert!(revised.set_function(0, None));
    let auto = opened(&memory, &file);
    assert_eq!(auto.layers[0].chosen, None);
    assert_eq!(
        (auto.layers[0].role, auto.layers[0].rgb),
        (Role::Unknown, colour)
    );
    assert!(remember::load(&memory).unwrap().is_empty());
}

#[test]
fn a_window_with_no_file_of_choices_keeps_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layer.gbr");
    fs::write(&file, PLAIN).unwrap();
    let mut w = Window::new(Lang::En);
    assert!(w.add_layer(&file));
    assert!(w.set_function(0, Some(Function::Paste)));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_file_that_now_says_something_else_is_read_as_it_says_and_the_choice_is_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layer.gbr");
    let memory = dir.path().join(FILE_NAME);
    for changed in [
        format!("%TF.FileFunction,Legend,Top*%\n{PLAIN}"),
        DRILL.to_string(),
    ] {
        fs::write(&file, PLAIN).unwrap();
        assert!(opened(&memory, &file).set_function(0, Some(Function::CopperTop)));
        fs::write(&file, &changed).unwrap();
        let w = opened(&memory, &file);
        assert_eq!(w.layers[0].chosen, None);
        assert_ne!(w.layers[0].role, Role::Copper);
        assert!(told(&w, "no longer applied"), "{:?}", w.report);
        // it is said once: the choice is gone
        assert!(!told(&opened(&memory, &file), "no longer applied"));
        assert!(remember::load(&memory).unwrap().is_empty());
    }
}

#[test]
fn a_damaged_file_of_choices_is_not_used_and_is_copied_before_it_is_written_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layer.gbr");
    fs::write(&file, PLAIN).unwrap();
    let memory = dir.path().join(FILE_NAME);
    let header = "eh3d-gerberview functions 1\n";
    for damaged in [
        "".to_string(),
        "something else\n".to_string(),
        format!("{header}nonsense\t\t/a\n"),
        format!("{header}paste\t/a\n"),
        format!("{header}paste\t\t/a\nmask\t\t/a\n"),
    ] {
        fs::write(&memory, &damaged).unwrap();
        assert!(remember::load(&memory).is_err(), "{damaged:?}");
        let w = opened(&memory, &file);
        assert_eq!(w.layers[0].chosen, None, "{damaged:?}");
        assert!(told(&w, "cannot be read"), "{:?}", w.report);
    }
    fs::write(&memory, "not a file of choices").unwrap();
    assert!(opened(&memory, &file).set_function(0, Some(Function::Paste)));
    assert_eq!(remember::load(&memory).unwrap().len(), 1);
    let copy = memory.with_extension("txt.bak");
    assert_eq!(fs::read_to_string(copy).unwrap(), "not a file of choices");
}

#[test]
fn a_choice_that_cannot_be_written_is_said_and_still_applies_in_the_window() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("layer.gbr");
    fs::write(&file, PLAIN).unwrap();
    // the folder of the file of choices is a file
    let blocked = dir.path().join("blocked");
    fs::write(&blocked, "x").unwrap();
    let mut w = window(&blocked.join(FILE_NAME));
    assert!(w.add_layer(&file));
    assert!(w.set_function(0, Some(Function::Paste)));
    assert_eq!(w.layers[0].chosen, Some(Function::Paste));
    assert!(told(&w, "could not be remembered"), "{:?}", w.report);
}

#[test]
fn the_oldest_choices_go_first_when_there_are_too_many() {
    let dir = tempfile::tempdir().unwrap();
    let memory = dir.path().join(FILE_NAME);
    let mut text = "eh3d-gerberview functions 1\n".to_string();
    for i in 0..MAX_CHOICES {
        text.push_str(&format!("paste\t\t/layer{i}\n"));
    }
    fs::write(&memory, text).unwrap();
    remember::store(&memory, "/new", "", Some(Function::Legend)).unwrap();
    let kept = remember::load(&memory).unwrap();
    assert_eq!(kept.len(), MAX_CHOICES);
    assert_eq!(kept[0].key, "/layer1");
    assert_eq!(kept[MAX_CHOICES - 1].key, "/new");
}

#[test]
fn the_file_of_choices_is_in_the_settings_folder_of_the_user() {
    let base: PathBuf = std::env::temp_dir();
    let only = |name: &'static str| {
        let base = base.clone();
        move |asked: &str| (asked == name).then(|| OsString::from(&base))
    };
    assert_eq!(
        remember::path_from(only("APPDATA")),
        Some(base.join("EH3D").join(FILE_NAME))
    );
    assert_eq!(
        remember::path_from(only("XDG_CONFIG_HOME")),
        Some(base.join("eh3d").join(FILE_NAME))
    );
    assert_eq!(
        remember::path_from(only("HOME")),
        Some(base.join(".config").join("eh3d").join(FILE_NAME))
    );
    assert_eq!(
        remember::path_from(|_| Some(OsString::from("relative"))),
        None
    );
}
