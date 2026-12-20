//! The Superstash safe of Cloud Cuckooland and its four numbered switches (TUs
//! `ch/fantasy/safe.c`, overlay `chfantasysafe`, 5 functions, and `ch/fantasy/safeswitch.c`,
//! overlay `chfantasysafeswitch`, 4 functions). Each switch counts when it is shot with a clear
//! line to the safe; the press plays the switch's cutscene, whose message turns the safe's dial.
//! With the fourth switch the handle turns and the door swings open. A cutscene of the whole
//! sequence (the ending's) drives the safe from the ROM's key table instead. The safe's second
//! kind, the blocker, only keeps players out: its update is the framework's push-out.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfantasysafe_entrypoint_0` | [`safe_info`] |
//! | `chfantasysafe_entrypoint_1` | [`safe_blocker_info`] |
//! | `func_80800000_chfantasysafe` | [`safe_first_update`] |
//! | `func_808001A0_chfantasysafe` | [`safe_update`] |
//! | `func_80800630_chfantasysafe` | [`safe_on_message`] |
//! | `chfantasysafeswitch_entrypoint_0` | [`switch_info`] |
//! | `func_80800000_chfantasysafeswitch` | [`switch_first_update`] |
//! | `func_8080002C_chfantasysafeswitch` | [`switch_update`] |
//! | `func_80800070_chfantasysafeswitch` | [`switch_on_message`] |
//!
//! The safe's states (its animations): 1 waits (the approach's dialogs), 2 turns the dial to a
//! switch's angle, 3 turns the handle, 4 opens the door, 5 is open, 6 plays the ending's
//! cutscene from the key table. The switch's: 1 waits to be shot, 2 is pressed, 3 stays pressed.
//!
//! # Equivalence decisions
//!
//! - **\[O7\] The count of switches.** The switches' flags are read in the order 0x38B, 0x38A,
//!   0x389, 0x38C (`switches_counted`); the count is taken before the pressed switch's own flag
//!   is set.
//! - **\[D\] The sounds.** The loop sounds and the one-shot sound are ROM content named by the
//!   places of their symbols ([`SafeSound`]); the services take the place's name.
//! - **\[A\]** State 6 reads the key after the one it is at: the table's last key is never the
//!   current one, as the original relies on.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions
//!   (`func_80105834`, `func_801018A4`, `func_80108ED0`, `func_80107C2C`, and for the blocker
//!   `func_8010C964` and `func_80101870`); the kinds set only their own hooks, as the other
//!   kinds of the content do. The blocker has none of its own.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::scalar::{lerp, remap_clamped, remap_cosine_eased};
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::kit::talk::{ApproachRules, FormDialog};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::world::{ActorWorld, BoneOverridesRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::model::bone_overrides::OverrideKind;

/// The overlays' places in the overlay table.
const SAFE_OVERLAY: u16 = 603;
const SWITCH_OVERLAY: u16 = 628;
/// Where the descriptors lie: `D_80800AA0_chfantasysafe`, `D_80800AE8_chfantasysafe` and
/// `D_80800288_chfantasysafeswitch`.
const SAFE_DESCRIPTOR: u32 = 0x8080_0AA0;
const BLOCKER_DESCRIPTOR: u32 = 0x8080_0AE8;
const SWITCH_DESCRIPTOR: u32 = 0x8080_0288;
/// The actor ids the kinds are registered under.
const SAFE: ActorId = ActorId(0x417);
const BLOCKER: ActorId = ActorId(0x50D);
const SWITCH: ActorId = ActorId(0x418);

/// Where the safe stands.
const SAFE_POSITION: Vec3 = Vec3 {
    x: 4539.4,
    y: -748.6,
    z: 2277.6,
};
/// The flags of the four numbered switches (named by the number the decompilation gives each:
/// 1, 9, 8 and 4), and the flag that the safe is open. A pressed switch's flag is
/// `SWITCH_PRESSED_BASE + variant`.
const SWITCH_1: GameFlag = GameFlag(0x389);
const SWITCH_9: GameFlag = GameFlag(0x38A);
const SWITCH_8: GameFlag = GameFlag(0x38B);
const SWITCH_4: GameFlag = GameFlag(0x38C);
const SAFE_OPEN: GameFlag = GameFlag(0x38D);
const SWITCH_PRESSED_BASE: u16 = 0x357;
/// The number of switches that makes the safe's handle turn.
const SWITCHES_TO_OPEN: u32 = 3;

/// The safe's states.
const WAITING: u32 = 1;
const DIAL: u32 = 2;
const HANDLE: u32 = 3;
const DOOR: u32 = 4;
const OPEN: u32 = 5;
const ENDING: u32 = 6;
/// The animations the safe starts: the dial's (the same numbers as the states), the one after the
/// third switch, and the one of the dial that waits for more.
const AFTER_SWITCH: u32 = 1;
const AFTER_LAST_SWITCH: u32 = 3;
/// The seconds each turn takes: the dial's, the handle's, the door's, and the pause after the third
/// switch.
const DIAL_SECONDS: f32 = 2.0;
const HANDLE_SECONDS: f32 = 1.0;
const DOOR_SECONDS: f32 = 3.0;
const PAUSE_SECONDS: f32 = 1.0;
/// The angles of the handle (open) and of the door (shut, open), and of the dial's full turn.
const HANDLE_OPEN: f32 = 110.0;
const DOOR_SHUT: f32 = 228.0;
const DOOR_OPEN: f32 = 360.0;
const DIAL_FULL_TURN: f32 = 360.0;
/// The music: after the third switch, and after any other.
const OPEN_MUSIC: i32 = 0x10;
const SWITCH_MUSIC: i32 = 0xE;
/// The dialog of the third switch and its options.
const OPENING_DIALOG: u32 = 0x13DD;
/// The bones of the handle and of the dial, and the weight of their override.
const HANDLE_BONE: u8 = 0x2A;
const DIAL_BONE: u8 = 0x2B;
/// The sounds (packed) of a key that blends from nothing and one that blends from a turn.
const KEY_SOUNDS_FIRST: u32 = 0x6653_8CA0;
const KEY_SOUNDS_SECOND: u32 = 0x4CB3_8CA1;
const KEY_SOUND: u32 = 0x6653_8CA1;
/// The first of the four switches' cutscenes (the number a switch sends the safe), and what a
/// switch's variant is raised by to give its own.
const FIRST_CUTSCENE: i32 = 0x51;
const CUTSCENE_OF_VARIANT: i32 = 0x1F;
const SWITCH_COUNT: i32 = 4;
/// Options of the node camera: with the ending's cutscene running, and always.
const CAMERA_IN_CUTSCENE: u32 = 0x100;
const CAMERA_ALWAYS: u32 = 0x810;
/// The camera shots of the switch's press: the full one, and the one before the third switch.
const SHOT_FULL: i32 = 0;
const SHOT_PARTIAL: i32 = 2;
/// The actor the switch needs a clear line to, and the safe's id for the message.
const LINE_OF_SIGHT_ACTOR: i32 = 0x2B2;
const SAFE_ID: i32 = 0x417;
/// The ray's origin lies this far above the switch.
const RAY_RISE: f32 = 40.0;
/// The map of the reveal cutscene.
const REVEAL_MAP: MapId = MapId(0x13A);
/// The switches' variants: the first, and what the pressed flag and the part selector subtract.
const FIRST_VARIANT: u32 = 0x31;
/// The switch's states: waiting to be shot, pressed, and staying pressed.
const SWITCH_WAITING: u32 = 1;
const SWITCH_PRESSED_STATE: u32 = 2;
const SWITCH_STAYS: u32 = 3;
/// What the message hooks answer.
const HANDLED: i32 = 1;
const UNKNOWN: i32 = 0;

/// A key of the ending's cutscene (`SafeKey`, ROM content): the second it starts at, the blend
/// the safe has by then, and the mask of the switches shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeKey {
    /// The seconds the key starts at.
    pub time: f32,
    /// The blend of the turn at the key.
    pub blend: f32,
    /// The switches shown from the key on, one bit each.
    pub switch_mask: u8,
}

