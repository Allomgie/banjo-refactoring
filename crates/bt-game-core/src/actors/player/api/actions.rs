//! The by-slot interface: the actions (lock, freeze, push, hurt, give).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_by_slot.md` fills it in
//! its own steps. Wave 4c's step K1a ports [`take_talk_button`] (`func_800F5FA8`),
//! [`input_frozen`] (`func_800F8004`) and [`input_fully_locked`] (`func_800F8088`).
//!
//! Wave 4c's rest adds the other actions (`func_800F48BC` ... `func_800F8444`):
//! the push-outs of the player's collision (through [`BySlotServices`], whose leaf the push family
//! owns), the locks of the buttons, the hand-over of an item and the learning of an ability (the
//! main player's wrappers call [`offers_item_of`] and [`learn_ability`] themselves: PL-25), the
//! transformation, the spline camera, the freeze of the input, the egg block, the duo's
//! rejoining and the ideal rotation.

use super::services::BySlotServices;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::EngineWorld;
use crate::actors::player::AbilityId;
use crate::actors::player::DuoState;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::abilities::egg_selection::EggOptions;
use bt_core::math::vec3;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

/// The lock the talk button gets: until the next update releases it (`ButtonLock::ForFrame`).
const FOR_FRAME: i32 = 2;

/// Locks the player's talk button (the B button) for a frame (a lock that holds stays). The
/// original returns 1 and no caller reads it.
#[doc(alias = "func_800F5FA8")]
pub fn take_talk_button<W: PlayersState>(world: &mut W, player: PlayerSlot) -> bool {
    world
        .player_mut(player)
        .buttons
        .set_lock(ControllerButton::B, FOR_FRAME);
    true
}

/// Whether the player's input is frozen: some button is locked or the clockwork Kazooie holds
/// the buttons, and the stick is frozen or the clockwork Kazooie holds it.
#[doc(alias = "func_800F8004")]
pub fn input_frozen<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let player = world.player(player);
    let buttons = player.buttons.all_locked() || player.buttons.clockwork_hold() != 0;
    let stick = player.stick.is_frozen() || player.stick.clockwork_hold() != 0;
    buttons && stick
}

/// Whether every button of the player is locked and its stick is frozen.
#[doc(alias = "func_800F8088")]
pub fn input_fully_locked<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let player = world.player(player);
    player.buttons.all_locked() && player.stick.is_frozen()
}

/// Moves the player by the velocity over the frame: its next position plus the velocity scaled by
/// the frame's time, set as the pending displacement.
#[doc(alias = "func_800F48BC")]
pub fn advance_by_velocity<W: PlayersState + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
    velocity: &Vec3,
) {
    let mut target = world.player(player).next_position();
    let delta = world.frame_time().delta();
    let mut step = Vec3::ZERO;
    vec3::scale_into(&mut step, velocity, delta);
    vec3::add_assign(&mut target, &step);
    world.player_mut(player).move_to(&target);
}

/// The speed the pushes out of a shape move the player at: its size factor times 1000.
fn push_speed<W: BySlotServices>(world: &mut W, player: PlayerSlot) -> f32 {
    world.size_factor(player) * 1000.0
}

/// Pushes the player out of the box between `min` and `max`; whether it pushed.
#[doc(alias = "func_800F4D18")]
pub fn push_out_of_box<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    min: &Vec3,
    max: &Vec3,
) -> bool {
    let speed = push_speed(world, player);
    world.push_out_of_box_at(player, min, max, speed)
}

/// Pushes the player out of the box about `centre` with the half sizes; whether it pushed.
#[doc(alias = "func_800F4D74")]
pub fn push_out_of_centred_box<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    half_x: f32,
    half_y: f32,
    half_z: f32,
) -> bool {
    let mut min = Vec3::ZERO;
    let mut max = Vec3::ZERO;
    vec3::set(
        &mut min,
        centre.x - half_x,
        centre.y - half_y,
        centre.z - half_z,
    );
    vec3::set(
        &mut max,
        centre.x + half_x,
        centre.y + half_y,
        centre.z + half_z,
    );
    let speed = push_speed(world, player);
    world.push_out_of_box_at(player, &min, &max, speed)
}

/// Pushes the player out of the box at `position`, turned by `rotation`; whether it pushed.
#[doc(alias = "func_800F4E5C")]
pub fn push_out_of_turned_box<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    rotation: &Vec3,
    min: &Vec3,
    max: &Vec3,
) -> bool {
    let speed = push_speed(world, player);
    world.push_out_of_turned_box_at(player, position, rotation, min, max, speed)
}

