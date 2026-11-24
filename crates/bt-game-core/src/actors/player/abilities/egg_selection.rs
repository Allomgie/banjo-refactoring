//! The egg selection and the egg lists.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/abilities.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::EggKind;

/// U1 T2. +0x64 (4 bytes).
pub struct EggSelection {
    pub mode: EggMode,
    pub index: u8,
    pub options: EggOptions,
    pub hud_phase: EggHudPhase,
}

/// U1 T4. ROM content (`D_80117E30`, `D_80117E3C`).
pub struct EggLists {
    pub per_mode: Vec<Vec<EggKind>>,
    pub shots: Vec<EggShotRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EggHudPhase {
    Closed = 0,
    Opening = 1,
    Open = 2,
}

/// U1 T3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggMode(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggOptions(pub u8);
impl EggOptions {
    pub const NO_CYCLE: Self = Self(0x1);
    pub const NO_COUNT_POPUP: Self = Self(0x2);
    pub const FREE: Self = Self(0x4);
    pub const SHOW_COUNT: Self = Self(0x8);
    pub const TIMED: Self = Self(0x10);
}

pub struct EggShotRow {
    pub burst: u8,
    pub rapid: u8,
}
