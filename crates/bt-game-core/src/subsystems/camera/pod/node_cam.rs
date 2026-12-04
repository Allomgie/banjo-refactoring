//! `subsystems::camera::pod::node_cam` (TU `nc/pod/ucam.c`): the pod's node camera, a camera along a spline built from a chain
//! of camera-database nodes. The chain's first node gives the kind: 5 builds a position spline ([`SplineFollower`], two vector
//! and three scalar channels), 6 a spline relative to an actor (three vector and four scalar channels) and 8 a timed spline
//! ([`TimedSpline`]). Each frame the camera steps the spline, reports progress to the pod, applies the view to the pod and
//! advances the spline's time by the intro sync's or the game's frame time.
//!
//! # Provenance
//!
//! The camera's block (0x68 bytes) is [`NodeCamera`]; the two handles at +0x00 and +0x02 are the optional boxed splines and
//! the handle table's dereference (`ncpoducam_entrypoint_1`) and free (`_6`) are dropped (D-20). The original's heap calls
//! stay visible as hooks of [`NodeCameraWorld`]: `lookup_*` for every dereference of a handle, `free_*` and `adopt_*` for the
//! free and the allocation. [`LookAt`], [`SubCameraFlags`] and [`CameraStep`] were declared by the pod's unit (L1 `pod.md`)
//! and are pulled forward into `pod.rs` by this unit.
//!
//! The look-at's `is_still_there` (`func_808001F0_ncpoducam`) and `update_look_at` (`func_8080021C_ncpoducam`) are merged into
//! the pod's unit ([`super::is_still_there`], [`super::update_look_at`]).
//!
//! # Equivalence decisions
//!
//! - **I1.** The fall-through switches of `func_808007D0` and `func_80800854` run kinds 5 and 6 and fall into the empty
//!   case of kind 8; the `match` names 5 and 6 together.
//! - **I2.** The node's flag test is handed on as the key's `on`.
//! - **I3.** State 2 reports and applies the view; it neither steps nor tests the end.
//! - **V4** The tracked marker's number is never written by the camera's creation: a camera that tests the target
//!   (`RELATIVE_TO_TARGET`) before [`track_target`] panics.
//! - **V5** The byte at +0x64 is read by `ADVANCE_FIRST` before any write; the original's heap block is uncleared, the port
//!   creates it as 0: the first frame is skipped once.
//! - **V6** `ncpoducam_entrypoint_8` hands the timed spline's crossing test no frame time (a register no caller defines):
//!   kind 8 panics.
//! - A node of a chain that lacks a field the builders read (the getters answer `None`) leaves the channel at its zero, and the
//!   flag and number locals at the previous node's value (the original's stack leftover); a node without a successor
//!   panics (the original walks the same node for ever); a node of kind 6 without an actor number panics.
//! - The node camera's [`free_splines`], [`passed`] and [`progress`] are functions with the world (the plan declared methods):
//!   each makes a heap call the oracle sees.

use super::{
    CameraStep, LookAt, PodFlags, PodPlayerWorld, SubCameraFlags, TrackedMarker, is_still_there,
    update_look_at,
};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::camera::{CameraRef, NodeFlags};
use crate::subsystems::paths::spline_follower::SplineFollower;
use crate::subsystems::paths::timed_spline::{
    BRANCH_FLAG, KeyFlags, TimedSpline, advance_timed_spline,
};
use crate::subsystems::progress::ProgressWorld;
use bt_core::math::angle::{
    pitch_and_yaw_between_points, pitch_between_points, signed_angle_difference, yaw_between_points,
};
use bt_core::math::scalar::unwrap_keyframe_angles;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The event the node camera sends each frame.
const EVENT_PROGRESS: i32 = 14;
/// The event the node camera sends when a cut was jumped.
const EVENT_CUT: i32 = 12;
/// The event the node camera sends at the end of the chain.
const EVENT_END: i32 = 11;
/// The field of view the view's reset sets (and the one at which the zoom is handed on).
const DEFAULT_FIELD_OF_VIEW: f32 = 40.0;
/// The factor of the anchor's smoothing.
const ANCHOR_SMOOTHING: f32 = 0.1;
/// The length of the second point of the look direction of kind 6.
const LOOK_DISTANCE: f32 = 100.0;
/// The factor of the timed spline's time step.
const TIMED_RATE: f32 = 100.0;
/// The node flag bits the builders read.
const NODE_FLAG_CUT: NodeFlags = NodeFlags(0x8);
const NODE_FLAG_ENDS_SECTION: NodeFlags = NodeFlags(0x100);
const NODE_FLAG_STARTS_SECTION: NodeFlags = NodeFlags(0x200);
const NODE_FLAG_BRANCH: NodeFlags = NodeFlags(0x400);

/// T1. The node kind the camera runs (+0x60, the node's kind byte) \[O2: the database's kind byte; 5, 6 and 8 have cases, any
/// other builds no spline and runs without one; 0xFF before the start\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeCameraKind(pub u8);

impl NodeCameraKind {
    /// A position spline: position, rotation, field of view and zoom along the path.
    pub const POSITION_SPLINE: Self = Self(5);
    /// A spline relative to an actor's pose.
    pub const RELATIVE_SPLINE: Self = Self(6);
    /// A timed spline.
    pub const TIMED_SPLINE: Self = Self(8);
    /// Before the start.
    pub const UNSET: Self = Self(0xFF);
}

/// T2. The camera's state (+0x5C) \[O5: closed set; written only with the literals 0 to 3\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeCameraState {
    /// Not started.
    Idle = 0,
    /// Runs along its spline.
    Running = 1,
    /// Ended and held at the end (`HOLD_AT_END`).
    Holding = 2,
    /// Ended and released.
    Released = 3,
}

/// The pose of an actor: the two vectors kind 6 anchors its spline to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActorPose {
    /// The actor's position.
    pub position: Vec3,
    /// The actor's rotation.
    pub rotation: Vec3,
}

/// S1. The node camera (0x68 bytes).
#[derive(Debug)]
pub struct NodeCamera {
    /// +0x00: kinds 5 and 6 (D-20: the handle).
    pub spline: Option<Box<SplineFollower>>,
    /// +0x02: kind 8 (D-20: the handle).
    pub timed_spline: Option<Box<TimedSpline>>,
    /// +0x04, +0x10: the view.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x1C, +0x20, +0x3C, +0x63. The number is never written by the creation (V4).
    pub look_at: LookAt,
    /// +0x24, +0x30: kind 6's anchor (the actor's pose, smoothed).
    pub anchor_position: Vec3,
    pub anchor_rotation: Vec3,
    /// +0x48.
    pub flags: SubCameraFlags,
    /// +0x4C: the last event's answer (written, never read; kept).
    pub last_answer: CameraStep,
    /// +0x50, +0x54.
    pub field_of_view: f32,
    pub zoom: f32,
    /// +0x58: the first node of the chain.
    pub node: i16,
    /// +0x5C.
    pub state: NodeCameraState,
    /// +0x60.
    pub kind: NodeCameraKind,
    /// +0x62: set to 0 at the creation, never read (kept).
    pub unknown_62: u8,
    /// +0x64: the first frame of `ADVANCE_FIRST` is behind \[O1; V5: the original never initialises it, the port creates it
    /// as 0\].
    pub first_frame_done: u8,
    /// +0x65: the intro sync's flag at the creation \[O1\].
    pub intro_sync: u8,
}

