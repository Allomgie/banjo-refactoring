//! The dynamic camera's collision (component 10): the four occlusion probes
//! around the target, the search for a free line of sight and the escape
//! sweeps (`core2/1EEC780.c`).
//!
//! The records `g3/collision.md` T1 to T3. [`EscapeSweeps`] is ROM content that
//! [`Cameras::escape_sweeps`](super::Cameras::escape_sweeps) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the wall tests the component's
//! other functions are built from ([`path_is_free`], [`push_out`], [`slide`],
//! [`place_directly`]: `func_8011349C`, `func_801134F0`, `func_801135D0`,
//! `func_80113640`) and the two state methods of the avoidance
//! ([`CameraCollision::blocked_long`], [`CameraCollision::set_disabled`]:
//! `func_801138A0`, `func_8011396C`). Step K0-D-b (unit `k0d_b`) declared
//! `OcclusionWorld` and ported [`release_collision`] (`func_80113410`), which
//! unregisters the four probes. Step K1a (unit `k1a_camera`) ported the four
//! functions of level 1: [`set_up_collision`] (`func_8011337C`),
//! [`CameraCollision::remember_position`] (`func_8011347C`), [`escape_sweep`]
//! (`func_80112E98`) and [`resolve_move`] (`func_80113688`). Step K1b (unit
//! `k1b_camera_a`) ported [`resolve_frame`] (`func_8011329C`), [`escape_behind`]
//! (`func_801138F4`) and [`update_probes`] (`func_80113D30`). Step
//! `rest_camera_collision` ported the rest of the plan: [`search_free_line`]
//! (`func_8011309C`), [`target_sees`] (`func_80113320`), [`avoidance_angle`]
//! (`func_801137E4`) and [`avoid_walls`] (`func_80113978`). `func_80112E90` (the
//! component's size, 0x80) is dropped by the plan: the adapter's layout is the
//! size.
//!
//! Equivalence decisions:
//! - [`resolve_frame`] moves a copy of the component's remembered position
//!   (`start`) through [`resolve_move`] and stores it back: the original passes
//!   the component's own first vector, which `resolve_move` pushes out in place.
//!   Nothing else reads that vector in between.
//! - [`update_probes`] does not normalise the direction from the camera to the
//!   sphere's centre: the original computes it and never reads it. It still asks
//!   the view for its position (a stub of the original's call log).
//! - [`escape_behind`] returns the sweep's result: the decomp declares no result,
//!   and the sweep's stays in the result register (plan, Q-4dL1-45).
//! - All four wall tests use one mask, bits 23, 17 and 5
//!   ([`SurfaceFlags::CAMERA_SKIPPED`] and [`SurfaceFlags::WATER`]), which
//!   `CollisionWorld` takes as the flags to skip.
//! - The original's local vectors are locals; `path_is_free` copies its end
//!   point because the query moves it, as the original's copy does.
//! - `push_out`'s loop in the original ends after its first round whatever the
//!   second query answers (the counter is 1 at both tests); the port is
//!   written as that single round.
//! - `set_disabled` stores the low byte of the caller's word, as the
//!   original's byte store does.
//! - `escape_sweep`'s angle lists are ROM content ([`EscapeSweeps`]); the port
//!   reads the list of the kind (every kind but 1 to 3 the straight one, with
//!   the minimum 150) and goes through a copy of it, since the queries do not
//!   change it. The sweeps' rotation of the offset in place is a rotation of a
//!   copy.
//! - [`search_free_line`], [`target_sees`], [`avoidance_angle`] and the avoidance
//!   use one mask for their rays, bits 23, 18, 17 and 5 (`SEARCH_SKIPPED`:
//!   [`SurfaceFlags::CAMERA_SKIPPED`], [`SurfaceFlags::CAMERA_IGNORED`] and
//!   [`SurfaceFlags::WATER`]).
//! - [`avoidance_angle`] takes the probe's point as `&mut`: the original hands
//!   the probe's own vector to the segment query as its end, which writes the hit
//!   point over it (the plan has `&Vec3`; a later call of the avoidance reads the
//!   changed point). The avoidance reads the component's probes by the same
//!   indices as the original's fields: the yaw the probes 1 (negative side) and
//!   3, the pitch 2 and 0.
//! - [`search_free_line`] stops with a panic for a search step outside 0 to 4: the
//!   original then adds an offset it never wrote (the step is reset before it
//!   reaches 5, so the game does not get there).
//! - [`target_sees`] copies its `point` argument: the original's first call
//!   copies the second argument of the function, which the decomp's prototype
//!   leaves out.
//! - `resolve_move` ends after the push when the two points are closer than
//!   0.01 (the oracle build returns there; the decomp's C omits the return,
//!   Q-4b3-11). The hit's triangle goes into the clip planes of the dynamic
//!   camera's owner (`func_80110898`, `func_80110060`), not of the camera the
//!   function was asked for: they are the same camera by construction (the owner
//!   holds the dynamic camera).