/// Pushes the player out of a cylinder: the centre, the top and the bottom above it, the radius; whether it pushed.
#[doc(alias = "func_800F4EC8")]
pub fn push_out_of_cylinder<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
) -> bool {
    let speed = push_speed(world, player);
    world.push_out_of_cylinder_at(player, centre, top, bottom, radius, speed)
}

/// Pushes the player out of a sphere about the centre raised by `height`; whether it pushed.
#[doc(alias = "func_800F4F34")]
pub fn push_out_of_sphere<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    height: f32,
    radius: f32,
) -> bool {
    let speed = push_speed(world, player);
    world.push_out_of_sphere_at(player, centre, height, radius, speed)
}

/// Releases the player's talk button (the B button). The original returns 1 and no caller reads it.
#[doc(alias = "func_800F5FE0")]
pub fn cancel_talk<W: PlayersState>(world: &mut W, player: PlayerSlot) -> bool {
    world
        .player_mut(player)
        .buttons
        .set_lock(ControllerButton::B, 0);
    true
}

/// Locks the player's jump button (A) for a frame.
#[doc(alias = "func_800F6018")]
pub fn lock_jump_button<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .buttons
        .set_lock(ControllerButton::A, FOR_FRAME);
}

/// Whether the clockwork Kazooie fits at the position (4d's overlay function; the original has no
/// arguments, the position stays in the register).
#[doc(alias = "func_800F6DE0")]
pub fn clockwork_fits_at<W: BySlotServices>(world: &mut W, position: &Vec3) -> bool {
    world.clockwork_fits(position)
}

/// Whether the player is within `radius` of the position (a negative radius: anywhere) and takes
/// the item from the receiver.
#[doc(alias = "func_800F7200")]
pub fn offers_item_of<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    radius: f32,
    item: i32,
    receiver: MarkerId,
) -> bool {
    if radius < 0.0 || world.player(player).within(position, radius) {
        return world.hand_item(player, item, receiver);
    }
    false
}

/// [`offers_item_of`] where the player's height is within `tolerance` of the position's.
#[doc(alias = "func_800F7270")]
pub fn offers_item_at_height<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    radius: f32,
    tolerance: f32,
    item: i32,
    receiver: MarkerId,
) -> bool {
    if world.player(player).at_height_of(position, tolerance) {
        return offers_item_of(world, player, position, radius, item, receiver);
    }
    false
}

/// Marks the ability learned and announces it.
#[doc(alias = "func_800F739C")]
pub fn learn_ability<W: BySlotServices>(world: &mut W, ability: AbilityId) {
    world.learn_ability_announced(ability, 1);
}

/// Gives the player the transformation and loads its model.
#[doc(alias = "func_800F7E64")]
pub fn become_transformation<W: BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
    transformation: TransformationId,
) {
    world.set_transformation_of(player, transformation);
    world.reload_model_of(player);
}

/// Puts the player's camera into the spline mode when `enter` is not 0.
#[doc(alias = "func_800F7E9C")]
pub fn enter_spline_camera<W: BySlotServices>(world: &mut W, player: PlayerSlot, enter: i32) {
    if enter != 0 {
        world.enter_spline_mode_of(player);
    }
}

/// Freezes (or releases) the player's input: every button's lock, then the stick.
#[doc(alias = "func_800F7F98")]
pub fn set_input_frozen_of<W: PlayersState>(world: &mut W, player: PlayerSlot, frozen: bool) {
    let block = world.player_mut(player);
    let value = i32::from(frozen);
    block.buttons.lock_all(value);
    block.stick.set_frozen(value);
}

/// Sets the egg selection's option 1 unless `allowed` is not 0.
#[doc(alias = "func_800F80E4")]
pub fn set_egg_block<W: PlayersState>(world: &mut W, player: PlayerSlot, allowed: i32) {
    world
        .player_mut(player)
        .egg_selection
        .set_option(EggOptions(1), allowed == 0);
}

/// Lets the duo rejoin: sets its state to 3.
#[doc(alias = "func_800F8358")]
pub fn let_duo_rejoin<W: BySlotServices>(world: &mut W, player: PlayerSlot) {
    world.set_duo_state_of(player, DuoState(3));
}

/// Sets the player's ideal pitch, yaw and roll.
#[doc(alias = "func_800F8444")]
pub fn set_ideal_rotation<W: PlayersState>(world: &mut W, player: PlayerSlot, rotation: &Vec3) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(rotation.x);
    block.yaw.set_ideal(rotation.y);
    block.roll.set_ideal(rotation.z);
}
