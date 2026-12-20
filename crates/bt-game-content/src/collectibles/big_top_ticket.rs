//! The big top ticket of Witchyworld (`overlays/ch/bigtopticket.c`, overlay `chbigtopticket`, 5
//! functions): a ticket that turns backwards (175 degrees a second). When the player touches it, it
//! shows its first-time text, marks its place in the registry, adds a ticket, plays a fanfare,
//! sparkles and is deleted.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbigtopticket_entrypoint_0` | [`big_top_ticket_entry`], [`big_top_ticket_info`] |
//! | `func_8080000C_chbigtopticket` | [`first_update`] |
//! | `func_80800014_chbigtopticket` | [`update`] |
//! | `func_80800058_chbigtopticket` | [`draw`] |
//! | `func_8080008C_chbigtopticket` | [`on_message`] |
//!
//! The registry index is kept as a word in the float `target_yaw` (+0x54).

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

use super::pickups::collect::{CollectStep, run};
use super::pickups::shared::{PickupKindsServices, kind_entry};
use crate::kind::{float_of_word, word_of};

/// The actor id of the big top ticket.
pub const BIG_TOP_TICKET: ActorId = ActorId(0x3C6);

/// The overlay `chbigtopticket`'s place in the overlay table.
const OVERLAY: u16 = 296;

/// Where the descriptor lies (`D_80800120_chbigtopticket`).
const DESCRIPTOR: u32 = 0x8080_0120;

/// The degrees the ticket turns back in a second.
const SPIN_PER_SECOND: f32 = 175.0;

/// The first-time text of the ticket, and its option word.
const FIRST_TIME_TEXT: GameFlag = GameFlag(0x19F);
const FIRST_TIME_OPTIONS: i32 = 4;

/// The fanfare of the collection and its sparkle.
const COLLECT_FANFARE: i32 = 0x73;
const COLLECT_SPARKLE: i32 = 0x11;

/// `func_8080000C_chbigtopticket`: the first update; it does nothing.
#[doc(alias = "func_8080000C_chbigtopticket")]
pub fn first_update<W: PickupKindsServices>(_world: &mut W, _actor: ActorIndex) {}

/// `func_80800014_chbigtopticket`: the update of each frame: the ticket turns back; it does not stay
/// active.
#[doc(alias = "func_80800014_chbigtopticket")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y -= delta * SPIN_PER_SECOND;
    this.set_active(false);
}

/// `func_80800058_chbigtopticket`: the draw: the standard draw; the ticket is active while it is on
/// screen.
#[doc(alias = "func_80800058_chbigtopticket")]
pub fn draw<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    let this = world.actors_mut().get_mut(actor);
    let on_screen = this.activity.drawn_this_frame();
    this.set_active(on_screen);
}

/// `func_8080008C_chbigtopticket`: the message hook: a touch collects the ticket; the registry tells
/// the ticket its index.
#[doc(alias = "func_8080008C_chbigtopticket")]
pub fn on_message<W: PickupKindsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let index = word_of(world.actors().get(actor).target_yaw) as u32;
            let steps = [
                CollectStep::FirstTimeDialog {
                    topic: FIRST_TIME_TEXT,
                    options: FIRST_TIME_OPTIONS,
                },
                CollectStep::MarkCollected(CollectibleCategory::BIG_TOP_TICKETS),
                CollectStep::AddItem(ItemId::BIG_TOP_TICKETS),
                CollectStep::Fanfare(COLLECT_FANFARE),
                CollectStep::Sparkle(COLLECT_SPARKLE),
                CollectStep::NotCollidable,
                CollectStep::Delete,
            ];
            run(world, actor, index, &steps);
            1
        }
        Message::COLLECTIBLE_NUMBER => {
            world.actors_mut().get_mut(actor).target_yaw = float_of_word(argument);
            1
        }
        _ => 0,
    }
}

/// The descriptor of the big top ticket.
pub fn big_top_ticket_info<W: PickupKindsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: BIG_TOP_TICKET,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the big top ticket (`chbigtopticket_entrypoint_0`).
#[doc(alias = "chbigtopticket_entrypoint_0")]
pub fn big_top_ticket_entry<W: PickupKindsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, big_top_ticket_info::<W>)
}
