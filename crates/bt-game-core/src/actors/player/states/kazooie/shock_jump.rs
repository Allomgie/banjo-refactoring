//! `actors::player::states::kazooie::shock_jump` (TU `bs/kaz/shock.c`; the mapping's `leg_spring`,
//! renamed at the port, plan N2): the bounce on a shock spring pad (state 0xC3) and the high jump
//! from it (0xC1), with the sparks both make and U1's jump calls ([`shock_sparks`]).
//!
//! Equivalence decisions:
//! - The scratch: word 0 "A is still held" (bounce), word 1 the bounce's phase (0 rising, 1
//!   landing; stored raw, the update's `switch` has no arm for others), the first byte of word 2
//!   the sound source ([`SourceId`]); in the jump word 1 is a flag that is only ever stored 0
//!   (its test always holds, plan C10).
//! - The bounce's `frames() % -2 != 0` is written `% 2 != 0` (the same test for either sign).
//! - The exit's `pivot_height` call is a getter whose result is not read: dropped (plan §10).
//! - The sparks' script is a ROM table of the overlay ([`SoloStateTables::shock_sparks`], handed to
//!   [`spawn_shock_sparks`](super::die::KazooieMovesServices::spawn_shock_sparks)); no value of it is here.
//!
//! [`SoloStateTables::shock_sparks`]: super::super::solo_tables::SoloStateTables::shock_sparks
//! - The state tables (`D_808007A4_bskazshock`, `D_808007B4_bskazshock`; the second has three
//!   trailing zero words, padding) are the getters [`kazooie_shock_bounce_hook`] and
//!   [`kazooie_shock_jump_hook`].

use super::die::KazooieMovesBounds;
use super::walk::apply_kazooie_walk_speed;
use super::{
    enter_kazooie_state, hook_of, ids, kazooie_interrupt, leave_kazooie_state, released, wants,
};
use crate::actors::player::input::Intent;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The state of the high jump from the pad (0xC1).
pub const KAZOOIE_SHOCK_JUMP: PlayerStateId = PlayerStateId(0xC1);

/// The bounce's word "A is still held" (+0x15C).
const HELD: usize = 0;
/// The bounce's phase (+0x160) and the jump's flag.
const PHASE: usize = 1;
/// The byte of the bounce's sound source (first byte of the word at +0x164).
const SOURCE_BYTE: usize = 8;

/// The bounce's animation (`ASSET_27C`) and the high jump's (`ASSET_27A`).
const BOUNCE_ANIMATION: i16 = 0x27C;
const JUMP_ANIMATION: i16 = 0x27A;
/// The ability the high jump uses.
const ABILITY_SHOCK_JUMP: AbilityId = AbilityId(0x45);

/// The bounce's phase (word 1; T2): 0 rising, 1 landing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BouncePhase {
    Rising,
    Landing,
}

impl BouncePhase {
    fn from_word(word: u32) -> Option<BouncePhase> {
        match word {
            0 => Some(BouncePhase::Rising),
            1 => Some(BouncePhase::Landing),
            _ => None,
        }
    }
}

/// The bounce's sound source (byte 0 of word 2).
fn shock_source<W: KazooieMovesBounds>(world: &W, player: PlayerSlot) -> SourceId {
    SourceId(world.player(player).scratch.byte(SOURCE_BYTE))
}

/// The sparks (`bskazshock_entrypoint_0`, F11; C8): the spark particles at the model's point;
/// U1's jump calls it too.
#[doc(alias = "bskazshock_entrypoint_0")]
pub fn shock_sparks<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let point = world.model_point(player);
    let script = world.solo_state_tables().shock_sparks;
    world.spawn_shock_sparks(&point, &script);
}

/// The yaw the stick asks for, the speed of the walk and the horizontal velocity along the ideal:
/// the part both enters share.
fn steer<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_kazooie_walk_speed(world, player);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
}

/// The bounce's enter hook (`bskazshock_entrypoint_1`, F12; C9): the animation's first part, the
/// steering, a sound source set up for the sound of the bounce.
#[doc(alias = "bskazshock_entrypoint_1")]
pub fn kazooie_shock_bounce_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(BOUNCE_ANIMATION);
    controller.set_transition_duration(0.4);
    controller.set_duration(3.0);
    controller.set_subrange(0.0, 0.2);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    steer(world, player);
    let source = world.allocate_source();
    world
        .player_mut(player)
        .scratch
        .set_byte(SOURCE_BYTE, source.0);
    world.set_listener_mode(source, ListenerMode::UNAFFECTED);
    world.reinitialize_source(source);
    world.set_release_policy(source, ReleasePolicy::HELD);
    world.set_source_sound(source, 0x41D);
    world.set_pitch_sweep(source, 1.4, 0.4, -1.2);
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[HELD] = 1;
    scratch.words[PHASE] = 0;
}

