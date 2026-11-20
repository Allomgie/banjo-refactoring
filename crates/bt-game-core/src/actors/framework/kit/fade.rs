//! `su/baddie/fade.c` (an actor's tint, alpha and fade): wave 4a, group 1
//! (`presentation.md`). The flag views of the fade are in
//! [`flags`](crate::actors::framework::flags).
//!
//! Step K0-g1 ports `subaddiefade_entrypoint_0` ([`Actor::alpha`]), `_2`
//! ([`Actor::start_fade_in`]), `_5` ([`Actor::start_fade_out`]) and `_9`
//! ([`Actor::tint_as`]), and, as [`grey`],
//! `func_80800450_subaddiefade`. Step K1 ports `subaddiefade_entrypoint_11`
//! ([`set_tint`]) and `_12` ([`set_tint_components`]). Step R-fade (the part
//! `fade` of the rest `presentation`) ports the other nine: `_1`
//! ([`Actor::set_alpha_and_stop_fade`]), `_3`
//! ([`Actor::start_fade_out_and_delete`]), `_4` ([`Actor::resume_fade_in`]),
//! `_6` ([`Actor::add_alpha`]), `_7` ([`update_fade`]), `_8`
//! ([`Actor::set_alpha_clamped`]), `_10` ([`Actor::tint_and_alpha`]), `_13`
//! ([`set_tint_and_alpha`]) and `_14` ([`set_tint_from_ambient`]).
//!
//! - **\[D\]** `subaddiefade_entrypoint_9` writes the actor's tint, widened to
//!   integers, through its second argument and has no `return`; the port
//!   returns the colour (O6). `_10` does the same with the alpha.
//! - **\[D\]** `_11`, `_13` and the grey function (`func_80800450_subaddiefade`)
//!   are called as `grey(rgb)` with the source colour in the second argument
//!   register, which the C does not pass; the port passes the colour.
//! - **\[E\]** The actor's tint and alpha are the four bytes at +0x98
//!   ([`Actor::tint`] and [`Actor::alpha`]); `_13` writes the three tint
//!   bytes and the alpha together (the original narrows an RGBA colour onto
//!   the four bytes), or, with the grey tint, only the three tint bytes.
//! - **\[E\]** The timed fade keeps its duration and its elapsed time in the
//!   first two words of the actor's local block (+0x18 and +0x1C); the
//!   original casts the block to floats there. The kind that sets the timed
//!   bit ([`BehaviourFlags::fade_is_timed`](crate::actors::framework::flags::BehaviourFlags))
//!   owns those words (Q-g1-1).
//! - **\[E\]** The update of an actor in the fade state `OutAndDelete` asks
//!   the respawn first ([`set_respawn_state`]): an actor with a respawn
//!   record is put in its waiting state and stays; only an actor without one
//!   (the call answers false) is marked for deletion. The timed fade never
//!   deletes.
//! - **\[G\]** none: the alpha of every path is a byte and the arithmetic
//!   cannot leave its range except where the port wraps like the original.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::flags::FadeState;
use crate::actors::framework::floor::grey;
use crate::actors::framework::respawn::{RespawnState, set_respawn_state};
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, EngineWorld, LightingWorld, ManagerWorld, PendingFramework,
    SoundWorld, SpatialWorld, TriggerWorld,
};
use bt_core::math::color::{
    IntRgb, IntRgba, Rgba8, int_rgb_to_rgb8, int_rgba_to_rgba8, rgb8_to_int_rgb, rgba8_to_int_rgba,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::clamp_i32;

/// What the fade's update reaches: the actors and the frame time, and what
/// [`set_respawn_state`] needs to put an actor in its waiting state (the
/// bridge, the animations, the sound and the triggers). Owner: this unit
/// (the part `fade` of the rest `presentation`).
pub trait FadeWorld:
    AnimationWorld
    + EngineWorld
    + ManagerWorld
    + PendingFramework
    + SoundWorld
    + SpatialWorld
    + TriggerWorld
{
}

impl<W> FadeWorld for W where
    W: AnimationWorld
        + EngineWorld
        + ManagerWorld
        + PendingFramework
        + SoundWorld
        + SpatialWorld
        + TriggerWorld
{
}

/// How much the alpha moves in one frame of the fixed-step fade.
const FADE_STEP: i32 = 7;

/// The largest alpha.
const ALPHA_MAX: u8 = 255;

/// Where the timed fade keeps its duration in the actor's local block: the
/// first word (+0x18).
const TIMED_DURATION: usize = 0;

/// Where the timed fade keeps the elapsed time: the second word (+0x1C).
const TIMED_ELAPSED: usize = 4;

impl Actor {
    /// The actor's alpha.
    #[doc(alias = "subaddiefade_entrypoint_0")]
    pub fn alpha(&self) -> u8 {
        self.alpha
    }

    /// Starts a fade in from alpha 0: the alpha is 0 and the fade state is
    /// [`FadeState::In`].
    #[doc(alias = "subaddiefade_entrypoint_2")]
    pub fn start_fade_in(&mut self) {
        self.alpha = 0;
        self.presentation.set_fade_state(FadeState::In);
    }

    /// Starts a fade out: the fade state is [`FadeState::Out`] whatever it
    /// was (the original sets both bits). The alpha stays.
    #[doc(alias = "subaddiefade_entrypoint_5")]
    pub fn start_fade_out(&mut self) {
        self.presentation.set_fade_state(FadeState::Out);
    }

    /// The actor's tint with integer components.
    #[doc(alias = "subaddiefade_entrypoint_9")]
    pub fn tint_as(&self) -> IntRgb {
        let mut tint = IntRgb::default();
        rgb8_to_int_rgb(&mut tint, &self.tint);
        tint
    }
}

impl Actor {
    /// Sets the alpha (the low byte of `alpha`) and stops any fade: the fade
    /// state is [`FadeState::None`].
    #[doc(alias = "subaddiefade_entrypoint_1")]
    pub fn set_alpha_and_stop_fade(&mut self, alpha: u32) {
        self.alpha = alpha as u8;
        self.presentation.set_fade_state(FadeState::None);
    }

    /// Starts a fade out that deletes the actor at alpha 0: the fade state is
    /// [`FadeState::OutAndDelete`]. The alpha stays.
    #[doc(alias = "subaddiefade_entrypoint_3")]
    pub fn start_fade_out_and_delete(&mut self) {
        self.presentation.set_fade_state(FadeState::OutAndDelete);
    }

    /// Starts a fade in from the alpha the actor has: the fade state is
    /// [`FadeState::In`].
    #[doc(alias = "subaddiefade_entrypoint_4")]
    pub fn resume_fade_in(&mut self) {
        self.presentation.set_fade_state(FadeState::In);
    }

    /// Adds `delta` to the alpha (in an `i32`, wrapping) and keeps the sum
    /// from 0 to 255.
    #[doc(alias = "subaddiefade_entrypoint_6")]
    pub fn add_alpha(&mut self, delta: i32) {
        let sum = i32::from(self.alpha).wrapping_add(delta);
        self.alpha = if sum > i32::from(ALPHA_MAX) {
            ALPHA_MAX
        } else if sum < 0 {
            0
        } else {
            sum as u8
        };
    }

    /// Sets the alpha, kept from 0 to 255.
    #[doc(alias = "subaddiefade_entrypoint_8")]
    pub fn set_alpha_clamped(&mut self, alpha: i32) {
        self.alpha = clamp_i32(alpha, 0, i32::from(ALPHA_MAX)) as u8;
    }

    /// The actor's tint and alpha with integer components.
    #[doc(alias = "subaddiefade_entrypoint_10")]
    pub fn tint_and_alpha(&self) -> IntRgba {
        let mut colour = IntRgba::default();
        rgba8_to_int_rgba(
            &mut colour,
            &Rgba8::new(self.tint.r, self.tint.g, self.tint.b, self.alpha),
        );
        colour
    }

    /// A float of the local block (the timed fade's duration or elapsed
    /// time).
    fn local_f32(&self, at: usize) -> f32 {
        f32::from_be_bytes(self.local[at..at + 4].try_into().expect("four bytes"))
    }

    /// Stores a float into the local block.
    fn set_local_f32(&mut self, at: usize, value: f32) {
        self.local[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// Runs the actor's fade for one frame: the timed fade when the actor's
/// behaviour bit 4 is set, else the fixed-step one. A fade that ends sets the
/// fade state to [`FadeState::None`]; an actor that fades out with deletion
/// and is at alpha 0 asks its respawn record first
/// ([`set_respawn_state`]) and is marked for deletion if it has none.
///
/// # Panics
///
/// As [`set_respawn_state`], and when the timed fade's ratio is not a number
/// an `i32` holds (the console stops there).
#[doc(alias = "subaddiefade_entrypoint_7")]
pub fn update_fade<W: FadeWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).behaviour.fade_is_timed() {
        let delta = world.frame_time().delta();
        fade_timed(world.actors_mut().get_mut(actor), delta);
    } else {
        fade_stepped(world, actor);
    }
}

/// The timed fade: the elapsed time grows by `delta` up to the duration, and
/// the alpha follows the ratio of the two (up for [`FadeState::In`], down for
/// [`FadeState::OutAndDelete`]; a duration of 0 jumps to the end). The other
/// states do nothing, the fade out never deletes.
fn fade_timed(actor: &mut Actor, delta: f32) {
    let duration = actor.local_f32(TIMED_DURATION);
    let mut elapsed = actor.local_f32(TIMED_ELAPSED) + delta;
    actor.set_local_f32(TIMED_ELAPSED, elapsed);
    if duration < elapsed {
        elapsed = duration;
        actor.set_local_f32(TIMED_ELAPSED, elapsed);
    }
    match actor.presentation.fade_state() {
        FadeState::In => {
            actor.alpha = if duration != 0.0 {
                fade_progress(elapsed, duration) as u8
            } else {
                ALPHA_MAX
            };
            if actor.alpha == ALPHA_MAX {
                actor.presentation.set_fade_state(FadeState::None);
            }
        }
        FadeState::OutAndDelete => {
            actor.alpha = if duration != 0.0 {
                i32::from(ALPHA_MAX).wrapping_sub(fade_progress(elapsed, duration)) as u8
            } else {
                0
            };
            if actor.alpha == 0 {
                actor.presentation.set_fade_state(FadeState::None);
            }
        }
        FadeState::None | FadeState::Out => {}
    }
}

/// The alpha the elapsed time stands for: its ratio to the duration times 255,
/// truncated. The elapsed time was cut at the duration, so the ratio of a
/// positive duration is at most 1.
fn fade_progress(elapsed: f32, duration: f32) -> i32 {
    truncate_to_i32(elapsed / duration * f32::from(ALPHA_MAX))
}

/// The fixed-step fade: the alpha moves by 7 a frame, up for
/// [`FadeState::In`], down for the two fades out; at its end the fade state
/// is cleared, except that [`FadeState::OutAndDelete`] first asks the respawn
/// and then marks the actor for deletion.
fn fade_stepped<W: FadeWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    match this.presentation.fade_state() {
        FadeState::In => {
            let alpha = i32::from(this.alpha) + FADE_STEP;
            this.alpha = if alpha >= 256 { ALPHA_MAX } else { alpha as u8 };
            if this.alpha == ALPHA_MAX {
                this.presentation.set_fade_state(FadeState::None);
            }
        }
        FadeState::OutAndDelete => {
            fade_down(this);
            let ended = this.alpha == 0;
            if ended && !set_respawn_state(world, actor, RespawnState::WAITING) {
                world.framework_mut().mark_for_deletion(actor);
            }
        }
        FadeState::Out => {
            fade_down(this);
            if this.alpha == 0 {
                this.presentation.set_fade_state(FadeState::None);
            }
        }
        FadeState::None => {}
    }
}

/// One step of the fade out: the alpha goes down by 7 and stops at 0.
fn fade_down(actor: &mut Actor) {
    let alpha = i32::from(actor.alpha) - FADE_STEP;
    actor.alpha = if alpha < 0 { 0 } else { alpha as u8 };
}

/// Sets the actor's tint (the low byte of each component). An actor with the
/// grey tint (territory bit 2) gets the grey of the colour instead: the three
/// components added, divided by 3 and truncated, in every component.
///
/// \[D\] The original calls the grey function with one argument and relies on
/// the colour still being in the second argument register; the port passes
/// the colour.
#[doc(alias = "subaddiefade_entrypoint_11")]
pub fn set_tint<W: ActorWorld>(world: &mut W, actor: ActorIndex, colour: &IntRgb) {
    let this = world.actors_mut().get_mut(actor);
    if this.territory.grey_tint() {
        int_rgb_to_rgb8(&mut this.tint, &grey(*colour));
    } else {
        int_rgb_to_rgb8(&mut this.tint, colour);
    }
}

/// Sets the actor's tint from three components ([`set_tint`]).
///
/// \[D\] The original's second to fourth arguments are passed in the
/// registers of its caller; the C declares one parameter.
#[doc(alias = "subaddiefade_entrypoint_12")]
pub fn set_tint_components<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    r: i32,
    g: i32,
    b: i32,
) {
    set_tint(world, actor, &IntRgb { r, g, b });
}

