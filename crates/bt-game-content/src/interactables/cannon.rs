//! The cannons of Cloud Cuckooland (TU `ch/fantasy/cannon.c`, overlay `chfantasycannon`, 14
//! functions): a cannon fires the player along an arc at a target pad, with a camera that follows
//! the flight, and a pad plays a sound when the player steps off it.
//!
//! The cannon (actor id 0x47D) is a state machine over the territory's state number: 1 waits for
//! the player, 2 waits a second, 3 plays the firing animation and throws the player, 4 is the
//! flight, 5 the landing and 6 the pause before it is ready again. The target pad (actor id 0x47E)
//! has a placement number (its radius) that the cannon looks for.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chfantasycannon`, `func_80800028_chfantasycannon` | [`used_before`], [`mark_used`] |
//! | `func_80800050_chfantasycannon` | [`player_ready`] |
//! | `func_808000A4_chfantasycannon` | [`smoke`] |
//! | `func_8080010C_chfantasycannon` | [`first_update`] |
//! | `func_80800228_chfantasycannon` | [`update`] |
//! | `func_80800544_chfantasycannon` | [`enter_state`] |
//! | `func_808008B0_chfantasycannon` | [`update_camera`] |
//! | `func_808009B8_chfantasycannon` | [`find_free_view`] |
//! | `chfantasycannon_entrypoint_0`, `chfantasycannon_entrypoint_1` | [`cannon_info`], [`pad_info`] |
//! | `func_80800B84_chfantasycannon` | [`pad_draw`] |
//! | `func_80800BA4_chfantasycannon` | [`pad_first_update`] |
//! | `func_80800BDC_chfantasycannon` | [`pad_update`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`CannonServices`]); the kit's functions that need only the actors run for real.
//! - **\[D\] The state.** The local block is [`CannonState`] (the aim point in the words 0 to 2,
//!   where the player stood in 4 to 6); the data block 0 is [`CannonView`], the camera's three
//!   points (0x24 bytes). The saved retrace count is stored as a word in the actor's float
//!   `target_pitch` (the original's `unk50`), as its bits.
//! - **\[A\]** Q-5a4-9: the camera's blend factor is the ratio of two squared distances; for a
//!   cannon that stands on its aim point it is 0/0 = NaN, and the camera gets NaN coordinates
//!   as the original's has (no compare sees it).
//! - **\[A\]** The pad's test "nobody stands on it" is the original's `!standing_on`, true for
//!   the slot 0 only (an absent player is -1).