/// The safe's ROM content: the dial's angles (`D_80800998_chfantasysafe`: rest, then the angle
/// after each count of switches), the twelve keys of the ending's cutscene
/// (`D_80800A08_chfantasysafe`), and the approach's rules (`D_808009DC_chfantasysafe`) and texts
/// (`D_808009AC_chfantasysafe`). The sounds are places ([`SafeSound`]). Left unloaded (default)
/// until the world loads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuperstashData {
    /// The dial's angle for a count of switches 0 to 4.
    pub dial_angles: [f32; 5],
    /// The keys of the ending's cutscene.
    pub keys: Vec<SafeKey>,
    /// The approach's rules.
    pub approach_rules: ApproachRules,
    /// The approach's texts by form.
    pub approach_texts: Vec<FormDialog>,
}

/// The sounds of the safe, named by the places of their symbols in the overlay's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafeSound {
    /// The loop of the dial's turn (`D_808009F4_chfantasysafe`).
    Dial,
    /// The loop of the door's swing (`D_808009FC_chfantasysafe`).
    Door,
    /// The loop of the ending's cutscene (`D_80800A98_chfantasysafe`).
    Cutscene,
    /// The one-shot of the handle catching and of the door opening (`D_808009D4_chfantasysafe`).
    Click,
}

