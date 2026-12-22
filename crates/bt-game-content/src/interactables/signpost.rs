//! The hint signposts (TU `ch/signpost.c`, overlay `chsignpost`, 7 functions): the first sign a
//! player faces plays a tutorial text; later, facing a sign and pressing the talk button shows
//! its hint text (some texts are replaced unless the cheat is active).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8080000C_chsignpost` | [`first_update`] |
//! | `func_80800058_chsignpost` | [`update`] |
//! | `func_8080019C_chsignpost` | [`on_message`] |
//! | `func_80800230_chsignpost` | `on_dialog_ended` (private) |
//! | `func_80800264_chsignpost` | the empty `DIALOG_STEP` arm of [`on_message`] |
//! | `func_80800274_chsignpost` | `show_hint` (private) |
//! | `chsignpost_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The state** is the territory word's bits 15 to 10
//!   ([`kind_state`](bt_game_core::actors::framework::flags::TerritoryFlags::kind_state)); the
//!   dialog's end sets it from 2 to 1 and keeps the bits below.
//! - **\[D\] The yaw's truncation:** the sign's facing is passed to the talk test as the
//!   original's `(s32)` of the float.
//! - **\[D\] The services.** One method per callee that leaves the content ([`SignpostServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::MarkerId;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::talk::TalkClasses;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::faces_player;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::cheats::Cheat;
use bt_game_core::subsystems::progress::GameFlag;

/// The signpost's actor id.
pub const SIGNPOST: ActorId = ActorId(0x198);
/// The overlay `chsignpost`'s place in the overlay table and where the descriptor lies in it
/// (`D_808002E0_chsignpost`).
const OVERLAY: u16 = 421;
const DESCRIPTOR: u32 = 0x8080_02E0;

/// The flag that is set once the tutorial text was said.
const TUTORIAL_SEEN: GameFlag = GameFlag(0x3A);
/// The tutorial text, and the first of the hint texts.
const TUTORIAL_TEXT: u32 = 0x16C2;
const FIRST_HINT_TEXT: i32 = 0x1686;
/// The hint texts that need the cheat, and the text that replaces them without it.
const CHEAT_HINTS: std::ops::Range<i32> = 0x16B7..0x16BF;
const REPLACEMENT_TEXT: i32 = 0x16BF;
/// The cheat the hint texts above need.
const HINT_CHEAT: Cheat = Cheat(6);
/// The dialog options of the tutorial text and of the hints, and their voice.
const TUTORIAL_OPTIONS: u32 = 0xE;
const HINT_OPTIONS: u32 = 0xF;
const VOICE: i32 = 0x28;
/// The animation the sign plays when the tutorial starts.
const TUTORIAL_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The scale the sign's model is made smaller by, and what its variant is lowered by for the
/// hint number.
const MODEL_SCALE: f32 = 0.75;
const HINT_BASE: i32 = 0x32;
/// How far the player may stand from the sign for the tutorial (the sign's own radius).
const TUTORIAL_RANGE: u32 = 0x15E;
/// The tolerances of the facing test of the tutorial, in degrees.
const TUTORIAL_FACING: (f32, f32) = (360.0, 70.0);
/// The talk test of the hint: the range and the angle by the sign's reach, the classes.
const SHORT_RANGE: i32 = 0xFA;
const LONG_RANGE: i32 = 0x15E;
const TALK_ANGLE: i32 = 70;
const LONG_CLASSES: TalkClasses = TalkClasses(4);
const SHORT_CLASSES: TalkClasses = TalkClasses(0);
/// The states: waiting for the player, and reading the hint.
const WAITING: u32 = 1;
const READING: u32 = 2;
/// The framing of the dialog camera and the animation's own base.
const CAMERA_FRAMING: [f32; 4] = [260.0, 175.0, 175.0, 75.0];

/// The signpost's local block (word 4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Signpost {
    /// Word 4: the number of the hint text.
    pub hint: i32,
}

impl KindState for Signpost {}