use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, OverlayRef, block, block_mut, local,
    local_mut,
};
use bt_core::math::angle::yaw_between_points;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::spatial::look_rotation;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::{MarkerId, clear_prop_flag, set_prop_flag};
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{ControlMask, InterruptId, PlayerSlot};
use bt_game_core::subsystems::camera::CameraRef;
use bt_game_core::subsystems::camera::pod::{PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The overlay `chfantasycannon`'s place in the overlay table.
const OVERLAY: OverlayRef = OverlayRef(606);
/// Where the cannon's descriptor lies in the overlay's data (`D_80800D30_chfantasycannon`).
const CANNON_DATA_OFFSET: u32 = 0xD30;
/// Where the pad's descriptor lies (`D_80800D78_chfantasycannon`).
const PAD_DATA_OFFSET: u32 = 0xD78;
/// The actor id of the cannon, and of its target pad.
const CANNON_ID: ActorId = ActorId(0x47D);
const PAD_ID: ActorId = ActorId(0x47E);

/// The first of the flags that say a cannon (by its placement number) has been used.
const FIRST_USED_FLAG: u16 = 0x55D;
/// The flag that says a prop (the actor 0x40E) has to be solid only while no cannon flies.
const BLOCKER_FLAG: GameFlag = GameFlag(0x1E1);
/// The actor id of that blocker.
const BLOCKER_ID: i32 = 0x40E;
/// The placement number of a pad that removes itself.
const REMOVED_PAD_VARIANT: u32 = 0x38;
/// The most pads the first update looks at.
const MAX_PADS: i32 = 20;

/// The states of the cannon.
const WAITING: u32 = 1;
const PAUSED: u32 = 2;
const FIRING: u32 = 3;
const FLYING: u32 = 4;
const LANDING: u32 = 5;
const RESTING: u32 = 6;

/// The cannon's firing animation: the times (in the animation's own seconds) at which the throw
/// is released, the player's control is taken and the sounds play.
const RELEASE_AT: f32 = 0.47;
const TAKE_CONTROL_AT: f32 = 0.16;
const WIND_UP_AT: f32 = 0.01;
/// How long the player is lifted into the barrel, in animation seconds, and the swing's height.
const LIFT_UNTIL: f32 = 0.3;
const LIFT_HEIGHT: f32 = 300.0;
/// The animation time from which the landing smoke starts, and at which the control mask is
/// released.
const SMOKE_FROM: f32 = 0.5;
/// The sounds (packed): the cannon's release, its wind-up and the pad's step-off.
const RELEASE_SOUND: u32 = 0x7FFB_5E0D;
const WIND_UP_SOUND: u32 = 0x665B_5E0C;
const STEP_OFF_SOUND: u32 = 0x731C_5699;
/// The control mask the player gets while it is thrown.
const THROWN_MASK: ControlMask = ControlMask(0x2E);
/// The interrupt that keeps the player flying.
const FLIGHT_INTERRUPT: InterruptId = InterruptId(140);
/// How long the cannon waits before it fires, before it is ready again.
const FIRE_DELAY: f32 = 1.0;
const READY_DELAY: f32 = 0.25;
/// How long the pad waits between its sounds.
const PAD_SOUND_DELAY: f32 = 0.5;
/// The keep-out sphere around the cannon: the radius per scale and its factor; the mask holds
/// the players, the camera and the eggs.
const KEEP_OUT_RADIUS: f32 = 226.0;
const KEEP_OUT_FACTOR: f32 = 0.75;
const KEEP_OUT_MASK: KeepOutMask = KeepOutMask(14);
/// The pod: its owner number and flags.
const POD_OWNER: PodOwner = PodOwner(45);
const POD_FLAGS: PodFlags = PodFlags(0x10804);
/// The frame pacing while the cannon is used.
const POD_RETRACES: i32 = 4;
/// The smoke: the emitter slot, and its height above the player.
const SMOKE_SLOT: usize = 0x1A;
const SMOKE_HEIGHT: f32 = 60.0;
/// How far the aim point lies in front of the pad and above it.
const AIM_BACK: f32 = -70.0;
const AIM_UP: f32 = 60.0;
/// The first throw's arc: the pitch, the distance of the target from the aim point, its speed
/// and gravity.
const FIRST_PITCH: f32 = 45.0;
const FIRST_DISTANCE: f32 = 1250.0;
const FIRST_SPEED: f32 = 50.0;
const FIRST_GRAVITY: f32 = -1250.0;
/// The later throws: the gravity, the height of the barrel above the cannon, the fastest speed.
const GRAVITY: f32 = -800.0;
const BARREL_HEIGHT: f32 = 350.0;
const MAX_SPEED: f32 = 1700.0;
/// The view search: the start of its sweep, its step, its ray's length and the pitches' base and
/// spread.
const SWEEP_START: i32 = 60;
const SWEEP_STEP: i32 = 12;
const RAY_LENGTH: f32 = 2000.0;
const RAY_PITCH_BASE: f32 = 25.0;
const RAY_PITCH_SPREAD: f32 = 10.0;

/// The cannon's local block: the point it aims at (words 0 to 2) and where the player stood when
/// it was loaded (words 4 to 6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CannonState {
    /// The aim point (the pad's position, pulled back and up).
    pub aim: Vec3,
    /// Where the player stood (the throw's start).
    pub player_start: Vec3,
}

impl KindState for CannonState {}

/// The cannon's data block 0 (0x24 bytes): the camera's eye and target at the cannon, and its
/// pose in flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CannonView {
    /// The camera's eye while the player is in the barrel (the viewpoint of the first shot).
    pub eye: Vec3,
    /// The camera's target in the barrel.
    pub target: Vec3,
    /// The eye of the flight's camera, found by [`find_free_view`].
    pub pose: Vec3,
}