/// The safe's local block: the angle the dial turns to (word 3), the key of the ending's cutscene
/// the safe is at (4), and the angle the dial turned from (7).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Safe {
    /// The angle the dial turns to.
    pub dial_target: f32,
    /// The key of the ending's cutscene.
    pub key: u32,
    /// The angle the dial turned from.
    pub dial_start: f32,
}

impl KindState for Safe {}

/// A switch's local block: the normal of the ray that line of sight is tested with (words 4 to
/// 6; nothing reads it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeSwitch {
    /// The ray's normal.
    pub ray_normal: Vec3,
}

impl KindState for SafeSwitch {}

/// What the safe and its switches ask of the world besides the actors, one method per original
/// callee that leaves the content. Each takes the signature of the port item it stands for.
pub trait SuperstashServices {
    /// `func_800D8FF8`, `func_800D9004`: the frame's time.
    fn frame_time(&mut self) -> FrameTime;
    /// `func_800DA298` (`Progress::get`): whether a game flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544` (`Progress::set`): sets a game flag.
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_800DB9B0` (`in_cutscene`): whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `_glcutDll_entrypoint_20` (`ending_cutscene_runs`): whether the ending's cutscene runs.
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `func_800EA05C` (`WorldManager::current_map`): the current map.
    fn current_map(&mut self) -> MapId;
    /// `_glcutDll_entrypoint_6` (`start_cutscene`): starts a cutscene of a map.
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
    /// `func_80101FDC` (`start_animation`): starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102424` (`play_animation`): plays an entry of the actor's animations.
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC` (`is_stopped`): whether the actor's animation has stopped.
    fn animation_is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddiedialog_entrypoint_8` (`approach_by_form`): the dialogs of a player's approach.
    fn approach_by_form(
        &mut self,
        actor: ActorIndex,
        point: &Vec3,
        rules: &ApproachRules,
        texts: &[FormDialog],
    ) -> Option<u32>;
    /// `_subaddiedialog_entrypoint_11` (`start_dialog`): starts a dialog spoken by a marker.
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_subaddieaudioloop_entrypoint_4` (`update_loop_sound`): keeps the actor's loop sound going
    /// at a position.
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SafeSound,
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_2` (`stop_loop_sound`): stops the actor's loop sound.
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `_subaddieaudioquick_entrypoint_2` (`play_one_shot`): plays a one-shot sound of the actor.
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SafeSound);
    /// `func_800FC6B0` (`start_track_if_free`): starts a music track unless it plays.
    fn start_music_if_free(&mut self, track: i32);
    /// `func_800C3F48` (`play_packed`): plays a packed sound.
    fn play_packed_sound(&mut self, packed: u32);
    /// `func_8010262C` (`bone_overrides_of`): the bone overrides of a marker's model.
    fn bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>;
    /// `func_800E0AFC` (`add_bone_override`): adds a rotation of a bone.
    fn add_bone_override(
        &mut self,
        overrides: Option<BoneOverridesRef>,
        kind: OverrideKind,
        bone: u8,
        weight: f32,
        value: Vec3,
    );
    /// `_capod_entrypoint_13` (`main_enter_pod_with_node_camera`): the camera shot of a node.
    fn enter_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `func_801015D0` (`standard_pre_draw`): the standard preparation of a draw.
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF744` (`set_part_selector`): sets the shown state of a part of the model.
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_800C6A7C` (`segment_hit`): the first triangle a segment hits; `to` ends at the hit
    /// and `normal` is the hit's.
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
}

