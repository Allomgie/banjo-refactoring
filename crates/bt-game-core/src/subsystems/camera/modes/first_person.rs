//! `subsystems::camera::modes::first_person` (TU `nc/ba/1p.c`): the first-person view's camera, an override of the
//! dynamic camera's pose that blends in from the third-person pose to the head, holds the head's pose and blends
//! back out. It has no row in the mode table: the root runs [`apply`] in its update while the dynamic camera's
//! first-person byte is set. Component 0 of the dynamic camera is [`FirstPersonView`]. Unit `l1/first_person` of
//! wave 4d (`l1/first_person.md`, F61 to F79).
//!
//! Provenance: `ncba1p_entrypoint_0` (the component's size) is dropped (D-20: the component is a typed field of
//! the dynamic camera). The five local functions `func_80800008` to `func_808003DC` are [`is_near`],
//! [`send_once`], [`step_entering`], [`step_leaving`] and [`step_viewing`]; the thirteen entry points the root, the
//! first-person states of 4c and 4d, and the pause code call are the rest. The root reaches them through 4b-3's
//! `CameraWorld` methods (`set_up_first_person`, `apply_first_person`, `set_first_person_state`, ...), which the
//! world forwards here; the states' calls come with an `Option<CameraRef>` and go through [`require`]. The
//! original's `cam` is the dynamic camera's header, whose first word points at the 0x54-byte block; the port's
//! component is a field, and the pose arguments of [`apply`] and the steps are the original's in-out pointers.
//!
//! The pose the blend produces and the head's pose are kept in the component (`position`, `rotation`,
//! `head_position`, `head_angles`); the blend's start pose is where the camera was when the blend began. The state
//! is a newtype (T14): [`set_state`] is its only writer besides the set-up, and a value outside 0 to 4 is stored and
//! falls through every test, as in the original.
//!
//! The time step is the frame time of the world (`func_800D9078` counts the blend's timer down, `func_800D8FF8`
//! is the delta of the spring's approach). The player is told twice per blend (the interrupts 0x62 when the view
//! reaches the head, 0x63 when it leaves it) through [`FirstPersonServices`].

use super::{ModeWorld, dynamic_mut};
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::{CameraRef, FirstPersonState};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::remap_cosine_eased_twice;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The interrupt the player gets when the blend reaches the head.
const INTERRUPT_ARRIVED: i32 = 0x62;
/// The interrupt the player gets when the blend leaves the head.
const INTERRUPT_LEFT: i32 = 0x63;
/// The distance within which the blend's pose counts as at the head (not within it: farther away).
const NEAR_DISTANCE: f32 = 40.0;
/// The speed of the spring's linear approach of the viewing state's rotation.
const TURN_SPEED: f32 = 120.0;
/// The spring's four limits the set-up stores.
const SPRING_LIMITS: [f32; 4] = [10.0, 20.0, 120.0, 300.0];

impl FirstPersonState {
    /// No view (the set-up's state).
    pub const OFF: Self = Self(0);
    /// The blend from the third-person pose to the head.
    pub const ENTERING: Self = Self(1);
    /// The head's pose is held.
    pub const VIEWING: Self = Self(2);
    /// The blend from the head back to the third-person pose.
    pub const LEAVING: Self = Self(3);
    /// The blend is over; the camera's own pose stands.
    pub const LEFT: Self = Self(4);
}

/// T15. Component 0 of the dynamic camera (0x54 bytes, `nc/ba/1p.c:FirstPersonCameraData` with the head's and the
/// blend's vectors named).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirstPersonView {
    /// +0x00, +0x0C: the pose this override produces.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x18, +0x24: the head's pose (set by the first-person states of 4c and 4d).
    pub head_position: Vec3,
    pub head_angles: Vec3,
    /// +0x30, +0x3C: the pose the blend starts from.
    pub start_position: Vec3,
    pub start_rotation: Vec3,
    /// +0x48: the blend's time, 1 down to 0.
    pub timer: f32,
    /// +0x4C.
    pub state: FirstPersonState,
    /// +0x50: the viewing state turns towards the head (nonzero) or copies it \[O1: the caller's low byte\].
    pub smooth: u8,
    /// +0x51: the blend's message was sent \[O1: 0 or 1\].
    pub message_sent: u8,
}

