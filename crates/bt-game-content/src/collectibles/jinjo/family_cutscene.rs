//! The controller of the Jinjo family's return (`overlays/ch/jinjovillagecamera1.c`, overlay
//! `chjinjovillagecamera1`, 6 functions): the actor that runs the cutscene of a completed family. In Jinjo Village
//! it frames the family's house with a camera pod; in a family's house it frames the house, speaks the thank-you
//! dialog, makes the returning Jinjos appear and ends the cutscene. It lives beside the Jinjo ([`super`]),
//! whose tables it reads.
//!
//! | Original | Rust |
//! |---|---|
//! | `chjinjovillagecamera1_entrypoint_0` | [`family_cutscene_entry`], [`family_cutscene_info`] |
//! | `func_80800000_chjinjovillagecamera1` | [`on_dialog_reply`] |
//! | `func_80800078_chjinjovillagecamera1` | [`on_message`] |
//! | `func_808002BC_chjinjovillagecamera1` | [`show_family_house`] |
//! | `func_80800310_chjinjovillagecamera1` | [`first_update`] |
//! | `func_808003C0_chjinjovillagecamera1` | [`update`] |
//!
//! # Equivalence decisions
//!
//! - **\[A\]** The three tables of the overlay are indexed by the family the flag `0x6D0` holds (0 to 8; the
//!   tables have twelve rows). A family past the rows stops the port where the original reads what follows the
//!   table. The second table (the house's shots) is zero in every row.
//! - **\[D\]** `func_80800310_chjinjovillagecamera1` is declared `int` and returns nothing;
//!   `func_808002BC_chjinjovillagecamera1` takes an argument the original never reads.
//! - **\[E\]** The dialog reply's two halves are the message's argument's high and low half words (the original
//!   reads two `s16` from the argument's memory).

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

use super::shared::JinjoServices;
use super::{
    JINJO_APPEAR, JINJO_VILLAGE, LAST_FAMILY_BITS, LAST_FAMILY_FLAG, RETURN_CUTSCENE,
    VILLAGE_JINJO, award_family_jiggy, family_character, family_of_map, map_of_family,
};
use crate::collectibles::jiggy::shared::follow_path_hook;
use crate::collectibles::pickups::shared::kind_entry;

/// The actor id of the controller.
pub const FAMILY_CUTSCENE: ActorId = ActorId(0x48E);

/// The overlay `chjinjovillagecamera1`'s place in the overlay table.
const OVERLAY: u16 = 515;

/// Where the descriptor lies (`D_80800494_chjinjovillagecamera1`).
const DESCRIPTOR: u32 = 0x8080_0494;

/// The flags the controller reads and sets: the family's complete (first thanks), the first visit and the
/// thanks that were given.
const FAMILY_COMPLETE_FLAG: GameFlag = GameFlag(0x39E);
const FIRST_VISIT_FLAG: GameFlag = GameFlag(0x43C);
const THANKS_GIVEN_FLAG: GameFlag = GameFlag(0x43D);

/// The animation the controller plays while it speaks, the timers of the two states it waits in.
const SPEAK: AnimationIndex = AnimationIndex(2);
const WAIT: AnimationIndex = AnimationIndex(3);
const SPEAK_TIME: f32 = 1.5;
const WAIT_TIME: f32 = 2.5;

/// The states of the update.
const SPEAKING: u32 = 2;
const WAITING: u32 = 3;

/// The dialogs of the thank-you: the one that says the family is complete, the one that says it is not, the two
/// of a first thanks (the first family has its own).
const COMPLETE_DIALOG: i32 = 0x1524;
const INCOMPLETE_DIALOG: i32 = 0x1522;
const THANKS_DIALOG: i32 = 0x1523;
const FIRST_FAMILY_THANKS_DIALOG: i32 = 0x1565;
/// The options of the dialogs.
const DIALOG_OPTIONS: u32 = 4;

