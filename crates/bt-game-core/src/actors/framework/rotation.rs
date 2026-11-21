//! The actor's rotation and its turning (`core2/1EDC070.c`): wave 4a, group 1
//! (`rotation_flags_floor.md`, §6). The actor stores pitch, yaw and roll at
//! +0x44 ([`Actor::rotation`]) and the pitch and yaw it turns towards at +0x50
//! ([`Actor::target_pitch`], [`Actor::target_yaw`]).
//!
//! Step K0-g1 ports `func_80102780` ([`Actor::rotation_angles`]),
//! `func_8010279C` ([`Actor::set_rotation`]), `func_80102924`
//! ([`Actor::set_target_yaw`]), `func_80102A04` ([`Actor::stepped_angle`]),
//! `func_80102BF8` ([`turn_yaw`]), `func_80102CF4`
//! ([`Actor::facing_target`]) and `func_80102D78` ([`yaw_towards`]); the other
//! functions of the TU are later steps'. Step K1 ports `func_801027F4`
//! ([`Actor::drawn_rotation`]), `func_8010297C`
//! ([`Actor::set_target_yaw_randomly`]), `func_80102B2C`
//! ([`Actor::turn_yaw_by`]), `func_80102D98` ([`turn_randomly`]) and
//! `func_80102844` ([`turn_towards_and_animate`]).
//!
//! Step R-g1 (the rest of the plan) ports `func_801028C4`
//! ([`Actor::face_point_damped`]), `func_80102950`
//! ([`Actor::set_target_pitch`]), `func_80102B6C` ([`Actor::turn_pitch_by`]),
//! `func_80102BAC` ([`Actor::turn_yaw_damped`]), `func_80102C58`
//! ([`Actor::turn_pitch_damped`]), `func_80102CA4` ([`Actor::pitch_reached`]),
//! `func_80102CCC` ([`Actor::yaw_reached`]), `func_80102D20`
//! ([`Actor::facing`]), `func_80102D4C` ([`Actor::pitch_within`]) and
//! `func_80102E08` ([`align_to_floor`]).
//!
//! - **\[E\]** The returned static buffer of `func_801027F4` is a value in the
//!   later port; none of the ported functions has an output pointer.
//! - **\[E\]** The setters normalise one angle after the other and store each
//!   at once, so a stop of the console (an angle of about 7.7e11 degrees or
//!   more: [`normalize_degrees`] panics) in the second or third angle leaves
//!   the first ones stored, as in the original.
//! - **\[D\]** `func_80102780` and `func_80102D78` have no `return` in the C
//!   (`func_80102CF4` neither); the first writes to its second argument, the
//!   second and the third pass the result of the callee on in the result
//!   register (checked in the C: `func_80102D78` passes its second argument
//!   on as the point to turn to). The port returns the values.
//! - **\[D\]** `func_80102CA4`, `func_80102CCC` and `func_80102D4C` have no
//!   `return` in the C; the callee's result stays in the result register
//!   (as for `func_80102CF4`), and the port returns it. The tolerance of the
//!   first two is the constant 3 degrees.
//! - **\[D\]** The parameters of the damped turn are named after their use
//!   (`factor`, `dead_zone`, `max_step`): the original passes its second
//!   argument as the fourth of `func_800F1FF0` ([`turn_towards_damped`],
//!   whose fourth parameter is the dead zone), see the report's deviations.

