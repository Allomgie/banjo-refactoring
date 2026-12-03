//! `subsystems::camera::pod` (TU `nc/pod.c`, facades of `ca/pod.c`): the scripted camera of the controller's
//! mode 8. Wave 4d's cycle step K-pod declares the pod's record and ports the four field-only entry points
//! the cycle's units call forward: [`Pod::player`] (`ncpod_entrypoint_4`), [`Pod::set_pose`] (`_8`),
//! [`Pod::set_field_of_view`] (`_9`) and [`Pod::set_zoom`] (`_11`); the rest of the pod is a later unit.
//!
//! # Provenance
//!
//! The pod's block (0x4C bytes) is [`Pod`]; its original handle table is dropped (D-20). The sub-camera
//! (handles at +0x00, +0x02, +0x04 and the kind byte at +0x41) is left out until the units that declare
//! the sub-cameras are ported: no function of this step reads it.
//!
//! # Equivalence decisions
//!
//! - `_9` and `_11` store the float; the original declares `_11` as `int` and returns nothing \[D\].
//! - `_8` copies the two vectors with the vector copy and sets the pose flag last (the order of the C).

pub mod dialog;
pub mod fixed;
pub mod node_cam;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::{self, Vec3};

/// The pod's flags: the last argument of the pod's entry points (L1 `pod.md`; the owner names the bits).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PodFlags(pub u32);

impl PodFlags {
    pub const TRACK_TARGET: Self = Self(0x1);
    pub const ADVANCE_FIRST: Self = Self(0x2);
    pub const NO_LETTERBOX: Self = Self(0x4);
    pub const RELATIVE_TO_TARGET: Self = Self(0x8);
    pub const FREEZE_PLAYER: Self = Self(0x10);
    pub const HOLD_AT_END: Self = Self(0x20);
    pub const LOOK_AT_PLAYER: Self = Self(0x40);
    pub const KEEP_LOOK_AT: Self = Self(0x80);
    pub const END_CUTSCENE: Self = Self(0x100);
    pub const RESET_BEHIND_CAMERA: Self = Self(0x200);
    pub const SMOOTH_LOOK_AT: Self = Self(0x400);
    pub const NO_SKIP: Self = Self(0x800);
    pub const LETTERBOX_IN_AT_ONCE: Self = Self(0x2000);
    pub const LETTERBOX_OUT_AT_ONCE: Self = Self(0x4000);
    pub const KEEP_VIEW: Self = Self(0x8000);
    pub const RESET_BEHIND_PLAYER: Self = Self(0x10000);
    pub const PACE_20_FPS: Self = Self(0x20000);
    pub const PACE_15_FPS: Self = Self(0x40000);
    pub const DEFAULT_VIEW_ON_LEAVE: Self = Self(0x80000);

    /// Whether any bit of `mask` is set.
    #[must_use]
    pub fn any(self, mask: Self) -> bool {
        self.0 & mask.0 != 0
    }
}

/// T3. Who entered the pod (+0x3C, `s16`) \[O2: callers pass literals; 0, 1, 6 and 0xB have cases in the event
/// pass, any other is kept and returned\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodOwner(pub i16);

impl PodOwner {
    pub const NONE: Self = Self(0);
    pub const NODE_CAMERA: Self = Self(1);
    pub const DIALOG: Self = Self(6);
    pub const FIXED_CAMERA: Self = Self(0xB);
}

/// T7. A marker with the running number it had when it was stored (pod +0x08 and +0x0C). The number -1
/// never matches; `None` is a number never written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackedMarker {
    pub marker: Option<MarkerId>,
    pub number: Option<i32>,
}

impl TrackedMarker {
    /// No marker, number -1 (the pod's creation).
    #[must_use]
    pub fn none() -> Self {
        Self {
            marker: None,
            number: Some(-1),
        }
    }
}

impl Default for TrackedMarker {
    fn default() -> Self {
        Self::none()
    }
}

/// T6. The results of the sub-cameras' updates and of the pod's events \[O2: an open set of numbers the owners' message hooks
/// also return\]. Moved here from `pod::dialog` (the dialog camera declared it first) because the node and the fixed camera share it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraStep(pub i32);

impl CameraStep {
    /// The receiver did not handle the event.
    pub const NOT_HANDLED: Self = Self(-1);
    /// The pod has no camera.
    pub const NO_CAMERA: Self = Self(2);
    /// The camera runs.
    pub const RUNNING: Self = Self(3);
    /// The pod was left.
    pub const POD_LEFT: Self = Self(4);
    /// The receiver answered.
    pub const ANSWERED: Self = Self(5);
}

/// T2. The flags the node and the fixed camera store (`s16`, the pod's word truncated) \[O2\]; the same bit names as [`PodFlags`]
/// below 0x10000. Pulled forward from the pod unit (L1 `pod.md`, T2) by `pod_node_cam`, which needs it for its records.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubCameraFlags(pub i16);

impl SubCameraFlags {
    /// The `s16` store of the pod's word.
    #[must_use]
    pub fn from_pod(flags: PodFlags) -> Self {
        Self(flags.0 as i16)
    }

