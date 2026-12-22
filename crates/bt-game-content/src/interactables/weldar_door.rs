//! Weldar's door and the washing-machine switch in Grunty Industries (`overlays/ch/
//! bosskogsdoor.c`, overlay `chbosskogsdoor`; the decompilation calls the kind "Boss Kogs", the
//! author's names are Weldar's door and the washing-machine switch, Q-5a1-11): the heavy door to
//! the basement opens in a cutscene once the electromagnet's flag is set and stays open; the
//! switch that only the washing machine pulls, and only while the electromagnet is off, starts
//! it.
//!
//! The door runs its own state machine over the actor's state number ([`WELDAR_DOOR_OPEN`] and
//! the others); its timer is how far it is open, in tenths of its variant's seconds. The switch
//! runs its own over four states ([`SWITCH_IDLE`] to [`SWITCH_DONE`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chbosskogsdoor_entrypoint_0` | [`weldar_door_info`] |
//! | `func_80800000_chbosskogsdoor` | [`weldar_door_first_update`] |
//! | `func_80800090_chbosskogsdoor` | [`weldar_door_update`], [`advance_spark_point`] |
//! | `func_80800458_chbosskogsdoor` | [`weldar_door_on_message`] |
//! | `chbosskogsdoor_entrypoint_1` | [`washing_machine_switch_info`] |
//! | `func_808004F4_chbosskogsdoor` | [`washing_machine_switch_first_update`] |
//! | `func_80800544_chbosskogsdoor` | [`washing_machine_switch_update`] |
//! | `func_80800714_chbosskogsdoor` | [`washing_machine_switch_on_message`] |
//!
//! - **\[D\] The height's store runs in every state** of the door, also in the ones without an
//!   arm.
//! - **The switch's bits:** the behaviour bit 30 says the line was said (`line_said`), the
//!   lifecycle bit 20 says the washing machine touched the switch (`touched`).

use super::door::DoorWorld;
use super::kind_data;
use super::switch::SwitchServices;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::actors::framework::{ActorIndex, MarkerId};
use bt_game_core::actors::player::{PlayerSlot, TransformationId};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

/// The overlay `chbosskogsdoor`'s place in the overlay table.
pub const OVERLAY: u16 = 581;
/// Where the descriptors lie: `D_80800918_chbosskogsdoor` and `D_808009EC_chbosskogsdoor`.
pub const WELDAR_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0918);
pub const WASHING_MACHINE_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_09EC);
/// The actor ids of the door and of the switch.
pub const WELDAR_DOOR: ActorId = ActorId(0x3FD);
pub const WASHING_MACHINE_SWITCH: ActorId = ActorId(0x3FC);

/// What the door asks of the game besides the door library's bundle: one method per callee whose
/// port item's bound lies outside it (rule 19a).
pub trait WeldarDoorServices: DoorWorld {
    /// The height of the actor's model, scaled (`func_80103EF4`; `scaled_model_height`,
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// Runs a particle script at a position with a count (`func_800BBCB8`;
    /// `ParticleWorld::create_from_script`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
}

/// What the switch asks of the game besides the switch library's services (it does not use the
/// library's hooks, only its services).
pub trait WashingMachineSwitchServices: SwitchServices + ContentWorld {
    /// Plays a one-shot sound of an actor, at a position (`_subaddieaudioquick_entrypoint_2`;
    /// `kit::audio::play_one_shot`, `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);

    /// Runs a particle script at a position with a count (`func_800BBCB8`;
    /// `ParticleWorld::create_from_script`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );

    /// The animation's time as a fraction (`func_80101F24`; `animation::playback::timer`, bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;

    /// Releases the main camera's pod (`_capod_entrypoint_14`; `main_release_pod`, bound
    /// `PodWorld`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;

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

    /// Starts a cutscene (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`, bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
}

/// The switch's world: its services (which include the switch library's).
pub trait WashingMachineSwitchWorld: WashingMachineSwitchServices {}

