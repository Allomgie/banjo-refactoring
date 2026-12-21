//! The library of the door family (`overlays/ch/door.c` and
//! `overlays/ch/doormake.c`): the state machine that moves a door between
//! two poses, and the builders that fill its state.
//!
//! About thirty kinds of the game are doors, gates and grills that share it.
//! A kind builds its door in its first update with one of the builders
//! ([`make_sliding`]) and the setters that follow it, and names the
//! library's hooks ([`update`], [`on_message`]) in its descriptor. The door's
//! state is data block 0 of its actor ([`Door`]); the state number of the
//! actor is the door's state ([`CLOSED`] to [`AWAITING_CLOSING_SHOT`]).
//!
//! This module holds the types and the library's bundle of services
//! ([`DoorWorld`]); [`build`] has the builders and [`run`] the hooks.
//!
//! Equivalence decisions:
//! - The original zeroes the delay of the block around the call that starts
//!   the next motion when a player goes through the door, and restores it
//!   afterwards (`func_808009F4`). The entry actions of the state it enters
//!   read the delay (the shot of the opening starts at once when the delay is
//!   0), so the port zeroes and restores the field as the original does (the
//!   plan preferred a parameter; the entry actions rule it out).
//! - The message hook's `0x49` tests the cutscene ids of both events against
//!   `-1`, which a byte never equals: the tests are true always, and the
//!   cutscene is asked for the id 0 too.

pub mod build;
pub mod run;

use bt_core::math::vec3::ShortVec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::model_draw::DrawWorld;
use bt_game_core::actors::framework::resources::ResourceWorld;
use bt_game_core::actors::framework::world::{AnimationWorld, EngineWorld, MusicWorld, SoundWorld};
use bt_game_core::actors::framework::{ActorWorld, KindState};
use bt_game_core::actors::player::api::PlayerWorld;
use bt_game_core::actors::player::input::rumble::RumbleChannels;
use bt_game_core::subsystems::camera::CameraWorld;
use bt_game_core::subsystems::cutscene::CutsceneWorld;
use bt_game_core::subsystems::paths::registry::PathsEnv;
use bt_game_core::subsystems::physics::deflect::DeflectWorld;
use bt_game_core::subsystems::progress::{GameFlag, ProgressWorld};
use bt_game_core::world::manager::ManagerWorld;
use bt_game_core::world::scene::SceneWorld;
use bt_game_core::world::spatial::SpatialWorld;
use bt_game_core::world::triggers::TriggerWorld;

use crate::state::ContentWorld;

pub use build::{
    make_fading, make_pitch, make_rolling, make_sliding, make_yaw, set_close_delay, set_event,
    set_event_cutscene, set_event_flag, set_event_mark, set_move_time, set_open_delay,
    use_sound_preset,
};
pub use run::{on_message, update};

/// The door's messages: module constants, since 0x07 and 0x08 have other
/// meanings in other kinds. The two that end a motion are the framework's
/// ([`Message::DOOR_OPENED`], [`Message::DOOR_CLOSED`]).
///
/// [`Message::DOOR_OPENED`]: bt_game_core::actors::framework::Message::DOOR_OPENED
/// [`Message::DOOR_CLOSED`]: bt_game_core::actors::framework::Message::DOOR_CLOSED
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// Opens the door; the argument, if the door has no time to move yet, is
    /// the seconds a motion takes.
    pub const OPEN: Message = Message(0x07);
    /// Closes the door, if it closes at all.
    pub const CLOSE: Message = Message(0x08);
}

