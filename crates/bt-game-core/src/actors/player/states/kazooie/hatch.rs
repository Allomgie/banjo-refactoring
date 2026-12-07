//! `actors::player::states::kazooie::hatch` (TU `bs/kaz/hatch.c`): Kazooie sits on an egg (state
//! 0xC5), asks the egg whether it can hatch, then hatches it or gets up again.
//!
//! Equivalence decisions:
//! - The stage is byte 0 of the scratch's word 0 (a signed byte: [`HatchStage`], stored raw); word
//!   1 holds the egg's marker as the scratch keeps a handle: 0 for none, else the marker's index
//!   plus one ([`hatch_egg`]).
//! - The interrupt handler is the state's own ([`kazooie_hatch_interrupt`]); interrupt 0x53 comes
//!   with the egg's marker.
//! - The state table (`D_808004E0_bskazhatch`) is the getter [`kazooie_hatch_hook`].
//!
//! Glitch candidates (panics, one DEVIATIONS row): interrupt 0x53 without a marker in its arguments
//! (the original would send a message to a null marker): `"kazooie hatch: interrupt without the
//! egg's marker"`.

use super::die::KazooieMovesBounds;
use super::{enter_kazooie_state, hook_of, ids, kazooie_interrupt, leave_kazooie_state};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, TurnMode, YawUpdateMode,
};

/// The hatch's stages (T2): the byte 0 of word 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HatchStage {
    /// Leaving the state.
    Leave = 0,
    /// Sitting on the egg.
    Sit = 1,
    /// Hatching it.
    Hatch = 2,
    /// Getting up again.
    GetUp = 3,
}

impl HatchStage {
    /// The stage a stored byte names; `None` for any other value (the original's `switch` has no
    /// arm).
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<HatchStage> {
        match byte {
            0 => Some(HatchStage::Leave),
            1 => Some(HatchStage::Sit),
            2 => Some(HatchStage::Hatch),
            3 => Some(HatchStage::GetUp),
            _ => None,
        }
    }

    /// The byte of the stage.
    #[must_use]
    pub fn byte(self) -> u8 {
        self as u8
    }
}

/// The scratch byte of the stage.
const STAGE_BYTE: usize = 0;
/// The scratch word of the egg (+0x160).
const EGG: usize = 1;

/// The sitting animation (`ASSET_13F_ANIM_KAZHATCH_UNKNOWN`).
const SIT_ANIMATION: i32 = 0x13F;
/// The hatching animation (`ASSET_140_ANIM_KAZHATCH_UNKNOWN`).
const HATCH_ANIMATION: i32 = 0x140;

/// The message that asks the egg whether it can hatch (1 asks again at the mark).
const ASK_EGG: Message = Message(0xA0);
/// The message that tells the egg the player is done with it.
const DONE_WITH_EGG: Message = Message(0x18);
/// The music track a refused egg starts.
const REFUSED_TRACK: i32 = 0xE;

/// The egg the state sits on: word 1 as a marker (0 is none).
#[must_use]
pub fn hatch_egg<W: KazooieMovesBounds>(world: &W, player: PlayerSlot) -> Option<MarkerId> {
    egg_of_word(world.player(player).scratch.words[EGG])
}

/// The marker a stored word names: the marker's index plus one, 0 for none (and none for a word
/// beyond a marker index, which only a corrupt scratch holds).
fn egg_of_word(word: u32) -> Option<MarkerId> {
    let index = u8::try_from(word.checked_sub(1)?).ok()?;
    Some(MarkerId(index))
}

/// The word that stores an egg.
fn word_of_egg(egg: Option<MarkerId>) -> u32 {
    egg.map_or(0, |marker| u32::from(marker.0) + 1)
}

/// Stores the egg in word 1.
fn set_hatch_egg<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot, egg: Option<MarkerId>) {
    world.player_mut(player).scratch.words[EGG] = word_of_egg(egg);
}

/// Enters a stage of the hatch (`func_80800000_bskazhatch`, F6; C6): the stage is stored last.
#[doc(alias = "func_80800000_bskazhatch")]
pub fn set_hatch_stage<W: KazooieMovesBounds>(
    world: &mut W,
    player: PlayerSlot,
    stage: HatchStage,
) {
    match stage {
        HatchStage::Leave | HatchStage::GetUp => {}
        HatchStage::Sit => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, SIT_ANIMATION, 2.5);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(2),
            );
            world.player_mut(player).physics.set_target_speed(0.0);
        }
        HatchStage::Hatch => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, HATCH_ANIMATION, 3.0);
        }
    }
    world
        .player_mut(player)
        .scratch
        .set_byte(STAGE_BYTE, stage.byte());
}

/// The hatch's exit hook (`func_808000A8_bskazhatch`, F7; C7): the stage 0, the common exit.
#[doc(alias = "func_808000A8_bskazhatch")]
pub fn kazooie_hatch_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    set_hatch_stage(world, player, HatchStage::Leave);
    leave_kazooie_state(world, player);
}

/// The hatch's enter hook (`func_808000D4_bskazhatch`, F7; C7): the common enter, no egg yet, the
/// sitting stage.
#[doc(alias = "func_808000D4_bskazhatch")]
pub fn kazooie_hatch_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    world
        .player_mut(player)
        .scratch
        .set_byte(STAGE_BYTE, HatchStage::Leave.byte());
    set_hatch_egg(world, player, None);
    set_hatch_stage(world, player, HatchStage::Sit);
}