use crate::actors::framework::world::{EngineWorld, OcclusionWorld, PlayerWorld};
use crate::subsystems::camera::components::{player_target_sphere, request_yaw};
use crate::subsystems::camera::dynamic::{dynamic_of, dynamic_of_mut};
use crate::subsystems::camera::{CameraRef, CameraState, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::scalar::{clamp_symmetric, max_f32};
use bt_core::math::trig::{arccos_degrees, normalize_degrees};
use bt_core::math::vec3::{self, Vec3};
use bt_render::occlusion::ProbeMode;

/// The occlusion probes around the target (up, right, down, left of the
/// view, in the original's order).
pub const PROBE_COUNT: usize = 4;

/// T1 \[fixed\]. Component 10, the collision (0x80 bytes) [L1: the bytes this
/// unit touches are named; +0x28 to +0x33 are not touched (`unknown_28`)].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraCollision {
    /// +0x00: the position at the frame's start (`remember_position`).
    pub position: Vec3,
    /// +0x0C: the probes blocked for four frames or more this frame.
    pub blocked_count: i16,
    /// +0x0E: the frames with four or more blocked.
    pub blocked_frames: i16,
    /// +0x10: the side the search tries next (0 to 4) [O2: the raw `s32`].
    pub search_step: i32,
    /// +0x14: the avoidance is off [O1: stored as the caller's word by
    /// `set_disabled` (`func_80110D80`'s callers), tested; kept as the byte].
    pub disabled: u8,
    /// +0x18: per probe, the frame it became blocked (0 when free).
    pub blocked_since: [i32; PROBE_COUNT],
    /// +0x28 to +0x33: not touched by the core (4d's leaves may; Q-4b3-10).
    pub unknown_28: [u8; 12],
    /// +0x34: per probe, the occlusion handle (0 none).
    pub probe: [u8; PROBE_COUNT],
    /// +0x38: per probe, the visibility of the frame.
    pub visibility: [i8; PROBE_COUNT],
    /// +0x3C: per probe, the frames blocked in a row.
    pub streak: [i32; PROBE_COUNT],
    /// +0x4C: per probe, the point the occlusion test returns.
    pub probe_point: [Vec3; PROBE_COUNT],
    /// +0x7C: the side of the last avoidance turn (-1, 0, 1).
    pub turn_side: i32,
}

/// T2 \[fixed\]. ROM content (`D_80124A38`, `D_80124A40`, `D_80124A48` and the
/// angle lists they point to): the escape sweeps' angles; loaded by `bt_game`
/// (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EscapeSweeps {
    /// Kind 0 and any kind but 1 to 3: the straight sweep.
    pub straight: Vec<f32>,
    /// Kind 1.
    pub narrow: Vec<f32>,
    /// Kinds 2 and 3 (3 with the angles negated).
    pub wide: Vec<f32>,
}

/// T3 \[fixed\]. The sweep kind of `escape_sweep` [O2: 0 to 3; callers pass
/// literals (0 from `escape_behind`) and `search_free_line`'s argument].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepKind(pub i32);

// =================================================================== the probes

/// The collision component of a camera's dynamic camera, to change.
///
/// # Panics
///
/// For a camera without a dynamic camera, a state the callers do not reach
/// (the original would read through a NULL pointer).
fn collision_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut CameraCollision {
    &mut world
        .cameras_mut()
        .views
        .slots
        .get_mut(usize::from(camera.0))
        .and_then(|slot| slot.camera.as_deref_mut())
        .and_then(|camera| camera.dynamic.as_deref_mut())
        .expect("the camera of a slot has no dynamic camera")
        .collision
}

/// F6 \[fixed\]. The release: each registered probe (a handle other than 0)
/// is unregistered and its handle cleared, in the probes' order.
#[doc(alias = "func_80113410")]
pub fn release_collision<W: CameraState + OcclusionWorld>(world: &mut W, camera: CameraRef) {
    for index in 0..PROBE_COUNT {
        let handle = collision_mut(world, camera).probe[index];
        if handle != 0 {
            world.unregister_probe(handle);
            collision_mut(world, camera).probe[index] = 0;
        }
    }
}

/// The tolerance of the probes [`set_up_collision`] registers.
const PROBE_TOLERANCE: f32 = 10.0;

/// F5 \[fixed\]. The set-up: the position taken from the dynamic camera, the
/// search's step 0, the avoidance enabled, then the four occlusion probes
/// registered (mode 1, the depth test) with their tolerance (10), one after the
/// other.
#[doc(alias = "func_8011337C")]
pub fn set_up_collision<W: CameraState + OcclusionWorld>(world: &mut W, camera: CameraRef) {
    let position = dynamic_of_mut(world, camera).position();
    let collision = collision_mut(world, camera);
    collision.position = position;
    collision.search_step = 0;
    collision.disabled = 0;
    for index in 0..PROBE_COUNT {
        let handle = world.register_probe(ProbeMode::DEPTH);
        collision_mut(world, camera).probe[index] = handle;
        world.set_probe_tolerance(handle, PROBE_TOLERANCE);
    }
}

// =================================================================== the escape sweeps

/// The distance an escape sweep's candidate must exceed at least.
const SMALLEST_FREE_DISTANCE: f32 = 150.0;

/// How much nearer than the asked distance a candidate may be (the free
/// distance is the asked one less this, from 150).
const DISTANCE_SLACK: f32 = 100.0;

/// The margin of an escape sweep's segment and sweep.
const SWEEP_MARGIN: f32 = 50.0;