use super::animation::playback::{AnimationIndex, play_animation};
use super::array::{Actor, ActorIndex};
use super::world::{ActorWorld, AnimationWorld, EngineWorld, SpatialWorld};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::{
    angle_difference_magnitude, is_angle_within, slope_pitch_and_roll, turn_towards_damped,
    yaw_between_points,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::Vec3;

impl Actor {
    /// The actor's rotation: pitch, yaw, roll.
    #[doc(alias = "func_80102780")]
    pub fn rotation_angles(&self) -> Vec3 {
        self.rotation
    }

    /// Sets the actor's rotation, each angle wrapped into `[0, 360]`.
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees`], for an angle of about 7.7e11 degrees or
    /// more; the angles before it are stored.
    #[doc(alias = "func_8010279C")]
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        self.rotation.x = normalize_degrees(rotation.x);
        self.rotation.y = normalize_degrees(rotation.y);
        self.rotation.z = normalize_degrees(rotation.z);
    }

    /// Sets the yaw the actor turns towards, wrapped into `[0, 360]`.
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees`].
    #[doc(alias = "func_80102924")]
    pub fn set_target_yaw(&mut self, yaw: f32) {
        self.target_yaw = normalize_degrees(yaw);
    }

    /// The angle one step from `current` towards `target`, wrapped into
    /// `[0, 360]`: the shortest difference, limited to `max_step` in
    /// magnitude. `target` itself comes back when the angles are equal, and,
    /// for an actor whose turn snaps ([`BehaviourFlags::snaps_turn`]), when
    /// the difference is 50 degrees or more in either direction (`>= 50` or
    /// `< -50`). A difference equal to the step takes the step either way.
    ///
    /// The step is an `int` in the original: it is compared as a float, and
    /// its negation is made in integers (so `i32::MIN` stays negative).
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees`] and [`normalize_degrees_signed`].
    ///
    /// [`BehaviourFlags::snaps_turn`]: super::flags::BehaviourFlags::snaps_turn
    #[doc(alias = "func_80102A04")]
    pub fn stepped_angle(&self, current: f32, target: f32, max_step: i32) -> f32 {
        if target == current {
            return current;
        }
        let difference = normalize_degrees_signed(target - current);
        // Not a range test: a comparison with a NaN is false either way.
        #[allow(clippy::manual_range_contains)]
        let beyond_the_snap = difference >= 50.0 || difference < -50.0;
        if self.behaviour.snaps_turn() && beyond_the_snap {
            return target;
        }
        let (step, negative_step) = (max_step as f32, max_step.wrapping_neg() as f32);
        let limited = if difference > 0.0 {
            if difference < step { difference } else { step }
        } else if difference > negative_step {
            difference
        } else {
            negative_step
        };
        normalize_degrees(limited + current)
    }

    /// Whether the actor's yaw is within `tolerance` of the yaw it turns
    /// towards (strictly smaller).
    ///
    /// # Panics
    ///
    /// As [`is_angle_within`].
    #[doc(alias = "func_80102CF4")]
    pub fn facing_target(&self, tolerance: f32) -> bool {
        is_angle_within(self.rotation.y, self.target_yaw, tolerance)
    }

    /// The rotation the actor is drawn with: its rotation, with the pitch
    /// negated for a mirrored actor (components bit 31).
    #[doc(alias = "func_801027F4")]
    pub fn drawn_rotation(&self) -> Vec3 {
        let mut rotation = self.rotation;
        if self.components.is_mirrored() {
            rotation.x = -rotation.x;
        }
        rotation
    }

    /// Sets the target yaw to `yaw` plus a random offset of up to the
    /// range between the two offsets, and moves it away from `yaw` by the
    /// minimum offset: the offset is twice the next random number's distance
    /// from one half, times the range; the target yaw is `yaw + offset`,
    /// plus the minimum offset for an offset of 0 or more and less it below
    /// ([`set_target_yaw`](Self::set_target_yaw)).
    ///
    /// # Panics
    ///
    /// As [`set_target_yaw`](Self::set_target_yaw) (for a target yaw of about
    /// 7.7e11 degrees or more).
    #[doc(alias = "func_8010297C")]
    pub fn set_target_yaw_randomly(
        &mut self,
        rng: &mut Rng,
        yaw: f32,
        min_offset: f32,
        max_offset: f32,
    ) {
        let unit = rng.next_unit();
        self.set_target_yaw_by_unit(unit, yaw, min_offset, max_offset);
    }

    /// The part of [`set_target_yaw_randomly`](Self::set_target_yaw_randomly)
    /// after the random number.
    fn set_target_yaw_by_unit(&mut self, unit: f32, yaw: f32, min_offset: f32, max_offset: f32) {
        let offset = 2.0 * ((unit - 0.5) * (max_offset - min_offset));
        let pushed = if offset >= 0.0 {
            min_offset
        } else {
            -min_offset
        };
        self.set_target_yaw(pushed + (yaw + offset));
    }

    /// Turns the yaw towards the target yaw by at most `max_step` degrees
    /// (the step is truncated to a whole number; [`stepped_angle`](Self::stepped_angle)).
    ///
    /// # Panics
    ///
    /// If `max_step` does not fit an `i32` (the console stops there, before
    /// anything is stored), and as [`stepped_angle`](Self::stepped_angle).
    #[doc(alias = "func_80102B2C")]
    pub fn turn_yaw_by(&mut self, max_step: f32) {
        let step = truncate_to_i32(max_step);
        self.rotation.y = self.stepped_angle(self.rotation.y, self.target_yaw, step);
    }

    /// Sets the pitch the actor turns towards, wrapped into `[0, 360]`.
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees`].
    #[doc(alias = "func_80102950")]
    pub fn set_target_pitch(&mut self, pitch: f32) {
        self.target_pitch = normalize_degrees(pitch);
    }

    /// Turns the pitch towards the target pitch by at most `max_step`
    /// degrees (the step is truncated to a whole number;
    /// [`stepped_angle`](Self::stepped_angle)).
    ///
    /// # Panics
    ///
    /// As [`turn_yaw_by`](Self::turn_yaw_by).
    #[doc(alias = "func_80102B6C")]
    pub fn turn_pitch_by(&mut self, max_step: f32) {
        let step = truncate_to_i32(max_step);
        self.rotation.x = self.stepped_angle(self.rotation.x, self.target_pitch, step);
    }

    /// Turns the yaw towards the target yaw, damped: `factor` times the
    /// shortest difference, no step beyond `max_step`, and the target itself
    /// inside the `dead_zone` ([`turn_towards_damped`]).
    ///
    /// # Panics
    ///
    /// As [`turn_towards_damped`]; the yaw stays then.
    #[doc(alias = "func_80102BAC")]
    pub fn turn_yaw_damped(&mut self, factor: f32, dead_zone: f32, max_step: f32) {
        self.rotation.y = turn_towards_damped(
            self.rotation.y,
            self.target_yaw,
            factor,
            dead_zone,
            max_step,
        );
    }

    /// Turns the pitch towards the target pitch, damped
    /// ([`turn_yaw_damped`](Self::turn_yaw_damped) on the pitch).
    ///
    /// # Panics
    ///
    /// As [`turn_towards_damped`]; the pitch stays then.
    #[doc(alias = "func_80102C58")]
    pub fn turn_pitch_damped(&mut self, factor: f32, dead_zone: f32, max_step: f32) {
        self.rotation.x = turn_towards_damped(
            self.rotation.x,
            self.target_pitch,
            factor,
            dead_zone,
            max_step,
        );
    }

    /// Turns the yaw, damped, towards the yaw to a point: the target yaw is
    /// the yaw to the point (not wrapped again), the yaw turns as in
    /// [`turn_yaw_damped`](Self::turn_yaw_damped).
    ///
    /// # Panics
    ///
    /// As [`yaw_towards`] and [`turn_towards_damped`]. The target yaw is
    /// stored before the turn, which can stop.
    #[doc(alias = "func_801028C4")]
    pub fn face_point_damped(&mut self, target: &Vec3, factor: f32, dead_zone: f32, max_step: f32) {
        self.target_yaw = yaw_towards(self, target);
        self.turn_yaw_damped(factor, dead_zone, max_step);
        // The original asks for the difference of the new yaw and the target
        // yaw and drops it. Both lie in [0, 360] or are the same unwrapped
        // value, so the wrap cannot stop here when the turn did not.
        let _ = angle_difference_magnitude(self.rotation.y, self.target_yaw);
    }

    /// Whether the pitch is within 3 degrees of the target pitch (strictly
    /// smaller).
    ///
    /// # Panics
    ///
    /// As [`is_angle_within`].
    #[doc(alias = "func_80102CA4")]
    pub fn pitch_reached(&self) -> bool {
        is_angle_within(self.rotation.x, self.target_pitch, 3.0)
    }

    /// Whether the yaw is within 3 degrees of the target yaw (strictly
    /// smaller).
    ///
    /// # Panics
    ///
    /// As [`is_angle_within`].
    #[doc(alias = "func_80102CCC")]
    pub fn yaw_reached(&self) -> bool {
        is_angle_within(self.rotation.y, self.target_yaw, 3.0)
    }

    /// Whether the yaw is within `tolerance` of the given yaw (strictly
    /// smaller).
    ///
    /// # Panics
    ///
    /// As [`is_angle_within`].
    #[doc(alias = "func_80102D20")]
    pub fn facing(&self, tolerance: f32, yaw: f32) -> bool {
        is_angle_within(self.rotation.y, yaw, tolerance)
    }

    /// Whether the pitch is within `tolerance` of the target pitch (strictly
    /// smaller).
    ///
    /// # Panics
    ///
    /// As [`is_angle_within`].
    #[doc(alias = "func_80102D4C")]
    pub fn pitch_within(&self, tolerance: f32) -> bool {
        is_angle_within(self.rotation.x, self.target_pitch, tolerance)
    }
}

