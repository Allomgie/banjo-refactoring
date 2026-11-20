//! `su/baddie/bounce.c` (the hop of a bouncing actor): wave 4a, group 3
//! (`navigation.md`, functions F38 to F40, step "rest navigation").
//!
//! The original's three entry points work on blocks of the caller's own
//! state: `subaddiebounce_entrypoint_0` and `_2` on the first eight floats of
//! an actor's kind data (a [`Hop`]), `_1` on four values of a larger block
//! (a [`Bouncer`]). The kind copies them out and in (INTERFACE §4.6), so the
//! functions take no world; the frame's time step is
//! [`FrameTime`], passed by the call site.
//!
//! **Equivalence decisions.**
//!
//! - [`Hop::plan`] counts the flight time in fixed steps of [`FLIGHT_STEP`]
//!   with a loop, as the original does: a closed form would differ in the
//!   last bits (R-4.5a). With a gravity of 0 or more and a target below, the
//!   loop has no end in the original (and here); the specification keeps the
//!   gravity negative.
//! - A flight time of 0 (a launch speed of 0 or less with the target not
//!   below the position) makes the factor `1 / 0`, infinite without a stop.
//!   The scaling then multiplies the velocity by infinity, which the console
//!   stops on for a component of 0 (`0 * infinity` is an invalid operation).
//!   The original's scaling computes all three products before it stores
//!   one (the oracle shows it: nothing is scaled when one component stops),
//!   so the port stops before any component is scaled ([`float_trap`]), after
//!   the subtraction has stored all three. The velocity is written in place
//!   for that reason (O6).
//! - The literals of the original are single-precision constants: the step
//!   `0.016666667`, the bounce factor `-0.5`.

use bt_core::math::float::float_trap;
use bt_core::math::vec3::{Vec3, add_assign, scale_assign, scale_into, subtract};
use bt_core::time::FrameTime;

/// The fixed step the flight time is counted in (the single-precision
/// constant `0.01666666754`, a sixtieth of a second).
pub const FLIGHT_STEP: f32 = 0.016_666_667;

/// The factor the vertical speed takes on a landing.
const BOUNCE_FACTOR: f32 = -0.5;

/// The state of a hop, 0x20 bytes in the original (the first eight floats
/// of the kind's own block); the kind embeds it (§4.6 of the interface plan).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hop {
    /// +0x00: where the hop ends; `target.y` is the floor it lands on.
    pub target: Vec3,
    /// +0x0C: the upward speed the hop starts with.
    pub launch_speed: f32,
    /// +0x10: the velocity; [`Hop::plan`] sets it.
    pub velocity: Vec3,
    /// +0x1C: the vertical acceleration (negative).
    pub gravity: f32,
}

impl Hop {
    /// Sets the velocity that reaches the target from `position`: the
    /// distance to the target over the flight time, with the vertical speed
    /// the launch speed.
    ///
    /// The flight time is the number of steps of [`FLIGHT_STEP`] the hop
    /// needs, counted by simulation: it goes on while the vertical speed is
    /// positive or the target lies above the height.
    ///
    /// # Panics
    ///
    /// With the console's float trap for a flight time of 0 and a zero
    /// component of the distance (see the module documentation); the
    /// distance is stored in the velocity by then, unscaled. With a gravity
    /// of 0 or more and the target below the position the loop does not end.
    #[doc(alias = "subaddiebounce_entrypoint_0")]
    pub fn plan(&mut self, position: &Vec3) {
        let mut flight_time = 0.0_f32;
        let mut speed = self.launch_speed;
        let mut height = position.y;
        while speed > 0.0 || self.target.y < height {
            height += speed * FLIGHT_STEP;
            flight_time += FLIGHT_STEP;
            speed += self.gravity * FLIGHT_STEP;
        }
        subtract(&mut self.velocity, &self.target, position);
        let factor = 1.0 / flight_time;
        let velocity = &self.velocity;
        if factor.is_infinite() && (velocity.x == 0.0 || velocity.y == 0.0 || velocity.z == 0.0) {
            float_trap(format_args!("0 * infinity scaling the hop's velocity"));
        }
        scale_assign(&mut self.velocity, factor);
        self.velocity.y = self.launch_speed;
    }