/// The steps of an escape sweep's short sweep.
const SWEEP_STEPS: i32 = 4;

/// F1 \[fixed\]. Tries the sweep's angles in order: the camera at `distance`
/// behind the target along `direction` (the direction scaled by `-distance`),
/// turned about the Y axis by the angle (negated for kind 3), moved to the
/// target; the segment from the target to it (margin 50) and then the sweep
/// (radius 50, 4 steps) shorten it; the first point further from the target than
/// the minimum becomes the camera's position (and the spring's vectors are
/// cleared) and the result is `true`; `false` if none. The minimum is 150 for the
/// straight sweep (kind 0 and any kind but 1 to 3), else the larger of 150 and
/// the distance less 100. The angle lists are ROM content
/// ([`Cameras::escape_sweeps`](super::Cameras::escape_sweeps)).
///
/// # Panics
///
/// As [`vec3::rotate_y`], for an angle the console cannot convert.
#[doc(alias = "func_80112E98")]
#[allow(clippy::too_many_arguments)]
pub fn escape_sweep<W: CameraState + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
    direction: &Vec3,
    distance: f32,
    kind: SweepKind,
    skip: SurfaceFlags,
) -> bool {
    let mut minimum = max_f32(SMALLEST_FREE_DISTANCE, distance - DISTANCE_SLACK);
    let sweeps = &world.cameras().escape_sweeps;
    let angles = match kind.0 {
        1 => sweeps.narrow.clone(),
        2 | 3 => sweeps.wide.clone(),
        _ => {
            minimum = SMALLEST_FREE_DISTANCE;
            sweeps.straight.clone()
        }
    };
    for angle in angles {
        let angle = if kind.0 == 3 { -angle } else { angle };
        let mut behind = Vec3::default();
        vec3::scale_into(&mut behind, direction, -distance);
        let unturned = behind;
        vec3::rotate_y(&mut behind, &unturned, angle);
        let mut candidate = Vec3::default();
        vec3::add(&mut candidate, target, &behind);
        let mut hit_normal = Vec3::default();
        let _ = world.segment_hit_with_margin(
            target,
            &mut candidate,
            &mut hit_normal,
            skip,
            SWEEP_MARGIN,
        );
        let _ = world.short_sweep_hit(
            target,
            &mut candidate,
            SWEEP_MARGIN,
            &mut hit_normal,
            SWEEP_STEPS,
            skip,
        );
        if vec3::distance(target, &candidate) > minimum {
            let dynamic = dynamic_of_mut(world, camera);
            dynamic.set_position(&candidate);
            dynamic.spring.clear_vectors();
            return true;
        }
    }
    false
}

// =================================================================== the wall tests

/// The surfaces the camera's wall tests skip: bits 23, 17 and 5.
const WALLS_AND_WATER: SurfaceFlags =
    SurfaceFlags(SurfaceFlags::CAMERA_SKIPPED.0 | SurfaceFlags::WATER.0);

/// The margin of [`path_is_free`]'s segment.
const PATH_MARGIN: f32 = 50.0;

/// The margin of [`place_directly`]'s segment.
const PLACEMENT_MARGIN: f32 = 45.0;

/// The squared length below which [`push_out`] leaves a push alone.
const SMALLEST_PUSH_SQUARED: f32 = 0.01;

/// How much further than the sphere's push [`push_out`] moves.
const PUSH_FACTOR: f32 = 1.5;

/// F7 \[fixed\]. Whether the segment `from`-`to` (margin 50, the wall mask) is
/// free.
#[doc(alias = "func_8011349C")]
pub fn path_is_free<W: CollisionWorld>(world: &mut W, from: &Vec3, to: &Vec3) -> bool {
    let mut end = Vec3::default();
    vec3::copy(&mut end, to);
    let mut hit_normal = Vec3::default();
    world
        .segment_hit_with_margin(
            from,
            &mut end,
            &mut hit_normal,
            WALLS_AND_WATER,
            PATH_MARGIN,
        )
        .is_none()
}

/// F8 \[fixed\]. Pushes `position` out of the walls once: when the sphere of
/// `radius` at it hits a wall, the position moves 1.5 times the push, unless
/// the push is shorter than a threshold (0.1); the sphere is then asked
/// again (its answer is not used).
#[doc(alias = "func_801134F0")]
pub fn push_out<W: CollisionWorld>(world: &mut W, position: &mut Vec3, radius: f32) {
    let mut push = Vec3::default();
    if world
        .sphere_hit(position, radius, &mut push, WALLS_AND_WATER)
        .is_none()
    {
        return;
    }
    if vec3::length_squared(&push) < SMALLEST_PUSH_SQUARED {
        return;
    }
    vec3::add_assign_scaled(position, &push, PUSH_FACTOR);
    // The original asks again and breaks out of its loop whatever it hears.
    let _ = world.sphere_hit(position, radius, &mut push, WALLS_AND_WATER);
}