/// Turns the actor's yaw towards the yaw it turns to, damped
/// ([`turn_towards_damped`]) with the dead zone and the largest step scaled
/// by the frame's time step.
///
/// # Panics
///
/// As [`turn_towards_damped`]; the yaw stays then.
#[doc(alias = "func_80102BF8")]
pub fn turn_yaw<W>(
    world: &mut W,
    actor: super::array::ActorIndex,
    factor: f32,
    dead_zone: f32,
    max_step: f32,
) where
    W: ActorWorld + EngineWorld,
{
    let delta = world.frame_time().delta();
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = turn_towards_damped(
        this.rotation.y,
        this.target_yaw,
        factor,
        delta * dead_zone,
        delta * max_step,
    );
}

/// The yaw from the actor to a point (`func_800F1DF4` from the actor's
/// position).
///
/// # Panics
///
/// As [`yaw_between_points`].
#[doc(alias = "func_80102D78")]
pub fn yaw_towards(actor: &Actor, target: &Vec3) -> f32 {
    yaw_between_points(&actor.position, target)
}

/// On the frames the actor's index picks (the frame counter masked
/// equals `value` when ANDed with the marker's number and `mask`), with the
/// given chance, turns the target yaw randomly from the actor's current yaw
/// ([`Actor::set_target_yaw_randomly`]). Returns whether it did.
///
/// The chance is drawn only when the frame test passes.
///
/// # Panics
///
/// If the actor has no marker, and as [`Actor::set_target_yaw_randomly`].
#[doc(alias = "func_80102D98")]
pub fn turn_randomly<W>(
    world: &mut W,
    actor: ActorIndex,
    mask: u32,
    value: u32,
    chance: f32,
    min_offset: f32,
    max_offset: f32,
) -> bool
where
    W: ActorWorld + EngineWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let number = i32::from(world.markers().get(marker).stamp.number());
    let masked = world.frame_counter().masked(number & mask as i32);
    if masked != value as i32 {
        return false;
    }
    if !world.rng_mut().chance(chance) {
        return false;
    }
    let unit = world.rng_mut().next_unit();
    let this = world.actors_mut().get_mut(actor);
    let yaw = this.rotation.y;
    this.set_target_yaw_by_unit(unit, yaw, min_offset, max_offset);
    true
}