impl<W: WashingMachineSwitchServices> WashingMachineSwitchWorld for W {}

/// The door's states.
pub const WELDAR_DOOR_WAITING: AnimationIndex = AnimationIndex(2);
const WELDAR_DOOR_FIRST_STAGE: AnimationIndex = AnimationIndex(3);
const WELDAR_DOOR_SECOND_STAGE: AnimationIndex = AnimationIndex(4);
const WELDAR_DOOR_THIRD_STAGE: AnimationIndex = AnimationIndex(5);
const WELDAR_DOOR_FOURTH_STAGE: AnimationIndex = AnimationIndex(6);
const WELDAR_DOOR_RISING: AnimationIndex = AnimationIndex(7);
const WELDAR_DOOR_RISEN: AnimationIndex = AnimationIndex(8);
/// The door is open (state 9).
pub const WELDAR_DOOR_OPEN: AnimationIndex = AnimationIndex(9);
/// The state the door rests in before its first update ends (state 1: nothing happens).
const WELDAR_DOOR_RESTING: AnimationIndex = AnimationIndex(1);

/// The switch's states: idle, pulled, holding, done (the animations the switch starts are
/// numbered like the states).
pub const SWITCH_IDLE: AnimationIndex = AnimationIndex(1);
pub const SWITCH_PULLED: AnimationIndex = AnimationIndex(2);
pub const SWITCH_HOLDING: AnimationIndex = AnimationIndex(3);
pub const SWITCH_DONE: AnimationIndex = AnimationIndex(4);

/// The flag that says the door was opened, and the one that says the electromagnet is off.
const DOOR_OPEN_FLAG: GameFlag = GameFlag(0x1B8);
const MAGNET_OFF_FLAG: GameFlag = GameFlag(0xA06);
/// The door's variant is its open time in tenths of seconds.
const TENTH: f32 = 10.0;
/// How fast the spark point moves, in units a second, and where it stops.
const SPARK_SPEED: f32 = 1200.0;
const FIRST_STAGE_LIMIT: f32 = -220.0;
const SECOND_STAGE_LIMIT: f32 = 2480.0;
const THIRD_STAGE_LIMIT: f32 = 0.0;
const FOURTH_STAGE_LIMIT: f32 = 2204.0;
/// The particles of a step of the spark point: scale, and the counts.
const SPARK_SCALE: f32 = 1.0;
const SPARK_COUNT: i32 = 1;
const SPARK_COUNT_FOURTH: i32 = 4;
/// The map's cutscene that opens the door, its camera node and the pod's flags; the spark point
/// it starts at; the seconds before the stages start.
const OPENING_CUTSCENE: i32 = 0x40;
const OPENING_NODE: i32 = 1;
const OPENING_POD_FLAGS: PodFlags = PodFlags(0x930);
const SPARK_START: Vec3 = Vec3 {
    x: -7472.0,
    y: 2405.0,
    z: -1240.0,
};
const START_DELAY: f32 = 5.0;

/// The switch: its dialog, the camera and cutscene of its pull, and the dust of the pull.
const SWITCH_TEXT: u32 = 0x1354;
const SWITCH_DIALOG_OPTIONS: u32 = 6;
const PULL_NODE: i32 = 0x18;
const PULL_POD_FLAGS: PodFlags = PodFlags(0x810);
const PULL_SHOT: i32 = 0x18;
const PULL_CUTSCENE_MAP: MapId = MapId(0x10F);
const PULL_CUTSCENE: i32 = 0x40;
/// The animation times at which the pull's sounds play, and the fraction after which dust falls.
const FIRST_SOUND_TIME: f32 = 0.35;
const SECOND_SOUND_TIME: f32 = 0.4;
const DUST_AFTER: f32 = 0.4;
/// Where the dust falls: x and z, and the offset of the dust's height; how fast it falls.
const DUST_X: f32 = -247.0;
const DUST_Z: f32 = 1720.0;
const DUST_OFFSET: f32 = 150.0;
const DUST_SPEED: f32 = 1200.0;
/// The dust's scale and count, and the pull's burst's count.
const DUST_COUNT: i32 = 2;
const BURST_COUNT: i32 = 4;
/// The seconds the finished switch's timer is set to.
const DONE_SECONDS: f32 = 2.0;

