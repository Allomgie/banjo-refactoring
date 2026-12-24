//! Bigfoot of Hailfire Peaks (`ch/bigfoot.c`, overlay `chbigfoot`, 2 functions): a walker with no
//! behaviour of its own.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbigfoot_entrypoint_0` | [`info`] |
//! | `func_8080000C_chbigfoot` | [`first_update`] |

use super::ai::walker::{self, Walker, WalkerWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;

/// The overlay `chbigfoot`'s place in the overlay table.
pub const OVERLAY: u16 = 309;
/// Bigfoot's descriptor (`D_808000C8_chbigfoot`).
pub const BIGFOOT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_00C8);
/// Bigfoot's actor id.
pub const BIGFOOT: ActorId = ActorId(0x3E5);

/// The kind of the module.
pub fn bigfoot_kinds<W: WalkerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: BIGFOOT_DATA,
        info: info::<W>,
    };
    vec![(BIGFOOT, entry)]
}

/// Bigfoot's descriptor: the walker's hooks and the first update of its own.
#[doc(alias = "chbigfoot_entrypoint_0")]
pub fn info<W: WalkerWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The first update: starts the walker.
#[doc(alias = "func_8080000C_chbigfoot")]
pub fn first_update<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    walker::start::<W, Walker>(world, actor);
}
