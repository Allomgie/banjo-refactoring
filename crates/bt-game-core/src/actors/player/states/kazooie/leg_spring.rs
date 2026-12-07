//! `actors::player::states::kazooie::leg_spring` (TU `bs/kaz/spring.c`; the mapping's
//! `feathery_flap`, renamed at the port, plan N1): Kazooie's leg spring (state 0xC6), entered by Z
//! and A with the ability: a wind-up, one strong flap, then a hover until A is let go.
//!
//! Equivalence decisions:
//! - The phase is byte 0 of the scratch's word 0 (a signed byte: [`LegSpringPhase`], stored raw,
//!   read through [`LegSpringPhase::from_byte`]); word 1 holds "Z was pressed" (the dive queued).
//! - The original's flap phase tests the *address* of `bastick_distance` (a matching artefact):
//!   the yaw ideal always comes from the stick, so the port does it unconditionally.
//! - The state table (`D_80800430_bskazspring`) is the getter [`kazooie_leg_spring_hook`]; its
//!   interrupt hook is U1's [`kazooie_interrupt`].

use super::die::KazooieMovesBounds;
use super::{
    enter_kazooie_state, hook_of, ids, kazooie_interrupt, leave_kazooie_state, pressed, released,
    wants,
};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::lerp;
use bt_input::mapping::ControllerButton;

/// The leg spring's phases (T2): the byte 0 of word 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegSpringPhase {
    /// Leaving the state.
    Leave = 0,
    /// The wind-up.
    WindUp = 1,
    /// The strong flap.
    Flap = 2,
    /// The hover loop until A is let go.
    Hover = 3,
}

impl LegSpringPhase {
    /// The phase a stored byte names; `None` for any other value (the original's `switch` has no
    /// arm).
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<LegSpringPhase> {
        match byte {
            0 => Some(LegSpringPhase::Leave),
            1 => Some(LegSpringPhase::WindUp),
            2 => Some(LegSpringPhase::Flap),
            3 => Some(LegSpringPhase::Hover),
            _ => None,
        }
    }

    /// The byte of the phase.
    #[must_use]
    pub fn byte(self) -> u8 {
        self as u8
    }
}

/// The scratch byte of the phase.
const PHASE_BYTE: usize = 0;
/// The scratch word that says Z was pressed (+0x160).
const DIVE_QUEUED: usize = 1;

/// The wind-up's animation (`ASSET_142_ANIM_BSKAZSPRING_UNKNOWN`).
const WIND_UP_ANIMATION: i32 = 0x142;
/// The hover's animation (`ASSET_288_ANIM_BSKAZFLY_UNKNOWN`).
const HOVER_ANIMATION: i32 = 0x288;

/// The phase as the scratch holds it.
fn stored_phase<W: KazooieMovesBounds>(world: &W, player: PlayerSlot) -> Option<LegSpringPhase> {
    LegSpringPhase::from_byte(world.player(player).scratch.byte(PHASE_BYTE))
}

/// The target speed from the stick (`func_80800000_bskazspring`, F3; C3): nothing in the dead
/// zone, else the zone's position between 80 and 200.
#[doc(alias = "func_80800000_bskazspring")]
pub fn leg_spring_speed<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    let (position, zone) = (this.stick.zone_position(), this.stick.zone());
    let speed = if zone == StickZone::Dead {
        0.0
    } else {
        lerp(position, 80.0, 200.0)
    };
    world.player_mut(player).physics.set_target_speed(speed);
}

/// Enters a phase of the leg spring (`func_80800064_bskazspring`, F4; C4): the phase is stored
/// last.
#[doc(alias = "func_80800064_bskazspring")]
pub fn set_leg_spring_phase<W: KazooieMovesBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: LegSpringPhase,
) {
    match phase {
        LegSpringPhase::Leave => {
            world.player_mut(player).stick.pop_zones();
            world.reset_gravity(player);
            world.reset_terminal_velocity(player);
        }
        LegSpringPhase::WindUp => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_once_smooth(&settings, WIND_UP_ANIMATION, 1.4);
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
                YawUpdateMode(1),
                TurnMode(1),
                PlayerPhysicsMode(2),
            );
            let this = world.player_mut(player);
            let slowed = this.physics.target_speed() * 0.7;
            this.physics.set_target_speed(slowed);
            this.physics.set_gravity(-1200.0);
            this.physics.set_terminal_velocity(-533.3);
            this.stick.push_zones();
            this.stick.set_zone_max(0, 0.03);
            this.stick.set_zone_max(1, 1.0);
            this.scratch.words[DIVE_QUEUED] = 0;
        }
        LegSpringPhase::Flap => {
            let this = world.player_mut(player);
            this.yaw.set_update_mode(YawUpdateMode(2));
            this.turn_control.set_mode(TurnMode(3));
            this.yaw.turn_within(1.0);
            let angle = world.stick_angle_in_view(player);
            let this = world.player_mut(player);
            this.yaw.set_ideal(angle);
            let ideal = this.yaw.ideal();
            this.physics.set_target_yaw(ideal);
            let speed = this.physics.target_speed();
            this.physics.set_horizontal_velocity(ideal, speed);
            leg_spring_speed(world, player);
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(1293.0);
            world.play_voice_with_volume(player, 0x45A5, 1.0, 22000);
        }
        LegSpringPhase::Hover => {
            let settings = world.animation_settings();
            world
                .player_mut(player)
                .animation
                .play_loop_smooth(&settings, HOVER_ANIMATION, 0.18);
        }
    }
    world
        .player_mut(player)
        .scratch
        .set_byte(PHASE_BYTE, phase.byte());
}

