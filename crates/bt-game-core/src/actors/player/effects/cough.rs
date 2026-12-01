//! The cough (`Cough`, `overlays/ba/cough.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/sounds.md` fills it in. Step K0-c ports the
//! state getter `bacough_entrypoint_1` (level 0) as a method of the block; the setter, the
//! free, the init and the per-frame update need the player's components and the world and
//! are not part of this step. Step K1a ports the setter [`Player::set_cough`]
//! (`bacough_entrypoint_4`). Wave 4c's rest of `g5/sounds` ports the free ([`Player::free_cough`]), the
//! init ([`Player::init_cough`]) and the per-frame update ([`update_cough`]); the size getter
//! `bacough_entrypoint_0` is dropped (D-20).

use crate::actors::player::effects::sounds::{SoundsBounds, play_sound};
use crate::actors::player::state_machine::state_timers::Noticeability;
use crate::actors::player::{OptionalComponent, Player, PlayerSlot, TransformationId};
use bt_render::animation::AnimationEvaluator;

/// T4. The cough (`BaCough`, 8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Cough {
    pub state: CoughState, // +0x00 [O2]
    /// +0x04: the time to the next cough.
    pub wait: f32,
}

/// T5. The cough's state \[O2: the setter stores the argument's low byte; 0 to 2 are passed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CoughState(pub u8);
impl CoughState {
    pub const RESET: Self = Self(0);
    pub const OFF: Self = Self(1);
    pub const ON: Self = Self(2);
}

impl Cough {
    /// The cough's state (`bacough_entrypoint_1`, `_bacough_entrypoint_1`): 0 reset, 1 off,
    /// 2 on, or whatever byte was stored.
    #[doc(alias = "bacough_entrypoint_1")]
    #[doc(alias = "_bacough_entrypoint_1")]
    pub fn state(&self) -> u8 {
        self.state.0
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Resets the cough when the player is freed (`bacough_entrypoint_2`).
    #[doc(alias = "bacough_entrypoint_2")]
    #[doc(alias = "_bacough_entrypoint_2")]
    pub fn free_cough(&mut self) {
        self.set_cough(0);
    }

    /// Starts the cough off (`bacough_entrypoint_3`): the state is cleared, then set to off.
    #[doc(alias = "bacough_entrypoint_3")]
    #[doc(alias = "_bacough_entrypoint_3")]
    pub fn init_cough(&mut self) {
        self.cough.state = CoughState::RESET;
        self.set_cough(1);
    }

    /// Sets the cough's state (`bacough_entrypoint_4`): off (1) switches the cough's component
    /// off; on (2) restarts the wait at 2 seconds and switches it on; any state is stored as its low
    /// byte.
    #[doc(alias = "bacough_entrypoint_4")]
    #[doc(alias = "_bacough_entrypoint_4")]
    pub fn set_cough(&mut self, state: i32) {
        match state {
            1 => self.switches.set(OptionalComponent::Cough, 0),
            2 => {
                self.cough.wait = 2.0;
                self.switches.set(OptionalComponent::Cough, 1);
            }
            _ => {}
        }
        self.cough.state = CoughState(state as u8);
    }
}

/// The cough's per-frame update (`bacough_entrypoint_5`): while it is on and the actors may
/// notice the player, the wait counts down; when it runs out, the transformation's cough
/// sound is played at a pitch of 0.97 to 1.03 (by a draw: Banjo-Kazooie and Banjo one of three,
/// Kazooie and Mumbo one of two, any other none), and the next wait is drawn: 0.3 to 0.8
/// seconds by a chance of 0.1, else 1.5 to 2.5 by 0.4, else 3.5 to 4.5.
#[doc(alias = "bacough_entrypoint_5")]
#[doc(alias = "_bacough_entrypoint_5")]
pub fn update_cough<W: SoundsBounds + Noticeability>(world: &mut W, player: PlayerSlot) {
    if world.player(player).cough.state != CoughState::ON || !world.is_noticeable(player) {
        return;
    }
    let mut wait = world.player(player).cough.wait;
    let ran_out = world.frame_time().step_timer(&mut wait);
    world.player_mut(player).cough.wait = wait;
    if !ran_out {
        return;
    }
    let roll = world.rng_mut().next_unit();
    let pitch = world.rng_mut().next_float_in(0.97, 1.03);
    let transformation = world.player(player).common.transformation();
    let sound = match transformation {
        TransformationId::BANJO_KAZOOIE | TransformationId::BANJO => {
            if roll < 0.3333 {
                0x571
            } else if 0.6666 < roll {
                0x572
            } else {
                0x573
            }
        }
        TransformationId::KAZOOIE => {
            if roll < 0.5 {
                0x45B
            } else {
                0x59F
            }
        }
        TransformationId::MUMBO => {
            if roll < 0.5 {
                0x50F
            } else {
                0x510
            }
        }
        _ => 0,
    };
    if sound != 0 {
        play_sound(world, player, sound, pitch, 24000);
    }
    let wait = if world.rng_mut().chance(0.1) {
        world.rng_mut().next_float_in(0.3, 0.8)
    } else if world.rng_mut().chance(0.4) {
        world.rng_mut().next_float_in(1.5, 2.5)
    } else {
        world.rng_mut().next_float_in(3.5, 4.5)
    };
    world.player_mut(player).cough.wait = wait;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_is_the_stored_byte() {
        for byte in [0, 1, 2, 3, 0xFF] {
            let cough = Cough {
                state: CoughState(byte),
                wait: 1.5,
            };
            assert_eq!(cough.state(), byte);
        }
    }
}
