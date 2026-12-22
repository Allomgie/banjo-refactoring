//! The golden snake heads of Mayahem Temple and the two doors beside them
//! (`overlays/ch/gold/snakehead.c`, overlay `chgoldsnakehead`, 10 functions).
//!
//! Six heads sit on the two sides of a plane of props; a head that is shot flies off and is
//! counted in a three-bit progress counter, and the sixth hit tells the gate ([`GATE`], with
//! [`switch::messages::SWITCH_PRESSED`](super::switch::messages::SWITCH_PRESSED)). The gate and
//! the treasure chamber's top door are doors of the door library, built here.
//!
//! | Original | Rust |
//! |---|---|
//! | `chgoldsnakehead_entrypoint_0`, `_1`, `_2` | [`head_info`], [`gate_info`], [`top_door_info`] |
//! | `func_80800024_chgoldsnakehead` | [`head_first_update`] |
//! | `func_8080015C_chgoldsnakehead` | [`head_update`] |
//! | `func_808002B4_chgoldsnakehead` | [`head_draw`] |
//! | `func_80800324_chgoldsnakehead` | [`head_hit`] |
//! | `func_808003A8_chgoldsnakehead` | [`head_on_message`] |
//! | `func_808003E0_chgoldsnakehead` | [`gate_first_update`] |
//! | `func_80800440_chgoldsnakehead` | [`top_door_first_update`] |
//!
//! - **\[D\] The services are one narrow trait.** [`GoldSnakeheadServices`] adds, to the
//!   breakables' [`BreakServices`], the callees whose port items are bound by more than the
//!   framework. The doors' descriptors hold the door library's own update and message hook,
//!   which need the library's world (as the dino switches' door does).
//! - **\[G\] A head without its twin or without its prop panics** (the original reads through
//!   the null pointer).