/// What the safe's and the switches' functions need of the world.
pub trait SuperstashBounds: ActorWorld + ContentWorld + SuperstashServices {}

impl<W> SuperstashBounds for W where W: ActorWorld + ContentWorld + SuperstashServices {}

/// The descriptor of the safe (`chfantasysafe_entrypoint_0`).
#[doc(alias = "chfantasysafe_entrypoint_0")]
pub fn safe_info<W: SuperstashBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(safe_update::<W>),
        first_update: Some(safe_first_update::<W>),
        on_message: Some(safe_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the safe's blocker (`chfantasysafe_entrypoint_1`): it has no hook of its own
/// (its update is the framework's push-out of players).
#[doc(alias = "chfantasysafe_entrypoint_1")]
pub fn safe_blocker_info<W: SuperstashBounds>() -> ActorInfo<W> {
    ActorInfo::default()
}

/// The descriptor of a switch (`chfantasysafeswitch_entrypoint_0`).
#[doc(alias = "chfantasysafeswitch_entrypoint_0")]
pub fn switch_info<W: SuperstashBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch_update::<W>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn superstash_kinds<W: SuperstashBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            SAFE,
            KindEntry {
                data: kind_data(SAFE_OVERLAY, SAFE_DESCRIPTOR),
                info: safe_info::<W>,
            },
        ),
        (
            BLOCKER,
            KindEntry {
                data: kind_data(SAFE_OVERLAY, BLOCKER_DESCRIPTOR),
                info: safe_blocker_info::<W>,
            },
        ),
        (
            SWITCH,
            KindEntry {
                data: kind_data(SWITCH_OVERLAY, SWITCH_DESCRIPTOR),
                info: switch_info::<W>,
            },
        ),
    ]
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("superstash: the actor has no marker")
}

/// How many of the four switches have been pressed. The flags are read in the order the original
/// reads them (8, 9, 1, 4).
fn switches_counted<W: SuperstashBounds>(world: &mut W) -> u32 {
    let hit_8 = world.flag_is_set(SWITCH_8);
    let hit_9 = world.flag_is_set(SWITCH_9);
    let hit_1 = world.flag_is_set(SWITCH_1);
    let hit_4 = world.flag_is_set(SWITCH_4);
    u32::from(hit_4) + u32::from(hit_1) + u32::from(hit_9) + u32::from(hit_8)
}

/// Steps the actor's timer down by the frame's time; whether it ran out.
fn step_timer<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let time = world.frame_time();
    let mut timer = world.actors().get(actor).timer;
    let expired = time.step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    expired
}

