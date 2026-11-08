//! Smooth motion towards a target: the trapezoidal motion profile and the
//! helpers that the dynamic camera builds on it (angular approach, scalar
//! and 2D approach, a damped spring).
//!
//! Ports seven functions of five translation units of the decomp (`dd255b2`),
//! the part of the mapping's `bt_core::math` target that moves a value towards
//! a goal over time:
//!
//! | Original | TU | Rust |
//! |---|---|---|
//! | `func_800FF060` | `core2/1ED68A0.c` | [`motion_profile_step`] |
//! | `func_80111E88` | `core2/1EE9AB0.c` | [`damped_spring_step`] |
//! | `func_801127C8` | `core2/1EEC090.c` | [`approach_yaw_by_profile`] |
//! | `func_801128D4` (`core2/1EEC090.c`), `func_801158EC` (`core2/1EEEF00.c`) | | [`approach_angle`] |
//! | `func_80115EA8` | `core2/1EEF790.c` | [`approach_value_by_profile`] |
//! | `func_80116120` | `core2/1EEF790.c` | [`approach_point_by_profile`] |
//!
//! The other functions of those translation units belong to the music
//! controller, the dynamic camera and the collision code and are ported with
//! their own modules.
//!
//! # The motion profile
//!
//! [`motion_profile_step`] moves a point along a line towards a target
//! `distance` away. The motion accelerates at `accel` up to `max_speed`,
//! cruises, and brakes at `decel` (a negative number) so that it comes to rest
//! at the target; it steps this by one time step `dt`, takes the speed from
//! and returns it to the caller's `velocity`, and returns the distance moved.
//! A velocity pointing away from the target is braked to zero first. The
//! other helpers call it with their own limits: the camera's yaw
//! ([`approach_yaw_by_profile`]), its sway offset ([`approach_value_by_profile`],
//! [`approach_point_by_profile`]) and, in modules not ported yet, its position
//! and the first-person spring of the player and the cursor of the game
//! selection.
//!
//! # What the port takes as arguments
//!
//! - **The frame time.** The original reads the time step from the frame
//!   time getter (`func_800D8FF8`, [`FrameTime::delta`]); the port takes it
//!   as the `f32` argument `dt`, and the caller passes what the getter
//!   returns (see the module doc of [`crate::time`]). The oracle test sets
//!   the original's global and passes the same value.
//! - **Output pointers.** The values the original updates through pointers
//!   (`velocity`, the angle, the 2D position) are `&mut` arguments, so a
//!   store that comes before a trap in the original is made before the panic
//!   here too.
//!
//! # Equivalence decisions
//!
//! - **Duplicates.** `func_801128D4` and `func_801158EC` compute the same
//!   (the two C bodies differ only in names and in a pointer temporary that
//!   the compiler needs for the match); both are [`approach_angle`], and the
//!   specification compares each against it.
//! - **Unused arguments.** `func_801127C8` takes two further floats that it
//!   never reads (its one caller passes 50 and 3); the port leaves them out.
//!   The limits it passes to the profile (1000, -560 and 75) are literals of
//!   the C and are written as constants.
//! - **A decomp artefact in `func_801128D4` and `func_801158EC`.** They call
//!   the mirrored clamped remap with the unsigned constant `0x41200000` for
//!   the output minimum; that is the bit pattern of 10.0, and the declaration
//!   `u32` only puts it into the register in which the callee expects the
//!   float. The port passes `APPROACH_ANGLE_SLOW_SPEED`.
//! - **Dead stores.** `func_800FF060` subtracts the cruise distance and the
//!   braking distance from the remaining distance after the last place that
//!   reads it; the two subtractions are left out. They could only stop the
//!   console on an infinite operand (infinity minus infinity), which the
//!   callers' finite values do not reach.
//! - **Invalid operations.** A division of zero by zero, the square root of a
//!   negative number and infinity minus infinity stop the game on the console
//!   (B-7); the Rust code computes a NaN. The callers pass a positive
//!   acceleration and a negative deceleration, with which none of them
//!   arises (category A of the findings report).
//! - **Subnormal results (B-10).** The console flushes a subnormal result to
//!   zero and the host keeps it; `docs/DEVIATIONS.md` §5 lists the functions
//!   for which the specification finds a difference, with their
//!   reachability.
//! - **Float to int.** The angle helpers wrap an angle with
//!   [`normalize_degrees`] and [`signed_angle_difference`], which panic where
//!   the console stops the game on the float-to-int conversion (R-4.5b).
//!
//! [`FrameTime::delta`]: crate::time::FrameTime::delta

