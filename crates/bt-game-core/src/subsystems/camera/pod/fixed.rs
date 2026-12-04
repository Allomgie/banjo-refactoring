//! `subsystems::camera::pod::fixed` (TU `nc/pod/fixpos.c`): the pod's fixed camera, placed at a camera-database node and
//! looking at the look-at point when the pod's flags ask for one.
//!
//! # Provenance
//!
//! The camera's block (0x44 bytes) is [`PodFixedCamera`]; the handle table's free (`ncpodfixpos_entrypoint_1`) and
//! dereference (`_2`) are dropped (D-20), the dereference's heap call stays visible as [`FixedCameraWorld::lookup_fixed_block`].
//! The look-at's `is_still_there` (`func_80800000_ncpodfixpos`) and `update_look_at` (`func_808001A8_ncpodfixpos`) are merged into
//! the pod's unit ([`super::is_still_there`], [`super::update_look_at`]). [`LookAt`] and [`SubCameraFlags`] were declared
//! by the pod's unit (L1 `pod.md`) and are pulled forward into `pod.rs` by this unit.
//!
//! # Equivalence decisions
//!
//! - The state is a closed set (0 and 1), written only with the literals of the original.
//! - `ncpodfixpos_entrypoint_3` and `func_80800118_ncpodfixpos` take a second parameter they never read \[D\].
//! - A node without a position or a rotation (the getters answer `None`) leaves the camera's vector as it is (the original
//!   writes nothing).

use super::{CameraStep, LookAt, PodPlayerWorld, SubCameraFlags, TrackedMarker, update_look_at};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::camera::CameraRef;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The field of view the fixed camera has from its creation on (and the one at which the zoom is handed on).
const DEFAULT_FIELD_OF_VIEW: f32 = 40.0;

/// T1. The fixed camera's state (+0x3C) \[O5: closed set, literals 0 and 1\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PodFixedState {
    /// Not placed.
    Idle = 0,
    /// Placed at its node.
    AtNode = 1,
}

/// S1. The fixed camera (0x44 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct PodFixedCamera {
    /// +0x00, +0x0C.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x18, +0x1C, +0x20, +0x42.
    pub look_at: LookAt,
    /// +0x2C.
    pub flags: SubCameraFlags,
    /// +0x30, +0x34: 40 and 1 from the creation on (no setter).
    pub field_of_view: f32,
    pub zoom: f32,
    /// +0x38 (-1 before the start).
    pub node: i16,
    /// +0x3C.
    pub state: PodFixedState,
    /// +0x40, +0x41: set to 0 at the creation, never read (kept).
    pub unknown_40: [u8; 2],
}

/// The calls the fixed camera makes outside its unit: the pod, the camera database, the look-at of the pod's unit and the
/// heap's handle table. One method per original callee.
pub trait FixedCameraWorld: ActorWorld + PodPlayerWorld {
    /// The camera's fixed camera (`ncpodfixpos_entrypoint_2`'s block, without its heap call).
    ///
    /// # Panics
    ///
    /// If the camera has no pod or its pod is not of the fixed kind.
    fn fixed_camera(&mut self, camera: CameraRef) -> &mut PodFixedCamera;
    /// The heap's dereference of the camera's own handle (`func_8001B798`, the head of `ncpodfixpos_entrypoint_6`).
    fn lookup_fixed_block(&mut self, camera: CameraRef);
    /// The running number of a marker's actor (`(u16 at +18) >> 1`).
    fn marker_number(&mut self, marker: MarkerId) -> i32;
    /// Asks the camera for its pod (`func_80110024`): the original does so before the look-at, and hands the result to the
    /// look-at and to the pod's view calls.
    fn find_pod(&mut self, camera: CameraRef);
    /// Hands the pod the view (`_ncpod_entrypoint_8`, `_9` and, with a zoom, `_11`).
    fn pod_apply_view(
        &mut self,
        camera: CameraRef,
        position: &Vec3,
        rotation: &Vec3,
        field_of_view: f32,
        zoom: Option<f32>,
    );
    /// Selects a node of the camera database (`func_800A5800`).
    fn select_node(&mut self, node: i32);
    /// The selected node's position (`_cadbfunc_entrypoint_0`).
    fn node_position(&mut self) -> Option<Vec3>;
    /// The selected node's rotation (`_cadbfunc_entrypoint_2`).
    fn node_rotation(&mut self) -> Option<Vec3>;
}