/// Turns the actor towards a point: its target yaw is the yaw to the point, its
/// yaw turns by at most `max_step` towards it ([`Actor::turn_yaw_by`]); once it
/// faces the target within 10 degrees, plays the animation (if there is one)
/// and returns true.
///
/// # Panics
///
/// As [`Actor::turn_yaw_by`] and
/// [`play_animation`].
#[doc(alias = "func_80102844")]
pub fn turn_towards_and_animate<W>(
    world: &mut W,
    actor: ActorIndex,
    max_step: f32,
    animation: Option<AnimationIndex>,
    target: &Vec3,
) -> bool
where
    W: AnimationWorld + EngineWorld,
{
    let this = world.actors_mut().get_mut(actor);
    this.set_target_yaw(yaw_towards(this, target));
    this.turn_yaw_by(max_step);
    if !this.facing_target(10.0) {
        return false;
    }
    if let Some(animation) = animation {
        play_animation(world, actor, animation);
    }
    true
}

/// Aligns the actor to the floor below it: a ray from 50 above to 50 below
/// its position; on a hit the actor's height is the hit's, and, if the
/// slope has a direction, its pitch and roll are the slope's for the actor's
/// yaw. Returns whether the slope was applied.
///
/// # Panics
///
/// As `slope_pitch_and_roll` (a yaw or a normal it stops at); the height is
/// stored before.
#[doc(alias = "func_80102E08")]
pub fn align_to_floor<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    let this = world.actors().get(actor);
    let (position, filter) = (this.position, this.collision_filter);
    let mut start = position;
    let mut end = position;
    start.y += 50.0;
    end.y -= 50.0;
    let mut normal = Vec3::ZERO;
    if world
        .map_segment_hit(&start, &mut end, &mut normal, SurfaceFlags(filter))
        .is_none()
    {
        return false;
    }
    let this = world.actors_mut().get_mut(actor);
    this.position.y = end.y;
    let mut angles = Vec3::ZERO;
    if !slope_pitch_and_roll(&mut angles, &normal, this.rotation.y, 1.0) {
        return false;
    }
    this.rotation.x = angles.x;
    this.rotation.z = angles.z;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor_with_yaw(yaw: f32, target_yaw: f32) -> Actor {
        Actor {
            rotation: Vec3 {
                x: 1.0,
                y: yaw,
                z: 3.0,
            },
            target_yaw,
            ..Actor::default()
        }
    }

    #[test]
    fn the_rotation_is_read_and_set_wrapped() {
        let mut actor = Actor::default();
        actor.set_rotation(&Vec3 {
            x: -10.0,
            y: 370.0,
            z: 45.0,
        });
        assert_eq!(
            actor.rotation_angles(),
            Vec3 {
                x: 350.0,
                y: 10.0,
                z: 45.0
            }
        );
    }

    #[test]
    fn a_stop_in_the_third_angle_leaves_the_first_two_stored() {
        let mut actor = Actor::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor.set_rotation(&Vec3 {
                x: 1.0,
                y: 2.0,
                z: 1.0e12,
            });
        }));
        assert!(result.is_err());
        assert_eq!((actor.rotation.x, actor.rotation.y), (1.0, 2.0));
        assert_eq!(actor.rotation.z, 0.0);
    }

    #[test]
    fn the_target_yaw_is_wrapped() {
        let mut actor = Actor::default();
        actor.set_target_yaw(-90.0);
        assert_eq!(actor.target_yaw, 270.0);
    }

    #[test]
    fn the_step_is_limited_either_way_and_equal_angles_return_unwrapped() {
        let actor = Actor::default();
        assert_eq!(actor.stepped_angle(10.0, 10.0, 5), 10.0);
        assert_eq!(actor.stepped_angle(400.0, 400.0, 5), 400.0);
        assert_eq!(actor.stepped_angle(10.0, 40.0, 5), 15.0);
        assert_eq!(actor.stepped_angle(40.0, 10.0, 5), 35.0);
        assert_eq!(actor.stepped_angle(10.0, 12.0, 5), 12.0);
        assert_eq!(actor.stepped_angle(350.0, 10.0, 30), 10.0);
        assert_eq!(actor.stepped_angle(10.0, 350.0, 5), 5.0);
        // A step of 0 stays.
        assert_eq!(actor.stepped_angle(10.0, 40.0, 0), 10.0);
    }

    #[test]
    fn a_snapping_actor_jumps_at_fifty_degrees_in_either_direction() {
        let mut actor = Actor::default();
        actor.behaviour.0 = 1 << 4;
        assert_eq!(actor.stepped_angle(0.0, 50.0, 5), 50.0);
        assert_eq!(actor.stepped_angle(0.0, 49.0, 5), 5.0);
        assert_eq!(actor.stepped_angle(50.0, 0.0, 5), 45.0);
        // -50 is not below -50: it steps.
        assert_eq!(actor.stepped_angle(100.0, 50.0, 5), 95.0);
        assert_eq!(actor.stepped_angle(100.0, 49.0, 5), 49.0);
    }

    #[test]
    fn the_negated_integer_step_wraps_for_the_smallest_integer() {
        let actor = Actor::default();
        // The negation of i32::MIN is i32::MIN: the step is -2^31 either way.
        assert_eq!(actor.stepped_angle(10.0, 5.0, i32::MIN), 5.0);
    }

    #[test]
    fn facing_the_target_is_a_strict_comparison() {
        let actor = actor_with_yaw(10.0, 14.0);
        assert!(actor.facing_target(4.5));
        assert!(!actor.facing_target(4.0));
        assert!(actor_with_yaw(359.0, 1.0).facing_target(3.0));
    }
}