/// The first update of the safe: puts it in its place; the ending's cutscene starts it in its
/// last state, the open safe shows open, and otherwise the dial stands at the angle of the count
/// of switches pressed.
#[doc(alias = "func_80800000_chfantasysafe")]
pub fn safe_first_update<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).position = SAFE_POSITION;
    if world.ending_cutscene_runs() {
        *local_mut::<W, Safe>(world, actor) = Safe::default();
        let this = world.actors_mut().get_mut(actor);
        this.presentation.set_kind_index(0);
        this.target_pitch = 0.0;
        this.target_yaw = 0.0;
        this.timer = 0.0;
        this.rotation.y = DOOR_SHUT;
        world.start_animation(actor, AnimationIndex(ENDING));
        return;
    }
    if world.flag_is_set(SAFE_OPEN) {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y = DOOR_OPEN;
        this.target_pitch = 0.0;
        this.target_yaw = HANDLE_OPEN;
        world.start_animation(actor, AnimationIndex(OPEN));
        return;
    }
    let count = switches_counted(world);
    let angle = world.content().interactables.superstash.dial_angles[count as usize];
    let state = local_mut::<W, Safe>(world, actor);
    state.dial_target = angle;
    state.dial_start = angle;
    let this = world.actors_mut().get_mut(actor);
    this.target_pitch = angle;
    this.target_yaw = 0.0;
    this.rotation.y = DOOR_SHUT;
}

/// A frame of the safe: its state's turn (the dial to a switch's angle, the handle, the door),
/// the ending's cutscene from the key table, and the bones of the handle and the dial posed.
#[doc(alias = "func_808001A0_chfantasysafe")]
pub fn safe_update<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        WAITING => approach(world, actor),
        DIAL => turn_dial(world, actor),
        HANDLE => turn_handle(world, actor),
        DOOR => swing_door(world, actor),
        OPEN => world.actors_mut().get_mut(actor).set_active(false),
        ENDING => play_ending(world, actor),
        _ => {}
    }
    let marker = marker_of(world, actor);
    if let Some(overrides) = world.bone_overrides_of(marker, 2) {
        let this = world.actors().get(actor);
        let (handle, dial) = (this.target_yaw, this.target_pitch);
        world.add_bone_override(
            Some(overrides),
            OverrideKind::Rotation,
            HANDLE_BONE,
            1.0,
            Vec3::new(0.0, 0.0, handle),
        );
        world.add_bone_override(
            Some(overrides),
            OverrideKind::Rotation,
            DIAL_BONE,
            1.0,
            Vec3::new(0.0, 0.0, dial),
        );
    }
}

/// State 1: a player's approach shows the dialogs of the safe.
fn approach<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let data = &world.content().interactables.superstash;
    let rules = data.approach_rules;
    let texts = data.approach_texts.clone();
    world.approach_by_form(actor, &position, &rules, &texts);
}

/// State 2: the dial turns to the pressed switch's angle; at the end the switch's flag is set
/// and, with the third switch, the safe speaks and its handle is next.
fn turn_dial<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    if step_timer(world, actor) {
        let track = if switches_counted(world) >= SWITCHES_TO_OPEN {
            world.actors_mut().get_mut(actor).timer = PAUSE_SECONDS;
            world.start_animation(actor, AnimationIndex(AFTER_LAST_SWITCH));
            let marker = marker_of(world, actor);
            let position = world.actors().get(actor).position;
            world.start_dialog(Some(marker), OPENING_DIALOG, 0, &position, 0);
            OPEN_MUSIC
        } else {
            world.start_animation(actor, AnimationIndex(AFTER_SWITCH));
            SWITCH_MUSIC
        };
        let last = world.actors().get(actor).ids.kind_value() as u16;
        world.set_flag(GameFlag(SWITCH_1.0 + last));
        world.stop_loop_sound(actor);
        world.start_music_if_free(track);
        let state = local_mut::<W, Safe>(world, actor);
        state.dial_start = state.dial_target;
        let target = state.dial_target;
        world.actors_mut().get_mut(actor).target_pitch = target;
    } else {
        let position = world.actors().get(actor).position;
        world.update_loop_sound(actor, &position, true, SafeSound::Dial);
        let (timer, state) = (
            world.actors().get(actor).timer,
            *local::<W, Safe>(world, actor),
        );
        world.actors_mut().get_mut(actor).target_pitch = remap_clamped(
            timer,
            DIAL_SECONDS,
            0.0,
            state.dial_start,
            state.dial_target,
        );
    }
}

