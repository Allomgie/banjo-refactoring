//! `actors::player::states::kazooie::claw_clamber_boots` (TU `bs/kaz/shoessuckspline.c`): Kazooie
//! alone in the claw clamber boots on a wall path: the interrupt hook that attaches them
//! ([`claw_clamber_interrupt`]), the walk along the wall (state 0x188) and standing on it (0x187).
//!
//! Equivalence decisions:
//! - The two exits (`_1`, `_7`) are equal: one function carrying both names ([`kazooie_clamber_exit`]).
//! - Entering and leaving the wall walk ([`enter_wall_walk_state`], [`leave_wall_walk_state`]) act
//!   only when the state the player comes from or goes to has no wall-walk trait (0x800).
//! - Flag 0x3D ([`CLAMBER_ATTACHED`]) says the boots are attached.
//! - The state tables (`D_80800470_bskazshoessuckspline`, `D_80800480_bskazshoessuckspline`) are
//!   the getters [`kazooie_clamber_walk_hook`] and [`kazooie_clamber_idle_hook`]; both name the
//!   interrupt hook [`claw_clamber_interrupt`], which U1's walk, run, jump and fall name too.

use super::die::KazooieMovesBounds;
use super::walk::{apply_kazooie_walk_speed, run_effects, start_run_animation};
use super::{
    enter_kazooie_state, hook_of, ids, kazooie_interrupt, kazooie_jump_state, leave_kazooie_state,
    pressed,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::vitals::fall_damage::reset_fall_height;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, ShoesMode, StateHook, StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;

/// The state of the walk on the wall (0x188).
pub const KAZOOIE_CLAMBER_WALK: PlayerStateId = PlayerStateId(0x188);
/// The state of standing on the wall (0x187).
pub const KAZOOIE_CLAMBER_IDLE: PlayerStateId = PlayerStateId(0x187);
/// Flag 0x3D: the claw clamber boots are attached to a wall path.
pub const CLAMBER_ATTACHED: PlayerFlagId = PlayerFlagId(0x3D);

/// The interrupt that offers a wall path.
const WALL_PATH_INTERRUPT: InterruptId = InterruptId(0x58);
/// The camera type of the wall walk.
const WALL_CAMERA: u8 = 0x19;
/// The standing animation on the wall (`ASSET_A4`).
const IDLE_ANIMATION: i32 = 0xA4;

/// The interrupt hook of the clamber states and of U1's walk, run, jump and fall
/// (`bskazshoessuckspline_entrypoint_0`, F20; C13): in the claw clamber boots, interrupt 0x58 with
/// the boots not yet attached tries to attach them and starts the walk on the wall (answer 2);
/// anything else is the default answer.
#[doc(alias = "bskazshoessuckspline_entrypoint_0")]
pub fn claw_clamber_interrupt<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    if this.shoes.mode() == ShoesMode::CLAW_CLAMBER_BOOTS
        && this.state.interrupt() == WALL_PATH_INTERRUPT
    {
        if this.flags.is_clear(CLAMBER_ATTACHED) {
            let from = this.interrupt.position();
            if world.attach_to_clamber(player, &from) {
                let this = world.player_mut(player);
                this.flags.set(CLAMBER_ATTACHED);
                world.set_state(player, KAZOOIE_CLAMBER_WALK);
                world.player_mut(player).state.set_reply(InterruptReply(2));
            }
        }
    } else {
        kazooie_interrupt(world, player);
    }
}

/// Into the wall walk from a state without the wall-walk trait (`func_808000A4_bskazshoessuckspline`,
/// F21; C14): the walk starts, the shadow goes off, the light takes mode 3, the camera is forced.
#[doc(alias = "func_808000A4_bskazshoessuckspline")]
pub fn enter_wall_walk_state<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).state.previous;
    if !world.state_has(player, previous, StateTraits::WALL_WALK) {
        world.enter_wall_walk(player);
        let this = world.player_mut(player);
        this.model.set_shadow_enabled(0);
        this.floor_tint.set_mode(3);
        world.force_camera(player, WALL_CAMERA);
    }
}

/// Out of the wall walk to a state without the wall-walk trait
/// (`func_80800110_bskazshoessuckspline`, F21; C14): the walk ends, the flag is cleared, the shadow
/// comes back, the light returns to its old mode, the forced camera is cleared.
#[doc(alias = "func_80800110_bskazshoessuckspline")]
pub fn leave_wall_walk_state<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.player(player).state.next;
    if !world.state_has(player, next, StateTraits::WALL_WALK) {
        world.leave_wall_walk(player);
        let this = world.player_mut(player);
        this.flags.clear(CLAMBER_ATTACHED);
        this.model.set_shadow_enabled(1);
        this.floor_tint.set_mode(-1);
        world.clear_forced_camera(player);
    }
}

