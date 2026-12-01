//! A step and repeat is drawn as its copies, so a panel shows all its copper and the measures see the gaps between the copies.

use eh3d_gerberviewer::repeat::{expand, gerber_scene, DEFAULT_MAX_COMMANDS};
use eh3d_gerberviewer::scene::SceneOptions;
use eh3d_gerberviewer::settings::Settings;

/// A 1 mm round pad and a track, repeated 3 times along X every 5 mm and twice along Y every 4 mm.
const PANEL: &str = "%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,1.000*%\n%SRX3Y2I5.0J4.0*%\nD10*\nX0Y0D03*\nX0Y1000000D02*\nX2000000Y1000000D01*\n%SR*%\nX20000000Y0D03*\nM02*\n";

fn scene_of(max: usize) -> eh3d_gerberviewer::scene::Scene {
    let file = eh3d_parser_gerber::parse(PANEL);
    gerber_scene(&file, &SceneOptions::default(), max)
}

#[test]
fn every_copy_of_a_step_and_repeat_is_drawn_at_its_place() {
    let scene = scene_of(DEFAULT_MAX_COMMANDS);
    // six pads and six tracks of the block, and the pad after it
    assert_eq!(scene.shapes.len(), 13, "{:?}", scene.shapes);
    assert!(scene.notes.is_empty(), "{:?}", scene.notes);
    let b = scene.bounds();
    assert!(
        (b.min_x + 0.5).abs() < 1e-9 && (b.max_x - 20.5).abs() < 1e-9,
        "{b:?}"
    );
    assert!(
        (b.min_y + 0.5).abs() < 1e-9 && (b.max_y - 5.5).abs() < 1e-9,
        "{b:?}"
    );
}

#[test]
fn a_repeat_past_the_limit_is_drawn_once_and_said() {
    for max in [0, 10] {
        let scene = scene_of(max);
        assert_eq!(scene.shapes.len(), 3, "limit {max}: {:?}", scene.shapes);
        assert_eq!(
            scene.notes,
            vec!["step and repeat is not drawn".to_string()]
        );
        // copper may be missing, so a gap measured on it is not conclusive
        assert!(eh3d_gerberviewer::may_widen_gaps(&scene.notes[0]));
    }
}

#[test]
fn a_file_with_no_repeat_is_not_copied() {
    let file =
        eh3d_parser_gerber::parse("%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX0Y0D03*\nM02*\n");
    assert!(matches!(
        expand(&file, DEFAULT_MAX_COMMANDS),
        std::borrow::Cow::Borrowed(_)
    ));
}

#[test]
fn an_enormous_repeat_does_not_fill_the_memory() {
    let text = PANEL.replace("%SRX3Y2I5.0J4.0*%", "%SRX1000Y1000I5.0J4.0*%");
    let file = eh3d_parser_gerber::parse(&text);
    let scene = gerber_scene(&file, &SceneOptions::default(), DEFAULT_MAX_COMMANDS);
    assert!(scene.shapes.len() <= 3, "{}", scene.shapes.len());
    assert!(!scene.notes.is_empty());
}

#[test]
fn the_limit_is_a_setting_with_a_range() {
    assert_eq!(
        Settings::default().step_repeat_max_commands,
        DEFAULT_MAX_COMMANDS
    );
    let s = Settings::parse("step_repeat_max_commands = 0\n").unwrap();
    assert_eq!(s.step_repeat_max_commands, 0);
    assert!(Settings::parse("step_repeat_max_commands = 10000001\n").is_err());
}

#[test]
fn the_holes_are_held_against_the_copper_whatever_the_order_of_the_layers() {
    use eh3d_gerberviewer::align::{copper_index, role_of, Role};
    let silk = eh3d_parser_gerber::parse("%TF.FileFunction,Legend,Top*%\n%MOMM*%\nM02*\n");
    assert_eq!(role_of("board.gbr", &silk.attributes), Role::Other);
    for (name, role) in [
        ("board.gtl", Role::Copper),
        ("board.g2", Role::Copper),
        ("board-F_Cu.gbr", Role::Copper),
        ("board.gto", Role::Other),
        ("board-Edge_Cuts.gbr", Role::Other),
        ("board.gbr", Role::Unknown),
    ] {
        assert_eq!(role_of(name, &[]), role, "{name}");
    }
    assert_eq!(
        copper_index(&[Role::Other, Role::Unknown, Role::Copper], true),
        Some(2)
    );
    assert_eq!(copper_index(&[Role::Other, Role::Unknown], true), Some(1));
    assert_eq!(copper_index(&[Role::Other], true), None);
    assert_eq!(copper_index(&[Role::Other, Role::Copper], false), Some(0));
    assert!(Settings::default().copper_layer_by_role);
    assert!(
        !Settings::parse("copper_layer_by_role = no\n")
            .unwrap()
            .copper_layer_by_role
    );
}