use super::breakables::BreakServices;
use super::door::{self, DoorOptions, DoorStart, DoorWorld};
use super::switch::messages::SWITCH_PRESSED;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::{Vec3, add_assign_direction, copy};
use bt_game_core::actors::framework::KindDataRef;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::{first_of_id, next_of_id};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::{ActorWorld, SoundScriptRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chgoldsnakehead`'s place in the overlay table.
pub const OVERLAY: u16 = 183;
/// The descriptor of the head (`D_80800508_chgoldsnakehead`).
pub const HEAD_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0508);
/// The descriptor of the gate (`D_80800550_chgoldsnakehead`).
pub const GATE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0550);
/// The descriptor of the top door (`D_80800598_chgoldsnakehead`).
pub const TOP_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0598);
/// The actor ids: the head, the gate and the top door.
pub const HEAD: ActorId = ActorId(0x10D);
pub const GATE: ActorId = ActorId(0x10E);
pub const TOP_DOOR: ActorId = ActorId(0x4C9);

/// The flag of the open gate, and the flag of the open top door.
pub const GATE_OPEN: GameFlag = GameFlag(0x18B);
pub const TOP_DOOR_OPEN: GameFlag = GameFlag(0x59C);
/// The id of the prop the heads mirror across.
const MIRROR_PROP: i32 = 0x1EA;
/// The first flag of the counter of hits, and its bits; the hits that open the gate.
const HITS_COUNTER: GameFlag = GameFlag(6);
const HITS_BITS: i32 = 3;
pub const HITS: i32 = 6;
/// The first placement value of the heads on the far side.
const FAR_SIDE: u32 = 0x33;

/// The head's states that act: starting to fly (the state it is hit into), and flying.
const STARTING_TO_FLY: u32 = 2;
const FLYING: u32 = 3;
/// The animation of a head that flies off.
const FLIGHT: AnimationIndex = AnimationIndex(3);
/// The animation a head that is hit starts with.
const HIT_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The music the head's flight starts, and its volume.
const FLIGHT_TRACK: i32 = 14;
const FLIGHT_VOLUME: i32 = 0x7FBC;
/// The ranges the flying head's turns are drawn from, and the step it turns by.
const PITCH_RANGE: (f32, f32) = (-10.0, 10.0);
const YAW_RANGE: (f32, f32) = (-15.0, 15.0);
const TURN_STEP: f32 = 5.0;
/// The range the flight's speed is drawn from (per second), and the yaw added to the heading.
const SPEED_RANGE: (f32, f32) = (50.0, 250.0);
const HEADING_YAW: f32 = 90.0;
/// How far in x the head flies before it fades out.
const FADE_DISTANCE: f32 = 125.0;

/// The doors' numbers: where they slide (yaw 0, pitch 90, straight up) and how far.
const SLIDE_YAW: f32 = 0.0;
const SLIDE_PITCH: f32 = 90.0;
const SLIDE_DISTANCE: f32 = 200.0;
/// The gate's options (deleted when open, and the library's bit 0x40) and sound preset, and its
/// event (the shot, its options).
const GATE_OPTIONS: DoorOptions = DoorOptions(0x41);
const GATE_SOUND_PRESET: usize = 5;
const GATE_SHOT: (u8, u16) = (6, 0x10);
/// The top door's options, seconds before it opens, sound preset, cutscene and event.
const TOP_DOOR_OPTIONS: DoorOptions = DoorOptions(0x60);
const TOP_DOOR_OPEN_DELAY: f32 = 3.0;
const TOP_DOOR_SOUND_PRESET: usize = 5;
const TOP_DOOR_CUTSCENE: u8 = 0xD;
const TOP_DOOR_SHOT: (u8, u16) = (0x2B, 0x2900);

/// The head's local block: where it was when it started to fly (words 0 to 2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snakehead {
    /// The position the flight started from.
    pub start: Vec3,
}

impl KindState for Snakehead {}

/// The heads' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnakeheadData {
    /// `D_808004F0_chgoldsnakehead`: the sound of the head's flight.
    pub flight_sound: SoundScriptRef,
}

/// What the heads and doors reach of the rest of the game besides the breakables' services: one
/// method per callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait GoldSnakeheadServices: BreakServices {
    /// Starts the animation of a state (`func_80101FDC`; `playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Starts a track with a volume of its own (`func_800FC63C`; `MusicWorld::start_track_at`).
    fn start_track_at(&mut self, track: i32, volume: i32);

    /// A counter of `bits` flag bits from `first` (`func_800DA564`;
    /// `ProgressWorld::progress_counter`).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;

    /// Stores a counter of `bits` flags (`func_800DA7A8`; `ProgressWorld::set_progress_counter`).
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);

    /// The first prop with an id near a point (`_gccubesearch_entrypoint_1`;
    /// `prop_search::first_prop_with_id_near`, `SpatialState + ActorWorld`).
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;

    /// A node prop's position (`_gspropctrl_entrypoint_11`; `NodeProps::position`,
    /// `SpatialState`).
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;

    /// The time of the last frame in seconds (`func_800D8FF8`; `FrameTime::delta`).
    fn frame_delta(&mut self) -> f32;

    /// Whether the cutscene of an id runs (`_glcutDll_entrypoint_19`;
    /// `cutscene::director::cutscene_runs`, `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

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

    /// Sets the seconds a door waits before it opens (`_chdoormake_entrypoint_6`;
    /// `door::set_open_delay`, `DoorWorld`).
    fn set_open_delay(&mut self, actor: ActorIndex, seconds: f32);

    /// Gives the door a sound preset (`_chdoormake_entrypoint_8`; `door::use_sound_preset`,
    /// `DoorWorld`).
    fn use_sound_preset(&mut self, actor: ActorIndex, preset: usize);

    /// Sets a door event's camera shot and its options (`_chdoormake_entrypoint_9`;
    /// `door::set_event`, `DoorWorld`).
    fn set_event(&mut self, actor: ActorIndex, index: usize, shot: u8, shot_options: u16);

    /// Sets the cutscene whose running step starts a door event's motion
    /// (`_chdoormake_entrypoint_12`; `door::set_event_cutscene`, `DoorWorld`).
    fn set_event_cutscene(&mut self, actor: ActorIndex, index: usize, cutscene: u8);
}

/// The kinds of the unit with the actor id each is registered under: the head, the gate and the
/// top door. The doors' descriptors hold the door library's update and message hook, which need
/// the library's world.
pub fn gold_snakehead_kinds<W: GoldSnakeheadServices + DoorWorld>() -> Vec<(ActorId, KindEntry<W>)>
{
    vec![
        (
            HEAD,
            KindEntry {
                data: HEAD_DATA,
                info: head_info::<W>,
            },
        ),
        (
            GATE,
            KindEntry {
                data: GATE_DATA,
                info: gate_info::<W>,
            },
        ),
        (
            TOP_DOOR,
            KindEntry {
                data: TOP_DOOR_DATA,
                info: top_door_info::<W>,
            },
        ),
    ]
}

