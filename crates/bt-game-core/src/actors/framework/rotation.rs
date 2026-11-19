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
//! functions of the TU are later steps'.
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

use super::array::Actor;
use super::world::{ActorWorld, EngineWorld};
use bt_core::math::angle::{is_angle_within, turn_towards_damped, yaw_between_points};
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