/// The pod's flags: in the village, in a house.
const VILLAGE_POD: PodFlags = PodFlags(0x810);
const HOUSE_POD: PodFlags = PodFlags(0x2830);

/// The map part that is hidden when a family's house is shown, and the fanfare's theme phase.
const HIDDEN_PART: i32 = 9;
const FANFARE_PHASE: u32 = 0x12;

/// The reply of a message that was handled and asks the sender to go on.
const GO_ON: i32 = 3;

/// The ROM content of the controller's overlay: three byte tables, one row per family (twelve rows).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FamilyCutsceneData {
    /// The camera shot of each family's house, seen from Jinjo Village (`D_80800470_chjinjovillagecamera1`).
    pub village_shots: [u8; 12],
    /// The camera shot in each family's house (`D_8080047C_chjinjovillagecamera1`; every row is 0).
    pub house_shots: [u8; 12],
    /// The part of the map each family's house is (`D_80800488_chjinjovillagecamera1`).
    pub map_parts: [u8; 12],
}

/// `func_80800000_chjinjovillagecamera1`: the reply to the dialog: the dialog that closes the visit ends the
/// cutscene; the other thanks make the controller speak and wait 1.5 seconds.
#[doc(alias = "func_80800000_chjinjovillagecamera1")]
pub fn on_dialog_reply<W: JinjoServices>(world: &mut W, actor: ActorIndex, dialog: i32, _: i32) {
    match dialog {
        INCOMPLETE_DIALOG => world.end_cutscene(),
        THANKS_DIALOG | COMPLETE_DIALOG | FIRST_FAMILY_THANKS_DIALOG => {
            world.start_state(actor, SPEAK);
            world.actors_mut().get_mut(actor).timer = SPEAK_TIME;
        }
        _ => {}
    }
}

/// The family that was completed last, from the flags' counter.
fn last_family<W: JinjoServices>(world: &mut W) -> usize {
    world.progress_counter(LAST_FAMILY_FLAG, LAST_FAMILY_BITS) as usize
}

/// `func_80800078_chjinjovillagecamera1`: the message hook: the end of a shot (0xB) starts the cutscene in the
/// family's house, or, in a house, sets the flag of a family that is complete; the loaded map (0x49) frames the
/// shot and speaks the thanks; the dialog's end (0x2E) is the reply.
///
/// # Panics
///
/// If the flag holds a family past the tables' twelve rows, and as [`family_character`].
#[doc(alias = "func_80800078_chjinjovillagecamera1")]
pub fn on_message<W: JinjoServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT_END => {
            let family = last_family(world);
            if world.current_map() == JINJO_VILLAGE {
                let house = map_of_family(&world.content().collectibles.jinjo, family as u32);
                let return_map = world.cutscene_return_map();
                world.start_cutscene_keeping_music(
                    MapId(house as u16),
                    Some(return_map),
                    Some(RETURN_CUTSCENE),
                );
                return GO_ON;
            }
            let row = world.content().collectibles.family_cutscene.house_shots[family];
            if argument == i32::from(row) {
                world.set_progress_flag(FAMILY_COMPLETE_FLAG);
            }
            GO_ON
        }
        Message::MAP_LOADED => {
            let family = last_family(world);
            if !world.cutscene_runs(RETURN_CUTSCENE) {
                return 0;
            }
            let marker = world.actors().get(actor).marker;
            if world.current_map() == JINJO_VILLAGE {
                let shot = world.content().collectibles.family_cutscene.village_shots[family];
                world.main_enter_pod_with_node_camera(marker, None, i32::from(shot), VILLAGE_POD);
            } else {
                let shot = world.content().collectibles.family_cutscene.house_shots[family];
                world.main_enter_pod_with_node_camera(marker, None, i32::from(shot), HOUSE_POD);
                if !world.replace_progress_flag(FIRST_VISIT_FLAG, true) {
                    let found = world.jinjos_found(family as u32);
                    let total = world.jinjos_total(family as u32);
                    let character =
                        family_character(&world.content().collectibles.jinjo, family as u32);
                    if total == found {
                        world.set_progress_flag(THANKS_GIVEN_FLAG);
                        world.start_talk(
                            marker,
                            COMPLETE_DIALOG as u32,
                            DIALOG_OPTIONS,
                            None,
                            character,
                        );
                    } else {
                        world.start_talk(
                            marker,
                            INCOMPLETE_DIALOG as u32,
                            DIALOG_OPTIONS,
                            None,
                            character,
                        );
                    }
                } else if !world.replace_progress_flag(THANKS_GIVEN_FLAG, true) {
                    let dialog = if family == 0 {
                        FIRST_FAMILY_THANKS_DIALOG
                    } else {
                        THANKS_DIALOG
                    };
                    let character =
                        family_character(&world.content().collectibles.jinjo, family as u32);
                    world.start_talk(marker, dialog as u32, DIALOG_OPTIONS, None, character);
                }
            }
            1
        }
        Message::DIALOG_ENDED => {
            on_dialog_reply(world, actor, argument >> 16, i32::from(argument as i16));
            1
        }
        _ => 0,
    }
}