/// F9 \[fixed\]. The slide: removes from `end` the normal's part of the
/// difference between the new move (`start` to `end`) and the old one
/// (`old_start` to `old_end`).
#[doc(alias = "func_801135D0")]
pub fn slide(old_start: &Vec3, old_end: &Vec3, start: &Vec3, end: &mut Vec3, normal: &Vec3) {
    let mut current_delta = Vec3::default();
    let mut old_delta = Vec3::default();
    let mut difference = Vec3::default();
    vec3::subtract(&mut current_delta, end, start);
    vec3::subtract(&mut old_delta, old_end, old_start);
    vec3::subtract(&mut difference, &current_delta, &old_delta);
    let amount = -vec3::dot(normal, &difference);
    vec3::add_assign_scaled(end, normal, amount);
}

/// F10 \[fixed\]. The placement while the camera updates now: `to` stopped at
/// the walls (margin 45) [the camera is not read].
#[doc(alias = "func_80113640")]
pub fn place_directly<W: CollisionWorld>(world: &mut W, from: &Vec3, to: &mut Vec3) {
    let mut hit_normal = Vec3::default();
    let _ =
        world.segment_hit_with_margin(from, to, &mut hit_normal, WALLS_AND_WATER, PLACEMENT_MARGIN);
}

/// The margin of [`resolve_move`]'s segment, sweep and push.
const MOVE_MARGIN: f32 = 45.0;

/// The radius of [`resolve_move`]'s push out of the walls.
const MOVE_RADIUS: f32 = 45.0;

/// The steps of [`resolve_move`]'s sweep.
const MOVE_STEPS: i32 = 3;

/// The squared distance below which a move is not made.
const SMALLEST_MOVE_SQUARED: f32 = 0.0001;

/// F11 \[fixed\]. The move from `start` to `end` through the walls: `start` is
/// pushed out of the walls (radius 45); nothing more when the two points are
/// closer than 0.01 (the oracle build returns there; the decomp's C omits the
/// return, Q-4b3-11); the segment from a copy of the start to a copy of the end
/// (margin 45), or when it hits nothing the sweep (radius 45, 3 steps); on a hit
/// the triangle of the last query goes into the clip planes of the dynamic
/// camera's owner ([`ClipPlanes::store_triangle`](super::clip_planes::ClipPlanes::store_triangle),
/// before the slide), `end`
/// slides along the normal and the segment is asked once more from `start` to
/// `end` (its answer is not used).
///
/// # Panics
///
/// "the camera of a slot has no dynamic camera" for a camera without a dynamic
/// camera, and "the owner of the dynamic camera has no camera" for an owner's
/// slot without one.
#[doc(alias = "func_80113688")]
pub fn resolve_move<W: CameraState + CollisionWorld + GeometryWorld>(
    world: &mut W,
    camera: CameraRef,
    start: &mut Vec3,
    end: &mut Vec3,
) {
    push_out(world, start, MOVE_RADIUS);
    if vec3::distance_squared(start, end) < SMALLEST_MOVE_SQUARED {
        return;
    }
    let mut old_start = Vec3::default();
    let mut old_end = Vec3::default();
    vec3::copy(&mut old_start, start);
    vec3::copy(&mut old_end, end);
    let mut normal = Vec3::default();
    let mut hit = world.segment_hit_with_margin(
        &old_start,
        &mut old_end,
        &mut normal,
        WALLS_AND_WATER,
        MOVE_MARGIN,
    );
    if hit.is_none() {
        hit = world.short_sweep_hit(
            &old_start,
            &mut old_end,
            MOVE_MARGIN,
            &mut normal,
            MOVE_STEPS,
            WALLS_AND_WATER,
        );
    }
    if let Some(hit) = hit {
        let vertices = world.last_hit_vertices();
        let owner = dynamic_of_mut(world, camera).owner();
        world
            .cameras_mut()
            .views
            .slots
            .get_mut(usize::from(owner.0))
            .and_then(|slot| slot.camera.as_deref_mut())
            .expect("the owner of the dynamic camera has no camera")
            .clip_planes_mut()
            .store_triangle(&vertices, hit.triangle.flags, &normal);
        slide(&old_start, &old_end, start, end, &normal);
        let _ =
            world.segment_hit_with_margin(start, end, &mut normal, WALLS_AND_WATER, MOVE_MARGIN);
    }
}

