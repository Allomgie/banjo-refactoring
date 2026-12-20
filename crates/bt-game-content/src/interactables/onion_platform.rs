//! The floating onion platforms of Cloud Cuckooland (TU `ch/fantasy/onion.c`, overlay
//! `chfantasyonion`, 6 functions): a platform moves along a spline, carries and turns its rider,
//! bobs when landed on, holds the frame pacing at four retraces while ridden and draws a shadow
//! that a z-buffer probe below it says is visible.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chfantasyonion` | [`probe_ground`] |
//! | `func_808000BC_chfantasyonion` | [`first_update`] |
//! | `func_80800254_chfantasyonion` | [`update`] |
//! | `func_80800624_chfantasyonion` | [`draw`] |
//! | `func_808006E0_chfantasyonion` | [`on_remove`] |
//! | `chfantasyonion_entrypoint_0` | [`onion_platform_info`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per original callee outside the TU that the oracle
//!   replaces by a stub ([`OnionPlatformServices`]); the probe calls are the world's
//!   [`OcclusionWorld`].
//! - **\[A\]** The block's rider word is a float that holds the rider's slot, -1 for none. The
//!   first update does not set it, so the first frame of a platform that nobody stands on
//!   restores the retraces from the (zero) saved count, as the original does.
//! - **\[A\]** The spline word holds the path's number as a float; the original converts it back
//!   with a truncation each time it uses it ([`truncate_to_i32`] stops on a value that is not an
//!   index).

use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, OverlayRef, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{fmod, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, OcclusionWorld};
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::actors::player::{MovementClass, PlayerSlot};
use bt_game_core::subsystems::paths::PathId;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::occlusion::{ProbeMode, Visibility};

/// The overlay `chfantasyonion`'s place in the overlay table.
const OVERLAY: OverlayRef = OverlayRef(607);
/// Where the descriptor lies in the overlay's data (`D_80800754_chfantasyonion`).
const DATA_OFFSET: u32 = 0x754;
/// The actor id of the platform.
const ACTOR_ID: ActorId = ActorId(0x47F);

/// The platform's moving state (the other state, 1, is waiting and does nothing).
const STATE_MOVING: u32 = 2;
/// The animation the platform starts: its slow turn.
const MOVING_ANIMATION: AnimationIndex = AnimationIndex(2);

/// The movement class of a player that stands on the platform for good; any other class is
/// knocked off.
const RIDER_CLASS: MovementClass = MovementClass(0xC);
/// The kind of hit that knocks a rider off.
const KNOCK_OFF_HIT: i32 = 4;

/// The retraces the frame is held at while the platform is ridden.
const RIDE_RETRACES: i32 = 4;
/// The seconds the platform bobs after it is landed on.
const BOB_SECONDS: f32 = 3.0;
/// The bob's swing: turns of the sine over the time, and the height at its start.
const BOB_TURNS: f32 = 2160.0;
const BOB_HEIGHT: f32 = 20.0;

/// How the yaw follows the spline: the damping, the dead zone and the step's limit.
const YAW_FACTOR: f32 = 0.05;
const YAW_DEAD_ZONE: f32 = 0.01;
const YAW_MAX_STEP: f32 = 4.0;

/// The rotation y from which the platform starts forwards, and the period of its remainder.
const FORWARD_FROM_YAW: f32 = 99.0;
const YAW_PERIOD: f32 = 100.0;
/// The units of the variant that make one second of the move.
const VARIANT_PER_SECOND: i32 = 10;
/// A spline whose ends are this close (per axis) is a loop.
const LOOP_TOLERANCE: f32 = 200.0;

/// The probe below the platform: where it starts above the platform, how far down it looks, the
/// tolerance of its sample.
const PROBE_ABOVE: f32 = 250.0;
const PROBE_DEPTH: f32 = 1400.0;
const PROBE_TOLERANCE: f32 = 300.0;

/// The shadow: the asset it draws, how far the platform is above the ground where it is darkest
/// and lightest, and the two opacities.
const SHADOW_ASSET: u16 = 0x637;
const SHADOW_NEAR: f32 = 1400.0;
const SHADOW_FAR: f32 = 0.0;
const SHADOW_FAINT: f32 = 0.25;
const SHADOW_FULL: f32 = 1.0;
/// The platform's ROM content: the rotation the shadow is drawn with, a table of three angles
/// (`D_80800748_chfantasyonion`). Left unloaded (default) until the world loads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnionPlatformData {
    /// The shadow's rotation.
    pub shadow_rotation: Vec3,
}