/// State 3: the handle turns; at the end it catches and the door is next.
fn turn_handle<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    let timer = world.actors().get(actor).timer;
    world.actors_mut().get_mut(actor).target_yaw =
        remap_clamped(timer, HANDLE_SECONDS, 0.0, 0.0, HANDLE_OPEN);
    if step_timer(world, actor) {
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw = HANDLE_OPEN;
        this.timer = DOOR_SECONDS;
        let position = this.position;
        world.start_animation(actor, AnimationIndex(DOOR));
        world.play_one_shot(actor, Some(&position), SafeSound::Click);
    }
}

/// State 4: the door swings; at the end the safe is open for good.
fn swing_door<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    if step_timer(world, actor) {
        world.start_animation(actor, AnimationIndex(OPEN));
        world.set_flag(SAFE_OPEN);
        world.stop_loop_sound(actor);
        world.play_one_shot(actor, Some(&position), SafeSound::Click);
    } else {
        world.update_loop_sound(actor, &position, true, SafeSound::Door);
    }
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = remap_clamped(this.timer, DOOR_SECONDS, 0.0, DOOR_SHUT, DOOR_OPEN);
}

/// State 6: the ending's cutscene. The time counts up; past the next key the safe is at it
/// (its sounds play and its switches show), and the turns of the door, the handle and the dial
/// follow the eased blend between the two keys.
fn play_ending<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    let time = world.frame_time();
    let mut timer = world.actors().get(actor).timer;
    time.count_up(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let keys = &world.content().interactables.superstash.keys;
    let key = local::<W, Safe>(world, actor).key as usize;
    if keys[key + 1].time < timer {
        let key = key + 1;
        local_mut::<W, Safe>(world, actor).key = key as u32;
        let current = world.content().interactables.superstash.keys[key];
        if current.blend == 0.0 {
            world.play_packed_sound(KEY_SOUNDS_FIRST);
            world.play_packed_sound(KEY_SOUNDS_SECOND);
        } else {
            world.play_packed_sound(KEY_SOUND);
        }
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_kind_index(u32::from(current.switch_mask));
    }
    let key = local::<W, Safe>(world, actor).key as usize;
    let keys = &world.content().interactables.superstash.keys;
    let (from, to) = (keys[key], keys[key + 1]);
    let blend = remap_cosine_eased(timer, from.time, to.time, from.blend, to.blend);
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = lerp(blend, DOOR_SHUT, DOOR_OPEN);
    this.target_yaw = lerp(blend, 0.0, HANDLE_OPEN);
    this.target_pitch = lerp(blend, 0.0, DIAL_FULL_TURN);
    let position = this.position;
    world.update_loop_sound(actor, &position, true, SafeSound::Cutscene);
}

/// The safe's messages: a numbered switch has been pressed (its cutscene's number says which; the
/// dial is set to turn and the camera takes the shot), and the preparation of the draw, which shows
/// the switches that have been pressed (or the cutscene's key's).
#[doc(alias = "func_80800630_chfantasysafe")]
pub fn safe_on_message<W: SuperstashBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::MAP_LOADED => {
            let index = argument - FIRST_CUTSCENE;
            let mut options = CAMERA_ALWAYS;
            if world.in_cutscene() {
                options |= CAMERA_IN_CUTSCENE;
            }
            if !(0..SWITCH_COUNT).contains(&index) {
                return UNKNOWN;
            }
            let angles = {
                let data = &world.content().interactables.superstash;
                (
                    data.dial_angles[index as usize],
                    data.dial_angles[index as usize + 1],
                )
            };
            let this = world.actors_mut().get_mut(actor);
            this.timer = DIAL_SECONDS;
            this.ids.set_kind_value(index as u32);
            this.target_pitch = angles.0;
            world.start_animation(actor, AnimationIndex(DIAL));
            let state = local_mut::<W, Safe>(world, actor);
            state.dial_start = angles.0;
            state.dial_target = angles.1;
            let shot = if switches_counted(world) >= SWITCHES_TO_OPEN {
                SHOT_FULL
            } else {
                SHOT_PARTIAL
            };
            let marker = marker_of(world, actor);
            world.enter_node_camera(Some(marker), None, shot, PodFlags(options));
            HANDLED
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            if world.ending_cutscene_runs() {
                let mask = world.actors().get(actor).presentation.kind_index();
                for part in 0..SWITCH_COUNT {
                    world.set_part_selector(part + 1, i32::from(mask & (1 << part) != 0));
                }
            } else {
                for (part, flag) in [SWITCH_1, SWITCH_9, SWITCH_8, SWITCH_4]
                    .into_iter()
                    .enumerate()
                {
                    let shown = world.flag_is_set(flag);
                    world.set_part_selector(part as i32 + 1, i32::from(shown));
                }
            }
            HANDLED
        }
        _ => UNKNOWN,
    }
}