use crate::math::angle::signed_angle_difference;
use crate::math::scalar::{abs_f32, remap_clamped_mirrored};
use crate::math::trig::normalize_degrees;
use crate::math::vec2::{self, Vec2};

/// The acceleration `func_801127C8` gives the motion profile.
const YAW_PROFILE_ACCEL: f32 = 1000.0;
/// The deceleration (negative) `func_801127C8` gives the motion profile.
const YAW_PROFILE_DECEL: f32 = -560.0;
/// The speed limit `func_801127C8` gives the motion profile.
const YAW_PROFILE_MAX_SPEED: f32 = 75.0;
/// The yaw distance below which `func_801127C8` snaps to the target, in
/// degrees.
const YAW_SNAP_DISTANCE: f32 = 0.1;
/// The distance below which [`approach_value_by_profile`] snaps to the
/// target.
const VALUE_SNAP_DISTANCE: f32 = 0.001;
/// The distance below which [`approach_point_by_profile`] stops.
const POINT_STOP_DISTANCE: f32 = 0.01;
/// The speed [`approach_angle`] has at the target, as the output minimum of
/// the remap that eases the speed out inside the slow range: the float whose
/// bits the C passes as `0x41200000`.
const APPROACH_ANGLE_SLOW_SPEED: f32 = 10.0;

/// Steps a trapezoidal motion profile by `dt`: accelerate at `accel` up to
/// `max_speed`, cruise, and brake at `decel` (a negative value) to arrive at
/// rest. `distance` is the signed distance to the target; `velocity` is the
/// current signed speed and receives the new one. Returns the signed
/// distance moved in `dt`.
///
/// A speed against the direction of the target is braked first, with the
/// larger of `accel` and `-decel`. The profile is recomputed from the
/// current state on every call, so the caller may change the target or the
/// limits between calls. When the speed after the acceleration phase is zero
/// the velocity is set to zero and only the braking distance is returned.
///
/// The original keeps a local in a `volatile` to match the compiler and
/// writes two subtractions whose results nothing reads (see the module
/// documentation).
///
/// Called from `func_801127C8`, `func_80115EA8`, `func_80116120`, the
/// dynamic camera's position approach (`core2/1EE9AB0.c`), the first-person
/// spring (`overlays/bs/firstp.c`) and the game-selection cursor
/// (`overlays/ch/gameselect.c`).
#[doc(alias = "func_800FF060")]
pub fn motion_profile_step(
    distance: f32,
    velocity: &mut f32,
    accel: f32,
    decel: f32,
    max_speed: f32,
    dt: f32,
) -> f32 {
    let mut distance = distance;
    let mut dt = dt;
    // The direction of the target: the profile runs on a positive distance
    // and the signs are put back at the end.
    let direction: f32 = if distance < 0.0 { -1.0 } else { 1.0 };
    distance *= direction;
    let mut speed = *velocity * direction;

    // Brake a speed against the target first.
    let braking_time;
    let braking_distance;
    let mut speed_after_braking = speed;
    if speed < 0.0 {
        let brake_rate = {
            let positive_decel = -decel;
            if positive_decel < accel {
                accel
            } else {
                positive_decel
            }
        };
        let mut time = 0.0 - (speed / brake_rate);
        if dt < time {
            time = dt;
        }
        braking_time = time;
        speed_after_braking = (brake_rate * time) + speed;
        braking_distance = ((speed + speed_after_braking) * time) * 0.5;
    } else {
        braking_time = 0.0;
        braking_distance = 0.0;
    }

    speed = speed_after_braking;
    let squared_speed = speed_after_braking * speed_after_braking;
    distance -= braking_distance;
    dt -= braking_time;

    // The time to accelerate until the braking distance from the reached
    // speed equals the remaining distance.
    let mut acceleration_time = ((squared_speed * 0.5) + (decel * distance)) / (decel - accel);
    let new_speed_after_acceleration;
    let acceleration_distance;
    if acceleration_time > 0.0 {
        let twice_accel = 2.0 * accel;
        let squared_peak = squared_speed + twice_accel * acceleration_time;
        let mut peak = squared_peak.sqrt();
        if max_speed <= peak {
            peak = max_speed;
        }
        acceleration_time = (peak - speed) / accel;
        if dt < acceleration_time {
            acceleration_time = dt;
        }
        new_speed_after_acceleration = (accel * acceleration_time) + speed;
        acceleration_distance = ((speed + new_speed_after_acceleration) * 0.5) * acceleration_time;
    } else {
        new_speed_after_acceleration = speed;
        acceleration_time = 0.0;
        acceleration_distance = 0.0;
    }

    if new_speed_after_acceleration == 0.0 {
        *velocity = 0.0;
        return direction * braking_distance;
    }
    dt -= acceleration_time;
    speed = new_speed_after_acceleration;
    distance -= acceleration_distance;

    // Cruise while the remaining distance exceeds the braking distance.
    let cruise_time;
    let cruise_distance;
    if dt > 0.0 {
        let stopping_distance = (0.0 - (speed * speed)) / (2.0 * decel);
        if stopping_distance < distance {
            let mut time = (distance - stopping_distance) / speed;
            if dt < time {
                time = dt;
            }
            cruise_time = time;
            cruise_distance = time * speed;
        } else {
            cruise_distance = 0.0;
            cruise_time = 0.0;
        }
    } else {
        cruise_distance = 0.0;
        cruise_time = 0.0;
    }
    dt -= cruise_time;

    // Brake for the rest of the step, to rest at most.
    let final_speed;
    let deceleration_distance;
    if dt > 0.0 {
        let mut deceleration_time = dt;
        let mut new_speed = (decel * dt) + speed;
        if new_speed < 0.0 {
            new_speed = 0.0;
            deceleration_time = -speed / decel;
        }
        final_speed = new_speed;
        deceleration_distance = ((speed + new_speed) * 0.5) * deceleration_time;
    } else {
        final_speed = speed;
        deceleration_distance = 0.0;
    }
    *velocity = direction * final_speed;
    (((braking_distance + acceleration_distance) + cruise_distance) + deceleration_distance)
        * direction
}