/// The hatch's interrupt hook (`func_80800108_bskazhatch`, F8; C7): five interrupts are answered
/// with 1; the egg's request (0x53) takes the egg once, asks it, and is answered with 2; any other
/// goes to the default answer.
///
/// # Panics
///
/// `"kazooie hatch: interrupt without the egg's marker"` for interrupt 0x53 with no marker.
#[doc(alias = "func_80800108_bskazhatch")]
pub fn kazooie_hatch_interrupt<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt() {
        InterruptId(0x15 | 0x1C | 0x1D | 0x1E | 0x25) => {
            world.player_mut(player).state.set_reply(InterruptReply(1));
        }
        InterruptId(0x53) => {
            if world.player(player).scratch.words[EGG] == 0 {
                let egg = world.player(player).interrupt.marker();
                set_hatch_egg(world, player, egg);
                let marker = egg.expect("kazooie hatch: interrupt without the egg's marker");
                if world.send_to_marker(marker, ASK_EGG, 0) <= 0 {
                    world.start_track(REFUSED_TRACK);
                }
                set_physics_mode(world, player, PlayerPhysicsMode(7));
            }
            world.player_mut(player).state.set_reply(InterruptReply(2));
        }
        _ => kazooie_interrupt(world, player),
    }
}

/// The state the hatch ends in (`func_808001E4_bskazhatch`, F9; C7): under a control lock the
/// lock's, else the idle.
#[doc(alias = "func_808001E4_bskazhatch")]
pub fn after_hatch_state<W: KazooieMovesBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    if world.player(player).is_locked() {
        world.locked_player_state(player)
    } else {
        ids::KAZOOIE_IDLE
    }
}

/// A voice of the hatch's animation at one of its marks (pitch 0.95 to 1.05, volume 26000).
fn hatch_voice<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot, sound: i32) {
    world.play_voice_random(player, sound, (0.95, 1.05), (26000, 26000));
}

/// The hatch's update hook (`func_80800220_bskazhatch`, F7; C7): the voices at their marks, the
/// question to the egg at 0.46 of the sitting, and the way out of each stage. Leaving the hatching
/// with the egg wanting the player (a positive answer) returns without asking for a state.
#[doc(alias = "func_80800220_bskazhatch")]
pub fn kazooie_hatch_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let stage = HatchStage::from_byte(world.player(player).scratch.byte(STAGE_BYTE));
    match stage {
        Some(HatchStage::Sit) => {
            for (mark, sound) in [(0.01, 0x459A), (0.2, 0x459B), (0.4, 0x459C)] {
                if world.player(player).animation.is_at(mark) {
                    hatch_voice(world, player, sound);
                }
            }
            if world.player(player).animation.is_at(0.46) {
                let hatches = match hatch_egg(world, player) {
                    Some(egg) => world.send_to_marker(egg, ASK_EGG, 1) <= 0,
                    None => false,
                };
                if hatches {
                    set_hatch_stage(world, player, HatchStage::Hatch);
                } else {
                    set_hatch_stage(world, player, HatchStage::GetUp);
                }
            }
        }
        Some(HatchStage::Hatch) => {
            if world.player(player).animation.is_at(0.6) {
                hatch_voice(world, player, 0x4599);
            }
            if world.player(player).animation.is_stopped() {
                set_physics_mode(world, player, PlayerPhysicsMode(2));
                let slot = world.player(player).slot;
                let egg = hatch_egg(world, player)
                    .expect("kazooie hatch: the hatching without the egg's marker");
                if world.send_to_marker(egg, DONE_WITH_EGG, slot.0) > 0 {
                    return;
                }
                next = after_hatch_state(world, player);
            }
        }
        Some(HatchStage::GetUp) => {
            if world.player(player).animation.is_at(0.6) {
                hatch_voice(world, player, 0x459D);
            }
            if world.player(player).animation.is_stopped() {
                next = after_hatch_state(world, player);
            }
        }
        Some(HatchStage::Leave) | None => {}
    }
    world.set_state(player, next);
}

/// The hatch's state table (`D_808004E0_bskazhatch`, `bskazhatch_entrypoint_0`): the hook of a
/// script.
#[doc(alias = "bskazhatch_entrypoint_0")]
#[must_use]
pub fn kazooie_hatch_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_hatch_exit::<W>,
        kazooie_hatch_enter::<W>,
        kazooie_hatch_update::<W>,
        kazooie_hatch_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_egg_word_is_the_marker_index_plus_one() {
        assert_eq!(egg_of_word(0), None);
        assert_eq!(egg_of_word(1), Some(MarkerId(0)));
        assert_eq!(egg_of_word(2), Some(MarkerId(1)));
        assert_eq!(egg_of_word(256), Some(MarkerId(255)));
        assert_eq!(egg_of_word(257), None);
        assert_eq!(word_of_egg(None), 0);
        assert_eq!(word_of_egg(Some(MarkerId(0))), 1);
        assert_eq!(word_of_egg(Some(MarkerId(7))), 8);
        for index in [0u8, 1, 100, 255] {
            assert_eq!(
                egg_of_word(word_of_egg(Some(MarkerId(index)))),
                Some(MarkerId(index))
            );
        }
    }

    #[test]
    fn stages_round_trip_and_other_bytes_name_none() {
        for byte in 0..=3u8 {
            assert_eq!(
                HatchStage::from_byte(byte).map(HatchStage::byte),
                Some(byte)
            );
        }
        assert_eq!(HatchStage::from_byte(0), Some(HatchStage::Leave));
        assert_eq!(HatchStage::from_byte(1), Some(HatchStage::Sit));
        assert_eq!(HatchStage::from_byte(2), Some(HatchStage::Hatch));
        assert_eq!(HatchStage::from_byte(3), Some(HatchStage::GetUp));
        assert_eq!(HatchStage::from_byte(4), None);
        assert_eq!(HatchStage::from_byte(255), None);
    }
}