/// The bounce's update hook (`bskazshock_entrypoint_2`, F12; C9): sparks, the landing's second
/// part of the animation, the pad's sound, and the way on to the fall damage, the idle, the high
/// jump or the water.
#[doc(alias = "bskazshock_entrypoint_2")]
pub fn kazooie_shock_bounce_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.is_stable(player) {
        // The original takes the remainder by -2; only its being zero matters.
        if world.frame_number() % 2 != 0 {
            shock_sparks(world, player);
        }
    } else {
        shock_sparks(world, player);
    }
    apply_kazooie_walk_speed(world, player);
    let rising = world.player(player).physics.velocity().y;
    if released(world, player, ControllerButton::A) && rising > 0.0 {
        world.reset_gravity(player);
    }
    let source = shock_source(world, player);
    match BouncePhase::from_word(world.player(player).scratch.words[PHASE]) {
        Some(BouncePhase::Rising) => {
            if world.will_take_fall_damage(player) {
                next = ids::KAZOOIE_TUMBLE;
            }
            if world.about_to_land(player, 130) {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_duration(2.8);
                controller.set_playback_type(PlaybackType::Once);
                world.player_mut(player).scratch.words[PHASE] = 1;
            }
        }
        Some(BouncePhase::Landing) => {
            if world.player(player).animation.is_at(0.11) {
                world.play_source(source);
            }
            if world.player(player).animation.is_at(0.4036) {
                world
                    .player_mut(player)
                    .animation
                    .controller_mut()
                    .set_duration(1.4);
            }
            if world.player(player).animation.is_stopped() {
                next = ids::KAZOOIE_IDLE;
            }
        }
        None => {}
    }
    if world.about_to_land(player, 60) {
        if world.player(player).animation.timer() < 0.5
            && released(world, player, ControllerButton::A)
        {
            world.player_mut(player).scratch.words[HELD] = 0;
        }
        if world.is_stable(player) {
            world.player_mut(player).physics.set_target_speed(0.0);
        }
    }
    if world.player(player).animation.is_at(0.5) && world.player(player).scratch.words[HELD] != 0 {
        next = KAZOOIE_SHOCK_JUMP;
    }
    if world.player(player).animation.is_at(0.5551) {
        world
            .player_mut(player)
            .physics
            .set_vertical_velocity(180.0);
    }
    if rising < 0.0 && world.in_water(player) {
        next = ids::FALL_INTO_WATER;
    }
    world.set_state(player, next);
}

/// The bounce's exit hook (`bskazshock_entrypoint_3`, F12; C9): the sound source given back, the
/// common exit.
#[doc(alias = "bskazshock_entrypoint_3")]
pub fn kazooie_shock_bounce_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let source = shock_source(world, player);
    world.finish_source(source);
    leave_kazooie_state(world, player);
}

/// The bounce's state table (`D_808007A4_bskazshock`, `bskazshock_entrypoint_4`).
#[doc(alias = "bskazshock_entrypoint_4")]
#[must_use]
pub fn kazooie_shock_bounce_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_shock_bounce_exit::<W>,
        kazooie_shock_bounce_enter::<W>,
        kazooie_shock_bounce_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The high jump's enter hook (`bskazshock_entrypoint_5`, F13; C10): the launch animation from its
/// middle, the steering, 1820 up with the gravity -1200, the ability used.
#[doc(alias = "bskazshock_entrypoint_5")]
pub fn kazooie_shock_jump_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_duration(1.6);
    controller.set_start(0.5814);
    controller.set_subrange(0.0, 1.0);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    steer(world, player);
    let this = world.player_mut(player);
    this.physics.set_vertical_velocity(1820.0);
    this.physics.set_gravity(-1200.0);
    world.play_sound_plain(player, 0x408, 1.0);
    world.use_ability(ABILITY_SHOCK_JUMP);
    world.player_mut(player).scratch.words[PHASE] = 0;
}

/// The high jump's update hook (`bskazshock_entrypoint_6`, F13; C10): the sparks while the flag is
/// clear, the exits to the fall, the tumble, the flap and the glide.
#[doc(alias = "bskazshock_entrypoint_6")]
pub fn kazooie_shock_jump_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_kazooie_walk_speed(world, player);
    let rising = world.player(player).physics.velocity().y;
    if world.player(player).animation.is_at(0.61) {
        world.play_effect(player, 0x4598, 1.0);
    }
    if released(world, player, ControllerButton::A) && rising > 0.0 {
        world.reset_gravity(player);
    }
    if world.player(player).scratch.words[PHASE] == 0 {
        shock_sparks(world, player);
        if rising < 0.0 {
            next = ids::KAZOOIE_FALL;
        }
    }
    if !world.is_stable(player) {
        if world.will_take_fall_damage(player) {
            next = ids::KAZOOIE_TUMBLE;
        }
        if wants(world, player, Intent::FeatheryFlap) {
            next = ids::FEATHERY_FLAP;
        }
        if world.player(player).physics.vertical_velocity() < 0.0
            && wants(world, player, Intent::Glide)
        {
            next = ids::KAZOOIE_GLIDE;
        }
    }
    world.set_state(player, next);
}

/// The high jump's exit hook (`bskazshock_entrypoint_7`, F13; C10): the gravity back, the common
/// exit.
#[doc(alias = "bskazshock_entrypoint_7")]
pub fn kazooie_shock_jump_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_kazooie_state(world, player);
}

/// The high jump's state table (`D_808007B4_bskazshock`, `bskazshock_entrypoint_8`).
#[doc(alias = "bskazshock_entrypoint_8")]
#[must_use]
pub fn kazooie_shock_jump_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_shock_jump_exit::<W>,
        kazooie_shock_jump_enter::<W>,
        kazooie_shock_jump_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounce_phases_are_rising_then_landing() {
        assert_eq!(BouncePhase::from_word(0), Some(BouncePhase::Rising));
        assert_eq!(BouncePhase::from_word(1), Some(BouncePhase::Landing));
        assert_eq!(BouncePhase::from_word(2), None);
        assert_eq!(BouncePhase::from_word(u32::MAX), None);
    }
}
