//! The bubble elevator between the Isle o' Hags' wasteland and Cloud Cuckooland (TU
//! `ch/bubbleelevator.c`, overlay `chbubbleelevator`, 7 functions): a bubble that only Banjo and
//! Kazooie may enter, that takes the player up under a camera shot and warps to the other map,
//! and that grows into place when the world opens.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chbubbleelevator` | [`first_update`] |
//! | `func_80800124_chbubbleelevator` | [`update`] |
//! | `func_808004DC_chbubbleelevator` | [`enter_state`] |
//! | `func_808008A8_chbubbleelevator` | [`raise`] |
//! | `func_8080090C_chbubbleelevator` | [`on_message`] |
//! | `func_80800A10_chbubbleelevator` | [`draw`] |
//! | `chbubbleelevator_entrypoint_0` | [`bubble_elevator_info`] |
//!
//! The states: 1 rides up, 2 waits for the warp, 3 shoots the player out at the top, 4 waits for
//! a player, 5 pulls the player in, 6 rides on, 7 warps, 8 is a closed world (the bubble is
//! inactive) and 9 grows the bubble in.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`BubbleElevatorServices`]). The two rows of the warp table are ROM content
//!   ([`BubbleWarp`], read through the content state, [`BubbleElevatorData`]; no callee of the original).
//! - **\[A\]** The state's row of the table is the presentation's `kind_index` (the original's
//!   `unk79_4`), set by the first update from the map: 1 in Cloud Cuckooland, 0 in the wasteland,
//!   untouched in any other map.
//! - **\[A\]** The saved retrace count is kept in the ids' `kind_value`; a count of 0 is not
//!   restored.

