//! The composite queries of the interface (plan `4c/g1/api_by_slot.md` C4, C7, C10).
//!
//! Declared by wave 4c's step K0-D as an empty file. Wave 4c's step K0-E ports
//! [`extent_bounds_of`] (`func_800F5950`), which K0-a deferred for want of a constructible
//! roster. Wave 4c's step K1a adds the by-slot items that test a player's blocks:
//! [`transformation_mask_of`] (`func_800F543C`), [`is_present`] (`func_800F6438`), [`is_drawn`]
//! (`func_800F6640`) and [`clear_model_word_84`] (`func_800F7364`); the other queries are later
//! steps'. Wave 4c's step K1b adds [`has_transformation_in`] (`func_800F64A4`).
//!
//! Wave 4c's rest adds the other queries of C7 and C10 (`func_800F5268`, `549C`, `5704`, `5754`,
//! `57C0`, `581C`, `5A58`, `5AD0`, `5B64`, `5BF0`, `5C44`, `5DC8`, `5E7C`, `6634`).
//!
//! Equivalence decisions (R-facade, plan C7, C10): the original looks the player up in
//! `D_80135490` by its slot; here the item takes the roster's world and the slot. The two
//! originals that test the slot's pointer (`func_800F6438`, `func_800F7364`) use
//! [`crate::actors::player::Players::get`] and keep the test; the others panic on an empty slot,
//! where the original reads through NULL. [`is_present`] hands out the word the original returns
//! (the plan's `bool` would lose the raw values of `active` \[O1\]).

use super::services::BySlotServices;
use crate::actors::player::ControlMask;
use crate::actors::player::FirstPersonMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::TransformationMask;
use crate::actors::player::lifecycle::LifecycleWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3;
use bt_core::math::vec3::Vec3;

/// The mask bit of the player's transformation: 1 shifted left by the id minus one, the shift
/// count taken modulo 32 (id 0 gives bit 31).
#[doc(alias = "func_800F543C")]
pub fn transformation_mask_of<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
) -> TransformationMask {
    world.player(player).common.transformation().mask()
}

/// Whether the player's transformation is one of the mask's: the mask of
/// [`transformation_mask_of`] ANDed with `transformations` is not zero.
#[doc(alias = "func_800F64A4")]
pub fn has_transformation_in<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    transformations: TransformationMask,
) -> bool {
    transformation_mask_of(world, player).0 & transformations.0 != 0
}

/// The word that says whether the slot holds a player in play: the player's `active` word as it is,
/// 0 for an empty slot.
#[doc(alias = "func_800F6438")]
pub fn is_present<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    world
        .players()
        .get(player)
        .map_or(0, |player| player.active())
}

/// Whether the player's model is shown and the control mask lets it be drawn.
#[doc(alias = "func_800F6640")]
pub fn is_drawn<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let player = world.player(player);
    player.model.shown() != 0 && player.control_mask.allows(ControlMask::DRAWN)
}

/// Forgets the player's shadow marker (the word +0x84 of its model block); nothing for an empty
/// slot.
#[doc(alias = "func_800F7364")]
pub fn clear_model_word_84<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    if let Some(player) = world.players_mut().get_mut(player) {
        player.model.forget_shadow();
    }
}

/// The vertical extent of a player and its radius: top, bottom, radius (O6: returned). The
/// cylinder comes from [`LifecycleWorld::extent`]: its centre is the middle, its height the span.
#[doc(alias = "func_800F5950")]
pub fn extent_bounds_of<W: LifecycleWorld>(world: &mut W, player: PlayerSlot) -> (f32, f32, f32) {
    let extent = world.extent(player);
    let half = extent.height * 0.5;
    (
        half + extent.centre_y,
        extent.centre_y - half,
        extent.radius,
    )
}

/// How the player's first-person view is set: 0 unless the control's mode is 3 (active), then 2.
/// The original tests the *address* of `_bafpctrl_entrypoint_5` (a function), never its answer,
/// so the test is always true and the result is never 1.
#[doc(alias = "func_800F5268")]
pub fn first_person_view<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    if world.player(player).first_person.mode() != FirstPersonMode(3) {
        return 0;
    }
    2
}

