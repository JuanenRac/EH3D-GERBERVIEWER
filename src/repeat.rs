//! The copies of a step and repeat put in place before the shapes are made. The reader keeps a repeated block once, between the command that opens it and the one that closes it,
//! and the shared geometry crate draws only dark shapes at the places the commands name: without this, a panel made with step and repeat showed one board, and the copper of every
//! other copy was missing from the picture, the measures and the checks.

use crate::compose::Compose;
use crate::scene::{Scene, SceneOptions};
use eh3d_parser_gerber::{Command, GerberFile, Operation, Point};
use std::borrow::Cow;

/// The most commands a file may have once its repeats are written out, when the settings say nothing.
pub const DEFAULT_MAX_COMMANDS: usize = 1_000_000;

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
    let mut i = 0;
    while i < cmds.len() {
        let Operation::StepRepeat(Some(repeat)) = &cmds[i].op else {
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
        let total = (nx as usize)
            .checked_mul(ny as usize)
            .and_then(|copies| copies.checked_mul(inner.len()))
            .and_then(|n| n.checked_add(out.len()));
        if total.is_none_or(|n| n > max_commands) {
            out.push(cmds[i].clone());
            i += 1;
            continue;
        }
        if !inner.is_empty() {
            for iy in 0..ny {
                for ix in 0..nx {
                    let (dx, dy) = (f64::from(ix) * repeat.x_step, f64::from(iy) * repeat.y_step);
                    out.extend(inner.iter().map(|c| moved(c, dx, dy)));
                }
            }
        }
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
