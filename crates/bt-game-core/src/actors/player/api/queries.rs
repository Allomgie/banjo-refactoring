//! The composite queries of the interface (plan `4c/g1/api_by_slot.md` C4, C7, C10).
//!
//! Declared by wave 4c's step K0-D as an empty file. Wave 4c's step K0-E ports
//! [`extent_bounds_of`] (`func_800F5950`), which K0-a deferred for want of a constructible
//! roster. Wave 4c's step K1a adds the by-slot items that test a player's blocks:
//! [`transformation_mask_of`] (`func_800F543C`), [`is_present`] (`func_800F6438`), [`is_drawn`]
//! (`func_800F6640`) and [`clear_model_word_84`] (`func_800F7364`); the other queries are later
//! steps'. Wave 4c's step K1b adds [`has_transformation_in`] (`func_800F64A4`).
//!
//! Equivalence decisions (R-facade, plan C7, C10): the original looks the player up in
//! `D_80135490` by its slot; here the item takes the roster's world and the slot. The two
//! originals that test the slot's pointer (`func_800F6438`, `func_800F7364`) use
//! [`crate::actors::player::Players::get`] and keep the test; the others panic on an empty slot,
//! where the original reads through NULL. [`is_present`] hands out the word the original returns
//! (the plan's `bool` would lose the raw values of `active` \[O1\]).

use crate::actors::player::ControlMask;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationMask;
use crate::actors::player::lifecycle::LifecycleWorld;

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
