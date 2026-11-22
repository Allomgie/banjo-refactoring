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
//! (`func_80112E98`) and [`resolve_move`] (`func_80113688`). The rest of the
//! plan's functions are ported by the rest of that plan.
//!
//! Equivalence decisions:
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
//! - `resolve_move` ends after the push when the two points are closer than
//!   0.01 (the oracle build returns there; the decomp's C omits the return,
//!   Q-4b3-11). The hit's triangle goes into the clip planes of the dynamic
//!   camera's owner (`func_80110898`, `func_80110060`), not of the camera the
//!   function was asked for: they are the same camera by construction (the owner
//!   holds the dynamic camera).

use crate::actors::framework::world::OcclusionWorld;
use crate::subsystems::camera::dynamic::dynamic_of_mut;
use crate::subsystems::camera::{CameraRef, CameraState};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags};
use bt_core::math::scalar::max_f32;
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