/// Moves `value` towards `target` as a damped spring and updates `velocity`:
/// the velocity the spring wants is the distance times `stiffness`, the
/// velocity follows it at the rate `damping`, and the value advances by the
/// velocity, in steps of `dt`. The value never passes the target: when the
/// step would overshoot it, the value is set to the target and the velocity
/// to zero. At the target the velocity is set to zero.
///
/// Called by the dynamic camera for the height of its position
/// (`func_80111F70` of `core2/1EE9AB0.c`). The original reads the frame time
/// itself; the port takes it as `dt`.
#[doc(alias = "func_80111E88")]
pub fn damped_spring_step(
    target: f32,
    value: &mut f32,
    velocity: &mut f32,
    stiffness: f32,
    damping: f32,
    dt: f32,
) {
    if target == *value {
        *velocity = 0.0;
        return;
    }
    let wanted_velocity = (target - *value) * stiffness;
    let acceleration = (wanted_velocity - *velocity) * damping;
    *velocity += acceleration * dt;
    let mut next = *value + *velocity * dt;
    if target < *value {
        if next < target {
            next = target;
            *velocity = 0.0;
        }
    } else if target < next {
        next = target;
        *velocity = 0.0;
    }
    *value = next;
}

/// Turns the yaw `yaw` (degrees) towards `target_yaw` along the shortest way
/// with the motion profile of the camera (acceleration 1000, deceleration
/// -560, speed limit 75 degrees per second), updating the angular speed
/// `speed`. Within 0.1 degrees of the target the yaw snaps to it and the
/// speed is set to zero; a step that would pass the target in the direction
/// of the speed stops on it.
///
/// The original takes two more floats (its caller passes 50 and 3) that it
/// never reads; the port leaves them out. The yaw component of the dynamic
/// camera (`core2/1EEC090.c`) calls it for the request mode 1 and
/// [`approach_angle`] for the others.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`normalize_degrees`].
#[doc(alias = "func_801127C8")]
pub fn approach_yaw_by_profile(target_yaw: f32, yaw: &mut f32, speed: &mut f32, dt: f32) {
    let difference = signed_angle_difference(target_yaw, *yaw);
    let distance = abs_f32(difference);
    if YAW_SNAP_DISTANCE < distance {
        let mut step = motion_profile_step(
            difference,
            speed,
            YAW_PROFILE_ACCEL,
            YAW_PROFILE_DECEL,
            YAW_PROFILE_MAX_SPEED,
            dt,
        );
        if distance < abs_f32(step) && *speed * difference > 0.0 {
            step = difference;
            *speed = 0.0;
        }
        *yaw = normalize_degrees(*yaw + step);
    } else {
        *speed = 0.0;
        *yaw = target_yaw;
    }
}