use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, OverlayRef, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::{pitch_and_yaw_between_points, yaw_between_points};
use bt_core::math::scalar::{remap_clamped, remap_cosine_eased};
use bt_core::math::trig::{cos_degrees, sin_degrees};
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{InterruptId, PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::cheats::Cheat;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::progress::world_unlocks::WorldIndex;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::transit::map_exits::{CCL_CLOUD_CUCKOOLAND, IOH_WASTELAND};
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chbubbleelevator`'s place in the overlay table.
const OVERLAY: OverlayRef = OverlayRef(600);
/// Where the descriptor lies in the overlay's data (`D_80800C58_chbubbleelevator`).
const DATA_OFFSET: u32 = 0xC58;
/// The marker kind of the bubble, as its descriptor registers it.
const ACTOR_ID: ActorId = ActorId(0x356);

/// The actor id of the prop the elevator rises towards, and of the actor that is told about the
/// shot's end.
const TARGET_PROP_ID: i32 = 0x299;
const CANARY_ID: i32 = 0x383;

/// The flags: the world is open, the player is riding, the warning has been given, and the
/// canary has been told.
const WORLD_OPEN: GameFlag = GameFlag(0x399);
const RIDING: GameFlag = GameFlag(0x6CA);
const WARNED: GameFlag = GameFlag(0x6EA);
const CANARY_MARY_IN_CCL: GameFlag = GameFlag(0x504);
/// The world whose opening the bubble waits for, the cheat that opens it and the cutscene that
/// stops the cheat.
const WORLD: WorldIndex = WorldIndex(7);
const OPEN_WORLDS_CHEAT: Cheat = Cheat(0xB);
const CHEAT_STOPPING_CUTSCENE: i32 = 0x81;

/// The states of the bubble.
const RIDING_UP: u32 = 1;
const WAITING_FOR_WARP: u32 = 2;
const SHOOTING_OUT: u32 = 3;
const WAITING: u32 = 4;
const PULLING_IN: u32 = 5;
const RIDING_ON: u32 = 6;
const WARPING: u32 = 7;
const CLOSED: u32 = 8;
const GROWING: u32 = 9;

/// The messages: the bubble is told to appear (with the seconds it grows), and the shot ends.
const APPEAR: Message = Message(7);
const SHOT_END: Message = Message::SHOT_END;
/// What the handler answers a message it takes, and one it only notes.
const HANDLED: i32 = 1;
const NOTED: i32 = 2;
const UNKNOWN: i32 = 0;

/// The seconds of the ride, and where the retrace pacing is held.
const RIDE_SECONDS: f32 = 5.0;
const PULL_IN_SECONDS: f32 = 4.75;
const RIDE_RETRACES: i32 = 3;
/// The seconds the player is shot out for, and the speed and gravity of that.
const SHOOT_SECONDS: f32 = 2.0;
const SHOOT_SPEED: f32 = 840.0;
const SHOOT_GRAVITY: f32 = -1500.0;
/// The seconds the bubble's wobble takes to settle.
const WOBBLE_SECONDS: f32 = 3.0;
/// The player's distance at which it counts as in the bubble.
const IN_BUBBLE_RADIUS: f32 = 50.0;
/// The keep-out cylinder around the bubble: the height above its centre and its radius, and the
/// mask of what it keeps out.
const KEEP_OUT_HEIGHT: f32 = 75.0;
const KEEP_OUT_RADIUS: f32 = 140.0;
const KEEP_OUT_MASK: KeepOutMask = KeepOutMask(0x1E);
/// The interrupt that holds the player in the ride.
const RIDE_INTERRUPT: InterruptId = InterruptId(0x7C);
/// Banjo-Kazooie (the transformation 1) in the mask of the player's allowed forms.
const BANJO_KAZOOIE: TransformationMask = TransformationMask(1);
/// The music track of the ride.
const RIDE_MUSIC: i32 = 0x4A;
/// The camera shots' flags of the ride up and the ride on.
const RIDE_SHOT_FLAGS: PodFlags = PodFlags(0x2001);
const RIDE_ON_SHOT_FLAGS: PodFlags = PodFlags(0x4001);
/// The sounds (packed): the shot out and the pull in, and the bubble's appearance.
const SHOT_SOUND: u32 = 0x665F_44B1;
const PULL_IN_SOUND: u32 = 0x7FF1_94D5;
const APPEAR_SOUND: u32 = 0x7FFF_468B;
/// The scale the bubble starts to grow from.
const GROW_FROM_SCALE: f32 = 0.05;
/// The warning's dialog, its options, its argument.
const WARNING_DIALOG: u32 = 0x1229;
const WARNING_OPTIONS: u32 = 3;
const WARNING_ARGUMENT: i16 = 0x6F;
/// The draw: the bubble's size above the actor's feet, how far it is moved towards the camera,
/// the wobble's range and its distance of view.
const DRAW_HEIGHT: f32 = 75.0;
const DRAW_TOWARDS_CAMERA: f32 = 75.0;
const WOBBLE_FROM: f32 = 0.075;
const WOBBLE_TO: f32 = 0.2;
const VIEW_DISTANCE: f32 = 4000.0;

/// A row of the bubble's warp table (`BubbleWarpData`, ROM content): the two camera shots of the
/// ride, the map and entrance it warps to, the height of the rise and the loop sound's pitch at
/// the start and the end of the ride.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BubbleWarp {
    /// The node of the ride up's camera shot, also what the shot's end message carries.
    pub shot: u8,
    /// The node of the ride on's camera shot.
    pub ride_on_shot: u8,
    /// The entrance of the map warped to.
    pub entrance: u32,
    /// The map warped to.
    pub map: u32,
    /// The height of the rise (negative for the way down).
    pub rise: f32,
    /// The loop sound's pitch at the start of the ride.
    pub pitch_from: f32,
    /// The loop sound's pitch at its end.
    pub pitch_to: f32,
}

/// The bubble's ROM content: the two rows of the warp table (`D_80800C20_chbubbleelevator`, 0x18
/// bytes each; the actor's `kind_index` picks the row). The loop sound's table
/// (`D_80800C50_chbubbleelevator`) and the descriptor (`D_80800C58_chbubbleelevator`) are places
/// only. Left unloaded (default) until the world loads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BubbleElevatorData {
    /// The warp table's rows.
    pub warp: [BubbleWarp; 2],
}

/// The bubble's local block: the prop's position it rises towards (words 0 to 2), the height it
/// stands at (3), the seconds it has to grow and has grown (4, 5) and the seconds of the shot out
/// (7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BubbleElevatorState {
    /// The point the player is aimed at and the bubble turns the player to.
    pub point: Vec3,
    /// The height of the bubble at rest.
    pub base_height: f32,
    /// The seconds left of the growing in (word 4).
    pub grow_timer: f32,
    /// The seconds the growing in takes (word 5).
    pub grow_duration: f32,
    /// The seconds the keep-out stays on after the shot out (word 7).
    pub timer: f32,
}

impl KindState for BubbleElevatorState {}

/// What the bubble elevator asks of the world besides the actors, one method per original callee
/// outside the overlay that the oracle replaces by a stub.
pub trait BubbleElevatorServices {
    /// `func_800D8FF8`, `func_800D9004`: the frame's time.
    fn frame_time(&mut self) -> FrameTime;
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag.
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag.
    fn clear_flag(&mut self, flag: GameFlag);
    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> MapId;
    /// `_sujiggy_entrypoint_20`: whether a world's entrance may open.
    fn entrance_may_open(&mut self, world: WorldIndex) -> bool;
    /// `func_800D3E40`: whether a cheat is on.
    fn cheat_active(&mut self, cheat: Cheat) -> bool;
    /// `_glcutDll_entrypoint_19`: whether a cutscene runs.
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    /// `_gccubesearch_entrypoint_0`: the first prop with an id near an actor.
    fn first_prop_with_id_near_actor(&mut self, id: i32, actor: ActorIndex) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`: a node prop's position.
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// `func_800F54E4`: the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`: a player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F8294`: places a player at a point.
    fn place_player(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F832C`: sets a player's rotation.
    fn set_player_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    /// `func_800F7B9C`: sends a player an interrupt.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800F80E4`: lets a player throw eggs (1) or not (0).
    fn set_egg_block(&mut self, player: PlayerSlot, allowed: i32);
    /// `func_800F78EC`: throws a player to a point with a speed and a gravity.
    fn fire_to(&mut self, player: PlayerSlot, target: &Vec3, speed: f32, gravity: f32) -> bool;
    /// `func_800F64A4`: whether the player is one of the forms in a mask.
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `func_8010C500`: whether the player is in the actor's territory.
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `_sudeflect_entrypoint_0`: pushes what the mask selects out of a sphere.
    fn keep_out_of_sphere(
        &mut self,
        centre: &Vec3,
        y_offset: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog.
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_capod_entrypoint_13`: the camera shot of a node for the main player, held by a marker.
    fn enter_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `func_80015184`: the frame pacing's least number of retraces.
    fn min_retraces(&mut self) -> i32;
    /// `func_80015178`: sets the frame pacing's least number of retraces.
    fn set_min_retraces(&mut self, retraces: i32);
    /// `func_800FC6B0`: starts a music track if it is free.
    fn start_music_if_free(&mut self, track: i32);
    /// `func_800FC74C`: stops a music track.
    fn stop_music(&mut self, track: i32);
    /// `func_800C3F48`: plays a packed sound.
    fn play_packed_sound(&mut self, packed: u32);
    /// `_subaddieaudioloop_entrypoint_4` with the elevator's sound (ROM content): keeps the
    /// actor's loop sound going at a position.
    fn update_loop_sound(&mut self, actor: ActorIndex, position: &Vec3);
    /// `_subaddieaudioloop_entrypoint_0`: sets the pitch of the actor's loop sound.
    fn set_loop_pitch(&mut self, actor: ActorIndex, pitch: f32);
    /// `_subaddieaudioloop_entrypoint_2`: stops the loop sound of the actor.
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `_gcgoto_entrypoint_1`: warps to a map through an entrance.
    fn warp_to(&mut self, map: MapId, entrance: i32);
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or
    /// to everywhere (`true`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `func_80101FDC`: starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800E3980`: the current view's position.
    fn view_position(&mut self) -> Vec3;
    /// `_chbubble_entrypoint_0`: draws the bubble; whether it was drawn.
    fn draw_bubble(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        scale_xy: [f32; 2],
        scale: f32,
        distance: f32,
    ) -> bool;
}

/// What the bubble elevator's functions need of the world.
pub trait BubbleElevatorBounds: ActorWorld + ContentWorld + BubbleElevatorServices {}

impl<W> BubbleElevatorBounds for W where W: ActorWorld + ContentWorld + BubbleElevatorServices {}

/// The descriptor of the bubble elevator (`chbubbleelevator_entrypoint_0`).
#[doc(alias = "chbubbleelevator_entrypoint_0")]
pub fn bubble_elevator_info<W: BubbleElevatorBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kind's entry for the registry, with the actor id it is registered under.
pub fn bubble_elevator_kinds<W: BubbleElevatorBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    let data = KindDataRef {
        overlay: OVERLAY,
        offset: DATA_OFFSET,
    };
    vec![(
        ACTOR_ID,
        KindEntry {
            data,
            info: bubble_elevator_info::<W>,
        },
    )]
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
        .expect("bubble elevator: the actor has no marker")
}

/// The actor's row of the warp table.
fn row_of<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) -> BubbleWarp {
    let row = world.actors().get(actor).presentation.kind_index();
    world.content().interactables.bubble_elevator.warp[row as usize]
}

