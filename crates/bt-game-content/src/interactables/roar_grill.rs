//! The grill in Terrydactyland that opens when the T-Rex roars the right roars at it
//! (`overlays/ch/dino/roargrill.c`, overlay `chdinoroargrill`, 4 functions).
//!
//! The grill waits for the small T-Rex's short and long roars ([`Message::SMALL_ROAR_SHORT`],
//! [`Message::SMALL_ROAR_LONG`]) in the order of a table. A wrong roar starts the sequence over;
//! the last right one plays a jingle and, with the sequence done, the grill's update opens it
//! as a sliding door under a camera shot. The shot's end sets the grill's flag and removes it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinoroargrill_entrypoint_0` | [`info`] |
//! | `func_80800000_chdinoroargrill` | [`first_update`] |
//! | `func_80800028_chdinoroargrill` | [`update`] |
//! | `func_80800124_chdinoroargrill` | [`on_message`] |
//!
//! - **\[D\] The services are one narrow trait.** [`RoarGrillServices`] adds, to the breakables'
//!   [`BreakServices`], the callees whose port items are bound by more than the framework: the
//!   animation start, the jingle and the door library's steps.
//! - **\[D\] The step is a float.** The original keeps the position in the sequence as a float
//!   in its local block and truncates it to an index; the port keeps the float so the block's
//!   bytes agree.
//! - **\[G\] A step beyond the table panics** (the original reads beside it); the step only
//!   advances past an entry that is not the end mark, so play never gets there.

use super::breakables::BreakServices;
use crate::interactables::door::{DoorOptions, DoorStart};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_game_core::actors::framework::KindDataRef;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::squared_distance_to_player;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The overlay `chdinoroargrill`'s place in the overlay table.
pub const OVERLAY: u16 = 524;
/// The descriptor of the roar grill (`D_80800258_chdinoroargrill`).
pub const ROAR_GRILL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0258);
/// The grill's actor id.
pub const ROAR_GRILL: ActorId = ActorId(0x4A2);

/// The flag set when the grill is open.
pub const OPENED: GameFlag = GameFlag(0xA22);
/// The camera node of the shot that shows the grill open, and the message that ends the shot.
pub const OPENING_SHOT: i32 = 0x4C;
/// The pod's options of the shot.
const SHOT_OPTIONS: PodFlags = PodFlags(0x810);
/// The animation the grill opens with, and the seconds the opening takes.
const OPENING: AnimationIndex = AnimationIndex(3);
const OPENING_SECONDS: f32 = 1.9;
/// The door the grill slides up as: yaw, pitch, and the distance per unit of scale.
const SLIDE_YAW: f32 = 0.0;
const SLIDE_PITCH: f32 = 90.0;
const SLIDE_PER_SCALE: f32 = 170.0;
/// The door library's sound preset of the grill.
const SOUND_PRESET: usize = 14;
/// The music track of the jingle that says the roars were right, and its volume.
const JINGLE_TRACK: i32 = 0x10;
const JINGLE_VOLUME: i32 = -1;
/// The squared distance (in whole units) from which a half-done sequence is forgotten.
const FORGET_DISTANCE_SQUARED: i32 = 0xC5C11;

/// The grill's local block: how far the roars have come (word 4, a float used as an index).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoarGrill {
    /// Word 4: the place in the sequence.
    pub step: f32,
}

impl KindState for RoarGrill {}

/// The grill's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoarGrillData {
    /// `D_80800250_chdinoroargrill`: the roars in the order they must come (the messages'
    /// numbers), ended by 0.
    pub sequence: Vec<u8>,
}

/// What the grill reaches of the rest of the game besides the breakables' services: one method
/// per callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait RoarGrillServices: BreakServices {
    /// Starts the animation of a state (`func_80101FDC`; `playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Starts a track with a volume of its own (`func_800FC63C`; `MusicWorld::start_track_at`).
    fn start_track_at(&mut self, track: i32, volume: i32);

    /// Builds the actor as a sliding door (`_chdoormake_entrypoint_3`; `door::make_sliding`,
    /// `DoorWorld`).
    fn make_sliding(
        &mut self,
        actor: ActorIndex,
        yaw: f32,
        pitch: f32,
        distance: f32,
        options: DoorOptions,
        flag: Option<GameFlag>,
    ) -> DoorStart;

    /// Gives the door a sound preset (`_chdoormake_entrypoint_8`; `door::use_sound_preset`,
    /// `DoorWorld`).
    fn use_sound_preset(&mut self, actor: ActorIndex, preset: usize);

    /// The door library's update (`_chdoor_entrypoint_0`; `door::update`, `DoorWorld`).
    fn door_update(&mut self, actor: ActorIndex);
}

/// The kind of the unit with the actor id it is registered under.
pub fn roar_grill_kinds<W: RoarGrillServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(ROAR_GRILL, entry())]
}

/// The grill's entry for the registry.
pub fn entry<W: RoarGrillServices>() -> KindEntry<W> {
    KindEntry {
        data: ROAR_GRILL_DATA,
        info: info::<W>,
    }
}

