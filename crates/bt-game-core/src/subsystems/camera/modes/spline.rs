//! `subsystems::camera::modes::spline` (TU `nc/ba/spline.c`): the spline camera (row 14 of the mode table), a rail
//! camera. A trigger node attaches the dynamic camera to a level path; it slides along the path to stay about 500
//! to 550 units from the player, with an eased speed and a blend-in from where it was. Component 17 of the dynamic
//! camera is [`SplineCamera`]. Unit `l1/first_person` of wave 4d (`l1/first_person.md`, F80 to F89).
//!
//! Provenance: `ncbaspline_entrypoint_0` (the size) is dropped (D-20). `func_80800008` (the path of the held id,
//! `func_800D7520`) is merged into the path calls of the services, which take the id; `ncbaspline_entrypoint_1`
//! and `_3` forward their camera to [`reset`] (K&R, the camera passes through) and are merged into it.
//!
//! The component holds the path's id (-1 for none), not a reference: each use asks the path services, as the
//! original asks for the path each time. Every path call of the original is a method of [`SplineServices`]; the
//! player's movement class, the camera's spline switch, the trigger and cube queries are its others.

use super::{ModeWorld, dynamic_mut};
use crate::actors::framework::props::node::NodePropRef;
use crate::actors::player::{MovementClass, PlayerSlot};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::components::{TargetMode, set_target_mode};
use crate::subsystems::camera::dynamic::{DynamicMode, set_spring, switch_mode};
use crate::subsystems::paths::PathId;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::geometry::closest_point_on_line;
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::vec3::{self, IntVec3, Vec3};

/// The movement class in which the camera does not attach (swimming).
const NO_ATTACH_CLASS: i32 = 4;
/// The span the pace's probes look ahead and behind along the path.
const PROBE_SPAN: f32 = 1000.0;
/// The probes' distances to the focus must differ by more than this for the camera to move.
const PROBE_TOLERANCE: f32 = 3.0;
/// The band of distances along the path in which the camera rests, and the distances its speed is remapped over.
const BAND_FAR: f32 = 550.0;
const BAND_NEAR: f32 = 500.0;
const FAR_LIMIT: f32 = 650.0;
const NEAR_LIMIT: f32 = 400.0;
/// The fastest speed along the path.
const TOP_SPEED: f32 = 1500.0;
/// The share of the difference the speed eases by while it grows.
const EASE: f32 = 0.08;
/// The step of the tangent probe at a path's end and the length of the tangent line.
const END_PROBE: f32 = 0.001;
const END_LINE: f32 = 400.0;
/// The steps of the arc-length estimate.
const ARC_STEPS: i32 = 15;
/// The flags the attach's visibility search skips (the triangles of water and its kin).
const ATTACH_SKIP: SurfaceFlags = SurfaceFlags(0x20020);

/// T16. Component 17 of the dynamic camera (0x30 bytes, `nc/ba/spline.c:SplineState48`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplineCamera {
    /// +0x00: the path's id; -1 for none.
    pub path: i32,
    /// +0x04: the speed along the path.
    pub speed: f32,
    /// +0x08: the parameter on the path, 0 to 1.
    pub t: f32,
    /// +0x0C: the camera's position at the attach.
    pub start_position: Vec3,
    /// +0x18: the blend from the start position to the path, 0 to 1.
    pub blend: f32,
    /// +0x1C: the path's point at the attach.
    pub rail_position: Vec3,
    /// +0x28: the trigger's node id; 0 none, -1 left.
    pub trigger: i32,
    /// +0x2C: 1 at the attach, 2 from the first update.
    pub phase: u8,
    /// +0x2D: the dynamic mode at the attach (stored, never read).
    pub previous_mode: u8,
    /// +0x2E, +0x2F: the path's start and end hold the camera (the trigger prop's ends 1 to 3).
    pub keep_at_start: u8,
    pub keep_at_end: u8,
}

impl Default for SplineCamera {
    /// Zeroed, as the dynamic camera's creation leaves the block (the set-up [`reset`] stores the path -1).
    fn default() -> Self {
        Self {
            path: 0,
            speed: 0.0,
            t: 0.0,
            start_position: Vec3::ZERO,
            blend: 0.0,
            rail_position: Vec3::ZERO,
            trigger: 0,
            phase: 0,
            previous_mode: 0,
            keep_at_start: 0,
            keep_at_end: 0,
        }
    }
}

