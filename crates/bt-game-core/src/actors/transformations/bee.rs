//! The bee's sting and wing-sound blocks (`BeeForm`, `BeeBuzz`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

pub mod states;
pub mod stinger;

use bt_audio::sfx::SourceId;

/// One entry of the bee's sting settings (0xC bytes of `BaBee`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StingSettings {
    pub speed: f32,    // +0x00
    pub cooldown: f32, // +0x04
    pub range: f32,    // +0x08
}

/// T2. +0x1C, `BaBee` (0x20 bytes, `ba/bee.c`): the bee's sting. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeeForm {
    /// +0x00: a stack of two settings; `index` is the one in force.
    pub settings: [StingSettings; 2],
    /// +0x18: the seconds until the next sting.
    pub cooldown: f32,
    /// +0x1C: entry points 5 and 6 count it down and up without a test (wraps as the original's byte).
    pub index: u8,
}

/// T3. +0x34, `BaBuzz` (0x18 bytes, `ba/buzz.c`): the bee's wing sound. Owner: group T2; no other user.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BeeBuzz {
    /// +0x00: the sound source (`bt_audio::sfx`'s id; 0 is none, as the lower crate has it).
    pub source: SourceId,
    pub pitch: f32,         // +0x04
    pub volume: i32,        // +0x08
    pub target_pitch: f32,  // +0x0C
    pub target_volume: i32, // +0x10
    pub time: f32,          // +0x14
}