    /// Whether any bit of `mask` is set (the test widens the halfword, as the original's `s16` read does).
    #[must_use]
    pub fn any(self, mask: PodFlags) -> bool {
        (i32::from(self.0) as u32) & mask.0 != 0
    }
}

/// T8. The look-at of the node and the fixed camera: the tracked marker, the point and the smoothing byte. Pulled forward from
/// the pod unit (L1 `pod.md`, T8) by `pod_node_cam`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookAt {
    pub target: TrackedMarker,
    pub point: Vec3,
    /// \[O1: 0/1, only tested\].
    pub smoothing_started: u8,
}

/// S1. The pod (0x4C bytes), held by its camera (`Camera::pod`). The sub-camera (+0x00 to +0x05 and +0x41)
/// is not declared yet: it needs the sub-cameras' types (units `pod_dialog` and `pod_node_cam`).
#[derive(Debug, Default)]
pub struct Pod {
    /// +0x08, +0x0C.
    pub target: TrackedMarker,
    /// +0x10.
    pub flags: PodFlags,
    /// +0x14: the frame pacing at the creation.
    pub saved_min_retraces: i32,
    /// +0x18: the position the update applies once `pose_set`.
    pub position: Vec3,
    /// +0x24: the rotation the update applies once `pose_set`.
    pub rotation: Vec3,
    /// +0x30.
    pub field_of_view: f32,
    /// +0x34.
    pub zoom: f32,
    /// +0x38.
    pub player: PlayerSlot,
    /// +0x3C.
    pub owner: PodOwner,
    /// +0x3E \[O1: compared with the callers' `enable` word as a number\].
    pub letterbox: u8,
    /// +0x40, +0x42, +0x43 \[O1: 0/1, only tested\].
    pub pose_set: u8,
    pub player_frozen: u8,
    pub skip_hooked: u8,
    /// +0x44, +0x48: the pane's lens at the creation.
    pub saved_field_of_view: f32,
    pub saved_zoom: f32,
}

impl Pod {
    /// F13. The player the pod was made for (`ncpod_entrypoint_4`).
    #[must_use]
    #[doc(alias = "ncpod_entrypoint_4")]
    pub fn player(&self) -> PlayerSlot {
        self.player
    }

    /// F14. Sets the pose the update applies and marks it set (`ncpod_entrypoint_8`).
    #[doc(alias = "ncpod_entrypoint_8")]
    pub fn set_pose(&mut self, position: &Vec3, rotation: &Vec3) {
        vec3::copy(&mut self.position, position);
        vec3::copy(&mut self.rotation, rotation);
        self.pose_set = 1;
    }

    /// F15. Sets the field of view the update applies (`ncpod_entrypoint_9`).
    #[doc(alias = "ncpod_entrypoint_9")]
    pub fn set_field_of_view(&mut self, field_of_view: f32) {
        self.field_of_view = field_of_view;
    }

    /// F17. Sets the zoom the update applies (`ncpod_entrypoint_11`; the original declares an `int` and returns
    /// nothing \[D\]).
    #[doc(alias = "ncpod_entrypoint_11")]
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom;
    }
}

/// The pod's camera kind (1 dialog, 2 node, 3 fixed; L1 `pod.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PodCameraKind(pub u8);

/// The reply of `message_pod_target` (L1 `pod.md`): none, or the marker variant a conversation passes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PodReply {
    /// No reply asked.
    #[default]
    None,
    /// The conversation's marker (P2-108).
    Marker,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_pod_tracks_no_marker() {
        let pod = Pod::default();
        assert_eq!(pod.target, TrackedMarker::none());
        assert_eq!(pod.target.number, Some(-1));
        assert_eq!(pod.pose_set, 0);
    }

    #[test]
    fn the_pose_is_copied_and_marked_set() {
        let mut pod = Pod::default();
        let position = Vec3::new(1.0, -2.0, 3.5);
        let rotation = Vec3::new(10.0, 20.0, -30.0);
        pod.set_pose(&position, &rotation);
        assert_eq!((pod.position, pod.rotation), (position, rotation));
        assert_eq!(pod.pose_set, 1);
        assert_eq!((pod.field_of_view, pod.zoom), (0.0, 0.0));
    }

    #[test]
    fn the_lens_and_the_player_are_plain_fields() {
        let mut pod = Pod {
            player: PlayerSlot(3),
            ..Pod::default()
        };
        pod.set_field_of_view(40.0);
        pod.set_zoom(f32::from_bits(0x3F80_0001));
        assert_eq!(pod.field_of_view, 40.0);
        assert_eq!(pod.zoom.to_bits(), 0x3F80_0001);
        assert_eq!(pod.player(), PlayerSlot(3));
        assert_eq!(pod.pose_set, 0);
    }

    #[test]
    fn the_flag_bits_are_tested_by_mask() {
        let flags = PodFlags(0x0010_0100);
        assert!(flags.any(PodFlags::END_CUTSCENE));
        assert!(!flags.any(PodFlags::KEEP_VIEW));
    }
}