/// The calls the node camera makes outside its unit: the pod, the camera database, the actors, the two look-at functions of
/// the pod's unit, the heap's handle table and the clocks. One method per original callee.
pub trait NodeCameraWorld: ProgressWorld + ActorWorld + PodPlayerWorld {
    /// The camera's node camera (`ncpoducam_entrypoint_1`'s block, without its heap call).
    ///
    /// # Panics
    ///
    /// If the camera has no pod or its pod is not of the node kind.
    fn node_camera(&mut self, camera: CameraRef) -> &mut NodeCamera;
    /// The heap's dereference of the camera's own handle (`func_8001B798`, the head of `ncpoducam_entrypoint_7`).
    fn lookup_camera_block(&mut self, camera: CameraRef);
    /// The heap's dereference of the position spline's handle (`func_8001B798`).
    fn lookup_spline(&mut self, camera: CameraRef);
    /// The heap's dereference of the timed spline's handle (`func_8001B798`).
    fn lookup_timed_spline(&mut self, camera: CameraRef);
    /// Frees a position spline's heap block (`func_8001B754`); the record is dropped.
    fn free_spline(&mut self, camera: CameraRef, spline: Box<SplineFollower>);
    /// Frees a timed spline's heap block (`func_8001B754`); the record is dropped.
    fn free_timed_spline(&mut self, camera: CameraRef, spline: Box<TimedSpline>);
    /// Allocates the heap block of a new position spline and stores it as the camera's (`func_8001B668`).
    fn adopt_spline(&mut self, camera: CameraRef, spline: SplineFollower);
    /// Allocates the heap block of a new timed spline and stores it as the camera's (`func_8001B668`).
    fn adopt_timed_spline(&mut self, camera: CameraRef, spline: TimedSpline);

    /// Passes an event with the node to the pod's camera (`func_80110024`, then `_ncpod_entrypoint_5` with no reply).
    fn pod_event(&mut self, camera: CameraRef, event: i32, node: i16) -> CameraStep;
    /// Hands the pod the view (`func_80110024`, then `_ncpod_entrypoint_8`, `_9` and, with a zoom, `_11`).
    fn pod_apply_view(
        &mut self,
        camera: CameraRef,
        position: &Vec3,
        rotation: &Vec3,
        field_of_view: f32,
        zoom: Option<f32>,
    );
    /// Ends the pod's sub-camera (`func_80110024`, then `_ncpod_entrypoint_12` with the kind 0).
    fn end_pod_camera(&mut self, camera: CameraRef);

    /// The mode flag at the creation (`func_800E6A00`).
    fn default_mode_flag(&mut self) -> u8;
    /// The intro sync's frame time (`_glintrosyncDll_entrypoint_5`).
    fn intro_sync_frame_time(&mut self) -> f32;
    /// The game's frame time (`func_800D8FF8`).
    fn frame_delta(&mut self) -> f32;

    /// The running number of a marker's actor (`(u16 at +18) >> 1`).
    fn marker_number(&mut self, marker: MarkerId) -> i32;
    /// The pose of the tracked marker's actor (`func_80106790`); `None` for no actor.
    fn tracked_actor_pose(&mut self, target: &TrackedMarker) -> Option<ActorPose>;
    /// The pose of the actor placed with the number (`_subaddiefind_entrypoint_12`); `None` for no actor.
    fn placed_actor_pose(&mut self, placement: i32) -> Option<ActorPose>;

    /// Selects a node of the camera database (`func_800A5800`).
    fn select_node(&mut self, node: i32);
    /// The kind of a node (`func_800A5854`).
    fn node_kind(&mut self, node: i32) -> u8;
    /// The selected node's position (`_cadbfunc_entrypoint_0`).
    fn node_position(&mut self) -> Option<Vec3>;
    /// The selected node's rotation (`_cadbfunc_entrypoint_2`).
    fn node_rotation(&mut self) -> Option<Vec3>;
    /// The selected node's speed (`_cadbfunc_entrypoint_10`).
    fn node_speed(&mut self) -> Option<f32>;
    /// The selected node's field of view (`_cadbfunc_entrypoint_12`).
    fn node_field_of_view(&mut self) -> Option<f32>;
    /// The selected node's zoom (`_cadbfunc_entrypoint_14`).
    fn node_zoom(&mut self) -> Option<f32>;
    /// The selected node's successor (`_cadbfunc_entrypoint_16`); -1 ends the chain.
    fn next_node(&mut self) -> Option<i16>;
    /// The selected node's distance (`_cadbfunc_entrypoint_18`).
    fn node_distance(&mut self) -> Option<f32>;
    /// The selected node's number (`_cadbfunc_entrypoint_24`).
    fn node_number(&mut self) -> Option<i32>;
    /// Whether the selected node has any of the flags (`_cadbfunc_entrypoint_29`).
    fn node_has_flags(&mut self, mask: NodeFlags) -> Option<bool>;
}

impl NodeCamera {
    /// F2. The view's reset at a start: the vectors cleared, the smoothing off, the field of view 40, the zoom 1.
    #[doc(alias = "func_80800000_ncpoducam")]
    pub fn reset_view(&mut self) {
        vec3::clear(&mut self.position);
        vec3::clear(&mut self.rotation);
        vec3::clear(&mut self.anchor_position);
        vec3::clear(&mut self.anchor_rotation);
        self.look_at.smoothing_started = 0;
        self.field_of_view = DEFAULT_FIELD_OF_VIEW;
        self.zoom = 1.0;
    }

    /// F6. Stores the flags (`ncpoducam_entrypoint_4`; the original stores the pod's word as `s16`).
    #[doc(alias = "ncpoducam_entrypoint_4")]
    pub fn set_flags(&mut self, flags: SubCameraFlags) {
        self.flags = flags;
    }

    /// F7. The flags (`ncpoducam_entrypoint_5`).
    #[must_use]
    #[doc(alias = "ncpoducam_entrypoint_5")]
    pub fn flags(&self) -> SubCameraFlags {
        self.flags
    }

    /// F22. Sets the look-at point (`ncpoducam_entrypoint_11`; the original declares one parameter and reads the point from
    /// its second register \[D\]).
    #[doc(alias = "ncpoducam_entrypoint_11")]
    pub fn set_look_point(&mut self, point: &Vec3) {
        vec3::copy(&mut self.look_at.point, point);
    }

    fn splines_run(&self) -> bool {
        matches!(self.kind.0, 5 | 6)
    }
}

