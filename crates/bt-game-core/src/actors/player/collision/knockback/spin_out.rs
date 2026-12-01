//! The spin-out (`SpinOut`, `overlays/ba/spin.c`): the player turns away from the attacker and the
//! model spins a number of turns over a fixed time. `baspin_entrypoint_0` (the size) is dropped
//! (D-20).

use super::KnockbackWorld;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_degrees;

/// The step timer the spin counts down on.
const SPIN_TIMER: StepTimerId = StepTimerId(11);
/// The time the spin takes.
const SPIN_TIME: f32 = 1.5;
/// The first-person control's mode in which the camera follows (`_bafpctrl_entrypoint_4` is 3).
const FIRST_PERSON_ACTIVE: i32 = 3;

/// T3. +0x118.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpinOut {
    pub turns: u8,
    pub first_person: u8,
    pub start_yaw: f32,
}

/// Whether the camera of the first person is to be told: the spin was started in first person and
/// the control is active.
fn first_person_camera<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> bool {
    world.player(player).spin_out.first_person == 1
        && world.first_person_mode(player) == FIRST_PERSON_ACTIVE
}

/// Ends the spin-out (`baspin_entrypoint_1`): the camera of the first person is told, the player is
/// invulnerable for a moment, collides again, opens the eyes and faces the way the model is drawn.
#[doc(alias = "baspin_entrypoint_1")]
#[doc(alias = "_baspin_entrypoint_1")]
pub fn end_spin_out<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) {
    if first_person_camera(world, player) {
        world.set_first_person_camera(player, 1);
    }
    world.make_invulnerable_briefly(player);
    world.enable_marker_collision(player);
    world.open_eyes(player);
    let drawn = world.drawn_yaw(player);
    let yaw = &mut world.player_mut(player).yaw;
    yaw.set_ideal(drawn);
    yaw.apply_ideal();
    world.set_model_facing(player, 1);
}

/// Starts the spin-out (`baspin_entrypoint_2`): plays `animation` over `duration`, turns the player
/// away from the attacker, lets the model draw at that yaw, pushes it away at the reaction's speed
/// and starts the spin's timer. `turns` and `first_person` are stored as their low bytes.
///
/// # Panics
///
/// "no hit reaction" when the interrupt's kind matches no entry and none matched before.
#[doc(alias = "baspin_entrypoint_2")]
#[doc(alias = "_baspin_entrypoint_2")]
pub fn start_spin_out<W: KnockbackWorld>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
    turns: i32,
    first_person: i32,
) {
    let block = world.player_mut(player);
    block.spin_out.first_person = first_person as u8;
    block.spin_out.turns = turns as u8;
    let kind = world.interrupt_word(player, 0);
    world.select_hit_reaction(player, kind);
    world.play_animation_once(player, animation, duration);
    if world.hit_kind(player) != 3 {
        world.play_step_sound(player, false);
    }
    let position = world.player_position(player);
    let origin = world.hit_origin(player);
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let block = world.player_mut(player);
    block.yaw.set_ideal(yaw);
    block.yaw.apply_ideal();
    block.roll.set_ideal(0.0);
    block.pitch.set_ideal(0.0);
    let start_yaw = block.yaw.get();
    block.spin_out.start_yaw = start_yaw;
    world.set_model_facing(player, 3);
    world.set_drawn_yaw(player, start_yaw);
    let speed = world.hit_reaction_horizontal_speed(player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(speed);
    physics.set_target_yaw(yaw);
    let target = physics.target_speed();
    physics.set_horizontal_velocity(yaw, target);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode::WALK_KEEP_TARGET,
    );
    world.disable_marker_collision(player);
    world.close_eyes(player);
    world
        .player_mut(player)
        .step_timers
        .set(SPIN_TIMER, SPIN_TIME);
    if first_person_camera(world, player) {
        world.set_first_person_camera(player, 0);
    }
}

/// One step of the spin-out (`baspin_entrypoint_3`): the model turns by the sine of the eased time
/// over the start yaw, the turns and a half turn (in the first person the player's yaw follows), the
/// eyes open halfway, and the answer is 2 when the timer is out and the animation has stopped, else 1.
#[doc(alias = "baspin_entrypoint_3")]
#[doc(alias = "_baspin_entrypoint_3")]
pub fn spin_out_step<W: KnockbackWorld>(world: &mut W, player: PlayerSlot) -> i32 {
    let spin = world.player(player).spin_out;
    let total = 360.0 * f32::from(spin.turns) + spin.start_yaw + 180.0;
    let time = world.player(player).step_timers.get(SPIN_TIMER);
    let eased = remap_clamped(time, 0.0, SPIN_TIME, 1.0, 0.0);
    let target = sin_degrees(eased * 90.0) * total;
    world.set_drawn_yaw(player, target);
    if spin.first_person == 1 && world.first_person_mode(player) == FIRST_PERSON_ACTIVE {
        let yaw = &mut world.player_mut(player).yaw;
        yaw.set_ideal(target);
        yaw.apply_ideal();
    }
    let delta = world.frame_delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(SPIN_TIMER, delta);
    if world.animation_passed(player, 0.5) {
        world.open_eyes(player);
    }
    if world.player(player).step_timers.get(SPIN_TIMER) == 0.0 && world.animation_stopped(player) {
        return 2;
    }
    1
}
