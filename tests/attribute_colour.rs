// =============================================================================
// EH3D-GERBERVIEWER - tests/attribute_colour.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The colour and the name of a layer from its attribute `.FileFunction`, and the setting that gives the colour of the extension back.

use eh3d_gerberviewer::settings::Settings;
use eh3d_gerberviewer::svg::{attribute_color, attribute_label};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-gerberview");

fn attributes(function: &str) -> Vec<eh3d_parser_gerber::Attribute> {
    let text = format!("%TF.FileFunction,{function}*%\n%MOMM*%\nM02*\n");
    eh3d_parser_gerber::parse(&text).attributes
}

#[test]
fn copper_has_a_colour_for_the_top_the_bottom_and_an_inner_layer() {
    assert_eq!(
        attribute_color(&attributes("Copper,L1,Top")),
        Some("#c8a33c")
    );
    assert_eq!(
        attribute_color(&attributes("Copper,L2,Inr")),
        Some("#b5651d")
    );
    assert_eq!(
        attribute_color(&attributes("Copper,L4,Bot")),
        Some("#3c7bc8")
    );
}

#[test]
fn mask_legend_paste_and_outline_have_their_colours() {
    assert_eq!(
        attribute_color(&attributes("Soldermask,Top")),
        Some("#2e8b57")
    );
    assert_eq!(attribute_color(&attributes("Legend,Bot")), Some("#e8e8e8"));
    assert_eq!(attribute_color(&attributes("Paste,Top")), Some("#9aa0a6"));
    assert_eq!(attribute_color(&attributes("Profile,NP")), Some("#ffd700"));
}

#[test]
fn a_function_without_a_colour_and_a_file_without_the_attribute_give_none() {
    assert_eq!(attribute_color(&attributes("Other,Whatever")), None);
    let none = eh3d_parser_gerber::parse("%MOMM*%\nM02*\n").attributes;
    assert_eq!(attribute_color(&none), None);
    assert_eq!(attribute_label(&none), None);
}

#[test]
fn the_name_is_the_values_of_the_attribute() {
    assert_eq!(
        attribute_label(&attributes("Copper,L2,Inr")).as_deref(),
        Some("Copper L2 Inr")
    );
}

#[test]
fn the_setting_is_on_by_default_and_reads_yes_and_no() {
    assert!(Settings::default().colour_by_attribute);
    assert!(
        !Settings::parse("colour_by_attribute = no\n")
            .unwrap()
            .colour_by_attribute
    );
    assert!(Settings::parse("colour_by_attribute = maybe\n").is_err());
}

fn layer(name: &str) -> String {
    // a file named like a top copper layer that says it is the bottom one
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(
        &path,
        "%TF.FileFunction,Copper,L2,Bot*%\n%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.4*%\nD10*\nX00000Y00000D02*\nX100000Y00000D01*\nM02*\n",
    )
    .unwrap();
    path
}

fn render(layer: &str, cfg: Option<&str>) -> String {
    let out = format!(
        "{}/attribute_colour_{}.svg",
        env!("CARGO_TARGET_TMPDIR"),
        cfg.is_some()
    );
    let _ = std::fs::remove_file(&out);
    let mut args = vec!["render".to_string(), out.clone(), layer.to_string()];
    if let Some(c) = cfg {
        args.push("--config".into());
        args.push(c.into());
    }
    let run = Command::new(BIN).args(&args).output().expect("it runs");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn render_colours_and_names_the_layer_by_its_attribute_and_the_setting_gives_the_extension_back() {
    let l = layer("attr_top.gtl");
    let svg = render(&l, None);
    assert!(svg.contains("#3c7bc8"), "{svg}");
    assert!(svg.contains("attr_top.gtl (Copper L2 Bot)"), "{svg}");
    let cfg = format!("{}/attribute_colour.cfg", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(&cfg, "colour_by_attribute = no\n").unwrap();
    let svg = render(&l, Some(&cfg));
    assert!(svg.contains("#c8a33c"), "{svg}");
    assert!(!svg.contains("Copper L2 Bot"), "{svg}");
}
