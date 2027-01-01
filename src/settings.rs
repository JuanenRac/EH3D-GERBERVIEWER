// =============================================================================
// EH3D-GERBERVIEWER - src/settings.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The settings that a person tunes, read from a small configuration file (`gerberview.cfg`): `key = value` lines, `#` starts a comment. Every value has a default and a range; a value
//! outside its range, an unknown key or a key written twice is an error that names the line, never something to ignore.

use crate::ruler::Unit;

/// The largest configuration file that is read.
pub const MAX_CFG_BYTES: usize = 65_536;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// How far from a click a vertex or a pad centre still catches it, in millimetres.
    pub snap_tolerance_mm: f64,
    /// Whether the corners of rectangles, the ends of tracks and the points of regions catch a click.
    pub snap_vertices: bool,
    /// Whether the centres of pads catch a click.
    pub snap_pad_centres: bool,
    /// The unit a measure is written in.
    pub unit: Unit,
    /// A layer below this opacity is reported as almost invisible.
    pub min_visible_opacity: f64,
    /// The opacity a layer has when it is added.
    pub default_opacity: f64,
    /// The most pairs of shapes that the gap between two layers looks at.
    pub max_gap_pairs: usize,
    /// The most layers of a stack.
    pub max_layers: usize,
    /// The most commands a file may have once its step and repeat blocks are written out; 0 draws each block once and says so.
    pub step_repeat_max_commands: usize,
    /// Whether a layer with clear polarity, block apertures or apertures that are not one solid shape is composed; with false what it needs is listed as not drawn.
    pub compose_layers: bool,
    /// The most objects of a composed layer.
    pub compose_max_items: usize,
    /// The most times a clear shape cuts a shape of a composed layer.
    pub compose_max_cuts: usize,
    /// The most edges one cut of a clear shape may work on.
    pub compose_max_edges: usize,
    /// The most work the window spends filling the regions of one layer; a region past it is drawn as an outline and said.
    pub window_fill_max_work: usize,
    /// Whether `check` holds the holes against the layer that is copper (by its attribute or its name) and not against the first layer given.
    pub copper_layer_by_role: bool,
    /// Whether `check` also wants copper under each hole (in any copper layer), not only that the hole is inside the box of the copper.
    pub holes_need_copper: bool,
    /// Whether a layer is given the colour, and `render` the name, that its attribute `.FileFunction` says (copper of the top, of the bottom or of an inner layer, mask, legend, paste, outline); with false they come from the extension of the file.
    pub colour_by_attribute: bool,
    /// A `check` that found nothing but could not look at part of the files ends with 0, as it did before; off (the default) ends with 1.
    pub inconclusive_exit_zero: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            snap_tolerance_mm: 0.15,
            snap_vertices: true,
            snap_pad_centres: true,
            unit: Unit::Mm,
            min_visible_opacity: 0.05,
            default_opacity: 0.85,
            max_gap_pairs: 4_000_000,
            max_layers: 64,
            step_repeat_max_commands: crate::repeat::DEFAULT_MAX_COMMANDS,
            copper_layer_by_role: true,
            holes_need_copper: true,
            colour_by_attribute: true,
            inconclusive_exit_zero: false,
            compose_layers: true,
            compose_max_items: crate::compose::DEFAULT_MAX_ITEMS,
            compose_max_cuts: crate::compose::DEFAULT_MAX_CUTS,
            compose_max_edges: crate::compose::DEFAULT_MAX_EDGES,
            window_fill_max_work: crate::draw::DEFAULT_FILL_MAX_WORK,
        }
    }
}

fn number(value: &str, key: &str, lo: f64, hi: f64) -> Result<f64, String> {
    let n: f64 = value
        .parse()
        .ok()
        .filter(|n: &f64| n.is_finite())
        .ok_or_else(|| format!("{key} '{value}' is not a number"))?;
    if !(lo..=hi).contains(&n) {
        return Err(format!("{key} {n} must be from {lo} to {hi}"));
    }
    Ok(n)
}

fn whole(value: &str, key: &str, lo: usize, hi: usize) -> Result<usize, String> {
    let n: usize = value
        .parse()
        .map_err(|_| format!("{key} '{value}' is not a whole number"))?;
    if !(lo..=hi).contains(&n) {
        return Err(format!("{key} {n} must be from {lo} to {hi}"));
    }
    Ok(n)
}

