// =============================================================================
// EH3D-GERBERVIEWER - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-GERBERVIEWER - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

mod cli_args;

use eh3d_gerberviewer::align::{
    all_empty, compare_boxes, copper_index, holes_outside, holes_without_copper, no_holes, role_of,
    slots_outside, Role,
};
use eh3d_gerberviewer::compose::{gerber_scene, Compose};
use eh3d_gerberviewer::diff::{compare, DEFAULT_RESOLUTION_MM};
use eh3d_gerberviewer::eh3dfile;
use eh3d_gerberviewer::function::Function;
use eh3d_gerberviewer::gap::layer_gap;
use eh3d_gerberviewer::lang::Msg;
use eh3d_gerberviewer::measure::{min_clearance, min_track_width, pad_centres};
use eh3d_gerberviewer::ruler::{ruler, Unit};
use eh3d_gerberviewer::scene::{drill_scene, Scene, SceneOptions};
use eh3d_gerberviewer::settings::Settings;
use eh3d_gerberviewer::svg::{default_color, render, Layer};
use eh3d_gerberviewer::window::job_layer;
use eh3d_gerberviewer::write_atomic;
use std::env;
use std::path::Path;
use std::process::ExitCode;

/// What every command takes from the command line besides the layers.
#[derive(Clone, Copy)]
struct Reading {
    /// The largest file read, in bytes.
    max_bytes: usize,
    /// The largest distance, in mm, between an arc and the polygon drawn for it.
    arc_tolerance_mm: f64,
    compose: Compose,
}

/// The language of the person from the variables of the system (`en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`); English when it is none of them.
fn language() -> &'static str {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = env::var(var) {
            if v.is_empty() {
                continue;
            }
            let code = v.chars().take(2).collect::<String>().to_ascii_lowercase();
            return ["es", "de", "fr", "it", "ja", "zh", "pt"]
                .into_iter()
                .find(|l| *l == code)
                .unwrap_or("en");
        }
    }
    "en"
}

/// The message of a file that is over the size limit, in the language of the person.
fn too_large(size: usize, limit: usize) -> String {
    let human = |n: usize| {
        if n >= 1_048_576 {
            format!("{} MiB", n / 1_048_576)
        } else {
            format!("{n} bytes")
        }
    };
    let (s, l) = (human(size), human(limit));
    match language() {
        "es" => format!("el archivo supera el límite ({s} frente a {l}); use --max-bytes si es correcto"),
        "de" => format!("die Datei überschreitet die Grenze ({s} gegenüber {l}); --max-bytes verwenden, wenn das richtig ist"),
        "fr" => format!("le fichier dépasse la limite ({s} contre {l}) ; utilisez --max-bytes si c'est voulu"),
        "it" => format!("il file supera il limite ({s} contro {l}); usare --max-bytes se è corretto"),
        "ja" => format!("ファイルが上限を超えています（{s}、上限 {l}）。正しい場合は --max-bytes を使ってください"),
        "zh" => format!("文件超过上限（{s}，上限 {l}）；如无误，请使用 --max-bytes"),
        "pt" => format!("o ficheiro excede o limite ({s} contra {l}); use --max-bytes se estiver correto"),
        _ => format!("the file is above the limit ({s} against {l}); use --max-bytes if that is right"),
    }
}

const HELP: &str = "eh3d-gerberview: a light viewer of Gerber layers and drill files

  eh3d-gerberview render OUT.svg LAYER... [--opacity 0.8] [--margin 2] [--exact] [--replace]   draw the layers in one SVG picture (--replace writes over a picture that is there)
  eh3d-gerberview info LAYER...                                          size, shapes and what was not drawn
  eh3d-gerberview measure LAYER                                          narrowest track and smallest gap between pads and tracks
  eh3d-gerberview check LAYER... [--tolerance 0.5] [--exact]             do the layers line up? are the holes inside the copper? (ends with 1 when they do not, or it is inconclusive)
  eh3d-gerberview ruler LAYER X0 Y0 X1 Y1 [--unit mm|in|mil] [--snap-tolerance 0.15] [--config FILE]   distance and angle between two points, caught by the nearest vertex or pad centre
  eh3d-gerberview --version                                              the version of the program
  eh3d-gerberview gap LAYER_A LAYER_B [--min MM] [--config FILE]         smallest gap between a shape of one layer and a shape of the other (ends with 1 when it is below --min)
  eh3d-gerberview diff OLD NEW [--resolution 0.05] [--out PICTURE.svg] [--config FILE]   what a newer revision of a layer adds and removes (ends with 1 when they differ)
  eh3d-gerberview project info FILE.eh3d                                 the job of a project, the picture kept in it and whether it is out of date (then it ends with 1)
  eh3d-gerberview project render FILE.eh3d [--opacity 0.85] [--margin 2] [--exact] [--config FILE]   draw the layers of the job and keep the picture (and what it does not show exactly) in the branch gerberviewer/ of the project
  eh3d-gerberview [gui] [LAYER...]                                       the window (a build with --features gui): with no arguments, or with a single layer, it opens; the commands above never open it
  eh3d-gerberview gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window (a build with --features gui)