/// F1. A node camera (`ncpoducam_entrypoint_0`; its allocation and the handle's dereference are the adapter's, the
/// handle's dereference `_1` and the free `_6` are dropped: D-20). Nothing but the vectors, the handles, the state, the
/// marker, the flags, the answer, the node, the kind and the intro sync byte is written; the rest is zero.
#[doc(alias = "ncpoducam_entrypoint_0")]
pub fn create_node_camera<W: NodeCameraWorld>(world: &mut W) -> NodeCamera {
    let intro_sync = world.default_mode_flag();
    NodeCamera {
        spline: None,
        timed_spline: None,
        position: Vec3::ZERO,
        rotation: Vec3::ZERO,
        look_at: LookAt {
            target: TrackedMarker {
                marker: None,
                number: None,
            },
            point: Vec3::ZERO,
            smoothing_started: 0,
        },
        anchor_position: Vec3::ZERO,
        anchor_rotation: Vec3::ZERO,
        flags: SubCameraFlags(0),
        last_answer: CameraStep(0),
        field_of_view: 0.0,
        zoom: 0.0,
        node: -1,
        state: NodeCameraState::Idle,
        kind: NodeCameraKind::UNSET,
        unknown_62: 0,
        first_frame_done: 0,
        intro_sync,
    }
}

/// Updates the look-at point of the camera and tells whether it looks at it (the pod's [`update_look_at`] on the node camera's
/// look-at and flags).
fn update_camera_look_at<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> bool {
    let cam = world.node_camera(camera);
    let (mut look, flags) = (cam.look_at, cam.flags);
    let result = update_look_at(world, &mut look, flags);
    world.node_camera(camera).look_at = look;
    result
}

/// F3. Starts the camera at a node: the first node is stored and the state set to running (`ncpoducam_entrypoint_2`; the
/// original declares a result and returns nothing \[D\]).
#[doc(alias = "ncpoducam_entrypoint_2")]
pub fn start_at_node<W: NodeCameraWorld>(world: &mut W, camera: CameraRef, node: i16) {
    world.node_camera(camera).node = node;
    set_state(world, camera, NodeCameraState::Running);
}

/// F4. The target and its running number (`ncpoducam_entrypoint_3`).
#[doc(alias = "ncpoducam_entrypoint_3")]
pub fn track_target<W: NodeCameraWorld>(world: &mut W, camera: CameraRef, target: MarkerId) {
    let number = world.marker_number(target);
    world.node_camera(camera).look_at.target = TrackedMarker {
        marker: Some(target),
        number: Some(number),
    };
}

/// F8. Frees both splines (`func_80800160_ncpoducam`).
#[doc(alias = "func_80800160_ncpoducam")]
pub fn free_splines<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    if let Some(spline) = world.node_camera(camera).spline.take() {
        world.free_spline(camera, spline);
    }
    if let Some(spline) = world.node_camera(camera).timed_spline.take() {
        world.free_timed_spline(camera, spline);
    }
}

/// The camera's position spline.
///
/// # Panics
///
/// "node camera: no spline" when the camera has none (the original dereferences the handle 0).
fn spline_mut<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> &mut SplineFollower {
    world
        .node_camera(camera)
        .spline
        .as_deref_mut()
        .expect("node camera: no spline")
}

/// The camera's timed spline.
///
/// # Panics
///
/// "node camera: no timed spline" when the camera has none.
fn timed_spline_mut<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> &mut TimedSpline {
    world
        .node_camera(camera)
        .timed_spline
        .as_deref_mut()
        .expect("node camera: no timed spline")
}

/// Smooths an angle of the anchor towards an actor's by a tenth of the signed difference.
fn smooth_angle(anchor: &mut f32, actor: f32) {
    *anchor += signed_angle_difference(actor, *anchor) * ANCHOR_SMOOTHING;
}

/// Smooths a coordinate of the anchor towards an actor's by a tenth of the difference.
fn smooth_coordinate(anchor: &mut f32, actor: f32) {
    *anchor += (actor - *anchor) * ANCHOR_SMOOTHING;
}

/// The actor kind 6 anchors to: the tracked target when `RELATIVE_TO_TARGET` is set (if it is still there), else the actor
/// placed with the first node's number.
///
/// # Panics
///
/// V4: "node camera: tracked number never written" for the target before [`track_target`]; "node camera: node has no actor
/// number" for a node without one (the original reads a stack leftover).
fn anchor_actor<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> Option<ActorPose> {
    let cam = world.node_camera(camera);
    if cam.flags.any(PodFlags::RELATIVE_TO_TARGET) {
        let target = cam.look_at.target;
        assert!(
            target.number.is_some(),
            "node camera: tracked number never written"
        );
        if is_still_there(world, &target) {
            world.tracked_actor_pose(&target)
        } else {
            None
        }
    } else {
        let node = cam.node;
        world.select_node(i32::from(node));
        let number = world
            .node_number()
            .expect("node camera: node has no actor number");
        world.placed_actor_pose(number)
    }
}

/// F9. The view of kind 6 (`func_808003A8_ncpoducam`; the original's second parameter is 0 at its only caller, so it is no
/// parameter \[O5\]).
#[doc(alias = "func_808003A8_ncpoducam")]
pub fn relative_spline_view<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    world.lookup_spline(camera);
    let spline = spline_mut(world, camera);
    let first = spline.vector_sample(0);
    let second = spline.vector_sample(2);
    let direction = spline.vector_sample(1);

    let actor = anchor_actor(world, camera);
    let cam = world.node_camera(camera);
    if let Some(actor) = actor {
        if !cam.flags.any(PodFlags::SMOOTH_LOOK_AT) || cam.look_at.smoothing_started == 0 {
            vec3::copy(&mut cam.anchor_rotation, &actor.rotation);
            vec3::copy(&mut cam.anchor_position, &actor.position);
            cam.look_at.smoothing_started = 1;
        } else {
            smooth_angle(&mut cam.anchor_rotation.x, actor.rotation.x);
            smooth_angle(&mut cam.anchor_rotation.y, actor.rotation.y);
            smooth_angle(&mut cam.anchor_rotation.z, actor.rotation.z);
            smooth_coordinate(&mut cam.anchor_position.x, actor.position.x);
            smooth_coordinate(&mut cam.anchor_position.y, actor.position.y);
            smooth_coordinate(&mut cam.anchor_position.z, actor.position.z);
        }
    }

    let anchor_rotation = cam.anchor_rotation;
    let anchor_position = cam.anchor_position;
    vec3::copy(&mut cam.position, &second);
    let (x, y, z) = (cam.position.x, cam.position.y, cam.position.z);
    vec3::rotate_zxy(&mut cam.position, &anchor_rotation, x, y, z);
    vec3::add_assign(&mut cam.position, &anchor_position);

    if !cam.flags.any(PodFlags::TRACK_TARGET) {
        let mut origin = first;
        vec3::rotate_zxy(&mut origin, &anchor_rotation, first.x, first.y, first.z);
        vec3::add_assign(&mut origin, &anchor_position);
        let mut ahead = first;
        let mut offset = Vec3::ZERO;
        vec3::rotate_xyz(&mut offset, &direction, LOOK_DISTANCE, 0.0, 0.0);
        vec3::add_assign(&mut ahead, &offset);
        let (x, y, z) = (ahead.x, ahead.y, ahead.z);
        vec3::rotate_zxy(&mut ahead, &anchor_rotation, x, y, z);
        vec3::add_assign(&mut ahead, &anchor_position);
        cam.rotation.z = normalize_degrees(-pitch_between_points(&origin, &ahead));
        cam.rotation.x = -normalize_degrees(pitch_between_points(&origin, &cam.position));
        cam.rotation.y = normalize_degrees(yaw_between_points(&origin, &cam.position));
    }

    if update_camera_look_at(world, camera) {
        let cam = world.node_camera(camera);
        let (point, position) = (cam.look_at.point, cam.position);
        pitch_and_yaw_between_points(&point, &position, &mut cam.rotation);
        cam.rotation.x = -cam.rotation.x;
        cam.rotation.z = 0.0;
    }
    let spline = spline_mut(world, camera);
    let field_of_view = spline.scalar(0);
    spline.set_position(&second);
    world.node_camera(camera).field_of_view = field_of_view;
}