/// The door's state: data block 0 of its actor (0x48 bytes).
///
/// The two poses share seven words that the motion gives different views of
/// ([`Door::open_angle`] and the others): a member of the family reads the
/// word its motion does not use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Door {
    /// +0x00. The options, as the builder got them.
    pub options: DoorOptions,
    /// +0x04. The game flag the door follows; the original keeps -1 for none.
    pub flag: Option<GameFlag>,
    /// +0x08, the byte's top six bits. How the door moves.
    pub motion: DoorMotion,
    /// +0x08, bit 1 of the byte. A message asked the running motion to turn
    /// round when it ends.
    pub reverse_pending: bool,
    /// +0x0A. The time of a motion in 1/256 s.
    pub move_time: i16,
    /// +0x0C. The delay before the door opens, in 1/256 s.
    pub open_delay: i16,
    /// +0x0E. The delay before the door closes, in 1/256 s.
    pub close_delay: i16,
    /// +0x10 to +0x1D. The two poses, shared by the motions.
    pub pose: [i16; 7],
    /// +0x1E and +0x26. What goes with the opening (0) and the closing (1).
    pub events: [DoorEvent; 2],
    /// +0x2E. The sound that loops while the door moves.
    pub loop_sound: DoorLoopSound,
    /// +0x34. The sound at the start of a motion.
    pub start_sound: DoorCueSound,
    /// +0x3E. The sound shortly before the end of a motion.
    pub end_sound: DoorCueSound,
}

impl KindState for Door {}

impl Door {
    /// The time of a motion that a builder sets, in 1/256 s (two seconds).
    pub const DEFAULT_MOVE_TIME: i16 = 0x200;

    /// The yaw or pitch the open door turns to, in whole degrees (`pose[0]`;
    /// the turning doors).
    pub fn open_angle(&self) -> i16 {
        self.pose[0]
    }

    /// The yaw or pitch of the closed door in whole degrees (`pose[1]`; the
    /// turning doors).
    pub fn closed_angle(&self) -> i16 {
        self.pose[1]
    }

    /// Where the closed door stands, in whole units (`pose[0..3]`; the
    /// sliding doors).
    pub fn closed_position(&self) -> ShortVec3 {
        ShortVec3 {
            x: self.pose[0],
            y: self.pose[1],
            z: self.pose[2],
        }
    }

    /// Where the open door stands, in whole units (`pose[3..6]`; the sliding
    /// doors).
    pub fn open_position(&self) -> ShortVec3 {
        ShortVec3 {
            x: self.pose[3],
            y: self.pose[4],
            z: self.pose[5],
        }
    }

    /// The roll of the open door in 1/256 degree (`pose[6]`; the rolling
    /// doors).
    pub fn open_roll(&self) -> i16 {
        self.pose[6]
    }
}

/// The door's options (the word at +0x00): the sum of the bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorOptions(pub u32);

impl DoorOptions {
    /// No option.
    pub const NONE: DoorOptions = DoorOptions(0);
    /// The door is deleted once it is open (also when it is built open).
    pub const DELETE_WHEN_OPEN: DoorOptions = DoorOptions(0x1);
    /// The door closes again, on a message, a cutscene or its flag.
    pub const CLOSES: DoorOptions = DoorOptions(0x2);
    /// The door opens and closes with its game flag; it stays active.
    pub const FOLLOWS_FLAG: DoorOptions = DoorOptions(0x4);
    /// The door stays active when it rests.
    pub const STAYS_ACTIVE: DoorOptions = DoorOptions(0x8);
    /// The flag is set while the door is closed.
    pub const FLAG_MEANS_CLOSED: DoorOptions = DoorOptions(0x10);
    /// The door does not write its flag.
    pub const KEEPS_FLAG: DoorOptions = DoorOptions(0x20);
    /// A jingle plays when the door opens.
    pub const OPENING_JINGLE: DoorOptions = DoorOptions(0x40);
    /// A shot is shown once only, as its flag says.
    pub const SHOT_ONCE: DoorOptions = DoorOptions(0x80);
    /// The camera shakes and the pad rumbles when the door shuts.
    pub const SHAKES_WHEN_SHUT: DoorOptions = DoorOptions(0x100);
    /// A player that goes through the door makes it open or turn round.
    pub const PLAYER_PASSES: DoorOptions = DoorOptions(0x200);
    /// The open door closes at once.
    pub const CLOSES_AT_ONCE: DoorOptions = DoorOptions(0x400);
    /// The door's prop is solid while it is closed.
    pub const SOLID_PROP: DoorOptions = DoorOptions(0x800);
    /// A jingle plays when the door closes.
    pub const CLOSING_JINGLE: DoorOptions = DoorOptions(0x1000);
    /// The door is hidden while it is open.
    pub const HIDDEN_WHEN_OPEN: DoorOptions = DoorOptions(0x2000);
    /// A motion waits for the camera's shot of its event.
    pub const WAITS_FOR_SHOT: DoorOptions = DoorOptions(0x4000);
    /// The door pushes the players out of its box while it moves.
    pub const PUSHES_OUT: DoorOptions = DoorOptions(0x1_0000);