/// The door's local block: where its sparks are, the seconds before they start, and the height of
/// the door as it was placed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeldarDoor {
    /// +0x00. Where the sparks are.
    pub spark_point: Vec3,
    /// +0x14. The seconds before the stages start.
    pub start_delay: f32,
    /// +0x1C. The height of the door's position as it was placed.
    pub closed_height: f32,
}

impl KindState for WeldarDoor {}

/// The switch's local block: the height of the dust (word 4 of the actor's words).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WashingMachineSwitch {
    /// +0x10. How far the dust has fallen.
    pub dust_height: f32,
}

impl KindState for WashingMachineSwitch {}

/// The door's and the switch's ROM content: the sounds and particle scripts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeldarDoorData {
    /// `D_808008B0_chbosskogsdoor`: the dust and the sparks.
    pub dust_script: ParticleScriptRef,
    /// `D_808008E8_chbosskogsdoor`: the loop while the door rises.
    pub rising_loop: SoundDesc,
    /// `D_808008F8_chbosskogsdoor`: the sound when it has risen.
    pub risen_sound: SoundDesc,
    /// `D_80800904_chbosskogsdoor`: the sound when the fourth stage ends.
    pub stage_end_sound: SoundDesc,
    /// `D_8080090C_chbosskogsdoor`: the loop while the spark point moves.
    pub stage_loop: SoundDesc,
    /// `D_80800988_chbosskogsdoor`: the first sound of the pull.
    pub pull_sound: SoundDesc,
    /// `D_80800994_chbosskogsdoor`: the sound when the pull starts.
    pub touch_sound: SoundDesc,
    /// `D_808009A0_chbosskogsdoor`: the second sound of the pull.
    pub burst_sound: SoundDesc,
    /// `D_808009B0_chbosskogsdoor`: the burst of the pull.
    pub burst_script: ParticleScriptRef,
}