/// The head's descriptor: the hooks of this module.
#[doc(alias = "chgoldsnakehead_entrypoint_0")]
pub fn head_info<W: GoldSnakeheadServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(head_update::<W> as ActorHook<W>),
        draw: Some(head_draw::<W> as DrawHook<W>),
        first_update: Some(head_first_update::<W> as ActorHook<W>),
        on_message: Some(head_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The gate's descriptor: the door library's update and message hook, and the gate's setup.
#[doc(alias = "chgoldsnakehead_entrypoint_1")]
pub fn gate_info<W: GoldSnakeheadServices + DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(gate_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The top door's descriptor: the door library's update and message hook, and the door's setup.
#[doc(alias = "chgoldsnakehead_entrypoint_2")]
pub fn top_door_info<W: GoldSnakeheadServices + DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(top_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Whether the head has not got past the mirror's plane.
fn behind_plane(plane_z: f32, z: f32) -> bool {
    plane_z <= z
}

/// Whether the flight has gone the fade distance beyond where it started.
fn faded_out(start_x: f32, flown: f32) -> bool {
    start_x + FADE_DISTANCE < flown
}

/// The head's state number.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// Sets the bit of the head's marker that says it is on the far side.
fn set_far_side<W: ActorWorld>(world: &mut W, actor: ActorIndex, far: bool) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the head has a marker");
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_marker_bit_13(far);
}

/// Whether the head's marker says it is on the far side.
fn is_far_side<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the head has a marker");
    world.markers().get(marker).packed.marker_bit_13()
}

/// The twin of a head: the other head with the same placement value.
///
/// # Panics
///
/// If there is none (the original reads through the null pointer).
fn twin_of<W: ActorWorld>(world: &W, head: ActorIndex) -> ActorIndex {
    let placement = world.actors().get(head).behaviour.placement_value();
    let id = i32::from(HEAD.0);
    let mut found = first_of_id(world.framework(), id);
    while let Some((candidate, mut cursor)) = found {
        if world.actors().get(candidate).behaviour.placement_value() == placement
            && candidate != head
        {
            return candidate;
        }
        found = next_of_id(world.framework(), id, &mut cursor).map(|next| (next, cursor));
    }
    panic!("the head has no twin")
}

/// The head is gone when the gate is open; a head on the near side of the plane takes its
/// twin's place, mirrored across the plane; the far side's heads are marked; the counter of hits
/// starts at 0.
#[doc(alias = "func_80800024_chgoldsnakehead")]
pub fn head_first_update<W: GoldSnakeheadServices>(world: &mut W, head: ActorIndex) {
    let position = world.actors().get(head).position;
    let prop = world.first_prop_with_id_near(MIRROR_PROP, &position);
    if world.progress_flag(GATE_OPEN) {
        world.mark_for_deletion(head);
        return;
    }
    let plane = world.prop_position(prop.expect("the head has its prop"));
    if behind_plane(plane.z, position.z) {
        let twin = world.actors().get(twin_of(world, head)).position;
        let this = world.actors_mut().get_mut(head);
        this.position.x = twin.x;
        this.position.y = twin.y;
        this.position.z = 2.0 * plane.z - twin.z;
    }
    let far = world.actors().get(head).behaviour.placement_value() >= FAR_SIDE;
    set_far_side(world, head, far);
    world.sync_marker_rotation(head);
    world.set_progress_counter(HITS_COUNTER, 0, HITS_BITS);
}

/// A head that is hit starts to fly (with a sound and music), turning at random and flying along
/// its heading, and fades out once it is far enough.
#[doc(alias = "func_8080015C_chgoldsnakehead")]
pub fn head_update<W: GoldSnakeheadServices>(world: &mut W, head: ActorIndex) {
    let state = kind_state(world, head);
    if !(STARTING_TO_FLY..=FLYING).contains(&state) {
        return;
    }
    if state == STARTING_TO_FLY {
        world.start_track_at(FLIGHT_TRACK, FLIGHT_VOLUME);
        let position = world.actors().get(head).position;
        copy(&mut local_mut::<W, Snakehead>(world, head).start, &position);
        let sound = world.content().interactables.gold_snakehead.flight_sound;
        world.play_one_shot(head, &position, sound);
        world.start_animation(head, FLIGHT);
    }
    let pitch = world.next_float_in(PITCH_RANGE.0, PITCH_RANGE.1);
    let yaw = world.next_float_in(YAW_RANGE.0, YAW_RANGE.1);
    let speed = world.next_float_in(SPEED_RANGE.0, SPEED_RANGE.1);
    let delta = world.frame_delta();
    let this = world.actors_mut().get_mut(head);
    this.target_pitch = pitch;
    this.target_yaw = yaw;
    this.turn_yaw_by(TURN_STEP);
    this.turn_pitch_by(TURN_STEP);
    let (heading_pitch, heading_yaw) = (this.rotation.x, this.rotation.y);
    add_assign_direction(
        &mut this.position,
        heading_pitch,
        heading_yaw + HEADING_YAW,
        speed * delta,
    );
    let flown = this.position.x;
    if faded_out(local::<W, Snakehead>(world, head).start.x, flown) {
        world.actors_mut().get_mut(head).start_fade_out_and_delete();
    }
}

/// The head shows the part of its model of its side, then the standard draw.
#[doc(alias = "func_808002B4_chgoldsnakehead")]
pub fn head_draw<W: GoldSnakeheadServices>(
    world: &mut W,
    head: ActorIndex,
    list: &mut DisplayList,
) {
    let far = is_far_side(world, head);
    world.set_part_selector(1, i32::from(!far));
    world.set_part_selector(2, i32::from(far));
    world.draw_standard(head, list);
}

/// A hit head stops being a target, starts to fly, and is counted; the sixth hit tells the gate.
#[doc(alias = "func_80800324_chgoldsnakehead")]
pub fn head_hit<W: GoldSnakeheadServices>(world: &mut W, head: ActorIndex) {
    set_collidable(world, head, false);
    world.start_animation(head, HIT_ANIMATION);
    {
        let this = world.actors_mut().get_mut(head);
        this.set_marker_fixed(false);
        this.set_active(true);
    }
    let hits = world.progress_counter(HITS_COUNTER, HITS_BITS) + 1;
    world.set_progress_counter(HITS_COUNTER, hits, HITS_BITS);
    if hits == HITS {
        send_to_actor_id(world, i32::from(GATE.0), SWITCH_PRESSED, 0);
    }
}

/// A shot hits the head.
#[doc(alias = "func_808003A8_chgoldsnakehead")]
pub fn head_on_message<W: GoldSnakeheadServices>(
    world: &mut W,
    head: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    head_hit(world, head);
    1
}

/// The gate: a sliding door that opens with its flag.
#[doc(alias = "func_808003E0_chgoldsnakehead")]
pub fn gate_first_update<W: GoldSnakeheadServices>(world: &mut W, gate: ActorIndex) {
    if world
        .make_sliding(
            gate,
            SLIDE_YAW,
            SLIDE_PITCH,
            SLIDE_DISTANCE,
            GATE_OPTIONS,
            Some(GATE_OPEN),
        )
        .exists()
    {
        world.use_sound_preset(gate, GATE_SOUND_PRESET);
        world.set_event(gate, 0, GATE_SHOT.0, GATE_SHOT.1);
    }
}

/// The treasure chamber's top door: a sliding door that opens with its flag after a delay and a
/// cutscene; it is gone once its flag is set and the cutscene is over.
#[doc(alias = "func_80800440_chgoldsnakehead")]
pub fn top_door_first_update<W: GoldSnakeheadServices>(world: &mut W, door: ActorIndex) {
    if world
        .make_sliding(
            door,
            SLIDE_YAW,
            SLIDE_PITCH,
            SLIDE_DISTANCE,
            TOP_DOOR_OPTIONS,
            Some(TOP_DOOR_OPEN),
        )
        .exists()
    {
        world.set_open_delay(door, TOP_DOOR_OPEN_DELAY);
        world.use_sound_preset(door, TOP_DOOR_SOUND_PRESET);
        world.set_event_cutscene(door, 0, TOP_DOOR_CUTSCENE);
        world.set_event(door, 0, TOP_DOOR_SHOT.0, TOP_DOOR_SHOT.1);
    }
    if world.progress_flag(TOP_DOOR_OPEN) && !world.cutscene_runs(i32::from(TOP_DOOR_CUTSCENE)) {
        world.mark_for_deletion(door);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The descriptors are the overlay's data at the original's addresses; the head's numbers are the original's.
    #[test]
    fn the_descriptors_and_the_numbers_are_the_originals() {
        assert_eq!(OVERLAY, 183);
        assert_eq!(HEAD_DATA, kind_data(183, 0x8080_0508));
        assert_eq!(GATE_DATA, kind_data(183, 0x8080_0550));
        assert_eq!(TOP_DOOR_DATA, kind_data(183, 0x8080_0598));
        assert_eq!(HITS, 6);
        assert_eq!(FADE_DISTANCE, 125.0);
    }

    /// The mirror's plane is reached when the head is exactly on it (the oracle's random positions never land on it).
    #[test]
    fn the_plane_counts_from_the_head_being_on_it() {
        assert!(behind_plane(3.0, 3.0));
        assert!(behind_plane(2.0, 3.0));
        assert!(!behind_plane(3.5, 3.0));
    }

    /// The head fades out only beyond the distance, not on it; the distance counts from where the flight started.
    #[test]
    fn the_head_fades_out_beyond_the_distance_only() {
        assert!(!faded_out(10.0, 10.0 + FADE_DISTANCE));
        assert!(faded_out(10.0, 10.0 + FADE_DISTANCE + 1.0));
        assert!(!faded_out(-10.0, 10.0));
        assert!(faded_out(-300.0, -100.0));
    }
}
