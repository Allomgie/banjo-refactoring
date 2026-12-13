//! `subsystems::dialog::camera` (TU `overlays/gc/dialog/camera.c`, overlay `gcdialogcamera`): the dialog's camera. It
//! decodes a shot code into a shot and its variant, frames the speaking actor by its radius (unless the actor aims the
//! camera itself) and the player by the framing of the player's form, and drives the camera pod when the speaker
//! changes. It is a leaf of the conversation (the camera command of [`exec`](super::exec), the root's shot switch) and a
//! service to many kinds. It keeps no state of its own and reads one ROM table.
//!
//! # What is ported
//!
//! All nineteen functions of the TU (plan `l3/camera.md`, F1 to F13), under the plan's names. The pod is reached through
//! [`DialogCameraPod`] (the eleven methods of [`CameraWorld`] it calls, under 4d-0's names), the conversation through
//! [`DialogState`], the owner's id through [`MarkerQuery`], and the rest of the original's callees through
//! [`DialogCameraServices`], one method per callee.
//!
//! # Equivalence decisions
//!
//! - **`func_8080003C_gcdialogcamera`** is [`marker_has_id`], a copy of the root's `owner_matches` kept in the leaf (the
//!   overlay has its own); [`switch_dialog_shot`] calls it.
//! - **The actor of the pod calls** (`func_80106790`) is asked for in the original with the marker that is still in the
//!   argument register (the callers pass it on); the port passes the marker as an argument (`DialogCameraServices::dialog_actor_bounds` and
//!   `dialog_actor_pose` are one call each, as in the original).
//! - **The table** `D_808007C0` (21 rows of four floats) is the world's ([`DialogCameraData`]); no value of it is in this
//!   file.
//! - **No result of the pod** is returned by [`set_shot_scaled`], [`set_shot_position`], [`set_shot_direction`]: the
//!   original returns whatever the pod's setter left in its result register (`ep4` and `ep5` have no `return`), no caller
//!   reads it (\[D\]), and the setters of [`CameraWorld`] answer nothing.
//! - **The owner** of the conversation may be none: the shot functions then panic where the original reads address 0
//!   (glitch candidates, below).
//!
//! # Glitch candidates
//!
//! - [`framing_for_player`] with a medium class outside 0 to 2 (for the forms that test it): the original reads its row
//!   index from a stack slot it never wrote. Panic "dialog framing with an undefined row".
//! - A row beyond the table's rows (a malformed table): "dialog framing beside the table".
//! - [`switch_dialog_shot`], [`show_shot`], [`aim_at`] and the frame functions for a conversation without an owner:
//!   "dialog camera without a speaker" (the original asks `func_80106790` for the actor of address 0), and
//!   "dialog camera owner is missing" where the owner's id is not -1 (the original reads the id at address 0x12).

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::PlayerSlot;
#[cfg(doc)]
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::camera::pod::{PodCameraKind, PodReply};
use crate::subsystems::dialog::{DialogState, MarkerQuery, ShotCode};
use bt_core::math::vec3::Vec3;

/// The pod's message that asks the target to frame the shot (0x57) \[F13\].
pub const FRAME_SHOT_MESSAGE: Message = Message(0x57);
/// The message that asks an actor whether it aims the camera itself (0x52): a positive answer keeps the framing from
/// the radius away \[F6\].
pub const AIM_YOURSELF_MESSAGE: Message = Message(0x52);

/// The mode of the pod's dialog (`_capod_entrypoint_2`'s kind argument).
const POD_DIALOG_MODE: i32 = 6;
/// The pod's owner of no camera.
const POD_OWNER_NONE: i32 = -1;
/// The mode the pod's event `ep1` leaves for.
const LEAVE_MODE: i32 = 0x58;
/// The pod flag set for the shot 7 (a word of the pod's flags).
const POD_FLAG_SHOT_7: u32 = 0x200;
/// The shot of the dialog camera's mode that shows two persons (the shot 7).
const SHOT_SEVEN: i32 = 7;

/// T2 \[fixed\]. A shot and its variant: the two words the pod takes. [`decode`](ShotCode::decode) gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Shot {
    /// The shot.
    pub shot: i32,
    /// The variant: 0, 1 or 0x32.
    pub variant: i32,
}

