//! `subsystems::camera::pod` (TU `nc/pod.c`, facades of `ca/pod.c`, and the two look-at copies of `nc/pod/ucam.c` and
//! `nc/pod/fixpos.c`): the scripted camera of the controller's mode 8. The pod owns one sub-camera (the dialog, the node or
//! the fixed camera, the submodules) and applies its pose and lens to the pane; its functions create and free it, enter and
//! leave the mode, route the sub-camera's events and answer the owners' queries. The `main_*` functions at the end are the
//! facades of the main player's camera (`ca/pod.c`).
//!
//! # Provenance
//!
//! The pod's block (0x4C bytes) is [`Pod`], held by its camera ([`Camera::pod`](super::controller::Camera::pod)); its
//! original handle table (`func_8001B668`, `_8001B798`, `ncpod_entrypoint_2`) is dropped (D-20). The sub-camera (the three
//! handles at +0x00, +0x02, +0x04 and the kind byte at +0x41) is one value, [`PodCamera`]: the kind is the case.
//!
//! # Equivalence decisions
//!
//! - `_9` and `_11` store the float; the original declares `_11` as `int` and returns nothing \[D\].
//! - `_8` copies the two vectors with the vector copy and sets the pose flag last (the order of the C).
//! - Look the pod up again after every call into the world: a sub-camera's event can leave the pod (F7, F29 and the root's
//!   `set_mode(2)` free it through F6), so no `&mut Pod` lives across a world call and the update returns at once on the
//!   answer 4.
//! - The sub-camera is replaced by its kind: F24 frees by the old case and creates by the new one, as the C's two switches.
//! - Results the C leaves to a register (`ncpod_entrypoint_28` to `_30` and `capod_entrypoint_14`, `_16` to `_18`) are the
//!   callee's result; the other `int` functions without a `return` have no reader and return nothing \[D\]. The K&R calls
//!   without arguments (`func_80110024()`, `func_808007D8()`) get the caller's `$a0` and `$a1` (the camera and the flags).
//! - The pod's outside calls are four narrow traits ([`PodRootWorld`], [`PodLensWorld`], [`PodPlayerWorld`],
//!   [`PodSubCameraWorld`]) with one method per original callee; the concrete world forwards each to the function named in
//!   its doc. The event pass hands the reply pointer to the framework's [`ActorWorld::replies_mut`].
//!
//! # Panics
//!
//! - V1 `"pod: the camera has no pod"`: the original reads through the NULL of `func_80110024`.
//! - V2 `"pod: tracked marker is none but its number is set"`: [`is_still_there`] on a number without a marker.
//! - V3 `"pod: the sub-camera is not the one the entry expects"`: the owner-1 event pass and the entries 21 to 31 on another
//!   kind (the original dereferences handle 0).
//! - V4 `"pod: tracked number never written"`: [`is_still_there`] on a number that was never stored (the node camera's
//!   creation leaves it).
//! - V5 `"pod: camera kind outside 0 to 3"`: [`set_pod_camera_kind`] (Q-4dL1-21).

pub mod dialog;
pub mod fixed;
pub mod node_cam;

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::controller::{Camera, ControllerMode};
use crate::subsystems::camera::{CameraRef, CameraState};
use crate::world::manager::MapId;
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

/// T5. The pod's sub-camera: the three handles (+0x00, +0x02, +0x04) and the kind byte (+0x41) as one value \[D-20; the kind
/// is derived\].
#[derive(Debug)]
pub enum PodCamera {
    Dialog(Box<dialog::DialogCamera>),
    Node(Box<node_cam::NodeCamera>),
    Fixed(Box<fixed::PodFixedCamera>),
}

/// S1. The pod (0x4C bytes), held by its camera (`Camera::pod`).
#[derive(Debug, Default)]
pub struct Pod {
    /// +0x00 to +0x05, +0x41 \[O4\]: the sub-camera, `None` for the kind 0.
    pub camera: Option<PodCamera>,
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

/// T4. The kind of the pod's sub-camera (+0x41) \[O5: closed set 0 to 3; every caller passes a literal; a value outside
/// panics, Q-4dL1-21\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PodCameraKind(pub u8);

impl PodCameraKind {
    pub const NONE: Self = Self(0);
    pub const DIALOG: Self = Self(1);
    pub const NODE: Self = Self(2);
    pub const FIXED: Self = Self(3);
}

/// What a pod event hands the receiver in the message's pointer register (`func_80101074`): the dialog camera sends its own
/// block with event 0xAC, the conversation of L3 its marker (through `capod_entrypoint_0`), every other sender NULL.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PodReply {
    /// NULL.
    #[default]
    None,
    /// The conversation's marker (P2-108).
    Marker(MarkerId),
    /// The dialog camera's own block (Q-4dL1-26).
    DialogCamera(CameraRef),
}

impl Pod {
    /// F12. Stores who entered the pod (`ncpod_entrypoint_3`; the `u16` store of an int, the callers pass literals \[O5\]).
    #[doc(alias = "ncpod_entrypoint_3")]
    pub fn set_owner(&mut self, owner: PodOwner) {
        self.owner = owner;
    }

    /// F16. The field of view the update applies (`ncpod_entrypoint_10`).
    #[must_use]
    #[doc(alias = "ncpod_entrypoint_10")]
    pub fn field_of_view(&self) -> f32 {
        self.field_of_view
    }

    /// F18. The kind of the sub-camera, derived from [`Pod::camera`] (`ncpod_entrypoint_13`).
    #[must_use]
    #[doc(alias = "ncpod_entrypoint_13")]
    pub fn camera_kind(&self) -> PodCameraKind {
        match self.camera {
            None => PodCameraKind::NONE,
            Some(PodCamera::Dialog(_)) => PodCameraKind::DIALOG,
            Some(PodCamera::Node(_)) => PodCameraKind::NODE,
            Some(PodCamera::Fixed(_)) => PodCameraKind::FIXED,
        }
    }

    /// The dialog camera.
    ///
    /// # Panics
    ///
    /// V3 when the sub-camera is another (the original dereferences the handle 0).
    pub fn dialog_mut(&mut self) -> &mut dialog::DialogCamera {
        match &mut self.camera {
            Some(PodCamera::Dialog(camera)) => camera,
            _ => panic!("{WRONG_CAMERA}"),
        }
    }

    /// The node camera.
    ///
    /// # Panics
    ///
    /// V3 when the sub-camera is another.
    pub fn node_camera_mut(&mut self) -> &mut node_cam::NodeCamera {
        match &mut self.camera {
            Some(PodCamera::Node(camera)) => camera,
            _ => panic!("{WRONG_CAMERA}"),
        }
    }

    /// The fixed camera.
    ///
    /// # Panics
    ///
    /// V3 when the sub-camera is another.
    pub fn fixed_camera_mut(&mut self) -> &mut fixed::PodFixedCamera {
        match &mut self.camera {
            Some(PodCamera::Fixed(camera)) => camera,
            _ => panic!("{WRONG_CAMERA}"),
        }
    }
}

const WRONG_CAMERA: &str = "pod: the sub-camera is not the one the entry expects";
const NO_POD: &str = "pod: the camera has no pod";

// ===================================================================== the marker and the look-at

/// F9. Whether the marker still carries the stored number (`func_808002E8_ncpod`; the two other copies of the original,
/// `func_808001F0_ncpoducam` and `func_80800000_ncpodfixpos`, are byte-identical \[merged, PORTING_GUIDE §6.7\]). The number
/// -1 never matches.
///
/// # Panics
///
/// V4 for a number that was never written, V2 for a number without a marker (the original reads the NULL's stamp).
#[must_use]
#[doc(alias = "func_808002E8_ncpod")]
#[doc(alias = "func_808001F0_ncpoducam")]
#[doc(alias = "func_80800000_ncpodfixpos")]
pub fn is_still_there<W: ActorWorld>(world: &W, tracked: &TrackedMarker) -> bool {
    let number = tracked.number.expect("pod: tracked number never written");
    if number == -1 {
        return false;
    }
    let marker = tracked
        .marker
        .expect("pod: tracked marker is none but its number is set");
    // The id is compared as an unsigned word with the 15-bit number of the marker's stamp.
    number as u32 == u32::from(world.markers().get(marker).stamp.number())
}

/// F10. Stores a marker and its running number (the store of `ncpod_entrypoint_7` and of the sub-cameras' track entries).
pub fn track<W: ActorWorld>(world: &W, tracked: &mut TrackedMarker, marker: MarkerId) {
    *tracked = TrackedMarker {
        marker: Some(marker),
        number: Some(i32::from(world.markers().get(marker).stamp.number())),
    };
}

/// The smoothing of the look-at: the point moves 0.3 of the way to the new one.
fn smooth_towards(look: &mut LookAt, point: &Vec3) {
    let mut delta = Vec3::default();
    vec3::subtract(&mut delta, point, &look.point);
    vec3::scale_assign(&mut delta, 0.3);
    vec3::add_assign(&mut look.point, &delta);
}

/// F11. Moves the look-at point to the tracked actor's model centre (`TRACK_TARGET`), the main player's aim point
/// (`LOOK_AT_PLAYER`) or keeps it (`KEEP_LOOK_AT`), smoothed by `SMOOTH_LOOK_AT` once started; true when the camera shall
/// look at the point (`func_8080021C_ncpoducam`, `func_808001A8_ncpodfixpos`: two copies with other offsets \[merged,
/// PORTING_GUIDE §6.7\]).
#[doc(alias = "func_808001A8_ncpodfixpos")]
#[doc(alias = "func_8080021C_ncpoducam")]
pub fn update_look_at<W: ActorWorld + PodPlayerWorld>(
    world: &mut W,
    look: &mut LookAt,
    flags: SubCameraFlags,
) -> bool {
    let smooth = flags.any(PodFlags::SMOOTH_LOOK_AT);
    if flags.any(PodFlags::TRACK_TARGET) {
        if is_still_there(world, &look.target) {
            let marker = look
                .target
                .marker
                .expect("pod: tracked marker is none but its number is set");
            let point = world.marker_model_centre(marker);
            if smooth && look.smoothing_started != 0 {
                smooth_towards(look, &point);
                return true;
            }
            vec3::copy(&mut look.point, &point);
            look.smoothing_started = 1;
        }
        return true;
    }
    if flags.any(PodFlags::LOOK_AT_PLAYER) {
        let offset = world.main_player_aim_offset();
        let mut point = world.main_player_position();
        vec3::add_assign(&mut point, &offset);
        if smooth && look.smoothing_started != 0 {
            smooth_towards(look, &point);
            return true;
        }
        look.smoothing_started = 1;
        vec3::copy(&mut look.point, &point);
        return true;
    }
    flags.any(PodFlags::KEEP_LOOK_AT)
}

