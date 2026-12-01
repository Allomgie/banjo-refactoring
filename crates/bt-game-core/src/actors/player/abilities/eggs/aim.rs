//! The egg aim (`EggAim`, `ba/egg/aim.c`): the cursor follows the stick with smoothing, the
//! camera turns at the screen's edges and B fires the selected egg.
//!
//! Equivalence decisions:
//! - [`ease`] re-reads the frame's steps in every test of its loop condition, as the assembly
//!   does (`multu` of the steps by 5, the low word compared as signed).
//! - `baeggaim_entrypoint_3` is written with a K&R call of `_bafpctrl_entrypoint_2` without its
//!   argument: the player is still in the register, so the port passes it.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::abilities::eggs::cursor::{EggCursorMode, set_egg_cursor_mode};
use crate::actors::player::abilities::eggs::firing::{enter_firing, leave_firing, update_firing};
use crate::actors::player::abilities::first_person::{FirstPersonBounds, FirstPersonServices};
use crate::actors::player::{EggKind, PlayerFlagId, PlayerSlot};
use bt_core::math::scalar::{clamp_symmetric, remap_clamped_mirrored};
use bt_input::mapping::ControllerButton;

/// U3 T2. +0x60: nothing reads it (O10).
#[derive(Default)]
pub struct EggAim;

/// The flag that freezes the look.
const FLAG_VIEW_FROZEN: PlayerFlagId = PlayerFlagId(0x2E);
/// The flag that fixes the zoom.
const FLAG_ZOOM_FIXED: PlayerFlagId = PlayerFlagId(0x3A);

/// Smooths a value towards its target, as often as the frame has steps times five
/// (`func_80800008_baeggaim`).
#[doc(alias = "func_80800008_baeggaim")]
pub fn ease<W: EngineWorld>(world: &W, value: f32, target: f32, speed: f32) -> f32 {
    let mut value = value;
    let mut step = 0_i32;
    while step < world.frame_time().vi_frames().wrapping_mul(5) as i32 {
        value += clamp_symmetric((target - value) * 0.04, speed);
        step += 1;
    }
    value
}

/// Moves the screen cursor towards the stick's position; where it is now
/// (`func_808000B4_baeggaim`).
#[doc(alias = "func_808000B4_baeggaim")]
pub fn steer_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> (f32, f32) {
    let block = world.player(player);
    let (x, y) = block.egg_cursor.position();
    let target_x = block.stick.x() * 114.0 + 114.0 + 38.0;
    let target_y = block.stick.y() * 85.5 + 85.5 + 28.5;
    let x = ease(world, x, target_x, 7.4);
    let y = ease(world, y, target_y, 5.5);
    world.player_mut(player).egg_cursor.set_position(x, y);
    (x, y)
}

/// The camera's turn rates from how far the cursor is inside the screen's edge zone
/// (`func_80800170_baeggaim`).
#[doc(alias = "func_80800170_baeggaim")]
#[must_use]
pub fn edge_turn(x: f32, y: f32, scale: f32) -> (f32, f32) {
    let mut edge_x = 0.0;
    let mut edge_y = 0.0;
    let mut distance = 78.0 - x;
    if distance > 0.0 {
        edge_x = distance;
    }
    distance = 226.0 - x;
    if distance < 0.0 {
        edge_x = distance;
    }
    distance = 61.0 - y;
    if distance > 0.0 {
        edge_y = distance;
    }
    distance = 167.0 - y;
    if distance < 0.0 {
        edge_y = distance;
    }
    (
        remap_clamped_mirrored(edge_x, 0.0, 40.0, 0.0, scale),
        remap_clamped_mirrored(edge_y, 0.0, 32.5, 0.0, scale),
    )
}

/// Turns the first-person camera when the cursor is in the edge zone
/// (`func_80800264_baeggaim`).
#[doc(alias = "func_80800264_baeggaim")]
pub fn turn_at_edges<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot, x: f32, y: f32) {
    let camera = FirstPersonServices::camera_of(world, player);
    let mut rotation = world.camera_angles_of(camera);
    let scale = world.player(player).first_person.look_scale() * 70.0;
    let turn = edge_turn(x, y, scale);
    let dt = world.frame_time().delta();
    rotation.y += turn.0 * dt;
    if world.player(player).flags.get(FLAG_ZOOM_FIXED) == 0 {
        rotation.x += turn.1 * dt;
        rotation.x = world.clamp_look_pitch(rotation.x);
    }
    rotation.z = 0.0;
    world.set_camera_angles_of(camera, &rotation);
}

/// Leaves the egg aim: the cursor closes, the firing is told (`baeggaim_entrypoint_1`).
#[doc(alias = "baeggaim_entrypoint_1")]
pub fn leave_egg_aim<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    set_egg_cursor_mode(world, player, EggCursorMode::Closing);
    leave_firing(world, player);
}

/// Enters the egg aim: the cursor opens, the firing is told (`baeggaim_entrypoint_2`).
#[doc(alias = "baeggaim_entrypoint_2")]
pub fn enter_egg_aim<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    set_egg_cursor_mode(world, player, EggCursorMode::Opening);
    enter_firing(world, player);
}

/// The frame's update of the egg aim (`baeggaim_entrypoint_3`).
#[doc(alias = "baeggaim_entrypoint_3")]
pub fn update_egg_aim<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).first_person.eggs_blocked() == 0 {
        world.show_egg_count(player);
    }
    let (x, y) = steer_cursor(world, player);
    if world.player(player).flags.get(FLAG_VIEW_FROZEN) == 0
        && world.player(player).first_person.follows_body() == 0
    {
        turn_at_edges(world, player, x, y);
    }
    let fire = if world.selected_egg(player) == EggKind::GOLDEN {
        world.held(player, ControllerButton::Z)
    } else {
        world.pressed(player, ControllerButton::Z)
    };
    if fire && world.player(player).first_person.eggs_blocked() == 0 && world.egg_can_fire(player) {
        world.player_mut(player).egg_fire.request();
    }
    update_firing(world, player);
}
