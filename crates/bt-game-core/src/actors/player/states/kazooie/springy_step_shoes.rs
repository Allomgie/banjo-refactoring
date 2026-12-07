//! `actors::player::states::kazooie::springy_step_shoes` (TU `bs/kaz/shoesspringjump.c`): the
//! springy step shoes' jump (state 0x186): a crouch, then a high launch that uses the shoes up.
//!
//! Equivalence decisions:
//! - The phase is word 0 of the scratch ([`SpringyPhase`], stored raw; the update's `switch` has no
//!   arm for a word it does not know).
//! - The state table (`D_80800270_bskazshoesspringjump`) is the getter [`kazooie_springy_jump_hook`];
//!   its interrupt hook is U1's [`kazooie_interrupt`].

use super::die::KazooieMovesBounds;
use super::walk::apply_kazooie_walk_speed;
use super::{
    enter_kazooie_state, hook_of, ids, kazooie_interrupt, leave_kazooie_state, scratch_word,
    set_scratch_word,
};
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};

/// The springy jump's phases (T2): word 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpringyPhase {
    /// Leaving the state: the gravity back.
    Leave = 0,
    /// The crouch.
    Crouch = 1,
    /// The launch.
    Launch = 2,
}

impl SpringyPhase {
    /// The phase a word names; `None` for any other word.
    #[must_use]
    pub fn from_word(word: u32) -> Option<SpringyPhase> {
        match word {
            0 => Some(SpringyPhase::Leave),
            1 => Some(SpringyPhase::Crouch),
            2 => Some(SpringyPhase::Launch),
            _ => None,
        }
    }

    /// The word of the phase.
    #[must_use]
    pub fn word(self) -> u32 {
        self as u32
    }
}

/// The scratch word of the phase.
const PHASE: usize = 0;
/// The crouch's animation (`ASSET_24C_ANIM_BSKAZSHOESSPRINGJUMP_UNKNOWN`).
const CROUCH_ANIMATION: i32 = 0x24C;

/// Enters a phase of the springy jump (`func_80800000_bskazshoesspringjump`, F18; C12): the phase
/// is stored last.
#[doc(alias = "func_80800000_bskazshoesspringjump")]
pub fn set_springy_phase<W: KazooieMovesBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: SpringyPhase,
) {
    match phase {
        SpringyPhase::Leave => world.reset_gravity(player),
        SpringyPhase::Crouch => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, CROUCH_ANIMATION, 1.9);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            let this = world.player_mut(player);
            this.physics.set_target_speed(0.0);
            this.physics.set_gravity(-2700.0);
        }
        SpringyPhase::Launch => {
            world.spring_puff_large(player);
            set_physics_mode(world, player, PlayerPhysicsMode(6));
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(3207.0);
            world.play_voice_random(player, 0x4598, (0.95, 1.05), (0x7FFF, 0x7FFF));
        }
    }
    set_scratch_word(world, player, PHASE, phase.word());
}

/// The springy jump's exit hook (`bskazshoesspringjump_entrypoint_0`, F19; C12): the gravity back,
/// the shoes available again, the alarm audible, the common exit.
#[doc(alias = "bskazshoesspringjump_entrypoint_0")]
pub fn kazooie_springy_jump_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    set_springy_phase(world, player, SpringyPhase::Leave);
    world.set_shoes(player, ShoesMode::AVAILABLE);
    world.player_mut(player).shoes.set_alarm_muted(0);
    leave_kazooie_state(world, player);
}

/// The springy jump's enter hook (`bskazshoesspringjump_entrypoint_1`, F19; C12): the alarm muted,
/// the crouch.
#[doc(alias = "bskazshoesspringjump_entrypoint_1")]
pub fn kazooie_springy_jump_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    world.player_mut(player).shoes.set_alarm_muted(1);
    set_scratch_word(world, player, PHASE, SpringyPhase::Leave.word());
    set_springy_phase(world, player, SpringyPhase::Crouch);
}

/// The springy jump's update hook (`bskazshoesspringjump_entrypoint_2`, F19; C12): the launch at
/// 0.4744 of the crouch; in the air the small puffs while the animation is early, the steering,
/// the fall when it is over.
#[doc(alias = "bskazshoesspringjump_entrypoint_2")]
pub fn kazooie_springy_jump_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match SpringyPhase::from_word(scratch_word(world, player, PHASE)) {
        Some(SpringyPhase::Crouch) => {
            if world.player(player).animation.is_at(0.4744) {
                set_springy_phase(world, player, SpringyPhase::Launch);
            }
        }
        Some(SpringyPhase::Launch) => {
            if world.player(player).animation.timer() < 0.87 {
                world.spring_puff_small(player);
            }
            apply_kazooie_walk_speed(world, player);
            if world.player(player).animation.is_stopped() {
                next = ids::KAZOOIE_FALL;
            }
        }
        Some(SpringyPhase::Leave) | None => {}
    }
    world.set_state(player, next);
}

/// The springy jump's state table (`D_80800270_bskazshoesspringjump`,
/// `bskazshoesspringjump_entrypoint_3`).
#[doc(alias = "bskazshoesspringjump_entrypoint_3")]
#[must_use]
pub fn kazooie_springy_jump_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_springy_jump_exit::<W>,
        kazooie_springy_jump_enter::<W>,
        kazooie_springy_jump_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_round_trip_and_other_words_name_none() {
        assert_eq!(SpringyPhase::from_word(0), Some(SpringyPhase::Leave));
        assert_eq!(SpringyPhase::from_word(1), Some(SpringyPhase::Crouch));
        assert_eq!(SpringyPhase::from_word(2), Some(SpringyPhase::Launch));
        for word in 0..=2u32 {
            assert_eq!(
                SpringyPhase::from_word(word).map(SpringyPhase::word),
                Some(word)
            );
        }
        assert_eq!(SpringyPhase::from_word(3), None);
        assert_eq!(SpringyPhase::from_word(u32::MAX), None);
    }
}