/// F3 \[fixed\]. The move of a frame through the walls: nothing while the camera
/// updates now (the owner's flag, `false`); else the dynamic camera's position
/// is moved from the component's remembered start ([`resolve_move`], the start
/// pushed out of the walls in place) and stored, and the result is whether the
/// position changed (compared as floats, so a move of `-0.0` to `0.0` is none).
///
/// # Panics
///
/// "camera without a controller" for an owner's slot without a camera; as
/// [`resolve_move`].
#[doc(alias = "func_8011329C")]
pub fn resolve_frame<W: CameraState + CollisionWorld + GeometryWorld>(
    world: &mut W,
    camera: CameraRef,
) -> bool {
    let dynamic = dynamic_of(world, camera);
    let owner = dynamic.owner();
    let (mut position, mut start) = (dynamic.position(), dynamic.collision.position);
    let updating_now = world.cameras().views.slots[usize::from(owner.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .updating_now();
    if updating_now != 0 {
        return false;
    }
    let previous = position;
    resolve_move(world, camera, &mut start, &mut position);
    collision_mut(world, camera).position = start;
    dynamic_of_mut(world, camera).set_position(&position);
    !vec3::equal(&previous, &position)
}

/// The surfaces the escape behind the target skips: bits 17 and 5 (water).
const ESCAPE_BEHIND_SKIPPED: SurfaceFlags = SurfaceFlags::WATER;

/// F13 \[fixed\]. The escape behind: the straight escape sweep (kind 0, skipping
/// water) from the player's target sphere's centre, along the direction from the
/// camera to it and at the distance between them; whether it found a free line
/// \[the decomp declares no result; the sweep's stays in `$v0`, and the modes read
/// it (plan, P4-06: Q-4dL1-45)\].
///
/// # Panics
///
/// As [`escape_sweep`].
#[doc(alias = "func_801138F4")]
pub fn escape_behind<W: CameraState + CollisionWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
) -> bool {
    let player = dynamic_of(world, camera).player();
    let (_, target) = player_target_sphere(world, player);
    let position = dynamic_of(world, camera).position();
    let mut delta = Vec3::default();
    vec3::subtract(&mut delta, &target, &position);
    let mut direction = Vec3::default();
    vec3::normalize_into(&mut direction, &delta);
    let distance = vec3::length(&delta);
    escape_sweep(
        world,
        camera,
        &target,
        &direction,
        distance,
        SweepKind(0),
        ESCAPE_BEHIND_SKIPPED,
    )
}

/// How many frames in a row a probe is hidden before it counts as blocked.
const BLOCKED_STREAK: i32 = 4;

/// F15 \[fixed\]. The probes of a frame. The four probes sit at the player's
/// target sphere's radius from its centre, up, right, down and left of the view:
/// the offsets (0, -r, 0), (r, 0, 0), (0, r, 0) and (-r, 0, 0) are carried into
/// the world by the view's camera-to-world matrix (the matrix stack is reset to
/// it) and added to the centre. Each probe is moved there and asked for its
/// visibility on the player's pane (the visibility is stored as the original's
/// byte, the hit position as the probe's point): hidden, it keeps the frame it
/// became blocked (the frame counter when that was 0) and its streak grows; seen,
/// both are cleared. Last, `blocked_count` is the number of streaks of four or
/// more. The original also normalises the direction from the camera to the
/// centre and never reads it; the port leaves it out.
///
/// # Panics
///
/// "view slot out of range" for a player slot outside 0 to 7 (row V1); "camera
/// without a controller" for an owner's slot without a camera.
#[doc(alias = "func_80113D30")]
pub fn update_probes<W: CameraState + PlayerWorld + ViewWorld + OcclusionWorld + EngineWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    let dynamic = dynamic_of(world, camera);
    let (player, owner) = (dynamic.player(), dynamic.owner());
    let view = world.cameras().views.slots[usize::from(owner.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .view();
    let pane = world.cameras().views.pane(player.0 as usize);
    let (radius, origin) = player_target_sphere(world, player);
    // The original takes the camera's position here, for the direction it does not read.
    let _ = world.view_position(view);
    let camera_to_world = world.view_camera_to_world(view);
    world.matrix_stack_mut().reset_to(&camera_to_world);
    for index in 0..PROBE_COUNT {
        let mut offset = match index {
            0 => Vec3::new(0.0, -radius, 0.0),
            1 => Vec3::new(radius, 0.0, 0.0),
            2 => Vec3::new(0.0, radius, 0.0),
            _ => Vec3::new(-radius, 0.0, 0.0),
        };
        let unturned = offset;
        world
            .matrix_stack_mut()
            .transform_point(&mut offset, &unturned);
        let mut position = Vec3::default();
        vec3::add(&mut position, &offset, &origin);
        let handle = collision_mut(world, camera).probe[index];
        world.set_probe_position(handle, &position);
        let result = world.probe_visibility(handle, pane);
        let frame = world.frame_counter().frames();
        let collision = collision_mut(world, camera);
        collision.visibility[index] = result.visibility.raw() as i8;
        collision.probe_point[index] = result.hit_position;
        if collision.visibility[index] == 0 {
            if collision.blocked_since[index] == 0 {
                collision.blocked_since[index] = frame;
            }
            collision.streak[index] = collision.streak[index].wrapping_add(1);
        } else {
            collision.blocked_since[index] = 0;
            collision.streak[index] = 0;
        }
    }
    let collision = collision_mut(world, camera);
    collision.blocked_count = 0;
    for index in 0..PROBE_COUNT {
        if collision.streak[index] >= BLOCKED_STREAK {
            collision.blocked_count += 1;
        }
    }
}

// =================================================================== the search for a free line

/// The surfaces the search's ray and the avoidance's rays skip: bits 23, 18, 17
/// and 5 (the camera's skipped surfaces, the ones it does not keep, and water).
const SEARCH_SKIPPED: SurfaceFlags = SurfaceFlags(
    SurfaceFlags::CAMERA_SKIPPED.0 | SurfaceFlags::CAMERA_IGNORED.0 | SurfaceFlags::WATER.0,
);

/// The farthest the search's ray reaches from the camera towards the target.
const SEARCH_REACH: f32 = 1500.0;

/// The angle the search turns the sideways step by, in degrees.
const SEARCH_SIDE_TURN: f32 = 90.0;

/// The step at which the search gives up its probes and sweeps.
const SEARCH_LAST_STEP: i32 = 5;

/// F2 \[fixed\]. One step of the search for a free line. The ray runs from the
/// camera to the player's collision point (cut to 1500 from the camera), its
/// end shifted by the step's offset: the steps 0 and 4 do not shift it, 1 and 2
/// shift it by the player's reach at right angles to the line (turned by -90
/// and 90 degrees), 3 straight up by the reach. A ray that hits something
/// (the mask `SEARCH_SKIPPED`) takes the next step, and at the fifth the
/// step is reset and the escape sweep ([`escape_sweep`], `kind`, the same mask,
/// the line's direction and its whole length) gives the result (1 when it found
/// a position); a ray that hits nothing resets the step. The result is 0
/// otherwise.
///
/// # Panics
///
/// "the search step of the camera's collision is not 0 to 4" for any other step:
/// the original reads an offset it never wrote (a glitch candidate; the step is
/// reset to 0 before it reaches 5). As [`escape_sweep`].
#[doc(alias = "func_8011309C")]
pub fn search_free_line<W: CameraState + CollisionWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    kind: SweepKind,
) -> i32 {
    let player = dynamic_of(world, camera).player();
    let (target, reach) = world.collision_point(player);
    let position = dynamic_of(world, camera).position();
    let mut delta = Vec3::default();
    vec3::subtract(&mut delta, &target, &position);
    let mut direction = Vec3::default();
    vec3::normalize_into(&mut direction, &delta);
    let mut anchor = Vec3::default();
    vec3::copy(&mut anchor, &target);
    let distance = vec3::length(&delta);
    if SEARCH_REACH < distance {
        vec3::scale_into(&mut delta, &direction, SEARCH_REACH);
        vec3::add(&mut anchor, &position, &delta);
    }
    let mut side_offset = Vec3::default();
    let mut along = Vec3::default();
    vec3::scale_into(&mut along, &direction, reach);
    match collision_mut(world, camera).search_step {
        0 | 4 => vec3::clear(&mut side_offset),
        1 => vec3::rotate_y(&mut side_offset, &along, -SEARCH_SIDE_TURN),
        2 => vec3::rotate_y(&mut side_offset, &along, SEARCH_SIDE_TURN),
        3 => vec3::set(&mut side_offset, 0.0, reach, 0.0),
        _ => panic!("the search step of the camera's collision is not 0 to 4"),
    }
    let mut ray_end = Vec3::default();
    vec3::add(&mut ray_end, &side_offset, &anchor);
    let mut hit_normal = Vec3::default();
    let hit = world.segment_hit(&position, &mut ray_end, &mut hit_normal, SEARCH_SKIPPED);
    let collision = collision_mut(world, camera);
    if hit.is_none() {
        collision.search_step = 0;
        return 0;
    }
    collision.search_step += 1;
    if collision.search_step < SEARCH_LAST_STEP {
        return 0;
    }
    collision.search_step = 0;
    i32::from(escape_sweep(
        world,
        camera,
        &target,
        &direction,
        distance,
        kind,
        SEARCH_SKIPPED,
    ))
}

/// F4 \[fixed\]. Whether the line from the player's collision point to `point` is
/// free: no hit of the segment query (the mask `SEARCH_SKIPPED`). No caller in
/// the game (decomp `dd255b2`). \[D: the original's second argument is `point`,
/// which the decomp's prototype leaves out; the function's first call copies
/// it.\]
#[doc(alias = "func_80113320")]
pub fn target_sees<W: CameraState + CollisionWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    point: &Vec3,
) -> bool {
    let mut end = Vec3::default();
    vec3::copy(&mut end, point);
    let player = dynamic_of(world, camera).player();
    let (target, _) = world.collision_point(player);
    let mut hit_normal = Vec3::default();
    world
        .segment_hit(&target, &mut end, &mut hit_normal, SEARCH_SKIPPED)
        .is_none()
}