/// The grill's descriptor: the hooks of this module.
#[doc(alias = "chdinoroargrill_entrypoint_0")]
pub fn info<W: RoarGrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The roar the sequence asks for next (0 for none: the sequence is done).
///
/// # Panics
///
/// If the step is beyond the table.
fn next_roar<W: RoarGrillServices>(world: &W, grill: ActorIndex) -> u8 {
    let step = local::<W, RoarGrill>(world, grill).step as usize;
    world.content().interactables.roar_grill.sequence[step]
}

/// The grill starts at the start of the sequence and in the default draw layer.
#[doc(alias = "func_80800000_chdinoroargrill")]
pub fn first_update<W: RoarGrillServices>(world: &mut W, grill: ActorIndex) {
    local_mut::<W, RoarGrill>(world, grill).step = 0.0;
    world.set_draw_layer(grill, DrawLayer::DEFAULT);
}

/// With the sequence done the grill opens, once, under its camera shot, and the door library
/// runs it; otherwise a player who has gone far away makes it forget the roars.
#[doc(alias = "func_80800028_chdinoroargrill")]
pub fn update<W: RoarGrillServices>(world: &mut W, grill: ActorIndex) {
    if next_roar(world, grill) == 0 {
        if !world.actors_mut().get_mut(grill).take_presentation_latch() {
            open(world, grill);
        }
        world.door_update(grill);
    } else if forgotten(squared_distance_to_player(world.framework(), grill)) {
        local_mut::<W, RoarGrill>(world, grill).step = 0.0;
    }
}

/// Whether the player is far enough away for a half-done sequence to be forgotten.
fn forgotten(distance_squared: i32) -> bool {
    distance_squared >= FORGET_DISTANCE_SQUARED
}

/// Starts the opening: the animation, its time, the camera shot, and the grill as a sliding door.
fn open<W: RoarGrillServices>(world: &mut W, grill: ActorIndex) {
    world.start_animation(grill, OPENING);
    let (marker, scale) = {
        let this = world.actors_mut().get_mut(grill);
        this.timer = OPENING_SECONDS;
        (this.marker, this.scale)
    };
    world.enter_pod_with_node_camera(marker, marker, OPENING_SHOT, SHOT_OPTIONS);
    let door = world.make_sliding(
        grill,
        SLIDE_YAW,
        SLIDE_PITCH,
        scale * SLIDE_PER_SCALE,
        DoorOptions::NONE,
        None,
    );
    if door.exists() {
        world.use_sound_preset(grill, SOUND_PRESET);
    }
}

/// The grill's messages: the shot's end opens it for good, a roar is checked against the
/// sequence, and an activation clears the grill's latch.
#[doc(alias = "func_80800124_chdinoroargrill")]
pub fn on_message<W: RoarGrillServices>(
    world: &mut W,
    grill: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT_END => {
            if argument == OPENING_SHOT {
                world.set_progress_flag(OPENED);
                world.mark_for_deletion(grill);
            }
            3
        }
        Message::SMALL_ROAR_SHORT | Message::SMALL_ROAR_LONG => {
            hear_roar(world, grill, message);
            1
        }
        Message::ACTIVATED => {
            world
                .actors_mut()
                .get_mut(grill)
                .presentation
                .set_kind_latch(false);
            1
        }
        _ => 0,
    }
}

/// A roar: the right one moves the sequence on (the last one plays the jingle), a wrong one starts
/// it over. A finished sequence takes no more.
fn hear_roar<W: RoarGrillServices>(world: &mut W, grill: ActorIndex, roar: Message) {
    let expected = next_roar(world, grill);
    if expected == 0 {
        return;
    }
    if i32::from(expected) == roar.0 {
        local_mut::<W, RoarGrill>(world, grill).step += 1.0;
        if next_roar(world, grill) == 0 {
            world.start_track_at(JINGLE_TRACK, JINGLE_VOLUME);
        }
    } else {
        local_mut::<W, RoarGrill>(world, grill).step = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grill's descriptor is the overlay's data at the original's address, and its numbers are the original's.
    #[test]
    fn the_descriptor_and_the_numbers_are_the_originals() {
        assert_eq!(ROAR_GRILL_DATA, kind_data(524, 0x8080_0258));
        assert_eq!(OVERLAY, 524);
        assert_eq!(JINGLE_VOLUME, -1);
        assert_eq!(FORGET_DISTANCE_SQUARED, 0xC5C11);
        assert_eq!(OPENING_SECONDS, 1.9);
    }

    /// A half-done sequence is forgotten from exactly the distance (the oracle's random distances never land on it).
    #[test]
    fn the_sequence_is_forgotten_from_the_distance_on() {
        assert!(!forgotten(FORGET_DISTANCE_SQUARED - 1));
        assert!(forgotten(FORGET_DISTANCE_SQUARED));
        assert!(forgotten(FORGET_DISTANCE_SQUARED + 1));
    }
}
