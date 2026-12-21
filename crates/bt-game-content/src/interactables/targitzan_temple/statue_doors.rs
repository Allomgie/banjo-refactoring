//! The doors of Targitzan's temple that wait for broken jade statues
//! (`overlays/ch/temple/bossdoor.c`, overlay `chtemplebossdoor`) and the lobby's door to the boss
//! (`overlays/ch/temple/lobbydoor.c`, overlay `chtemplelobbydoor`).
//!
//! A statue door stays while too few statues are broken, and explains what it needs when it is
//! asked to open. The boss lobby door shuts for everyone but Banjo-Kazooie while fewer than
//! twenty statues are broken, gives a hint, and on the map's cutscene message hands the player
//! to a dialog or to the first-person view.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtemplebossdoor_entrypoint_0` | [`statue_door_info`] |
//! | `func_8080000C_chtemplebossdoor` | [`statue_door_first_update`] |
//! | `func_808000E8_chtemplebossdoor` | [`statue_door_on_message`] |
//! | `chtemplelobbydoor_entrypoint_0` | [`boss_lobby_door_info`] |
//! | `func_8080000C_chtemplelobbydoor` | [`boss_lobby_door_first_update`] |
//! | `func_808000B4_chtemplelobbydoor` | [`boss_lobby_door_on_remove`] |
//! | `func_808000BC_chtemplelobbydoor` | [`boss_lobby_door_update`] |
//! | `func_808000E4_chtemplelobbydoor` | [`boss_lobby_door_hint`] |
//! | `func_80800134_chtemplelobbydoor` | [`boss_lobby_door_introduce`] |
//! | `func_80800248_chtemplelobbydoor` | [`boss_lobby_door_on_message`], [`end_handover`] |
//!
//! - **\[D\] The statue doors' variant.** Two variants are placed (10 and 20 statues); for another
//!   the original compares the count with an undefined number. The port panics with a message of
//!   its own (`DEVIATIONS.md`).
//! - **\[D\] The hand-over's byte** is the top byte of the door's options word
//!   ([`FIRST_PERSON_HANDOVER`]): the original keeps it in the first byte of the door's block.
//!   Both stores write the whole byte.

use super::{TempleDoorsServices, marker_of};
use crate::interactables::door::{self, CLOSED, Door, DoorKindsWorld, DoorOptions};
use crate::interactables::kind_data;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook, SpawnHook};
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry, block, block_mut};
use bt_game_core::actors::player::api::PlayerWorld;
use bt_game_core::actors::player::{AbilityId, InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::CollectibleCategory;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::cutscene::DelayedLine;
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the statue doors.
pub const STATUE_DOOR: ActorId = ActorId(0x2B4);
/// The actor id of the boss lobby door.
pub const BOSS_LOBBY_DOOR: ActorId = ActorId(0x2B5);

/// What a statue door asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatueDoorParams {
    /// How many broken jade statues open the door.
    pub statues: i32,
    /// The camera shot of the door's opening.
    pub shot: u8,
}

/// The placement value of the first statue door.
const FIRST_STATUE_VARIANT: u32 = 0x32;

/// The parameters of the statue door of a variant (its placement value less the first's).
///
/// # Panics
///
/// For a variant the original does not place (it compares with an undefined number).
fn statue_params(variant: u32) -> StatueDoorParams {
    match variant {
        0 => StatueDoorParams {
            statues: 10,
            shot: 0,
        },
        1 => StatueDoorParams {
            statues: 20,
            shot: 2,
        },
        other => panic!("the statue door's variant {other} is not one of the two placed"),
    }
}

/// The variant of a statue door as the original has it: its placement value less the first's.
fn statue_variant<W: TempleDoorsServices>(world: &W, actor: ActorIndex) -> u32 {
    world
        .actors()
        .get(actor)
        .behaviour
        .placement_value()
        .wrapping_sub(FIRST_STATUE_VARIANT)
}

/// The options the statue doors are built with.
const STATUE_OPTIONS: DoorOptions = DoorOptions::OPENING_JINGLE;
/// The door's slide: yaw and pitch of the direction, distance.
const STATUE_SLIDE: (f32, f32, f32) = (0.0, 90.0, 190.0);
/// The seconds a statue door's motion takes.
const STATUE_MOVE_SECONDS: f32 = 1.5;
/// The sound preset of both kinds.
const SOUND_PRESET: usize = 5;
/// The opening's event: the index, and the flags of its shot.
const OPENING_EVENT: usize = 0;
const STATUE_SHOT_OPTIONS: u16 = 0x30;