// =================================================================== the avoidance

/// The base and the extra of an avoidance angle, in degrees.
const AVOIDANCE_ANGLE_BASE: f32 = 90.0;
const AVOIDANCE_ANGLE_EXTRA: f32 = 5.0;

/// F12 \[fixed\]. The avoidance angle at a probe's point: when the segment from
/// `target` to `point` (the mask `SEARCH_SKIPPED`) hits something, 90 less the
/// angle between the direction from `position` to the point and the hit's normal,
/// plus 5; `None` without a hit or when the direction faces away from the normal
/// (a negative dot product) \[O6: the original writes its out-pointer only with
/// the result 1\]. The query writes the hit point into `point`, and the
/// direction is taken to that point.
///
/// Deviation from the plan: `point` is `&mut` (the plan has `&Vec3`): the
/// original passes the probe's own point to the query as the segment's end, which
/// changes it, and a later call of the avoidance sees the changed point.
///
/// # Panics
///
/// As [`arccos_degrees`].
#[doc(alias = "func_801137E4")]
pub fn avoidance_angle<W: CollisionWorld>(
    world: &mut W,
    target: &Vec3,
    position: &Vec3,
    point: &mut Vec3,
) -> Option<f32> {
    let mut hit_normal = Vec3::default();
    world.segment_hit(target, point, &mut hit_normal, SEARCH_SKIPPED)?;
    let mut direction = Vec3::default();
    vec3::subtract(&mut direction, point, position);
    vec3::normalize(&mut direction);
    let dot = vec3::dot(&direction, &hit_normal);
    if dot < 0.0 {
        return None;
    }
    Some(AVOIDANCE_ANGLE_BASE - arccos_degrees(dot) + AVOIDANCE_ANGLE_EXTRA)
}