/// The kinds of the module with the actor id each is registered under.
pub fn weldar_door_kinds<W: WeldarDoorServices + WashingMachineSwitchWorld>()
-> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            WELDAR_DOOR,
            KindEntry {
                data: WELDAR_DOOR_DATA,
                info: weldar_door_info::<W>,
            },
        ),
        (
            WASHING_MACHINE_SWITCH,
            KindEntry {
                data: WASHING_MACHINE_SWITCH_DATA,
                info: washing_machine_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the door (`chbosskogsdoor_entrypoint_0`).
#[doc(alias = "chbosskogsdoor_entrypoint_0")]
pub fn weldar_door_info<W: WeldarDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(weldar_door_update::<W> as ActorHook<W>),
        first_update: Some(weldar_door_first_update::<W> as ActorHook<W>),
        on_message: Some(weldar_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the switch (`chbosskogsdoor_entrypoint_1`).
#[doc(alias = "chbosskogsdoor_entrypoint_1")]
pub fn washing_machine_switch_info<W: WashingMachineSwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(washing_machine_switch_update::<W> as ActorHook<W>),
        first_update: Some(washing_machine_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(washing_machine_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The seconds the door takes to rise: its variant's tenth.
fn open_seconds<W: WeldarDoorServices>(world: &W, actor: ActorIndex) -> f32 {
    world.actors().get(actor).behaviour.placement_value() as f32 / TENTH
}

/// With the door's flag set the door starts open, its timer at the variant's tenth; otherwise the
/// timer is 0. The height it keeps is its position's.
#[doc(alias = "func_80800000_chbosskogsdoor")]
pub fn weldar_door_first_update<W: WeldarDoorServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(DOOR_OPEN_FLAG) {
        let seconds = open_seconds(world, actor);
        world.actors_mut().get_mut(actor).timer = seconds;
        start_animation(world, actor, WELDAR_DOOR_OPEN);
    } else {
        world.actors_mut().get_mut(actor).timer = 0.0;
    }
    let height = world.actors().get(actor).position.y;
    local_mut::<W, WeldarDoor>(world, actor).closed_height = height;
}

/// The axis a stage moves the spark point along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Height.
    Y,
    /// Depth.
    Z,
}

/// A stage that moves the spark point up along an axis: the loop sound, a step, the limit, and the
/// sparks at the new point. At the limit the point stops there and the next state starts.
pub fn advance_spark_point<W: WeldarDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    axis: Axis,
    limit: f32,
    next: AnimationIndex,
) {
    play_stage_loop(world, actor);
    let step = SPARK_SPEED * world.frame_time().delta();
    let reached = {
        let spark = &mut local_mut::<W, WeldarDoor>(world, actor).spark_point;
        let value = match axis {
            Axis::Y => &mut spark.y,
            Axis::Z => &mut spark.z,
        };
        *value += step;
        if *value > limit {
            *value = limit;
            true
        } else {
            false
        }
    };
    if reached {
        start_animation(world, actor, next);
    }
    spark(world, actor, SPARK_COUNT);
}

/// Keeps the loop sound of the spark point's motion going.
fn play_stage_loop<W: WeldarDoorServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.weldar_door.stage_loop;
    update_loop_sound(world, actor, &position, true, sound);
}

/// Sparks at the spark point.
fn spark<W: WeldarDoorServices>(world: &mut W, actor: ActorIndex, count: i32) {
    let point = local::<W, WeldarDoor>(world, actor).spark_point;
    let script = world.content().interactables.weldar_door.dust_script;
    world.create_from_script(&point, Some(&point), SPARK_SCALE, count, script);
}

/// The door's stages. Waiting, the delay runs and then the flag is set at once; three stages move
/// the spark point along an axis up to a limit ([`advance_spark_point`]); the fourth moves it
/// down and at its limit plays a sound and stops the loop, with four sparks instead of one;
/// rising counts the timer up to the variant's tenth; open keeps the actor inactive. The height's
/// store runs in every state.
#[doc(alias = "func_80800090_chbosskogsdoor")]
pub fn weldar_door_update<W: WeldarDoorServices>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        WELDAR_DOOR_RESTING => {}
        WELDAR_DOOR_WAITING => {
            let mut delay = local::<W, WeldarDoor>(world, actor).start_delay;
            let expired = world.frame_time().step_timer_or_expire(&mut delay);
            local_mut::<W, WeldarDoor>(world, actor).start_delay = delay;
            if expired {
                start_animation(world, actor, WELDAR_DOOR_FIRST_STAGE);
                world.set_progress_flag(DOOR_OPEN_FLAG);
            }
        }
        WELDAR_DOOR_FIRST_STAGE => advance_spark_point(
            world,
            actor,
            Axis::Z,
            FIRST_STAGE_LIMIT,
            WELDAR_DOOR_SECOND_STAGE,
        ),
        WELDAR_DOOR_SECOND_STAGE => advance_spark_point(
            world,
            actor,
            Axis::Y,
            SECOND_STAGE_LIMIT,
            WELDAR_DOOR_THIRD_STAGE,
        ),
        WELDAR_DOOR_THIRD_STAGE => advance_spark_point(
            world,
            actor,
            Axis::Z,
            THIRD_STAGE_LIMIT,
            WELDAR_DOOR_FOURTH_STAGE,
        ),
        WELDAR_DOOR_FOURTH_STAGE => {
            play_stage_loop(world, actor);
            let step = SPARK_SPEED * world.frame_time().delta();
            let spark_y = {
                let spark = &mut local_mut::<W, WeldarDoor>(world, actor).spark_point;
                spark.y -= step;
                spark.y
            };
            if spark_y < FOURTH_STAGE_LIMIT {
                start_animation(world, actor, WELDAR_DOOR_RISING);
                let position = world.actors().get(actor).position;
                let sound = world.content().interactables.weldar_door.stage_end_sound;
                play_one_shot(world, actor, Some(&position), sound);
                stop_loop_sound(world, actor);
            }
            spark(world, actor, SPARK_COUNT_FOURTH);
        }
        WELDAR_DOOR_RISING => {
            let seconds = open_seconds(world, actor);
            let mut timer = world.actors().get(actor).timer;
            let open = world.frame_time().count_up_to_limit(&mut timer, seconds);
            world.actors_mut().get_mut(actor).timer = timer;
            let position = world.actors().get(actor).position;
            if open {
                start_animation(world, actor, WELDAR_DOOR_RISEN);
                stop_loop_sound(world, actor);
                let sound = world.content().interactables.weldar_door.risen_sound;
                play_one_shot(world, actor, Some(&position), sound);
            } else {
                let sound = world.content().interactables.weldar_door.rising_loop;
                update_loop_sound(world, actor, &position, true, sound);
            }
        }
        WELDAR_DOOR_OPEN => {
            world.actors_mut().get_mut(actor).set_active(false);
        }
        _ => {}
    }
    let seconds = open_seconds(world, actor);
    let timer = world.actors().get(actor).timer;
    let closed = local::<W, WeldarDoor>(world, actor).closed_height;
    let height = world.scaled_model_height(actor);
    world.actors_mut().get_mut(actor).position.y =
        closed + remap_clamped(timer, 0.0, seconds, 0.0, height);
}

