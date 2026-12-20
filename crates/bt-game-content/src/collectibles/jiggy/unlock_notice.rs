//! The unlock notice (`overlays/ch/jigsaw.c`, the overlay `chjigsaw`'s second kind, actor id 0x524): an actor
//! that shows a text once and unlocks an entry of the front end's replay list; in replay mode it is deleted
//! at once.
//!
//! | Original | Rust |
//! |---|---|
//! | `chjigsaw_entrypoint_1` | [`notice_entry`], [`notice_info`] |
//! | `func_808006CC_chjigsaw` | [`update`] |
//!
//! - **\[D\]** The original's update is declared `int` and returns nothing.

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};

use super::shared::JiggyServices;
use crate::collectibles::pickups::shared::kind_entry;

/// The actor id of the notice.
pub const JIGGY_NOTICE: ActorId = ActorId(0x524);

/// The overlay `chjigsaw`'s place in the overlay table.
const OVERLAY: u16 = 178;

/// Where the descriptor lies (`D_808007B8_chjigsaw`).
const DESCRIPTOR: u32 = 0x8080_07B8;

/// The text the notice shows, its option word and the argument of the talk.
const TEXT: u32 = 0xD0A;
const OPTIONS: u32 = 0;
const TALK_ARGUMENT: i16 = 0x6F;

/// The entry of the replay list the notice unlocks.
const UNLOCKED_ENTRY: i32 = 0x85;

/// `func_808006CC_chjigsaw`: the update: nothing in replay mode but the deletion; else, once a dialog may start,
/// the text, and when it starts the unlock and the deletion.
#[doc(alias = "func_808006CC_chjigsaw")]
pub fn update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    if world.in_replay_mode() {
        world.mark_for_deletion(actor);
    } else if world.dialog_may_start() {
        let position = world.actors().get(actor).position;
        if world.start_dialog(None, TEXT, OPTIONS, &position, TALK_ARGUMENT) != 0 {
            world.unlock_frontend_entry(UNLOCKED_ENTRY);
            world.mark_for_deletion(actor);
        }
    }
}

/// The notice's descriptor entry.
pub fn notice_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY_NOTICE,
        update: Some(update::<W>),
        draw: Some(draw_nothing::<W>),
        ..ActorInfo::default()
    }
}

/// `chjigsaw_entrypoint_1`: the notice's entry of the family's list.
#[doc(alias = "chjigsaw_entrypoint_1")]
pub fn notice_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, notice_info::<W>)
}
