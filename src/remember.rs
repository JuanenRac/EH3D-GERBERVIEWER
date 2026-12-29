// =============================================================================
// EH3D-GERBERVIEWER - src/remember.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The functions that a person chose by hand for layers, kept from one run of the window to the next in one small text file of their own. Each choice is kept under the full path of the
//! file (for a layer of a project, the project and the file of the job) with what the file itself said it was when the choice was made. A file that now says something else, or that is
//! now a drill file, no longer takes the choice. A file of choices that cannot be read as a whole is not used at all.

use crate::function::Function;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The name of the file of choices.
pub const FILE_NAME: &str = "gerberview-functions.txt";

/// The first line of the file.
const HEADER: &str = "eh3d-gerberview functions 1";

/// The largest file of choices that is read or written.
pub const MAX_BYTES: usize = 1_048_576;

/// The most choices that are kept; the oldest ones go first.
pub const MAX_CHOICES: usize = 2_000;

/// One remembered choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub key: String,
    /// What the attribute `.FileFunction` of the file said when the choice was made; empty without the attribute.
    pub said: String,
    pub function: Function,
}

/// The file of choices of the user, in the settings folder of the suite: `%APPDATA%\EH3D`, else `eh3d` in `XDG_CONFIG_HOME`, else `.config/eh3d` in `HOME`.
pub fn default_path() -> Option<PathBuf> {
    path_from(|name| std::env::var_os(name))
}

/// [`default_path`] with the variables of the system given by `var`. A variable that is empty or not a full path is not used.
pub fn path_from(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let full = |name: &str| var(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let folder = full("APPDATA")
        .map(|p| p.join("EH3D"))
        .or_else(|| full("XDG_CONFIG_HOME").map(|p| p.join("eh3d")))
        .or_else(|| full("HOME").map(|p| p.join(".config").join("eh3d")))?;
    Some(folder.join(FILE_NAME))
}

/// The name a choice is kept under: the full path of the file, and for a layer of a project the file of the job inside it. None for a file that is not there or whose path cannot be written
/// in one line.
pub fn key_of(file: &Path, inside: Option<&str>) -> Option<String> {
    let full = std::fs::canonicalize(file).ok()?;
    let mut key = full.to_str()?.to_string();
    if let Some(inside) = inside {
        key.push('|');
        key.push_str(inside);
    }
    (!key.chars().any(char::is_control)).then_some(key)
}

/// What a file says it is, as it is kept in one line.
pub fn said(attribute: Option<&str>) -> String {
    attribute
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .collect()
}

fn parse(text: &str) -> Option<Vec<Choice>> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return None;
    }
    let mut choices: Vec<Choice> = Vec::new();
    for line in lines {
        let mut parts = line.split('\t');
        let function = Function::parse(parts.next()?)?;
        let said = parts.next()?.to_string();
        let key = parts.next()?.to_string();
        if parts.next().is_some() || key.is_empty() || choices.iter().any(|c| c.key == key) {
            return None;
        }
        choices.push(Choice {
            key,
            said,
            function,
        });
    }
    (choices.len() <= MAX_CHOICES).then_some(choices)
}

fn written(choices: &[Choice]) -> String {
    let mut out = format!("{HEADER}\n");
    for c in choices {
        out.push_str(&format!("{}\t{}\t{}\n", c.function.code(), c.said, c.key));
    }
    out
}

/// The choices kept in a file; none when there is no file. An error when the file is there and cannot be read as a whole.
pub fn load(path: &Path) -> Result<Vec<Choice>, String> {
    use std::io::Read;
    let bad = |why: &str| format!("{}: {why}", path.display());
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(bad(&e.to_string())),
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| bad(&e.to_string()))?;
    if bytes.len() > MAX_BYTES {
        return Err(bad("too large"));
    }
    String::from_utf8(bytes)
        .ok()
        .and_then(|text| parse(&text))
        .ok_or_else(|| bad("not a file of layer functions"))
}

/// Keeps the choice for `key`, or with no function forgets it. A damaged file is copied beside itself with the extension `.bak` before it is written again.
pub fn store(path: &Path, key: &str, said: &str, function: Option<Function>) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let (mut choices, damaged) = match load(path) {
        Ok(choices) => (choices, false),
        Err(_) => (Vec::new(), true),
    };
    let before = choices.len();
    choices.retain(|c| c.key != key);
    match function {
        Some(function) => choices.push(Choice {
            key: key.to_string(),
            said: said.to_string(),
            function,
        }),
        // nothing to forget: the file is left as it is
        None if choices.len() == before => return Ok(()),
        None => {}
    }
    while choices.len() > MAX_CHOICES || written(&choices).len() > MAX_BYTES {
        choices.remove(0);
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(failed)?;
    }
    if damaged {
        std::fs::copy(path, path.with_extension("txt.bak")).map_err(failed)?;
    }
    let partial = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&partial, written(&choices)).map_err(failed)?;
    std::fs::rename(&partial, path).map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        failed(e)
    })
}
