//! `subsystems::camera::pod` (TU `ca/pod.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l1/pod_node_cam.md` fills it.

pub mod dialog;
pub mod fixed;
pub mod node_cam;

/// The pod's flags: the last argument of the pod's entry points (L1 `pod.md`; the owner names the bits).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PodFlags(pub u32);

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