/// Turns the angle `current` (degrees) towards `target` along the shortest
/// way at the acceleration `accel` up to `max_speed`, updating the angular
/// `velocity`. Inside `slow_range` degrees of the target the speed is not
/// accelerated but eased out: it is the mirrored clamped remap of the
/// remaining difference from 0..`slow_range` to 10..`max_speed` degrees per
/// second, so its magnitude falls to 10 at the target. A step that would pass the
/// target in the direction of the velocity stops on it. The angle is wrapped
/// into 0..=360 after the step.
///
/// When the angle equals the target the velocity is set to zero and the angle
/// is left as it is, wrapped or not.
///
/// The camera's yaw and pitch components call it with 800, 160 and 100.
/// `func_801128D4` of `core2/1EEC090.c` and `func_801158EC` of
/// `core2/1EEEF00.c` are the same function; both are this one.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`normalize_degrees`].
#[doc(alias = "func_801128D4")]
#[doc(alias = "func_801158EC")]
pub fn approach_angle(
    target: f32,
    current: &mut f32,
    velocity: &mut f32,
    accel: f32,
    max_speed: f32,
    slow_range: f32,
    dt: f32,
) {
    if target == *current {
        *velocity = 0.0;
        return;
    }
    let difference = signed_angle_difference(target, *current);
    if abs_f32(difference) < slow_range {
        *velocity = remap_clamped_mirrored(
            difference,
            0.0,
            slow_range,
            APPROACH_ANGLE_SLOW_SPEED,
            max_speed,
        );
    } else {
        let mut change = accel * dt;
        if difference < 0.0 {
            change = -change;
        }
        *velocity += change;
        if *velocity < 0.0 {
            if *velocity < -max_speed {
                *velocity = -max_speed;
            }
        } else if max_speed < *velocity {
            *velocity = max_speed;
        }
    }
    let mut step = *velocity * dt;
    let step_length = abs_f32(step);
    if (abs_f32(difference) < step_length) && ((step * difference) > 0.0) {
        *velocity = 0.0;
        step = 0.0;
        *current = target;
    }
    *current = normalize_degrees(*current + step);
}

/// Moves `value` towards `target` with the motion profile: limits
/// `max_speed`, `accel` and `decel` (negative), the speed in `velocity`.
/// Within 0.001 of the target, or when the step would reach it, the value is
/// set to the target and the velocity to zero.
///
/// The dynamic camera's sway uses it for the lateral offset with 20, 40 and
/// -10. The original names its limits `unk_3` (the speed limit), `unk_4`
/// (the acceleration) and `unk_5` (the deceleration).
#[doc(alias = "func_80115EA8")]
pub fn approach_value_by_profile(
    target: f32,
    value: &mut f32,
    velocity: &mut f32,
    max_speed: f32,
    accel: f32,
    decel: f32,
    dt: f32,
) {
    let difference = target - *value;
    let distance = abs_f32(difference);
    if VALUE_SNAP_DISTANCE < distance {
        let step = motion_profile_step(difference, velocity, accel, decel, max_speed, dt);
        if distance < abs_f32(step) {
            *velocity = 0.0;
            *value = target;
            return;
        }
        *value += step;
        return;
    }
    *velocity = 0.0;
    *value = target;
}

