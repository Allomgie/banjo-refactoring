//! The hurt state (`bsbswim_entrypoint_4`): the knockback of a hit under water.

use super::*;
use bt_core::math::angle::yaw_towards_point;

const HURT_ANIMATION: i32 = 0x14;

/// The hurt's enter hook (`func_80800B10_bsbswim`): the reaction picked by the hit's kind, the
/// animation, the step sounds, the knock away from the hit's origin, the modes, the marker's
/// collision and the eyes off, the session.
#[doc(alias = "func_80800B10_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let kind = world.player(player).interrupt.word(0);
    world.select_hit_reaction(player, kind);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, HURT_ANIMATION, 1.4);
    world.play_step_cycle(player, 1.0);
    let this = world.player(player);
    let from = this.position.get();
    let origin = this.common.hit_origin();
    let yaw = yaw_towards_point(&origin, &from).unwrap_or(0.0);
    let this = world.player_mut(player);
    this.yaw.set_ideal(yaw);
    this.yaw.apply_ideal();
    let speed = world.hit_reaction_speed(player);
    let this = world.player_mut(player);
    this.physics.set_target_speed(speed);
    this.physics.set_target_yaw(yaw);
    let target = this.physics.target_speed();
    this.physics.set_horizontal_velocity(yaw, target);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    world.disable_marker_collision(player);
    world.close_eyes(player);
    enter_dive_session(world, player);
}

/// The hurt's update hook (`func_80800C0C_bsbswim`): the bubbles, the eyes open at a point, the
/// idle when the animation has stopped.
#[doc(alias = "func_80800C0C_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    spawn_bubbles_above(world, player, 25.0, &BubbleBox::RISING);
    if world.player(player).animation.is_at(0.3) {
        world.open_eyes(player);
    }
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::DIVE_IDLE;
    }
    world.set_state(player, next);
}

/// The hurt's exit hook (`func_80800CE4_bsbswim`): the brief invulnerability, the marker's
/// collision and the eyes back, the session's end.
#[doc(alias = "func_80800CE4_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.make_invulnerable_briefly(player);
    world.enable_marker_collision(player);
    world.open_eyes(player);
    leave_dive_session(world, player);
}

/// The hurt's table (`D_80801EA0_bsbswim`, `bsbswim_entrypoint_4`).
#[doc(alias = "bsbswim_entrypoint_4")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_later_hook::<W>,
    )
}