/// T17. [`pace`]'s result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplinePace {
    /// 0: an end that does not hold was reached.
    Release,
    /// 1: moving, or the two probes are within 3 of each other.
    Moving,
    /// 2: in the band, no speed.
    Still,
}

/// What the spline camera asks of the paths, the triggers, the node database and the player.
pub trait SplineServices {
    /// `func_800D7520`: the path of an id. The original asks for it (`func_80800008`) before each use of the held
    /// path, so the world's calls come in the original's order.
    fn lookup_path(&mut self, id: i32) -> PathId;
    /// `func_800C82CC` on the path of `func_800D7520`: the parameter on the path nearest to a point.
    fn nearest_path_parameter(&mut self, path: PathId, point: &Vec3) -> f32;
    /// `func_800C7A68`: the path's point at a parameter.
    fn rail_point(&mut self, path: PathId, t: f32) -> Vec3;
    /// `func_800C7B28`: the length of the path between two parameters in `steps` steps.
    fn rail_length(&mut self, path: PathId, from: f32, to: f32, steps: i32) -> f32;
    /// `func_800C7FD4`: a parameter moved on by a distance.
    fn rail_advance(&mut self, path: PathId, t: f32, distance: f32) -> f32;
    /// `func_800FB1EC`: the parameter of the farthest point from `t` on that the point sees.
    fn rail_visible(&mut self, path: PathId, t: f32, point: &Vec3, skip: SurfaceFlags) -> f32;
    /// `_glsplinefind_entrypoint_3`: the path with a node exactly at a position.
    fn rail_at_point(&mut self, position: &Vec3) -> PathId;
    /// `func_800D5424`: the camera path of a trigger's selector.
    fn trigger_camera_path(&mut self, selector: i32) -> i32;
    /// `func_800D542C`: the node id of a camera path.
    fn trigger_node_id(&mut self, path: i32) -> i32;
    /// The selector of a trigger prop (the halfword at +8 of the prop, which the original reads directly).
    fn trigger_prop_selector(&mut self, prop: NodePropRef) -> i32;
    /// `_gccubesearch_entrypoint_14`: the first prop with an id, near a cube.
    fn first_prop_in_cube(&mut self, id: i32, cube: &IntVec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`: where a prop stands.
    fn trigger_prop_place(&mut self, prop: NodePropRef) -> Vec3;
    /// `_gspropctrl_entrypoint_13`: the prop's ends (the low part of its parameter).
    fn trigger_prop_ends(&mut self, prop: NodePropRef) -> i32;
    /// `func_800F5C94`: how the player moves.
    fn player_movement_class(&mut self, player: PlayerSlot) -> MovementClass;
}

/// The world of the spline mode.
pub trait SplineWorld: ModeWorld + SplineServices {}

impl<W: ModeWorld + SplineServices> SplineWorld for W {}

/// The path of the component (the original's `func_800D7520` of the held id; the service resolves it).
fn held_path<W: SplineWorld>(world: &mut W, camera: CameraRef) -> PathId {
    let id = dynamic_mut(world, camera).spline.path;
    world.lookup_path(id)
}

/// F80. Clears the component: no path, no speed, parameter 0, no trigger, phase 0, no hold at the end (the hold at
/// the start is copied from it), the start position and the rail's point cleared, the blend 0.
#[doc(alias = "func_8080002C_ncbaspline")]
#[doc(alias = "ncbaspline_entrypoint_1")]
#[doc(alias = "ncbaspline_entrypoint_3")]
pub fn reset<W: SplineWorld>(world: &mut W, camera: CameraRef) {
    let spline = &mut dynamic_mut(world, camera).spline;
    spline.path = -1;
    spline.speed = 0.0;
    spline.t = 0.0;
    spline.trigger = 0;
    spline.phase = 0;
    spline.keep_at_end = 0;
    spline.keep_at_start = spline.keep_at_end;
    vec3::clear(&mut spline.start_position);
    vec3::clear(&mut spline.rail_position);
    spline.blend = 0.0;
}

/// F81. Target mode 1 and the spring (stiffness 3, damping 8).
#[doc(alias = "ncbaspline_entrypoint_2")]
pub fn enter<W: SplineWorld>(world: &mut W, camera: CameraRef) {
    set_target_mode(world, camera, TargetMode::PLAYER);
    set_spring(world, camera, 3.0, 8.0);
}

/// F82. The focus as target mode 1 gives it: the mode is set to 1, the focus read, the saved mode restored.
#[doc(alias = "func_80800130_ncbaspline")]
pub fn focus_in_mode_1<W: SplineWorld>(world: &mut W, camera: CameraRef) -> Vec3 {
    let saved = dynamic_mut(world, camera).target.mode();
    set_target_mode(world, camera, TargetMode::PLAYER);
    let focus = dynamic_mut(world, camera).target.focus();
    set_target_mode(world, camera, saved);
    focus
}

/// F83. How far the camera is along the path from the focus. At a path end (the focus's nearest parameter exactly
/// 0 or 1): the distance from `position` to the focus's projection on the end's tangent line (400 long, from the
/// probe 0.001 inside the path); else the arc length between the nearest and the current parameter (15 steps).
#[doc(alias = "func_8080017C_ncbaspline")]
#[doc(alias = "func_80800008_ncbaspline")]
pub fn distance_along<W: SplineWorld>(
    world: &mut W,
    camera: CameraRef,
    path: PathId,
    focus: &Vec3,
    position: &Vec3,
) -> f32 {
    let near_t = world.nearest_path_parameter(path, focus);
    if near_t == 0.0 || near_t == 1.0 {
        let near_position = world.rail_point(path, near_t);
        let probe_t = if near_t == 0.0 {
            near_t + END_PROBE
        } else {
            near_t - END_PROBE
        };
        let step_position = world.rail_point(path, probe_t);
        let mut direction = Vec3::ZERO;
        vec3::subtract(&mut direction, &step_position, &near_position);
        vec3::set_length(&mut direction, END_LINE);
        let mut line_end = Vec3::ZERO;
        vec3::add(&mut line_end, &direction, &near_position);
        let mut projection = Vec3::ZERO;
        closest_point_on_line(&mut projection, &near_position, &line_end, focus);
        return vec3::distance(&projection, position);
    }
    let _ = world.rail_point(path, near_t);
    let current = dynamic_mut(world, camera).spline.t;
    if near_t < current {
        world.rail_length(path, near_t, current, ARC_STEPS)
    } else {
        world.rail_length(path, current, near_t, ARC_STEPS)
    }
}

/// F84. The pace. The path point 1000 ahead and 1000 behind are asked of the focus; when their distances differ by
/// more than 3, the speed is towards the nearer one: above 550 from the camera, 550 to 650 remapped to 0 to 1500;
/// below 500, 400 to 500 remapped to 1500 to 0 and reversed; it eases by 0.08 while its magnitude grows, else is
/// set; the parameter advances by it; at an end that does not hold ([`SplineCamera::keep_at_end`] at 1, `keep_at_start` at 0) the result is
/// [`SplinePace::Release`].
#[doc(alias = "func_80800318_ncbaspline")]
pub fn pace<W: SplineWorld>(world: &mut W, camera: CameraRef, position: &Vec3) -> SplinePace {
    let path = held_path(world, camera);
    let focus = focus_in_mode_1(world, camera);
    let rail_distance = distance_along(world, camera, path, &focus, position);
    let t = dynamic_mut(world, camera).spline.t;
    let ahead_t = world.rail_advance(path, t, PROBE_SPAN);
    let behind_t = world.rail_advance(path, t, -PROBE_SPAN);
    let ahead_position = world.rail_point(path, ahead_t);
    let behind_position = world.rail_point(path, behind_t);
    let ahead_distance = vec3::distance(&focus, &ahead_position);
    let behind_distance = vec3::distance(&focus, &behind_position);
    let mut speed = 0.0;
    if abs_f32(ahead_distance - behind_distance) > PROBE_TOLERANCE {
        let direction = if ahead_distance < behind_distance {
            1.0
        } else {
            -1.0
        };
        if rail_distance > BAND_FAR {
            speed = remap_clamped(rail_distance, BAND_FAR, FAR_LIMIT, 0.0, TOP_SPEED) * direction;
        } else if rail_distance < BAND_NEAR {
            speed =
                remap_clamped(rail_distance, NEAR_LIMIT, BAND_NEAR, TOP_SPEED, 0.0) * -direction;
        }
        let spline = &mut dynamic_mut(world, camera).spline;
        if abs_f32(spline.speed) < abs_f32(speed) {
            spline.speed += (speed - spline.speed) * EASE;
        } else {
            spline.speed = speed;
        }
        let (t, held_speed) = (spline.t, spline.speed);
        let advanced = world.rail_advance(path, t, held_speed);
        let spline = &mut dynamic_mut(world, camera).spline;
        spline.t = advanced;
        if (speed > 0.0 && advanced == 1.0 && spline.keep_at_end == 0)
            || (speed < 0.0 && advanced == 0.0 && spline.keep_at_start == 0)
        {
            return SplinePace::Release;
        }
    } else {
        return SplinePace::Moving;
    }
    if speed != 0.0 {
        SplinePace::Moving
    } else {
        SplinePace::Still
    }
}

/// The blend of [`update`]: while it is below 1 it grows by `30 * delta * fade(blend)`, and a result below 1 pulls
/// the path's `position` back towards the attach's start position by that share; returns the pose to store.
fn blend_in(spline: &mut SplineCamera, delta: f32, position: Vec3) -> Vec3 {
    let mut position = position;
    if spline.blend < 1.0 {
        let blend = spline.blend;
        let fade = remap_clamped(blend, 0.5, 1.0, 0.05, 0.01);
        let blend = blend + (30.0 * delta) * fade;
        spline.blend = blend;
        if blend < 1.0 {
            let mut offset = Vec3::ZERO;
            vec3::subtract(&mut offset, &position, &spline.start_position);
            vec3::scale_assign(&mut offset, blend);
            let start = spline.start_position;
            vec3::add(&mut position, &start, &offset);
        }
    }
    position
}

/// F85. The update (row 14). With a path: phase 1 becomes 2; the camera's position is read; when the trigger left
/// (-1) or the pace releases, the trigger is cleared and nothing more happens; else the position is the path's
/// point at the parameter, blended in from the start position while the blend is below 1
/// (`blend += 30 * delta * ease(blend)`), stored, and the rotation looks from the focus.
#[doc(alias = "ncbaspline_entrypoint_4")]
pub fn update<W: SplineWorld>(world: &mut W, camera: CameraRef) {
    if dynamic_mut(world, camera).spline.path == -1 {
        return;
    }
    {
        let spline = &mut dynamic_mut(world, camera).spline;
        if spline.phase == 1 {
            spline.phase = 2;
        }
    }
    let position = dynamic_mut(world, camera).position();
    if dynamic_mut(world, camera).spline.trigger == -1
        || pace(world, camera, &position) == SplinePace::Release
    {
        dynamic_mut(world, camera).spline.trigger = 0;
        return;
    }
    let path = held_path(world, camera);
    let t = dynamic_mut(world, camera).spline.t;
    let position = world.rail_point(path, t);
    let delta = world.frame_time().delta();
    let position = blend_in(&mut dynamic_mut(world, camera).spline, delta, position);
    let dynamic = dynamic_mut(world, camera);
    dynamic.set_position(&position);
    let focus = dynamic.target.focus();
    let rotation = dynamic.rotation_from(&focus);
    dynamic.set_rotation(&rotation);
}

/// F86. A trigger left: the trigger is -1 when one is held (the original's other two arguments are not read).
#[doc(alias = "ncbaspline_entrypoint_5")]
pub fn leave_path<W: SplineWorld>(world: &mut W, camera: CameraRef) {
    let spline = &mut dynamic_mut(world, camera).spline;
    if spline.trigger != 0 {
        spline.trigger = -1;
    }
}

/// F87. A trigger entered: [`attach`] with the camera path of the trigger prop's selector.
#[doc(alias = "ncbaspline_entrypoint_6")]
pub fn enter_path<W: SplineWorld>(world: &mut W, camera: CameraRef, prop: NodePropRef) {
    let selector = world.trigger_prop_selector(prop);
    let path = world.trigger_camera_path(selector);
    attach(world, camera, path);
}

/// F88. Unless the player's movement class is 4: for a trigger node other than the held one, while the held one is
/// not -1, the trigger's prop near the player; with one: its ends (1: hold at the start; 2: at the end; 3: both;
/// else neither), the mode, the start position, the path at the prop, the nearest visible parameter, phase 1, the
/// rail point; when the pace moves, the mode 14 and the player's spline camera; else the trigger is cleared.
///
/// # Panics
///
/// If the player's position does not fit the cube's integers (`vec3::float_to_int`).
#[doc(alias = "ncbaspline_entrypoint_7")]
pub fn attach<W: SplineWorld>(world: &mut W, camera: CameraRef, trigger: i32) {
    let player = dynamic_mut(world, camera).player();
    if world.player_movement_class(player).0 == NO_ATTACH_CLASS {
        return;
    }
    let id = world.trigger_node_id(trigger);
    let held = dynamic_mut(world, camera).spline.trigger;
    if id == held || held == -1 {
        return;
    }
    let player_position = world.player_position_of(player);
    let mut cube = IntVec3::default();
    vec3::float_to_int(&mut cube, &player_position);
    let Some(prop) = world.first_prop_in_cube(id, &cube) else {
        return;
    };
    let place = world.trigger_prop_place(prop);
    let ends = world.trigger_prop_ends(prop);
    let (keep_at_start, keep_at_end) = match ends {
        1 => (1, 0),
        2 => (0, 1),
        3 => (1, 1),
        _ => (0, 0),
    };
    let dynamic = dynamic_mut(world, camera);
    dynamic.spline.keep_at_start = keep_at_start;
    dynamic.spline.keep_at_end = keep_at_end;
    dynamic.spline.previous_mode = dynamic.mode().0 as u8;
    let position = dynamic.position();
    dynamic.spline.start_position = position;
    dynamic.spline.blend = 0.0;
    dynamic.spline.trigger = id;
    let path = world.rail_at_point(&place);
    dynamic_mut(world, camera).spline.path = path.0;
    let path = held_path(world, camera);
    let t = world.nearest_path_parameter(path, &position);
    let path = held_path(world, camera);
    let t = world.rail_visible(path, t, &position, ATTACH_SKIP);
    let path = held_path(world, camera);
    let rail_position = world.rail_point(path, t);
    let spline = &mut dynamic_mut(world, camera).spline;
    spline.t = t;
    spline.phase = 1;
    spline.rail_position = rail_position;
    if pace(world, camera, &rail_position) == SplinePace::Moving {
        switch_mode(world, camera, DynamicMode::SPLINE);
        let player = dynamic_mut(world, camera).player();
        world.enter_spline_camera(player, 1);
    } else {
        dynamic_mut(world, camera).spline.trigger = 0;
    }
}

/// F89. Whether no trigger is held (below 1).
#[doc(alias = "ncbaspline_entrypoint_8")]
pub fn finished<W: SplineWorld>(world: &mut W, camera: CameraRef) -> bool {
    dynamic_mut(world, camera).spline.trigger < 1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A blend and a frame time whose step lands exactly on 1.0 (found by search: the sum is a float coincidence).
    fn exact_step() -> (f32, f32) {
        let fade = |at: f32| remap_clamped(at, 0.5, 1.0, 0.05, 0.01);
        for hundredth in 1..500 {
            let delta = hundredth as f32 * 0.0001;
            let mut at = 0.9f32;
            for _ in 0..8 {
                at = 1.0 - (30.0 * delta) * fade(at);
            }
            for _ in 0..16 {
                if at < 1.0 && at + (30.0 * delta) * fade(at) == 1.0 {
                    return (at, delta);
                }
                at = at.next_up();
            }
        }
        panic!("no exact step found");
    }

    #[test]
    fn a_blend_that_reaches_exactly_one_takes_the_path_point_unchanged() {
        let (blend, delta) = exact_step();
        for i in 0..200 {
            let k = i as f32;
            let start = Vec3::new(0.1 + k * 0.37, -3.3 + k * 0.011, 7.7 - k * 0.29);
            let point = Vec3::new(0.3 + k * 0.53, 1.9 - k * 0.017, -2.2 + k * 0.41);
            let mut spline = SplineCamera {
                blend,
                start_position: start,
                ..SplineCamera::default()
            };
            let got = blend_in(&mut spline, delta, point);
            assert_eq!(spline.blend, 1.0);
            assert_eq!(got, point, "start {start:?}");
        }
    }

    #[test]
    fn a_blend_below_one_pulls_towards_the_start_and_one_or_more_leaves_it() {
        let start = Vec3::new(10.0, 0.0, 0.0);
        let point = Vec3::new(20.0, 0.0, 0.0);
        let mut spline = SplineCamera {
            blend: 0.0,
            start_position: start,
            ..SplineCamera::default()
        };
        let got = blend_in(&mut spline, 0.0, point);
        assert_eq!((spline.blend, got), (0.0, start));
        let mut spline = SplineCamera {
            blend: 1.0,
            start_position: start,
            ..SplineCamera::default()
        };
        assert_eq!(blend_in(&mut spline, 0.05, point), point);
        assert_eq!(spline.blend, 1.0);
    }
}
