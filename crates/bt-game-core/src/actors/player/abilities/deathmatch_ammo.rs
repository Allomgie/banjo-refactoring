//! The ammunition of a deathmatch (`DeathmatchAmmo`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/abilities.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::EggKind;

/// U1 T5. +0x158 (0x30 bytes), behind `Option<Box<…>>`.
pub struct DeathmatchAmmo {
    pub max: [i16; 8],
    pub ammo: [i16; 8],
    pub current: EggKind,
    pub unlimited: bool,
    pub timed: bool,
    pub locks: DeathmatchLocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeathmatchLocks(pub u8);