/// The map's cutscene that opens the door starts the camera's shot, puts the door in its waiting
/// state, and sets the spark point and the delay; the reply is 1. Everything else is answered 0.
#[doc(alias = "func_80800458_chbosskogsdoor")]
pub fn weldar_door_on_message<W: WeldarDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::MAP_LOADED || argument != OPENING_CUTSCENE {
        return 0;
    }
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_node_camera(marker, None, OPENING_NODE, OPENING_POD_FLAGS);
    start_animation(world, actor, WELDAR_DOOR_WAITING);
    let state = local_mut::<W, WeldarDoor>(world, actor);
    state.spark_point = SPARK_START;
    state.start_delay = START_DELAY;
    1
}

/// Whether the switch's line was said (behaviour bit 30).
fn line_said<W: WashingMachineSwitchWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.talk_latched()
}

/// Whether the washing machine has touched the switch (lifecycle bit 20).
fn touched<W: WashingMachineSwitchWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

/// With the door's flag set the switch starts done, its line said; otherwise idle.
#[doc(alias = "func_808004F4_chbosskogsdoor")]
pub fn washing_machine_switch_first_update<W: WashingMachineSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    if SwitchServices::progress_flag(world, DOOR_OPEN_FLAG) {
        SwitchServices::play_animation(world, actor, SWITCH_DONE);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
    } else {
        SwitchServices::play_animation(world, actor, SWITCH_IDLE);
    }
}