/// F10. The view of kind 5 (`func_80800704_ncpoducam`; the second parameter is 0 at its only caller \[O5\]).
#[doc(alias = "func_80800704_ncpoducam")]
pub fn position_spline_view<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    world.lookup_spline(camera);
    let spline = spline_mut(world, camera);
    let position = spline.vector_sample(0);
    let rotation = spline.vector_sample(1);
    let field_of_view = spline.scalar(0);
    let zoom = spline.scalar(1);
    world.node_camera(camera).position = position;
    if update_camera_look_at(world, camera) {
        let cam = world.node_camera(camera);
        let point = cam.look_at.point;
        pitch_and_yaw_between_points(&point, &position, &mut cam.rotation);
        cam.rotation.x = -cam.rotation.x;
        cam.rotation.z = 0.0;
    } else {
        world.node_camera(camera).rotation = rotation;
    }
    let cam = world.node_camera(camera);
    cam.field_of_view = field_of_view;
    cam.zoom = zoom;
    spline_mut(world, camera).set_position(&position);
}

/// F11. One step of the spline of kinds 5 and 6 (`func_808007D0_ncpoducam`; the original declares a result and returns
/// nothing \[D\]).
#[doc(alias = "func_808007D0_ncpoducam")]
pub fn step_spline<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    if !world.node_camera(camera).splines_run() {
        return;
    }
    world.lookup_spline(camera);
    // The sampler uses the game's frame time unless the follower is paused (reading it is free).
    let frame_time = world.frame_delta();
    let spline = spline_mut(world, camera);
    spline.sample_speed(frame_time);
    let progress = spline.progress();
    spline.set_previous_progress(progress);
    spline.advance();
    spline.sample();
}

/// F12. Reports progress (event 14) and a jumped cut (event 12) to the pod (`func_80800854_ncpoducam`).
#[doc(alias = "func_80800854_ncpoducam")]
pub fn report_progress<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    let node = world.node_camera(camera).node;
    let mut result = world.pod_event(camera, EVENT_PROGRESS, node);
    if result == CameraStep::POD_LEFT {
        return result;
    }
    world.node_camera(camera).last_answer = result;
    let mut cut = false;
    if world.node_camera(camera).splines_run() {
        world.lookup_spline(camera);
        cut = spline_mut(world, camera).cut_jumped() != 0;
    }
    if cut {
        result = world.pod_event(camera, EVENT_CUT, node);
        if result == CameraStep::POD_LEFT {
            return result;
        }
        world.node_camera(camera).last_answer = result;
    }
    result
}

/// F13. Advances the spline's time by the intro sync's or the game's frame time (`func_80800944_ncpoducam`).
#[doc(alias = "func_80800944_ncpoducam")]
pub fn advance_time<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    let frame_time = if world.node_camera(camera).intro_sync != 0 {
        world.intro_sync_frame_time()
    } else {
        world.frame_delta()
    };
    match world.node_camera(camera).kind {
        NodeCameraKind::TIMED_SPLINE => {
            world.lookup_timed_spline(camera);
            let mut spline = world
                .node_camera(camera)
                .timed_spline
                .take()
                .expect("node camera: no timed spline");
            let current = spline.time();
            spline.set_previous_time(current);
            advance_timed_spline(
                world,
                &mut spline,
                current,
                TIMED_RATE * frame_time + current,
            );
            world.node_camera(camera).timed_spline = Some(spline);
        }
        NodeCameraKind::POSITION_SPLINE | NodeCameraKind::RELATIVE_SPLINE => {
            world.lookup_spline(camera);
            spline_mut(world, camera).correct_speed();
        }
        _ => {}
    }
}

/// F14. The view of kind 8 (`func_80800A18_ncpoducam`).
#[doc(alias = "func_80800A18_ncpoducam")]
pub fn timed_spline_view<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    world.lookup_timed_spline(camera);
    let spline = timed_spline_mut(world, camera);
    spline.sample();
    let position = spline.vector_sample(0);
    let rotation = spline.vector_sample(1);
    let field_of_view = spline.scalar(0);
    let zoom = spline.scalar(1);
    let cam = world.node_camera(camera);
    cam.position = position;
    cam.rotation = rotation;
    cam.field_of_view = field_of_view;
    cam.zoom = zoom;
}

/// F15. The view by kind, then the pod's pose and lens (`func_80800A94_ncpoducam`).
#[doc(alias = "func_80800A94_ncpoducam")]
pub fn apply_view<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    let kind = world.node_camera(camera).kind;
    match kind {
        NodeCameraKind::TIMED_SPLINE => timed_spline_view(world, camera),
        NodeCameraKind::POSITION_SPLINE => position_spline_view(world, camera),
        NodeCameraKind::RELATIVE_SPLINE => relative_spline_view(world, camera),
        _ => {}
    }
    let cam = world.node_camera(camera);
    let (position, rotation) = (cam.position, cam.rotation);
    let (field_of_view, zoom) = (cam.field_of_view, cam.zoom);
    let hands_zoom = field_of_view == DEFAULT_FIELD_OF_VIEW
        && matches!(
            kind,
            NodeCameraKind::POSITION_SPLINE | NodeCameraKind::TIMED_SPLINE
        );
    world.pod_apply_view(
        camera,
        &position,
        &rotation,
        field_of_view,
        hands_zoom.then_some(zoom),
    );
}

/// F16. The end: event 11, then hold (state 2) or release (state 3) (`func_80800B74_ncpoducam`).
#[doc(alias = "func_80800B74_ncpoducam")]
pub fn check_end<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    let ended = match world.node_camera(camera).kind {
        NodeCameraKind::TIMED_SPLINE => {
            world.lookup_timed_spline(camera);
            timed_spline_mut(world, camera).is_finished()
        }
        NodeCameraKind::POSITION_SPLINE | NodeCameraKind::RELATIVE_SPLINE => {
            world.lookup_spline(camera);
            spline_mut(world, camera).is_finished()
        }
        _ => false,
    };
    let mut result = CameraStep::RUNNING;
    if !ended {
        return result;
    }
    let cam = world.node_camera(camera);
    let node = cam.node;
    let hold = cam.flags.any(PodFlags::HOLD_AT_END);
    if hold {
        set_state(world, camera, NodeCameraState::Holding);
    }
    result = world.pod_event(camera, EVENT_END, node);
    if result == CameraStep::POD_LEFT {
        return result;
    }
    world.node_camera(camera).last_answer = result;
    if !hold {
        set_state(world, camera, NodeCameraState::Released);
    }
    result
}