render, check, measure, ruler and gap write on the error output what a layer is not drawn exactly (a repeat past its limit, a macro that cannot be read) or may be missing (a file with
no end command or no units); with --exact render and check refuse to go on when there is any, and gap --min does not pass when copper may be missing.
check ends with 1 for a finding, and also when it finds nothing but could not look at part of the files (a layer not drawn exactly, holes with no copper layer, nothing to
compare): that is inconclusive, not a pass; inconclusive_exit_zero = yes in the file of --config ends an inconclusive one with 0, and the output still says it.

Step and repeat blocks are drawn as their copies; clear polarity, block apertures, aperture holes and macro primitives that clear are composed (compose_layers = no lists them
as not drawn). render, info, measure, check, ruler, gap and diff read the settings of --config FILE (step_repeat_max_commands limits the copies).
The unit of the settings (unit = mm, in or mil) is that of ruler: measure always writes millimetres.

render and check take --function LAYER=FUNCTION, once for each layer whose file does not say what it is or says it wrong, with LAYER written as in the list of layers and FUNCTION one
of copper-top, copper-bottom, copper-inner, mask, legend, paste, outline.

Every command also takes --max-bytes N (the largest file read, 268435456 by default; a larger one is refused before it is read) and --arc-tolerance MM (how closely
arcs are followed, 0.005 by default).

A LAYER is a Gerber file (.gtl .gbl .gts .gbs .gto .gbo .gtp .gbp .gko .gm1 .gbr ...) or a drill file (.drl .ncd .xln .exc).";

/// Every option of a command (the options of the reading are taken before).
const ALL_OPTIONS: [&str; 12] = [
    "--replace",
    "--opacity",
    "--margin",
    "--tolerance",
    "--exact",
    "--unit",
    "--snap-tolerance",
    "--config",
    "--min",
    "--function",
    "--resolution",
    "--out",
];

/// The settings of the file that `--config` names, or the defaults.
fn settings_of(args: &mut Vec<String>) -> Result<Settings, String> {
    match cli_args::flag(args, "--config")? {
        // what a settings file says wrong is a wrong use; one that cannot be read is a failure of the work
        Some(path) => Settings::load(Path::new(&path)).map_err(|e| {
            if Path::new(&path).is_file() {
                format!("{e} (see help)")
            } else {
                e
            }
        }),
        None => Ok(Settings::default()),
    }
}

fn is_drill(name: &str) -> bool {
    // a name with no dot ("drl") has no extension
    name.contains('.')
        && matches!(
            name.rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "drl" | "ncd" | "xln" | "exc" | "drd"
        )
}

/// True when a file name ends like a layer or a drill file: a picture is never written there.
fn is_layer_name(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    name.contains('.')
        && (is_drill(name)
            || matches!(
                ext.as_str(),
                "gtl"
                    | "gbl"
                    | "gts"
                    | "gbs"
                    | "gto"
                    | "gbo"
                    | "gtp"
                    | "gbp"
                    | "gko"
                    | "gm1"
                    | "gbr"
            ))
}

/// Shows what the reader said about a file (warnings and errors, one line each, on the error output) and refuses a file the reader found errors in:
/// a layer that is drawn half is not the layer of the board.
fn report(path: &str, diagnostics: &[eh3d_parser_gerber::Diagnostic]) -> Result<(), String> {
    let mut errors = 0;
    for d in diagnostics {
        let kind = match d.severity {
            eh3d_parser_gerber::Severity::Info => continue,
            eh3d_parser_gerber::Severity::Error => {
                errors += 1;
                "error"
            }
            _ => "warning",
        };
        eprintln!(
            "{}: line {}: {kind}: {} [{}]",
            short(path),
            d.line,
            d.message,
            d.code
        );
    }
    if errors > 0 {
        return Err(format!(
            "{}: the reader found {errors} error(s): the layer is not complete",
            short(path)
        ));
    }
    Ok(())
}

fn load(path: &str, opts: &Reading) -> Result<Scene, String> {
    load_kind(path, opts).map(|(scene, _, _)| scene)
}

/// The note of a scene whose reader raised a doubt about the file as a whole (see the warnings printed before it).
const DOUBT: &str = "the file may be cut short or in other units (see the warnings of the reader)";