/// Sets the actor's tint and alpha from a colour of four components (the low
/// byte of each). An actor with the grey tint (territory bit 2) gets the grey
/// of the colour's first three components in its tint instead and keeps its
/// alpha.
///
/// \[D\] As [`set_tint`]: the original passes the colour on to the grey
/// function in the second argument register.
#[doc(alias = "subaddiefade_entrypoint_13")]
pub fn set_tint_and_alpha<W: ActorWorld>(world: &mut W, actor: ActorIndex, colour: &IntRgba) {
    let this = world.actors_mut().get_mut(actor);
    if this.territory.grey_tint() {
        let rgb = IntRgb {
            r: colour.r,
            g: colour.g,
            b: colour.b,
        };
        int_rgb_to_rgb8(&mut this.tint, &grey(rgb));
    } else {
        let mut bytes = Rgba8::new(this.tint.r, this.tint.g, this.tint.b, this.alpha);
        int_rgba_to_rgba8(&mut bytes, colour);
        this.tint.r = bytes.r;
        this.tint.g = bytes.g;
        this.tint.b = bytes.b;
        this.alpha = bytes.a;
    }
}

/// Sets the actor's tint from the map's ambient colour ([`set_tint`]).
#[doc(alias = "subaddiefade_entrypoint_14")]
pub fn set_tint_from_ambient<W: ActorWorld + LightingWorld>(world: &mut W, actor: ActorIndex) {
    let ambient = world.ambient_colour();
    set_tint(world, actor, &ambient);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::math::color::Rgb8;

    #[test]
    fn the_fade_starts_set_the_state_and_keep_the_other_bits() {
        let mut actor = Actor::default();
        actor.presentation.0 = 0xFFFF_FFFF;
        actor.alpha = 200;
        actor.start_fade_in();
        assert_eq!(actor.presentation.0, 0xFFFD_FFFF);
        assert_eq!(actor.alpha(), 0);
        actor.alpha = 77;
        actor.presentation.0 = 0;
        actor.start_fade_out();
        assert_eq!(actor.presentation.0, 3 << 16);
        assert_eq!(actor.alpha(), 77);
        actor.presentation.0 = 2 << 16;
        actor.start_fade_out();
        assert_eq!(actor.presentation.fade_state(), FadeState::Out);
    }

    #[test]
    fn the_tint_is_widened() {
        let actor = Actor {
            tint: Rgb8::new(1, 2, 255),
            ..Actor::default()
        };
        assert_eq!(actor.tint_as(), IntRgb::new(1, 2, 255));
    }

    #[test]
    fn the_alpha_setters_wrap_clamp_and_stop_the_fade() {
        let mut actor = Actor::default();
        actor.presentation.set_fade_state(FadeState::Out);
        actor.set_alpha_and_stop_fade(0x1_23);
        assert_eq!(actor.alpha(), 0x23);
        assert_eq!(actor.presentation.fade_state(), FadeState::None);
        actor.add_alpha(-0x24);
        assert_eq!(actor.alpha(), 0);
        actor.add_alpha(300);
        assert_eq!(actor.alpha(), 255);
        actor.add_alpha(i32::MAX);
        assert_eq!(actor.alpha(), 0, "the sum wraps in an i32 and goes below 0");
        actor.set_alpha_clamped(-5);
        assert_eq!(actor.alpha(), 0);
        actor.set_alpha_clamped(256);
        assert_eq!(actor.alpha(), 255);
        actor.set_alpha_clamped(77);
        assert_eq!(actor.alpha(), 77);
    }

    #[test]
    fn the_fade_state_starters_keep_the_alpha() {
        let mut actor = Actor {
            alpha: 9,
            ..Actor::default()
        };
        actor.start_fade_out_and_delete();
        assert_eq!(actor.presentation.fade_state(), FadeState::OutAndDelete);
        actor.resume_fade_in();
        assert_eq!(actor.presentation.fade_state(), FadeState::In);
        assert_eq!(actor.alpha(), 9);
    }

    #[test]
    fn the_tint_and_alpha_are_widened() {
        let actor = Actor {
            tint: Rgb8::new(1, 2, 255),
            alpha: 7,
            ..Actor::default()
        };
        assert_eq!(actor.tint_and_alpha(), IntRgba::new(1, 2, 255, 7));
    }

    fn timed(state: FadeState, duration: f32, elapsed: f32) -> Actor {
        let mut actor = Actor::default();
        actor.presentation.set_fade_state(state);
        actor.set_local_f32(TIMED_DURATION, duration);
        actor.set_local_f32(TIMED_ELAPSED, elapsed);
        actor
    }

    #[test]
    fn the_timed_fade_follows_the_elapsed_time_and_ends_at_the_duration() {
        let mut actor = timed(FadeState::In, 2.0, 0.0);
        fade_timed(&mut actor, 1.0);
        assert_eq!(actor.alpha(), 127);
        assert_eq!(actor.presentation.fade_state(), FadeState::In);
        fade_timed(&mut actor, 5.0);
        assert_eq!(actor.local_f32(TIMED_ELAPSED), 2.0, "cut at the duration");
        assert_eq!(actor.alpha(), 255);
        assert_eq!(actor.presentation.fade_state(), FadeState::None);

        let mut actor = timed(FadeState::OutAndDelete, 2.0, 0.0);
        fade_timed(&mut actor, 0.5);
        assert_eq!(actor.alpha(), 255 - 63);
        fade_timed(&mut actor, 9.0);
        assert_eq!(actor.alpha(), 0);
        assert_eq!(actor.presentation.fade_state(), FadeState::None);
    }

    #[test]
    fn the_timed_fade_with_no_duration_jumps_and_the_other_states_wait() {
        let mut actor = timed(FadeState::In, 0.0, 0.0);
        fade_timed(&mut actor, 0.1);
        assert_eq!(actor.alpha(), 255);
        let mut actor = timed(FadeState::OutAndDelete, 0.0, 0.0);
        actor.alpha = 99;
        fade_timed(&mut actor, 0.1);
        assert_eq!(actor.alpha(), 0);
        let mut actor = timed(FadeState::Out, 1.0, 0.0);
        actor.alpha = 99;
        fade_timed(&mut actor, 0.5);
        assert_eq!(actor.alpha(), 99);
        assert_eq!(actor.presentation.fade_state(), FadeState::Out);
        assert_eq!(actor.local_f32(TIMED_ELAPSED), 0.5);
    }

    #[test]
    fn the_fade_down_stops_at_zero() {
        let mut actor = Actor {
            alpha: 7,
            ..Actor::default()
        };
        fade_down(&mut actor);
        assert_eq!(actor.alpha(), 0);
        actor.alpha = 6;
        fade_down(&mut actor);
        assert_eq!(actor.alpha(), 0);
        actor.alpha = 255;
        fade_down(&mut actor);
        assert_eq!(actor.alpha(), 248);
    }
}