impl KindState for CannonView {}

/// What the cannons ask of the world besides the actors, one method per original callee
/// outside the overlay that the oracle replaces by a stub.
pub trait CannonServices {
    /// `func_800D8FF8`, `func_800D9004`: the frame's time.
    fn frame_time(&mut self) -> FrameTime;
    /// `func_800DC0C0`: a float in 0 to 1.
    fn next_unit(&mut self) -> f32;
    /// `func_800BEF00`: the segment against the map; `to` is shortened by a hit.
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag.
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_8010C500`: whether the player is in the actor's territory.
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `func_800F54E4`: the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F64DC`: whether the player's state has the trait 0x400000.
    fn in_state_traits_400000(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5A00`: a player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5A00`, asked to write the position straight into the cannon's remembered start
    /// (the original passes the address of that field).
    fn player_start_position(&mut self, actor: ActorIndex, player: PlayerSlot) -> Vec3;
    /// `func_800B5BE4`: the particle emitter of a shared slot.
    fn slot_emitter(&mut self, slot: usize) -> EmitterId;
    /// `func_800BABB8` with the smoke's script (ROM content): runs it at a point.
    fn run_smoke_script(&mut self, emitter: EmitterId, position: &Vec3);
    /// `_gccubesearch_entrypoint_9`: the props with an id, at most `max`.
    fn props_with_id(&mut self, id: i32, max: i32) -> Vec<NodePropRef>;
    /// `_gspropctrl_entrypoint_8`: a node prop's radius, which a pad uses as its number.
    fn prop_radius(&mut self, prop: NodePropRef) -> u32;
    /// `_gspropctrl_entrypoint_11`: a node prop's position.
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// `_subaddieDll_entrypoint_1`: gives the actor the territory it stands in; whether there is
    /// one.
    fn assign_territory_here(&mut self, actor: ActorIndex) -> bool;
    /// `func_800FFA88`: marks the actor of a marker for deletion.
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);
    /// `func_800FFAB0`: marks an actor for deletion.
    fn mark_for_deletion(&mut self, actor: ActorIndex);
    /// `_sudeflect_entrypoint_0`: pushes what the mask selects out of a sphere.
    fn keep_out_of_sphere(
        &mut self,
        centre: &Vec3,
        y_offset: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `func_80101E14`: whether the actor's animation has passed a time since the last update.
    fn animation_has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101F24`: the actor's animation time.
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101DDC`: whether the actor's animation has stopped.
    fn animation_is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80102424`: plays an entry of the actor's animations (the state's).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800C3F48`: plays a packed sound.
    fn play_packed_sound(&mut self, packed: u32);
    /// `func_800F4CEC`: pushes a control mask of a player.
    fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
    /// `func_800F4CC0`: pops a player's control mask.
    fn pop_control_mask(&mut self, player: PlayerSlot);
    /// `func_800F8294`: places a player at a point.
    fn place_player(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F7B9C`: sends a player an interrupt.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800F6C5C`: whether the player has settled (is stable).
    fn player_is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7F98`: freezes or releases a player's input.
    fn set_input_frozen(&mut self, player: PlayerSlot, frozen: bool);
    /// `func_800F78EC`: throws a player to a point with a speed and a gravity.
    fn fire_to(&mut self, player: PlayerSlot, target: &Vec3, speed: f32, gravity: f32) -> bool;
    /// `_subaddiefind_entrypoint_2`: the first actor with an id.
    fn first_actor_of_id(&mut self, id: i32) -> Option<ActorIndex>;
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or
    /// to everywhere (`true`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `func_80100094`: fetches the actor's data block `slot`; the typed block is then read with
    /// [`block`] (the original asks for it where it uses it).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);
    /// `func_800F5EF8`: a player's camera.
    fn player_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_8010FFB0`: a camera's eye and target.
    fn camera_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    /// `_capod_entrypoint_2`: the pod takes the camera for a marker.
    fn enter_pod(&mut self, marker: MarkerId, owner: PodOwner, flags: PodFlags) -> bool;
    /// `_capod_entrypoint_8`: sets the pod's camera kind.
    fn set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_capod_entrypoint_1`: sets the pod's eye and target.
    fn set_pod_pose(&mut self, eye: &Vec3, target: &Vec3);
    /// `_capod_entrypoint_3`: lets the pod go.
    fn leave_pod(&mut self, keep_view: bool) -> i32;
    /// `func_80015184`: the frame pacing's least number of retraces.
    fn min_retraces(&mut self) -> i32;
    /// `func_80015178`: sets the frame pacing's least number of retraces.
    fn set_min_retraces(&mut self, retraces: i32);
    /// `_plsu_entrypoint_3`: the player standing on a marker.
    fn player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot;
    /// `func_80101870`: the standard draw of an actor.
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the cannons' functions need of the world.
pub trait CannonBounds: ActorWorld + CannonServices {}

impl<W> CannonBounds for W where W: ActorWorld + CannonServices {}

/// The descriptor of the cannon (`chfantasycannon_entrypoint_0`): its update and first update;
/// data block 0 is the camera's [`CannonView`].
#[doc(alias = "chfantasycannon_entrypoint_0")]
pub fn cannon_info<W: CannonBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        data_blocks: [Some(view_block), None],
        ..ActorInfo::default()
    }
}

/// The descriptor of the target pad (`chfantasycannon_entrypoint_1`).
#[doc(alias = "chfantasycannon_entrypoint_1")]
pub fn pad_info<W: CannonBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(pad_update::<W>),
        draw: Some(pad_draw::<W>),
        first_update: Some(pad_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The cannon's block 0, made when the actor is.
fn view_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(CannonView::default());
    block
}

/// The kinds of the overlay with the actor id each is registered under: the cannon and its pad.
pub fn cannon_kinds<W: CannonBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = |offset, info| KindEntry {
        data: KindDataRef {
            overlay: OVERLAY,
            offset,
        },
        info,
    };
    vec![
        (CANNON_ID, entry(CANNON_DATA_OFFSET, cannon_info::<W>)),
        (PAD_ID, entry(PAD_DATA_OFFSET, pad_info::<W>)),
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
        .expect("cannon: the actor has no marker")
}

/// The flag of the cannon: its placement number added to the first.
fn used_flag<W: ActorWorld>(world: &W, actor: ActorIndex) -> GameFlag {
    let number = world.actors().get(actor).behaviour.placement_value();
    GameFlag(FIRST_USED_FLAG + number as u16)
}

/// Whether the cannon has been used before (its flag is set).
#[doc(alias = "func_80800000_chfantasycannon")]
pub fn used_before<W: CannonBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let flag = used_flag(world, actor);
    world.flag_is_set(flag)
}

/// Remembers that the cannon has been used.
#[doc(alias = "func_80800028_chfantasycannon")]
pub fn mark_used<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let flag = used_flag(world, actor);
    world.set_flag(flag);
}

/// Whether the player is in the cannon's territory and in a state that the cannon may take over.
#[doc(alias = "func_80800050_chfantasycannon")]
pub fn player_ready<W: CannonBounds>(world: &mut W, actor: ActorIndex) -> bool {
    if !world.player_in_territory(actor) {
        return false;
    }
    let player = world.main_player();
    world.in_state_traits_400000(player)
}

/// A puff of smoke 60 units above the player.
#[doc(alias = "func_808000A4_chfantasycannon")]
pub fn smoke<W: CannonBounds>(world: &mut W) {
    let emitter = world.slot_emitter(SMOKE_SLOT);
    let player = world.main_player();
    let mut position = world.player_position(player);
    position.y += SMOKE_HEIGHT;
    world.run_smoke_script(emitter, &position);
}

/// The first update: finds the pad whose number is the cannon's and aims at it (70 units short
/// of it and 60 above), then looks for the camera's free view; a cannon without a territory or a
/// pad is deleted.
#[doc(alias = "func_8080010C_chfantasycannon")]
pub fn first_update<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let pads = world.props_with_id(i32::from(PAD_ID.0), MAX_PADS);
    let marker = marker_of(world, actor);
    if !world.assign_territory_here(actor) {
        world.mark_marker_for_deletion(marker);
        return;
    }
    let number = world.actors().get(actor).behaviour.placement_value();
    let mut found = false;
    for pad in pads {
        if world.prop_radius(pad) == number {
            let mut aim = world.prop_position(pad);
            let position = world.actors().get(actor).position;
            let yaw = yaw_between_points(&aim, &position);
            vec3::add_assign_xz_direction(&mut aim, yaw, AIM_BACK);
            aim.y += AIM_UP;
            local_mut::<W, CannonState>(world, actor).aim = aim;
            found = true;
            break;
        }
    }
    if !found {
        world.mark_marker_for_deletion(marker);
        return;
    }
    find_free_view(world, actor);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(false);
}

/// A frame of the cannon.
#[doc(alias = "func_80800228_chfantasycannon")]
pub fn update<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        WAITING => {
            if player_ready(world, actor) {
                enter_state(world, actor, FIRING);
                return;
            }
            let scale = world.actors().get(actor).scale;
            let radius = scale * KEEP_OUT_RADIUS * KEEP_OUT_FACTOR;
            let position = world.actors().get(actor).position;
            world.keep_out_of_sphere(&position, radius, radius, KEEP_OUT_MASK);
        }
        PAUSED => {
            if step_timer(world, actor) {
                enter_state(world, actor, FIRING);
            }
        }
        FIRING => fire(world, actor),
        FLYING => {
            if world.animation_is_stopped(actor) {
                enter_state(world, actor, LANDING);
            } else if world.animation_timer(actor) >= SMOKE_FROM {
                smoke(world);
                let latched = world.actors().get(actor).lifecycle.kind_latch();
                if !latched && world.animation_has_passed(actor, SMOKE_FROM) {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .lifecycle
                        .set_kind_latch(true);
                    let player = world.main_player();
                    world.pop_control_mask(player);
                }
            }
            keep_flying(world, actor);
        }
        LANDING => {
            smoke(world);
            let player = world.main_player();
            if world.player_is_stable(player) {
                enter_state(world, actor, RESTING);
            }
            keep_flying(world, actor);
        }
        RESTING => {
            if step_timer(world, actor) {
                enter_state(world, actor, WAITING);
                return;
            }
            update_camera(world, actor);
        }
        _ => {}
    }
}

/// Steps the cannon's wait timer (the original's `unk54`, here `target_yaw`) down; whether it ran
/// out.
fn step_timer<W: CannonBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let time = world.frame_time();
    let mut timer = world.actors().get(actor).target_yaw;
    let expired = time.step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).target_yaw = timer;
    expired
}

/// State 3: the firing animation; the player is lifted into the barrel and thrown at its end.
fn fire<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    if world.animation_has_passed(actor, RELEASE_AT) {
        world.play_packed_sound(RELEASE_SOUND);
        enter_state(world, actor, FLYING);
    }
    if world.animation_has_passed(actor, TAKE_CONTROL_AT) {
        let player = world.main_player();
        world.push_control_mask(player, THROWN_MASK);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(false);
    }
    if world.animation_has_passed(actor, WIND_UP_AT) {
        world.play_packed_sound(WIND_UP_SOUND);
    }
    if world.animation_timer(actor) <= LIFT_UNTIL {
        let time = world.animation_timer(actor);
        let t = remap_clamped(time, 0.0, TAKE_CONTROL_AT, 0.0, 1.0);
        let start = local::<W, CannonState>(world, actor).player_start;
        let position = world.actors().get(actor).position;
        let mut lifted = Vec3::default();
        lerp(&mut lifted, &start, &position, t);
        lifted.y += sin_degrees(t * 180.0) * LIFT_HEIGHT;
        let player = world.main_player();
        world.place_player(player, &lifted);
    }
}

/// Holds the player in flight and the camera behind it.
fn keep_flying<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    world.send_interrupt(player, FLIGHT_INTERRUPT);
    update_camera(world, actor);
}

/// Enters a state of the cannon and plays its animation.
#[doc(alias = "func_80800544_chfantasycannon")]
pub fn enter_state<W: CannonBounds>(world: &mut W, actor: ActorIndex, state: u32) {
    world.fetch_data_block(actor, 0);
    match state {
        WAITING => {
            world.reset_activity_radius(actor, false);
            let player = world.main_player();
            world.set_input_frozen(player, false);
            if world.actors().get(actor).lifecycle.kind_latch_2() {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_kind_latch_2(false);
                world.leave_pod(false);
            }
        }
        PAUSED => world.actors_mut().get_mut(actor).target_yaw = FIRE_DELAY,
        FIRING => start_firing(world, actor),
        FLYING => throw_player(world, actor),
        RESTING => {
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = READY_DELAY;
            let retraces = this.target_pitch.to_bits() as i32;
            world.set_min_retraces(retraces);
            mark_used(world, actor);
            if world.flag_is_set(BLOCKER_FLAG)
                && let Some(blocker) = world.first_actor_of_id(BLOCKER_ID)
            {
                set_prop_flag(world, blocker);
            }
        }
        _ => {}
    }
    world.play_animation(actor, AnimationIndex(state));
}

/// State 3 on entry: the pod takes the camera at the player's view, the player is frozen, and the
/// frame pacing is held.
fn start_firing<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    if world.flag_is_set(BLOCKER_FLAG)
        && let Some(blocker) = world.first_actor_of_id(BLOCKER_ID)
    {
        clear_prop_flag(world, blocker);
    }
    world.reset_activity_radius(actor, true);
    let player = world.main_player();
    let camera = world
        .player_camera(player)
        .expect("cannon: the player has no camera");
    let (eye, target) = world.camera_pose(camera);
    let marker = marker_of(world, actor);
    world.enter_pod(marker, POD_OWNER, POD_FLAGS);
    world.set_pod_camera_kind(PodCameraKind::NONE);
    world.set_pod_pose(&eye, &target);
    if used_before(world, actor) {
        let view = block_mut::<W, CannonView>(world, actor, 0);
        view.eye = eye;
        view.target = target;
    }
    let player = world.main_player();
    world.set_input_frozen(player, true);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(true);
    let player = world.main_player();
    let start = world.player_start_position(actor, player);
    local_mut::<W, CannonState>(world, actor).player_start = start;
    let retraces = world.min_retraces();
    world.actors_mut().get_mut(actor).target_pitch = f32::from_bits(retraces.cast_unsigned());
    world.set_min_retraces(POD_RETRACES);
}

/// State 4 on entry: the player is thrown. The first time the cannon is used the throw is the
/// fixed arc to a point 1250 units from the aim point; later it goes from the barrel to the aim
/// point with a speed that reaches it.
fn throw_player<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let aim = local::<W, CannonState>(world, actor).aim;
    let position = world.actors().get(actor).position;
    let (speed, gravity);
    if used_before(world, actor) {
        let mut offset = Vec3::default();
        vec3::set_direction(
            &mut offset,
            FIRST_PITCH,
            yaw_between_points(&aim, &position),
            FIRST_DISTANCE,
        );
        let target = Vec3::new(aim.x + offset.x, aim.y + offset.y, aim.z + offset.z);
        let player = world.main_player();
        world.place_player(player, &target);
        gravity = FIRST_GRAVITY;
        speed = FIRST_SPEED;
    } else {
        gravity = GRAVITY;
        let barrel = Vec3::new(position.x, position.y + BARREL_HEIGHT, position.z);
        let player = world.main_player();
        world.place_player(player, &barrel);
        let reach = MAX_SPEED * MAX_SPEED - (aim.y - barrel.y) * (gravity + gravity);
        speed = if reach > 0.0 { reach.sqrt() } else { MAX_SPEED };
    }
    let player = world.main_player();
    world.fire_to(player, &aim, speed, gravity);
}

/// Points the follow camera: in the barrel (a cannon used before) at its two stored points, in
/// flight from the free view at the aim point; a cannon not used before blends between the free
/// view and the barrel by how far the player has come.
#[doc(alias = "func_808008B0_chfantasycannon")]
pub fn update_camera<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let view = block::<W, CannonView>(world, actor, 0).clone();
    let aim = local::<W, CannonState>(world, actor).aim;
    let mut angles = Vec3::default();
    if used_before(world, actor) {
        if world.actors().get(actor).territory.kind_state() < FLYING {
            world.set_pod_pose(&view.eye, &view.target);
        } else {
            look_rotation(&mut angles, &aim, &view.pose);
            world.set_pod_pose(&view.pose, &angles);
        }
    } else {
        let player = world.main_player();
        let player_position = world.player_position(player);
        let position = world.actors().get(actor).position;
        let t = vec3::distance_squared(&player_position, &aim)
            / vec3::distance_squared(&position, &aim);
        let mut eye = Vec3::default();
        lerp(&mut eye, &view.pose, &view.eye, t);
        look_rotation(&mut angles, &player_position, &eye);
        world.set_pod_pose(&eye, &angles);
    }
}

/// Looks for the camera's free view: rays from the aim point out over the cannon's back, swept
/// in turn to the one side and the other until one reaches the cannon unhindered; the eye is the
/// middle of that ray's end and the cannon.
#[doc(alias = "func_808009B8_chfantasycannon")]
pub fn find_free_view<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let aim = local::<W, CannonState>(world, actor).aim;
    let position = world.actors().get(actor).position;
    let yaw = yaw_between_points(&position, &aim) - 180.0;
    let mut step = 5;
    let mut angle = SWEEP_START;
    let mut ray_end = Vec3::default();
    let mut normal = Vec3::default();
    loop {
        let mut offset = Vec3::default();
        let pitch = world.next_unit() * RAY_PITCH_SPREAD + RAY_PITCH_BASE;
        vec3::set_direction(&mut offset, pitch, angle as f32 + yaw, RAY_LENGTH);
        vec3::add(&mut ray_end, &aim, &offset);
        if world
            .map_segment_hit(&position, &mut ray_end, &mut normal, SurfaceFlags(0))
            .is_none()
        {
            break;
        }
        let pitch = world.next_unit() * RAY_PITCH_SPREAD + RAY_PITCH_BASE;
        vec3::set_direction(
            &mut offset,
            pitch,
            (step * -SWEEP_STEP) as f32 + yaw,
            RAY_LENGTH,
        );
        vec3::add(&mut ray_end, &aim, &offset);
        if world
            .map_segment_hit(&position, &mut ray_end, &mut normal, SurfaceFlags(0))
            .is_none()
        {
            break;
        }
        step += 1;
        angle += SWEEP_STEP;
        if step < 0 {
            break;
        }
    }
    let view = block_mut::<W, CannonView>(world, actor, 0);
    view.pose = ray_end;
    vec3::add(&mut view.eye, &ray_end, &position);
    vec3::scale_assign(&mut view.eye, 0.5);
}

/// The pad's draw: the standard draw.
#[doc(alias = "func_80800B84_chfantasycannon")]
pub fn pad_draw<W: CannonBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.standard_draw(actor, list);
}

/// The pad's first update: faces front; a pad with the number 0x38 deletes itself.
#[doc(alias = "func_80800BA4_chfantasycannon")]
pub fn pad_first_update<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = 0.0;
    if this.behaviour.placement_value() == REMOVED_PAD_VARIANT {
        world.mark_for_deletion(actor);
    }
}

/// A frame of the pad: when the player (slot 0) has stepped off it, a sound plays and the pad
/// waits half a second before it plays another.
#[doc(alias = "func_80800BDC_chfantasycannon")]
pub fn pad_update<W: CannonBounds>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let standing_on = world.player_standing_on(marker);
    if standing_on == PlayerSlot(0) {
        let time = world.frame_time();
        let mut timer = world.actors().get(actor).timer;
        let expired = time.step_timer_or_expire(&mut timer);
        let this = world.actors_mut().get_mut(actor);
        this.timer = timer;
        if expired && !this.lifecycle.kind_latch() {
            world.play_packed_sound(STEP_OFF_SOUND);
            world.actors_mut().get_mut(actor).timer = PAD_SOUND_DELAY;
        }
    }
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(standing_on == PlayerSlot(0));
}