/// The platform's local block, named by use: the probe's handle (word 0), the seconds until the
/// move flips (3), the ground's height (4), the rider's slot as a float (5), the bob's timer (6)
/// and the spline's number as a float (7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnionState {
    /// The z-buffer probe's handle, 0 for none (word 0; its low byte is the handle).
    pub probe: u32,
    /// The seconds until the platform turns round or the spline's parameter wraps (word 3).
    pub move_timer: f32,
    /// The height of the ground below the platform (word 4).
    pub ground: f32,
    /// The slot of the player that stood on the platform last frame, -1 for none (word 5).
    pub rider: f32,
    /// The bob's remaining seconds (word 6).
    pub bob_timer: f32,
    /// The number of the platform's path (word 7).
    pub spline: f32,
}

impl KindState for OnionState {}

/// What the platform asks of the world besides the actors and the probes, one method per
/// original callee outside the overlay that the oracle replaces by a stub (R-reach).
pub trait OnionPlatformServices {
    /// `func_800D8FF8`, `func_800D9004`: the frame's time.
    fn frame_time(&mut self) -> FrameTime;
    /// `func_800DC0C0`: a float in 0 to 1.
    fn next_unit(&mut self) -> f32;
    /// `func_800BEF00`: the segment against the map; `to` is shortened by a hit and `normal`
    /// holds the hit's normal.
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800E88E4`: the visibility of a probe on the screen of the current view.
    fn probe_visibility_on_current_view(&mut self, handle: u8) -> Visibility;
    /// `func_8010568C`: whether the actor has a path (the port's `has_path`).
    fn has_path(&mut self, actor: ActorIndex, delete_if_not: bool) -> bool;
    /// `func_80105634`: lets the actor's path follower go.
    fn release_path_follower(&mut self, actor: ActorIndex);
    /// `_glsplinefind_entrypoint_3`: the path that passes a point.
    fn find_path_at_point(&mut self, position: &Vec3) -> PathId;
    /// `func_800D7520` with `func_800C7A68`: the point of the path at the parameter `t`.
    fn path_position(&mut self, path: PathId, t: f32) -> Vec3;
    /// `func_800D7520` with `func_800C7A68`, written into the actor's own position: the point of
    /// the path at the parameter `t`, which is also the result.
    fn place_on_path(&mut self, actor: ActorIndex, path: PathId, t: f32) -> Vec3;
    /// `func_800D8648`: moves the first point of the path.
    fn set_path_start(&mut self, path: PathId, position: &Vec3);
    /// `func_80101FDC`: starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101EE4`: sets the time of the actor's animation.
    fn set_animation_timer(&mut self, actor: ActorIndex, timer: f32);
    /// `_plsu_entrypoint_3`: the player standing on a marker, `PlayerSlot::NONE` for none.
    fn player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot;
    /// `func_800F54E4`: the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5C94`: how a player moves.
    fn movement_class(&mut self, player: PlayerSlot) -> MovementClass;
    /// `func_800F79DC`: a hit of a kind on a player.
    fn hit(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800F5A00`: a player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5B38`: a player's rotation.
    fn player_rotation(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F832C`: sets a player's rotation.
    fn set_player_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    /// `func_800F8418`: makes a player's next move lead to a point.
    fn move_player_to(&mut self, player: PlayerSlot, target: &Vec3);
    /// `func_80015184`: the frame pacing's least number of retraces per frame.
    fn min_retraces(&mut self) -> i32;
    /// `func_80015178`: sets the frame pacing's least number of retraces per frame.
    fn set_min_retraces(&mut self, retraces: i32);
    /// `func_800DF830`: the draw's render mode.
    fn set_render_mode(&mut self, mode: i32);
    /// `func_800D674C`: the asset of an id in the cache, as the draw takes it.
    fn model_asset(&mut self, id: u16) -> u32;
    /// `func_800DE498`: draws a model at a position with a rotation (the overlay's table of
    /// zero angles), a scale and an extra transform, from an asset.
    fn draw_model_at(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        extra: i32,
        asset: u32,
    );
    /// `func_80101870`: the standard draw of an actor.
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the platform's functions need of the world.
pub trait OnionPlatformBounds:
    ActorWorld + ContentWorld + OcclusionWorld + OnionPlatformServices
{
}

impl<W> OnionPlatformBounds for W where
    W: ActorWorld + ContentWorld + OcclusionWorld + OnionPlatformServices
{
}

/// The descriptor of the platform (`chfantasyonion_entrypoint_0`): the update, the draw, the
/// removal and the first update of the overlay.
#[doc(alias = "chfantasyonion_entrypoint_0")]
pub fn onion_platform_info<W: OnionPlatformBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The kind's entry for the registry: the platform with the actor id it is registered under.
pub fn onion_platform_kinds<W: OnionPlatformBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    let data = KindDataRef {
        overlay: OVERLAY,
        offset: DATA_OFFSET,
    };
    vec![(
        ACTOR_ID,
        KindEntry {
            data,
            info: onion_platform_info::<W>,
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
        .expect("onion platform: the actor has no marker")
}

/// The seconds of the platform's move: its variant over ten, as integers.
fn move_seconds<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    world.actors().get(actor).behaviour.placement_value() as i32 / VARIANT_PER_SECOND
}

/// The path of the platform: its spline word as a number.
fn spline_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> PathId {
    PathId(truncate_to_i32(local::<W, OnionState>(world, actor).spline))
}

/// Looks for the ground below the platform with a segment from 250 above it to 1400 below it,
/// makes the z-buffer probe on the first call, and puts the probe at the point the segment ends
/// at. The result is the height of that point.
#[doc(alias = "func_80800000_chfantasyonion")]
pub fn probe_ground<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex) -> f32 {
    let position = world.actors().get(actor).position;
    let mut ground = position;
    let mut probe_start = position;
    probe_start.y += PROBE_ABOVE;
    ground.y -= PROBE_DEPTH;
    let mut normal = Vec3::default();
    world.map_segment_hit(&probe_start, &mut ground, &mut normal, SurfaceFlags(0));
    if local::<W, OnionState>(world, actor).probe == 0 {
        let handle = world.register_probe(ProbeMode::DEPTH);
        world.set_probe_tolerance(handle, PROBE_TOLERANCE);
        local_mut::<W, OnionState>(world, actor).probe = u32::from(handle);
    }
    let handle = local::<W, OnionState>(world, actor).probe as u8;
    world.set_probe_position(handle, &ground);
    ground.y
}

/// The first update: a platform with a path takes its move from it (the direction and the time
/// into the move from the rotation, the loop from the path's ends) and starts its animation;
/// every platform probes the ground and starts its animation at a random time.
#[doc(alias = "func_808000BC_chfantasyonion")]
pub fn first_update<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex) {
    if world.has_path(actor, false) {
        world.release_path_follower(actor);
        let this = world.actors_mut().get_mut(actor);
        this.behaviour.set_alternative_update(false);
        let yaw = this.rotation.y;
        this.lifecycle.set_kind_latch(yaw > FORWARD_FROM_YAW);
        let seconds = move_seconds(world, actor);
        local_mut::<W, OnionState>(world, actor).move_timer = remap_clamped(
            fmod(yaw, YAW_PERIOD),
            0.0,
            FORWARD_FROM_YAW,
            0.0,
            seconds as f32,
        );
        let position = world.actors().get(actor).position;
        let path = world.find_path_at_point(&position);
        local_mut::<W, OnionState>(world, actor).spline = path.0 as f32;
        let path = spline_of(world, actor);
        let start = world.path_position(path, 0.0);
        let end = world.path_position(path, 1.0);
        let loops = vec3::is_near(&start, &end, LOOP_TOLERANCE);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(loops);
        if loops {
            world.set_path_start(path, &end);
        }
        world.start_animation(actor, MOVING_ANIMATION);
    }
    let ground = probe_ground(world, actor);
    local_mut::<W, OnionState>(world, actor).ground = ground;
    let time = world.next_unit();
    world.set_animation_timer(actor, time);
}

/// A frame of the platform: the rider is carried and turned, the pacing is held while somebody
/// rides, the platform moves along its spline (state 2), bobs after a landing and probes the
/// ground.
#[doc(alias = "func_80800254_chfantasyonion")]
pub fn update<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let mut rider = world.player_standing_on(marker);
    let mut rider_position = Vec3::default();
    let mut yaw = 0.0;
    if !rider.is_none() {
        let state = local::<W, OnionState>(world, actor);
        if state.rider == -1.0 && state.bob_timer == 0.0 {
            let saved = world.min_retraces();
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_kind_index(saved as u32);
            world.set_min_retraces(RIDE_RETRACES);
            local_mut::<W, OnionState>(world, actor).bob_timer = BOB_SECONDS;
        }
        if world.movement_class(rider) != RIDER_CLASS {
            world.hit(rider, KNOCK_OFF_HIT, HitSource::Marker(Some(marker)));
            rider = PlayerSlot::NONE;
        }
        if !rider.is_none() {
            let player = world.main_player();
            rider_position = world.player_position(player);
            let position = world.actors().get(actor).position;
            vec3::subtract_assign(&mut rider_position, &position);
            yaw = world.actors().get(actor).rotation.y;
        }
    } else if local::<W, OnionState>(world, actor).rider != -1.0 {
        let saved = world.actors().get(actor).presentation.kind_index();
        world.set_min_retraces(saved as i32);
    }
    if world.actors().get(actor).territory.kind_state() == STATE_MOVING {
        move_along_spline(world, actor);
    }
    let time = world.frame_time();
    let mut bob = local::<W, OnionState>(world, actor).bob_timer;
    let expired = time.step_timer_or_expire(&mut bob);
    local_mut::<W, OnionState>(world, actor).bob_timer = bob;
    if !expired {
        let t = remap_clamped(bob, BOB_SECONDS, 0.0, 1.0, 0.0);
        world.actors_mut().get_mut(actor).position.y +=
            sin_degrees(t * BOB_TURNS) * (BOB_HEIGHT * t);
    }
    if !rider.is_none() {
        yaw -= world.actors().get(actor).rotation.y;
        let player = world.main_player();
        let mut rotation = world.player_rotation(player);
        rotation.y -= yaw;
        let player = world.main_player();
        world.set_player_rotation(player, &rotation);
        let turned = rider_position;
        vec3::rotate_y(&mut rider_position, &turned, -yaw);
        let position = world.actors().get(actor).position;
        vec3::add_assign(&mut rider_position, &position);
        let player = world.main_player();
        world.move_player_to(player, &rider_position);
    }
    local_mut::<W, OnionState>(world, actor).rider = rider.0 as f32;
    let ground = probe_ground(world, actor);
    local_mut::<W, OnionState>(world, actor).ground = ground;
}

/// State 2: the move timer counts down; at its end the direction flips unless the spline loops;
/// the spline's parameter follows the timer in the direction; the yaw turns to the step.
fn move_along_spline<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex) {
    let was_forwards = world.actors().get(actor).lifecycle.kind_latch();
    let previous = world.actors().get(actor).position;
    let seconds = move_seconds(world, actor);
    let time = world.frame_time();
    let mut timer = local::<W, OnionState>(world, actor).move_timer;
    let expired = time.step_timer_or_expire(&mut timer);
    if expired {
        let this = world.actors_mut().get_mut(actor);
        if !this.lifecycle.kind_latch_2() {
            let forwards = this.lifecycle.kind_latch();
            this.lifecycle.set_kind_latch(!forwards);
        }
        timer = seconds as f32;
    }
    local_mut::<W, OnionState>(world, actor).move_timer = timer;
    let forwards = world.actors().get(actor).lifecycle.kind_latch();
    let t = if forwards {
        remap_clamped(timer, 0.0, seconds as f32, 0.0, 1.0)
    } else {
        remap_clamped(timer, 0.0, seconds as f32, 1.0, 0.0)
    };
    let path = spline_of(world, actor);
    let position = world.place_on_path(actor, path, t);
    let this = world.actors_mut().get_mut(actor);
    this.position = position;
    this.target_yaw = if was_forwards {
        bt_core::math::angle::yaw_between_points(&previous, &position)
    } else {
        bt_core::math::angle::yaw_between_points(&position, &previous)
    };
    this.turn_yaw_damped(YAW_FACTOR, YAW_DEAD_ZONE, YAW_MAX_STEP);
}

/// The draw: while the probe sees the ground below, the shadow is drawn there, fainter the higher
/// the platform; then the standard draw.
#[doc(alias = "func_80800624_chfantasyonion")]
pub fn draw<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let handle = local::<W, OnionState>(world, actor).probe as u8;
    if world.probe_visibility_on_current_view(handle) != Visibility::Occluded {
        let ground = local::<W, OnionState>(world, actor).ground;
        let position = world.actors().get(actor).position;
        let shadow = Vec3::new(position.x, ground, position.z);
        world.set_render_mode(0);
        let scale = remap_clamped(
            position.y - ground,
            SHADOW_NEAR,
            SHADOW_FAR,
            SHADOW_FAINT,
            SHADOW_FULL,
        );
        let asset = world.model_asset(SHADOW_ASSET);
        let rotation = world.content().interactables.onion_platform.shadow_rotation;
        world.draw_model_at(list, &shadow, &rotation, scale, 0, asset);
    }
    world.standard_draw(actor, list);
}

/// The removal: the probe is given back.
#[doc(alias = "func_808006E0_chfantasyonion")]
pub fn on_remove<W: OnionPlatformBounds>(world: &mut W, actor: ActorIndex) {
    let probe = local::<W, OnionState>(world, actor).probe;
    if probe != 0 {
        world.unregister_probe(probe as u8);
        local_mut::<W, OnionState>(world, actor).probe = 0;
    }
}
