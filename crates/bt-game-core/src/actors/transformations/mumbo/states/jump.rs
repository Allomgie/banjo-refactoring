//! `actors::transformations::mumbo::states::jump` (TU `bs/mum.c`): Mumbo's jump (0xE8): rising
//! with a jump of 710 and a voice at a random pitch, the peak, the fall's end and the landing.
//!
//! The jump's phase is the scratch word +0x15C ([`MumboJumpPhase`], G7, O2). The setter stores
//! the phase before its start (O7); a phase beyond 0 to 4 runs no arm (the `switch` has no
//! `default`).

use super::common::{
    MumboBounds, apply_mumbo_stick_speed, enter_mumbo_session, leave_mumbo_session,
    mumbo_interrupt, row,
};
use crate::actors::player::input::conditions::will_take_fall_damage;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// Mumbo's jump phases (the scratch word +0x15C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MumboJumpPhase(pub u32);

impl MumboJumpPhase {
    /// The state's end: gravity back to its default.
    pub const END: Self = Self(0);
    /// Rising: the jump's animation plays once.
    pub const RISING: Self = Self(1);
    /// The peak: the animation's end is stretched.
    pub const PEAK: Self = Self(2);
    /// The landing is near: the animation's end is faster.
    pub const LANDING: Self = Self(3);
    /// The ground is very near: the fastest end.
    pub const TOUCHDOWN: Self = Self(4);
}

/// The jump's animation and its timing: duration, transition, start and subrange end.
const JUMP_ANIMATION: i16 = 0xBD;
const JUMP_DURATION: f32 = 1.2;
const JUMP_TRANSITION: f32 = 0.134;
const JUMP_START: f32 = 0.144;
const JUMP_SUBRANGE: (f32, f32) = (0.0, 0.57);
/// The jump's vertical velocity and gravity.
const JUMP_VELOCITY: f32 = 710.0;
const JUMP_GRAVITY: f32 = -1350.0;
/// The animation's end and duration at the peak, at the landing and at the touchdown.
const PEAK_END: (f32, f32) = (0.6064, 8.0);
const LANDING_END: (f32, f32) = (1.0, 1.3);
const TOUCHDOWN_END: (f32, f32) = (1.0, 0.9);
/// The jump's voice: the sound and the range of its pitch.
const JUMP_VOICE: i32 = 0x511;
const VOICE_PITCH: (f32, f32) = (0.8, 1.1);
/// The flag that holds the player still while it is set.
const HOLD_FLAG: PlayerFlagId = PlayerFlagId(0xF);
/// How near the ground the touchdown and the landing phases start.
const TOUCHDOWN_HEIGHT: i32 = 0x82;
const LANDING_HEIGHT: i32 = 0x5A;
/// The button that holds the jump up.
const JUMP_BUTTON: ControllerButton = ControllerButton::A;

/// The jump's voice (`func_80800000_bsmum`): at a pitch drawn between 0.8 and 1.1.
#[doc(alias = "func_80800000_bsmum")]
pub fn play_jump_voice<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let pitch = world.random_in(VOICE_PITCH.0, VOICE_PITCH.1);
    world.play_voice(player, JUMP_VOICE, pitch);
}

