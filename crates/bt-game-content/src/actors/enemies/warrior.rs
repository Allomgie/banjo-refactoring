//! The warrior (`ch/warriorbaddy.c`, overlay `chwarriorbaddy`, 2 functions): a walker of its own
//! size that stands until it notices someone, unless its placement sets its leash.
//!
//! Its data block 0 is the walker's part alone ([`Walker`]): Targitzan, who calls warriors up,
//! reaches it by that type.
//!
//! | Original | Rust |
//! |---|---|
//! | `chwarriorbaddy_entrypoint_0` | [`info`] |
//! | `func_8080000C_chwarriorbaddy` | [`first_update`] |

use super::ai::walker::{self, Walker, WalkerWorld, state};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;

/// The overlay `chwarriorbaddy`'s place in the overlay table.
pub const OVERLAY: u16 = 224;
/// The warrior's descriptor (`D_80800128_chwarriorbaddy`).
pub const WARRIOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0128);
/// The warrior's actor id.
pub const WARRIOR: ActorId = ActorId(0x112);

/// How much larger than placed the warrior is, and the scale of its collision.
const SCALE: f32 = 1.5;
const COLLISION_SCALE: f32 = 0.4;

/// The kind of the module.
pub fn warrior_kinds<W: WalkerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: WARRIOR_DATA,
        info: info::<W>,
    };
    vec![(WARRIOR, entry)]
}

/// The warrior's descriptor: the walker's hooks and the first update of its own.
#[doc(alias = "chwarriorbaddy_entrypoint_0")]
pub fn info<W: WalkerWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The first update: starts the walker, makes the warrior larger and has it idle unless its
/// placement sets the leash.
#[doc(alias = "func_8080000C_chwarriorbaddy")]
pub fn first_update<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    if walker::start::<W, Walker>(world, actor) {
        let body = world.actors_mut().get_mut(actor);
        body.set_scale(body.scale * SCALE);
        body.set_collision_scale(COLLISION_SCALE);
        let leash_from_placement = body.presentation.overlay_resident();
        if !leash_from_placement {
            walker::enter_state::<W, Walker>(world, actor, state::IDLE);
        }
    }
}
