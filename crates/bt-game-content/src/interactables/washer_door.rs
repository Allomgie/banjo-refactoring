//! The door of Grunty Industries that only the washing machine can open
//! (`overlays/ch/factory/btwmdoor.c`, overlay `chfactorybtwmdoor`): it slides open when the
//! washing machine comes near and stays shut for anyone else, and Mr. Tannoy comments on the
//! first approach of each.
//!
//! The door runs its own state machine over the actor's state number ([`WASHER_RESTING`],
//! [`WASHER_OPENING`], [`WASHER_CLOSING`]); its timer is how far it is open, in seconds from 0
//! (shut) to [`OPEN_SECONDS`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorybtwmdoor_entrypoint_0` | [`washer_door_info`] |
//! | `func_80800000_chfactorybtwmdoor` | [`washer_door_first_update`] |
//! | `func_80800068_chfactorybtwmdoor` | [`washer_door_update`], [`washer_finish_slide`] |
//!
//! - **\[D\] The door's two tests of "closed" and "open"** are exact comparisons of its timer with
//!   its two ends, as the original's.

use super::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::world::environments::grunty_industries::tannoy;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::{ActorIndex, MarkerId};
use bt_game_core::actors::player::{PlayerSlot, TransformationId, TransformationMask};

use super::door::DoorWorld;

/// The overlay `chfactorybtwmdoor`'s place in the overlay table.
pub const OVERLAY: u16 = 580;
/// Where the descriptor lies: `D_80800344_chfactorybtwmdoor`.
pub const WASHER_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0344);
/// The actor id of the door.
pub const WASHER_DOOR: ActorId = ActorId(0x3F7);

/// What the door asks of the game besides the door library's bundle: one method per callee whose
/// port item's bound lies outside it (rule 19a).
pub trait WasherDoorServices: DoorWorld {
    /// The height of the actor's model, scaled (`func_80103EF4`; `scaled_model_height`,
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// Whether the main player is in the actor's territory (`func_8010C500`; `player_in_territory`,
    /// `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;

    /// The main player's slot (`func_800F54E4`; `Roster::main`, bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;

    /// Starts a dialog with the camera looking at a point; the dialog system's answer
    /// (`_subaddiedialog_entrypoint_11`; `talk::start_dialog`, `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
}

/// The door's states: resting, opening, closing (the animations the door starts are numbered like
/// the states).
pub const WASHER_RESTING: AnimationIndex = AnimationIndex(1);
pub const WASHER_OPENING: AnimationIndex = AnimationIndex(2);
pub const WASHER_CLOSING: AnimationIndex = AnimationIndex(3);

/// The seconds of a motion: the timer's value of the open door.
pub const OPEN_SECONDS: f32 = 3.0;
/// The seconds between two looks at the player.
const LOOK_SECONDS: f32 = 0.5;
/// The dialogs: what the door says to the washing machine and to another form, their options and
/// argument.
const WASHER_TEXT: u32 = 0x1336;
const OTHER_TEXT: u32 = 0x1335;
const DIALOG_OPTIONS: u32 = 7;
const DIALOG_ARGUMENT: i16 = 0xA3;

/// The door's local block: the seconds to the next look at the player (word 3 of the actor's
/// words) and the height of the shut door (word 7).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WasherDoor {
    /// +0x0C.
    pub look_timer: f32,
    /// +0x1C. The height of the door's position as it was placed.
    pub closed_height: f32,
}

impl KindState for WasherDoor {}

/// The door's ROM content: its three sounds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WasherDoorData {
    /// `D_80800320_chfactorybtwmdoor`: the loop sound while the door moves.
    pub moving_loop: SoundDesc,
    /// `D_8080032C_chfactorybtwmdoor`: the sound when a motion ends.
    pub finished_sound: SoundDesc,
    /// `D_80800338_chfactorybtwmdoor`: the sound when a motion starts.
    pub start_sound: SoundDesc,
}

/// The kinds of the module with the actor id each is registered under.
pub fn washer_door_kinds<W: WasherDoorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        WASHER_DOOR,
        KindEntry {
            data: WASHER_DOOR_DATA,
            info: washer_door_info::<W>,
        },
    )]
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chfactorybtwmdoor_entrypoint_0")]
pub fn washer_door_info<W: WasherDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(washer_door_update::<W> as ActorHook<W>),
        first_update: Some(washer_door_first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The transformations the door opens for: the washing machine.
fn washing_machine() -> TransformationMask {
    TransformationId::WASHING_MACHINE.mask()
}

/// Whether the main player is the washing machine.
fn player_is_washing_machine<W: WasherDoorServices>(world: &mut W) -> bool {
    let player = world.main_player();
    world.has_transformation_in(player, washing_machine())
}

/// The door keeps the height it was placed at. It starts open when the washing machine is
/// already in its territory, shut otherwise.
#[doc(alias = "func_80800000_chfactorybtwmdoor")]
pub fn washer_door_first_update<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    let height = world.actors().get(actor).position.y;
    local_mut::<W, WasherDoor>(world, actor).closed_height = height;
    let open = world.player_in_territory(actor) && player_is_washing_machine(world);
    world.actors_mut().get_mut(actor).timer = if open { OPEN_SECONDS } else { 0.0 };
}