    /// Whether every bit of `options` is set.
    pub const fn has(self, options: DoorOptions) -> bool {
        self.0 & options.0 == options.0
    }

    /// The two words together.
    pub const fn with(self, options: DoorOptions) -> DoorOptions {
        DoorOptions(self.0 | options.0)
    }
}

/// How a door moves (the six bits at +0x08): a number the builder stores,
/// and that other numbers than the five named ones have no motion for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorMotion(pub u8);

impl DoorMotion {
    /// Turns about the yaw.
    pub const YAW: DoorMotion = DoorMotion(1);
    /// Slides along a line.
    pub const SLIDE: DoorMotion = DoorMotion(2);
    /// Turns about the pitch.
    pub const PITCH: DoorMotion = DoorMotion(3);
    /// Slides along a line and rolls on its radius.
    pub const ROLL: DoorMotion = DoorMotion(4);
    /// Fades.
    pub const FADE: DoorMotion = DoorMotion(5);
}

/// What a builder answers (the original's 0, 1 and 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorStart {
    /// The door is open at its build and deletes itself (0).
    Deleted,
    /// The door starts closed (1).
    Closed,
    /// The door starts open (2).
    Open,
}

impl DoorStart {
    /// Whether the door exists: the members' test of the builder's result.
    pub fn exists(self) -> bool {
        self != DoorStart::Deleted
    }
}

/// One of the door's two event records (8 bytes at +0x1E + 8 * index): the
/// camera shot and the cutscene that go with a motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorEvent {
    /// +0. The flags the shot is started with, passed on zero-extended.
    pub shot_options: u16,
    /// +2. The cutscene whose running step starts the motion; 0 for none.
    pub cutscene: u8,
    /// +3. The camera's shot.
    pub shot: u8,
    /// +4, bit 15. Whether the record has a shot.
    pub armed: bool,
    /// +4, bits 14..0. The flag that says the shot was shown; 0 stands for
    /// none when a shot starts, and is the flag 0 when the door asks whether
    /// to wait for the shot.
    pub shown_flag: GameFlag,
    /// +6. The mark the running shot is asked about (`main_node_camera_passed`),
    /// in 1/256 s.
    pub mark: i16,
}

/// The loop sound's three values (+0x2E): a sound of the sound script, a
/// volume and a pitch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorLoopSound {
    /// The sound; 0 for none.
    pub sound: i16,
    /// The volume.
    pub volume: i16,
    /// The pitch in 1/256.
    pub pitch: i16,
}

/// A sound at the start or near the end of a motion (+0x34, +0x3E): the two
/// words of the ROM row that say for which direction it plays, then the
/// sound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorCueSound {
    /// Not 0: plays when the door opens (a word of the ROM row, only tested).
    pub on_opening: i16,
    /// Not 0: plays when the door closes.
    pub on_closing: i16,
    /// The sound; 0 for none.
    pub sound: i16,
    /// The volume.
    pub volume: i16,
    /// The pitch in 1/256.
    pub pitch: i16,
}

impl DoorCueSound {
    /// Whether the sound plays for the direction: it has a sound and the
    /// direction's word is set.
    pub fn plays(&self, opening: bool) -> bool {
        self.sound != 0
            && if opening {
                self.on_opening != 0
            } else {
                self.on_closing != 0
            }
    }
}

/// One preset of a door's sounds: a row of each of the three tables of the
/// builders' data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DoorSounds {
    /// The loop sound.
    pub loop_sound: DoorLoopSound,
    /// The sound at the start of a motion.
    pub start_sound: DoorCueSound,
    /// The sound near the end of a motion.
    pub end_sound: DoorCueSound,
}

/// The library's ROM content (`Content::interactables.door`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DoorData {
    /// `D_808009A0`, `D_80800A0C` and `D_80800AC0` of `ch/doormake.c`, row by
    /// row (the third table has one row more, which no preset reaches).
    pub sound_presets: Vec<DoorSounds>,
    /// `D_808015B0_chdoor`: the script all of a door's sounds run.
    pub sound_script: SoundDesc,
}