/// The nodes of a chain, in order: the callback runs for each node after it is selected, then the node's successor is read.
///
/// # Panics
///
/// "node camera: node {n} has no successor" for a node whose successor the database does not answer (the original walks the
/// same node for ever).
fn walk_chain<W: NodeCameraWorld>(world: &mut W, first: i16, mut visit: impl FnMut(&mut W, usize)) {
    let mut node = first;
    let mut index = 0;
    while node != -1 {
        world.select_node(i32::from(node));
        visit(world, index);
        node = world
            .next_node()
            .unwrap_or_else(|| panic!("node camera: node {node} has no successor"));
        index += 1;
    }
}

/// F17. The number of nodes in the chain (`func_80800CB8_ncpoducam`; its second parameter is unused \[D\]).
///
/// # Panics
///
/// As `walk_chain`.
#[doc(alias = "func_80800CB8_ncpoducam")]
pub fn chain_length<W: NodeCameraWorld>(world: &mut W, node: i16) -> i32 {
    let mut count = 0;
    walk_chain(world, node, |_, _| count += 1);
    count
}

/// Unwraps the angles of a rotation channel so that no keyframe lies more than 180 degrees from its predecessor.
fn unwrap_channel(count: i32, channel: &mut [Vec3]) {
    let mut flat: Vec<f32> = channel.iter().flat_map(|v| [v.x, v.y, v.z]).collect();
    unwrap_keyframe_angles(count, &mut flat);
    for (point, chunk) in channel.iter_mut().zip(flat.chunks_exact(3)) {
        *point = Vec3::new(chunk[0], chunk[1], chunk[2]);
    }
}

/// Stores a getter's answer, or leaves the stored value where the database has none.
fn store<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

/// F18a. The timed spline of kind 8 from the chain (`func_80800D28_ncpoducam`): two vector channels (position, rotation), two
/// scalar channels (field of view, zoom), the key times from the nodes' numbers and the key flags from the nodes' flags.
///
/// # Panics
///
/// As `walk_chain`.
#[doc(alias = "func_80800D28_ncpoducam")]
pub fn build_timed_spline<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    let first = world.node_camera(camera).node;
    let count = chain_length(world, first);
    world.adopt_timed_spline(camera, TimedSpline::new(count, 2, 2));
    world.lookup_timed_spline(camera);
    world.clear_progress_flag(BRANCH_FLAG);
    timed_spline_mut(world, camera).set_unwraps_channel(1, true);
    let mut number = 0;
    let (mut ends, mut starts, mut branch) = (false, false, false);
    walk_chain(world, first, |world, i| {
        let position = world.node_position();
        let rotation = world.node_rotation();
        let field_of_view = world.node_field_of_view();
        store(&mut number, world.node_number());
        let zoom = world.node_zoom();
        store(&mut ends, world.node_has_flags(NODE_FLAG_ENDS_SECTION));
        store(&mut starts, world.node_has_flags(NODE_FLAG_STARTS_SECTION));
        store(&mut branch, world.node_has_flags(NODE_FLAG_BRANCH));
        let spline = timed_spline_mut(world, camera);
        if let Some(position) = position {
            spline.vector_channel_mut(0)[i] = position;
        }
        if let Some(rotation) = rotation {
            spline.vector_channel_mut(1)[i] = rotation;
        }
        spline.key_speeds_mut()[i] = -1;
        if let Some(field_of_view) = field_of_view {
            spline.scalar_channel_mut(0)[i] = field_of_view;
        }
        spline.key_times_mut()[i] = number as i16;
        if let Some(zoom) = zoom {
            spline.scalar_channel_mut(1)[i] = zoom;
        }
        spline.set_key_flags(i as i32, KeyFlags::ENDS_SECTION, ends);
        spline.set_key_flags(i as i32, KeyFlags::STARTS_SECTION, starts);
        spline.set_key_flags(i as i32, KeyFlags::BRANCH, branch);
    });
}

/// F18b. The spline of kind 6 from the chain (`func_80800F64_ncpoducam`), in two passes: the nodes, then the roll.
///
/// # Panics
///
/// As `walk_chain`.
#[doc(alias = "func_80800F64_ncpoducam")]
pub fn build_relative_spline<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    let first = world.node_camera(camera).node;
    let count = chain_length(world, first);
    world.adopt_spline(camera, SplineFollower::new(count, 3, 4, 2, 2));
    world.lookup_spline(camera);
    let mut cut = false;
    walk_chain(world, first, |world, i| {
        let position = world.node_position();
        let rotation = world.node_rotation();
        let speed = world.node_speed();
        let field_of_view = world.node_field_of_view();
        let distance = world.node_distance();
        store(&mut cut, world.node_has_flags(NODE_FLAG_CUT));
        let spline = spline_mut(world, camera);
        if let Some(position) = position {
            spline.vector_channel_mut(0)[i] = position;
        }
        if let Some(rotation) = rotation {
            spline.vector_channel_mut(1)[i] = rotation;
        }
        if let Some(speed) = speed {
            spline.scalar_channel_mut(2)[i] = speed;
        }
        if let Some(field_of_view) = field_of_view {
            spline.scalar_channel_mut(0)[i] = field_of_view;
        }
        spline.scalar_channel_mut(1)[i] = 1.0;
        if let Some(distance) = distance {
            spline.scalar_channel_mut(3)[i] = distance;
        }
        spline.set_cut_key(i as i32, cut);
    });
    let spline = spline_mut(world, camera);
    unwrap_channel(count, spline.vector_channel_mut(1));
    for i in 0..usize::try_from(count).unwrap_or(0) {
        let previous = spline.scalar_channel(3)[i];
        let rotation = spline.vector_channel(1)[i];
        spline.scalar_channel_mut(3)[i] = rotation.z;
        let mut point = rotation;
        vec3::rotate_x_then_y(&mut point, rotation.x, rotation.y, 0.0, 0.0, -previous);
        let origin = spline.vector_channel(0)[i];
        vec3::add_assign(&mut point, &origin);
        spline.vector_channel_mut(2)[i] = point;
    }
}

/// F18c. The spline of kind 5 from the chain (`func_80801274_ncpoducam`).
///
/// # Panics
///
/// As `walk_chain`.
#[doc(alias = "func_80801274_ncpoducam")]
pub fn build_position_spline<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) {
    let first = world.node_camera(camera).node;
    let count = chain_length(world, first);
    world.adopt_spline(camera, SplineFollower::new(count, 2, 3, 0, 2));
    world.lookup_spline(camera);
    let mut cut = false;
    walk_chain(world, first, |world, i| {
        let position = world.node_position();
        let rotation = world.node_rotation();
        let speed = world.node_speed();
        let field_of_view = world.node_field_of_view();
        let zoom = world.node_zoom();
        store(&mut cut, world.node_has_flags(NODE_FLAG_CUT));
        let spline = spline_mut(world, camera);
        if let Some(position) = position {
            spline.vector_channel_mut(0)[i] = position;
        }
        if let Some(rotation) = rotation {
            spline.vector_channel_mut(1)[i] = rotation;
        }
        if let Some(speed) = speed {
            spline.scalar_channel_mut(2)[i] = speed;
        }
        if let Some(field_of_view) = field_of_view {
            spline.scalar_channel_mut(0)[i] = field_of_view;
        }
        if let Some(zoom) = zoom {
            spline.scalar_channel_mut(1)[i] = zoom;
        }
        spline.set_cut_key(i as i32, cut);
    });
    unwrap_channel(count, spline_mut(world, camera).vector_channel_mut(1));
}