/// The texts a statue door says when asked to open: for the first variant and for the other.
const STATUE_TEXTS: [u32; 2] = [0xF3A, 0xF3B];
/// The options and the argument of the dialog.
const STATUE_DIALOG_OPTIONS: u32 = 0x106;
const DIALOG_ARGUMENT: i16 = 0xB2;

/// The kind's entry for the registry.
pub fn statue_door_entry<W: TempleDoorsServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(554, 0x8080_01C0),
        info: statue_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter): the library's update.
#[doc(alias = "chtemplebossdoor_entrypoint_0")]
pub fn statue_door_info<W: TempleDoorsServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(statue_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(statue_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A door whose statues are not all broken is built as a slider with its camera shot; one whose
/// statues are broken goes away.
#[doc(alias = "func_8080000C_chtemplebossdoor")]
pub fn statue_door_first_update<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let params = statue_params(statue_variant(world, actor));
    if world.collected_count(CollectibleCategory::JADE_STATUES) < params.statues {
        let (yaw, pitch, distance) = STATUE_SLIDE;
        if door::make_sliding(world, actor, yaw, pitch, distance, STATUE_OPTIONS, None).exists() {
            door::set_move_time(world, actor, STATUE_MOVE_SECONDS);
            door::use_sound_preset(world, actor, SOUND_PRESET);
            door::set_event(
                world,
                actor,
                OPENING_EVENT,
                params.shot,
                STATUE_SHOT_OPTIONS,
            );
        }
    } else {
        let marker = marker_of(world, actor);
        world.mark_marker_for_deletion(marker);
    }
}

/// The request to open names the door's variant and starts the dialog that tells what the door
/// needs; the library opens the door. The end of a dialog defers the alternate message, which
/// releases the camera and removes the door.
#[doc(alias = "func_808000E8_chtemplebossdoor")]
pub fn statue_door_on_message<W: TempleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        door::messages::OPEN => {
            let variant = statue_variant(world, actor);
            if argument != variant as i32 {
                return 0;
            }
            let text = STATUE_TEXTS[usize::from(variant != 0)];
            let owner = marker_of(world, actor);
            let position = world.actors().get(actor).position;
            world.start_dialog(
                Some(owner),
                text,
                STATUE_DIALOG_OPTIONS,
                &position,
                DIALOG_ARGUMENT,
            );
        }
        Message::DIALOG_ENDED => {
            world.defer_alternate_message(actor, 0);
            return 1;
        }
        Message::AFTER_LOOP_ALTERNATE => {
            world.main_release_pod(false);
            let marker = marker_of(world, actor);
            world.mark_marker_for_deletion(marker);
            return 1;
        }
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// The byte the boss lobby door keeps: 1 while the door has handed the player to the first-person
/// view (the top byte of the options word, which the door's library does not use).
pub const FIRST_PERSON_HANDOVER: DoorOptions = DoorOptions(1 << HANDOVER_SHIFT);

/// Where the byte lies in the options word.
const HANDOVER_SHIFT: u32 = 24;

/// Whether the byte of the options word is 1.
fn handover_is_set(options: DoorOptions) -> bool {
    options.0 >> HANDOVER_SHIFT == 1
}

/// Stores the byte: the whole top byte of the options word.
fn store_handover<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex, set: bool) {
    let door = block_mut::<W, Door>(world, actor, 0);
    let low = door.options.0 & !(u32::MAX << HANDOVER_SHIFT);
    door.options = DoorOptions(low | u32::from(set) << HANDOVER_SHIFT);
}

