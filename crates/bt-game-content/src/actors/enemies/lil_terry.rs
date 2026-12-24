//! Lil Terry, a small flyer of Terrydactyland (`ch/lilterry.c`, overlay `chlilterry`, 2 functions):
//! the [flyer] with a smaller collision.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlilterry_entrypoint_0` | [`info`] |
//! | `func_8080000C_chlilterry` | [`first_update`] |
//!
//! The descriptor's standard slots (the path follower, the spawn) are not named here.

use super::ai::flyer::{self, Flyer, FlyerWorld};
use crate::handlers::FLYER_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;

/// The overlay `chlilterry`'s place in the overlay table.
pub const OVERLAY: u16 = 272;
/// Lil Terry's descriptor (`D_808000C8_chlilterry`).
pub const LIL_TERRY_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_00C8);
/// Lil Terry's actor id.
pub const LIL_TERRY: ActorId = ActorId(0x39A);

/// The scale of Lil Terry's collision.
const COLLISION_SCALE: f32 = 0.5;

/// The kind of the module.
pub fn lil_terry_kinds<W: FlyerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: LIL_TERRY_DATA,
        info: info::<W>,
    };
    vec![(LIL_TERRY, entry)]
}

/// Lil Terry's descriptor: the flyer's hooks, and the first update of its own.
#[doc(alias = "chlilterry_entrypoint_0")]
pub fn info<W: FlyerWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        ..flyer::member_info::<W, Flyer>(FLYER_HIT)
    }
}

/// The first update: starts the flyer and sets the scale of the collision.
#[doc(alias = "func_8080000C_chlilterry")]
pub fn first_update<W: FlyerWorld>(world: &mut W, actor: ActorIndex) {
    flyer::start::<W, Flyer>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
}