/// Reads a layer and says whether it is a drill file: by its extension, or by its header `M48` when the name says nothing (`.txt`, `.nc`, no extension).
fn load_kind(path: &str, opts: &Reading) -> Result<(Scene, bool, Role), String> {
    use eh3d_parser_gerber::{read_file_limited, InputError, InputLimits, ReadError};
    let bytes = read_file_limited(
        Path::new(path),
        &InputLimits {
            max_bytes: opts.max_bytes,
        },
    )
    .map_err(|e| match e {
        ReadError::TooLarge(InputError::TooLarge { size, limit }) => {
            format!("{}: {}", short(path), too_large(size, limit))
        }
        other => format!("{path}: {other}"),
    })?;
    let text = String::from_utf8_lossy(&bytes);
    if is_drill(path) || eh3d_gerberviewer::looks_like_drill(&text) {
        let file = eh3d_parser_excellon::parse(&text);
        report(path, &file.diagnostics)?;
        let mut scene = drill_scene(&file, opts.arc_tolerance_mm);
        if eh3d_gerberviewer::doubtful(&file.diagnostics) {
            scene.notes.push(DOUBT.to_string());
        }
        Ok((scene, true, Role::Other))
    } else {
        let file = eh3d_parser_gerber::parse(&text);
        report(path, &file.diagnostics)?;
        let mut scene = gerber_scene(
            &file,
            &SceneOptions {
                arc_tolerance_mm: opts.arc_tolerance_mm,
            },
            &opts.compose,
        );
        if eh3d_gerberviewer::doubtful(&file.diagnostics) {
            scene.notes.push(DOUBT.to_string());
        }
        Ok((scene, false, role_of(&short(path), &file.attributes)))
    }
}

/// The colour and the name that the attribute `.FileFunction` of a Gerber file gives its layer; none for a drill file, a file that cannot be read or one without the attribute (the
/// reading errors are said by `load`, which is done before).
fn function_look(path: &str, opts: &Reading) -> (Option<&'static str>, Option<String>) {
    use eh3d_parser_gerber::{read_file_limited, InputLimits};
    let Ok(bytes) = read_file_limited(
        Path::new(path),
        &InputLimits {
            max_bytes: opts.max_bytes,
        },
    ) else {
        return (None, None);
    };
    let text = String::from_utf8_lossy(&bytes);
    if is_drill(path) || eh3d_gerberviewer::looks_like_drill(&text) {
        return (None, None);
    }
    let file = eh3d_parser_gerber::parse(&text);
    (
        eh3d_gerberviewer::svg::attribute_color(&file.attributes),
        eh3d_gerberviewer::svg::attribute_label(&file.attributes),
    )
}

/// Like `load`, for the commands that need something to draw or measure.
fn load_drawable(path: &str, opts: &Reading) -> Result<Scene, String> {
    let s = load(path, opts)?;
    if s.shapes.is_empty() {
        return Err(format!("{}: has nothing to draw", short(path)));
    }
    Ok(s)
}

/// A number of zero or more given as `--name VALUE`, or `default` when the option is not there: the option is taken out of `args` by the shared reader of the arguments.
fn flag(args: &mut Vec<String>, name: &str, default: f64) -> Result<f64, String> {
    match cli_args::flag(args, name)? {
        Some(v) => cli_args::num(&v, name)
            .ok()
            .filter(|n| *n >= 0.0)
            .ok_or_else(|| format!("{name} '{v}' is not a number of zero or more")),
        None => Ok(default),
    }
}

/// Writes on the error output what each scene does not draw exactly (`note: LAYER: ...`) and says whether there was any.
fn say_notes<'a>(scenes: impl Iterator<Item = (&'a str, &'a Scene)>) -> bool {
    let mut any = false;
    for (name, scene) in scenes {
        for n in &scene.notes {
            eprintln!("note: {name}: not drawn exactly: {n}");
            any = true;
        }
    }
    any
}

/// The values of `--function LAYER=FUNCTION`, taken out of `args`.
fn functions(args: &mut Vec<String>) -> Result<Vec<(String, Function)>, String> {
    let mut out: Vec<(String, Function)> = Vec::new();
    while let Some(v) = cli_args::flag(args, "--function")? {
        let (layer, word) = v
            .rsplit_once('=')
            .ok_or_else(|| format!("--function '{v}' needs LAYER=FUNCTION (see help)"))?;
        let function = Function::parse(word)
            .ok_or_else(|| format!("--function: '{word}' is not a function (see help)"))?;
        if out.iter().any(|(l, _)| l == layer) {
            return Err(format!("--function: {layer} is named twice (see help)"));
        }
        out.push((layer.to_string(), function));
    }
    Ok(out)
}

/// Every layer named by `--function` must be one of the layers of the command.
fn all_named(chosen: &[(String, Function)], layers: &[String]) -> Result<(), String> {
    match chosen.iter().find(|(l, _)| !layers.contains(l)) {
        Some((l, _)) => Err(format!(
            "--function: {l} is not one of the layers (see help)"
        )),
        None => Ok(()),
    }
}

/// True when two paths name the same file (once resolved; by their text when one does not exist yet).
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// The shapes that the narrowest track and the smallest gap of one layer do not look at.
fn not_compared(scene: &Scene) -> usize {
    use eh3d_gerberviewer::scene::Shape;
    scene
        .shapes
        .iter()
        .filter(|s| !matches!(s, Shape::Disc { .. } | Shape::Stroke { .. }))
        .count()
}