/// The value of one of the player's state timers; 0.0 for an empty slot.
#[doc(alias = "func_800F549C")]
pub fn state_timer_of<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    timer: PlayerStateTimerId,
) -> f32 {
    world
        .players()
        .get(player)
        .map_or(0.0, |player| player.state_timers.get(timer))
}

/// The actor id (12 bits) of the actor the player holds; 0 where it holds nothing.
#[doc(alias = "func_800F5704")]
pub fn held_item_id_of<W: PlayersState + BySlotServices>(world: &mut W, player: PlayerSlot) -> i32 {
    match world.player(player).carry.held() {
        Some(marker) => i32::from(world.actor_ids_of_marker(marker).actor_id().0),
        None => 0,
    }
}

/// The kind of the marker the player holds; 0 where it holds nothing.
#[doc(alias = "func_800F5754")]
pub fn held_kind<W: PlayersState + BySlotServices>(world: &mut W, player: PlayerSlot) -> u32 {
    match world.player(player).carry.held() {
        Some(marker) => world.marker_packed(marker).kind(),
        None => 0,
    }
}

/// The number of hit spheres of the player (the original fetches the list and drops it).
#[doc(alias = "func_800F57C0")]
pub fn hit_sphere_count<W: PlayersState>(world: &mut W, player: PlayerSlot) -> i32 {
    world.player_mut(player).hit_sphere_list().0
}

/// The surface flags of the player's contact: 0 where it touches nothing.
#[doc(alias = "func_800F581C")]
pub fn floor_contact<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    let collision = &world.player(player).collision;
    if collision.contact() != 0 {
        collision.contact_flags().0 as i32
    } else {
        0
    }
}

/// The player's position as whole numbers. A conversion that cannot be made stops the game: the
/// stores before it were made (the x, then the y).
#[doc(alias = "func_800F5A58")]
pub fn whole_position_of<W: PlayersState>(world: &W, player: PlayerSlot, out: &mut [i32; 3]) {
    let position = world.player(player).position();
    out[0] = truncate_to_i32(position.x);
    out[1] = truncate_to_i32(position.y);
    out[2] = truncate_to_i32(position.z);
}

/// 4.0, whatever the player. No caller in the game.
#[doc(alias = "func_800F5AD0")]
pub fn sphere_reach_factor<W: PlayersState>(_world: &W, _player: PlayerSlot) -> f32 {
    4.0
}

/// Always false. No caller in the game.
#[doc(alias = "func_800F6634")]
pub fn false_query<W: PlayersState>(_world: &W, _player: PlayerSlot) -> bool {
    false
}

/// The point the player's collision is probed at: the player's position raised by the first of
/// its collision's two extents; returns the second extent.
#[doc(alias = "func_800F5B64")]
pub fn collision_point<W: PlayersState>(world: &W, player: PlayerSlot, point: &mut Vec3) -> f32 {
    let block = world.player(player);
    let (lift, reach) = block.collision.size();
    *point = block.position.get();
    point.y += lift;
    reach
}

/// Sets the point to the centre of the player's model bounds plus the player's position; returns the
/// bounds' radius. The original passes the model's getter the point it was handed, so the point
/// is overwritten, then moved.
#[doc(alias = "func_800F5BF0")]
pub fn add_aim_offset<W: PlayersState>(world: &W, player: PlayerSlot, point: &mut Vec3) -> f32 {
    let block = world.player(player);
    let (centre, reach) = block.model.aim_offset();
    *point = centre;
    vec3::add_assign(point, &block.position.get());
    reach
}

/// The snowball's size: 0.0 unless the player is a snowball.
#[doc(alias = "func_800F5C44")]
pub fn snowball_size_of<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
) -> f32 {
    if world.player(player).common.transformation() != TransformationId::SNOWBALL {
        return 0.0;
    }
    world.snowball_scale_of(player)
}

/// The ideal pitch, yaw and roll of the player.
#[doc(alias = "func_800F5DC8")]
pub fn ideal_rotation_of<W: PlayersState>(world: &W, player: PlayerSlot) -> Vec3 {
    let block = world.player(player);
    Vec3::new(block.pitch.ideal(), block.yaw.ideal(), block.roll.ideal())
}

/// The height of the water surface where the player found water, else the player's own height.
#[doc(alias = "func_800F5E7C")]
pub fn surface_height_of<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    let block = world.player(player);
    if block.collision.water_found() {
        block.collision.water_height()
    } else {
        block.position.y()
    }
}