/// The first update of a switch: it does not wait for a shot yet and is not active.
#[doc(alias = "func_80800000_chfantasysafeswitch")]
pub fn switch_first_update<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(false);
    this.set_active(false);
}

/// A frame of a switch: a pressed switch whose animation has stopped stays pressed.
#[doc(alias = "func_8080002C_chfantasysafeswitch")]
pub fn switch_update<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() == SWITCH_PRESSED_STATE
        && world.animation_is_stopped(actor)
    {
        world.play_animation(actor, AnimationIndex(SWITCH_STAYS));
    }
}

/// The switch's messages: a shot (counts only with a clear line to the safe), the end of the
/// clockwork Kazooie's attack (the press: tells the safe or plays the reveal cutscene), the
/// activation (a switch that was pressed stays so), and the preparation of the draw.
#[doc(alias = "func_80800070_chfantasysafeswitch")]
pub fn switch_on_message<W: SuperstashBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    let variant = world.actors().get(actor).behaviour.placement_value();
    match message {
        Message::SHOT => {
            if world.actors().get(actor).territory.kind_state() == SWITCH_WAITING {
                if line_of_sight_blocked(world, actor) {
                    return UNKNOWN;
                }
                world.play_animation(actor, AnimationIndex(SWITCH_PRESSED_STATE));
                let this = world.actors_mut().get_mut(actor);
                this.set_active(true);
                this.lifecycle.set_kind_latch(true);
            }
            HANDLED
        }
        Message::CLOCKWORK_END => {
            if !world.actors().get(actor).lifecycle.kind_latch() {
                return UNKNOWN;
            }
            let cutscene = variant as i32 + CUTSCENE_OF_VARIANT;
            if world.current_map() == REVEAL_MAP {
                send_to_actor_id(world, SAFE_ID, Message::MAP_LOADED, cutscene);
            } else {
                world.start_cutscene(REVEAL_MAP, cutscene);
            }
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(false);
            world.play_animation(actor, AnimationIndex(SWITCH_STAYS));
            HANDLED
        }
        Message::ACTIVATED => {
            let pressed = world.flag_is_set(GameFlag(SWITCH_PRESSED_BASE + variant as u16));
            let state = if pressed {
                SWITCH_STAYS
            } else {
                SWITCH_WAITING
            };
            world.play_animation(actor, AnimationIndex(state));
            HANDLED
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            world.set_part_selector(1, variant as i32 - FIRST_VARIANT as i32);
            HANDLED
        }
        _ => UNKNOWN,
    }
}

/// Whether the map blocks the line from the switch to the actor it needs to see (the safe's
/// door). The ray's normal is kept in the switch's block.
fn line_of_sight_blocked<W: SuperstashBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let Some((target, _)) = first_of_id(world.framework(), LINE_OF_SIGHT_ACTOR) else {
        return false;
    };
    let from = world.actors().get(target).position;
    let mut to = world.actors().get(actor).position;
    to.y += RAY_RISE;
    let mut normal = local_mut::<W, SafeSwitch>(world, actor).ray_normal;
    let hit = world.segment_hit(&from, &mut to, &mut normal, SurfaceFlags(0));
    local_mut::<W, SafeSwitch>(world, actor).ray_normal = normal;
    hit.is_some()
}