/// The 2D version of [`approach_value_by_profile`]: moves the point `value`
/// along the line to the point `target` with the motion profile, `velocity`
/// being the speed along the line. A step that passes the target puts the
/// point on it and sets the speed to zero. Within 0.01 of the target the
/// speed is set to zero and the point is left where it is.
///
/// The dynamic camera's sway uses it for the offset of its view with 20, 40
/// and -10.
#[doc(alias = "func_80116120")]
pub fn approach_point_by_profile(
    target: &Vec2,
    value: &mut Vec2,
    velocity: &mut f32,
    max_speed: f32,
    accel: f32,
    decel: f32,
    dt: f32,
) {
    let mut delta = Vec2::ZERO;
    vec2::subtract(&mut delta, target, value);
    let distance = vec2::length(&delta);
    if POINT_STOP_DISTANCE < distance {
        let step = motion_profile_step(distance, velocity, accel, decel, max_speed, dt);
        let ratio;
        if distance < step {
            ratio = 1.0;
            *velocity = 0.0;
        } else {
            ratio = step / distance;
        }
        value.x += delta.x * ratio;
        value.y += delta.y * ratio;
        return;
    }
    *velocity = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// Runs the profile until it is at rest; returns the distance covered and
    /// the number of steps.
    fn run_to_rest(distance: f32, accel: f32, decel: f32, max_speed: f32) -> (f32, usize) {
        let mut velocity = 0.0;
        let mut remaining = distance;
        let mut covered = 0.0;
        for steps in 1..20_000 {
            let step = motion_profile_step(remaining, &mut velocity, accel, decel, max_speed, DT);
            covered += step;
            remaining -= step;
            if velocity == 0.0 {
                return (covered, steps);
            }
        }
        panic!("the profile did not come to rest");
    }

    #[test]
    fn the_profile_arrives_at_the_target() {
        let (covered, _) = run_to_rest(100.0, 40.0, -10.0, 20.0);
        assert!((covered - 100.0).abs() < 0.01, "covered {covered}");
        let (covered, _) = run_to_rest(-100.0, 40.0, -10.0, 20.0);
        assert!((covered + 100.0).abs() < 0.01, "covered {covered}");
    }

    #[test]
    fn the_profile_never_exceeds_the_speed_limit() {
        let mut velocity = 0.0;
        let mut remaining = 500.0;
        for _ in 0..2000 {
            let step = motion_profile_step(remaining, &mut velocity, 40.0, -10.0, 20.0, DT);
            remaining -= step;
            assert!(velocity <= 20.0);
        }
    }

    #[test]
    fn a_velocity_against_the_target_is_braked_first() {
        let mut velocity = -10.0;
        let step = motion_profile_step(50.0, &mut velocity, 40.0, -10.0, 20.0, DT);
        // Braking at 40 per second² for 1/60 s: still moving away, a little.
        assert!(step < 0.0);
        assert!(velocity > -10.0);
    }

    #[test]
    fn the_spring_stops_on_the_target() {
        let mut value = 0.0;
        let mut velocity = 0.0;
        for _ in 0..3000 {
            damped_spring_step(10.0, &mut value, &mut velocity, 3.0, 8.0, DT);
            assert!(value <= 10.0);
        }
        assert!((value - 10.0).abs() < 0.01);
        damped_spring_step(value, &mut value.clone(), &mut velocity, 3.0, 8.0, DT);
        assert_eq!(velocity, 0.0);
    }

    #[test]
    fn the_value_approach_snaps_when_close() {
        let mut value = 4.9995;
        let mut velocity = 3.0;
        approach_value_by_profile(5.0, &mut value, &mut velocity, 20.0, 40.0, -10.0, DT);
        assert_eq!(value, 5.0);
        assert_eq!(velocity, 0.0);
    }

    #[test]
    fn the_point_approach_moves_along_the_line() {
        let target = Vec2::new(3.0, 4.0);
        let mut value = Vec2::ZERO;
        let mut velocity = 0.0;
        approach_point_by_profile(&target, &mut value, &mut velocity, 20.0, 40.0, -10.0, DT);
        assert!(value.x > 0.0 && value.y > 0.0);
        // On the line to (3, 4): y / x = 4 / 3.
        assert!((value.y * 3.0 - value.x * 4.0).abs() < 1.0e-6);
    }
}