/// Idle, the switch waits to be touched, and sleeps otherwise. Pulled, it plays its sounds at
/// the animation's times, makes a burst, lets dust fall once the animation is past 0.4, and holds
/// when the animation stops. Holding and done, nothing happens.
#[doc(alias = "func_80800544_chbosskogsdoor")]
pub fn washing_machine_switch_update<W: WashingMachineSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        SWITCH_IDLE => {
            if touched(world, actor) {
                world.play_animation(actor, SWITCH_PULLED);
                let position = world.actors().get(actor).position;
                let sound = world.content().interactables.weldar_door.touch_sound;
                world.play_one_shot(actor, Some(&position), sound);
                local_mut::<W, WashingMachineSwitch>(world, actor).dust_height = 0.0;
            } else {
                world.actors_mut().get_mut(actor).set_active(false);
            }
        }
        SWITCH_PULLED => {
            let position = world.actors().get(actor).position;
            if world.has_passed(actor, FIRST_SOUND_TIME) {
                let sound = world.content().interactables.weldar_door.pull_sound;
                world.play_one_shot(actor, Some(&position), sound);
            } else if world.has_passed(actor, SECOND_SOUND_TIME) {
                let data = world.content().interactables.weldar_door;
                world.play_one_shot(actor, Some(&position), data.burst_sound);
                let scale = world.actors().get(actor).scale;
                world.create_from_script(&position, None, scale, BURST_COUNT, data.burst_script);
            }
            if world.animation_timer(actor) > DUST_AFTER {
                let height = local::<W, WashingMachineSwitch>(world, actor).dust_height;
                let dust = Vec3 {
                    x: DUST_X,
                    y: height + DUST_OFFSET,
                    z: DUST_Z,
                };
                let fall = DUST_SPEED * world.frame_delta();
                local_mut::<W, WashingMachineSwitch>(world, actor).dust_height += fall;
                let script = world.content().interactables.weldar_door.dust_script;
                world.create_from_script(&dust, Some(&dust), SPARK_SCALE, DUST_COUNT, script);
            }
            if world.is_stopped(actor) {
                world.actors_mut().get_mut(actor).timer = DONE_SECONDS;
                world.play_animation(actor, SWITCH_HOLDING);
            }
        }
        _ => {}
    }
}

/// The washing machine standing on the switch while the electromagnet is off pulls it, the camera
/// on it; another form is told the line once; the end of the shot releases the camera, ends the
/// switch and starts the cutscene of the basement.
#[doc(alias = "func_80800714_chbosskogsdoor")]
pub fn washing_machine_switch_on_message<W: WashingMachineSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STOOD_ON_TALK => {
            let player: PlayerSlot = world.main_player();
            let washing_machine = TransformationId::WASHING_MACHINE.mask();
            let marker = world.actors().get(actor).marker;
            if world.has_transformation_in(player, washing_machine) {
                let idle =
                    AnimationIndex(world.actors().get(actor).territory.kind_state()) == SWITCH_IDLE;
                if world.progress_flag(MAGNET_OFF_FLAG) && idle {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .lifecycle
                        .set_kind_latch(true);
                    world.actors_mut().get_mut(actor).set_active(true);
                    world.enter_pod_with_node_camera(marker, None, PULL_NODE, PULL_POD_FLAGS);
                }
            } else if !line_said(world, actor) {
                let position = world.actors().get(actor).position;
                world.start_dialog(marker, SWITCH_TEXT, SWITCH_DIALOG_OPTIONS, &position, 0);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .behaviour
                    .set_talk_latched(true);
            }
            1
        }
        Message::ACTIVATED => {
            let state = AnimationIndex(world.actors().get(actor).territory.kind_state());
            world.play_animation(actor, state);
            world.pose_vertices_now(actor);
            1
        }
        Message::SHOT_END => {
            if argument == PULL_SHOT {
                world.main_release_pod(false);
                world.play_animation(actor, SWITCH_DONE);
                world.start_cutscene(PULL_CUTSCENE_MAP, PULL_CUTSCENE);
                return 4;
            }
            3
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_game_core::actors::player::TransformationMask;

    #[test]
    fn the_stages_are_numbered_in_order() {
        let stages = [
            WELDAR_DOOR_RESTING,
            WELDAR_DOOR_WAITING,
            WELDAR_DOOR_FIRST_STAGE,
            WELDAR_DOOR_SECOND_STAGE,
            WELDAR_DOOR_THIRD_STAGE,
            WELDAR_DOOR_FOURTH_STAGE,
            WELDAR_DOOR_RISING,
            WELDAR_DOOR_RISEN,
            WELDAR_DOOR_OPEN,
        ];
        for (index, stage) in stages.iter().enumerate() {
            assert_eq!(stage.0 as usize, index + 1);
        }
    }

    #[test]
    fn the_door_opens_for_the_washing_machines_bit() {
        assert_eq!(
            TransformationId::WASHING_MACHINE.mask(),
            TransformationMask(0x40)
        );
    }
}