fn switch(value: &str, key: &str) -> Result<bool, String> {
    match value {
        "yes" | "true" | "on" | "1" => Ok(true),
        "no" | "false" | "off" | "0" => Ok(false),
        _ => Err(format!("{key} '{value}' must be yes or no")),
    }
}

impl Settings {
    /// How these settings say a layer is turned into shapes.
    pub fn compose(&self) -> crate::compose::Compose {
        crate::compose::Compose {
            enabled: self.compose_layers,
            max_repeated: self.step_repeat_max_commands,
            max_items: self.compose_max_items,
            max_cuts: self.compose_max_cuts,
            max_edges: self.compose_max_edges,
        }
    }

    /// The settings of a configuration text; what the text does not say stays at its default.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let mut s = Settings::default();
        let mut seen: Vec<&str> = Vec::new();
        for (n, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let at = n + 1;
            let (key, value) = line
                .split_once('=')
                .map(|(k, v)| (k.trim(), v.trim()))
                .ok_or_else(|| format!("line {at}: '{line}' is not key = value"))?;
            if seen.contains(&key) {
                return Err(format!("line {at}: {key} is written twice"));
            }
            let wrap = |e: String| format!("line {at}: {e}");
            match key {
                "snap_tolerance_mm" => {
                    s.snap_tolerance_mm = number(value, key, 0.0, 10.0).map_err(wrap)?
                }
                "snap_vertices" => s.snap_vertices = switch(value, key).map_err(wrap)?,
                "snap_pad_centres" => s.snap_pad_centres = switch(value, key).map_err(wrap)?,
                "unit" => {
                    s.unit = Unit::parse(value)
                        .ok_or_else(|| format!("line {at}: unit '{value}' must be mm, in or mil"))?
                }
                "min_visible_opacity" => {
                    s.min_visible_opacity = number(value, key, 0.0, 1.0).map_err(wrap)?
                }
                "default_opacity" => {
                    s.default_opacity = number(value, key, 0.0, 1.0).map_err(wrap)?
                }
                "max_gap_pairs" => {
                    s.max_gap_pairs = whole(value, key, 1, 100_000_000).map_err(wrap)?
                }
                "max_layers" => s.max_layers = whole(value, key, 1, 1024).map_err(wrap)?,
                "copper_layer_by_role" => {
                    s.copper_layer_by_role = switch(value, key).map_err(wrap)?
                }
                "holes_need_copper" => s.holes_need_copper = switch(value, key).map_err(wrap)?,
                "colour_by_attribute" => {
                    s.colour_by_attribute = switch(value, key).map_err(wrap)?
                }
                "inconclusive_exit_zero" => {
                    s.inconclusive_exit_zero = switch(value, key).map_err(wrap)?
                }
                "step_repeat_max_commands" => {
                    s.step_repeat_max_commands = whole(value, key, 0, 10_000_000).map_err(wrap)?
                }
                "compose_layers" => s.compose_layers = switch(value, key).map_err(wrap)?,
                "compose_max_items" => {
                    s.compose_max_items = whole(value, key, 1, 10_000_000).map_err(wrap)?
                }
                "compose_max_cuts" => {
                    s.compose_max_cuts = whole(value, key, 0, 10_000_000).map_err(wrap)?
                }
                "compose_max_edges" => {
                    s.compose_max_edges = whole(value, key, 1_000, 100_000_000).map_err(wrap)?
                }
                "window_fill_max_work" => {
                    s.window_fill_max_work = whole(value, key, 0, 100_000_000).map_err(wrap)?
                }
                other => return Err(format!("line {at}: unknown setting {other}")),
            }
            seen.push(key);
        }
        Ok(s)
    }

    /// The settings of a file, read with a size limit.
    pub fn load(path: &std::path::Path) -> Result<Settings, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if bytes.len() > MAX_CFG_BYTES {
            return Err(format!(
                "{}: the configuration file is above {MAX_CFG_BYTES} bytes",
                path.display()
            ));
        }
        Settings::parse(&String::from_utf8_lossy(&bytes))
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}