// ===================================================================== the pod's outside calls

/// The root's calls the pod makes: the main player's camera, the camera's mode and update, the pod's lookup, the pane, the
/// message to the target and the cutscene director. One method per original callee; the concrete world forwards each to the
/// function named in its doc.
pub trait PodRootWorld {
    /// The main player's camera (`func_8008FFE8`); `None` for no camera.
    fn main_camera(&mut self) -> Option<CameraRef>;
    /// Asks the camera for its pod (`func_80110024`, `controller::has_pod`): false when it has none. The pod itself is the
    /// camera's ([`pod`], [`pod_mut`]); the call stays visible at the places where the original makes it.
    fn find_pod(&mut self, camera: CameraRef) -> bool;
    /// The controller's mode (`func_8010FAE4`).
    fn controller_mode(&mut self, camera: CameraRef) -> ControllerMode;
    /// Sets the controller's mode (`func_8010F9C0`, `controller::set_mode`; entering [`ControllerMode::POD`] creates the pod
    /// through [`create_pod`], leaving it frees the pod through [`free_pod`]).
    fn set_controller_mode(&mut self, camera: CameraRef, mode: ControllerMode);
    /// Updates the camera at once (`func_8010FD88`, `controller::update_camera_now`).
    fn update_camera_now(&mut self, camera: CameraRef);
    /// Gives the camera's view the pose (`func_8010FE14`, `controller::set_camera_pose`).
    fn apply_view_pose(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// Resets the dynamic camera of the controller to behind the camera (`func_801108A0` of `func_80110014`).
    fn reset_dynamic_behind_camera(&mut self, camera: CameraRef);
    /// Resets the dynamic camera of the controller to behind the player (`func_80110928` of `func_80110014`).
    fn reset_dynamic_behind_player(&mut self, camera: CameraRef);
    /// The pane of a player's view (`func_800A940C`).
    fn pane_of_player(&mut self, player: PlayerSlot) -> i32;
    /// The dialog's owner takes the event (`_gcdialogcamera_entrypoint_1`: the event, its argument and the reply word, which
    /// the callee does not read).
    fn leave_for_mode(&mut self, event: Message, argument: i32, reply: PodReply) -> i32;
    /// Makes the reply the pointer register of the next message (`func_80101074`, `MessageReplies::set_pointer`; stage F's
    /// `ReplyRef` has no variant for the dialog camera's block yet, Q-4dL1-26).
    fn set_reply_pointer(&mut self, reply: PodReply);
    /// Sends a message to the actor of a marker (`func_8010114C`, `send_to_marker`); -1 for an actor that takes none.
    fn send_message_to_marker(&mut self, marker: MarkerId, event: Message, argument: i32) -> i32;
    /// The map the world is in (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;
    /// Starts a cutscene (`_glcutDll_entrypoint_6`).
    fn start_cutscene(&mut self, map: MapId, cutscene: i32);
    /// Ends the cutscene (`_glcutDll_entrypoint_17`; the original's argument is not read).
    fn end_cutscene(&mut self);
}

/// The pane's lens, the letterbox and the frame pacing. One method per original callee.
pub trait PodLensWorld {
    /// The pane's field of view (`func_800C517C`).
    fn pane_field_of_view(&mut self, pane: i32) -> f32;
    /// The pane's zoom (`func_800C5190`).
    fn pane_zoom(&mut self, pane: i32) -> f32;
    /// Sets the pane's field of view (`func_800C5148`).
    fn set_pane_field_of_view(&mut self, pane: i32, field_of_view: f32);
    /// Sets the pane's zoom (`func_800C51A4`).
    fn set_pane_zoom(&mut self, pane: i32, zoom: f32);
    /// Starts the letterbox opening at a speed (`func_800C52F4`).
    fn start_letterbox_opening(&mut self, pane: i32, speed: i32);
    /// Starts the letterbox closing at a speed (`func_800C53EC`).
    fn start_letterbox_closing(&mut self, pane: i32, speed: i32);
    /// The minimum number of retraces per frame (`func_80015184`).
    fn min_retraces(&mut self) -> i32;
    /// Sets the minimum number of retraces per frame (`func_80015178`).
    fn set_min_retraces(&mut self, retraces: i32);
}

/// The player the pod freezes and the actors it looks at. One method per original callee.
pub trait PodPlayerWorld {
    /// Pushes a control lock on the player, or lets go of the top one for 0 (`func_800F82D4`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: i32);
    /// The main player's position (`func_800F54E4`, then `func_800F5A00`).
    fn main_player_position(&mut self) -> Vec3;
    /// The main player's aim offset (`func_800F54E4`, then `func_800F5BC4`).
    fn main_player_aim_offset(&mut self) -> Vec3;
    /// The centre of the model of a marker's actor (`func_80103DFC` of `func_80106790`).
    fn marker_model_centre(&mut self, marker: MarkerId) -> Vec3;
}

/// The sub-cameras' entry points the pod calls; the concrete world forwards each to the function named in its doc (the three
/// submodules). One method per original callee. The `*_block` methods are the handle lookups of the original
/// (`ncpoddialog_entrypoint_0`, `ncpoducam_entrypoint_1`, `ncpodfixpos_entrypoint_2`): the block itself is the pod's
/// [`PodCamera`], the call stays visible at the places where the original makes it, before the operation it serves.
pub trait PodSubCameraWorld {
    /// A dialog camera as the creation leaves it ([`dialog::DialogCamera::new`], `ncpoddialog_entrypoint_2`).
    fn create_dialog_camera(&mut self) -> dialog::DialogCamera;
    /// Frees the dialog camera (`ncpoddialog_entrypoint_3`; the block is dropped, D-20).
    fn free_dialog_camera(&mut self, camera: CameraRef);
    /// A node camera as the creation leaves it ([`node_cam::create_node_camera`], `ncpoducam_entrypoint_0`).
    fn create_node_camera(&mut self) -> node_cam::NodeCamera;
    /// Frees the node camera's splines ([`node_cam::free_splines`], `ncpoducam_entrypoint_6`).
    fn free_node_camera(&mut self, camera: CameraRef);
    /// A fixed camera as the creation leaves it ([`fixed::PodFixedCamera::new`], `ncpodfixpos_entrypoint_0`).
    fn create_fixed_camera(&mut self) -> fixed::PodFixedCamera;
    /// Frees the fixed camera (`ncpodfixpos_entrypoint_1`; the block is dropped, D-20).
    fn free_fixed_camera(&mut self, camera: CameraRef);
    /// The dialog camera's frame ([`dialog::update_dialog_camera`], `ncpoddialog_entrypoint_1`).
    fn update_dialog_camera(&mut self, camera: CameraRef) -> CameraStep;
    /// The node camera's frame ([`node_cam::update_node_camera`], `ncpoducam_entrypoint_7`).
    fn update_node_camera(&mut self, camera: CameraRef) -> CameraStep;
    /// The fixed camera's frame ([`fixed::update_fixed_camera`], `ncpodfixpos_entrypoint_6`).
    fn update_fixed_camera(&mut self, camera: CameraRef) -> CameraStep;

    /// The dialog camera's block (`ncpoddialog_entrypoint_0`).
    fn dialog_camera_block(&mut self, camera: CameraRef);
    /// A new shot and movement of the dialog camera ([`dialog::set_shot`], `ncpoddialog_entrypoint_9`).
    fn set_dialog_camera_shot(&mut self, camera: CameraRef, shot: i32, mode: i32);
    /// A participant's screen box ([`dialog::DialogCamera::set_participant_box`], `ncpoddialog_entrypoint_4`).
    fn set_dialog_participant_box(
        &mut self,
        camera: CameraRef,
        participant: i32,
        bounds: &[f32; 4],
    );
    /// A participant's position ([`dialog::DialogCamera::set_participant_position`], `ncpoddialog_entrypoint_5`).
    fn set_dialog_participant_position(
        &mut self,
        camera: CameraRef,
        participant: i32,
        position: &Vec3,
    );
    /// A participant's rotation ([`dialog::DialogCamera::set_participant_rotation`], `ncpoddialog_entrypoint_6`).
    fn set_dialog_participant_rotation(
        &mut self,
        camera: CameraRef,
        participant: i32,
        rotation: &Vec3,
    );
    /// The dialog's side ([`dialog::DialogCamera::set_side`], `ncpoddialog_entrypoint_7`).
    fn set_dialog_side(&mut self, camera: CameraRef, side: i32);

    /// The node camera's block (`ncpoducam_entrypoint_1`).
    fn node_camera_block(&mut self, camera: CameraRef);
    /// The node camera's flags ([`node_cam::NodeCamera::flags`], `ncpoducam_entrypoint_5`).
    fn node_camera_flags(&mut self, camera: CameraRef) -> SubCameraFlags;
    /// Stores the node camera's flags ([`node_cam::NodeCamera::set_flags`], `ncpoducam_entrypoint_4`).
    fn set_node_camera_flags(&mut self, camera: CameraRef, flags: SubCameraFlags);
    /// Starts the node camera at a node ([`node_cam::start_at_node`], `ncpoducam_entrypoint_2`).
    fn start_node_camera_at(&mut self, camera: CameraRef, node: i16);
    /// The node camera's target and its running number ([`node_cam::track_target`], `ncpoducam_entrypoint_3`).
    fn track_node_camera_target(&mut self, camera: CameraRef, target: MarkerId);
    /// Whether the node camera crosses its time this frame ([`node_cam::crosses_this_frame`], `ncpoducam_entrypoint_8`).
    fn node_camera_crosses(&mut self, camera: CameraRef, time: f32) -> bool;
    /// Whether the node camera has passed the mark ([`node_cam::passed`], `ncpoducam_entrypoint_9`).
    fn node_camera_has_passed(&mut self, camera: CameraRef, mark: f32) -> bool;
    /// The node camera's progress or time ([`node_cam::progress`], `ncpoducam_entrypoint_10`).
    fn node_camera_time(&mut self, camera: CameraRef) -> f32;
    /// The point the node camera looks at ([`node_cam::NodeCamera::set_look_point`], `ncpoducam_entrypoint_11`).
    fn set_node_camera_look_point(&mut self, camera: CameraRef, point: &Vec3);