/// What the signpost asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait SignpostServices: ActorWorld {
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag.
    fn set_flag(&mut self, flag: GameFlag);

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F4B8C`: whether the player can be talked to (`player::can_talk`).
    fn can_talk(
        &mut self,
        player: PlayerSlot,
        transformations: TransformationMask,
        classes: u32,
    ) -> bool;

    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a
    /// point (the last argument is the voice).
    fn say(&mut self, owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);

    /// `func_80101FDC`: starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `_subaddiedialog_entrypoint_6`: whether the talk button is pressed with the player and the
    /// actor facing each other (`talk::talk_button_face_to_face`; bound
    /// `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`).
    fn talk_button_face_to_face(
        &mut self,
        point: &Vec3,
        yaw: i32,
        range: i32,
        angle: i32,
        classes: TalkClasses,
    ) -> i32;

    /// `func_800D3E40`: whether a cheat is on (`cheats::cheat_active`; bound
    /// `ProgressWorld + CheatTablesQuery`).
    fn cheat_active(&mut self, cheat: Cheat) -> bool;

    /// `_gcdialogcamera_entrypoint_3`: the dialog camera's box from a framing scaled by a factor
    /// (`camera::set_shot_scaled`; bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
}

/// The signpost's entry for the registry.
pub fn entry<W: SignpostServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn signpost_kinds<W: SignpostServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(SIGNPOST, entry::<W>())]
}

/// The signpost's descriptor: the hooks of this module.
#[doc(alias = "chsignpost_entrypoint_0")]
pub fn info<W: SignpostServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the model is a quarter smaller and the hint is the variant less 0x32.
#[doc(alias = "func_8080000C_chsignpost")]
pub fn first_update<W: SignpostServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * MODEL_SCALE);
    let variant = this.behaviour.placement_value() as i32;
    local_mut::<W, Signpost>(world, actor).hint = variant - HINT_BASE;
}

/// A frame: in the first state the tutorial is said when the player stands near and faces the
/// sign for the first time; afterwards the talk button, pressed with both facing each other,
/// shows the hint and the sign reads.
#[doc(alias = "func_80800058_chsignpost")]
pub fn update<W: SignpostServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != WAITING {
        return;
    }
    let (position, yaw, long_reach) = {
        let this = world.actors().get(actor);
        (
            this.position,
            truncate_to_i32(this.rotation.y),
            this.territory.sounds_are_positional(),
        )
    };
    if !world.flag_is_set(TUTORIAL_SEEN) {
        let near = world
            .framework()
            .player_sense
            .player_within(&position, TUTORIAL_RANGE);
        if near
            && faces_player(
                world.framework(),
                actor,
                TUTORIAL_FACING.0,
                TUTORIAL_FACING.1,
            )
        {
            let main = world.main_player();
            if world.can_talk(main, TransformationMask(u32::MAX), 0) {
                let marker = world
                    .actors()
                    .get(actor)
                    .marker
                    .expect("a sign has a marker");
                world.say(marker, TUTORIAL_TEXT, TUTORIAL_OPTIONS, &position, VOICE);
                world.start_animation(actor, TUTORIAL_ANIMATION);
                world.set_flag(TUTORIAL_SEEN);
            }
        }
    } else {
        let (range, classes) = if long_reach {
            (LONG_RANGE, LONG_CLASSES)
        } else {
            (SHORT_RANGE, SHORT_CLASSES)
        };
        if world.talk_button_face_to_face(&position, yaw, range, TALK_ANGLE, classes) != 0 {
            world
                .actors_mut()
                .get_mut(actor)
                .territory
                .set_kind_state(READING);
            show_hint(world, actor);
        }
    }
}

/// The messages: the end of a dialog lets the sign wait again, the camera message frames the
/// sign; all of them and the dialog's steps answer 1, the others 0.
#[doc(alias = "func_8080019C_chsignpost")]
#[doc(alias = "func_80800264_chsignpost")]
pub fn on_message<W: SignpostServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => on_dialog_ended(world, actor),
        Message::DIALOG_STEP => {}
        Message::DIALOG_AIM_YOURSELF => {
            let scale = world.actors().get(actor).scale;
            world.set_shot_scaled(&CAMERA_FRAMING, scale);
        }
        _ => return 0,
    }
    1
}

/// The end of the dialog: a sign that reads waits again; the bits below its state stay.
#[doc(alias = "func_80800230_chsignpost")]
fn on_dialog_ended<W: SignpostServices>(world: &mut W, actor: ActorIndex) {
    let territory = &mut world.actors_mut().get_mut(actor).territory;
    if territory.kind_state() == READING {
        territory.set_kind_state(WAITING);
    }
}

/// Shows the sign's hint: its text is 0x1686 plus the hint number; the texts that need the
/// cheat are replaced by the plain one without it.
#[doc(alias = "func_80800274_chsignpost")]
fn show_hint<W: SignpostServices>(world: &mut W, actor: ActorIndex) {
    let mut text = local::<W, Signpost>(world, actor).hint + FIRST_HINT_TEXT;
    if CHEAT_HINTS.contains(&text) && !world.cheat_active(HINT_CHEAT) {
        text = REPLACEMENT_TEXT;
    }
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker.expect("a sign has a marker"), this.position)
    };
    world.say(marker, text as u32, HINT_OPTIONS, &position, VOICE);
}