/// F19. Sets the state: `Running` frees the splines, resets the view and builds the spline of the first node's kind;
/// `Released` ends the pod's sub-camera (`func_8080145C_ncpoducam`).
///
/// # Panics
///
/// As `walk_chain` for `Running`.
#[doc(alias = "func_8080145C_ncpoducam")]
pub fn set_state<W: NodeCameraWorld>(world: &mut W, camera: CameraRef, state: NodeCameraState) {
    world.node_camera(camera).state = state;
    match state {
        NodeCameraState::Running => {
            free_splines(world, camera);
            let cam = world.node_camera(camera);
            cam.reset_view();
            let node = cam.node;
            let kind = NodeCameraKind(world.node_kind(i32::from(node)));
            world.node_camera(camera).kind = kind;
            match kind {
                NodeCameraKind::TIMED_SPLINE => build_timed_spline(world, camera),
                NodeCameraKind::POSITION_SPLINE => build_position_spline(world, camera),
                NodeCameraKind::RELATIVE_SPLINE => build_relative_spline(world, camera),
                _ => {}
            }
        }
        NodeCameraState::Released => world.end_pod_camera(camera),
        NodeCameraState::Idle | NodeCameraState::Holding => {}
    }
}

/// F5. The frame (`ncpoducam_entrypoint_7`).
///
/// # Panics
///
/// As the functions it runs.
#[doc(alias = "ncpoducam_entrypoint_7")]
pub fn update_node_camera<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    world.lookup_camera_block(camera);
    let mut result = CameraStep::RUNNING;
    match world.node_camera(camera).state {
        NodeCameraState::Idle | NodeCameraState::Released => {}
        NodeCameraState::Running => {
            step_spline(world, camera);
            result = report_progress(world, camera);
            if result == CameraStep::POD_LEFT {
                return result;
            }
            let advance_first = world.node_camera(camera).flags.any(PodFlags::ADVANCE_FIRST);
            if advance_first {
                if world.node_camera(camera).first_frame_done != 0 {
                    advance_time(world, camera);
                } else {
                    world.node_camera(camera).first_frame_done = 1;
                }
            }
            apply_view(world, camera);
            if !advance_first {
                advance_time(world, camera);
            }
            result = check_end(world, camera);
        }
        NodeCameraState::Holding => {
            result = report_progress(world, camera);
            if result == CameraStep::POD_LEFT {
                return result;
            }
            apply_view(world, camera);
        }
    }
    result
}

/// F23. Whether the timed spline's time crosses `time` this frame (`ncpoducam_entrypoint_8`); false for the position
/// splines.
///
/// # Panics
///
/// V6: "node camera: the crossing test has no frame time" for kind 8 (the original hands the test the frame time in a
/// register no caller defines).
#[doc(alias = "ncpoducam_entrypoint_8")]
pub fn crosses_this_frame<W: NodeCameraWorld>(
    world: &mut W,
    camera: CameraRef,
    _time: f32,
) -> bool {
    assert!(
        world.node_camera(camera).kind != NodeCameraKind::TIMED_SPLINE,
        "node camera: the crossing test has no frame time"
    );
    false
}

/// F20. Whether the spline has passed the mark (`ncpoducam_entrypoint_9`): the time's crossing for kind 8, the progress's
/// for kinds 5 and 6, else false.
#[doc(alias = "ncpoducam_entrypoint_9")]
pub fn passed<W: NodeCameraWorld>(world: &mut W, camera: CameraRef, mark: f32) -> bool {
    match world.node_camera(camera).kind {
        NodeCameraKind::TIMED_SPLINE => {
            world.lookup_timed_spline(camera);
            timed_spline_mut(world, camera).crossed(mark)
        }
        NodeCameraKind::POSITION_SPLINE | NodeCameraKind::RELATIVE_SPLINE => {
            world.lookup_spline(camera);
            spline_mut(world, camera).passed(mark)
        }
        _ => false,
    }
}