fn short(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || matches!(args[0].as_str(), "help" | "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = args.remove(0);
    if cmd == "--version" {
        cli_args::finish(&args, 0)?;
        println!("eh3d-gerberview {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if cmd == "gui" {
        // the window takes layers only
        if args.iter().any(|a| a == "--help" || a == "-h") {
            println!("{HELP}");
            return Ok(());
        }
        if let Some(option) = args.iter().find(|a| a.starts_with('-')) {
            return Err(format!("{option}: unknown option (see help)"));
        }
        // a build with the window never gets here (main opens it): this one is only a command line
        return Err("this build has no window: build it with --features gui".into());
    }
    if cmd == "project" {
        return project(args);
    }
    let max_bytes = flag(
        &mut args,
        "--max-bytes",
        eh3d_parser_gerber::InputLimits::default().max_bytes as f64,
    )?;
    let arc_tolerance_mm = flag(
        &mut args,
        "--arc-tolerance",
        eh3d_gerberviewer::scene::DEFAULT_ARC_TOLERANCE_MM,
    )?;
    if !(0.0001..=1.0).contains(&arc_tolerance_mm) {
        return Err(format!(
            "--arc-tolerance {arc_tolerance_mm} must be from 0.0001 to 1 mm"
        ));
    }
    let mut opts = Reading {
        max_bytes: max_bytes as usize,
        arc_tolerance_mm,
        compose: Compose::default(),
    };
    if let Some(o) = args
        .iter()
        .find(|a| a.starts_with("--") && !ALL_OPTIONS.contains(&a.as_str()))
    {
        return Err(format!("{o}: unknown option (see help)"));
    }
    // an option of another command is a wrong use, not a layer that cannot be read
    let takes: &[&str] = match cmd.as_str() {
        "render" => &[
            "--opacity",
            "--margin",
            "--exact",
            "--config",
            "--function",
            "--replace",
        ],
        "check" => &["--tolerance", "--exact", "--config", "--function"],
        "diff" => &["--resolution", "--out", "--config"],
        "ruler" => &["--unit", "--snap-tolerance", "--config"],
        "gap" => &["--min", "--config"],
        _ => &["--config"],
    };
    if matches!(
        cmd.as_str(),
        "render" | "info" | "measure" | "check" | "ruler" | "gap" | "diff"
    ) {
        if let Some(o) = args
            .iter()
            .find(|a| ALL_OPTIONS.contains(&a.as_str()) && !takes.contains(&a.as_str()))
        {
            return Err(format!("{cmd}: {o} is not an option of {cmd} (see help)"));
        }
    }
    let exact = cli_args::switch(&mut args, "--exact");
    let replace = cli_args::switch(&mut args, "--replace");
    // the settings of a file apply to every command that reads layers
    let mut configured = None;
    if matches!(
        cmd.as_str(),
        "render" | "info" | "measure" | "check" | "ruler" | "gap" | "diff"
    ) {
        let settings = settings_of(&mut args)?;
        opts.compose = settings.compose();
        configured = Some(settings);
    }
    let chosen = functions(&mut args)?;
    let function_of = |layer: &str| chosen.iter().find(|(l, _)| l == layer).map(|(_, f)| *f);
    match cmd.as_str() {
        "diff" => {
            let resolution = flag(&mut args, "--resolution", DEFAULT_RESOLUTION_MM)?;
            if !(0.001..=10.0).contains(&resolution) {
                return Err(format!(
                    "--resolution {resolution} must be from 0.001 to 10 mm"
                ));
            }
            let out = cli_args::flag(&mut args, "--out")?;
            if args.len() != 2 {
                return Err("diff needs two layers (usage: diff OLD NEW)".into());
            }
            let old = load_drawable(&args[0], &opts)?;
            let new = load_drawable(&args[1], &opts)?;
            let lossy = say_notes([(args[0].as_str(), &old), (args[1].as_str(), &new)].into_iter());
            let d = compare(&old.shapes, &new.shapes, resolution)?;
            if let Some(out) = out {
                if is_layer_name(&out)
                    || Path::new(&out)
                        .extension()
                        .is_none_or(|e| !e.eq_ignore_ascii_case("svg"))
                    || args
                        .iter()
                        .any(|p| same_file(Path::new(p), Path::new(&out)))
                {
                    return Err(format!(
                        "diff: {out} must be a new .svg picture, not a layer"
                    ));
                }
                write_atomic(Path::new(&out), &d.svg())?;
            }
            println!(
                "removed: {:.3} mm2, added: {:.3} mm2 (pixel {:.3} mm)",
                d.removed_mm2(),
                d.added_mm2(),
                d.resolution_mm
            );
            if let Some((lo, hi)) = d.changed_box() {
                println!(
                    "changes between x {:.3} and {:.3} mm, y {:.3} and {:.3} mm",
                    lo.0, hi.0, lo.1, hi.1
                );
            }
            if !d.is_same() {
                return Err(if d.removed == 0 && d.added == 0 {
                    "verification failed: the shapes differ by less than the pixel".into()
                } else {
                    "verification failed: the two revisions differ".into()
                });
            }
            if lossy {
                return Err("verification failed: not conclusive, a layer is not drawn exactly (see the notes above)".into());
            }
            println!("no difference");
            Ok(())
        }
        "render" => {
            let opacity = flag(&mut args, "--opacity", 0.85)?;
            if opacity > 1.0 {
                return Err(format!("--opacity {opacity} must be from 0 to 1"));
            }
            let margin = flag(&mut args, "--margin", 2.0)?;
            if args.len() < 2 {
                return Err("render needs an output file and at least one layer".into());
            }
            let out = args.remove(0);
            // the arguments written the other way round (LAYER OUT.svg) would overwrite a layer with the picture
            if is_layer_name(&out) || args.iter().any(|p| p == &out) {
                return Err(format!(
                    "render: {out} looks like a layer, not a picture; the output file comes first (render OUT.svg LAYER...)"
                ));
            }
            // a project holds the work of other programs: a picture is never written over it
            if Path::new(&out)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("eh3d"))
            {
                return Err(format!(
                    "render: {out} is a project (.eh3d), not a picture; `project render` keeps a picture inside it"
                ));
            }
            // whatever the name of a layer is, the picture is only ever a .svg file, and one that is there is kept unless asked
            if Path::new(&out)
                .extension()
                .is_none_or(|e| !e.eq_ignore_ascii_case("svg"))
            {
                return Err(format!(
                    "render: {out} must be a .svg picture, not a layer or another file; the output file comes first (see help)"
                ));
            }
            if !replace
                && Path::new(&out).exists()
                && !args
                    .iter()
                    .any(|p| same_file(Path::new(p), Path::new(&out)))
            {
                return Err(format!(
                    "render: {out} is there already; --replace writes over it"
                ));
            }
            let by_attribute = configured.as_ref().is_none_or(|s| s.colour_by_attribute);
            all_named(&chosen, &args)?;
            let layers = args
                .iter()
                .map(|p| {
                    let scene = load_drawable(p, &opts)?;
                    let (colour, label) = match function_of(p) {
                        Some(f) => (Some(f.colour()), Some(f.code().to_string())),
                        None if by_attribute => function_look(p, &opts),
                        None => (None, None),
                    };
                    Ok(Layer {
                        name: label.map_or_else(|| short(p), |l| format!("{} ({l})", short(p))),
                        scene,
                        color: colour.unwrap_or_else(|| default_color(p)).to_string(),
                        opacity,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let lossy = say_notes(layers.iter().map(|l| (l.name.as_str(), &l.scene)));
            if exact && lossy {
                return Err("render: a layer is not drawn exactly (see the notes above); nothing was written".into());
            }
            // never over a layer, whatever the way the path is written
            if args
                .iter()
                .any(|p| same_file(Path::new(p), Path::new(&out)))
            {
                return Err(format!(
                    "render: {out} is one of the layers; the picture would be written over it"
                ));
            }
            write_atomic(Path::new(&out), &render(&layers, margin))?;
            println!("{} layers drawn in {out}", layers.len());
            Ok(())
        }
        "info" => {
            if args.is_empty() {
                return Err("info needs a layer".into());
            }
            for p in &args {
                let s = load_drawable(p, &opts)?;
                let b = s.bounds();
                println!(
                    "{}: {} shapes, {:.3} x {:.3} mm",
                    short(p),
                    s.shapes.len(),
                    b.width(),
                    b.height()
                );
                for n in &s.notes {
                    println!("  not drawn exactly: {n}");
                }
            }
            Ok(())
        }
        "measure" => {
            let p = args.first().ok_or("measure needs a layer")?;
            if args.len() > 1 {
                return Err(format!(
                    "measure takes one layer, not {} (usage: measure LAYER)",
                    args.len()
                ));
            }
            let s = load_drawable(p, &opts)?;
            say_notes([(p.as_str(), &s)].into_iter());
            let left = not_compared(&s);
            if left > 0 {
                eprintln!(
                    "note: {left} rectangular pads, obround pads and regions are not in the narrowest track nor in the smallest gap (the command gap compares two layers with every shape)"
                );
            }
            match min_track_width(&s) {
                Some(w) => println!("narrowest track: {w:.3} mm"),
                None => println!("no tracks"),
            }
            match min_clearance(&s)? {
                Some((g, i, j)) => println!("smallest gap: {g:.3} mm between shapes {i} and {j}"),
                None => println!("fewer than two separate pads or tracks to compare"),
            }
            println!("{} pads", pad_centres(&s).len());
            Ok(())
        }
        "ruler" => {
            let mut settings = configured.unwrap_or_default();
            if let Some(u) = cli_args::flag(&mut args, "--unit")? {
                settings.unit = Unit::parse(&u)
                    .ok_or_else(|| format!("--unit '{u}' must be from mm, in or mil"))?;
            }
            settings.snap_tolerance_mm =
                flag(&mut args, "--snap-tolerance", settings.snap_tolerance_mm)?;
            if settings.snap_tolerance_mm > 10.0 {
                return Err(format!(
                    "--snap-tolerance {} must be from 0 to 10 mm",
                    settings.snap_tolerance_mm
                ));
            }
            if args.len() != 5 {
                return Err(
                    "ruler needs a layer and four numbers (usage: ruler LAYER X0 Y0 X1 Y1)".into(),
                );
            }
            let coords = args[1..]
                .iter()
                .map(|t| cli_args::num(t, "coordinate"))
                .collect::<Result<Vec<_>, _>>()?;
            let scene = load_drawable(&args[0], &opts)?;
            say_notes([(args[0].as_str(), &scene)].into_iter());
            let m = ruler(
                &scene,
                (coords[0], coords[1]),
                (coords[2], coords[3]),
                &settings,
            )?;
            for line in m.lines() {
                println!("{line}");
            }
            Ok(())
        }
        "gap" => {
            let settings = configured.unwrap_or_default();
            let min = match cli_args::flag(&mut args, "--min")? {
                Some(v) => Some(
                    cli_args::num(&v, "--min")
                        .ok()
                        .filter(|n| *n >= 0.0)
                        .ok_or_else(|| format!("--min '{v}' is not a number of zero or more"))?,
                ),
                None => None,
            };
            if args.len() != 2 {
                return Err("gap needs two layers (usage: gap LAYER_A LAYER_B)".into());
            }
            let a = load_drawable(&args[0], &opts)?;
            let b = load_drawable(&args[1], &opts)?;
            say_notes([(args[0].as_str(), &a), (args[1].as_str(), &b)].into_iter());
            if same_file(Path::new(&args[0]), Path::new(&args[1])) {
                eprintln!("note: both are the same file: every shape is compared with itself and the gap is 0");
            }
            let report = layer_gap(&a, &b, settings.max_gap_pairs)?;
            if report.skipped > 0 {
                eprintln!(
                    "note: {} shapes with a number that is not valid were left out",
                    report.skipped
                );
            }
            // a gap that is big enough proves nothing when copper may be missing from the shapes or their size is in doubt
            let unsure = report.skipped > 0
                || a.notes
                    .iter()
                    .chain(&b.notes)
                    .any(|n| eh3d_gerberviewer::may_widen_gaps(n));
            let Some(g) = report.best else {
                println!("one of the layers has no shape to compare");
                if min.is_some() {
                    return Err("verification failed: there was nothing to compare".into());
                }
                return Ok(());
            };
            println!(
                "smallest gap: {:.3} mm between {} {} of {} and {} {} of {}{}",
                g.distance,
                g.a_kind,
                g.a_index,
                short(&args[0]),
                g.b_kind,
                g.b_index,
                short(&args[1]),
                if g.distance == 0.0 {
                    " (they touch or overlap)"
                } else {
                    ""
                }
            );
            match min {
                Some(m) if g.distance < m => Err(format!(
                    "verification failed: the gap {:.3} mm is below the minimum {m} mm",
                    g.distance
                )),
                Some(m) if m > 0.0 && unsure => Err(format!(
                    "verification failed: not conclusive, the gap {:.3} mm is not below {m} mm but something of a layer is not drawn exactly (see the notes above)",
                    g.distance
                )),
                _ => Ok(()),
            }
        }
        "check" => {
            let tol = flag(&mut args, "--tolerance", 0.5)?;
            if args.is_empty() {
                return Err("check needs layers".into());
            }
            all_named(&chosen, &args)?;
            let scenes = args
                .iter()
                .map(|p| {
                    let (scene, drill, role) = load_kind(p, &opts)?;
                    let role = function_of(p).map_or(role, Function::role);
                    Ok((short(p), drill, scene, role))
                })
                .collect::<Result<Vec<_>, String>>()?;
            let lossy = say_notes(scenes.iter().map(|(n, _, s, _)| (n.as_str(), s)));
            if exact && lossy {
                return Err("verification failed: check: a layer is not drawn exactly (see the notes above), so what it says about the layers cannot be trusted".into());
            }
            let boxes: Vec<_> = scenes
                .iter()
                .filter(|(_, d, _, _)| !*d)
                .map(|(n, _, s, _)| (n.clone(), s.bounds()))
                .collect();
            let mut findings = compare_boxes(&boxes, tol);
            findings.extend(all_empty(&boxes));
            for (name, _, holes, _) in scenes.iter().filter(|(_, d, _, _)| *d) {
                findings.extend(no_holes(holes, name));
            }
            let mut holes_checked = false;
            let layers: Vec<_> = scenes.iter().filter(|(_, d, _, _)| !*d).collect();
            let roles: Vec<Role> = layers.iter().map(|(_, _, _, r)| *r).collect();
            let settings = configured.unwrap_or_default();
            if let Some(i) = copper_index(&roles, settings.copper_layer_by_role) {
                let copper = &layers[i].2;
                // the layer the holes are held against first, then every other copper layer
                let mut coppers: Vec<&Scene> = vec![copper];
                coppers.extend(
                    layers
                        .iter()
                        .enumerate()
                        .filter(|(n, (_, _, _, r))| *n != i && *r == Role::Copper)
                        .map(|(_, (_, _, s, _))| s),
                );
                for (name, _, holes, _) in scenes.iter().filter(|(_, d, _, _)| *d) {
                    holes_checked = true;
                    findings.extend(holes_outside(copper, holes, name));
                    findings.extend(slots_outside(copper, holes, name));
                    if settings.holes_need_copper {
                        findings.extend(holes_without_copper(&coppers, holes, name));
                    }
                }
            } else if !layers.is_empty() && scenes.iter().any(|(_, d, _, _)| *d) {
                eprintln!(
                    "note: none of the layers is copper: the holes were not checked against it"
                );
            }
            if !findings.is_empty() {
                return Err(format!(
                    "verification failed: {}",
                    findings
                        .iter()
                        .map(|f| format!("{}: {}", f.layer, f.message))
                        .collect::<Vec<_>>()
                        .join("\n")
                ));
            }
            // what could not be looked at: with any of it, finding nothing is not a pass
            let mut unchecked = Vec::new();
            if lossy {
                unchecked.push("a layer is not drawn exactly (see the notes above)");
            }
            if !holes_checked && scenes.iter().any(|(_, d, _, _)| *d) {
                unchecked.push("the holes were not checked against copper");
            } else if !holes_checked && boxes.len() < 2 {
                unchecked.push("there was nothing to compare");
            }
            // shapes that are not the ones of the file say nothing about whether the layers line up
            if !lossy {
                match (boxes.len() >= 2, holes_checked) {
                    (true, false) => println!("the layers line up"),
                    (true, true) => {
                        println!("the layers line up");
                        println!("the holes are inside the copper");
                    }
                    (false, true) => println!(
                        "there are no layers to compare (fewer than two Gerber layers); the holes are inside the copper"
                    ),
                    (false, false) => println!(
                        "there are no layers to compare (fewer than two Gerber layers and no drill file with copper): nothing was checked"
                    ),
                }
            }
            if unchecked.is_empty() {
                return Ok(());
            }
            println!(
                "{}",
                Msg::ReportInconclusive.tr(eh3d_gerberviewer::lang::Lang::from_env())
            );
            if settings.inconclusive_exit_zero {
                return Ok(());
            }
            Err(format!(
                "verification failed: not conclusive, {}",
                unchecked.join("; ")
            ))
        }
        other => Err(format!("{other}: unknown command (see help)")),
    }
}

/// `project info FILE` and `project render FILE [--opacity O] [--margin MM]`: the job of a `.eh3d` project (its branch `manufacturing/`) and the picture kept in the branch
/// `gerberviewer/`.
fn project(mut args: Vec<String>) -> Result<(), String> {
    const USAGE: &str = "project needs info or render and a project (usage: project info FILE.eh3d, project render FILE.eh3d [--opacity O] [--margin MM])";
    if args.len() < 2 {
        return Err(USAGE.into());
    }
    let what = args.remove(0);
    match what.as_str() {
        "info" => {
            cli_args::finish(&args, 1)?;
            let (lines, state) = eh3dfile::describe(&eh3dfile::KIT, Path::new(&args[0]))?;
            for line in lines {
                println!("{line}");
            }
            if state.results.iter().any(|r| r == eh3dfile::WARNINGS_FILE) {
                let said = eh3dfile::read_result(
                    &eh3dfile::KIT,
                    Path::new(&args[0]),
                    eh3dfile::WARNINGS_FILE,
                )?;
                for line in String::from_utf8_lossy(&said).lines() {
                    println!("warning of the picture: {line}");
                }
            }
            if state.out_of_date {
                return Err(eh3dfile::out_of_date_message(&eh3dfile::KIT));
            }
            Ok(())
        }
        "render" => {
            let opacity = flag(&mut args, "--opacity", 0.85)?;
            if opacity > 1.0 {
                return Err(format!("--opacity {opacity} must be from 0 to 1"));
            }
            let margin = flag(&mut args, "--margin", 2.0)?;
            let exact = cli_args::switch(&mut args, "--exact");
            let max_bytes = flag(
                &mut args,
                "--max-bytes",
                eh3d_parser_gerber::InputLimits::default().max_bytes as f64,
            )? as usize;
            let arc = flag(
                &mut args,
                "--arc-tolerance",
                eh3d_gerberviewer::scene::DEFAULT_ARC_TOLERANCE_MM,
            )?;
            if !(0.0001..=1.0).contains(&arc) {
                return Err(format!("--arc-tolerance {arc} must be from 0.0001 to 1 mm"));
            }
            let compose = settings_of(&mut args)?.compose();
            cli_args::finish(&args, 1)?;
            let file = Path::new(args.first().ok_or(USAGE)?);
            let job = eh3dfile::read_job(
                file,
                &[
                    "copper",
                    "solder_mask",
                    "silkscreen",
                    "paste",
                    "outline",
                    "drill",
                ],
            )?;
            if job.is_empty() {
                return Err("the job of the project has no layer to draw".into());
            }
            let lang = eh3d_gerberviewer::lang::Lang::En;
            let mut layers = Vec::new();
            let mut said = Vec::new();
            for f in &job {
                if f.bytes.len() > max_bytes {
                    return Err(format!(
                        "{}: {}",
                        f.file_name(),
                        too_large(f.bytes.len(), max_bytes)
                    ));
                }
                let view = job_layer(f, lang, arc, compose)?;
                let doubts: Vec<_> = view.warnings.iter().map(|(d, _)| d.clone()).collect();
                if eh3d_gerberviewer::doubtful(&doubts) {
                    said.push(format!("{}: {DOUBT}", view.name));
                }
                said.extend(
                    view.scene
                        .notes
                        .iter()
                        .map(|n| format!("{}: {n}", view.name)),
                );
                for (d, count) in &view.warnings {
                    eprintln!(
                        "{}: line {}: warning: {} [{}] (x{count})",
                        view.name, d.line, d.message, d.code
                    );
                }
                let (r, g, b) = view.rgb;
                layers.push(Layer {
                    name: view.name,
                    scene: view.scene,
                    color: eh3d_gerberviewer::window::hex((r, g, b)),
                    opacity,
                });
            }
            say_notes(layers.iter().map(|l| (l.name.as_str(), &l.scene)));
            if exact && !said.is_empty() {
                return Err(format!(
                    "project render: a layer is not drawn exactly or may be cut short; nothing was written: {}",
                    said.join("; ")
                ));
            }
            let svg = render(&layers, margin).into_bytes();
            let notices =
                eh3dfile::save_result(&eh3dfile::KIT, file, &job, &eh3dfile::results(svg, &said))?;
            for notice in notices {
                eprintln!("note: {notice}");
            }
            println!(
                "{} layers drawn in the branch {} of {}",
                layers.len(),
                eh3dfile::KIT.branch,
                file.display()
            );
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// Whether the program opens its window instead of running a command, and the layers to open in it: no arguments, `gui` (with layers or without), or a single layer file given by the
/// system to open (a name with an extension that is a file; the commands have none).
#[cfg(feature = "gui")]
fn window_request(args: &[String]) -> Option<Vec<String>> {
    match args {
        [] => Some(Vec::new()),
        [a, rest @ ..] if a == "gui" && !rest.iter().any(|f| f.starts_with('-')) => {
            Some(rest.to_vec())
        }
        [f] if !f.starts_with('-')
            && Path::new(f).extension().is_some()
            && Path::new(f).is_file() =>
        {
            Some(vec![f.clone()])
        }
        _ => None,
    }
}

#[cfg(feature = "gui")]
fn open_window(layers: Vec<String>) -> ExitCode {
    let lang = eh3d_gerberviewer::lang::Lang::from_env();
    let layers = layers.into_iter().map(std::path::PathBuf::from).collect();
    match eh3d_gerberviewer::gui::run(layers, lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the window could not be opened: {e}");
            ExitCode::from(1)
        }
    }
}

/// The picture mode: `--shot FILE.png` opens the window, saves what it draws as a PNG file and closes. The exit code is 0 when the file was written, 1 when it was not and 2 when the
/// arguments are wrong.
#[cfg(feature = "gui")]
fn take_picture(args: &[String]) -> ExitCode {
    let parsed = match eh3d_gerberviewer::shot::parse_window_args(args, 64) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let Some(request) = parsed.shot else {
        eprintln!("error: --shot needs a file to write");
        return ExitCode::from(2);
    };
    let lang = parsed
        .lang
        .unwrap_or_else(eh3d_gerberviewer::lang::Lang::from_env);
    match eh3d_gerberviewer::gui::run_shot(parsed.files, lang, request) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the picture could not be taken: {e}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if eh3d_gerberviewer::shot::wants_picture(&args) {
        #[cfg(feature = "gui")]
        return take_picture(&args);
        #[cfg(not(feature = "gui"))]
        {
            eprintln!("error: this build has no window: build it with --features gui");
            return ExitCode::from(1);
        }
    }
    #[cfg(feature = "gui")]
    if let Some(layers) = window_request(&args) {
        return open_window(layers);
    }
    match run(args.clone()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(exit_code(&e, &args))
        }
    }
}

/// The exit code of the convention of the suite for a run that ended badly: 2 when the command line was used wrongly (an unknown command, option or setting, or something it needs that is missing), 1 for a check that was not passed or a failure of the work itself.
fn exit_code(message: &str, args: &[String]) -> u8 {
    // a check that ran and was not passed
    if message.starts_with("verification failed") {
        return 1;
    }
    // the names of files are taken out first: what is written in a name says nothing about the kind of error
    let mut message = message.to_string();
    for arg in args.iter().filter(|a| a.contains(['.', '/', '\\'])) {
        message = message.replace(arg.as_str(), "");
        let name = short(arg);
        if name.contains('.') {
            message = message.replace(&name, "");
        }
    }
    const USAGE: [&str; 8] = [
        "unknown command",
        "unknown option",
        "unknown setting",
        " needs ",
        "(usage:",
        "(see help)",
        "is not a number",
        " must be from ",
    ];
    if USAGE.iter().any(|m| message.contains(m)) {
        2
    } else {
        1
    }
}
