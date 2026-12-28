// =============================================================================
// EH3D-GERBERVIEWER - src/function.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The function of a layer chosen by a person, for a file that says none or says the wrong one. It gives the layer its colour, its name in the picture and its role in `check`.

use crate::align::Role;
use crate::lang::Msg;

/// What a person says a layer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Function {
    CopperTop,
    CopperBottom,
    CopperInner,
    SolderMask,
    Legend,
    Paste,
    Outline,
}

impl Function {
    pub const ALL: [Function; 7] = [
        Function::CopperTop,
        Function::CopperBottom,
        Function::CopperInner,
        Function::SolderMask,
        Function::Legend,
        Function::Paste,
        Function::Outline,
    ];

    /// The word of the command line.
    pub fn code(self) -> &'static str {
        match self {
            Function::CopperTop => "copper-top",
            Function::CopperBottom => "copper-bottom",
            Function::CopperInner => "copper-inner",
            Function::SolderMask => "mask",
            Function::Legend => "legend",
            Function::Paste => "paste",
            Function::Outline => "outline",
        }
    }

    pub fn parse(text: &str) -> Option<Function> {
        Function::ALL.into_iter().find(|f| f.code() == text)
    }

    pub fn role(self) -> Role {
        match self {
            Function::CopperTop | Function::CopperBottom | Function::CopperInner => Role::Copper,
            _ => Role::Other,
        }
    }

    /// The colour, the same one the attribute `.FileFunction` gives to that function.
    pub fn colour(self) -> &'static str {
        match self {
            Function::CopperTop => "#c8a33c",
            Function::CopperBottom => "#3c7bc8",
            Function::CopperInner => "#b5651d",
            Function::SolderMask => "#2e8b57",
            Function::Legend => "#e8e8e8",
            Function::Paste => "#9aa0a6",
            Function::Outline => "#ffd700",
        }
    }

    /// The name of the function in the language of the person.
    pub fn msg(self) -> Msg {
        match self {
            Function::CopperTop => Msg::FnCopperTop,
            Function::CopperBottom => Msg::FnCopperBottom,
            Function::CopperInner => Msg::FnCopperInner,
            Function::SolderMask => Msg::FnMask,
            Function::Legend => Msg::FnLegend,
            Function::Paste => Msg::FnPaste,
            Function::Outline => Msg::FnOutline,
        }
    }
}
