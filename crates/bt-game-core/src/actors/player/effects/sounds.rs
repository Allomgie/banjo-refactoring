//! The player's sounds (`PlayerSounds`, `core2/1E76CC0.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/sounds.md` fills it in. Step K0-c ports the
//! two level-0 functions of this file: [`split_sound_flags`] (`func_8009DAAC`) and
//! [`PlayerSounds::set_positional`] (`func_8009E0AC`). The sound functions that play, stop and
//! place sounds need the sound world and are not part of this step.
//!
//! Equivalence decisions:
//! - `func_8009DAAC` hands its two results out through pointers; the port returns them as a
//!   pair (plan O6).
//! - The bound of [`split_sound_flags`] is `LifecycleWorld` alone, the one service trait whose
//!   method it calls; the plan's wider `SoundsBounds` is not declared yet and would imply it.

use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::lifecycle::LifecycleWorld;
use bt_audio::sfx::SourceId;

/// T1. The sounds (0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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
#[derive(Clone, Debug, Default)]
pub struct SoundTables {
    /// The step cycle's four sounds.
    pub step_cycle: Vec<i16>,
    /// The hop cycle's three sounds.
    pub hop_cycle: Vec<i16>,
    /// The sound script that sets up a new source for `start_source` (4a T-W7, O14).
    pub new_source_script: SoundScriptRef,
}

impl PlayerSounds {
    /// Sets whether the voice and the effects are placed at the player (`func_8009E0AC`).
    ///
    /// The original stores the low byte of its `unsigned long` argument.
    #[doc(alias = "func_8009E0AC")]
    pub fn set_positional(&mut self, positional: u32) {
        self.positional = positional as u8;
    }
}

/// The sound flags that a sound id carries above its twelve bits.
const SOUND_ID_MASK: i32 = 0xFFF;
/// The flag that lowers the pitch for a Dragon Kazooie (only when it is the sole flag).
const LOWER_PITCH_FOR_DRAGON: i32 = 0x4000;

/// Splits a sound id into the sound and its flag bits and adjusts the pitch (`func_8009DAAC`).
///
/// Returns the id with the flags stripped (its low twelve bits) and the pitch: lowered by 0.2
/// when the flags are exactly 0x4000 and Kazooie is a Dragon (`is_dragon_kazooie`, asked only
/// then). Any other flag combination, 0x4000 with others included, leaves the pitch alone.
#[doc(alias = "func_8009DAAC")]
pub fn split_sound_flags<W: LifecycleWorld>(world: &mut W, sound: i32, pitch: f32) -> (i32, f32) {
    let flags = sound & !SOUND_ID_MASK;
    let id = sound & SOUND_ID_MASK;
    if flags == LOWER_PITCH_FOR_DRAGON && world.is_dragon_kazooie() {
        (id, pitch - 0.2)
    } else {
        (id, pitch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sounds() -> PlayerSounds {
        PlayerSounds {
            step_source: SourceId(1),
            loop_source: None,
            voice_source: SourceId(2),
            effect_source: SourceId(3),
            spare_source: None,
            step_cycle: 0,
            step_index: 0,
            cleared_10: 0,
            loop_pitch: 1.0,
            hop_cycle: 0,
            positional: 7,
        }
    }

    #[test]
    fn positional_keeps_the_low_byte() {
        let mut block = sounds();
        block.set_positional(0x1_0102);
        assert_eq!(block.positional, 2);
        block.set_positional(1);
        assert_eq!(block.positional, 1);
        assert_eq!(block.loop_pitch, 1.0);
    }
}
