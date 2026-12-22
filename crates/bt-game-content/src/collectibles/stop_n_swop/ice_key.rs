//! The ice key (`overlays/ch/icekey.c`, overlay `chicekey`, 2 functions): a Stop 'n' Swop item. Its touch
//! bursts into particles, gives the key, shows a line, plays the jingle and deletes the key. The vault door
//! (5a-1) keeps the key's offset from the door in the key's block ([`IceKey`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chicekey_entrypoint_0` | [`ice_key_entry`], [`ice_key_info`] |
//! | `func_80800000_chicekey` | [`on_message`] |

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::collectibles::inventory::ItemId;

use crate::collectibles::jiggy::shared::{follow_path_hook, standard_draw_hook};
use crate::collectibles::pickups::shared::kind_entry;
use crate::collectibles::stop_n_swop::StopNSwopServices;
use crate::kind::KindState;

/// The actor id of the ice key.
pub const ICE_KEY: ActorId = ActorId(0x513);

/// The overlay `chicekey`'s place in the overlay table, and where the descriptor lies (`D_808000EC_chicekey`).
const OVERLAY: u16 = 621;
const DESCRIPTOR: u32 = 0x8080_00EC;

/// The line the key shows, its options, the camera's argument and the jingle's track.
const LINE: u32 = 0x1550;
const LINE_OPTIONS: u32 = 4;
const LINE_ARGUMENT: i16 = 0x6F;
const JINGLE: i32 = 0xE;

/// The key's local state (the block at +0x18): where the key hangs in the vault door's lock, as the door
/// writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceKey {
    /// +0x28: the key's offset from the door.
    pub offset_from_door: Vec3,
}

impl KindState for IceKey {}

/// The ROM content of the ice key's overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IceKeyData {
    /// The burst of particles of the touch (`D_808000A0_chicekey`).
    pub burst: ParticleScriptRef,
}

/// `func_80800000_chicekey`: the message hook of the ice key. A touch: the burst at the key, the item, the line, the
/// jingle and the key's deletion; 1. Other messages are not handled (0).
///
/// # Panics
///
/// If the key has no marker (the original reads through NULL).
#[doc(alias = "func_80800000_chicekey")]
pub fn on_message<W: StopNSwopServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::TOUCHED {
        return 0;
    }
    let this = world.actors().get(actor);
    let (position, marker) = (this.position, this.marker);
    let script = world.content().collectibles.ice_key.burst;
    world.burst(&position, script);
    world.add_item(ItemId::ICE_KEY);
    world.start_talk(marker, LINE, LINE_OPTIONS, Some(&position), LINE_ARGUMENT);
    world.start_track(JINGLE);
    world.mark_marker_for_deletion(marker.expect("ice key: the key has a marker"));
    1
}

/// The ice key's descriptor entry's hooks.
pub fn ice_key_info<W: StopNSwopServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ICE_KEY,
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chicekey_entrypoint_0`: the ice key's entry of the family's list.
#[doc(alias = "chicekey_entrypoint_0")]
pub fn ice_key_entry<W: StopNSwopServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, ice_key_info::<W>)
}

#[cfg(test)]
mod tests;