/// The setup: remembers the height, finds the prop it rises to, picks the table's row from the
/// map and starts in the state the world's progress asks for.
#[doc(alias = "func_80800000_chbubbleelevator")]
pub fn first_update<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    let height = world.actors().get(actor).position.y;
    local_mut::<W, BubbleElevatorState>(world, actor).base_height = height;
    if let Some(prop) = world.first_prop_with_id_near_actor(TARGET_PROP_ID, actor) {
        let point = world.prop_position(prop);
        local_mut::<W, BubbleElevatorState>(world, actor).point = point;
    }
    let map = world.current_map();
    if map != CCL_CLOUD_CUCKOOLAND {
        if map == IOH_WASTELAND {
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_kind_index(0);
        }
    } else {
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_kind_index(1);
    }
    if world.entrance_may_open(WORLD) {
        world.set_flag(WORLD_OPEN);
    }
    let mut cheat_opens = world.cheat_active(OPEN_WORLDS_CHEAT);
    if cheat_opens {
        cheat_opens = !world.cutscene_runs(CHEAT_STOPPING_CUTSCENE);
    }
    if !world.flag_is_set(WORLD_OPEN) && !cheat_opens {
        enter_state(world, actor, CLOSED);
    } else if world.flag_is_set(RIDING) {
        enter_state(world, actor, RIDING_UP);
    } else {
        enter_state(world, actor, WAITING);
    }
    let this = world.actors_mut().get_mut(actor);
    this.target_pitch = 0.0;
    this.target_yaw = 0.0;
}

