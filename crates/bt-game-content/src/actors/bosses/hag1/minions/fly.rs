//! The flying minions of Hag 1 (`ch/digger/fly.c`, overlay `chdiggerfly`, 3 functions): two kinds
//! with the same hooks, the [flyer] at three quarters of its
//! size.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerfly_entrypoint_0`, `chdiggerfly_entrypoint_1` | [`info`] |
//! | `func_80800018_chdiggerfly` | [`first_update`] |
//!
//! The descriptors' standard slots (the path follower, the spawn) are not named here.

use crate::actors::enemies::ai::flyer::{self, Flyer, FlyerWorld};
use crate::handlers::FLYER_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;

/// The overlay `chdiggerfly`'s place in the overlay table.
pub const OVERLAY: u16 = 221;
/// The two descriptors (`D_808000F8_chdiggerfly`, `D_80800140_chdiggerfly`).
pub const FLY_MINION_DATA: [KindDataRef; 2] = [
    kind_data(OVERLAY, 0x8080_00F8),
    kind_data(OVERLAY, 0x8080_0140),
];
/// The two actor ids.
pub const FLY_MINIONS: [ActorId; 2] = [ActorId(0x133), ActorId(0x134)];

/// The size of a minion beside its placed one, and the scale of its collision.
const SIZE: f32 = 0.75;
const COLLISION_SCALE: f32 = 0.75;

/// The two kinds of the module.
pub fn fly_minion_kinds<W: FlyerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = |data| KindEntry {
        data,
        info: info::<W>,
    };
    FLY_MINIONS
        .into_iter()
        .zip(FLY_MINION_DATA.map(entry))
        .collect()
}

/// The descriptor of both kinds: the flyer's hooks, and the first update of its own.
#[doc(alias = "chdiggerfly_entrypoint_0")]
#[doc(alias = "chdiggerfly_entrypoint_1")]
pub fn info<W: FlyerWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        ..flyer::member_info::<W, Flyer>(FLYER_HIT)
    }
}

/// The first update: starts the flyer, makes it smaller and sets the scale of the collision.
#[doc(alias = "func_80800018_chdiggerfly")]
pub fn first_update<W: FlyerWorld>(world: &mut W, actor: ActorIndex) {
    flyer::start::<W, Flyer>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_scale(body.scale * SIZE);
    body.set_collision_scale(COLLISION_SCALE);
}