/// The exit hook of the walk and of standing (`bskazshoessuckspline_entrypoint_1`, `_7`, F22; C15).
#[doc(alias = "bskazshoessuckspline_entrypoint_1")]
#[doc(alias = "bskazshoessuckspline_entrypoint_7")]
pub fn kazooie_clamber_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    leave_wall_walk_state(world, player);
    leave_kazooie_state(world, player);
}

/// The walk's enter hook (`bskazshoessuckspline_entrypoint_2`, F23; C15): the wall walk, the run's
/// animation of the claw clamber boots, the modes.
#[doc(alias = "bskazshoessuckspline_entrypoint_2")]
pub fn kazooie_clamber_walk_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    enter_wall_walk_state(world, player);
    start_run_animation(world, player, ShoesMode::CLAW_CLAMBER_BOOTS);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(9),
        PlayerPhysicsMode(0x12),
    );
}

/// The walk's update hook (`bskazshoessuckspline_entrypoint_3`, F23; C15): the walk along the wall
/// and its ways out: standing, the jump, the fall, the run, or the drone's jump to the exit point.
#[doc(alias = "bskazshoessuckspline_entrypoint_3")]
pub fn kazooie_clamber_walk_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    reset_fall_height(world, player);
    run_effects(world, player);
    apply_kazooie_walk_speed(world, player);
    world.update_wall_walk(player);
    let this = world.player(player);
    if this.stick.zone() == StickZone::Dead && this.physics.slower_than(1.0) {
        next = KAZOOIE_CLAMBER_IDLE;
    }
    if pressed(world, player, ControllerButton::A) {
        next = kazooie_jump_state(world, player);
    }
    if world.near_path_start(player, 100.0)
        || world.player(player).shoes.mode() != ShoesMode::CLAW_CLAMBER_BOOTS
    {
        next = ids::KAZOOIE_FALL;
    }
    let spline = world.player(player).physics.spline;
    if spline.side_flag() {
        next = ids::KAZOOIE_RUN;
    }
    if spline.at_end() {
        if world.player(player).shoes.clamber_kind() == 2 {
            let point = world.clamber_exit_point(player);
            next = world.drone_state(player, DroneRequest::JumpTo(&point));
        } else {
            next = ids::KAZOOIE_RUN;
        }
    }
    world.set_state(player, next);
}

/// The walk's state table (`D_80800470_bskazshoessuckspline`, `bskazshoessuckspline_entrypoint_4`).
#[doc(alias = "bskazshoessuckspline_entrypoint_4")]
#[must_use]
pub fn kazooie_clamber_walk_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_clamber_exit::<W>,
        kazooie_clamber_walk_enter::<W>,
        kazooie_clamber_walk_update::<W>,
        claw_clamber_interrupt::<W>,
    )
}

/// Standing's enter hook (`bskazshoessuckspline_entrypoint_5`, F24; C15): the wall walk, the idle
/// loop, the modes, the speed 0.
#[doc(alias = "bskazshoessuckspline_entrypoint_5")]
pub fn kazooie_clamber_idle_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    enter_wall_walk_state(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION, 6.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(9),
        PlayerPhysicsMode(0x12),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// Standing's update hook (`bskazshoessuckspline_entrypoint_6`, F24; C15): attached in the boots,
/// the wall walk goes on and a stick zone above 0 walks; else the fall or the idle.
#[doc(alias = "bskazshoessuckspline_entrypoint_6")]
pub fn kazooie_clamber_idle_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player(player);
    if this.flags.get(CLAMBER_ATTACHED) != 0 && this.shoes.mode() == ShoesMode::CLAW_CLAMBER_BOOTS {
        world.update_wall_walk(player);
        if world.player(player).stick.zone() != StickZone::Dead {
            next = KAZOOIE_CLAMBER_WALK;
        }
    } else if world.is_falling_far(player) {
        next = ids::KAZOOIE_FALL;
    } else {
        next = ids::KAZOOIE_IDLE;
    }
    world.set_state(player, next);
}

/// Standing's state table (`D_80800480_bskazshoessuckspline`, `bskazshoessuckspline_entrypoint_8`).
#[doc(alias = "bskazshoessuckspline_entrypoint_8")]
#[must_use]
pub fn kazooie_clamber_idle_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_clamber_exit::<W>,
        kazooie_clamber_idle_enter::<W>,
        kazooie_clamber_idle_update::<W>,
        claw_clamber_interrupt::<W>,
    )
}