/// The loop sound of the ride at the ride's time, and the player held at the bubble.
fn hold_rider<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.update_loop_sound(actor, &position);
    let timer = world.actors().get(actor).timer;
    let row = row_of(world, actor);
    let pitch = remap_cosine_eased(timer, 0.0, RIDE_SECONDS, row.pitch_from, row.pitch_to);
    world.set_loop_pitch(actor, pitch);
    let player = world.main_player();
    world.place_player(player, &position);
}

/// Steps the actor's timer (the original's `unk58`) down; whether it ran out.
fn step_timer<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let time = world.frame_time();
    let mut timer = world.actors().get(actor).timer;
    let expired = time.step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    expired
}

/// Pushes what is not allowed in out of the bubble.
fn repel<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.keep_out_of_sphere(&position, KEEP_OUT_HEIGHT, KEEP_OUT_RADIUS, KEEP_OUT_MASK);
}

/// A frame of the bubble.
#[doc(alias = "func_80800124_chbubbleelevator")]
pub fn update<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    raise(world, actor);
    let state = world.actors().get(actor).territory.kind_state();
    match state {
        RIDING_UP => {
            if step_timer(world, actor) {
                enter_state(world, actor, WAITING_FOR_WARP);
            }
            hold_rider(world, actor);
        }
        WAITING_FOR_WARP => {
            let position = world.actors().get(actor).position;
            let player = world.main_player();
            world.place_player(player, &position);
        }
        SHOOTING_OUT => {
            if local::<W, BubbleElevatorState>(world, actor).timer < 1.0 {
                repel(world, actor);
            }
            let time = world.frame_time();
            let mut timer = local::<W, BubbleElevatorState>(world, actor).timer;
            let expired = time.step_timer_or_expire(&mut timer);
            local_mut::<W, BubbleElevatorState>(world, actor).timer = timer;
            if expired {
                enter_state(world, actor, WAITING);
            }
        }
        WAITING => {
            let mut push_player = false;
            if world.player_in_territory(actor) {
                let player = world.main_player();
                if world.has_transformation_in(player, BANJO_KAZOOIE) {
                    enter_state(world, actor, PULLING_IN);
                } else {
                    if !world.flag_is_set(WARNED) {
                        world.set_flag(WARNED);
                        let marker = marker_of(world, actor);
                        let position = world.actors().get(actor).position;
                        world.start_dialog(
                            Some(marker),
                            WARNING_DIALOG,
                            WARNING_OPTIONS,
                            &position,
                            WARNING_ARGUMENT,
                        );
                    }
                    push_player = true;
                }
            } else {
                push_player = true;
            }
            if push_player {
                repel(world, actor);
            }
        }
        PULLING_IN => {
            let player = world.main_player();
            let player_position = world.player_position(player);
            let position = world.actors().get(actor).position;
            if bt_core::math::geometry::is_point_in_sphere(
                &position,
                IN_BUBBLE_RADIUS,
                &player_position,
            ) {
                enter_state(world, actor, RIDING_ON);
            }
        }
        RIDING_ON => {
            let time = world.frame_time();
            let mut timer = world.actors().get(actor).timer;
            let reached = time.count_up_to_limit(&mut timer, PULL_IN_SECONDS);
            world.actors_mut().get_mut(actor).timer = timer;
            if reached {
                enter_state(world, actor, WARPING);
            }
            hold_rider(world, actor);
        }
        WARPING => {
            let time = world.frame_time();
            let mut timer = world.actors().get(actor).timer;
            time.count_up_to_limit(&mut timer, RIDE_SECONDS);
            world.actors_mut().get_mut(actor).timer = timer;
            enter_state(world, actor, RIDING_UP);
            hold_rider(world, actor);
        }
        GROWING => {
            let time = world.frame_time();
            let mut timer = local::<W, BubbleElevatorState>(world, actor).grow_timer;
            let expired = time.step_timer_or_expire(&mut timer);
            local_mut::<W, BubbleElevatorState>(world, actor).grow_timer = timer;
            if expired {
                world.set_flag(WORLD_OPEN);
                enter_state(world, actor, WAITING);
            }
            let duration = local::<W, BubbleElevatorState>(world, actor).grow_duration;
            let timer = local::<W, BubbleElevatorState>(world, actor).grow_timer;
            world.actors_mut().get_mut(actor).scale =
                remap_cosine_eased(timer, duration, 0.0, GROW_FROM_SCALE, 1.0);
        }
        _ => {}
    }
}

