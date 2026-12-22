//! Grunty Industries' lobby door (`overlays/ch/factory/lobbydoor.c`, overlay `chfactorylobbydoor`).
//!
//! The door stays shut on the first entrance unless the player has the level's first Jiggy and
//! starts as Banjo-Kazooie, announces itself with Mr. Tannoy's chime when the player comes near,
//! and opens when the dialog of its announcement ends.
//!
//! Glitter Gulch Mine's lobby door ([`ggm_lobby_door`](super::ggm_lobby_door)) is a near copy;
//! the first update and the message hook are shared here, over the door's [`LobbyDoorParams`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorylobbydoor_entrypoint_0` | [`lobby_door_info`] |
//! | `func_8080000C_chfactorylobbydoor` | [`lobby_door_first_update`] |
//! | `func_808000A8_chfactorylobbydoor` | [`lobby_door_update`] |
//! | `func_808000D0_chfactorylobbydoor` | [`lobby_door_announce`] |
//! | `func_80800108_chfactorylobbydoor` | [`lobby_door_on_message`] |
//!
//! - **\[D\] `func_808000D0_chfactorylobbydoor` has no `return`** although it is declared to
//!   return a value; nothing reads it.

use super::door::{self, CLOSED, DoorOptions, DoorWorld};
use super::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use crate::world::environments::grunty_industries::tannoy;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::player::TransformationId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::world::manager::ManagerWorld;

/// The overlay `chfactorylobbydoor`'s place in the overlay table.
pub const OVERLAY: u16 = 561;
/// Where the descriptor lies: `D_80800160_chfactorylobbydoor`.
pub const LOBBY_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0160);
/// The actor id of the door.
pub const LOBBY_DOOR: ActorId = ActorId(0x2C2);

/// What the lobby doors ask of the game besides the door library's bundle and the calls the
/// standard hooks of their descriptors reach: one method per callee whose port item's bound lies
/// outside it (rule 19a).
pub trait LobbyDoorServices: DoorWorld + ManagerWorld {
    /// Whether a collectible has spawned (`func_800D0A9C`; `collectibles::registry::is_spawned`,
    /// `CollectibleServices`).
    fn is_spawned(&mut self, item: CollectibleRef) -> bool;

    /// The transformation the game starts the player in (`func_8009E958`;
    /// `LifecycleWorld::starting_transformation`).
    fn starting_transformation(&mut self) -> TransformationId;

    /// The approach dialog of a kind with fixed texts: the dialog started, `None` for none
    /// (`_subaddiedialog_entrypoint_7`; `talk::approach`, `ApproachWorld`).
    fn approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog)
    -> Option<u32>;
}

/// What the two lobby doors differ in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LobbyDoorParams {
    /// The Jiggy the door waits for on the first entrance.
    pub jiggy: CollectibleRef,
    /// The door's sound preset.
    pub sound_preset: usize,
    /// The text whose end opens the door.
    pub opening_text: i16,
}

/// The factory's door: the Jiggy 0x35, the preset 5 and the text 0x1370.
pub const FACTORY: LobbyDoorParams = LobbyDoorParams {
    jiggy: CollectibleRef::new(0x35, CollectibleCategory::JIGGIES),
    sound_preset: 5,
    opening_text: 0x1370,
};

/// The map's entrance the door is shut on, unless the player has the Jiggy.
const FIRST_ENTRANCE: i16 = 1;
/// The door's slide: yaw and pitch of the direction (straight up), distance.
const SLIDE: (f32, f32, f32) = (0.0, 90.0, 200.0);
/// The seconds a motion takes.
const MOVE_SECONDS: f32 = 1.5;

/// The lobby doors' first update (the plan's F1; the originals' `func_8080000C_*`): on the first
/// entrance the door starts closed unless the player has the Jiggy and starts as Banjo-Kazooie;
/// then it is built as a slider that stays active.
pub fn lobby_first_update<W: LobbyDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    params: &LobbyDoorParams,
) {
    if world.map_entrance() == FIRST_ENTRANCE
        && (!world.is_spawned(params.jiggy)
            || world.starting_transformation() != TransformationId::BANJO_KAZOOIE)
    {
        start_animation(world, actor, CLOSED);
    }
    let (yaw, pitch, distance) = SLIDE;
    if door::make_sliding(
        world,
        actor,
        yaw,
        pitch,
        distance,
        DoorOptions::STAYS_ACTIVE,
        None,
    )
    .exists()
    {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::use_sound_preset(world, actor, params.sound_preset);
    }
}

/// The lobby doors' message hook (the plan's F1; `func_80800108_chfactorylobbydoor`,
/// `func_8080018C_chminelobbydoor`): the end of the opening text opens the door; every end of a
/// dialog is answered 1; the library answers the rest.
pub fn lobby_on_message<W: LobbyDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
    params: &LobbyDoorParams,
) -> i32 {
    if message == Message::DIALOG_ENDED {
        // The text is the argument's high half.
        if (argument >> 16) as i16 == params.opening_text {
            send_message(world, actor, door::messages::OPEN, 0);
        }
        return 1;
    }
    door::on_message(world, actor, message, argument)
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chfactorylobbydoor_entrypoint_0")]
pub fn lobby_door_info<W: LobbyDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(lobby_door_update::<W> as ActorHook<W>),
        first_update: Some(lobby_door_first_update::<W> as ActorHook<W>),
        on_message: Some(lobby_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn lobby_door_kinds<W: LobbyDoorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        LOBBY_DOOR,
        KindEntry {
            data: LOBBY_DOOR_DATA,
            info: lobby_door_info::<W>,
        },
    )]
}

/// The door's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LobbyDoorData {
    /// `D_808001A8_chfactorylobbydoor`: the approach dialog of the announcement.
    pub announcement: ApproachDialog,
}

/// The first update: [`lobby_first_update`] with the factory's door.
#[doc(alias = "func_8080000C_chfactorylobbydoor")]
pub fn lobby_door_first_update<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    lobby_first_update(world, actor, &FACTORY);
}

/// The announcement, then the library's update.
#[doc(alias = "func_808000A8_chfactorylobbydoor")]
pub fn lobby_door_update<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    lobby_door_announce(world, actor);
    door::update(world, actor);
}

/// Mr. Tannoy's announcement when the player comes near: when the approach starts a dialog.
#[doc(alias = "func_808000D0_chfactorylobbydoor")]
pub fn lobby_door_announce<W: LobbyDoorServices>(world: &mut W, actor: ActorIndex) {
    let record = world.content().interactables.lobby_door.announcement;
    let position = world.actors().get(actor).position;
    if world.approach(actor, &position, &record).is_some() {
        tannoy::announce(world);
    }
}

/// The end of the opening text opens the door ([`lobby_on_message`] with the factory's door).
#[doc(alias = "func_80800108_chfactorylobbydoor")]
pub fn lobby_door_on_message<W: LobbyDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    lobby_on_message(world, actor, message, argument, &FACTORY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_doors_wait_for_different_jiggies() {
        assert_ne!(FACTORY.jiggy, super::super::ggm_lobby_door::MINE.jiggy);
        assert_ne!(
            FACTORY.opening_text,
            super::super::ggm_lobby_door::MINE.opening_text
        );
    }
}