/// The leg spring's exit hook (`func_80800244_bskazspring`, F5; C5): the phase 0, the common
/// exit.
#[doc(alias = "func_80800244_bskazspring")]
pub fn kazooie_leg_spring_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    set_leg_spring_phase(world, player, LegSpringPhase::Leave);
    leave_kazooie_state(world, player);
}

/// The leg spring's enter hook (`func_80800270_bskazspring`, F5; C5): the common enter, the
/// wind-up.
#[doc(alias = "func_80800270_bskazspring")]
pub fn kazooie_leg_spring_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    world
        .player_mut(player)
        .scratch
        .set_byte(PHASE_BYTE, LegSpringPhase::Leave.byte());
    set_leg_spring_phase(world, player, LegSpringPhase::WindUp);
}

/// The leg spring's update hook (`func_808002A0_bskazspring`, F5; C5): the wind-up's effect and
/// the strong flap at their marks, the hover until A is let go or the floor is reached, and Z's
/// queued dive that becomes the glide once falling.
#[doc(alias = "func_808002A0_bskazspring")]
pub fn kazooie_leg_spring_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match stored_phase(world, player) {
        Some(LegSpringPhase::WindUp) => {
            if world.player(player).animation.is_at(0.22) {
                world.play_effect_with_volume(player, 0x3FF, 0.558, 22000);
            }
            if world.player(player).animation.is_at(0.3) {
                set_leg_spring_phase(world, player, LegSpringPhase::Flap);
            }
        }
        Some(LegSpringPhase::Flap) => {
            leg_spring_speed(world, player);
            if world.player(player).animation.is_stopped() {
                set_leg_spring_phase(world, player, LegSpringPhase::Hover);
            }
        }
        Some(LegSpringPhase::Hover) => {
            leg_spring_speed(world, player);
            if released(world, player, ControllerButton::A) {
                next = ids::KAZOOIE_FALL;
            }
            if world.is_stable(player) {
                next = ids::KAZOOIE_FALL;
            }
        }
        Some(LegSpringPhase::Leave) | None => {}
    }
    if pressed(world, player, ControllerButton::Z) {
        world.player_mut(player).scratch.words[DIVE_QUEUED] = 1;
    }
    if world.player(player).scratch.words[DIVE_QUEUED] != 0
        && world.player(player).physics.vertical_velocity() < 0.0
        && wants(world, player, Intent::Glide)
    {
        next = ids::KAZOOIE_GLIDE;
    }
    world.set_state(player, next);
}

/// The leg spring's state table (`D_80800430_bskazspring`, `bskazspring_entrypoint_0`): the hook
/// of a script.
#[doc(alias = "bskazspring_entrypoint_0")]
#[must_use]
pub fn kazooie_leg_spring_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_leg_spring_exit::<W>,
        kazooie_leg_spring_enter::<W>,
        kazooie_leg_spring_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_round_trip_and_other_bytes_name_none() {
        assert_eq!(LegSpringPhase::from_byte(0), Some(LegSpringPhase::Leave));
        assert_eq!(LegSpringPhase::from_byte(1), Some(LegSpringPhase::WindUp));
        assert_eq!(LegSpringPhase::from_byte(2), Some(LegSpringPhase::Flap));
        assert_eq!(LegSpringPhase::from_byte(3), Some(LegSpringPhase::Hover));
        for byte in 0..=3u8 {
            assert_eq!(
                LegSpringPhase::from_byte(byte).map(LegSpringPhase::byte),
                Some(byte)
            );
        }
        assert_eq!(LegSpringPhase::from_byte(4), None);
        assert_eq!(LegSpringPhase::from_byte(255), None);
    }
}