/// T3 \[fixed R-1.10\]. `D_808007C0` (21 rows of four floats): the framing of the player's forms, read from the ROM by
/// `bt_game`'s loader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogCameraTables {
    /// The rows.
    pub framings: Vec<[f32; 4]>,
}

/// The table the world holds beside its state.
pub trait DialogCameraData {
    /// `D_808007C0`.
    fn dialog_camera_tables(&self) -> &DialogCameraTables;
}

/// What the dialog camera needs of the world besides the pod, the conversation and the owner's id: one method per
/// original callee (the oracle stubs each). `func_80106790` is asked for the actor of a marker.
pub trait DialogCameraServices {
    /// `func_80106790`, then the actor's bounding word (+0x68, a `u16`) and its scale (+0x38).
    fn dialog_actor_bounds(&mut self, marker: MarkerId) -> (u16, f32);
    /// `func_80106790`, then the actor's position (+0x04) and rotation (+0x44).
    fn dialog_actor_pose(&mut self, marker: MarkerId) -> (Vec3, Vec3);
    /// `func_8010114C`: a message to the actor of a marker; its answer.
    fn send_actor_message(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_800F54E4`: the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`: where a player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5DC8`: the ideal rotation of a player.
    fn player_facing(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F543C`: the mask bit of the player's form.
    fn player_form_mask(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F7058`: whether the player wears shoes.
    fn player_wears_shoes(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5D18`: the player's class of medium (0 to 2).
    fn player_medium_class(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F6720`: whether the player is in the first-person family of states.
    fn player_in_first_person_family(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F67EC`: whether the player's state has the trait 0x200.
    fn player_in_state_traits_200(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5C44`: the snowball's size.
    fn player_snowball_size(&mut self, player: PlayerSlot) -> f32;
}

/// The pod's calls of the dialog camera: the methods of [`CameraWorld`] (4d-0's names), which the concrete world forwards
/// to the pod's functions; a trait of its own because [`CameraWorld`] has over a hundred required methods.
pub trait DialogCameraPod {
    /// `_ncpoddialog_entrypoint_11`. Whether a dialog shot and mode match a query.
    fn dialog_shot_matches(&mut self, shot: i32, mode: i32, query: i32) -> bool;
    /// `_capod_entrypoint_2`. Puts the main player's camera into the pod mode; `false` if it is in it already.
    fn enter_pod(&mut self, target: i32, kind: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_3`. Leaves the pod mode.
    fn leave_pod(&mut self, keep: bool) -> i32;
    /// `_capod_entrypoint_4`. The pod's owner; -1 without a pod.
    fn main_pod_owner(&mut self) -> i32;
    /// `_capod_entrypoint_5`. Stores the pod's flags.
    fn set_pod_flags(&mut self, flags: u32);
    /// `_capod_entrypoint_8`. Replaces the pod's sub-camera by one of a kind.
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_capod_entrypoint_0`. Sends a message to the pod's target actor; -1 without one.
    fn message_pod_target(&mut self, message: Message, argument: i32, reply: PodReply) -> i32;
    /// `_capod_entrypoint_7`. Stores the dialog camera's shot and its mode.
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_9`. Stores a dialog participant's box.
    fn main_set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 4]);
    /// `_capod_entrypoint_10`. Stores a dialog participant's position.
    fn main_set_dialog_participant_position(&mut self, participant: i32, position: &Vec3);
    /// `_capod_entrypoint_11`. Stores a dialog participant's rotation.
    fn main_set_dialog_participant_rotation(&mut self, participant: i32, rotation: &Vec3);
}

/// Everything the dialog camera calls.
pub trait DialogCameraBounds:
    DialogCameraPod + DialogState + MarkerQuery + DialogCameraServices + DialogCameraData
{
}

impl<W> DialogCameraBounds for W where
    W: DialogCameraPod + DialogState + MarkerQuery + DialogCameraServices + DialogCameraData
{
}

impl ShotCode {
    /// F1 \[fixed; O6: returned\]. `func_80800000_gcdialogcamera`: splits a shot code. Below 50 the code is the shot; from
    /// 100 the shot is the code minus 100 with the variant 1; between, the code minus 50 with the variant 0x32.
    #[doc(alias = "func_80800000_gcdialogcamera")]
    pub fn decode(self) -> Shot {
        let code = self.0;
        if code < 0x32 {
            Shot {
                shot: code,
                variant: 0,
            }
        } else if code >= 0x64 {
            Shot {
                shot: code - 0x64,
                variant: 1,
            }
        } else {
            Shot {
                shot: code - 0x32,
                variant: 0x32,
            }
        }
    }
}

/// F3. `gcdialogcamera_entrypoint_0`: whether the pod's dialog camera does not take this shot (1 minus the pod's answer).
#[doc(alias = "gcdialogcamera_entrypoint_0")]
pub fn dialog_camera_takes<W: DialogCameraBounds>(world: &mut W, shot: Shot) -> bool {
    !world.dialog_shot_matches(shot.shot, shot.variant, 0)
}

/// F4. `gcdialogcamera_entrypoint_1`: for the mode 0x58, 4 after leaving the pod when the shot is the pod's, else 3; 0 for
/// another mode. The pod's owner 6 calls it.
#[doc(alias = "gcdialogcamera_entrypoint_1")]
pub fn leave_for_mode<W: DialogCameraBounds>(world: &mut W, mode: i32, code: ShotCode) -> i32 {
    if mode != LEAVE_MODE {
        return 0;
    }
    let shot = code.decode();
    if world.dialog_shot_matches(shot.shot, shot.variant, 0) {
        world.leave_pod(false);
        4
    } else {
        3
    }
}

/// F5. `gcdialogcamera_entrypoint_2`: the conversation's camera after a pod change: for the owner 6 the pod's shot 0 with
/// the variant 0x64, for any other owner but -1 and 1 the message 0x57 to the pod's target. No caller in the game.
#[doc(alias = "gcdialogcamera_entrypoint_2")]
pub fn refresh_dialog_camera<W: DialogCameraBounds>(world: &mut W) {
    let state = world.main_pod_owner();
    if state == POD_OWNER_NONE || state == 1 {
        return;
    }
    if state == POD_DIALOG_MODE {
        world.main_set_dialog_shot(0, 0x64);
        return;
    }
    let reply = owner_reply(world);
    world.message_pod_target(FRAME_SHOT_MESSAGE, 0x10000, reply);
}

/// What a pod message hands the receiver: the conversation's marker, or nothing.
fn owner_reply<W: DialogState>(world: &W) -> PodReply {
    world
        .dialog()
        .conversation
        .owner
        .map_or(PodReply::None, PodReply::Marker)
}

/// The marker the original gives to the actor lookup.
fn speaker(owner: Option<MarkerId>) -> MarkerId {
    owner.expect("dialog camera without a speaker")
}

/// F6. `func_8080015C_gcdialogcamera`: frames the actor of a marker by its radius: the bounding word times the scale,
/// three times, then half of it, as the pod's box of participant 0.
#[doc(alias = "func_8080015C_gcdialogcamera")]
pub fn frame_by_radius<W: DialogCameraBounds>(world: &mut W, actor: MarkerId) {
    let (bounds, scale) = world.dialog_actor_bounds(actor);
    let radius = f32::from(bounds) * scale;
    world.main_set_dialog_participant_box(0, &[radius, radius, radius, radius * 0.5]);
}

/// F6. `func_8080026C_gcdialogcamera`: frames the actor by its radius unless it answers the message 0x52 positively
/// (it aims the camera itself).
#[doc(alias = "func_8080026C_gcdialogcamera")]
pub fn frame_actor<W: DialogCameraBounds>(world: &mut W, actor: MarkerId) {
    if world.send_actor_message(actor, AIM_YOURSELF_MESSAGE, 0) <= 0 {
        frame_by_radius(world, actor);
    }
}

/// F7 \[O13: the pod's result is not kept\]. `gcdialogcamera_entrypoint_3`: the pod's box of participant 0 from a framing
/// scaled by `scale`, each of the four values in turn.
#[doc(alias = "gcdialogcamera_entrypoint_3")]
pub fn set_shot_scaled<W: DialogCameraBounds>(world: &mut W, framing: &[f32; 4], scale: f32) {
    let scaled = framing.map(|value| value * scale);
    world.main_set_dialog_participant_box(0, &scaled);
}

/// F7. `gcdialogcamera_entrypoint_4`: the position of participant 0.
#[doc(alias = "gcdialogcamera_entrypoint_4")]
pub fn set_shot_position<W: DialogCameraBounds>(world: &mut W, position: &Vec3) {
    world.main_set_dialog_participant_position(0, position);
}

/// F7. `gcdialogcamera_entrypoint_5`: the rotation of participant 0.
#[doc(alias = "gcdialogcamera_entrypoint_5")]
pub fn set_shot_direction<W: DialogCameraBounds>(world: &mut W, direction: &Vec3) {
    world.main_set_dialog_participant_rotation(0, direction);
}

/// F8. `func_808002A4_gcdialogcamera`: the position and rotation of the actor of a marker as the pod's participant 0.
#[doc(alias = "func_808002A4_gcdialogcamera")]
pub fn place_at_actor<W: DialogCameraBounds>(world: &mut W, actor: MarkerId) {
    let (position, rotation) = world.dialog_actor_pose(actor);
    world.main_set_dialog_participant_position(0, &position);
    world.main_set_dialog_participant_rotation(0, &rotation);
}

/// F8. `gcdialogcamera_entrypoint_6`: aims the pod at an actor: its place, then its framing.
#[doc(alias = "gcdialogcamera_entrypoint_6")]
pub fn aim_at<W: DialogCameraBounds>(world: &mut W, actor: MarkerId) {
    place_at_actor(world, actor);
    frame_actor(world, actor);
}

/// The row of the player forms that stand on the ground or swim (the medium class decides).
fn medium_row<W: DialogCameraBounds>(world: &mut W, player: PlayerSlot) -> usize {
    match world.player_medium_class(player) {
        0 if world.player_in_first_person_family(player) => 0xC,
        0 => 1,
        1 => 7,
        2 => 8,
        _ => panic!("dialog framing with an undefined row"),
    }
}

/// F9 \[O6: returned\]. `gcdialogcamera_entrypoint_7`: the framing of the player's form, a row of the table, scaled by
/// the snowball's size for the snowball form and by 1 otherwise.
///
/// # Panics
///
/// "dialog framing with an undefined row" for a medium class beyond 2 (the original reads a stack slot it never wrote),
/// "dialog framing beside the table" for a table with fewer rows than the form's.
#[doc(alias = "gcdialogcamera_entrypoint_7")]
pub fn framing_for_player<W: DialogCameraBounds>(world: &mut W, player: PlayerSlot) -> [f32; 4] {
    let mask = world.player_form_mask(player);
    let mut scale = 1.0f32;
    let row = if mask == 1 && world.player_wears_shoes(player) {
        0x10
    } else {
        match mask {
            1 | 0x200 => medium_row(world, player),
            0x80 => 2,
            0x8000 => 3,
            0x4000 => 4,
            0x400 if world.player_in_state_traits_200(player) => 0x11,
            0x400 => 5,
            0x1000 => 6,
            0x40 => 9,
            0x20 => 0xA,
            0x100 => 0xB,
            0x20000 => 0xD,
            0x800 => 0xE,
            0x10000 => 0xF,
            2 => {
                scale = world.player_snowball_size(player);
                0x12
            }
            0x2000 => 0x13,
            0x40000 => 0x14,
            _ => 0,
        }
    };
    let framing = world
        .dialog_camera_tables()
        .framings
        .get(row)
        .expect("dialog framing beside the table");
    framing.map(|value| value * scale)
}

/// F10. `func_8080030C_gcdialogcamera`: the main player's position and facing as the pod's participant 1.
#[doc(alias = "func_8080030C_gcdialogcamera")]
pub fn place_from_player<W: DialogCameraBounds>(world: &mut W) {
    let player = world.main_player();
    let position = world.player_position(player);
    let facing = world.player_facing(player);
    world.main_set_dialog_participant_position(1, &position);
    world.main_set_dialog_participant_rotation(1, &facing);
}

/// F10. `func_808005C0_gcdialogcamera`: the framing of the main player's form as the pod's box of participant 1.
#[doc(alias = "func_808005C0_gcdialogcamera")]
pub fn frame_player<W: DialogCameraBounds>(world: &mut W) {
    let player = world.main_player();
    let framing = framing_for_player(world, player);
    world.main_set_dialog_participant_box(1, &framing);
}

/// F10. `gcdialogcamera_entrypoint_8`: participant 1 from the main player: its place, then its framing.
#[doc(alias = "gcdialogcamera_entrypoint_8")]
pub fn place_at_player<W: DialogCameraBounds>(world: &mut W) {
    place_from_player(world);
    frame_player(world);
}

/// F11. `func_80800620_gcdialogcamera`: puts the pod into its dialog mode with the flags and gives it the dialog's
/// sub-camera; `true` if it entered.
#[doc(alias = "func_80800620_gcdialogcamera")]
pub fn enter_dialog_pod<W: DialogCameraBounds>(world: &mut W, flags: u32) -> bool {
    if world.enter_pod(0, POD_DIALOG_MODE, flags) {
        world.main_set_pod_camera_kind(PodCameraKind::DIALOG);
        true
    } else {
        false
    }
}

/// F12. `gcdialogcamera_entrypoint_9`: aims at the actor and at the main player, flags the pod for the shot 7, and gives
/// the pod the shot.
///
/// # Panics
///
/// "dialog camera without a speaker" for no actor.
#[doc(alias = "gcdialogcamera_entrypoint_9")]
pub fn show_shot<W: DialogCameraBounds>(world: &mut W, actor: Option<MarkerId>, shot: Shot) {
    aim_at(world, speaker(actor));
    place_at_player(world);
    if shot.shot == SHOT_SEVEN {
        world.set_pod_flags(POD_FLAG_SHOT_7);
    }
    world.main_set_dialog_shot(shot.shot, shot.variant);
}

/// F2. `func_8080003C_gcdialogcamera`: whether the marker's id is `id` (never for -1). A copy of the root's
/// [`owner_matches`](crate::subsystems::dialog::owner_matches) in the leaf's overlay.
#[doc(alias = "func_8080003C_gcdialogcamera")]
pub fn marker_has_id<W: MarkerQuery>(world: &mut W, marker: MarkerId, id: i32) -> bool {
    id != -1 && id == world.marker_id(marker)
}

/// Whether the owner of the conversation is still there.
fn owner_is_there<W: MarkerQuery>(world: &mut W, owner: Option<MarkerId>, id: i32) -> bool {
    match owner {
        Some(marker) => marker_has_id(world, marker, id),
        None => {
            assert!(id == -1, "dialog camera owner is missing");
            false
        }
    }
}

/// F13. `gcdialogcamera_entrypoint_10`: the conversation's shot when the speaker changes, for a conversation that has a
/// caller's portrait. With the owner still there: no pod enters it first, then (and for the pod's dialog mode) the shot
/// shows; another mode asks the pod's target (the message 0x57), which answers 2 to show the shot. Without the owner the
/// shot shows only in the pod's dialog mode.
#[doc(alias = "gcdialogcamera_entrypoint_10")]
pub fn switch_dialog_shot<W: DialogCameraBounds>(world: &mut W, code: ShotCode, flags: u32) {
    let shot = code.decode();
    let conversation = &world.dialog().conversation;
    let (portrait, owner, owner_id) = (
        conversation.exec.caller_portrait,
        conversation.owner,
        conversation.owner_id,
    );
    if portrait == 0 {
        return;
    }
    if owner_is_there(world, owner, owner_id) {
        match world.main_pod_owner() {
            kind @ (POD_OWNER_NONE | POD_DIALOG_MODE) => {
                if kind == POD_OWNER_NONE {
                    enter_dialog_pod(world, flags);
                }
                show_shot(world, owner, shot);
            }
            _ => {
                let argument = (shot.variant << 16) | shot.shot;
                let reply = owner_reply(world);
                if world.message_pod_target(FRAME_SHOT_MESSAGE, argument, reply) == 2 {
                    show_shot(world, owner, shot);
                }
            }
        }
    } else if world.main_pod_owner() == POD_DIALOG_MODE {
        show_shot(world, owner, shot);
    }
}

#[cfg(test)]
mod tests;