/// Enters a state of the bubble: sets its timers, camera and player up, and starts its animation.
#[doc(alias = "func_808004DC_chbubbleelevator")]
pub fn enter_state<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex, state: u32) {
    match state {
        RIDING_UP => {
            world.actors_mut().get_mut(actor).timer = RIDE_SECONDS;
            raise(world, actor);
            let player = world.main_player();
            world.send_interrupt(player, RIDE_INTERRUPT);
            let position = world.actors().get(actor).position;
            let player = world.main_player();
            world.place_player(player, &position);
            let point = local::<W, BubbleElevatorState>(world, actor).point;
            let facing = Vec3::new(0.0, yaw_between_points(&position, &point), 0.0);
            let player = world.main_player();
            world.set_player_rotation(player, &facing);
            let player = world.main_player();
            world.set_egg_block(player, 0);
            let marker = marker_of(world, actor);
            let row = row_of(world, actor);
            world.enter_node_camera(
                Some(marker),
                Some(marker),
                i32::from(row.shot),
                RIDE_SHOT_FLAGS,
            );
            hold_retraces(world, actor);
            local_mut::<W, BubbleElevatorState>(world, actor).timer = 0.0;
            world.reset_activity_radius(actor, true);
            world.start_music_if_free(RIDE_MUSIC);
        }
        SHOOTING_OUT => {
            world.play_packed_sound(SHOT_SOUND);
            world.clear_flag(RIDING);
            world.actors_mut().get_mut(actor).timer = 0.0;
            raise(world, actor);
            let point = local::<W, BubbleElevatorState>(world, actor).point;
            let player = world.main_player();
            world.fire_to(player, &point, SHOOT_SPEED, SHOOT_GRAVITY);
            local_mut::<W, BubbleElevatorState>(world, actor).timer = SHOOT_SECONDS;
            world.actors_mut().get_mut(actor).target_pitch = WOBBLE_SECONDS;
            world.stop_loop_sound(actor);
            world.stop_music(RIDE_MUSIC);
            let player = world.main_player();
            world.set_egg_block(player, 1);
        }
        WAITING => {
            local_mut::<W, BubbleElevatorState>(world, actor).timer = 0.0;
            world.actors_mut().get_mut(actor).timer = 0.0;
            world.reset_activity_radius(actor, false);
            let saved = world.actors().get(actor).ids.kind_value();
            if saved != 0 {
                world.set_min_retraces(saved as i32);
            }
        }
        PULLING_IN => {
            world.play_packed_sound(PULL_IN_SOUND);
            let position = world.actors().get(actor).position;
            let player = world.main_player();
            world.fire_to(player, &position, SHOOT_SPEED, SHOOT_GRAVITY);
            world.reset_activity_radius(actor, true);
        }
        RIDING_ON => {
            world.play_packed_sound(SHOT_SOUND);
            world.start_music_if_free(RIDE_MUSIC);
            world.set_flag(RIDING);
            world.actors_mut().get_mut(actor).timer = 0.0;
            raise(world, actor);
            let player = world.main_player();
            world.send_interrupt(player, RIDE_INTERRUPT);
            let player = world.main_player();
            world.set_egg_block(player, 0);
            let position = world.actors().get(actor).position;
            let player = world.main_player();
            world.place_player(player, &position);
            let marker = marker_of(world, actor);
            let row = row_of(world, actor);
            world.enter_node_camera(
                Some(marker),
                Some(marker),
                i32::from(row.ride_on_shot),
                RIDE_ON_SHOT_FLAGS,
            );
            hold_retraces(world, actor);
            world.actors_mut().get_mut(actor).target_pitch = WOBBLE_SECONDS;
        }
        WARPING => {
            let row = row_of(world, actor);
            world.warp_to(MapId(row.map as u16), row.entrance as i32);
            world.stop_loop_sound(actor);
            world.stop_music(RIDE_MUSIC);
        }
        CLOSED => world.actors_mut().get_mut(actor).set_active(false),
        GROWING => {
            world.actors_mut().get_mut(actor).set_active(true);
            world.reset_activity_radius(actor, true);
            let this = world.actors_mut().get_mut(actor);
            this.scale = GROW_FROM_SCALE;
            this.target_pitch = WOBBLE_SECONDS;
            let state = local_mut::<W, BubbleElevatorState>(world, actor);
            state.grow_timer = state.grow_duration;
            world.play_packed_sound(APPEAR_SOUND);
        }
        _ => {}
    }
    world.start_animation(actor, AnimationIndex(state));
}