impl PodFixedCamera {
    /// X1. A fixed camera (`ncpodfixpos_entrypoint_0`; the block's allocation is the world's, the handle's free `_1` and
    /// dereference `_2` are dropped: D-20).
    #[must_use]
    #[doc(alias = "ncpodfixpos_entrypoint_0")]
    pub fn new() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            look_at: LookAt {
                target: TrackedMarker::none(),
                point: Vec3::ZERO,
                smoothing_started: 0,
            },
            flags: SubCameraFlags(0),
            field_of_view: DEFAULT_FIELD_OF_VIEW,
            zoom: 1.0,
            node: -1,
            state: PodFixedState::Idle,
            unknown_40: [0, 0],
        }
    }

    /// X5. Stores the flags (`ncpodfixpos_entrypoint_5`; the original stores the pod's word as `s16`).
    #[doc(alias = "ncpodfixpos_entrypoint_5")]
    pub fn set_flags(&mut self, flags: SubCameraFlags) {
        self.flags = flags;
    }
}

impl Default for PodFixedCamera {
    fn default() -> Self {
        Self::new()
    }
}

/// X2. Sets the state; `AtNode` takes the node's position and rotation and ends the look-at's smoothing
/// (`func_80800118_ncpodfixpos`; its second parameter is unused \[D\]).
#[doc(alias = "func_80800118_ncpodfixpos")]
pub fn set_fixed_state<W: FixedCameraWorld>(
    world: &mut W,
    camera: CameraRef,
    state: PodFixedState,
) {
    world.fixed_camera(camera).state = state;
    if state == PodFixedState::AtNode {
        let node = world.fixed_camera(camera).node;
        world.select_node(i32::from(node));
        let position = world.node_position();
        let rotation = world.node_rotation();
        let cam = world.fixed_camera(camera);
        if let Some(position) = position {
            cam.position = position;
        }
        if let Some(rotation) = rotation {
            cam.rotation = rotation;
        }
        cam.look_at.smoothing_started = 0;
    }
}

/// X3. Places the camera at a node (`ncpodfixpos_entrypoint_3`; its second parameter, the camera, is unused \[D\]).
#[doc(alias = "ncpodfixpos_entrypoint_3")]
pub fn start_fixed_at_node<W: FixedCameraWorld>(world: &mut W, camera: CameraRef, node: i16) {
    world.fixed_camera(camera).node = node;
    set_fixed_state(world, camera, PodFixedState::AtNode);
}

/// X4. The target and its running number (`ncpodfixpos_entrypoint_4`).
#[doc(alias = "ncpodfixpos_entrypoint_4")]
pub fn track_fixed_target<W: FixedCameraWorld>(world: &mut W, camera: CameraRef, target: MarkerId) {
    let number = world.marker_number(target);
    world.fixed_camera(camera).look_at.target = TrackedMarker {
        marker: Some(target),
        number: Some(number),
    };
}

/// X6. The frame: where the pod's flags ask for a look-at, the camera turns to the look-at point; then it hands the pod its
/// pose and lens (`ncpodfixpos_entrypoint_6`). Always answers 3.
#[doc(alias = "ncpodfixpos_entrypoint_6")]
pub fn update_fixed_camera<W: FixedCameraWorld>(world: &mut W, camera: CameraRef) -> CameraStep {
    world.lookup_fixed_block(camera);
    if world.fixed_camera(camera).state == PodFixedState::AtNode {
        world.find_pod(camera);
        let cam = world.fixed_camera(camera);
        let (mut look, flags) = (cam.look_at, cam.flags);
        let looks = update_look_at(world, &mut look, flags);
        world.fixed_camera(camera).look_at = look;
        if looks {
            let cam = world.fixed_camera(camera);
            let (point, position) = (cam.look_at.point, cam.position);
            pitch_and_yaw_between_points(&point, &position, &mut cam.rotation);
            cam.rotation.x = normalize_degrees(-cam.rotation.x);
        }
        let cam = world.fixed_camera(camera);
        let (position, rotation) = (cam.position, cam.rotation);
        let (field_of_view, zoom) = (cam.field_of_view, cam.zoom);
        world.pod_apply_view(
            camera,
            &position,
            &rotation,
            field_of_view,
            (field_of_view == DEFAULT_FIELD_OF_VIEW).then_some(zoom),
        );
    }
    CameraStep::RUNNING
}