/// What the first-person camera asks of the player's code.
pub trait FirstPersonServices {
    /// `_plcamera_entrypoint_1` (4b-3's `check_first_person_interrupt`). Whether the player's camera already is in
    /// the first-person view by interrupt (the original's word, tested as a flag).
    fn first_person_interrupt_set(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7B9C` (4c's `send_interrupt`, the reply unread). Tells the player.
    fn send_player_interrupt(&mut self, player: PlayerSlot, interrupt: i32);
}

/// The world of the first-person camera.
pub trait FirstPersonWorld: ModeWorld + FirstPersonServices {}

impl<W: ModeWorld + FirstPersonServices> FirstPersonWorld for W {}

/// F61 (helper). The camera of a world method's `Option` (4c's callers pass the player's dynamic camera); `None`
/// panics with the site.
///
/// # Panics
///
/// "first person: no camera (`site`)": the original writes through the null camera (row V15).
pub fn require(camera: Option<CameraRef>, site: &'static str) -> CameraRef {
    camera.unwrap_or_else(|| panic!("first person: no camera ({site})"))
}

/// F62. Whether two points lie closer than 40 (equal: not near).
#[doc(alias = "func_80800008_ncba1p")]
pub fn is_near(a: &Vec3, b: &Vec3) -> bool {
    vec3::distance(a, b) < NEAR_DISTANCE
}

/// F63. Sends the interrupt `message` to the camera's player once per blend: the first call stores that it was
/// sent.
#[doc(alias = "func_8080004C_ncba1p")]
pub fn send_once<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, message: i32) {
    let dynamic = dynamic_mut(world, camera);
    let player = dynamic.player();
    if dynamic.first_person_view.message_sent == 0 {
        world.send_player_interrupt(player, message);
        dynamic_mut(world, camera).first_person_view.message_sent = 1;
    }
}

/// Counts the blend's timer down by the frame's time and returns it.
fn step_timer<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> f32 {
    let mut timer = dynamic_mut(world, camera).first_person_view.timer;
    world.frame_time().step_timer(&mut timer);
    dynamic_mut(world, camera).first_person_view.timer = timer;
    timer
}

/// The three components of a vector, for the loops that run over the axes.
fn axes(vector: &Vec3) -> [f32; 3] {
    [vector.x, vector.y, vector.z]
}

/// F64. Entering: the timer steps down; the sway scaled by it; the position eased from the start to the head, each
/// angle from the start by the eased signed difference to the head's angle; at timer 0 the state `VIEWING` (which
/// tells the player the arrival); within 40 of the head the message 0x62 once; the pose out.
#[doc(alias = "func_808000A0_ncba1p")]
pub fn step_entering<W: FirstPersonWorld>(
    world: &mut W,
    camera: CameraRef,
    position: &mut Vec3,
    rotation: &mut Vec3,
) {
    let timer = step_timer(world, camera);
    dynamic_mut(world, camera).sway.set_scale(timer * 1.0);
    let view = dynamic_mut(world, camera).first_person_view;
    let (start_position, head_position) = (axes(&view.start_position), axes(&view.head_position));
    let (start_rotation, head_angles) = (axes(&view.start_rotation), axes(&view.head_angles));
    let mut new_position = [0.0; 3];
    let mut new_rotation = [0.0; 3];
    for axis in 0..3 {
        new_position[axis] =
            remap_cosine_eased_twice(timer, 1.0, 0.0, start_position[axis], head_position[axis]);
        let mut angle = remap_cosine_eased_twice(
            timer,
            0.5,
            0.0,
            0.0,
            signed_angle_difference(head_angles[axis], start_rotation[axis]),
        );
        angle += start_rotation[axis];
        new_rotation[axis] = normalize_degrees(angle);
    }
    let view = &mut dynamic_mut(world, camera).first_person_view;
    view.position = Vec3::new(new_position[0], new_position[1], new_position[2]);
    view.rotation = Vec3::new(new_rotation[0], new_rotation[1], new_rotation[2]);
    if timer == 0.0 {
        set_state(world, camera, FirstPersonState::VIEWING);
    }
    let view = dynamic_mut(world, camera).first_person_view;
    if is_near(&view.position, &view.head_position) {
        send_once(world, camera, INTERRUPT_ARRIVED);
    }
    vec3::copy(position, &view.position);
    vec3::copy(rotation, &view.rotation);
}

/// F65. Leaving: as [`step_entering`] from the head towards the incoming pose (`position` and `rotation` on entry),
/// the sway scaled by `1 - timer`; at timer 0 the state `LEFT`; farther than 40 from the head the message 0x63
/// once; the pose out.
#[doc(alias = "func_80800230_ncba1p")]
pub fn step_leaving<W: FirstPersonWorld>(
    world: &mut W,
    camera: CameraRef,
    position: &mut Vec3,
    rotation: &mut Vec3,
) {
    let timer = step_timer(world, camera);
    dynamic_mut(world, camera).sway.set_scale(1.0 - timer * 1.0);
    let view = dynamic_mut(world, camera).first_person_view;
    let (head_position, head_angles) = (axes(&view.head_position), axes(&view.head_angles));
    let (incoming_position, incoming_rotation) = (axes(position), axes(rotation));
    let mut new_position = [0.0; 3];
    let mut new_rotation = [0.0; 3];
    for axis in 0..3 {
        new_position[axis] = remap_cosine_eased_twice(
            timer,
            1.0,
            0.0,
            head_position[axis],
            incoming_position[axis],
        );
        let mut angle = remap_cosine_eased_twice(
            timer,
            1.0,
            0.5,
            0.0,
            signed_angle_difference(incoming_rotation[axis], head_angles[axis]),
        );
        angle += head_angles[axis];
        new_rotation[axis] = normalize_degrees(angle);
    }
    let view = &mut dynamic_mut(world, camera).first_person_view;
    view.position = Vec3::new(new_position[0], new_position[1], new_position[2]);
    view.rotation = Vec3::new(new_rotation[0], new_rotation[1], new_rotation[2]);
    if timer == 0.0 {
        set_state(world, camera, FirstPersonState::LEFT);
    }
    let view = dynamic_mut(world, camera).first_person_view;
    if !is_near(&view.head_position, &view.position) {
        send_once(world, camera, INTERRUPT_LEFT);
    }
    vec3::copy(position, &view.position);
    vec3::copy(rotation, &view.rotation);
}

/// F66. Viewing: the sway scaled by 0; the head's position; the rotation turned towards the head's angles at 120
/// (the spring's linear approach) when the view smooths, else copied; the pose out.
#[doc(alias = "func_808003DC_ncba1p")]
pub fn step_viewing<W: FirstPersonWorld>(
    world: &mut W,
    camera: CameraRef,
    position: &mut Vec3,
    rotation: &mut Vec3,
) {
    dynamic_mut(world, camera).sway.set_scale(0.0);
    let view = &mut dynamic_mut(world, camera).first_person_view;
    view.position = view.head_position;
    if view.smooth != 0 {
        let delta = world.frame_time().delta();
        let dynamic = dynamic_mut(world, camera);
        let head_angles = dynamic.first_person_view.head_angles;
        let mut turned = dynamic.first_person_view.rotation;
        dynamic
            .spring
            .approach_linearly(&head_angles, &mut turned, TURN_SPEED, delta);
        dynamic.first_person_view.rotation = turned;
    } else {
        view.rotation = view.head_angles;
    }
    let view = dynamic_mut(world, camera).first_person_view;
    vec3::copy(position, &view.position);
    vec3::copy(rotation, &view.rotation);
}

/// F67. The set-up (the root's creation, reset and copy): unless the player camera's first-person check holds, the
/// six vectors cleared, the state `OFF`, smoothing on, no message sent; then the spring's limits (inside the
/// same test).
#[doc(alias = "ncba1p_entrypoint_1")]
pub fn set_up<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_mut(world, camera).player();
    if !world.first_person_interrupt_set(player) {
        let dynamic = dynamic_mut(world, camera);
        let view = &mut dynamic.first_person_view;
        vec3::clear(&mut view.position);
        vec3::clear(&mut view.rotation);
        vec3::clear(&mut view.head_position);
        vec3::clear(&mut view.head_angles);
        vec3::clear(&mut view.start_position);
        vec3::clear(&mut view.start_rotation);
        view.state = FirstPersonState::OFF;
        view.smooth = 1;
        view.message_sent = 0;
        dynamic.spring.set_limits(SPRING_LIMITS);
    }
}

/// F68. The state `VIEWING` stored directly with no smoothing, then one [`apply`] with a scratch pose (discarded).
#[doc(alias = "ncba1p_entrypoint_2")]
pub fn begin_view<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) {
    let view = &mut dynamic_mut(world, camera).first_person_view;
    view.state = FirstPersonState::VIEWING;
    view.smooth = 0;
    let mut position = Vec3::ZERO;
    let mut rotation = Vec3::ZERO;
    apply(world, camera, &mut position, &mut rotation);
}

/// F69. The override of the frame's pose: in a state other than `OFF` and `LEFT` the sway's enable word is cleared
/// first; then [`step_entering`], [`step_viewing`] or [`step_leaving`] by the state (any other value does nothing
/// further).
#[doc(alias = "ncba1p_entrypoint_3")]
pub fn apply<W: FirstPersonWorld>(
    world: &mut W,
    camera: CameraRef,
    position: &mut Vec3,
    rotation: &mut Vec3,
) {
    let mut state = dynamic_mut(world, camera).first_person_view.state;
    if state != FirstPersonState::LEFT && state != FirstPersonState::OFF {
        dynamic_mut(world, camera).sway.set_enabled(0);
        state = dynamic_mut(world, camera).first_person_view.state;
    }
    match state {
        FirstPersonState::ENTERING => step_entering(world, camera, position, rotation),
        FirstPersonState::VIEWING => step_viewing(world, camera, position, rotation),
        FirstPersonState::LEAVING => step_leaving(world, camera, position, rotation),
        _ => {}
    }
}

/// F70. The smoothing byte (the value's low byte; the callers pass 0 and 1).
#[doc(alias = "ncba1p_entrypoint_4")]
pub fn set_smooth<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, smooth: u8) {
    dynamic_mut(world, camera).first_person_view.smooth = smooth;
}

/// F71. A state change: leaving `ENTERING` or `LEAVING` for another state sends its message once (0x62, 0x63);
/// `ENTERING`: first person on, the start pose (and the current pose) from the current pose after `LEAVING`, else
/// from the dynamic camera's own, timer 1, no message; `LEAVING`: timer 1, no message; `LEFT`: the sway scaled by 1
/// and first person off; then the store.
#[doc(alias = "ncba1p_entrypoint_5")]
pub fn set_state<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, state: FirstPersonState) {
    let old = dynamic_mut(world, camera).first_person_view.state;
    if old == FirstPersonState::ENTERING && state != FirstPersonState::ENTERING {
        send_once(world, camera, INTERRUPT_ARRIVED);
    } else if old == FirstPersonState::LEAVING && state != FirstPersonState::LEAVING {
        send_once(world, camera, INTERRUPT_LEFT);
    }
    let dynamic = dynamic_mut(world, camera);
    match state {
        FirstPersonState::ENTERING => {
            dynamic.set_first_person(1);
            let (position, rotation) =
                if dynamic.first_person_view.state == FirstPersonState::LEAVING {
                    (
                        dynamic.first_person_view.position,
                        dynamic.first_person_view.rotation,
                    )
                } else {
                    let position = dynamic.position();
                    let rotation = dynamic.rotation();
                    dynamic.first_person_view.position = position;
                    dynamic.first_person_view.rotation = rotation;
                    (position, rotation)
                };
            let view = &mut dynamic.first_person_view;
            view.start_position = position;
            view.start_rotation = rotation;
            view.timer = 1.0;
            view.message_sent = 0;
        }
        FirstPersonState::LEAVING => {
            let view = &mut dynamic.first_person_view;
            view.timer = 1.0;
            view.message_sent = 0;
        }
        FirstPersonState::LEFT => {
            dynamic.sway.set_scale(1.0);
            dynamic.set_first_person(0);
        }
        _ => {}
    }
    dynamic.first_person_view.state = state;
}

/// F72. The head's position (the first-person states pass the position; the original's source pointer passes
/// through in the second argument register, a K&R definition).
#[doc(alias = "ncba1p_entrypoint_6")]
pub fn set_head_position<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &Vec3) {
    vec3::copy(
        &mut dynamic_mut(world, camera).first_person_view.head_position,
        position,
    );
}

/// F73. The head's angles, each wrapped to a turn ([`normalize_degrees`]).
#[doc(alias = "ncba1p_entrypoint_7")]
pub fn set_head_angles<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, angles: &Vec3) {
    let head = &mut dynamic_mut(world, camera).first_person_view.head_angles;
    head.x = normalize_degrees(angles.x);
    head.y = normalize_degrees(angles.y);
    head.z = normalize_degrees(angles.z);
}

/// F74. The head's angles (the original writes them through the out-pointer).
#[doc(alias = "ncba1p_entrypoint_8")]
pub fn head_angles<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> Vec3 {
    dynamic_mut(world, camera).first_person_view.head_angles
}

/// F75. The produced rotation's yaw. No caller in the game.
#[doc(alias = "ncba1p_entrypoint_9")]
pub fn yaw<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> f32 {
    dynamic_mut(world, camera).first_person_view.rotation.y
}

/// F76. The state.
#[doc(alias = "ncba1p_entrypoint_10")]
pub fn state<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> FirstPersonState {
    dynamic_mut(world, camera).first_person_view.state
}

/// F77. The blend's timer.
#[doc(alias = "ncba1p_entrypoint_11")]
pub fn timer<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> f32 {
    dynamic_mut(world, camera).first_person_view.timer
}

/// F78. Stores the blend's timer.
#[doc(alias = "ncba1p_entrypoint_12")]
pub fn set_timer<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, timer: f32) {
    dynamic_mut(world, camera).first_person_view.timer = timer;
}

/// F79. The produced pose (the original writes both vectors through out-pointers).
#[doc(alias = "ncba1p_entrypoint_13")]
pub fn pose<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> (Vec3, Vec3) {
    let view = &dynamic_mut(world, camera).first_person_view;
    (view.position, view.rotation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_points_are_near_below_forty_units_only() {
        let origin = Vec3::ZERO;
        assert!(is_near(&origin, &Vec3::new(39.0, 0.0, 0.0)));
        assert!(!is_near(&origin, &Vec3::new(40.0, 0.0, 0.0)));
        assert!(!is_near(&origin, &Vec3::new(0.0, -41.0, 0.0)));
        assert!(is_near(
            &Vec3::new(1.0, 2.0, 3.0),
            &Vec3::new(1.0, 2.0, 3.0)
        ));
    }

    #[test]
    fn the_states_are_the_original_integers() {
        assert_eq!(FirstPersonState::OFF.0, 0);
        assert_eq!(FirstPersonState::ENTERING.0, 1);
        assert_eq!(FirstPersonState::VIEWING.0, 2);
        assert_eq!(FirstPersonState::LEAVING.0, 3);
        assert_eq!(FirstPersonState::LEFT.0, 4);
    }

    #[test]
    #[should_panic(expected = "first person: no camera (site)")]
    fn a_missing_camera_panics_with_the_site() {
        require(None, "site");
    }
}
