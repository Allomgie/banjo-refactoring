//! Glitter Gulch Mine's lobby door, the entrance of Ordnance Storage (`overlays/ch/mine/
//! lobbydoor.c`, overlay `chminelobbydoor`): a near copy of [`lobby_door`](super::lobby_door)'s.
//!
//! Its approach dialog depends on the moves the player has learned (the Breegull Blaster and the
//! Beak Bayonet), and the end of the last one's text opens the door.
//!
//! | Original | Rust |
//! |---|---|
//! | `chminelobbydoor_entrypoint_0` | [`ggm_lobby_door_info`] |
//! | `func_8080000C_chminelobbydoor` | [`ggm_lobby_door_first_update`] |
//! | `func_808000A8_chminelobbydoor` | [`ggm_lobby_door_update`] |
//! | `func_808000D0_chminelobbydoor` | [`ggm_lobby_door_hint`] |
//! | `func_8080018C_chminelobbydoor` | [`ggm_lobby_door_on_message`] |
//!
//! - **\[O\] The hint's record is the overlay's static** (`D_80800238_chminelobbydoor`): the door
//!   writes its two texts, and they stay written ([`GgmLobbyDoorData::hint`] is content state).

use super::door;
use super::kind_data;
use super::lobby_door::{LobbyDoorParams, LobbyDoorServices, lobby_first_update, lobby_on_message};
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::AbilityId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};

/// The overlay `chminelobbydoor`'s place in the overlay table.
pub const OVERLAY: u16 = 557;
/// Where the descriptor lies: `D_808001F0_chminelobbydoor`.
pub const GGM_LOBBY_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_01F0);
/// The actor id of the door.
pub const GGM_LOBBY_DOOR: ActorId = ActorId(0x2B9);

/// The mine's door: the Jiggy 0xF, the preset 0xE and the text 0xFA1.
pub const MINE: LobbyDoorParams = LobbyDoorParams {
    jiggy: CollectibleRef::new(0xF, CollectibleCategory::JIGGIES),
    sound_preset: 0xE,
    opening_text: 0xFA1,
};

/// The two moves the hint asks about: the Breegull Blaster (bit 0) and the Beak Bayonet (bit 1).
const FIRST_MOVE: AbilityId = AbilityId::BREEGULL_BLASTER;
const SECOND_MOVE: AbilityId = AbilityId(0x1A);

/// The hint's texts for a player with the first move only, and with both.
const FIRST_MOVE_TEXTS: (u16, u16) = (0xF9F, 0xFA0);
const BOTH_MOVES_TEXT: u16 = MINE.opening_text as u16;

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chminelobbydoor_entrypoint_0")]
pub fn ggm_lobby_door_info<W: LobbyDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(ggm_lobby_door_update::<W> as ActorHook<W>),
        first_update: Some(ggm_lobby_door_first_update::<W> as ActorHook<W>),
        on_message: Some(ggm_lobby_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn ggm_lobby_door_kinds<W: LobbyDoorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        GGM_LOBBY_DOOR,
        KindEntry {
            data: GGM_LOBBY_DOOR_DATA,
            info: ggm_lobby_door_info::<W>,
        },
    )]
}

/// The door's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GgmLobbyDoorData {
    /// `D_80800238_chminelobbydoor`: the approach dialog of the hint.
    pub hint: ApproachDialog,
}

/// The first update: [`lobby_first_update`] with the mine's door.
#[doc(alias = "func_8080000C_chminelobbydoor")]
pub fn ggm_lobby_door_first_update<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    lobby_first_update(world, actor, &MINE);
}

/// The hint, then the library's update.
#[doc(alias = "func_808000A8_chminelobbydoor")]
pub fn ggm_lobby_door_update<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    ggm_lobby_door_hint(world, actor);
    door::update(world, actor);
}

/// The approach dialog, with the texts the player's moves choose: the first move alone says two
/// texts, both moves say the opening text twice, none or the second alone leave the record as it
/// is.
#[doc(alias = "func_808000D0_chminelobbydoor")]
pub fn ggm_lobby_door_hint<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    let first = world.ability_learned(FIRST_MOVE);
    let second = world.ability_learned(SECOND_MOVE);
    let hint = &mut world.content_mut().interactables.ggm_lobby_door.hint;
    match (first, second) {
        (true, false) => {
            (hint.first_dialog, hint.repeat_dialog) = FIRST_MOVE_TEXTS;
        }
        (true, true) => {
            hint.first_dialog = BOTH_MOVES_TEXT;
            hint.repeat_dialog = BOTH_MOVES_TEXT;
        }
        _ => {}
    }
    let record = world.content().interactables.ggm_lobby_door.hint;
    let position = world.actors().get(actor).position;
    world.approach(actor, &position, &record);
}

/// The end of the last text opens the door ([`lobby_on_message`] with the mine's door).
#[doc(alias = "func_8080018C_chminelobbydoor")]
pub fn ggm_lobby_door_on_message<W: LobbyDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    lobby_on_message(world, actor, message, argument, &MINE)
}