/// The end of both motions: the next look is half a second away, the loop sound stops, the sound
/// of the end plays and the door rests.
pub fn washer_finish_slide<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    local_mut::<W, WasherDoor>(world, actor).look_timer = LOOK_SECONDS;
    stop_loop_sound(world, actor);
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.washer_door.finished_sound;
    play_one_shot(world, actor, Some(&position), sound);
    start_animation(world, actor, WASHER_RESTING);
}

/// Plays the sound that starts a motion.
fn play_start_sound<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.washer_door.start_sound;
    play_one_shot(world, actor, Some(&position), sound);
}

/// Keeps the loop sound of a motion going.
fn update_moving_loop<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.washer_door.moving_loop;
    update_loop_sound(world, actor, &position, true, sound);
}

/// Says a line to the player the door has noticed.
fn say<W: WasherDoorServices>(world: &mut W, actor: ActorIndex, text: u32) {
    let owner = world.actors().get(actor).marker;
    let position = world.actors().get(actor).position;
    world.start_dialog(owner, text, DIALOG_OPTIONS, &position, DIALOG_ARGUMENT);
    tannoy::announce(world);
}

/// Resting, the door looks at the player every half second: for the washing machine in its
/// territory it says its line once, plays the start sound and opens; for another form it says
/// the other line once; with nobody to open for, an open door closes. Opening counts the timer
/// up to 3 seconds and closing counts it down to 0; both end with [`washer_finish_slide`]. The
/// height follows the timer in every state.
#[doc(alias = "func_80800068_chfactorybtwmdoor")]
pub fn washer_door_update<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        WASHER_RESTING => {
            let mut look = local::<W, WasherDoor>(world, actor).look_timer;
            let looked = world.frame_time().step_timer_or_expire(&mut look);
            local_mut::<W, WasherDoor>(world, actor).look_timer =
                if looked { LOOK_SECONDS } else { look };
            if looked {
                look_at_player(world, actor);
            }
        }
        WASHER_OPENING => {
            let mut timer = world.actors().get(actor).timer;
            let open = world
                .frame_time()
                .count_up_to_limit(&mut timer, OPEN_SECONDS);
            world.actors_mut().get_mut(actor).timer = timer;
            if open {
                washer_finish_slide(world, actor);
            } else {
                update_moving_loop(world, actor);
            }
        }
        WASHER_CLOSING => {
            let mut timer = world.actors().get(actor).timer;
            let shut = world.frame_time().step_timer_or_expire(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if shut {
                washer_finish_slide(world, actor);
            } else {
                update_moving_loop(world, actor);
            }
        }
        _ => {}
    }
    let height = world.scaled_model_height(actor);
    let timer = world.actors().get(actor).timer;
    let closed = local::<W, WasherDoor>(world, actor).closed_height;
    world.actors_mut().get_mut(actor).position.y =
        closed + remap_clamped(timer, 0.0, OPEN_SECONDS, 0.0, height);
}

/// What the resting door does when it looks at the player: the territory and the form are asked
/// again for the closing, as the original does.
fn look_at_player<W: WasherDoorServices>(world: &mut W, actor: ActorIndex) {
    if world.player_in_territory(actor) && world.actors().get(actor).timer != OPEN_SECONDS {
        if player_is_washing_machine(world) {
            if !world.actors().get(actor).behaviour.talk_latched() {
                say(world, actor, WASHER_TEXT);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .behaviour
                    .set_talk_latched(true);
            }
            play_start_sound(world, actor);
            start_animation(world, actor, WASHER_OPENING);
        } else if !world.actors().get(actor).behaviour.kind_behaviour_bit_29() {
            say(world, actor, OTHER_TEXT);
            world
                .actors_mut()
                .get_mut(actor)
                .behaviour
                .set_kind_behaviour_bit_29(true);
        }
    } else if (!world.player_in_territory(actor) || !player_is_washing_machine(world))
        && world.actors().get(actor).timer != 0.0
    {
        play_start_sound(world, actor);
        start_animation(world, actor, WASHER_CLOSING);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_door_opens_for_the_washing_machines_bit() {
        assert_eq!(washing_machine(), TransformationMask(0x40));
    }
}
