//! The pirate of Jolly Roger's Lagoon (`ch/lagoon/pirate.c`, overlay `chlagoonpirate`, 2
//! functions): a walker of its own size.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlagoonpirate_entrypoint_0` | [`info`] |
//! | `func_8080000C_chlagoonpirate` | [`first_update`] |

use super::ai::walker::{self, Walker, WalkerWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;

/// The overlay `chlagoonpirate`'s place in the overlay table.
pub const OVERLAY: u16 = 297;
/// The pirate's descriptor (`D_808000F8_chlagoonpirate`).
pub const PIRATE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_00F8);
/// The pirate's actor id.
pub const PIRATE: ActorId = ActorId(0x3C9);

/// How much larger than placed the pirate is, and the scale of its collision.
const SCALE: f32 = 1.5;
const COLLISION_SCALE: f32 = 0.8;

/// The kind of the module.
pub fn pirate_kinds<W: WalkerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: PIRATE_DATA,
        info: info::<W>,
    };
    vec![(PIRATE, entry)]
}

/// The pirate's descriptor: the walker's hooks and the first update of its own.
#[doc(alias = "chlagoonpirate_entrypoint_0")]
pub fn info<W: WalkerWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The first update: starts the walker and makes the pirate larger.
#[doc(alias = "func_8080000C_chlagoonpirate")]
pub fn first_update<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    walker::start::<W, Walker>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_scale(body.scale * SCALE);
    body.set_collision_scale(COLLISION_SCALE);
}
