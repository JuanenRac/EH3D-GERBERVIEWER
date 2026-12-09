// =============================================================================
// EH3D-GERBERVIEWER - src/repeat.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The copies of a step and repeat put in place before the shapes are made. The reader keeps a repeated block once, between the command that opens it and the one that closes it,
//! and the shared geometry crate draws only dark shapes at the places the commands name: without this, a panel made with step and repeat showed one board, and the copper of every
//! other copy was missing from the picture, the measures and the checks.
//!
//! The copies are written along Y first and then along X, the order of the Gerber specification, which changes the picture when copies with dark and clear objects overlap. Every
//! copy starts with the aperture, polarity and transforms the block started with, so that all of them are the same.

use crate::compose::Compose;
use crate::scene::{Scene, SceneOptions};
use eh3d_parser_gerber::{Command, GerberFile, Mirror, Operation, Point, Polarity};
use std::borrow::Cow;

/// The most commands a file may have once its repeats are written out, when the settings say nothing.
pub const DEFAULT_MAX_COMMANDS: usize = 1_000_000;

/// An aperture number no file can define (they start at 10), selected to go back to "no aperture selected".
const NO_APERTURE: u32 = 0;

/// What a command leaves in force for the ones after it.
#[derive(Clone, Copy)]
struct State {
    aperture: Option<u32>,
    polarity: Polarity,
    mirror: Mirror,
    rotation: f64,
    scale: f64,
}

impl State {
    /// The state a file starts with.
    const START: State = State {
        aperture: None,
        polarity: Polarity::Dark,
        mirror: Mirror::None,
        rotation: 0.0,
        scale: 1.0,
    };

    fn after(mut self, commands: &[Command]) -> State {
        for c in commands {
            match &c.op {
                Operation::SelectAperture(n) => self.aperture = Some(*n),
                Operation::Polarity(p) => self.polarity = *p,
                Operation::LoadMirror(m) => self.mirror = *m,
                Operation::LoadRotation(r) => self.rotation = *r,
                Operation::LoadScale(s) => self.scale = *s,
                _ => {}
            }
        }
        self
    }

    /// The operations that take `self` back to `start`.
    fn back_to(self, start: State) -> Vec<Operation> {
        let mut ops = Vec::new();
        if self.aperture != start.aperture {
            ops.push(Operation::SelectAperture(
                start.aperture.unwrap_or(NO_APERTURE),
            ));
        }
        if self.polarity != start.polarity {
            ops.push(Operation::Polarity(start.polarity));
        }
        if self.mirror != start.mirror {
            ops.push(Operation::LoadMirror(start.mirror));
        }
        if self.rotation != start.rotation {
            ops.push(Operation::LoadRotation(start.rotation));
        }
        if self.scale != start.scale {
            ops.push(Operation::LoadScale(start.scale));
        }
        ops
    }
}

fn moved(command: &Command, dx: f64, dy: f64) -> Command {
    let at = |p: &Point| Point {
        x: p.x + dx,
        y: p.y + dy,
    };
    let mut copy = command.clone();
    match &mut copy.op {
        Operation::Move { to } => *to = at(to),
        Operation::Flash { at: place } => *place = at(place),
        // the centre of an arc is given from its start, so it moves with the ends
        Operation::Line { from, to } | Operation::Arc { from, to, .. } => {
            *from = at(from);
            *to = at(to);
        }
        _ => {}
    }
    copy
}

/// The file with every step and repeat written out as its copies. A repeat that would take the file past `max_commands` is left as it is, so the scene still says that a step and
/// repeat is not drawn; with 0 nothing is written out.
pub fn expand(file: &GerberFile, max_commands: usize) -> Cow<'_, GerberFile> {
    let opens = |c: &Command| matches!(c.op, Operation::StepRepeat(Some(_)));
    if max_commands == 0 || !file.commands.iter().any(opens) {
        return Cow::Borrowed(file);
    }
    let cmds = &file.commands;
    let mut out: Vec<Command> = Vec::new();
    let mut state = State::START;
    let mut i = 0;
    while i < cmds.len() {
        let Operation::StepRepeat(Some(repeat)) = &cmds[i].op else {
            state = state.after(std::slice::from_ref(&cmds[i]));
            out.push(cmds[i].clone());
            i += 1;
            continue;
        };
        // the block ends at the next step and repeat command, one that closes it or one that opens another, or at the end of the file
        let end = cmds[i + 1..]
            .iter()
            .position(|c| matches!(c.op, Operation::StepRepeat(_)))
            .map_or(cmds.len(), |n| i + 1 + n);
        let inner = &cmds[i + 1..end];
        let (nx, ny) = (repeat.x_repeats, repeat.y_repeats);
        let last = state.after(inner);
        // what is written between two copies, so that the next one starts as the first did
        let restore: Vec<Command> = last
            .back_to(state)
            .into_iter()
            .map(|op| Command {
                line: cmds[i].line,
                op,
            })
            .collect();
        let total = (nx as usize)
            .checked_mul(ny as usize)
            .and_then(|copies| copies.checked_mul(inner.len() + restore.len()))
            .map(|n| n.saturating_sub(restore.len()))
            .and_then(|n| n.checked_add(out.len()));
        if total.is_none_or(|n| n > max_commands) {
            out.push(cmds[i].clone());
            i += 1;
            continue;
        }
        if !inner.is_empty() {
            for ix in 0..nx {
                for iy in 0..ny {
                    if ix > 0 || iy > 0 {
                        out.extend_from_slice(&restore);
                    }
                    let (dx, dy) = (f64::from(ix) * repeat.x_step, f64::from(iy) * repeat.y_step);
                    out.extend(inner.iter().map(|c| moved(c, dx, dy)));
                }
            }
        }
        state = last;
        i = end;
        if cmds
            .get(i)
            .is_some_and(|c| matches!(c.op, Operation::StepRepeat(None)))
        {
            i += 1;
        }
    }
    Cow::Owned(GerberFile {
        commands: out,
        ..file.clone()
    })
}

/// The shapes of a Gerber layer with the copies of its repeats, composed with the usual limits (see `compose::gerber_scene`).
pub fn gerber_scene(file: &GerberFile, options: &SceneOptions, max_commands: usize) -> Scene {
    let compose = Compose {
        max_repeated: max_commands,
        ..Compose::default()
    };
    crate::compose::gerber_scene(file, options, &compose)
}