    /// The fixed camera's block (`ncpodfixpos_entrypoint_2`).
    fn fixed_camera_block(&mut self, camera: CameraRef);
    /// Stores the fixed camera's flags ([`fixed::PodFixedCamera::set_flags`], `ncpodfixpos_entrypoint_5`).
    fn set_fixed_camera_flags(&mut self, camera: CameraRef, flags: SubCameraFlags);
    /// The fixed camera's target and its running number ([`fixed::track_fixed_target`], `ncpodfixpos_entrypoint_4`).
    fn track_fixed_camera_target(&mut self, camera: CameraRef, target: MarkerId);
    /// Places the fixed camera at a node ([`fixed::start_fixed_at_node`], `ncpodfixpos_entrypoint_3`).
    fn start_fixed_camera_at(&mut self, camera: CameraRef, node: i16);
}

/// The world a pod's function needs.
pub trait PodWorld:
    CameraState + ActorWorld + PodRootWorld + PodLensWorld + PodPlayerWorld + PodSubCameraWorld
{
}

impl<W> PodWorld for W where
    W: CameraState + ActorWorld + PodRootWorld + PodLensWorld + PodPlayerWorld + PodSubCameraWorld
{
}

// ===================================================================== nc/pod: the record

fn controller_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut Camera {
    world.cameras_mut().views.slots[usize::from(camera.0)]
        .camera
        .as_deref_mut()
        .expect("camera without a controller")
}

/// F19. The camera's pod.
///
/// # Panics
///
/// V1 without a pod (the original reads through the NULL of `func_80110024`); "camera without a controller" for an empty slot.
pub fn pod_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut Pod {
    controller_mut(world, camera)
        .pod
        .as_deref_mut()
        .expect(NO_POD)
}

/// F19, to read. The camera's pod.
///
/// # Panics
///
/// As [`pod_mut`].
#[must_use]
pub fn pod<W: CameraState>(world: &W, camera: CameraRef) -> &Pod {
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_deref()
        .expect("camera without a controller")
        .pod
        .as_deref()
        .expect(NO_POD)
}

// ===================================================================== nc/pod: world functions

/// The pane of the pod's player (`func_800A940C` of the pod's player).
fn pod_pane<W: PodWorld>(world: &mut W, camera: CameraRef) -> i32 {
    let player = pod(world, camera).player;
    world.pane_of_player(player)
}

/// The control lock that freezes the player (`func_800F82D4`'s second word).
const FREEZE_LOCK: i32 = 2;

/// F1. Freezes the player once (`func_80800000_ncpod`; K&R, the caller's `$a0` is the pod \[D\]).
#[doc(alias = "func_80800000_ncpod")]
pub fn freeze_player<W: PodWorld>(world: &mut W, camera: CameraRef) {
    let pod = pod_mut(world, camera);
    if pod.player_frozen == 0 {
        pod.player_frozen = 1;
        let player = pod.player;
        world.set_control_lock(player, FREEZE_LOCK);
    }
}

/// F2. Unfreezes the player (`func_80800038_ncpod`).
#[doc(alias = "func_80800038_ncpod")]
pub fn unfreeze_player<W: PodWorld>(world: &mut W, camera: CameraRef) {
    let pod = pod_mut(world, camera);
    if pod.player_frozen != 0 {
        pod.player_frozen = 0;
        let player = pod.player;
        world.set_control_lock(player, 0);
    }
}

/// The cutscene the skip hook starts.
const SKIP_CUTSCENE: i32 = 0x79;

/// F3. Hooks the cutscene skip unless the flags forbid it (`func_8080006C_ncpod`).
#[doc(alias = "func_8080006C_ncpod")]
pub fn hook_cutscene_skip<W: PodWorld>(world: &mut W, camera: CameraRef) {
    let pod = pod_mut(world, camera);
    if !pod.flags.any(PodFlags::NO_SKIP) {
        pod.skip_hooked = 1;
        let map = world.current_map();
        world.start_cutscene(map, SKIP_CUTSCENE);
    }
}

/// F4. Unhooks the cutscene skip (`func_808000AC_ncpod`; the original declares `int` and returns nothing, and hands the pod
/// to `_glcutDll_entrypoint_17`, which takes no argument \[D\]).
#[doc(alias = "func_808000AC_ncpod")]
pub fn unhook_cutscene_skip<W: PodWorld>(world: &mut W, camera: CameraRef) {
    if pod(world, camera).skip_hooked != 0 {
        world.end_cutscene();
        pod_mut(world, camera).skip_hooked = 0;
    }
}

/// The lens of a view a pod leaves: the default when the flags ask for it, else the one stored at the creation.
fn restore_lens<W: PodWorld>(world: &mut W, camera: CameraRef, pane: i32) {
    let pod = pod(world, camera);
    let default = pod.flags.any(PodFlags::DEFAULT_VIEW_ON_LEAVE);
    let (saved_field_of_view, saved_zoom) = (pod.saved_field_of_view, pod.saved_zoom);
    world.set_pane_field_of_view(pane, if default { 40.0 } else { saved_field_of_view });
    world.set_pane_zoom(pane, if default { 1.0 } else { saved_zoom });
}

/// F5. Creates a player's pod (`ncpod_entrypoint_0`; the handle's allocation and dereference are dropped, D-20): no
/// sub-camera, no target, the pose at the origin, the field of view 40 and the zoom 1, the pacing and the pane's lens of the
/// moment kept for the leaving.
#[doc(alias = "ncpod_entrypoint_0")]
pub fn create_pod<W: PodWorld>(world: &mut W, player: PlayerSlot) -> Box<Pod> {
    let pane = world.pane_of_player(player);
    let saved_min_retraces = world.min_retraces();
    let saved_field_of_view = world.pane_field_of_view(pane);
    let saved_zoom = world.pane_zoom(pane);
    Box::new(Pod {
        camera: None,
        target: TrackedMarker::none(),
        flags: PodFlags(0),
        saved_min_retraces,
        position: Vec3::default(),
        rotation: Vec3::default(),
        field_of_view: 40.0,
        zoom: 1.0,
        player,
        owner: PodOwner::NONE,
        letterbox: 0,
        pose_set: 0,
        player_frozen: 0,
        skip_hooked: 0,
        saved_field_of_view,
        saved_zoom,
    })
}

/// F6. Frees the camera's pod (`ncpod_entrypoint_1`): the sub-camera, the letterbox, the lens, the pacing, the skip hook;
/// then the box is taken out of the camera and handed back, for the root to drop (its clear of the field finds `None`; the
/// original's `func_8001B754` frees the block).
#[doc(alias = "ncpod_entrypoint_1")]
pub fn free_pod<W: PodWorld>(world: &mut W, camera: CameraRef) -> Box<Pod> {
    let pane = pod_pane(world, camera);
    set_pod_camera_kind(world, camera, PodCameraKind::NONE);
    let pod = self::pod(world, camera);
    if pod.letterbox != 0 {
        let gradual = !pod.flags.any(PodFlags::LETTERBOX_OUT_AT_ONCE);
        set_pod_letterbox(world, camera, 0, gradual);
    }
    if !self::pod(world, camera).flags.any(PodFlags::KEEP_VIEW) {
        restore_lens(world, camera, pane);
    }
    let saved = self::pod(world, camera).saved_min_retraces;
    world.set_min_retraces(saved);
    unhook_cutscene_skip(world, camera);
    controller_mut(world, camera).pod.take().expect(NO_POD)
}

/// F20. An event of a sub-camera for its own handling (`func_80800314_ncpod`): the owner chooses; the node camera's end
/// ends the cutscene and leaves the pod unless it holds at the end, the dialog's owner leaves for a mode.
#[doc(alias = "func_80800314_ncpod")]
pub fn pass_event_to_camera<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    event: Message,
    argument: i32,
    reply: PodReply,
) -> CameraStep {
    match pod(world, camera).owner {
        PodOwner::NODE_CAMERA => {
            let _ = pod_mut(world, camera).node_camera_mut();
            world.node_camera_block(camera);
            let status = world.node_camera_flags(camera);
            if event == Message::SHOT_END {
                if status.any(PodFlags::END_CUTSCENE) {
                    world.end_cutscene();
                }
                if !status.any(PodFlags::HOLD_AT_END) {
                    return leave_pod(world, camera, false);
                }
                return CameraStep::RUNNING;
            }
            CameraStep::NOT_HANDLED
        }
        PodOwner::DIALOG => CameraStep(world.leave_for_mode(event, argument, reply)),
        _ => CameraStep::NOT_HANDLED,
    }
}

/// The pod's target when it is still there: whether it belongs to an actor, and the marker.
fn live_target<W: PodWorld>(world: &W, camera: CameraRef) -> Option<(bool, MarkerId)> {
    let target = pod(world, camera).target;
    if !is_still_there(world, &target) {
        return None;
    }
    let marker = target
        .marker
        .expect("pod: tracked marker is none but its number is set");
    Some((world.markers().get(marker).has_actor(), marker))
}

/// F21. A sub-camera's event: to the target first (if it is still there and belongs to an actor), whose answers 4 and 5 end
/// it; then to the camera (F20) (`ncpod_entrypoint_5`).
#[doc(alias = "ncpod_entrypoint_5")]
pub fn send_pod_event<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    event: Message,
    argument: i32,
    reply: PodReply,
) -> CameraStep {
    match live_target(world, camera) {
        None => pass_event_to_camera(world, camera, event, argument, reply),
        Some((false, _)) => CameraStep::NOT_HANDLED,
        Some((true, marker)) => {
            world.set_reply_pointer(reply);
            let answer = world.send_message_to_marker(marker, event, argument);
            if answer == 4 || answer == 5 {
                return CameraStep(answer);
            }
            pass_event_to_camera(world, camera, event, argument, reply)
        }
    }
}

/// F22. A message to the pod's target; -1 without one (`ncpod_entrypoint_6`).
#[doc(alias = "ncpod_entrypoint_6")]
pub fn message_pod_target<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    event: Message,
    argument: i32,
    reply: PodReply,
) -> i32 {
    match live_target(world, camera) {
        Some((true, marker)) => {
            world.set_reply_pointer(reply);
            world.send_message_to_marker(marker, event, argument)
        }
        _ => -1,
    }
}

/// F23. Sets the pod's target and its running number (`ncpod_entrypoint_7`).
#[doc(alias = "ncpod_entrypoint_7")]
pub fn set_pod_target<W: PodWorld>(world: &mut W, camera: CameraRef, target: MarkerId) {
    let mut tracked = pod(world, camera).target;
    track(world, &mut tracked, target);
    pod_mut(world, camera).target = tracked;
}

/// F24. Frees the old sub-camera and creates the new one (`ncpod_entrypoint_12`).
///
/// # Panics
///
/// V5 for a kind outside 0 to 3.
#[doc(alias = "ncpod_entrypoint_12")]
pub fn set_pod_camera_kind<W: PodWorld>(world: &mut W, camera: CameraRef, kind: PodCameraKind) {
    match pod(world, camera).camera_kind() {
        PodCameraKind::DIALOG => world.free_dialog_camera(camera),
        PodCameraKind::NODE => world.free_node_camera(camera),
        PodCameraKind::FIXED => world.free_fixed_camera(camera),
        _ => {}
    }
    pod_mut(world, camera).camera = None;
    let created = match kind {
        PodCameraKind::NONE => None,
        PodCameraKind::DIALOG => Some(PodCamera::Dialog(Box::new(world.create_dialog_camera()))),
        PodCameraKind::NODE => Some(PodCamera::Node(Box::new(world.create_node_camera()))),
        PodCameraKind::FIXED => Some(PodCamera::Fixed(Box::new(world.create_fixed_camera()))),
        _ => panic!("pod: camera kind outside 0 to 3"),
    };
    pod_mut(world, camera).camera = created;
}