    /// Moves `position.y` for a frame; `true` when the hop touched the floor
    /// (`target.y`) in this frame or rests on it. On touching, the vertical
    /// speed is halved and turned.
    #[doc(alias = "subaddiebounce_entrypoint_2")]
    pub fn step_height(&mut self, position: &mut Vec3, time: &FrameTime) -> bool {
        let delta = time.delta();
        if self.target.y < position.y || self.velocity.y > 0.0 {
            position.y += self.velocity.y * delta;
            if position.y < self.target.y {
                position.y = self.target.y;
                self.velocity.y *= BOUNCE_FACTOR;
                return true;
            }
            self.velocity.y += self.gravity * delta;
            return false;
        }
        true
    }
}

/// A body that falls and bounces: the four values of the caller's block
/// (0x38 bytes) that [`step_bounce`] uses.
pub struct Bouncer<'a> {
    /// +0x04 of the caller's block.
    pub position: &'a mut Vec3,
    /// +0x28.
    pub velocity: &'a mut Vec3,
    /// +0x1C: the height of the floor.
    pub floor: f32,
    /// +0x34: the vertical acceleration.
    pub gravity: f32,
}

/// Moves a bouncing body for a frame; `true` when it touched the floor in
/// this frame or rests on it. On touching, the body is put on the floor, its
/// ground speed is cleared and its vertical speed is halved and turned.
#[doc(alias = "subaddiebounce_entrypoint_1")]
pub fn step_bounce(body: Bouncer<'_>, time: &FrameTime) -> bool {
    let delta = time.delta();
    let Bouncer {
        position,
        velocity,
        floor,
        gravity,
    } = body;
    if floor < position.y || velocity.y > 0.0 {
        let mut step = Vec3::ZERO;
        scale_into(&mut step, velocity, delta);
        add_assign(position, &step);
        if position.y < floor {
            position.y = floor;
            velocity.x = 0.0;
            velocity.z = 0.0;
            velocity.y *= BOUNCE_FACTOR;
            return true;
        }
        velocity.y += gravity * delta;
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_is_the_single_precision_constant() {
        assert_eq!(FLIGHT_STEP.to_bits(), 0x3C88_8889);
    }

    fn time(delta: f32) -> FrameTime {
        FrameTime::from_parts(delta, 2)
    }

    #[test]
    fn a_hop_up_and_down_lands_on_the_target_height() {
        let mut hop = Hop {
            target: Vec3::new(60.0, 0.0, -30.0),
            launch_speed: 300.0,
            gravity: -600.0,
            ..Hop::default()
        };
        hop.plan(&Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(hop.velocity.y, 300.0);
        assert!(hop.velocity.x > 0.0 && hop.velocity.z < 0.0);
        let mut position = Vec3::new(0.0, 10.0, 0.0);
        let mut touched = false;
        for _ in 0..200 {
            if hop.step_height(&mut position, &time(0.0166)) {
                touched = true;
                break;
            }
        }
        assert!(touched);
        assert_eq!(position.y, 0.0);
        assert!(hop.velocity.y >= 0.0);
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn a_zero_flight_time_and_a_zero_distance_stop() {
        let mut hop = Hop {
            target: Vec3::new(5.0, 0.0, 7.0),
            launch_speed: 0.0,
            gravity: -600.0,
            ..Hop::default()
        };
        hop.plan(&Vec3::new(5.0, 0.0, 7.0));
    }

    #[test]
    fn a_body_on_the_floor_rests_and_one_above_it_falls_and_bounces() {
        let mut position = Vec3::new(1.0, 0.0, 2.0);
        let mut velocity = Vec3::new(3.0, 0.0, 4.0);
        let rests = step_bounce(
            Bouncer {
                position: &mut position,
                velocity: &mut velocity,
                floor: 0.0,
                gravity: -100.0,
            },
            &time(0.0166),
        );
        assert!(rests);
        assert_eq!((position.x, velocity.x), (1.0, 3.0));

        let mut position = Vec3::new(1.0, 1.0, 2.0);
        let mut velocity = Vec3::new(3.0, -100.0, 4.0);
        let landed = step_bounce(
            Bouncer {
                position: &mut position,
                velocity: &mut velocity,
                floor: 0.0,
                gravity: -100.0,
            },
            &time(0.05),
        );
        assert!(landed);
        assert_eq!(position.y, 0.0);
        assert_eq!((velocity.x, velocity.y, velocity.z), (0.0, 50.0, 0.0));
    }
}