/// Saves the frame pacing in the actor's `kind_value` and holds it at three retraces.
fn hold_retraces<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    let retraces = world.min_retraces();
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_kind_value(retraces as u32);
    world.set_min_retraces(RIDE_RETRACES);
}

/// Puts the bubble at its height for the ride's time: the base height plus the row's rise
/// scaled by the time.
#[doc(alias = "func_808008A8_chbubbleelevator")]
pub fn raise<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex) {
    let row = row_of(world, actor);
    let timer = world.actors().get(actor).timer;
    let base = local::<W, BubbleElevatorState>(world, actor).base_height;
    world.actors_mut().get_mut(actor).position.y =
        remap_cosine_eased(timer, 0.0, RIDE_SECONDS, 0.0, row.rise) + base;
}

/// The messages: to appear (with the seconds to grow in), and the end of a camera shot (the
/// ride's shot starts the shooting out, and the canary in Cloud Cuckooland is told).
#[doc(alias = "func_8080090C_chbubbleelevator")]
pub fn on_message<W: BubbleElevatorBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == APPEAR {
        local_mut::<W, BubbleElevatorState>(world, actor).grow_duration = argument as f32;
        enter_state(world, actor, GROWING);
        return HANDLED;
    }
    if message != SHOT_END {
        return UNKNOWN;
    }
    let shot = i32::from(row_of(world, actor).shot);
    if argument == shot {
        enter_state(world, actor, SHOOTING_OUT);
    }
    let shot = i32::from(row_of(world, actor).shot);
    if world.current_map() == CCL_CLOUD_CUCKOOLAND
        && argument == shot
        && !world.flag_is_set(CANARY_MARY_IN_CCL)
    {
        return send_to_actor_id(world, CANARY_ID, SHOT_END, argument);
    }
    NOTED
}

