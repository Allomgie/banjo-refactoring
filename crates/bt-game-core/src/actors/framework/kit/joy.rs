//! `su/baddie/joy.c` (the pad of an actor a player drives): wave 4a, group 3
//! (`g3/talk_control.md`), the part `item_joy` of its rest.
//!
//! The stick of the pad an actor is driven by as a heading relative to the
//! camera, its strength, a few button tests, and the pad's rumble. Ports all
//! eleven functions of the TU: [`stick_heading`], [`stick_heading_with`],
//! [`z_button_pressed`], [`z_a_or_b_held`], [`z_a_or_b_pressed`],
//! [`steer_by_stick`], [`button_frames`], [`shoulder_frames`], [`stick`],
//! [`stick_strength_or_yaw`] and [`rumble`].
//!
//! **Which original global became which field.** None here. The actor's pad
//! is the controller number in bits 28 and 27 of its lifecycle word
//! ([`LifecycleFlags::controller`]); the pads' sticks and hold counts and the
//! rumble channels are `bt_input`'s state, reached directly through
//! [`EngineWorld::input`] and [`EngineWorld::rumble_mut`]; the camera's yaw is
//! [`ViewWorld::camera_yaw`] (`func_800E3A80`).
//!
//! **Equivalence decisions.**
//!
//! - \[E\] The original's entry points 1, 4 and 5 read the counts of the
//!   shoulder buttons (three words, Z, L and R in this order) and of the face
//!   and C buttons (six words, A, B and the four C buttons) and test the first
//!   one or two words. The first shoulder count is Z's, the first two face
//!   counts are A's and B's (`bt_input::controller`'s order of buttons), so
//!   the three functions are named by those buttons (the plan's Q-g3-33).
//!   Entry point 1 reads only the shoulder counts; entries 4 and 5 read the
//!   face counts only when the Z test fails.
//! - \[E\] Entry points 6 and 7 pass the controller on and leave the second
//!   argument of their caller where it is: the callee `func_80016B30` takes
//!   the button's index, `func_80016B54` the shoulder's, and the result is
//!   the callee's (the original declares both `void`; the callers use the
//!   value, assembly). [`button_frames`] and [`shoulder_frames`] take the
//!   caller's integer. Entry point 8 passes its caller's output pointer to
//!   `func_80016068`; [`stick`] returns the two floats.
//! - \[E\] Entry point 2 is entry point 0 with a second argument for the
//!   stick query. The query's second parameter is `f32 *magnitude_out`
//!   (`func_80016A74`), not a mode: the stick's strength, at most 1, is
//!   written through it when it is not NULL, and the heading is unchanged.
//!   Entry point 0 passes NULL. [`stick_heading_with`] takes the output as an
//!   `Option<&mut f32>` (see the report's "Deviations from the plan").
//! - \[E\] Entry points 3 and 9 write a float through a pointer; entry point
//!   3 writes the actor's target yaw ([`stick_strength_or_yaw`] a caller's
//!   `f32`, on two of four paths, O6). The sums `camera + angle + 90` and
//!   `angle + camera + 90` are one sum (float addition commutes).
//! - \[E\] The original's entry point 0 and 2 add three integers: the camera's
//!   yaw truncated to an integer (before the sum), the stick's angle, and
//!   [`STICK_TO_YAW`]; the sum wraps (it is an `int` addition), is turned into
//!   a float, normalised and truncated again.
//!
//! **Narrowed domains.**
//!
//! - [`button_frames`] takes a button's index from 0 to 13 and panics with
//!   "kit::joy::button_frames: the button's index is not one of the pad's 14
//!   buttons" for any other: the original indexes the pad's counters unchecked
//!   and would read the neighbouring pad's. The callers pass the literals 0
//!   and 1 (A and B). [`shoulder_frames`] takes 0 to 2 (Z, L, R) as the
//!   callers do; a larger one runs on into the D-pad counters as in the
//!   original and panics past the pad's last counter (`bt_input`'s rule); a
//!   negative one panics with "kit::joy::shoulder_frames: the shoulder's index
//!   is negative".

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::world::{ActorWorld, EngineWorld, ViewWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::min_f32;
use bt_core::math::trig::{atan2_degrees_with_hypot, normalize_degrees};
use bt_input::controller::Button;

/// The angle between the stick's "up" and the camera's yaw, in degrees (the
/// `0x5A` of the original's integer sum and the `90.0` of its float sum).
pub const STICK_TO_YAW: i32 = 90;

/// The strength of a stick at full tilt: its larger values are cut to it.
const FULL_STRENGTH: f32 = 1.0;

/// What [`stick_strength_or_yaw`] writes besides the strength (a mask, O2:
/// the tests are bit tests).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StickYawOptions(pub u32);

impl StickYawOptions {
    /// Give the stick's heading while the stick is moved.
    pub const HEADING: StickYawOptions = StickYawOptions(1);
    /// Give the actor's own yaw while the stick rests.
    pub const OWN_YAW_AT_REST: StickYawOptions = StickYawOptions(2);

    /// Whether the bit of `option` is set.
    pub fn has(self, option: StickYawOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// Everything the module reaches.
pub trait JoyWorld: ActorWorld + EngineWorld + ViewWorld {}

impl<W> JoyWorld for W where W: ActorWorld + EngineWorld + ViewWorld {}

/// The pad an actor is driven by: bits 28 and 27 of its lifecycle word.
fn pad_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    world.actors().get(actor).lifecycle.controller()
}

/// The heading of a stick direction (`None`: the stick rests), or the
/// fallback; as a whole number of degrees from 0 to 360.
///
/// # Panics
///
/// If the camera's yaw does not fit an `i32` (the console stops at the
/// conversion), or the sum does not normalise ([`normalize_degrees`]).
fn heading_or<W: JoyWorld>(world: &mut W, direction: Option<i32>, fallback: i32) -> i32 {
    let yaw = match direction {
        None => fallback,
        Some(angle) => truncate_to_i32(world.camera_yaw())
            .wrapping_add(angle)
            .wrapping_add(STICK_TO_YAW),
    };
    truncate_to_i32(normalize_degrees(yaw as f32))
}

/// The heading of the actor's stick as a world yaw, relative to the camera,
/// in whole degrees; the `fallback` (normalised) while the stick rests.
///
/// # Panics
///
/// As `heading_or`: for a camera yaw that does not fit an `i32`.
#[doc(alias = "subaddiejoy_entrypoint_0")]
pub fn stick_heading<W: JoyWorld>(world: &mut W, actor: ActorIndex, fallback: i32) -> i32 {
    let direction = world.input().stick_direction(pad_of(world, actor)).angle;
    heading_or(world, direction, fallback)
}

/// As [`stick_heading`]; the stick's strength, at most one, is also written
/// to `magnitude` (the original's second argument of the stick query is the
/// pointer it writes through; NULL is `None`).
///
/// # Panics
///
/// As [`stick_heading`].
#[doc(alias = "subaddiejoy_entrypoint_2")]
pub fn stick_heading_with<W: JoyWorld>(
    world: &mut W,
    actor: ActorIndex,
    fallback: i32,
    magnitude: Option<&mut f32>,
) -> i32 {
    let stick = world.input().stick_direction(pad_of(world, actor));
    if let Some(out) = magnitude {
        *out = stick.magnitude;
    }
    heading_or(world, stick.angle, fallback)
}

/// Whether Z has just been pressed on the actor's pad (its hold count is
/// exactly 1).
#[doc(alias = "subaddiejoy_entrypoint_1")]
pub fn z_button_pressed<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool {
    world.input().shoulder_hold_frames(pad_of(world, actor))[0] == 1
}

/// Whether Z, A or B is down on the actor's pad (a hold count other than 0).
#[doc(alias = "subaddiejoy_entrypoint_4")]
pub fn z_a_or_b_held<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool {
    let pad = pad_of(world, actor);
    if world.input().shoulder_hold_frames(pad)[0] != 0 {
        return true;
    }
    let face = world.input().face_and_c_hold_frames(pad);
    face[0] != 0 || face[1] != 0
}

/// Whether Z, A or B has just been pressed on the actor's pad (a hold count of
/// exactly 1).
#[doc(alias = "subaddiejoy_entrypoint_5")]
pub fn z_a_or_b_pressed<W: JoyWorld>(world: &W, actor: ActorIndex) -> bool {
    let pad = pad_of(world, actor);
    if world.input().shoulder_hold_frames(pad)[0] == 1 {
        return true;
    }
    let face = world.input().face_and_c_hold_frames(pad);
    face[0] == 1 || face[1] == 1
}

/// How many frames a button has been held on the actor's pad: the pad's
/// counter of the button with the index `button` (`Button`'s order, 0 to 13).
///
/// # Panics
///
/// For an index outside 0 to 13 (see the module's narrowed domains).
#[doc(alias = "subaddiejoy_entrypoint_6")]
pub fn button_frames<W: JoyWorld>(world: &W, actor: ActorIndex, button: i32) -> i32 {
    let button = usize::try_from(button)
        .ok()
        .and_then(|index| Button::ALL.get(index))
        .expect("kit::joy::button_frames: the button's index is not one of the pad's 14 buttons");
    world.input().hold_frames(pad_of(world, actor), *button)
}

/// How many frames a shoulder button (0 for Z, 1 for L, 2 for R) has been
/// held on the actor's pad.
///
/// # Panics
///
/// For a negative index, and past the pad's last counter (see the module's
/// narrowed domains).
#[doc(alias = "subaddiejoy_entrypoint_7")]
pub fn shoulder_frames<W: JoyWorld>(world: &W, actor: ActorIndex, shoulder: i32) -> i32 {
    let shoulder = usize::try_from(shoulder)
        .expect("kit::joy::shoulder_frames: the shoulder's index is negative");
    world
        .input()
        .shoulder_button_hold_frames(pad_of(world, actor), shoulder)
}

/// The actor's pad's stick (x, y), each from -1 to 1.
#[doc(alias = "subaddiejoy_entrypoint_8")]
pub fn stick<W: JoyWorld>(world: &W, actor: ActorIndex) -> [f32; 2] {
    world.input().stick(pad_of(world, actor))
}

/// The stick's strength and heading of a pad: the heading in degrees as the
/// camera's yaw plus the stick's angle plus [`STICK_TO_YAW`], normalised, and
/// the strength cut to 1, for a moved stick; `None` for a stick at rest.
///
/// # Panics
///
/// As [`atan2_degrees_with_hypot`] and [`normalize_degrees`].
fn moved_stick<W: JoyWorld>(world: &mut W, pad: usize) -> (f32, Option<f32>) {
    let [x, y] = world.input().stick(pad);
    let strength = (y * y + x * x).sqrt();
    if strength == 0.0 {
        return (strength, None);
    }
    let angle = atan2_degrees_with_hypot(y, x, strength);
    let heading = normalize_degrees(world.camera_yaw() + angle + STICK_TO_YAW as f32);
    (min_f32(FULL_STRENGTH, strength), Some(heading))
}

/// The stick's strength, at most 1; for a moved stick the actor's target yaw
/// becomes the stick's heading, relative to the camera, as a float (a resting
/// stick writes nothing).
///
/// # Panics
///
/// As [`atan2_degrees_with_hypot`] and [`normalize_degrees`].
#[doc(alias = "subaddiejoy_entrypoint_3")]
pub fn steer_by_stick<W: JoyWorld>(world: &mut W, actor: ActorIndex) -> f32 {
    let (strength, heading) = moved_stick(world, pad_of(world, actor));
    if let Some(heading) = heading {
        world.actors_mut().get_mut(actor).target_yaw = heading;
    }
    strength
}

/// The stick's strength, at most 1. `yaw` is an output written on two of four
/// paths (O6; the others leave the caller's value): with
/// [`StickYawOptions::HEADING`] and a moved stick the stick's heading as in
/// [`steer_by_stick`], with [`StickYawOptions::OWN_YAW_AT_REST`] and a resting
/// stick the actor's own yaw.
///
/// # Panics
///
/// As [`atan2_degrees_with_hypot`] and [`normalize_degrees`].
#[doc(alias = "subaddiejoy_entrypoint_9")]
pub fn stick_strength_or_yaw<W: JoyWorld>(
    world: &mut W,
    actor: ActorIndex,
    yaw: &mut f32,
    options: StickYawOptions,
) -> f32 {
    let (strength, heading) = moved_stick(world, pad_of(world, actor));
    match heading {
        Some(heading) => {
            if options.has(StickYawOptions::HEADING) {
                *yaw = heading;
            }
        }
        None => {
            if options.has(StickYawOptions::OWN_YAW_AT_REST) {
                *yaw = world.actors().get(actor).rotation.y;
            }
        }
    }
    strength
}

/// Rumbles the actor's pad (a constant `intensity` for `duration` seconds) if
/// the actor is driven by a player's controller (bit 29 of its lifecycle
/// word).
#[doc(alias = "subaddiejoy_entrypoint_10")]
pub fn rumble<W: JoyWorld>(world: &mut W, actor: ActorIndex, intensity: f32, duration: f32) {
    let lifecycle: LifecycleFlags = world.actors().get(actor).lifecycle;
    if lifecycle.player_driven() {
        world
            .rumble_mut()
            .request_constant(lifecycle.controller(), intensity, duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaw_option_bits() {
        assert!(StickYawOptions(3).has(StickYawOptions::HEADING));
        assert!(StickYawOptions(3).has(StickYawOptions::OWN_YAW_AT_REST));
        assert!(!StickYawOptions(1).has(StickYawOptions::OWN_YAW_AT_REST));
        assert!(!StickYawOptions(4).has(StickYawOptions::HEADING));
    }
}