/// Switches the jump to a phase (`func_808007A0_bsmum`, K&R: the player comes from the caller): the
/// phase is stored first; 1 starts the jump, 2 to 4 shorten the animation, 0 resets the gravity.
#[doc(alias = "func_808007A0_bsmum")]
pub fn set_jump_phase<W: MumboBounds>(world: &mut W, player: PlayerSlot, phase: MumboJumpPhase) {
    world.player_mut(player).scratch.words[0] = phase.0;
    match phase {
        MumboJumpPhase::RISING => {
            let settings = *world.animation_settings();
            let controller = world.player_mut(player).animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(JUMP_ANIMATION);
            controller.set_duration(JUMP_DURATION);
            controller.set_transition_duration(JUMP_TRANSITION);
            controller.set_start(JUMP_START);
            controller.set_subrange(JUMP_SUBRANGE.0, JUMP_SUBRANGE.1);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
            world.set_modes(
                player,
                PlayerAnimUpdateMode(1),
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
            apply_mumbo_stick_speed(world, player);
            let block = world.player_mut(player);
            let yaw = block.yaw.ideal();
            let speed = block.physics.target_speed();
            block.physics.set_horizontal_velocity(yaw, speed);
            block.physics.set_vertical_velocity(JUMP_VELOCITY);
            block.physics.set_gravity(JUMP_GRAVITY);
            play_jump_voice(world, player);
        }
        MumboJumpPhase::PEAK => world
            .player_mut(player)
            .animation
            .set_end_and_duration(PEAK_END.0, PEAK_END.1),
        MumboJumpPhase::LANDING => world
            .player_mut(player)
            .animation
            .set_end_and_duration(LANDING_END.0, LANDING_END.1),
        MumboJumpPhase::TOUCHDOWN => world
            .player_mut(player)
            .animation
            .set_end_and_duration(TOUCHDOWN_END.0, TOUCHDOWN_END.1),
        MumboJumpPhase::END => world.reset_gravity(player),
        _ => {}
    }
}

/// The jump's exit (`func_80800980_bsmum`): the session's end, the phase 0, and a speed of 0 when
/// the landing follows.
#[doc(alias = "func_80800980_bsmum")]
pub fn jump_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
    set_jump_phase(world, player, MumboJumpPhase::END);
    if world.player(player).state.next() == PlayerStateId::MUMBO_LAND {
        world.player_mut(player).physics.set_target_speed(0.0);
    }
}

/// The jump's enter (`func_808009C8_bsmum`): the session, the phase 0 stored, then the jump.
#[doc(alias = "func_808009C8_bsmum")]
pub fn jump_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.player_mut(player).scratch.words[0] = MumboJumpPhase::END.0;
    set_jump_phase(world, player, MumboJumpPhase::RISING);
}

/// The jump's update (`func_808009F8_bsmum`): the steering (still while the flag holds), the
/// gravity let go when the button is or the ability is gone; the phases follow the animation to
/// the landing; a hard fall is a somersault, the floor the landing, the water on the way down the
/// swim's entry.
#[doc(alias = "func_808009F8_bsmum")]
pub fn jump_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).flags.get(HOLD_FLAG) != 0 {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_mumbo_stick_speed(world, player);
    }
    let velocity = world.player(player).physics.velocity();
    if (world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0)
        || !world.jump_ability_learned()
    {
        world.reset_gravity(player);
    }
    match MumboJumpPhase(world.player(player).scratch.words[0]) {
        MumboJumpPhase::LANDING | MumboJumpPhase::TOUCHDOWN => {}
        MumboJumpPhase::RISING => {
            if world.player(player).animation.controller().is_stopped() {
                set_jump_phase(world, player, MumboJumpPhase::PEAK);
            }
            if world.about_to_land(player, TOUCHDOWN_HEIGHT) {
                set_jump_phase(world, player, MumboJumpPhase::TOUCHDOWN);
            }
        }
        MumboJumpPhase::PEAK => {
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::MUMBO_FALL;
            }
            if world.about_to_land(player, LANDING_HEIGHT) {
                set_jump_phase(world, player, MumboJumpPhase::LANDING);
            }
        }
        _ => {}
    }
    if will_take_fall_damage(world, player) {
        next = PlayerStateId::MUMBO_SOMERSAULT;
    }
    if world.player(player).is_stable() {
        world.refresh_footsteps(player);
        next = PlayerStateId::MUMBO_LAND;
    }
    if velocity.y < 0.0 && world.player(player).in_water() != 0 {
        next = PlayerStateId::MUMBO_SWIM_ENTRY;
    }
    world.set_state(player, next);
}

/// The jump's row of the state table (`bsmum_entrypoint_6`).
#[doc(alias = "bsmum_entrypoint_6")]
#[doc(alias = "_bsmum_entrypoint_6")]
pub fn jump_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, jump_exit, jump_enter, jump_update, mumbo_interrupt)
}
