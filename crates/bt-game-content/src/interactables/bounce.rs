//! The bounce kinds of Cloud Cuckooland (TU `ch/fantasy/bounce.c`, overlay `chfantasybounce`,
//! 3 functions): two descriptors, of which one places its actor at a fixed point.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chfantasybounce` | [`first_update`] |
//! | `chfantasybounce_entrypoint_0` | [`placed_info`], [`placed_entry`] |
//! | `chfantasybounce_entrypoint_1` | [`free_info`], [`free_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The first update has no `return`** in the C; its value is unused.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::world::ActorWorld;

/// The actor id of the bounce that is placed at a fixed point.
pub const BOUNCE_PLACED: ActorId = ActorId(0x4C6);
/// The actor id of the bounce that stays where the map put it.
pub const BOUNCE_FREE: ActorId = ActorId(0x4C7);
/// The overlay `chfantasybounce`'s place in the overlay table and where the descriptors lie in it
/// (`D_80800060_chfantasybounce`, `D_808000A8_chfantasybounce`).
const OVERLAY: u16 = 210;
const PLACED_DESCRIPTOR: u32 = 0x8080_0060;
const FREE_DESCRIPTOR: u32 = 0x8080_00A8;

/// The fixed point, as the original's three float words.
const PLACE: Vec3 = Vec3 {
    x: f32::from_bits(0xC62C_8A36),
    y: f32::from_bits(0x4604_CA00),
    z: f32::from_bits(0xC614_9236),
};

/// The placed bounce's entry for the registry.
pub fn placed_entry<W: ActorWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, PLACED_DESCRIPTOR),
        info: placed_info::<W>,
    }
}

/// The free bounce's entry for the registry.
pub fn free_entry<W: ActorWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, FREE_DESCRIPTOR),
        info: free_info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn bounce_kinds<W: ActorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (BOUNCE_PLACED, placed_entry::<W>()),
        (BOUNCE_FREE, free_entry::<W>()),
    ]
}

/// The placed bounce's descriptor: its first update puts the actor at the fixed point.
#[doc(alias = "chfantasybounce_entrypoint_0")]
pub fn placed_info<W: ActorWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The free bounce's descriptor: no hooks of its own.
#[doc(alias = "chfantasybounce_entrypoint_1")]
pub fn free_info<W: ActorWorld>() -> ActorInfo<W> {
    ActorInfo::default()
}

/// The first update: the actor's position is the fixed point.
#[doc(alias = "func_80800000_chfantasybounce")]
pub fn first_update<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).position = PLACE;
}