/// Where the map's entrance is the temple's first (the door's) and the second (Targitzan's).
const LOBBY_ENTRANCE: i16 = 1;
const BOSS_ENTRANCE: i16 = 2;
/// How many broken statues the lobby door needs.
const LOBBY_STATUES: i32 = 20;
/// The slide of the lobby door.
const LOBBY_SLIDE: (f32, f32, f32) = (0.0, 90.0, 180.0);
/// The seconds the lobby door's motion takes.
const LOBBY_MOVE_SECONDS: f32 = 1.5;
/// The ability whose owners see the hint's other texts: the first-person move.
const FIRST_PERSON_MOVE: AbilityId = AbilityId::BREEGULL_BLASTER;
/// The text the hint says to a player who has the move.
const MOVE_TEXT: i16 = 0xF39;
/// The flag that says the first-person view was shown, and the flag of Targitzan's defeat.
const HANDOVER_SEEN: GameFlag = GameFlag(0x6B8);
const TARGITZAN_BEATEN: GameFlag = GameFlag(0x36F);
/// The text Targitzan's dialog is, and the options and argument of the line that says it.
const BOSS_TEXT: i16 = 0xF50;
const BOSS_LINE_DELAY: f32 = 0.8;
const BOSS_LINE_OPTIONS: u32 = 2;
const BOSS_LINE_VOICE: i16 = 0xB2;
/// The camera: node, and the flags of the pod.
const LOBBY_NODE: i32 = 3;
const BOSS_NODE: i32 = 1;
const POD_FLAGS: PodFlags = PodFlags(0x2020);
/// The interrupts the hand-over's end sends: the view forced, then the camera applied again
/// (the first person's private `FORCE_VIEW` and `REAPPLY_CAMERA`).
const FORCE_VIEW: InterruptId = InterruptId(0x73);
const REAPPLY_CAMERA: InterruptId = InterruptId(0x99);

/// The kind's entry for the registry.
pub fn boss_lobby_door_entry<W: TempleDoorsServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(556, 0x8080_03A0),
        info: boss_lobby_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chtemplelobbydoor_entrypoint_0")]
pub fn boss_lobby_door_info<W: TempleDoorsServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(boss_lobby_door_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        on_remove: Some(boss_lobby_door_on_remove::<W> as ActorHook<W>),
        first_update: Some(boss_lobby_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(boss_lobby_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// In the temple's first entrance the door is shut for anyone but Banjo-Kazooie and while fewer
/// than twenty statues are broken; both are asked every time. The door is built as a slider
/// that stays active.
#[doc(alias = "func_8080000C_chtemplelobbydoor")]
pub fn boss_lobby_door_first_update<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    if world.map_entrance() == LOBBY_ENTRANCE {
        let too_few = world.collected_count(CollectibleCategory::JADE_STATUES) < LOBBY_STATUES;
        let not_banjo_kazooie =
            PlayerWorld::transformation_of(world, PlayerSlot(0)) != TransformationId::BANJO_KAZOOIE;
        if too_few || not_banjo_kazooie {
            start_animation(world, actor, CLOSED);
        }
    }
    let (yaw, pitch, distance) = LOBBY_SLIDE;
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
        door::set_move_time(world, actor, LOBBY_MOVE_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
}

/// The door's remove hook: nothing.
#[doc(alias = "func_808000B4_chtemplelobbydoor")]
pub fn boss_lobby_door_on_remove<W: TempleDoorsServices>(_world: &mut W, _actor: ActorIndex) {}

/// The hint, then the library's update.
#[doc(alias = "func_808000BC_chtemplelobbydoor")]
pub fn boss_lobby_door_update<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    boss_lobby_door_hint(world, actor);
    door::update(world, actor);
}

/// The door's approach dialog: for a player who has the first-person move both of its texts are
/// the one about the move (the record is the overlay's static, so they stay so).
#[doc(alias = "func_808000E4_chtemplelobbydoor")]
pub fn boss_lobby_door_hint<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    if world.ability_learned(FIRST_PERSON_MOVE) {
        let hint = &mut world
            .content_mut()
            .interactables
            .targitzan_temple
            .boss_lobby_hint;
        hint.first_dialog = MOVE_TEXT as u16;
        hint.repeat_dialog = MOVE_TEXT as u16;
    }
    let hint = world
        .content()
        .interactables
        .targitzan_temple
        .boss_lobby_hint;
    let position = world.actors().get(actor).position;
    world.approach(actor, &position, &hint);
}

/// When the map is loaded: the byte is cleared. At the first entrance a player who has the move,
/// starts as Banjo-Kazooie and has not seen the view is handed to it, the camera in a node; at
/// the second a player who has not beaten Targitzan hears him, the camera in another node.
#[doc(alias = "func_80800134_chtemplelobbydoor")]
pub fn boss_lobby_door_introduce<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    store_handover(world, actor, false);
    let marker = marker_of(world, actor);
    match world.map_entrance() {
        LOBBY_ENTRANCE => {
            if world.ability_learned(FIRST_PERSON_MOVE)
                && world.starting_transformation() == TransformationId::BANJO_KAZOOIE
                && !world.replace_progress_flag(HANDOVER_SEEN, true)
            {
                store_handover(world, actor, true);
                world.main_enter_pod_with_node_camera(Some(marker), None, LOBBY_NODE, POD_FLAGS);
                let player = world.main_player();
                world.raise_first_person_on_arrival(player);
            }
        }
        BOSS_ENTRANCE if !world.progress_flag(TARGITZAN_BEATEN) => {
            world.say_later(
                BOSS_LINE_DELAY,
                DelayedLine {
                    marker: u32::from(marker.0),
                    text: BOSS_TEXT as u32,
                    options: BOSS_LINE_OPTIONS,
                    position: Vec3::ZERO,
                    voice: BOSS_LINE_VOICE,
                },
            );
            world.main_enter_pod_with_node_camera(Some(marker), None, BOSS_NODE, POD_FLAGS);
        }
        _ => {}
    }
}