/// F25. The pod's frame (`ncpod_entrypoint_14`): the sub-camera's update, then the pose and the lens unless the pod was left.
#[doc(alias = "ncpod_entrypoint_14")]
pub fn update_pod<W: PodWorld>(world: &mut W, camera: CameraRef) {
    let status = match pod(world, camera).camera_kind() {
        PodCameraKind::DIALOG => world.update_dialog_camera(camera),
        PodCameraKind::NODE => world.update_node_camera(camera),
        PodCameraKind::FIXED => world.update_fixed_camera(camera),
        _ => CameraStep::NO_CAMERA,
    };
    if status == CameraStep::POD_LEFT {
        return;
    }
    let pod = pod(world, camera);
    if pod.pose_set == 0 {
        return;
    }
    let (position, rotation) = (pod.position, pod.rotation);
    let (field_of_view, zoom) = (pod.field_of_view, pod.zoom);
    let pane = pod_pane(world, camera);
    world.apply_view_pose(camera, &position, &rotation);
    world.set_pane_field_of_view(pane, field_of_view);
    if field_of_view == 40.0 && zoom != 1.0 {
        world.set_pane_zoom(pane, zoom);
    } else {
        world.set_pane_zoom(pane, 1.0);
    }
}

/// F26. Freeze, pacing and letterbox by the flags (`func_808007D8_ncpod`; K&R, the caller's `$a0` and `$a1` are the pod
/// and the flags \[D\]).
#[doc(alias = "func_808007D8_ncpod")]
pub fn apply_pod_flags<W: PodWorld>(world: &mut W, camera: CameraRef, flags: PodFlags) {
    if flags.any(PodFlags::FREEZE_PLAYER) {
        freeze_player(world, camera);
    } else {
        unfreeze_player(world, camera);
    }
    if flags.0 & 0x60000 != 0 {
        let retraces = if flags.any(PodFlags::PACE_15_FPS) {
            4
        } else if flags.any(PodFlags::PACE_20_FPS) {
            3
        } else {
            pod(world, camera).saved_min_retraces
        };
        world.set_min_retraces(retraces);
    }
    if flags.any(PodFlags::NO_LETTERBOX) {
        set_pod_letterbox(
            world,
            camera,
            0,
            !flags.any(PodFlags::LETTERBOX_OUT_AT_ONCE),
        );
        return;
    }
    set_pod_letterbox(world, camera, 1, !flags.any(PodFlags::LETTERBOX_IN_AT_ONCE));
}

/// F27. The letterbox on or off, `gradual` at speed 2, else at once (`ncpod_entrypoint_15`).
#[doc(alias = "ncpod_entrypoint_15")]
pub fn set_pod_letterbox<W: PodWorld>(world: &mut W, camera: CameraRef, on: u8, gradual: bool) {
    if on == pod(world, camera).letterbox {
        return;
    }
    let pane = pod_pane(world, camera);
    let speed = if gradual { 2 } else { 0 };
    if on != 0 {
        world.start_letterbox_opening(pane, speed);
    } else {
        world.start_letterbox_closing(pane, speed);
    }
    pod_mut(world, camera).letterbox = on;
}

/// F28. Enters the pod; false when the camera is in the pod already (`ncpod_entrypoint_16`).
#[doc(alias = "ncpod_entrypoint_16")]
pub fn enter_pod<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    target: Option<MarkerId>,
    owner: PodOwner,
    flags: PodFlags,
) -> bool {
    if world.controller_mode(camera) == ControllerMode::POD {
        return false;
    }
    world.set_controller_mode(camera, ControllerMode::POD);
    world.find_pod(camera);
    pod_mut(world, camera).set_owner(owner);
    if let Some(target) = target {
        set_pod_target(world, camera, target);
    }
    set_pod_flags(world, camera, flags);
    hook_cutscene_skip(world, camera);
    true
}

/// F29. Leaves the pod back to the dynamic camera; returns 4 (`ncpod_entrypoint_17`; the K&R `func_80110024()` gets the
/// caller's `$a0`, the camera \[D\]).
#[doc(alias = "ncpod_entrypoint_17")]
pub fn leave_pod<W: PodWorld>(world: &mut W, camera: CameraRef, keep_view: bool) -> CameraStep {
    world.find_pod(camera);
    let pane = pod_pane(world, camera);
    set_pod_camera_kind(world, camera, PodCameraKind::NONE);
    let flags = pod(world, camera).flags;
    if !keep_view && !flags.any(PodFlags::KEEP_VIEW) {
        set_pod_letterbox(
            world,
            camera,
            0,
            !flags.any(PodFlags::LETTERBOX_OUT_AT_ONCE),
        );
        restore_lens(world, camera, pane);
    }
    if pod(world, camera).flags.any(PodFlags::FREEZE_PLAYER) {
        unfreeze_player(world, camera);
    }
    unhook_cutscene_skip(world, camera);
    if keep_view {
        pod_mut(world, camera).flags.0 |= PodFlags::KEEP_VIEW.0;
    }
    let saved = pod(world, camera).saved_min_retraces;
    world.set_min_retraces(saved);
    let flags = pod(world, camera).flags;
    let reset = if flags.any(PodFlags::RESET_BEHIND_CAMERA) {
        PodFlags::RESET_BEHIND_CAMERA
    } else if flags.any(PodFlags::RESET_BEHIND_PLAYER) {
        PodFlags::RESET_BEHIND_PLAYER
    } else {
        PodFlags(0)
    };
    world.set_controller_mode(camera, ControllerMode::DYNAMIC);
    if reset == PodFlags::RESET_BEHIND_CAMERA {
        world.reset_dynamic_behind_camera(camera);
    } else if reset == PodFlags::RESET_BEHIND_PLAYER {
        world.reset_dynamic_behind_player(camera);
    }
    if !keep_view {
        world.update_camera_now(camera);
    }
    CameraStep::POD_LEFT
}

/// F30. Who entered the pod, -1 without a pod (`ncpod_entrypoint_18`; K&R, as F29 \[D\]).
#[doc(alias = "ncpod_entrypoint_18")]
pub fn pod_owner<W: PodWorld>(world: &mut W, camera: CameraRef) -> i16 {
    if world.find_pod(camera) {
        pod(world, camera).owner.0
    } else {
        -1
    }
}

/// F31. Applies and stores the flags (`ncpod_entrypoint_19`; K&R, as F26 \[D\]).
#[doc(alias = "ncpod_entrypoint_19")]
pub fn set_pod_flags<W: PodWorld>(world: &mut W, camera: CameraRef, flags: PodFlags) {
    apply_pod_flags(world, camera, flags);
    pod_mut(world, camera).flags = flags;
}

/// F32. The node camera (kind 2) on a pod already entered: its flags, the target, the first node; returns 4
/// (`ncpod_entrypoint_20`).
#[doc(alias = "ncpod_entrypoint_20")]
pub fn start_node_camera<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    track: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> CameraStep {
    world.find_pod(camera);
    set_pod_camera_kind(world, camera, PodCameraKind::NODE);
    world.node_camera_block(camera);
    world.set_node_camera_flags(camera, SubCameraFlags::from_pod(flags));
    set_pod_flags(world, camera, flags);
    if let Some(track) = track {
        world.track_node_camera_target(camera, track);
    }
    world.start_node_camera_at(camera, node as i16);
    world.update_camera_now(camera);
    CameraStep::POD_LEFT
}

/// F33. The fixed camera (kind 3) on a pod already entered; returns 4 (`ncpod_entrypoint_32`).
#[doc(alias = "ncpod_entrypoint_32")]
pub fn start_fixed_camera<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    track: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> CameraStep {
    world.find_pod(camera);
    set_pod_camera_kind(world, camera, PodCameraKind::FIXED);
    world.fixed_camera_block(camera);
    world.set_fixed_camera_flags(camera, SubCameraFlags::from_pod(flags));
    if let Some(track) = track {
        world.track_fixed_camera_target(camera, track);
    }
    world.start_fixed_camera_at(camera, node as i16);
    CameraStep::POD_LEFT
}

/// The target of an entering call: the explicit one, else the one the camera tracks.
fn entering_target(target: Option<MarkerId>, track: Option<MarkerId>) -> Option<MarkerId> {
    target.or(track)
}

/// F34. Enters the pod with a node camera (owner 1); false when the camera is in the pod already (`ncpod_entrypoint_26`).
#[doc(alias = "ncpod_entrypoint_26")]
pub fn enter_pod_with_node_camera<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    track: Option<MarkerId>,
    target: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> bool {
    if !enter_pod(world, camera, None, PodOwner::NODE_CAMERA, flags) {
        return false;
    }
    world.find_pod(camera);
    set_pod_camera_kind(world, camera, PodCameraKind::NODE);
    if let Some(target) = entering_target(target, track) {
        set_pod_target(world, camera, target);
    }
    world.node_camera_block(camera);
    if let Some(track) = track {
        world.track_node_camera_target(camera, track);
    }
    world.set_node_camera_flags(camera, SubCameraFlags::from_pod(flags));
    world.start_node_camera_at(camera, node as i16);
    world.update_camera_now(camera);
    true
}

/// F35. Enters the pod with a fixed camera (owner 0xB); false when the camera is in the pod already (`ncpod_entrypoint_33`).
#[doc(alias = "ncpod_entrypoint_33")]
pub fn enter_pod_with_fixed_camera<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    track: Option<MarkerId>,
    target: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> bool {
    if !enter_pod(world, camera, None, PodOwner::FIXED_CAMERA, flags) {
        return false;
    }
    world.find_pod(camera);
    set_pod_camera_kind(world, camera, PodCameraKind::FIXED);
    if let Some(target) = entering_target(target, track) {
        set_pod_target(world, camera, target);
    }
    world.fixed_camera_block(camera);
    world.set_fixed_camera_flags(camera, SubCameraFlags::from_pod(flags));
    if let Some(track) = track {
        world.track_fixed_camera_target(camera, track);
    }
    world.start_fixed_camera_at(camera, node as i16);
    world.update_camera_now(camera);
    true
}

/// F36. Leaves the pod and sets the dynamic mode again; F29's result (`ncpod_entrypoint_27`).
#[doc(alias = "ncpod_entrypoint_27")]
pub fn release_pod<W: PodWorld>(world: &mut W, camera: CameraRef, keep_view: bool) -> CameraStep {
    world.find_pod(camera);
    let result = leave_pod(world, camera, keep_view);
    world.set_controller_mode(camera, ControllerMode::DYNAMIC);
    result
}

