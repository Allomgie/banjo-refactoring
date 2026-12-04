//! `actors::transformations::mumbo::states::die` (TU `bs/mum.c`): Mumbo's death (0xEB): knocked
//! away, two bounces and the rest on the floor, with a voice at each of the last two phases.
//!
//! The phase is the scratch word +0x15C ([`MumboDiePhase`], G7, O2); the slide speed is the
//! scratch float +0x16C. The setter stores the phase before the phase's start (O7).

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, row};
use crate::actors::player::{PlayerSlot, StateHook, StateScript};
use crate::actors::transformations::detonator::states::death_interrupt_hook;
use bt_core::math::scalar::max_f32;
use bt_render::animation::controller::PlaybackType;

/// Mumbo's death phases (the scratch word +0x15C): the original's `switch` has no `default`, so a
/// word outside them runs no arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MumboDiePhase(pub u32);

impl MumboDiePhase {
    /// The state's end: the death's own end hook runs.
    pub const END: Self = Self(0);
    /// Knocked away, flying until the floor.
    pub const KNOCKED_AWAY: Self = Self(1);
    /// The first bounce, flying until the floor again.
    pub const BOUNCED: Self = Self(2);
    /// Lying on the floor, sliding to a stop.
    pub const LYING: Self = Self(3);
}

/// The slide's start speed, the knock's vertical velocity and gravity (`func_808002B8_bsmum`).
const KNOCK: (f32, f32, f32) = (250.0, 520.0, -1200.0);
/// The vertical velocity of the bounce.
const BOUNCE_VELOCITY: f32 = 400.0;
/// What the slide loses each frame.
const SLIDE_LOSS: f32 = 10.0;
/// The death animation (index `0xB8`): its subrange, duration and the ends of the two bounces.
const DEATH_ANIMATION: i16 = 0xB8;
const DEATH_SUBRANGE: (f32, f32) = (0.0, 0.4359);
const DEATH_DURATION: f32 = 1.9;
const BOUNCE_END: f32 = 0.812;
/// The sounds: the knock's voice and the landing's effect (volume, pitch).
const KNOCK_VOICE: i32 = 0x50E;
const LANDING_SOUND: (i32, f32, i32) = (0x417, 0.8, 18000);
/// The two voices of the death (a coin decides), and the chance's limit.
const DEATH_VOICES: (i32, i32) = (0x50F, 0x510);
const VOICE_CHANCE: f32 = 0.5;

/// Mumbo's death voice (`func_80800040_bsmum`): one of two, by a draw below one half.
#[doc(alias = "func_80800040_bsmum")]
pub fn play_die_voice<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world.random_unit() < VOICE_CHANCE {
        world.play_voice(player, DEATH_VOICES.0, 1.0);
        return;
    }
    world.play_voice(player, DEATH_VOICES.1, 1.0);
}

/// Switches the death to a phase (`func_808002B8_bsmum`, K&R: the player comes from the caller):
/// the phase is stored first; 0 ends the death, 1 starts the knock with its animation and voice,
/// 2 and 3 end the animation early, play the landing's sound and the voice (2 bounces).
#[doc(alias = "func_808002B8_bsmum")]
pub fn set_die_phase<W: MumboBounds>(world: &mut W, player: PlayerSlot, phase: MumboDiePhase) {
    world.player_mut(player).scratch.words[0] = phase.0;
    match phase {
        MumboDiePhase::END => world.leave_death(player),
        MumboDiePhase::KNOCKED_AWAY => {
            world.player_mut(player).scratch.floats[0] = KNOCK.0;
            world.start_death(player, KNOCK.0, KNOCK.1, KNOCK.2);
            let settings = *world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_smooth_transition(false);
            controller.set_animation_index(DEATH_ANIMATION);
            controller.set_subrange(DEATH_SUBRANGE.0, DEATH_SUBRANGE.1);
            controller.set_duration(DEATH_DURATION);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.play_voice(player, KNOCK_VOICE, 1.0);
        }
        MumboDiePhase::BOUNCED => {
            world.player_mut(player).animation.set_end(BOUNCE_END);
            world.play_effect_with_volume(
                player,
                LANDING_SOUND.0,
                LANDING_SOUND.1,
                LANDING_SOUND.2,
            );
            play_die_voice(world, player);
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(BOUNCE_VELOCITY);
        }
        MumboDiePhase::LYING => {
            world.player_mut(player).animation.set_end(1.0);
            world.play_effect_with_volume(
                player,
                LANDING_SOUND.0,
                LANDING_SOUND.1,
                LANDING_SOUND.2,
            );
            play_die_voice(world, player);
        }
        _ => {}
    }
}

/// The death's exit (`func_80800428_bsmum`): the end of the death, then the session's.
#[doc(alias = "func_80800428_bsmum")]
pub fn die_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    set_die_phase(world, player, MumboDiePhase::END);
    leave_mumbo_session(world, player);
}

/// The death's enter (`func_80800454_bsmum`): the session, the phase 0, then the knock.
#[doc(alias = "func_80800454_bsmum")]
pub fn die_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.player_mut(player).scratch.words[0] = MumboDiePhase::END.0;
    set_die_phase(world, player, MumboDiePhase::KNOCKED_AWAY);
}

/// The death's update (`func_80800484_bsmum`): a frame of the death, the slide's speed as the
/// target speed; the knock and the bounce go on when the floor is reached, the slide loses 10 a
/// frame while lying.
#[doc(alias = "func_80800484_bsmum")]
pub fn die_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death(player);
    let block = world.player_mut(player);
    let speed = block.scratch.floats[0];
    block.physics.set_target_speed(speed);
    match MumboDiePhase(block.scratch.words[0]) {
        MumboDiePhase::KNOCKED_AWAY => {
            if world.player(player).is_stable() {
                set_die_phase(world, player, MumboDiePhase::BOUNCED);
            }
        }
        MumboDiePhase::BOUNCED => {
            if world.player(player).is_stable() {
                set_die_phase(world, player, MumboDiePhase::LYING);
            }
        }
        MumboDiePhase::LYING => {
            let slide = &mut world.player_mut(player).scratch.floats[0];
            if *slide > 0.0 {
                *slide = max_f32(0.0, *slide - SLIDE_LOSS);
            }
        }
        _ => {}
    }
}

/// The death's row of the state table (`bsmum_entrypoint_3`).
#[doc(alias = "bsmum_entrypoint_3")]
#[doc(alias = "_bsmum_entrypoint_3")]
pub fn die_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        die_exit,
        die_enter,
        die_update,
        death_interrupt_hook,
    )
}