/// The streak from which the avoidance reacts to a probe.
const AVOIDANCE_STREAK: i32 = 4;

/// The probes of the avoidance's yaw (right and left of the view) and of its
/// pitch (down and up): the negative side's first.
const YAW_PROBES: (usize, usize) = (1, 3);
const PITCH_PROBES: (usize, usize) = (2, 0);

/// The probe the avoidance reacts to and the side it turns to (-1 or 1), from the
/// two probes of an axis (the negative side's, the positive side's): the one
/// blocked four frames or more; when both are, the positive one if its blocked
/// frame is the smaller number, else the negative one. `None` when neither is blocked that long.
fn blocked_probe(collision: &CameraCollision, probes: (usize, usize)) -> Option<(usize, i32)> {
    let (negative, positive) = probes;
    let blocked = |probe: usize| collision.streak[probe] >= AVOIDANCE_STREAK;
    let side = match (blocked(negative), blocked(positive)) {
        (false, false) => return None,
        (true, false) => -1,
        (false, true) => 1,
        (true, true) => {
            if collision.blocked_since[positive] < collision.blocked_since[negative] {
                1
            } else {
                -1
            }
        }
    };
    Some((if side < 0 { negative } else { positive }, side))
}

/// The side and the avoidance angle at the point of the probe an axis picks
/// ([`blocked_probe`]); the probe's point is the one the query updated.
fn probe_avoidance<W: CameraState + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    probes: (usize, usize),
    target: &Vec3,
    position: &Vec3,
) -> Option<(i32, f32)> {
    let (probe, side) = blocked_probe(collision_mut(world, camera), probes)?;
    let mut point = collision_mut(world, camera).probe_point[probe];
    let angle = avoidance_angle(world, target, position, &mut point);
    collision_mut(world, camera).probe_point[probe] = point;
    angle.map(|angle| (side, angle))
}

/// The part of the avoidance angle the looked-at turn takes.
const TURN_LOOK_AHEAD: f32 = 0.2;

/// The part of the avoidance angle the request's rate is.
const TURN_RATE: f32 = 0.25;

/// The kind and the priority of the avoidance's yaw request (and of its nudge).
const AVOIDANCE_KIND: i16 = 1;
const AVOIDANCE_PRIORITY: i16 = 1;

/// The nudge back per remembered side, in degrees.
const NUDGE_PER_SIDE: f32 = 2.5;

/// The most the pitch correction is, in degrees.
const PITCH_LIMIT: f32 = 10.0;

/// The yaw's half of the avoidance for the camera at `position`, the target at
/// `target`. With an avoidance angle at the blocked side's probe: the offset of
/// the camera from the target, turned by a fifth of the turn, must have a free
/// path from the camera ([`path_is_free`]); then the yaw is requested to turn by
/// the angle (to the side, rate a quarter of the angle) and the side is
/// remembered. Without one, a remembered side nudges the yaw's target back and is
/// forgotten.
fn avoid_by_yaw<W: CameraState + CollisionWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
    position: &Vec3,
) {
    let Some((side, angle)) = probe_avoidance(world, camera, YAW_PROBES, target, position) else {
        let remembered = collision_mut(world, camera).turn_side;
        if remembered != 0 {
            dynamic_of_mut(world, camera)
                .yaw
                .nudge(remembered as f32 * NUDGE_PER_SIDE, AVOIDANCE_PRIORITY);
            collision_mut(world, camera).turn_side = 0;
        }
        return;
    };
    let mut to_camera = Vec3::default();
    vec3::subtract(&mut to_camera, position, target);
    let mut angles = Vec3::default();
    pitch_and_yaw_of_vector(&to_camera, &mut angles);
    let turn = (if side < 0 { -1.0 } else { 1.0 }) * angle;
    let mut turned = Vec3::default();
    vec3::rotate_y(&mut turned, &to_camera, turn * TURN_LOOK_AHEAD);
    vec3::add_assign(&mut turned, target);
    if path_is_free(world, position, &turned) {
        request_yaw(
            world,
            camera,
            normalize_degrees(angles.y + turn),
            angle * TURN_RATE,
            AVOIDANCE_KIND,
            AVOIDANCE_PRIORITY,
        );
        collision_mut(world, camera).turn_side = side;
    }
}