/// F37. A new shot and movement of the dialog camera (`ncpod_entrypoint_21`; the original declares `void`).
#[doc(alias = "ncpod_entrypoint_21")]
pub fn set_dialog_shot<W: PodWorld>(world: &mut W, camera: CameraRef, shot: i32, variant: i32) {
    world.find_pod(camera);
    let _ = pod_mut(world, camera).dialog_mut();
    world.dialog_camera_block(camera);
    world.set_dialog_camera_shot(camera, shot, variant);
}

/// F38. A participant's screen box (`ncpod_entrypoint_22`; the original declares `int` and returns nothing \[D\]).
#[doc(alias = "ncpod_entrypoint_22")]
pub fn set_dialog_participant_box<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    participant: i32,
    bounds: &[f32; 4],
) {
    let _ = pod_mut(world, camera).dialog_mut();
    world.dialog_camera_block(camera);
    world.set_dialog_participant_box(camera, participant, bounds);
}

/// F39. A participant's position (`ncpod_entrypoint_23`).
#[doc(alias = "ncpod_entrypoint_23")]
pub fn set_dialog_participant_position<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    participant: i32,
    position: &Vec3,
) {
    let _ = pod_mut(world, camera).dialog_mut();
    world.dialog_camera_block(camera);
    world.set_dialog_participant_position(camera, participant, position);
}

/// F40. A participant's rotation (`ncpod_entrypoint_24`).
#[doc(alias = "ncpod_entrypoint_24")]
pub fn set_dialog_participant_rotation<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    participant: i32,
    rotation: &Vec3,
) {
    let _ = pod_mut(world, camera).dialog_mut();
    world.dialog_camera_block(camera);
    world.set_dialog_participant_rotation(camera, participant, rotation);
}

/// F41. The side the dialog camera takes (`ncpod_entrypoint_25`).
#[doc(alias = "ncpod_entrypoint_25")]
pub fn set_dialog_side<W: PodWorld>(world: &mut W, camera: CameraRef, side: i32) {
    let _ = pod_mut(world, camera).dialog_mut();
    world.dialog_camera_block(camera);
    world.set_dialog_side(camera, side);
}

/// F42. Whether the node camera crosses its time this frame (`ncpod_entrypoint_28`; the callee's result passes in `$v0`
/// \[D\]).
#[doc(alias = "ncpod_entrypoint_28")]
pub fn node_camera_crosses_this_frame<W: PodWorld>(
    world: &mut W,
    camera: CameraRef,
    time: f32,
) -> bool {
    world.find_pod(camera);
    let _ = pod_mut(world, camera).node_camera_mut();
    world.node_camera_block(camera);
    world.node_camera_crosses(camera, time)
}

/// F43. Whether the node camera has passed the mark (`ncpod_entrypoint_29`; as F42).
#[doc(alias = "ncpod_entrypoint_29")]
pub fn node_camera_passed<W: PodWorld>(world: &mut W, camera: CameraRef, mark: f32) -> bool {
    world.find_pod(camera);
    let _ = pod_mut(world, camera).node_camera_mut();
    world.node_camera_block(camera);
    world.node_camera_has_passed(camera, mark)
}

/// F44. The node camera's progress or time (`ncpod_entrypoint_30`; the result passes in `$f0` \[D\]).
#[doc(alias = "ncpod_entrypoint_30")]
pub fn node_camera_progress<W: PodWorld>(world: &mut W, camera: CameraRef) -> f32 {
    world.find_pod(camera);
    let _ = pod_mut(world, camera).node_camera_mut();
    world.node_camera_block(camera);
    world.node_camera_time(camera)
}

/// F45. The point the node camera looks at (`ncpod_entrypoint_31`; the original declares `int` and returns nothing \[D\]).
#[doc(alias = "ncpod_entrypoint_31")]
pub fn set_node_camera_look_point<W: PodWorld>(world: &mut W, camera: CameraRef, point: &Vec3) {
    world.find_pod(camera);
    let _ = pod_mut(world, camera).node_camera_mut();
    world.node_camera_block(camera);
    world.set_node_camera_look_point(camera, point);
}

// ===================================================================== ca/pod: the main camera's facades

/// The main player's camera for a facade that does not test it (the original hands the NULL to `func_80110024`).
///
/// # Panics
///
/// V6 `"pod: main player without a camera"`.
fn main_camera<W: PodWorld>(world: &mut W) -> CameraRef {
    world
        .main_camera()
        .expect("pod: main player without a camera")
}

/// G1. A message to the main camera's pod target; -1 without a pod (`capod_entrypoint_0`).
#[doc(alias = "capod_entrypoint_0")]
pub fn main_message_pod_target<W: PodWorld>(
    world: &mut W,
    event: Message,
    argument: i32,
    reply: PodReply,
) -> i32 {
    let camera = main_camera(world);
    if !world.find_pod(camera) {
        return -1;
    }
    let camera = main_camera(world);
    message_pod_target(world, camera, event, argument, reply)
}

/// G2. The pose of the main camera's pod (`capod_entrypoint_1`; nothing without a pod).
#[doc(alias = "capod_entrypoint_1")]
pub fn main_set_pod_pose<W: PodWorld>(world: &mut W, position: &Vec3, rotation: &Vec3) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        pod_mut(world, camera).set_pose(position, rotation);
    }
}

/// G3. Enters the main camera's pod; false without a camera (`capod_entrypoint_2`).
#[doc(alias = "capod_entrypoint_2")]
pub fn main_enter_pod<W: PodWorld>(
    world: &mut W,
    target: Option<MarkerId>,
    owner: PodOwner,
    flags: PodFlags,
) -> bool {
    match world.main_camera() {
        Some(camera) => enter_pod(world, camera, target, owner, flags),
        None => false,
    }
}

/// G4. Leaves the main camera's pod; 0 without a camera (`capod_entrypoint_3`).
#[doc(alias = "capod_entrypoint_3")]
pub fn main_leave_pod<W: PodWorld>(world: &mut W, keep_view: bool) -> i32 {
    match world.main_camera() {
        Some(camera) => leave_pod(world, camera, keep_view).0,
        None => 0,
    }
}

/// G5. Who entered the main camera's pod; -1 without a camera (`capod_entrypoint_4`).
#[doc(alias = "capod_entrypoint_4")]
pub fn main_pod_owner<W: PodWorld>(world: &mut W) -> i32 {
    match world.main_camera() {
        Some(camera) => i32::from(pod_owner(world, camera)),
        None => -1,
    }
}

/// G6. Applies and stores the flags of the main camera's pod (`capod_entrypoint_5`; nothing without a pod).
#[doc(alias = "capod_entrypoint_5")]
pub fn main_set_pod_flags<W: PodWorld>(world: &mut W, flags: PodFlags) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_pod_flags(world, camera, flags);
    }
}

/// G7. Starts a node camera on the main camera's pod; 0 without a camera (`capod_entrypoint_6`).
#[doc(alias = "capod_entrypoint_6")]
pub fn main_start_node_camera<W: PodWorld>(
    world: &mut W,
    track: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> i32 {
    match world.main_camera() {
        Some(camera) => start_node_camera(world, camera, track, node, flags).0,
        None => 0,
    }
}

/// G8. A new dialog shot on the main camera's pod (`capod_entrypoint_7`; nothing without a camera).
#[doc(alias = "capod_entrypoint_7")]
pub fn main_set_dialog_shot<W: PodWorld>(world: &mut W, shot: i32, variant: i32) {
    if let Some(camera) = world.main_camera() {
        set_dialog_shot(world, camera, shot, variant);
    }
}

/// G9. Replaces the sub-camera of the main camera's pod (`capod_entrypoint_8`; nothing without a pod).
#[doc(alias = "capod_entrypoint_8")]
pub fn main_set_pod_camera_kind<W: PodWorld>(world: &mut W, kind: PodCameraKind) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_pod_camera_kind(world, camera, kind);
    }
}

/// G10. A participant's screen box on the main camera's pod (`capod_entrypoint_9`; nothing without a pod).
#[doc(alias = "capod_entrypoint_9")]
pub fn main_set_dialog_participant_box<W: PodWorld>(
    world: &mut W,
    participant: i32,
    bounds: &[f32; 4],
) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_dialog_participant_box(world, camera, participant, bounds);
    }
}

/// G11. A participant's position on the main camera's pod (`capod_entrypoint_10`; nothing without a pod).
#[doc(alias = "capod_entrypoint_10")]
pub fn main_set_dialog_participant_position<W: PodWorld>(
    world: &mut W,
    participant: i32,
    position: &Vec3,
) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_dialog_participant_position(world, camera, participant, position);
    }
}

/// G12. A participant's rotation on the main camera's pod (`capod_entrypoint_11`; nothing without a pod).
#[doc(alias = "capod_entrypoint_11")]
pub fn main_set_dialog_participant_rotation<W: PodWorld>(
    world: &mut W,
    participant: i32,
    rotation: &Vec3,
) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_dialog_participant_rotation(world, camera, participant, rotation);
    }
}

/// G13. The side of the main camera's dialog (`capod_entrypoint_12`; nothing without a pod).
#[doc(alias = "capod_entrypoint_12")]
pub fn main_set_dialog_side<W: PodWorld>(world: &mut W, side: i32) {
    let camera = main_camera(world);
    if world.find_pod(camera) {
        set_dialog_side(world, camera, side);
    }
}