/// F21. The spline's progress or time (`ncpoducam_entrypoint_10`), 0 for another kind.
#[doc(alias = "ncpoducam_entrypoint_10")]
pub fn progress<W: NodeCameraWorld>(world: &mut W, camera: CameraRef) -> f32 {
    match world.node_camera(camera).kind {
        NodeCameraKind::TIMED_SPLINE => {
            world.lookup_timed_spline(camera);
            timed_spline_mut(world, camera).time()
        }
        NodeCameraKind::POSITION_SPLINE | NodeCameraKind::RELATIVE_SPLINE => {
            world.lookup_spline(camera);
            spline_mut(world, camera).progress()
        }
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;
    use crate::actors::player::{AbilityId, PlayerSlot};
    use crate::subsystems::progress::GameFlag;
    use crate::world::manager::LevelId;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
    use std::collections::BTreeMap;

    /// Installs a sine table that the tests compute (the original's is read from the ROM at start-up).
    fn install_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| {
                        (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin()
                    })
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    /// A node of the scripted database.
    struct TestNode {
        kind: u8,
        position: Vec3,
        rotation: Vec3,
        speed: f32,
        number: i32,
        next: i16,
    }

    /// The world of the tests: one camera, a scripted camera database and the pod's calls counted.
    struct Scene {
        cam: NodeCamera,
        nodes: BTreeMap<i32, TestNode>,
        selected: i32,
        events: Vec<i32>,
        ended: u32,
        views: u32,
        flag_clears: u32,
        /// The node whose successor the database does not answer.
        broken: Option<i32>,
        /// The answer of the flag getter per node (a node not listed answers "no flag").
        flag_answers: BTreeMap<i32, Option<bool>>,
        framework: Framework,
    }

    impl ActorWorld for Scene {
        fn kind_of(&mut self, _: crate::actors::framework::kind::ActorId) -> Option<KindRef> {
            unreachable!("the node camera never reaches a kind")
        }
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the node camera never reaches a kind")
        }
    }

    impl PodPlayerWorld for Scene {
        fn set_control_lock(&mut self, _: PlayerSlot, _: i32) {
            unreachable!("the node camera never locks the player")
        }
        fn main_player_position(&mut self) -> Vec3 {
            unreachable!("the tests never look at the player")
        }
        fn main_player_aim_offset(&mut self) -> Vec3 {
            unreachable!("the tests never look at the player")
        }
        fn marker_model_centre(&mut self, _: MarkerId) -> Vec3 {
            unreachable!("the tests never look at a marker")
        }
    }

    impl Scene {
        /// A chain of three nodes of one kind, 100 units apart, numbered 0, 100 and 200.
        fn new(kind: u8) -> Scene {
            install_sine_table();
            let nodes = (0..3)
                .map(|i| {
                    (
                        10 + i,
                        TestNode {
                            kind,
                            position: Vec3::new(100.0 * i as f32, 0.0, 0.0),
                            rotation: Vec3::new(0.0, 10.0 * i as f32, 0.0),
                            speed: 60.0,
                            number: 100 * i,
                            next: if i == 2 { -1 } else { 11 + i as i16 },
                        },
                    )
                })
                .collect();
            let mut scene = Scene {
                cam: NodeCamera::placeholder(),
                nodes,
                selected: 0,
                events: Vec::new(),
                ended: 0,
                views: 0,
                flag_clears: 0,
                broken: None,
                flag_answers: BTreeMap::new(),
                framework: Framework::default(),
            };
            // The marker the tests track carries the running number the world hands out.
            scene
                .framework
                .markers
                .get_mut(MarkerId(3))
                .stamp
                .set_number(7);
            scene.cam = create_node_camera(&mut scene);
            scene
        }

        fn node(&self) -> &TestNode {
            &self.nodes[&self.selected]
        }
    }

    impl NodeCamera {
        fn placeholder() -> NodeCamera {
            NodeCamera {
                spline: None,
                timed_spline: None,
                position: Vec3::ZERO,
                rotation: Vec3::ZERO,
                look_at: LookAt {
                    target: TrackedMarker::none(),
                    point: Vec3::ZERO,
                    smoothing_started: 0,
                },
                anchor_position: Vec3::ZERO,
                anchor_rotation: Vec3::ZERO,
                flags: SubCameraFlags(0),
                last_answer: CameraStep(0),
                field_of_view: 0.0,
                zoom: 0.0,
                node: -1,
                state: NodeCameraState::Idle,
                kind: NodeCameraKind::UNSET,
                unknown_62: 0,
                first_frame_done: 0,
                intro_sync: 0,
            }
        }
    }

    impl ProgressWorld for Scene {
        fn progress_flag(&mut self, _: GameFlag) -> bool {
            unreachable!("the node camera does not call ProgressWorld::progress_flag")
        }
        fn set_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the node camera does not call ProgressWorld::set_progress_flag")
        }
        fn clear_progress_flag(&mut self, _: GameFlag) {
            self.flag_clears += 1;
        }
        fn replace_progress_flag(&mut self, _: GameFlag, _: bool) -> bool {
            false
        }
        fn update_play_time(&mut self) {
            unreachable!("the node camera does not call ProgressWorld::update_play_time")
        }
        fn store_progress_flag(&mut self, _: GameFlag, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::store_progress_flag")
        }
        fn progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!("the node camera does not call ProgressWorld::progress_counter")
        }
        fn set_progress_counter(&mut self, _: GameFlag, _: i32, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::set_progress_counter")
        }
        fn increment_progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!("the node camera does not call ProgressWorld::increment_progress_counter")
        }
        fn count_progress_flags(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!("the node camera does not call ProgressWorld::count_progress_flags")
        }
        fn ability_learned(&mut self, _: AbilityId) -> bool {
            unreachable!("the node camera does not call ProgressWorld::ability_learned")
        }
        fn ability_used(&mut self, _: AbilityId) -> bool {
            unreachable!("the node camera does not call ProgressWorld::ability_used")
        }
        fn use_ability(&mut self, _: AbilityId) {
            unreachable!("the node camera does not call ProgressWorld::use_ability")
        }
        fn learn_ability_announced(&mut self, _: AbilityId, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::learn_ability_announced")
        }
        fn set_ability_learned(&mut self, _: AbilityId, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::set_ability_learned")
        }
        fn set_ability_used(&mut self, _: AbilityId, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::set_ability_used")
        }
        fn save_settings_if_changed(&mut self) -> i32 {
            unreachable!("the node camera does not call ProgressWorld::save_settings_if_changed")
        }
        fn widescreen_enabled(&mut self) -> bool {
            unreachable!("the node camera does not call ProgressWorld::widescreen_enabled")
        }
        fn abilities_hook(&mut self) {
            unreachable!("the node camera does not call ProgressWorld::abilities_hook")
        }
        fn progress_word(&mut self) -> i32 {
            unreachable!("the node camera does not call ProgressWorld::progress_word")
        }
        fn set_progress_word(&mut self, _: i32) {
            unreachable!("the node camera does not call ProgressWorld::set_progress_word")
        }
        fn saved_flag(&mut self, _: &[u8], _: GameFlag) -> Option<bool> {
            unreachable!("the node camera does not call ProgressWorld::saved_flag")
        }
        fn saved_total_time(&mut self, _: &[u8]) -> Option<i32> {
            unreachable!("the node camera does not call ProgressWorld::saved_total_time")
        }
        fn saved_level_time(&mut self, _: &[u8], _: LevelId) -> Option<i32> {
            unreachable!("the node camera does not call ProgressWorld::saved_level_time")
        }
    }

    impl NodeCameraWorld for Scene {
        fn node_camera(&mut self, _: CameraRef) -> &mut NodeCamera {
            &mut self.cam
        }
        fn lookup_camera_block(&mut self, _: CameraRef) {}
        fn lookup_spline(&mut self, _: CameraRef) {}
        fn lookup_timed_spline(&mut self, _: CameraRef) {}
        fn free_spline(&mut self, _: CameraRef, _: Box<SplineFollower>) {}
        fn free_timed_spline(&mut self, _: CameraRef, _: Box<TimedSpline>) {}
        fn adopt_spline(&mut self, _: CameraRef, spline: SplineFollower) {
            self.cam.spline = Some(Box::new(spline));
        }
        fn adopt_timed_spline(&mut self, _: CameraRef, spline: TimedSpline) {
            self.cam.timed_spline = Some(Box::new(spline));
        }
        fn pod_event(&mut self, _: CameraRef, event: i32, _: i16) -> CameraStep {
            self.events.push(event);
            CameraStep::ANSWERED
        }
        fn pod_apply_view(&mut self, _: CameraRef, _: &Vec3, _: &Vec3, _: f32, _: Option<f32>) {
            self.views += 1;
        }
        fn end_pod_camera(&mut self, _: CameraRef) {
            self.ended += 1;
        }
        fn default_mode_flag(&mut self) -> u8 {
            0
        }
        fn intro_sync_frame_time(&mut self) -> f32 {
            1.0 / 30.0
        }
        fn frame_delta(&mut self) -> f32 {
            1.0 / 30.0
        }
        fn marker_number(&mut self, _: MarkerId) -> i32 {
            7
        }
        fn tracked_actor_pose(&mut self, _: &TrackedMarker) -> Option<ActorPose> {
            Some(ActorPose::default())
        }
        fn placed_actor_pose(&mut self, _: i32) -> Option<ActorPose> {
            Some(ActorPose::default())
        }
        fn select_node(&mut self, node: i32) {
            self.selected = node;
        }
        fn node_kind(&mut self, node: i32) -> u8 {
            self.nodes[&node].kind
        }
        fn node_position(&mut self) -> Option<Vec3> {
            Some(self.node().position)
        }
        fn node_rotation(&mut self) -> Option<Vec3> {
            Some(self.node().rotation)
        }
        fn node_speed(&mut self) -> Option<f32> {
            Some(self.node().speed)
        }
        fn node_field_of_view(&mut self) -> Option<f32> {
            Some(40.0)
        }
        fn node_zoom(&mut self) -> Option<f32> {
            Some(1.0)
        }
        fn next_node(&mut self) -> Option<i16> {
            if self.broken == Some(self.selected) {
                return None;
            }
            Some(self.node().next)
        }
        fn node_distance(&mut self) -> Option<f32> {
            Some(0.0)
        }
        fn node_number(&mut self) -> Option<i32> {
            Some(self.node().number)
        }
        fn node_has_flags(&mut self, _: NodeFlags) -> Option<bool> {
            self.flag_answers
                .get(&self.selected)
                .copied()
                .unwrap_or(Some(false))
        }
    }

    const CAMERA: CameraRef = CameraRef(0);

    /// Runs the camera from its first node to the end of its chain and returns the number of frames.
    fn run_to_the_end(scene: &mut Scene) -> u32 {
        start_at_node(scene, CAMERA, 10);
        for frame in 1..5000 {
            update_node_camera(scene, CAMERA);
            if matches!(
                scene.cam.state,
                NodeCameraState::Holding | NodeCameraState::Released
            ) {
                return frame;
            }
        }
        panic!("the camera never reached the end of its chain");
    }

    #[test]
    fn every_kind_runs_to_the_end_and_releases() {
        for kind in [5, 6, 8] {
            let mut scene = Scene::new(kind);
            run_to_the_end(&mut scene);
            assert_eq!(scene.cam.state, NodeCameraState::Released, "kind {kind}");
            assert_eq!(scene.ended, 1, "kind {kind}");
            assert!(scene.events.contains(&EVENT_END), "kind {kind}");
        }
    }

    #[test]
    fn every_kind_holds_at_the_end_with_the_flag() {
        for kind in [5, 6, 8] {
            let mut scene = Scene::new(kind);
            scene
                .cam
                .set_flags(SubCameraFlags::from_pod(PodFlags::HOLD_AT_END));
            run_to_the_end(&mut scene);
            assert_eq!(scene.cam.state, NodeCameraState::Holding, "kind {kind}");
            assert_eq!(scene.ended, 0, "kind {kind}");
            let views = scene.views;
            update_node_camera(&mut scene, CAMERA);
            assert_eq!(scene.views, views + 1, "a held camera still shows its view");
        }
    }

    #[test]
    fn the_first_frame_of_advance_first_is_skipped_once() {
        let mut scene = Scene::new(8);
        scene
            .cam
            .set_flags(SubCameraFlags::from_pod(PodFlags::ADVANCE_FIRST));
        start_at_node(&mut scene, CAMERA, 10);
        update_node_camera(&mut scene, CAMERA);
        assert_eq!(progress(&mut scene, CAMERA), 0.0);
        update_node_camera(&mut scene, CAMERA);
        assert!(progress(&mut scene, CAMERA) > 0.0);
    }

    #[test]
    fn a_chain_is_counted_and_a_start_builds_the_spline_of_the_kind() {
        let mut scene = Scene::new(6);
        assert_eq!(chain_length(&mut scene, 10), 3);
        assert_eq!(chain_length(&mut scene, 12), 1);
        assert_eq!(chain_length(&mut scene, -1), 0);
        start_at_node(&mut scene, CAMERA, 10);
        assert_eq!(scene.cam.kind, NodeCameraKind::RELATIVE_SPLINE);
        assert_eq!(scene.cam.spline.as_ref().map(|s| s.count), Some(3));
        assert!(scene.cam.timed_spline.is_none());
        let mut scene = Scene::new(8);
        start_at_node(&mut scene, CAMERA, 10);
        assert_eq!(scene.cam.timed_spline.as_ref().map(|s| s.count), Some(3));
        assert_eq!(scene.flag_clears, 1);
        assert!(scene.cam.spline.is_none());
    }

    #[test]
    fn a_flag_getter_without_an_answer_keeps_the_previous_nodes_flag_in_a_timed_spline() {
        let mut scene = Scene::new(8);
        scene.flag_answers.insert(10, Some(true));
        scene.flag_answers.insert(11, None);
        scene.flag_answers.insert(12, Some(false));
        start_at_node(&mut scene, CAMERA, 10);
        let keys = &scene.cam.timed_spline.as_ref().unwrap().key_flags;
        let all = KeyFlags::ENDS_SECTION.0 | KeyFlags::STARTS_SECTION.0 | KeyFlags::BRANCH.0;
        assert_eq!(keys[0].0, all);
        assert_eq!(keys[1].0, all);
        assert_eq!(keys[2].0, 0);
    }

    #[test]
    fn a_flag_getter_without_an_answer_keeps_the_previous_nodes_cut_bit() {
        for kind in [5, 6] {
            let mut scene = Scene::new(kind);
            scene.flag_answers.insert(10, Some(true));
            scene.flag_answers.insert(11, None);
            scene.flag_answers.insert(12, Some(false));
            start_at_node(&mut scene, CAMERA, 10);
            let spline = scene.cam.spline.as_ref().unwrap();
            assert!(spline.is_cut_key(0), "kind {kind}");
            assert!(spline.is_cut_key(1), "kind {kind}");
            assert!(!spline.is_cut_key(2), "kind {kind}");
        }
    }

    #[test]
    #[should_panic(expected = "node camera: the crossing test has no frame time")]
    fn the_crossing_test_of_a_timed_spline_has_no_frame_time() {
        let mut scene = Scene::new(8);
        start_at_node(&mut scene, CAMERA, 10);
        crosses_this_frame(&mut scene, CAMERA, 1.0);
    }

    #[test]
    fn the_crossing_test_of_a_position_spline_is_false() {
        let mut scene = Scene::new(5);
        start_at_node(&mut scene, CAMERA, 10);
        assert!(!crosses_this_frame(&mut scene, CAMERA, 1.0));
    }

    #[test]
    #[should_panic(expected = "node camera: tracked number never written")]
    fn a_relative_camera_needs_its_target_first() {
        let mut scene = Scene::new(6);
        scene
            .cam
            .set_flags(SubCameraFlags::from_pod(PodFlags::RELATIVE_TO_TARGET));
        start_at_node(&mut scene, CAMERA, 10);
        update_node_camera(&mut scene, CAMERA);
    }

    #[test]
    fn a_tracked_target_gets_its_running_number() {
        let mut scene = Scene::new(6);
        track_target(&mut scene, CAMERA, MarkerId(3));
        assert_eq!(scene.cam.look_at.target.marker, Some(MarkerId(3)));
        assert_eq!(scene.cam.look_at.target.number, Some(7));
        scene
            .cam
            .set_flags(SubCameraFlags::from_pod(PodFlags::RELATIVE_TO_TARGET));
        start_at_node(&mut scene, CAMERA, 10);
        update_node_camera(&mut scene, CAMERA);
    }

    #[test]
    fn passed_and_progress_follow_the_kind() {
        let mut scene = Scene::new(5);
        assert!(!passed(&mut scene, CAMERA, 0.5));
        assert_eq!(progress(&mut scene, CAMERA), 0.0);
        start_at_node(&mut scene, CAMERA, 10);
        update_node_camera(&mut scene, CAMERA);
        assert!(progress(&mut scene, CAMERA) > 0.0);
    }

    #[test]
    #[should_panic(expected = "node camera: node 11 has no successor")]
    fn a_node_without_a_successor_panics() {
        let mut scene = Scene::new(5);
        scene.broken = Some(11);
        chain_length(&mut scene, 10);
    }
}