/// The door is closed (state 1).
pub const CLOSED: AnimationIndex = AnimationIndex(1);
/// The delay before the door opens runs (state 2).
pub const OPEN_DELAY: AnimationIndex = AnimationIndex(2);
/// The door opens (state 3).
pub const OPENING: AnimationIndex = AnimationIndex(3);
/// The door is open (state 4).
pub const OPEN: AnimationIndex = AnimationIndex(4);
/// The delay before the door closes runs (state 5).
pub const CLOSE_DELAY: AnimationIndex = AnimationIndex(5);
/// The door closes (state 6).
pub const CLOSING: AnimationIndex = AnimationIndex(6);
/// The opening waits for the camera's shot (state 7).
pub const AWAITING_OPENING_SHOT: AnimationIndex = AnimationIndex(7);
/// The closing waits for the camera's shot (state 8).
pub const AWAITING_CLOSING_SHOT: AnimationIndex = AnimationIndex(8);

/// What the registration of a door's kind needs besides its functions: the standard hooks of the
/// descriptor (model draw, path follow) reach the draw, path and scene owners.
pub trait DoorKindsWorld: DoorWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld {}

impl<W: DoorWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld> DoorKindsWorld for W {}

/// What a door's functions need of the game: the bundle of the owner traits
/// they reach. Every world that has them is one.
pub trait DoorWorld:
    ActorWorld
    + AnimationWorld
    + ContentWorld
    + CameraWorld
    + CutsceneWorld
    + DeflectWorld
    + EngineWorld
    + MusicWorld
    + PlayerWorld
    + ProgressWorld
    + ResourceWorld
    + RumbleChannels
    + SoundWorld
    + SpatialWorld
    + TriggerWorld
{
}

impl<W> DoorWorld for W where
    W: ActorWorld
        + AnimationWorld
        + ContentWorld
        + CameraWorld
        + CutsceneWorld
        + DeflectWorld
        + EngineWorld
        + MusicWorld
        + PlayerWorld
        + ProgressWorld
        + ResourceWorld
        + RumbleChannels
        + SoundWorld
        + SpatialWorld
        + TriggerWorld
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zeroed_door_is_the_default() {
        let door = Door::default();
        assert_eq!(door.options, DoorOptions::NONE);
        assert_eq!(door.flag, None);
        assert_eq!(door.motion, DoorMotion(0));
        assert!(!door.reverse_pending);
        assert_eq!(door.pose, [0; 7]);
        assert_eq!(door.events, [DoorEvent::default(); 2]);
    }

    #[test]
    fn options_are_tested_as_a_whole_word() {
        let options = DoorOptions::CLOSES.with(DoorOptions::SHOT_ONCE);
        assert_eq!(options, DoorOptions(0x82));
        assert!(options.has(DoorOptions::CLOSES));
        assert!(options.has(options));
        assert!(!options.has(DoorOptions::CLOSES.with(DoorOptions::PUSHES_OUT)));
        assert!(options.has(DoorOptions::NONE));
    }

    #[test]
    fn the_pose_words_have_the_views_of_the_motions() {
        let door = Door {
            pose: [1, 2, 3, 4, 5, 6, 7],
            ..Door::default()
        };
        assert_eq!((door.open_angle(), door.closed_angle()), (1, 2));
        assert_eq!(door.closed_position(), ShortVec3 { x: 1, y: 2, z: 3 });
        assert_eq!(door.open_position(), ShortVec3 { x: 4, y: 5, z: 6 });
        assert_eq!(door.open_roll(), 7);
    }

    #[test]
    fn a_cue_sound_plays_for_the_direction_it_has_a_word_for() {
        let cue = DoorCueSound {
            on_opening: 1,
            on_closing: 0,
            sound: 5,
            ..DoorCueSound::default()
        };
        assert!(cue.plays(true));
        assert!(!cue.plays(false));
        let silent = DoorCueSound { sound: 0, ..cue };
        assert!(!silent.plays(true));
    }

    #[test]
    fn only_a_deleted_door_does_not_exist() {
        assert!(!DoorStart::Deleted.exists());
        assert!(DoorStart::Closed.exists());
        assert!(DoorStart::Open.exists());
    }
}