#[cfg(test)]
mod k1_tests {
    use super::*;

    #[test]
    fn a_mirrored_actor_is_drawn_with_its_pitch_negated() {
        let mut actor = Actor {
            rotation: Vec3 {
                x: 10.0,
                y: 20.0,
                z: 30.0,
            },
            ..Actor::default()
        };
        assert_eq!(actor.drawn_rotation(), actor.rotation);
        actor.components.set_mirrored(true);
        assert_eq!(
            actor.drawn_rotation(),
            Vec3 {
                x: -10.0,
                y: 20.0,
                z: 30.0
            }
        );
    }

    #[test]
    fn the_random_target_yaw_adds_the_offset_and_pushes_by_the_minimum() {
        let mut actor = Actor::default();
        // A unit of 0.75: the offset is 2 * (0.25 * (6 - 2)) = 2.
        actor.set_target_yaw_by_unit(0.75, 100.0, 2.0, 6.0);
        assert_eq!(actor.target_yaw, 104.0);
        // A unit of 0.25: the offset is -2, so the minimum is subtracted.
        actor.set_target_yaw_by_unit(0.25, 100.0, 2.0, 6.0);
        assert_eq!(actor.target_yaw, 96.0);
        // An offset of exactly 0 adds the minimum.
        actor.set_target_yaw_by_unit(0.5, 100.0, 2.0, 6.0);
        assert_eq!(actor.target_yaw, 102.0);
    }