/// `func_808002BC_chjinjovillagecamera1`: shows the house of the current map's family and hides the other part
/// of the map (nothing for a map that is no house).
///
/// # Panics
///
/// If the family is past the table's twelve rows.
#[doc(alias = "func_808002BC_chjinjovillagecamera1")]
pub fn show_family_house<W: JinjoServices>(world: &mut W) {
    let family = family_of_map(world, None);
    if family != -1 {
        world.set_map_part(HIDDEN_PART, 0);
        let part = world.content().collectibles.family_cutscene.map_parts[family as usize];
        world.set_map_part(i32::from(part), 1);
    }
}

/// `func_80800310_chjinjovillagecamera1`: the first update: the house is shown; in a house, a cutscene that is
/// running makes the village Jinjos appear (while the family is not complete, or at its first Jinjo) and one that
/// is not, with the family complete, plays the fanfare.
#[doc(alias = "func_80800310_chjinjovillagecamera1")]
pub fn first_update<W: JinjoServices>(world: &mut W, _actor: ActorIndex) {
    show_family_house(world);
    if world.current_map() != JINJO_VILLAGE {
        let family = i32::from(family_of_map(world, None)) as u32;
        let found = world.jinjos_found(family);
        let total = world.jinjos_total(family);
        let all_returned = found == total;
        if world.cutscene_runs(RETURN_CUTSCENE) {
            if !all_returned || total == 1 {
                send_to_actor_id(world, i32::from(VILLAGE_JINJO.0), JINJO_APPEAR, 0);
            }
        } else if all_returned {
            world.set_theme_phase(FANFARE_PHASE);
        }
    }
}

/// `func_808003C0_chjinjovillagecamera1`: the update: the speaking state, once its time has run out, gives the
/// family's jiggy and waits 2.5 seconds, and the waiting state, once its time has run out, ends the cutscene.
#[doc(alias = "func_808003C0_chjinjovillagecamera1")]
pub fn update<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        SPEAKING => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out {
                let family = i32::from(family_of_map(world, None)) as u32;
                award_family_jiggy(world, family, false);
                world.start_state(actor, WAIT);
                world.actors_mut().get_mut(actor).timer = WAIT_TIME;
            }
        }
        WAITING => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out {
                world.end_cutscene();
            }
        }
        _ => {}
    }
}

/// The controller's descriptor entry's hooks: the first update, the update, the path follower and the message
/// hook (the draw is the build's generic one).
pub fn family_cutscene_info<W: JinjoServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FAMILY_CUTSCENE,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chjinjovillagecamera1_entrypoint_0`: the controller's entry of the family's list.
#[doc(alias = "chjinjovillagecamera1_entrypoint_0")]
pub fn family_cutscene_entry<W: JinjoServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, family_cutscene_info::<W>)
}