/// The draw: the bubble, placed 75 units above the actor and moved towards the camera, wobbling
/// the more the less time has passed since it was entered.
#[doc(alias = "func_80800A10_chbubbleelevator")]
pub fn draw<W: BubbleElevatorBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.actors().get(actor).territory.kind_state() == CLOSED {
        return;
    }
    let time = world.frame_time();
    let this = world.actors_mut().get_mut(actor);
    time.step_timer_or_expire(&mut this.target_pitch);
    this.target_yaw +=
        time.delta() * remap_clamped(this.target_pitch, 0.0, WOBBLE_SECONDS, 1.0, WOBBLE_SECONDS);
    if this.target_yaw > 1.0 {
        this.target_yaw -= 1.0;
    }
    let angle = this.target_yaw * 360.0;
    let wobble = remap_clamped(
        this.target_pitch,
        0.0,
        WOBBLE_SECONDS,
        WOBBLE_FROM,
        WOBBLE_TO,
    );
    let scale = this.scale;
    let mut position = this.position;
    position.y += DRAW_HEIGHT;
    let camera = world.view_position();
    let mut angles = Vec3::default();
    pitch_and_yaw_between_points(&position, &camera, &mut angles);
    let mut towards = Vec3::default();
    vec3::set_direction_from_angles(&mut towards, &angles, DRAW_TOWARDS_CAMERA);
    vec3::add_assign(&mut position, &towards);
    let scale_xy = [
        sin_degrees(angle) * wobble + 1.0,
        cos_degrees(angle) * wobble + 1.0,
    ];
    let drawn = world.draw_bubble(list, &position, scale_xy, scale, VIEW_DISTANCE);
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_drawn_this_frame(drawn);
}
