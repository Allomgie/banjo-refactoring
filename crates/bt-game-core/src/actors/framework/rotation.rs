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
//! - **\[D\]** The parameters of the damped turn are named after their use
//!   (`factor`, `dead_zone`, `max_step`): the original passes its second
//!   argument as the fourth of `func_800F1FF0` ([`turn_towards_damped`],
//!   whose fourth parameter is the dead zone), see the report's deviations.

use super::animation::playback::{AnimationIndex, play_animation};
use super::array::{Actor, ActorIndex};
use super::world::{ActorWorld, AnimationWorld, EngineWorld};
use bt_core::math::angle::{is_angle_within, turn_towards_damped, yaw_between_points};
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
