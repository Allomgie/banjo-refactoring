//! The player's sounds (`PlayerSounds`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/sounds.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::world::SoundScriptRef;
use bt_audio::sfx::SourceId;

/// T1. The sounds (0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerSounds {
    /// +0x00: the source of the step sounds and the step cycle.
    pub step_source: SourceId,
    /// +0x01: the slide loop's source while it plays [O4: tested `!= 0`].
    pub loop_source: Option<SourceId>,
    /// +0x02: the voice's source.
    pub voice_source: SourceId,
    /// +0x03: the source of the effects (the flight's sounds).
    pub effect_source: SourceId,
    /// +0x04: a source no function of the file allocates; released if set \[O4\].
    pub spare_source: Option<SourceId>,
    /// +0x08: the step cycle's index (0 to 3).
    pub step_cycle: u32,
    /// +0x0C: the index into the transformation's step lists (both lists share it).
    pub step_index: i32,
    /// +0x10: cleared by the init; read nowhere (O10).
    pub cleared_10: i32,
    /// +0x14: the slide loop's pitch, 0.9 to 1.5.
    pub loop_pitch: f32,
    /// +0x18: the hop cycle's index (0 to 2).
    pub hop_cycle: i32,
    /// +0x1C: the voice and the effects are placed at the player \[O1: the setter stores the argument's low byte\].
    pub positional: u8,
}

/// T2. The tables of the file (`D_80119200`, `D_80119208`, `D_80119210`: ROM content).
#[derive(Clone, Debug)]
pub struct SoundTables {
    /// The step cycle's four sounds.
    pub step_cycle: Vec<i16>,
    /// The hop cycle's three sounds.
    pub hop_cycle: Vec<i16>,
    /// The sound script that sets up a new source for `start_source` (4a T-W7, O14).
    pub new_source_script: SoundScriptRef,
}