/// The map's setup, the end of the dialogs and the end of the first-person view; the library
/// answers the rest.
#[doc(alias = "func_80800248_chtemplelobbydoor")]
pub fn boss_lobby_door_on_message<W: TempleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::MAP_LOADED => {
            boss_lobby_door_introduce(world, actor);
            return 1;
        }
        Message::DIALOG_ENDED => {
            // The text is the argument's high half.
            let text = (argument >> 16) as i16;
            if text == MOVE_TEXT {
                send_message(world, actor, door::messages::OPEN, 0);
                return 1;
            }
            if text == BOSS_TEXT {
                // The original asks for the main player at each of its three uses.
                let player = world.main_player();
                world.send_interrupt(player, FORCE_VIEW);
                let player = world.main_player();
                world.set_input_frozen_of(player, false);
                world.main_release_pod(false);
                let player = world.main_player();
                world.send_interrupt(player, REAPPLY_CAMERA);
                return 1;
            }
            // Another text goes on to the end of the view.
            if let Some(answer) = end_handover(world, actor, argument) {
                return answer;
            }
        }
        Message::FIRST_PERSON_RAISED => {
            if let Some(answer) = end_handover(world, actor, argument) {
                return answer;
            }
        }
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// The end of the first-person view the door handed the player to: the byte is cleared, the view
/// of the player the message names is forced to end, the camera's pod is released, and the main
/// player's camera is applied again. `None` when the byte was not set (the library answers).
pub fn end_handover<W: TempleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    argument: i32,
) -> Option<i32> {
    let set = handover_is_set(block::<W, Door>(world, actor, 0).options);
    if !set {
        return None;
    }
    store_handover(world, actor, false);
    world.send_interrupt(PlayerSlot(argument), FORCE_VIEW);
    world.main_release_pod(false);
    let player = world.main_player();
    world.send_interrupt(player, REAPPLY_CAMERA);
    Some(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_placed_variants_ask_for_ten_and_twenty_statues() {
        assert_eq!(
            statue_params(0),
            StatueDoorParams {
                statues: 10,
                shot: 0
            }
        );
        assert_eq!(
            statue_params(1),
            StatueDoorParams {
                statues: 20,
                shot: 2
            }
        );
    }

    #[test]
    #[should_panic(expected = "the statue door's variant 2 is not one of the two placed")]
    fn another_variant_is_a_panic() {
        statue_params(2);
    }

    #[test]
    fn the_handover_is_the_top_byte_of_the_options() {
        assert!(handover_is_set(FIRST_PERSON_HANDOVER));
        assert!(handover_is_set(DoorOptions(0x0100_1234)));
        assert!(!handover_is_set(DoorOptions(0x0200_0000)));
        assert!(!handover_is_set(DoorOptions(0x0001_0000)));
        assert!(!handover_is_set(DoorOptions(0x8100_0000)));
    }
}
