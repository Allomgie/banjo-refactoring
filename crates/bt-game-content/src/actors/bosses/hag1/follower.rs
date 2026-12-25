//! The follower of the machine of [Hag 1](super) (`overlays/ch/digger/bossdeflect.c`): an unseen
//! actor the machine keeps above itself. It has a size and does nothing.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerbossdeflect_entrypoint_0` | [`entry`] |
//! | `func_8080000C_chdiggerbossdeflect` | [`first_update`] |
//! | `func_80800020_chdiggerbossdeflect` | [`no_update`] |
//! | `func_80800028_chdiggerbossdeflect` | [`no_messages`] |
//!
//! - **The update and the message hook of the original are empty**, the latter answering 0; the
//!   descriptor leaves both out.
//! - The descriptor's standard slots, the path follower's empty hook (`func_80102EC0`) and the spawn
//!   (`func_80107C2C`), are not named here.

use crate::actor_ids::HAG1_FOLLOWER;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::world::ActorWorld;

/// The descriptor (`D_80800040_chdiggerbossdeflect`).
pub const DESCRIPTOR: KindDataRef = kind_data(395, 0x8080_0040);

/// The radius of the follower, for the hits and for the draw.
const RADIUS: u16 = 500;

/// The follower's first update: its size.
#[doc(alias = "func_8080000C_chdiggerbossdeflect")]
pub fn first_update<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.model_radius = RADIUS as i16;
    this.vertex_draw_radius = RADIUS;
    this.vertex_radius = RADIUS;
}

/// The original's empty update; the descriptor has none.
#[doc(alias = "func_80800020_chdiggerbossdeflect")]
pub fn no_update() {}

/// The original's message hook, which answers 0 to everything; the descriptor has none.
#[doc(alias = "func_80800028_chdiggerbossdeflect")]
pub fn no_messages() {}

/// The follower's descriptor.
pub fn info<W: ActorWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_FOLLOWER,
        draw: Some(draw_nothing::<W> as DrawHook<W>),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the follower: the descriptor and the hooks.
#[doc(alias = "chdiggerbossdeflect_entrypoint_0")]
pub fn entry<W: ActorWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}

/// The follower with the actor id it is registered under.
pub fn follower_kinds<W: ActorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(HAG1_FOLLOWER, entry::<W>())]
}