/// G14. Enters the main camera's pod with a node camera; false without a camera (`capod_entrypoint_13`).
#[doc(alias = "capod_entrypoint_13")]
pub fn main_enter_pod_with_node_camera<W: PodWorld>(
    world: &mut W,
    track: Option<MarkerId>,
    target: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> bool {
    match world.main_camera() {
        Some(camera) => enter_pod_with_node_camera(world, camera, track, target, node, flags),
        None => false,
    }
}

/// G15. Releases the main camera's pod, with `keep_view` as the two entry points choose (`capod_entrypoint_14` and `_22`:
/// 0, identical \[merged, PORTING_GUIDE §6.7\]; `_15`: 1); 0 without a camera. The callee's result passes in `$v0` \[D\].
#[doc(alias = "capod_entrypoint_14")]
#[doc(alias = "capod_entrypoint_22")]
#[doc(alias = "capod_entrypoint_15")]
pub fn main_release_pod<W: PodWorld>(world: &mut W, keep_view: bool) -> i32 {
    match world.main_camera() {
        Some(camera) => release_pod(world, camera, keep_view).0,
        None => 0,
    }
}

/// G16. Whether the main camera's node camera crosses its time this frame; false without a camera (`capod_entrypoint_16`).
#[doc(alias = "capod_entrypoint_16")]
pub fn main_node_camera_crosses_this_frame<W: PodWorld>(world: &mut W, time: f32) -> bool {
    match world.main_camera() {
        Some(camera) => node_camera_crosses_this_frame(world, camera, time),
        None => false,
    }
}

/// G17. Whether the main camera's node camera has passed the mark; false without a camera (`capod_entrypoint_17`).
#[doc(alias = "capod_entrypoint_17")]
pub fn main_node_camera_passed<W: PodWorld>(world: &mut W, mark: f32) -> bool {
    match world.main_camera() {
        Some(camera) => node_camera_passed(world, camera, mark),
        None => false,
    }
}

/// G18. The main camera's node camera's progress; 0 without a camera (`capod_entrypoint_18`).
#[doc(alias = "capod_entrypoint_18")]
pub fn main_node_camera_progress<W: PodWorld>(world: &mut W) -> f32 {
    match world.main_camera() {
        Some(camera) => node_camera_progress(world, camera),
        None => 0.0,
    }
}

/// G19. The point the main camera's node camera looks at (`capod_entrypoint_19`; nothing without a camera).
#[doc(alias = "capod_entrypoint_19")]
pub fn main_set_node_camera_look_point<W: PodWorld>(world: &mut W, point: &Vec3) {
    if let Some(camera) = world.main_camera() {
        set_node_camera_look_point(world, camera, point);
    }
}

/// G20. Starts a fixed camera on the main camera's pod; 0 without a camera (`capod_entrypoint_20`).
#[doc(alias = "capod_entrypoint_20")]
pub fn main_start_fixed_camera<W: PodWorld>(
    world: &mut W,
    track: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> i32 {
    match world.main_camera() {
        Some(camera) => start_fixed_camera(world, camera, track, node, flags).0,
        None => 0,
    }
}

/// G21. Enters the main camera's pod with a fixed camera; false without a camera (`capod_entrypoint_21`).
#[doc(alias = "capod_entrypoint_21")]
pub fn main_enter_pod_with_fixed_camera<W: PodWorld>(
    world: &mut W,
    track: Option<MarkerId>,
    target: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) -> bool {
    match world.main_camera() {
        Some(camera) => enter_pod_with_fixed_camera(world, camera, track, target, node, flags),
        None => false,
    }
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

    // ------------------------------------------------------------------------------------------ the world functions

    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;
    use crate::subsystems::camera::Cameras;
    use crate::subsystems::camera::clip_planes::ClipPlanes;
    use crate::subsystems::camera::controller::{Camera, CameraRequest};
    use crate::subsystems::camera::pod::node_cam::{NodeCamera, NodeCameraKind, NodeCameraState};
    use bt_render::gfx::split_screen::ViewHandle;

    /// A world that logs every call the pod makes outside itself and answers from its fields.
    struct World {
        cameras: Cameras,
        framework: Framework,
        log: Vec<String>,
        main: Option<CameraRef>,
        mode: ControllerMode,
        node_flags: SubCameraFlags,
        answer: i32,
        min_retraces: i32,
    }

    impl World {
        fn new() -> Self {
            let mut world = World {
                cameras: Cameras::default(),
                framework: Framework::default(),
                log: Vec::new(),
                main: Some(CameraRef(0)),
                mode: ControllerMode::DYNAMIC,
                node_flags: SubCameraFlags(0),
                answer: 0,
                min_retraces: 2,
            };
            world.cameras.views.slots[0].camera = Some(Box::new(Camera {
                view: ViewHandle(0),
                dynamic: None,
                fixed: None,
                underwater: None,
                clip: ClipPlanes::default(),
                pod: None,
                mode: ControllerMode::DYNAMIC,
                runs: false,
                updating_now: 0,
                player: PlayerSlot(0),
                request: CameraRequest::default(),
            }));
            world
        }

        fn with_pod(owner: PodOwner, camera: Option<PodCamera>) -> Self {
            let mut world = World::new();
            world.cameras.views.slots[0].camera.as_mut().unwrap().pod = Some(Box::new(Pod {
                owner,
                camera,
                saved_min_retraces: 2,
                field_of_view: 40.0,
                zoom: 1.0,
                saved_field_of_view: 60.0,
                saved_zoom: 2.0,
                ..Pod::default()
            }));
            world
        }

        fn say(&mut self, text: &str) {
            self.log.push(text.to_string());
        }
    }

    fn node_camera() -> NodeCamera {
        NodeCamera {
            spline: None,
            timed_spline: None,
            position: Vec3::default(),
            rotation: Vec3::default(),
            look_at: LookAt {
                target: TrackedMarker::none(),
                point: Vec3::default(),
                smoothing_started: 0,
            },
            anchor_position: Vec3::default(),
            anchor_rotation: Vec3::default(),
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

    impl CameraState for World {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the pod never reaches a kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the pod never reaches a kind")
        }
    }

    impl PodRootWorld for World {
        fn main_camera(&mut self) -> Option<CameraRef> {
            self.main
        }
        fn find_pod(&mut self, camera: CameraRef) -> bool {
            self.say("find_pod");
            has_pod(self, camera)
        }
        fn controller_mode(&mut self, _: CameraRef) -> ControllerMode {
            self.mode
        }
        fn set_controller_mode(&mut self, camera: CameraRef, mode: ControllerMode) {
            self.say(&format!("set_mode {}", mode.0));
            self.mode = mode;
            if mode == ControllerMode::POD {
                let pod = Pod {
                    saved_min_retraces: 2,
                    ..Pod::default()
                };
                controller_mut(self, camera).pod = Some(Box::new(pod));
            }
        }
        fn update_camera_now(&mut self, _: CameraRef) {
            self.say("update_camera_now");
        }
        fn apply_view_pose(&mut self, _: CameraRef, position: &Vec3, _: &Vec3) {
            self.say(&format!("pose {}", position.x));
        }
        fn reset_dynamic_behind_camera(&mut self, _: CameraRef) {
            self.say("behind_camera");
        }
        fn reset_dynamic_behind_player(&mut self, _: CameraRef) {
            self.say("behind_player");
        }
        fn pane_of_player(&mut self, _: PlayerSlot) -> i32 {
            7
        }
        fn leave_for_mode(&mut self, event: Message, argument: i32, _: PodReply) -> i32 {
            self.say(&format!("leave_for_mode {} {argument}", event.0));
            self.answer
        }
        fn set_reply_pointer(&mut self, _: PodReply) {
            self.say("reply_pointer");
        }
        fn send_message_to_marker(
            &mut self,
            marker: MarkerId,
            event: Message,
            argument: i32,
        ) -> i32 {
            self.say(&format!("send {} {} {argument}", marker.0, event.0));
            self.answer
        }
        fn current_map(&mut self) -> MapId {
            MapId(5)
        }
        fn start_cutscene(&mut self, map: MapId, cutscene: i32) {
            self.say(&format!("cutscene {} {cutscene}", map.0));
        }
        fn end_cutscene(&mut self) {
            self.say("end_cutscene");
        }
    }

    impl PodLensWorld for World {
        fn pane_field_of_view(&mut self, _: i32) -> f32 {
            60.0
        }
        fn pane_zoom(&mut self, _: i32) -> f32 {
            2.0
        }
        fn set_pane_field_of_view(&mut self, pane: i32, field_of_view: f32) {
            self.say(&format!("fov {pane} {field_of_view}"));
        }
        fn set_pane_zoom(&mut self, pane: i32, zoom: f32) {
            self.say(&format!("zoom {pane} {zoom}"));
        }
        fn start_letterbox_opening(&mut self, pane: i32, speed: i32) {
            self.say(&format!("letterbox_open {pane} {speed}"));
        }
        fn start_letterbox_closing(&mut self, pane: i32, speed: i32) {
            self.say(&format!("letterbox_close {pane} {speed}"));
        }
        fn min_retraces(&mut self) -> i32 {
            self.min_retraces
        }
        fn set_min_retraces(&mut self, retraces: i32) {
            self.say(&format!("retraces {retraces}"));
        }
    }

    impl PodPlayerWorld for World {
        fn set_control_lock(&mut self, player: PlayerSlot, lock: i32) {
            self.say(&format!("lock {} {lock}", player.0));
        }
        fn main_player_position(&mut self) -> Vec3 {
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn main_player_aim_offset(&mut self) -> Vec3 {
            Vec3::new(0.0, 10.0, 0.0)
        }
        fn marker_model_centre(&mut self, _: MarkerId) -> Vec3 {
            Vec3::new(5.0, 5.0, 5.0)
        }
    }

    impl PodSubCameraWorld for World {
        fn create_dialog_camera(&mut self) -> dialog::DialogCamera {
            self.say("create_dialog");
            dialog::DialogCamera::new()
        }
        fn free_dialog_camera(&mut self, _: CameraRef) {
            self.say("free_dialog");
        }
        fn create_node_camera(&mut self) -> node_cam::NodeCamera {
            self.say("create_node");
            node_camera()
        }
        fn free_node_camera(&mut self, _: CameraRef) {
            self.say("free_node");
        }
        fn create_fixed_camera(&mut self) -> fixed::PodFixedCamera {
            self.say("create_fixed");
            fixed::PodFixedCamera::new()
        }
        fn free_fixed_camera(&mut self, _: CameraRef) {
            self.say("free_fixed");
        }
        fn update_dialog_camera(&mut self, _: CameraRef) -> CameraStep {
            self.say("update_dialog");
            CameraStep(self.answer)
        }
        fn update_node_camera(&mut self, _: CameraRef) -> CameraStep {
            self.say("update_node");
            CameraStep(self.answer)
        }
        fn update_fixed_camera(&mut self, _: CameraRef) -> CameraStep {
            self.say("update_fixed");
            CameraStep(self.answer)
        }
        fn dialog_camera_block(&mut self, _: CameraRef) {
            self.say("dialog_block");
        }
        fn set_dialog_camera_shot(&mut self, _: CameraRef, shot: i32, mode: i32) {
            self.say(&format!("dialog_shot {shot} {mode}"));
        }
        fn set_dialog_participant_box(
            &mut self,
            _: CameraRef,
            participant: i32,
            bounds: &[f32; 4],
        ) {
            self.say(&format!("dialog_box {participant} {}", bounds[2]));
        }
        fn set_dialog_participant_position(
            &mut self,
            _: CameraRef,
            participant: i32,
            position: &Vec3,
        ) {
            self.say(&format!("dialog_position {participant} {}", position.x));
        }
        fn set_dialog_participant_rotation(
            &mut self,
            _: CameraRef,
            participant: i32,
            rotation: &Vec3,
        ) {
            self.say(&format!("dialog_rotation {participant} {}", rotation.y));
        }
        fn set_dialog_side(&mut self, _: CameraRef, side: i32) {
            self.say(&format!("dialog_side {side}"));
        }
        fn node_camera_block(&mut self, _: CameraRef) {
            self.say("node_block");
        }
        fn node_camera_flags(&mut self, _: CameraRef) -> SubCameraFlags {
            self.node_flags
        }
        fn set_node_camera_flags(&mut self, _: CameraRef, flags: SubCameraFlags) {
            self.say(&format!("node_flags {}", flags.0));
        }
        fn start_node_camera_at(&mut self, _: CameraRef, node: i16) {
            self.say(&format!("node_start {node}"));
        }
        fn track_node_camera_target(&mut self, _: CameraRef, target: MarkerId) {
            self.say(&format!("node_track {}", target.0));
        }
        fn node_camera_crosses(&mut self, _: CameraRef, time: f32) -> bool {
            self.say(&format!("node_crosses {time}"));
            true
        }
        fn node_camera_has_passed(&mut self, _: CameraRef, mark: f32) -> bool {
            self.say(&format!("node_passed {mark}"));
            false
        }
        fn node_camera_time(&mut self, _: CameraRef) -> f32 {
            self.say("node_time");
            0.25
        }
        fn set_node_camera_look_point(&mut self, _: CameraRef, point: &Vec3) {
            self.say(&format!("node_look {}", point.x));
        }
        fn fixed_camera_block(&mut self, _: CameraRef) {
            self.say("fixed_block");
        }
        fn set_fixed_camera_flags(&mut self, _: CameraRef, flags: SubCameraFlags) {
            self.say(&format!("fixed_flags {}", flags.0));
        }
        fn track_fixed_camera_target(&mut self, _: CameraRef, target: MarkerId) {
            self.say(&format!("fixed_track {}", target.0));
        }
        fn start_fixed_camera_at(&mut self, _: CameraRef, node: i16) {
            self.say(&format!("fixed_start {node}"));
        }
    }

    const CAMERA: CameraRef = CameraRef(0);

    fn has_pod<W: CameraState>(world: &W, camera: CameraRef) -> bool {
        world.cameras().views.slots[usize::from(camera.0)]
            .camera
            .as_deref()
            .is_some_and(|c| c.pod.is_some())
    }

    fn node_pod_world(flags: PodFlags) -> World {
        let mut world = World::with_pod(
            PodOwner::NODE_CAMERA,
            Some(PodCamera::Node(Box::new(node_camera()))),
        );
        pod_mut(&mut world, CAMERA).flags = flags;
        world
    }

    #[test]
    fn creation_keeps_the_lens_and_pacing_of_the_moment() {
        let mut world = World::new();
        let pod = create_pod(&mut world, PlayerSlot(2));
        assert_eq!(world.log, [] as [String; 0]);
        assert_eq!(pod.camera_kind(), PodCameraKind::NONE);
        assert_eq!(pod.target, TrackedMarker::none());
        assert_eq!((pod.field_of_view, pod.zoom), (40.0, 1.0));
        assert_eq!((pod.saved_field_of_view, pod.saved_zoom), (60.0, 2.0));
        assert_eq!(pod.saved_min_retraces, 2);
        assert_eq!(pod.player, PlayerSlot(2));
    }

    #[test]
    fn a_node_camera_that_ends_leaves_the_pod_through_the_event_chain() {
        let mut world = node_pod_world(PodFlags(0));
        let step = send_pod_event(&mut world, CAMERA, Message::SHOT_END, 0, PodReply::None);
        assert_eq!(step, CameraStep::POD_LEFT);
        // The letterbox was off: no call for it.
        assert_eq!(
            world.log,
            [
                "node_block",
                "find_pod",
                "free_node",
                "fov 7 60",
                "zoom 7 2",
                "retraces 2",
                "set_mode 2",
                "update_camera_now",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn holding_at_the_end_keeps_the_pod() {
        let mut world = node_pod_world(PodFlags(0));
        world.node_flags =
            SubCameraFlags(PodFlags::HOLD_AT_END.0 as i16 | PodFlags::END_CUTSCENE.0 as i16);
        let step = send_pod_event(&mut world, CAMERA, Message::SHOT_END, 0, PodReply::None);
        assert_eq!(step, CameraStep::RUNNING);
        assert_eq!(world.log, ["node_block", "end_cutscene"].map(String::from));
        assert!(has_pod(&world, CAMERA));
    }

    #[test]
    fn other_events_are_not_handled_by_the_node_camera() {
        let mut world = node_pod_world(PodFlags(0));
        let step = pass_event_to_camera(&mut world, CAMERA, Message(4), 0, PodReply::None);
        assert_eq!(step, CameraStep::NOT_HANDLED);
    }

    #[test]
    fn the_dialogs_owner_answers_for_the_pod() {
        let mut world = World::with_pod(
            PodOwner::DIALOG,
            Some(PodCamera::Dialog(Box::new(dialog::DialogCamera::new()))),
        );
        world.answer = 9;
        let step = pass_event_to_camera(&mut world, CAMERA, Message(3), 4, PodReply::None);
        assert_eq!(step, CameraStep(9));
        assert_eq!(world.log, ["leave_for_mode 3 4"].map(String::from));
    }

    #[test]
    fn a_target_that_answers_four_or_five_ends_the_event() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        world
            .framework
            .markers
            .get_mut(MarkerId(9))
            .stamp
            .set_number(33);
        world.framework.markers.get_mut(MarkerId(9)).flags = 1;
        set_pod_target(&mut world, CAMERA, MarkerId(9));
        for answer in [4, 5] {
            world.answer = answer;
            world.log.clear();
            let step = send_pod_event(&mut world, CAMERA, Message(1), 2, PodReply::None);
            assert_eq!(step, CameraStep(answer));
            assert_eq!(world.log, ["reply_pointer", "send 9 1 2"].map(String::from));
        }
        // Another answer goes on to the camera: no sub-camera, owner none.
        world.answer = 0;
        let step = send_pod_event(&mut world, CAMERA, Message(1), 2, PodReply::None);
        assert_eq!(step, CameraStep::NOT_HANDLED);
    }

    #[test]
    fn a_target_without_an_actor_is_not_handled_and_is_not_asked() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        world
            .framework
            .markers
            .get_mut(MarkerId(9))
            .stamp
            .set_number(33);
        set_pod_target(&mut world, CAMERA, MarkerId(9));
        assert_eq!(
            send_pod_event(&mut world, CAMERA, Message(1), 0, PodReply::None),
            CameraStep::NOT_HANDLED
        );
        assert_eq!(
            message_pod_target(&mut world, CAMERA, Message(1), 0, PodReply::None),
            -1
        );
        assert!(world.log.is_empty());
    }

    #[test]
    fn a_target_that_changed_its_number_is_gone() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        world
            .framework
            .markers
            .get_mut(MarkerId(9))
            .stamp
            .set_number(33);
        world.framework.markers.get_mut(MarkerId(9)).flags = 1;
        set_pod_target(&mut world, CAMERA, MarkerId(9));
        world
            .framework
            .markers
            .get_mut(MarkerId(9))
            .stamp
            .set_number(34);
        assert_eq!(
            message_pod_target(&mut world, CAMERA, Message(1), 0, PodReply::None),
            -1
        );
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_sub_camera_is_replaced_and_freed_by_kind() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        set_pod_camera_kind(&mut world, CAMERA, PodCameraKind::DIALOG);
        set_pod_camera_kind(&mut world, CAMERA, PodCameraKind::FIXED);
        set_pod_camera_kind(&mut world, CAMERA, PodCameraKind::NONE);
        assert_eq!(
            world.log,
            ["create_dialog", "free_dialog", "create_fixed", "free_fixed"].map(String::from)
        );
        assert_eq!(pod(&world, CAMERA).camera_kind(), PodCameraKind::NONE);
    }

    #[test]
    #[should_panic(expected = "pod: camera kind outside 0 to 3")]
    fn a_camera_kind_outside_the_set_panics() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        set_pod_camera_kind(&mut world, CAMERA, PodCameraKind(4));
    }

    #[test]
    #[should_panic(expected = "pod: the camera has no pod")]
    fn a_camera_without_a_pod_panics() {
        let mut world = World::new();
        let _ = pod_mut(&mut world, CAMERA);
    }

    #[test]
    #[should_panic(expected = "pod: the sub-camera is not the one the entry expects")]
    fn the_dialog_entries_need_the_dialog_camera() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        set_dialog_side(&mut world, CAMERA, 1);
    }

    #[test]
    #[should_panic(expected = "pod: main player without a camera")]
    fn the_facades_that_do_not_test_the_main_camera_panic_without_one() {
        let mut world = World::new();
        world.main = None;
        main_set_pod_pose(&mut world, &Vec3::default(), &Vec3::default());
    }

    #[test]
    fn the_facades_that_test_the_main_camera_answer_without_one() {
        let mut world = World::new();
        world.main = None;
        assert!(!main_enter_pod(
            &mut world,
            None,
            PodOwner::DIALOG,
            PodFlags(0)
        ));
        assert_eq!(main_leave_pod(&mut world, false), 0);
        assert_eq!(main_pod_owner(&mut world), -1);
        assert_eq!(main_release_pod(&mut world, true), 0);
        assert!(!main_node_camera_passed(&mut world, 1.0));
        assert_eq!(main_node_camera_progress(&mut world), 0.0);
        assert!(world.log.is_empty());
    }

    #[test]
    fn entering_makes_the_pod_and_applies_the_flags() {
        let mut world = World::new();
        let flags = PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::PACE_20_FPS.0);
        assert!(enter_pod(&mut world, CAMERA, None, PodOwner::DIALOG, flags));
        assert_eq!(
            world.log,
            [
                "set_mode 8",
                "find_pod",
                "lock 0 2",
                "retraces 3",
                "letterbox_open 7 2",
                "cutscene 5 121",
            ]
            .map(String::from)
        );
        assert_eq!(pod(&world, CAMERA).owner, PodOwner::DIALOG);
        assert_eq!(pod(&world, CAMERA).flags, flags);
        // A second call finds the camera in the pod already.
        world.mode = ControllerMode::POD;
        assert!(!enter_pod(
            &mut world,
            CAMERA,
            None,
            PodOwner::DIALOG,
            flags
        ));
    }

    #[test]
    fn the_node_camera_entry_starts_the_camera_at_the_node() {
        let mut world = World::new();
        let entered = enter_pod_with_node_camera(
            &mut world,
            CAMERA,
            Some(MarkerId(4)),
            None,
            12,
            PodFlags(PodFlags::NO_SKIP.0),
        );
        assert!(entered);
        assert_eq!(pod(&world, CAMERA).owner, PodOwner::NODE_CAMERA);
        assert_eq!(pod(&world, CAMERA).camera_kind(), PodCameraKind::NODE);
        let tail: Vec<&str> = world
            .log
            .iter()
            .map(String::as_str)
            .skip_while(|s| *s != "create_node")
            .collect();
        assert_eq!(
            tail,
            [
                "create_node",
                "node_block",
                "node_track 4",
                "node_flags 2048",
                "node_start 12",
                "update_camera_now"
            ]
        );
    }

    #[test]
    fn the_fixed_camera_entry_has_the_fixed_owner_and_no_update_on_start() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        let step = start_fixed_camera(&mut world, CAMERA, None, 3, PodFlags(0));
        assert_eq!(step, CameraStep::POD_LEFT);
        assert!(!world.log.contains(&"update_camera_now".to_string()));
        world.mode = ControllerMode::DYNAMIC;
        let mut world = World::new();
        assert!(enter_pod_with_fixed_camera(
            &mut world,
            CAMERA,
            None,
            Some(MarkerId(1)),
            3,
            PodFlags(0)
        ));
        assert_eq!(pod(&world, CAMERA).owner, PodOwner::FIXED_CAMERA);
        assert_eq!(pod(&world, CAMERA).target.marker, Some(MarkerId(1)));
    }

    #[test]
    fn leaving_resets_by_the_flag_and_updates_the_camera_unless_the_view_is_kept() {
        for (flags, reset) in [
            (PodFlags::RESET_BEHIND_CAMERA, Some("behind_camera")),
            (PodFlags::RESET_BEHIND_PLAYER, Some("behind_player")),
            (PodFlags(0), None),
        ] {
            let mut world = node_pod_world(flags);
            assert_eq!(leave_pod(&mut world, CAMERA, false), CameraStep::POD_LEFT);
            assert_eq!(
                world.log.iter().any(|s| s == "behind_camera"),
                reset == Some("behind_camera")
            );
            assert_eq!(
                world.log.iter().any(|s| s == "behind_player"),
                reset == Some("behind_player")
            );
            assert_eq!(
                world.log.last().map(String::as_str),
                Some("update_camera_now")
            );
        }
        let mut world = node_pod_world(PodFlags(0));
        leave_pod(&mut world, CAMERA, true);
        assert!(
            !world
                .log
                .iter()
                .any(|s| s == "update_camera_now" || s.starts_with("fov"))
        );
        assert!(pod(&world, CAMERA).flags.any(PodFlags::KEEP_VIEW));
    }

    #[test]
    fn releasing_sets_the_dynamic_mode_again() {
        let mut world = node_pod_world(PodFlags(0));
        assert_eq!(release_pod(&mut world, CAMERA, false), CameraStep::POD_LEFT);
        let modes: Vec<&str> = world
            .log
            .iter()
            .map(String::as_str)
            .filter(|s| s.starts_with("set_mode"))
            .collect();
        assert_eq!(modes, ["set_mode 2", "set_mode 2"]);
    }

    #[test]
    fn freeing_the_pod_hands_it_back_released() {
        let mut world = node_pod_world(PodFlags(PodFlags::FREEZE_PLAYER.0));
        {
            let pod = pod_mut(&mut world, CAMERA);
            pod.letterbox = 1;
            pod.player_frozen = 1;
            pod.skip_hooked = 1;
        }
        let freed = free_pod(&mut world, CAMERA);
        assert_eq!(freed.camera_kind(), PodCameraKind::NONE);
        assert_eq!(freed.letterbox, 0);
        assert_eq!(freed.skip_hooked, 0);
        assert!(!has_pod(&world, CAMERA));
        assert_eq!(
            world.log,
            [
                "free_node",
                "letterbox_close 7 2",
                "fov 7 60",
                "zoom 7 2",
                "retraces 2",
                "end_cutscene"
            ]
            .map(String::from)
        );
    }

    #[test]
    fn the_frame_applies_the_pose_and_lens_unless_the_pod_was_left() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        {
            let pod = pod_mut(&mut world, CAMERA);
            pod.set_pose(&Vec3::new(8.0, 0.0, 0.0), &Vec3::default());
            pod.set_field_of_view(40.0);
            pod.set_zoom(1.5);
        }
        update_pod(&mut world, CAMERA);
        assert_eq!(
            world.log,
            ["pose 8", "fov 7 40", "zoom 7 1.5"].map(String::from)
        );
        // A zoom of 1 or another field of view hands the pane the zoom 1.
        world.log.clear();
        pod_mut(&mut world, CAMERA).set_field_of_view(50.0);
        update_pod(&mut world, CAMERA);
        assert_eq!(
            world.log,
            ["pose 8", "fov 7 50", "zoom 7 1"].map(String::from)
        );
        // A zoom of 2 at the field of view 40 passes through; a zoom of 1 hands the pane the 1.
        for (zoom, shown) in [(2.0, "2"), (1.0, "1")] {
            world.log.clear();
            let pod = pod_mut(&mut world, CAMERA);
            pod.set_field_of_view(40.0);
            pod.set_zoom(zoom);
            update_pod(&mut world, CAMERA);
            assert_eq!(
                world.log,
                [
                    "pose 8".to_string(),
                    "fov 7 40".to_string(),
                    format!("zoom 7 {shown}")
                ]
            );
        }
        // A sub-camera that left the pod ends the frame.
        let mut world = World::with_pod(
            PodOwner::NONE,
            Some(PodCamera::Dialog(Box::new(dialog::DialogCamera::new()))),
        );
        world.answer = 4;
        pod_mut(&mut world, CAMERA).set_pose(&Vec3::default(), &Vec3::default());
        update_pod(&mut world, CAMERA);
        assert_eq!(world.log, ["update_dialog"].map(String::from));
    }

    #[test]
    fn the_flags_choose_freeze_pacing_and_letterbox() {
        let mut world = World::with_pod(PodOwner::NONE, None);
        pod_mut(&mut world, CAMERA).saved_min_retraces = 6;
        apply_pod_flags(
            &mut world,
            CAMERA,
            PodFlags(PodFlags::PACE_15_FPS.0 | PodFlags::LETTERBOX_IN_AT_ONCE.0),
        );
        assert_eq!(
            world.log,
            ["retraces 4", "letterbox_open 7 0"].map(String::from)
        );
        world.log.clear();
        pod_mut(&mut world, CAMERA).letterbox = 1;
        apply_pod_flags(
            &mut world,
            CAMERA,
            PodFlags(
                PodFlags::PACE_20_FPS.0 | PodFlags::NO_LETTERBOX.0 | PodFlags::FREEZE_PLAYER.0,
            ),
        );
        assert_eq!(
            world.log,
            ["lock 0 2", "retraces 3", "letterbox_close 7 2"].map(String::from)
        );
    }

    #[test]
    fn the_dialog_forwarders_look_the_block_up_first() {
        let mut world = World::with_pod(
            PodOwner::NONE,
            Some(PodCamera::Dialog(Box::new(dialog::DialogCamera::new()))),
        );
        set_dialog_shot(&mut world, CAMERA, 3, 4);
        set_dialog_participant_box(&mut world, CAMERA, 1, &[0.0, 0.0, 2.0, 0.0]);
        set_dialog_participant_position(&mut world, CAMERA, 2, &Vec3::new(6.0, 0.0, 0.0));
        set_dialog_participant_rotation(&mut world, CAMERA, 3, &Vec3::new(0.0, 7.0, 0.0));
        set_dialog_side(&mut world, CAMERA, 1);
        assert_eq!(
            world.log,
            [
                "find_pod",
                "dialog_block",
                "dialog_shot 3 4",
                "dialog_block",
                "dialog_box 1 2",
                "dialog_block",
                "dialog_position 2 6",
                "dialog_block",
                "dialog_rotation 3 7",
                "dialog_block",
                "dialog_side 1",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn the_node_camera_queries_look_the_block_up_first() {
        let mut world = World::with_pod(
            PodOwner::NONE,
            Some(PodCamera::Node(Box::new(node_camera()))),
        );
        assert!(node_camera_crosses_this_frame(&mut world, CAMERA, 0.5));
        assert!(!node_camera_passed(&mut world, CAMERA, 0.75));
        assert_eq!(node_camera_progress(&mut world, CAMERA), 0.25);
        set_node_camera_look_point(&mut world, CAMERA, &Vec3::new(9.0, 0.0, 0.0));
        assert_eq!(
            world.log,
            [
                "find_pod",
                "node_block",
                "node_crosses 0.5",
                "find_pod",
                "node_block",
                "node_passed 0.75",
                "find_pod",
                "node_block",
                "node_time",
                "find_pod",
                "node_block",
                "node_look 9",
            ]
            .map(String::from)
        );
    }

    #[test]
    fn the_owner_is_minus_one_without_a_pod() {
        let mut world = World::new();
        assert_eq!(pod_owner(&mut world, CAMERA), -1);
        let mut world = World::with_pod(PodOwner::FIXED_CAMERA, None);
        assert_eq!(pod_owner(&mut world, CAMERA), 0xB);
    }

    #[test]
    fn the_look_at_of_the_player_adds_the_aim_offset_and_smooths_once_started() {
        let mut world = World::new();
        let mut look = LookAt {
            target: TrackedMarker::none(),
            point: Vec3::default(),
            smoothing_started: 0,
        };
        let flags =
            SubCameraFlags((PodFlags::LOOK_AT_PLAYER.0 | PodFlags::SMOOTH_LOOK_AT.0) as i16);
        assert!(update_look_at(&mut world, &mut look, flags));
        assert_eq!(look.point, Vec3::new(1.0, 12.0, 3.0));
        assert_eq!(look.smoothing_started, 1);
        assert!(update_look_at(&mut world, &mut look, flags));
        assert_eq!(look.point, Vec3::new(1.0, 12.0, 3.0));
    }

    #[test]
    fn the_look_at_of_a_marker_copies_the_centre_once_and_smooths_afterwards() {
        let mut world = World::new();
        world
            .framework
            .markers
            .get_mut(MarkerId(9))
            .stamp
            .set_number(33);
        let mut look = LookAt {
            target: TrackedMarker::none(),
            point: Vec3::default(),
            smoothing_started: 0,
        };
        track(&world, &mut look.target, MarkerId(9));
        let flags = SubCameraFlags((PodFlags::TRACK_TARGET.0 | PodFlags::SMOOTH_LOOK_AT.0) as i16);
        assert!(update_look_at(&mut world, &mut look, flags));
        assert_eq!(look.point, Vec3::new(5.0, 5.0, 5.0));
        assert_eq!(look.smoothing_started, 1);
        look.point = Vec3::default();
        assert!(update_look_at(&mut world, &mut look, flags));
        assert_eq!(look.point, Vec3::new(1.5, 1.5, 1.5));
    }
}