/// F14 \[fixed\]. The modes' avoidance of walls: 0 and nothing else when the
/// player is a drone ([`PlayerWorld::is_not_drone`] false) or the component is
/// disabled. Else, with `yaw`, the yaw's half (`avoid_by_yaw`); with `pitch`, the
/// avoidance angle at the point of the blocked probe of the vertical axis,
/// returned clamped to 10 (0 when there is none).
///
/// # Panics
///
/// "camera without a controller" for an owner's slot without a camera; as
/// [`avoidance_angle`], [`request_yaw`] and `normalize_degrees`.
#[doc(alias = "func_80113978")]
pub fn avoid_walls<W: CameraState + CollisionWorld + PlayerWorld + ViewWorld>(
    world: &mut W,
    camera: CameraRef,
    yaw: bool,
    pitch: bool,
) -> f32 {
    let dynamic = dynamic_of(world, camera);
    let (player, owner) = (dynamic.player(), dynamic.owner());
    let view = world.cameras().views.slots[usize::from(owner.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .view();
    if !world.is_not_drone(player) || collision_mut(world, camera).disabled != 0 {
        return 0.0;
    }
    let (_, target) = player_target_sphere(world, player);
    let position = world.view_position(view);
    if yaw {
        avoid_by_yaw(world, camera, &target, &position);
    }
    if pitch
        && let Some((_, angle)) = probe_avoidance(world, camera, PITCH_PROBES, &target, &position)
    {
        return clamp_symmetric(angle, PITCH_LIMIT);
    }
    0.0
}

// =================================================================== the avoidance's state

impl CameraCollision {
    /// F16 \[fixed\]. The frame's start position: the position of the dynamic
    /// camera (the original asks the camera for it).
    #[doc(alias = "func_8011347C")]
    pub fn remember_position(&mut self, position: &Vec3) {
        vec3::copy(&mut self.position, position);
    }

    /// F17 \[fixed\]. Counts the frames with four or more blocked probes
    /// (`blocked_count`; the count wraps as the original's `s16`); `true` from
    /// the fifth; `false` (no count) while disabled.
    #[doc(alias = "func_801138A0")]
    pub fn blocked_long(&mut self) -> bool {
        if self.disabled != 0 {
            return false;
        }
        if self.blocked_count >= 4 {
            self.blocked_frames = self.blocked_frames.wrapping_add(1);
        } else {
            self.blocked_frames = 0;
        }
        self.blocked_frames >= 5
    }

    /// F18 \[fixed\]. Stores the flag as the caller's byte (the low byte of
    /// the word).
    #[doc(alias = "func_8011396C")]
    pub fn set_disabled(&mut self, value: i32) {
        self.disabled = value as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_mask_is_bits_23_17_and_5() {
        assert_eq!(WALLS_AND_WATER.0, 0x82_0020);
    }

    #[test]
    fn a_move_into_a_wall_loses_the_part_along_the_normal() {
        // The old move went straight (0, 0, 10); the new one ended 4 into a
        // wall with the normal (0, 0, -1): the slide takes the 4 back.
        let origin = Vec3::default();
        let old_end = Vec3::new(0.0, 0.0, 10.0);
        let mut end = Vec3::new(3.0, 0.0, 6.0);
        slide(
            &origin,
            &old_end,
            &origin,
            &mut end,
            &Vec3::new(0.0, 0.0, -1.0),
        );
        assert_eq!(end, Vec3::new(3.0, 0.0, 10.0));
    }

    #[test]
    fn five_frames_with_four_blocked_probes_are_long() {
        let mut collision = CameraCollision {
            blocked_count: 4,
            ..CameraCollision::default()
        };
        let answers: Vec<bool> = (0..6).map(|_| collision.blocked_long()).collect();
        assert_eq!(answers, [false, false, false, false, true, true]);
        collision.blocked_count = 3;
        assert!(!collision.blocked_long());
        assert_eq!(collision.blocked_frames, 0);
    }

    #[test]
    fn a_disabled_component_does_not_count() {
        let mut collision = CameraCollision {
            blocked_count: 4,
            blocked_frames: 9,
            ..CameraCollision::default()
        };
        collision.set_disabled(0x101);
        assert_eq!(collision.disabled, 1);
        assert!(!collision.blocked_long());
        assert_eq!(collision.blocked_frames, 9);
    }

    #[test]
    fn the_blocked_probe_of_an_axis_is_the_one_blocked_four_frames() {
        let mut collision = CameraCollision::default();
        assert_eq!(blocked_probe(&collision, YAW_PROBES), None);
        collision.streak[3] = 4;
        assert_eq!(blocked_probe(&collision, YAW_PROBES), Some((3, 1)));
        collision.streak[1] = 9;
        collision.streak[3] = 3;
        assert_eq!(blocked_probe(&collision, YAW_PROBES), Some((1, -1)));
    }

    #[test]
    fn two_blocked_probes_pick_the_one_blocked_since_the_smaller_frame() {
        let mut collision = CameraCollision {
            streak: [4; PROBE_COUNT],
            blocked_since: [0, 7, 0, 5],
            ..CameraCollision::default()
        };
        assert_eq!(blocked_probe(&collision, YAW_PROBES), Some((3, 1)));
        collision.blocked_since[3] = 7;
        assert_eq!(blocked_probe(&collision, YAW_PROBES), Some((1, -1)));
        assert_eq!(blocked_probe(&collision, PITCH_PROBES), Some((2, -1)));
        collision.blocked_since[0] = -1;
        assert_eq!(blocked_probe(&collision, PITCH_PROBES), Some((0, 1)));
    }

    #[test]
    fn the_count_wraps_as_a_halfword() {
        let mut collision = CameraCollision {
            blocked_count: 4,
            blocked_frames: i16::MAX,
            ..CameraCollision::default()
        };
        assert!(!collision.blocked_long());
        assert_eq!(collision.blocked_frames, i16::MIN);
    }
}