    #[test]
    fn turning_by_a_step_truncates_the_step_first() {
        let mut actor = Actor {
            rotation: Vec3 {
                x: 0.0,
                y: 10.0,
                z: 0.0,
            },
            target_yaw: 90.0,
            ..Actor::default()
        };
        actor.turn_yaw_by(5.9);
        assert_eq!(actor.rotation.y, 15.0);
        actor.turn_yaw_by(0.5);
        assert_eq!(actor.rotation.y, 15.0, "a step of 0.5 is 0");
    }

    #[test]
    #[should_panic]
    fn a_step_beyond_the_integer_range_stops_before_the_store() {
        let mut actor = Actor::default();
        actor.turn_yaw_by(3.0e9);
    }
}

#[cfg(test)]
mod rg_tests {
    use super::*;

    fn turning(pitch: f32, target_pitch: f32, yaw: f32, target_yaw: f32) -> Actor {
        Actor {
            rotation: Vec3 {
                x: pitch,
                y: yaw,
                z: 7.0,
            },
            target_pitch,
            target_yaw,
            ..Actor::default()
        }
    }

    #[test]
    fn the_target_pitch_is_wrapped_and_stops_for_a_huge_angle() {
        let mut actor = Actor::default();
        actor.set_target_pitch(-90.0);
        assert_eq!(actor.target_pitch, 270.0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor.set_target_pitch(1.0e12);
        }));
        assert!(result.is_err());
        assert_eq!(actor.target_pitch, 270.0);
    }

    #[test]
    fn the_pitch_turns_by_the_truncated_step_and_stops_before_the_store() {
        let mut actor = turning(10.0, 90.0, 0.0, 0.0);
        actor.turn_pitch_by(5.9);
        assert_eq!(actor.rotation.x, 15.0);
        actor.turn_pitch_by(0.5);
        assert_eq!(actor.rotation.x, 15.0, "a step of 0.5 is 0");
        assert_eq!((actor.rotation.y, actor.rotation.z), (0.0, 7.0));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor.turn_pitch_by(3.0e9);
        }));
        assert!(result.is_err());
        assert_eq!(actor.rotation.x, 15.0);
    }

    #[test]
    fn the_damped_turns_move_their_own_angle_towards_their_own_target() {
        let mut actor = turning(0.0, 100.0, 0.0, 40.0);
        actor.turn_yaw_damped(0.5, 1.0, 100.0);
        assert_eq!((actor.rotation.x, actor.rotation.y), (0.0, 20.0));
        actor.turn_pitch_damped(0.5, 1.0, 30.0);
        assert_eq!((actor.rotation.x, actor.rotation.y), (30.0, 20.0));
        // Inside the dead zone the target itself comes back.
        actor.turn_pitch_damped(0.5, 40.0, 100.0);
        assert_eq!(actor.rotation.x, 100.0);
    }

    #[test]
    fn the_reached_tests_are_strict_and_each_has_its_own_tolerance() {
        let actor = turning(10.0, 12.5, 10.0, 12.5);
        assert!(actor.pitch_reached() && actor.yaw_reached());
        let actor = turning(10.0, 13.0, 10.0, 13.0);
        assert!(!actor.pitch_reached() && !actor.yaw_reached());
        let actor = turning(10.0, 14.0, 20.0, 99.0);
        assert!(actor.pitch_within(4.5) && !actor.pitch_within(4.0));
        assert!(actor.facing(10.5, 10.0) && actor.facing(10.5, 29.0));
        assert!(!actor.facing(9.0, 29.0));
        assert!(!actor.facing(0.0, 20.0));
        assert!(actor.facing(1.0, 20.0));
    }

    #[test]
    fn facing_a_point_stores_the_target_yaw_unwrapped_and_turns_damped() {
        let mut actor = Actor::default();
        // The same point: the yaw to it is the callee's answer for a zero
        // difference.
        let here = actor.position;
        actor.face_point_damped(&here, 1.0, 0.0, 100.0);
        assert_eq!(actor.target_yaw, yaw_towards(&actor, &here));
        assert_eq!(actor.rotation.y, actor.target_yaw);
        let mut actor = turning(0.0, 0.0, 350.0, 0.0);
        actor.position = Vec3::ZERO;
        let east = Vec3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        };
        let yaw = yaw_towards(&actor, &east);
        actor.face_point_damped(&east, 1.0, 0.0, 5.0);
        assert_eq!(actor.target_yaw, yaw);
        assert_eq!(
            actor.rotation.y,
            turn_towards_damped(350.0, yaw, 1.0, 0.0, 5.0)
        );
    }

    mod floor_alignment {
        use super::*;
        use crate::actors::framework::array::Actors;
        use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
        use crate::actors::framework::props::{NodePropRef, PropRange};
        use crate::actors::framework::world::{CubeRef, Framework};
        use crate::world::spatial::TriangleHit;
        use bt_core::math::vec3::IntVec3;

        /// A world whose map query hits at a fixed height (or misses) with a
        /// fixed normal, and logs the segment and the filter it was given.
        #[derive(Default)]
        struct SlopeWorld {
            framework: Framework,
            hit: Option<(f32, Vec3)>,
            asked: Vec<(Vec3, Vec3, u32)>,
        }

        impl ActorWorld for SlopeWorld {
            fn framework(&self) -> &Framework {
                &self.framework
            }
            fn framework_mut(&mut self) -> &mut Framework {
                &mut self.framework
            }
            fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
                unreachable!("the floor alignment asks no kind")
            }
            fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
                unreachable!("the floor alignment asks no kind")
            }
        }

        macro_rules! unreached {
            ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
                $(
                    #[allow(unused_variables)]
                    fn $name(&mut self $(, $arg: $ty)*) -> $ret {
                        unreachable!(concat!("align_to_floor does not call ", stringify!($name)))
                    }
                )*
            };
        }

        impl crate::actors::framework::world::GridWorld for SlopeWorld {
            k0d_prop_range_change_unreached!("the K0-D additions");
            k0d_grid_world_stubs!("the K0-D additions");

            unreached_spatial_extras_grid!("the floor alignment test of rotation");

            fn node_range(&self, _: CubeRef) -> PropRange {
                unreachable!("align_to_floor does not call node_range")
            }

            fn prop_range(&self, _: CubeRef) -> PropRange {
                unreachable!("align_to_floor does not call prop_range")
            }

            unreached! {
                fn cube_id(&mut self, cube: CubeRef) -> i32;
                fn cube_by_id(&mut self, id: i32) -> CubeRef;
                fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
                fn cube_id_at(&mut self, position: &IntVec3) -> i32;
                fn outside_cube(&mut self) -> CubeRef;
                fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
                fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
                fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
                fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
                fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
                fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
                fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
            }
        }

        impl crate::actors::framework::world::GeometryWorld for SlopeWorld {
            k0d_geometry_world_stubs!("the K0-D additions");

            unreached_spatial_extras_geo!("the floor alignment test of rotation");

            fn map_segment_hit(
                &mut self,
                from: &Vec3,
                to: &mut Vec3,
                normal: &mut Vec3,
                skip: SurfaceFlags,
            ) -> Option<TriangleHit> {
                self.asked.push((*from, *to, skip.0));
                let (height, hit_normal) = self.hit?;
                to.y = height;
                *normal = hit_normal;
                Some(TriangleHit::default())
            }

            unreached! {
                fn last_hit_vertices(&mut self) -> [Vec3; 3];
                fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
            }
        }

        impl crate::actors::framework::world::ZoneWorld for SlopeWorld {
            k0d_zone_world_stubs!("the K0-D additions");

            unreached_spatial_extras_zone!("the floor alignment test of rotation");

            unreached! {
                fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;
                fn territory_group_at(&mut self, position: &Vec3) -> i32;
            }
        }

        fn slope_world(hit: Option<(f32, Vec3)>) -> SlopeWorld {
            let actor = Actor {
                position: Vec3 {
                    x: 10.0,
                    y: 100.0,
                    z: -20.0,
                },
                rotation: Vec3 {
                    x: 1.0,
                    y: 30.0,
                    z: 3.0,
                },
                collision_filter: 0x44,
                ..Actor::default()
            };
            let mut world = SlopeWorld {
                hit,
                ..SlopeWorld::default()
            };
            world.framework.actors = Actors::from_actors(vec![actor]);
            world
        }

        #[test]
        fn the_ray_runs_from_50_above_to_50_below_with_the_actors_filter() {
            let mut world = slope_world(None);
            assert!(!align_to_floor(&mut world, ActorIndex(0)));
            let (from, to, filter) = world.asked[0];
            assert_eq!((from.x, from.y, from.z), (10.0, 150.0, -20.0));
            assert_eq!((to.x, to.y, to.z), (10.0, 50.0, -20.0));
            assert_eq!(filter, 0x44);
            // A miss changes nothing.
            let actor = world.framework.actors.get(ActorIndex(0));
            assert_eq!(actor.position.y, 100.0);
            assert_eq!((actor.rotation.x, actor.rotation.z), (1.0, 3.0));
        }

        #[test]
        fn a_flat_floor_sets_the_height_only() {
            let up = Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            };
            let mut world = slope_world(Some((77.0, up)));
            assert!(!align_to_floor(&mut world, ActorIndex(0)));
            let actor = world.framework.actors.get(ActorIndex(0));
            assert_eq!(actor.position.y, 77.0);
            assert_eq!((actor.rotation.x, actor.rotation.z), (1.0, 3.0));
        }

        // The slope itself (`slope_pitch_and_roll`) reads the arcsine index that
        // the platform installs from the ROM, so no unit test reaches it; the
        // oracle test compares it (400 cases, hit and miss, with and without a
        // slope direction).
    }
}
