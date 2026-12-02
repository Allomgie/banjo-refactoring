//! `actors::player::states::first_person::movement` (TU `bs/firstp.c`): the first-person
//! mover. Four modes (plain, held, strafe, orbit) set the gravity and the physics type; the
//! physics' integrators 16 and 17 call [`update_first_person_movement`] each frame, which steps
//! the strafe or the orbit and the velocity relative to the facing; the walk targets come from
//! the stick's trends and the character's profile; a few integrators (a ramp, a braking and an
//! accelerating arc segment, a spring travel, a carry halving) serve the pitch, the yaw and the
//! strafe; three walk zones choose and pace the walk loop and the footsteps.
//!
//! Declared empty by wave 4d's step 4d-0; the plan `plans/4d/s5/movement.md` fills it. All
//! thirty functions of the plan are here: the ROM rows ([`FirstPersonTables::walk_thresholds`],
//! [`FirstPersonTables::stop_animation`], [`FirstPersonTables::zone_animation`]), the pace of
//! both animations, the five integrators, the movement modes, the relative velocity, the strafe
//! and the orbit, the walk zones and the turn.
//!
//! Equivalence decisions:
//! - The integrators are pure functions over values (O6): the original's pointer parameters
//!   come back in a tuple, in the original's order (the distance first, then the new value), and
//!   the callers store them in the original's order (O7).
//! - The two ROM-row getters of the zones' animations (`func_80802560`, `func_80802594`) are one
//!   function over the zone. Rows come back by reference (O14), as the profile's.
//! - The mover reads the physics block directly (`Player::physics`): its position, velocity,
//!   step, target speed and target yaw; what the physics does with a mode (the mode's enter and
//!   leave functions, the default gravity) is its own ([`physics::set_physics_mode`],
//!   [`physics::reset_physics`]).
//! - Services that cannot be a method of the player's data are the narrow trait
//!   [`MovementServices`] (the frame's unclamped time step, the map option test and the
//!   footsteps); the concrete world implements it by calling their owners.
//! - `func_80805F68` and `func_80806774` call the physics without the player (`func_8009B4FC()`,
//!   `func_8009B7C0()` in the C): the register still holds the player, so the port passes it
//!   (category D of the plan). The physics' stop takes no player in the port.
//! - `func_800137C4` and `func_80013788` read the global words the last call of the shared sine
//!   routine left (the C passes them an argument they ignore): [`sin_cos_radians`] returns both.
//!
//! Glitch candidates (panics, one row each in DEVIATIONS): a character outside the six rows
//! (G-2, as the other getters); a walk zone beyond 2 (the original's row is whatever the stack
//! held); an argument of the arc segments that leaves the arcsine's table (`bt_core::math::trig`).

use super::viewmodel::{
    hold_view_model_animation, play_idle_loop, play_loop_at_current_time, play_view_model_animation,
};
use super::{
    FirstPersonCharacter, FirstPersonStateBounds, FirstPersonTables, MovementMode, character,
    memory, memory_mut, tables,
};
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::physics;
use crate::actors::player::{PlayerPhysicsMode, PlayerSlot, PlayersState};
use bt_core::math::motion::motion_profile_step;
use bt_core::math::scalar::{clamp_f32, clamp_symmetric, lerp_mirrored, max_f32};
use bt_core::math::trig::{
    arccos_radians, arcsin_radians, atan2_degrees, atan2_degrees_with_hypot, cos_degrees,
    cos_radians, normalize_degrees_signed, sin_cos_degrees, sin_cos_radians, sin_radians,
};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::controller::{Direction, PlaybackType};

// ================================================================== tables

/// The movement's ROM tables, one row per character: `D_8080AFFC` (the walk's two thresholds),
/// `D_8080B02C` (the animation of the stop), `D_8080B038` and `D_8080B080` (the animations of
/// the walk and of the run, 12-byte rows). The values are the build's (D-11, R-1.10: none of
/// them is in the code).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovementTables {
    /// `D_8080AFFC`: where the walk starts and where the run starts, as fractions of the speed.
    pub thresholds: Vec<[f32; 2]>,
    /// `D_8080B02C`: the animation that plays when the walk stops.
    pub stop_animations: Vec<i16>,
    /// `D_8080B038` (the walk) and `D_8080B080` (the run).
    pub zone_animations: [Vec<ZoneAnimation>; 2],
}

/// A walk zone's loop: the animation and the two durations of one run (slow, fast).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneAnimation {
    pub animation: i16,
    pub durations: [f32; 2],
}

impl FirstPersonTables {
    /// The character's two walk thresholds (`func_808024B0`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_808024B0_bsfirstp")]
    pub fn walk_thresholds(&self, character: FirstPersonCharacter) -> &[f32; 2] {
        let rows = &self.movement.thresholds;
        &rows[character.row("walk thresholds", rows.len())]
    }

    /// The animation that plays when the character stops walking (`func_80802534`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802534_bsfirstp")]
    pub fn stop_animation(&self, character: FirstPersonCharacter) -> i16 {
        let rows = &self.movement.stop_animations;
        rows[character.row("stop animation", rows.len())]
    }

    /// The character's loop of the walk zone 1 (`func_80802560`) or 2 (`func_80802594`).
    ///
    /// # Panics
    ///
    /// For a zone other than 1 and 2 (the zone 0 plays no loop of its own), or for a character
    /// outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802560_bsfirstp")]
    #[doc(alias = "func_80802594_bsfirstp")]
    pub fn zone_animation(&self, zone: u8, character: FirstPersonCharacter) -> &ZoneAnimation {
        let rows = match zone {
            1 => &self.movement.zone_animations[0],
            2 => &self.movement.zone_animations[1],
            other => panic!("first_person: the walk zone {other} has no animation row"),
        };
        &rows[character.row("zone animation", rows.len())]
    }
}

// ================================================================== services

/// What the mover asks of the rest of the game and of the first person's neighbours, and the
/// player's data does not answer. The concrete world implements it by calling the owners.
pub trait MovementServices {
    /// The frame's time step without the clamp (`func_800D9004`, `FrameTime::unclamped_delta`).
    fn unclamped_delta(&mut self) -> f32;

    /// Whether the map is a split-screen map (`func_800EA068` with the option 0x20,
    /// `MapOptions::SPLIT_SCREEN`): the walk makes no footstep there.
    fn is_split_screen_map(&mut self) -> bool;

    /// The footstep sound of the walk at a frame of the animation (`func_800A2CE8`, the
    /// owner is `effects::footsteps::step_at_frame`).
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
}

/// The bound of the mover's functions: the first person's bundle and its services.
pub trait MovementBounds: FirstPersonStateBounds + MovementServices {}

impl<W> MovementBounds for W where W: FirstPersonStateBounds + MovementServices {}

// ================================================================== constants

/// The arcs' literal for a negligible time or distance (`9.999999975e-07f`).
const NEGLIGIBLE: f32 = 1.0e-6;

/// The arcs' unit of time as the original's literal has it: 2/π, one ulp above `FRAC_2_PI`.
const ARC_TIME_UNIT: f32 = f32::from_bits(0x3F22_F984);

/// `0.003333333414f` (about 1/300): the speed the pace's ratio reaches 1 at is 300.
const SPEED_TO_RATIO: f32 = f32::from_bits(0x3B5A_740E);

/// The orbit's literals: `6.283185f` (one ulp below 2π as a float) and `0.0027777778f` (1/360).
const ORBIT_TURN: f32 = f32::from_bits(0x40C9_0FDA);
const DEGREES_TO_TURNS: f32 = f32::from_bits(0x3B36_0B61);

/// The first person's fixed step of the strafe (a thirtieth of a second).
const STRAFE_STEP: f32 = 1.0 / 30.0;

// ================================================================== the profile

/// The float at a byte offset of the character's profile row (`func_80802458`'s row).
fn profile_float<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, offset: usize) -> f32 {
    let row = tables(world).profile(character(world, player));
    f32::from_bits(row.words[offset / 4])
}

// ================================================================== E25: the pace

/// The pace of both animations from a speed: a fraction of the top speed (1 at the most) slows
/// both durations towards three quarters (`bsfirstp_entrypoint_25`; the physics' call through
/// the profile, Q-4dS5-2).
///
/// # Panics
///
/// Without a second animation controller (the original reads through NULL).
#[doc(alias = "bsfirstp_entrypoint_25")]
pub fn pace_first_person_animation<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
) {
    let mut ratio = speed.abs() * SPEED_TO_RATIO;
    let one = 1.0;
    if ratio > one {
        ratio = one;
    }
    let duration = ratio * (0.75 - one) + one;
    let animation = &mut world.player_mut(player).animation;
    animation.controller_mut().set_duration(duration);
    animation
        .secondary_mut()
        .expect("first_person: the player has no second animation controller")
        .set_duration(duration);
}

// ================================================================== the integrators

/// Half of the value goes to the carry, the carry's old value joins the other half
/// (`func_808052A4`): the new value and the new carry.
#[must_use]
#[doc(alias = "func_808052A4_bsfirstp")]
pub fn halve_into_carry(value: f32, carry: f32) -> (f32, f32) {
    let half = value / 2.0;
    (carry + half, half)
}

/// Moves a value towards a target at a rate for a time, and returns the distance covered
/// (the area under the value over the time): the distance and the new value
/// (`func_808052C8`).
///
/// A rate of 0 makes the time to reach the target infinite (±∞, no trap) \[D: the rate comes
/// from the profile\].
#[must_use]
#[doc(alias = "func_808052C8_bsfirstp")]
pub fn ramp_toward(value: f32, target: f32, rate: f32, time: f32) -> (f32, f32) {
    let mut value = value;
    let mut time = time;
    let mut rate = rate;
    let mut integral = 0.0;
    if time != 0.0 {
        if target != value {
            if target < value {
                rate = -rate;
            }
            let mut step_time = (target - value) / rate;
            let end_value = if step_time <= time {
                target
            } else {
                step_time = time;
                value + rate * time
            };
            let previous = value;
            value = end_value;
            integral += ((previous + end_value) * 0.5) * step_time;
            time -= step_time;
        }
        integral += value * time;
    }
    (integral, value)
}

/// One braking arc of a spring: the position falls from where it is towards the velocity's
/// fraction of the distance, on a quarter sine, for as much of the time as the arc takes
/// (`func_8080549C`). Returns the distance covered, the new position and the time left.
///
/// The arc's time is `time / (rate · 2/π)`, 0/0 (invalid operation) when both are 0 \[D\].
///
/// # Panics
///
/// When `1 − position/distance` or `1 − velocity/distance` leaves the arcsine's table
/// ([`arcsin_radians`]); the callers' springs stay within it.
#[must_use]
#[doc(alias = "func_8080549C_bsfirstp")]
pub fn brake_segment(
    position: f32,
    velocity: f32,
    distance: f32,
    time: f32,
    rate: f32,
) -> (f32, f32, f32) {
    let scale = rate * ARC_TIME_UNIT;
    let mut t = time / scale;
    let d = if 0.0 < position { distance } else { -distance };
    let mut u = velocity / d;
    let p = position / d;
    if u < 0.0 {
        u = 0.0;
    }
    let a = arcsin_radians(1.0 - p);
    let mut b = arcsin_radians(1.0 - u);
    if t < b - a {
        b = a + t;
    }
    t -= b - a;
    if t < NEGLIGIBLE {
        t = 0.0;
    }
    // `func_80013798` returns the cosine and leaves the sine for `func_800137C4`.
    let angle = sin_cos_radians(b);
    let mut r = (b + angle.cos) - (cos_radians(a) + a);
    if r < NEGLIGIBLE {
        r = 0.0;
    }
    let mut h = 1.0 - angle.sin;
    if h < u + NEGLIGIBLE {
        h = u;
    }
    (scale * d * r, d * h, scale * t)
}

/// One accelerating arc of a spring, the mirror of [`brake_segment`] on the other quarter of
/// the sine (`func_80805644`): the distance covered, the new position and the time left.
///
/// # Panics
///
/// When `1 − position/distance` or `1 − velocity/distance` leaves the arccosine's table
/// ([`arccos_radians`]).
#[must_use]
#[doc(alias = "func_80805644_bsfirstp")]
pub fn accelerate_segment(
    position: f32,
    velocity: f32,
    distance: f32,
    time: f32,
    rate: f32,
) -> (f32, f32, f32) {
    let scale = rate * ARC_TIME_UNIT;
    let mut t = time / scale;
    let h = position / distance;
    let a = arccos_radians(1.0 - h);
    let u = velocity / distance;
    let b = arccos_radians(1.0 - u);
    let mut h = b;
    if t < b - a {
        h = a + t;
    }
    t -= h - a;
    if t < NEGLIGIBLE {
        t = 0.0;
    }
    // `func_800137D4` returns the sine and leaves the cosine for `func_80013788`.
    let angle = sin_cos_radians(h);
    let mut r = (h - angle.sin) - (a - sin_radians(a));
    if r < NEGLIGIBLE {
        r = 0.0;
    }
    let mut h = 1.0 - angle.cos;
    if u - NEGLIGIBLE < h {
        h = u;
    }
    (scale * distance * r, distance * h, scale * t)
}

/// A spring's travel over a time: the braking arc when the position runs against the velocity,
/// the accelerating arc towards it, then the rest at the position reached (`func_808057C8`).
/// Returns the distance travelled and the new position.
///
/// # Panics
///
/// As [`brake_segment`] and [`accelerate_segment`].
#[must_use]
#[doc(alias = "func_808057C8_bsfirstp")]
pub fn spring_travel(
    position: f32,
    velocity: f32,
    distance: f32,
    time: f32,
    rate: f32,
) -> (f32, f32) {
    let mut position = position;
    let mut time = time;
    let mut result = 0.0;
    if position * (velocity - position) < 0.0 {
        let (covered, new_position, left) = brake_segment(position, velocity, distance, time, rate);
        result = covered;
        position = new_position;
        time = left;
    }
    if time != 0.0 {
        let sign = if velocity >= 0.0 { 1.0 } else { -1.0 };
        let signed_position = position * sign;
        if signed_position < velocity * sign {
            let (covered, new_position, left) =
                accelerate_segment(signed_position, velocity * sign, distance, time, rate);
            result += sign * covered;
            position = sign * new_position;
            time = left;
        }
    }
    result += position * time;
    (result, position)
}

// ================================================================== the modes

/// Stops the movement: the plain mode (`func_80805F48`).
#[doc(alias = "func_80805F48_bsfirstp")]
pub fn stop_movement<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    set_movement_mode(world, player, MovementMode::Plain);
}

/// Resets the physics block (`func_80805F68`; the C calls `func_8009B4FC` without the player,
/// the register holds it).
#[doc(alias = "func_80805F68_bsfirstp")]
pub fn reset_physics<W: PlayersState + MovementDataAccess>(world: &mut W, player: PlayerSlot) {
    physics::reset_physics(world, player);
}

/// Switches the movement mode and applies its physics settings (`func_808061AC`): the gravity
/// (the plain and held modes the profile's first, the strafe and the orbit its second), the
/// physics type (0, 0x10, 0x10, 0x11), the plain mode's stop, the held mode's zero target speed,
/// the strafe's zero side speed and the orbit's centre, point and swing when it starts.
#[doc(alias = "func_808061AC_bsfirstp")]
pub fn set_movement_mode<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    mode: MovementMode,
) {
    match mode {
        MovementMode::Plain => {
            let gravity = profile_float(world, player, 0x20);
            world.player_mut(player).physics.set_gravity(gravity);
            stop_walk(world, player);
            physics::set_physics_mode(world, player, PlayerPhysicsMode::NONE);
        }
        MovementMode::Held => {
            let gravity = profile_float(world, player, 0x20);
            let block = &mut world.player_mut(player).physics;
            block.set_gravity(gravity);
            physics::set_physics_mode(world, player, PlayerPhysicsMode::FIRST_PERSON);
            world.player_mut(player).physics.set_target_speed(0.0);
        }
        MovementMode::Strafe => {
            let gravity = profile_float(world, player, 0x24);
            world.player_mut(player).physics.set_gravity(gravity);
            let side = &mut memory_mut(world, player).side;
            side[3] = 0.0;
            side[2] = 0.0;
            physics::set_physics_mode(world, player, PlayerPhysicsMode::FIRST_PERSON);
        }
        MovementMode::Orbit => {
            let gravity = profile_float(world, player, 0x24);
            world.player_mut(player).physics.set_gravity(gravity);
            if memory(world, player).movement_mode != MovementMode::Orbit {
                start_orbit(world, player);
            }
            physics::set_physics_mode(world, player, PlayerPhysicsMode::FIRST_PERSON_FALL);
        }
    }
    memory_mut(world, player).movement_mode = mode;
}

/// The orbit's start: the centre and the point are where the player is, the swing starts at
/// rest, with the speed the player has sideways to the target yaw and the radius the stick
/// asks for.
fn start_orbit<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position();
    let block = &world.player(player).physics;
    let yaw = world.player(player).yaw.get();
    let speed = block.horizontal_speed();
    let swing_speed =
        -cos_degrees(normalize_degrees_signed((block.target_yaw - yaw) - 90.0)) * speed;
    let radius = profile_float(world, player, 0x44) * memory(world, player).trends[0].value;
    let memory = memory_mut(world, player);
    memory.orbit_centre = position;
    memory.orbit_point = memory.orbit_centre;
    memory.swing[0] = 0.0;
    memory.swing[2] = swing_speed;
    memory.swing[1] = radius;
}

/// Sets the walk's targets from the stick: the target speed along the yaw, and the sideways
/// target speed and rate of the strafe, all scaled (`func_8080633C`).
#[doc(alias = "func_8080633C_bsfirstp")]
pub fn set_walk_targets<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot, scale: f32) {
    // The original evaluates the turn's ratio twice; it reads the memory only.
    let turn = turn_ratio(world, player).abs();
    let forward_damping = 1.0 - profile_float(world, player, 0x30) * turn;
    let side_damping = 1.0 - profile_float(world, player, 0x40) * turn;
    let memory = memory(world, player);
    let stick = memory.trends[0];
    let throttle = memory.trends[1].value;
    let velocity = lerp_mirrored(
        throttle,
        profile_float(world, player, 0x28),
        profile_float(world, player, 0x2C),
    ) * (forward_damping * scale);
    let yaw = world.player(player).yaw.get();
    let block = &mut world.player_mut(player).physics;
    block.set_target_speed(velocity);
    block.set_target_yaw(yaw);
    let side_target = profile_float(world, player, 0x34) * stick.value;
    let side_rate = if stick.direction != 0 {
        profile_float(world, player, 0x38) * if 1.0 < stick.range { stick.range } else { 1.0 }
    } else {
        profile_float(world, player, 0x3C)
    };
    let side = &mut memory_mut(world, player).side;
    side[0] = side_target * (side_damping * scale);
    side[1] = side_rate;
}

/// The plain mode's step and the stop of the walk: no horizontal motion, no side speed
/// (`func_80806774`).
#[doc(alias = "func_80806774_bsfirstp")]
pub fn stop_walk<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).physics.stop_horizontal();
    let side = &mut memory_mut(world, player).side;
    side[3] = 0.0;
    side[0] = 0.0;
    side[2] = 0.0;
}

// ================================================================== E27: the step

/// The first-person movement's step (`bsfirstp_entrypoint_27`; the physics calls it each frame
/// in the types 0x10 and 0x11): the strafe's step or the orbit's, none when held, the stop
/// otherwise, then the velocity relative to the facing.
#[doc(alias = "bsfirstp_entrypoint_27")]
pub fn update_first_person_movement<W: MovementBounds>(world: &mut W, player: PlayerSlot) {
    match memory(world, player).movement_mode {
        MovementMode::Held => {}
        MovementMode::Plain => stop_walk(world, player),
        MovementMode::Strafe => strafe_step(world, player),
        MovementMode::Orbit => orbit_step(world, player),
    }
    update_relative_velocity(world, player);
}

/// The velocity the player aims at in the frame of its facing: the side speed and the target
/// speed turned by the yaw's error, as fractions of the larger of the profile's speed and the
/// length, with its length and its angle (`func_80806000`).
#[doc(alias = "func_80806000_bsfirstp")]
pub fn update_relative_velocity<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let top_speed = profile_float(world, player, 0x2C);
    let block = &world.player(player).physics;
    let target_speed = block.target_speed;
    let yaw_error = -normalize_degrees_signed(block.target_yaw - world.player(player).yaw.get());
    let memory = memory_mut(world, player);
    let aimed = Vec3::new(memory.side[2], 0.0, target_speed);
    let mut velocity = Vec3::ZERO;
    vec3::rotate_y(&mut velocity, &aimed, yaw_error);
    let length = vec3::length_xz(&velocity);
    let inverse = 1.0 / max_f32(top_speed, length);
    velocity.x *= inverse;
    velocity.z *= inverse;
    let angle = atan2_degrees(velocity.x.abs(), velocity.z.abs());
    memory.relative_velocity = velocity;
    memory.relative_speed = length * inverse;
    memory.relative_angle = if velocity.x < 0.0 { angle } else { -angle };
}

/// The relative velocity's angle (`func_80806130`).
#[must_use]
#[doc(alias = "func_80806130_bsfirstp")]
pub fn relative_angle<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    memory(world, player).relative_angle
}

/// The relative velocity's length as a fraction of the top speed (`func_8080613C`).
#[must_use]
#[doc(alias = "func_8080613C_bsfirstp")]
pub fn relative_speed<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    memory(world, player).relative_speed
}

/// The relative velocity (`func_80806148`).
#[must_use]
#[doc(alias = "func_80806148_bsfirstp")]
pub fn relative_velocity<W: PlayersState>(world: &W, player: PlayerSlot) -> Vec3 {
    memory(world, player).relative_velocity
}

/// A speed as a fraction of the profile's top speed, within -1 and 1 (`func_80806170`).
#[must_use]
#[doc(alias = "func_80806170_bsfirstp")]
pub fn speed_fraction<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, speed: f32) -> f32 {
    clamp_symmetric(speed / profile_float(world, player, 0x2C), 1.0)
}

/// The strafe's step: the side speed ramps to its target over the frame (the fixed step and the
/// rest, half of the rest carried to the next frame), and the work position moves that far to
/// the player's left (`func_8080649C`).
#[doc(alias = "func_8080649C_bsfirstp")]
pub fn strafe_step<W: MovementBounds>(world: &mut W, player: PlayerSlot) {
    let extra = world.unclamped_delta() - STRAFE_STEP;
    let [target, rate, value, carry] = memory(world, player).side;
    let (first, value) = ramp_toward(value, target, rate, STRAFE_STEP);
    let (second, value) = ramp_toward(value, target, rate, extra);
    let (second, carry) = halve_into_carry(second, carry);
    let side = &mut memory_mut(world, player).side;
    side[2] = value;
    side[3] = carry;
    let yaw = world.player(player).yaw.get() - 90.0;
    let mut offset = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut offset, yaw, first + second);
    offset.y = 0.0;
    let block = &mut world.player_mut(player).physics;
    let mut position = block.work_position();
    vec3::add_assign(&mut position, &offset);
    block.set_work_position(&position);
}

/// The orbit's step: the centre follows the player, the swing's spring pulls towards the
/// stick's radius, the player's place moves along the circle, and the physics' velocity and
/// target speed and yaw follow (`func_80806588`).
///
/// A time step of 0 makes the velocity `0 · ∞` (invalid operation) \[D\].
#[doc(alias = "func_80806588_bsfirstp")]
pub fn orbit_step<W: MovementBounds>(world: &mut W, player: PlayerSlot) {
    let dt = world.unclamped_delta();
    let [accel, decel, max_speed, radius_scale] =
        [0x4C, 0x50, 0x48, 0x44].map(|at| profile_float(world, player, at));
    let yaw = world.player(player).yaw.get();
    let place = world.player(player).physics.position;
    let memory = memory_mut(world, player);
    vec3::add_assign(&mut memory.orbit_centre, &place);
    let point = memory.orbit_point;
    vec3::subtract_assign(&mut memory.orbit_centre, &point);
    memory.swing[1] = radius_scale * memory.trends[0].value;
    let pull = motion_profile_step(
        memory.swing[1] - memory.swing[0],
        &mut memory.swing[2],
        accel,
        decel,
        max_speed,
        dt,
    );
    memory.swing[0] += pull;
    let swing = memory.swing[0];
    let swing_speed = memory.swing[2];
    let mut speed = ORBIT_TURN * swing;
    speed *= memory.yaw_rate[0] * DEGREES_TO_TURNS;
    let angle = sin_cos_degrees(yaw);
    let centre = memory.orbit_centre;
    let point = Vec3::new(
        centre.x - swing * angle.cos,
        place.y,
        centre.z + swing * angle.sin,
    );
    memory.orbit_point = point;
    let block = &mut world.player_mut(player).physics;
    vec3::subtract(&mut block.step, &point, &place);
    block.position = point;
    vec3::scale_into(&mut block.velocity, &block.step, 1.0 / dt);
    let mut yaw = yaw;
    if 30.0 < swing_speed.abs() {
        speed = vec3::length_xz(&block.velocity);
        yaw = atan2_degrees_with_hypot(block.velocity.x, block.velocity.z, speed);
    }
    block.set_target_speed(speed);
    block.set_target_yaw(yaw);
}

// ================================================================== the walk zones

/// The walk zone the player is in now, from the zone it was in: 0 stands still, 1 walks, 2 runs;
/// the zones change with a margin of five per cent (`func_80809540`).
///
/// # Panics
///
/// For a character outside 0 to 5 (G-2).
#[must_use]
#[doc(alias = "func_80809540_bsfirstp")]
pub fn next_walk_zone<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, zone: u8) -> u8 {
    let thresholds = tables(world).walk_thresholds(character(world, player));
    let level = relative_speed(world, player);
    let forward = world.player(player).physics.target_speed;
    let side = memory(world, player).side[0];
    let moving = side.abs() + forward.abs();
    match zone {
        0 if moving > 0.0 => 1,
        1 if moving == 0.0 && level < thresholds[0] => 0,
        1 if thresholds[1] * 1.05 < level => 2,
        2 if level < thresholds[1] * 0.95 => 1,
        _ => zone,
    }
}

/// Enters a walk zone: the zone's loop plays from where the arms' timer is, its two durations
/// and the character's two thresholds are kept (`func_80809684`). Zone 0 plays nothing.
///
/// # Panics
///
/// For a zone beyond 2 (the original's row is what the stack held), or for a character outside
/// 0 to 5 (G-2).
#[doc(alias = "func_80809684_bsfirstp")]
pub fn enter_walk_zone<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot, zone: u8) {
    let character = character(world, player);
    let thresholds = *tables(world).walk_thresholds(character);
    memory_mut(world, player).walk_zone = zone;
    if zone == 0 {
        return;
    }
    let entry = *tables(world).zone_animation(zone, character);
    play_loop_at_current_time(
        world,
        player,
        i32::from(entry.animation),
        entry.durations[0],
    );
    let memory = memory_mut(world, player);
    memory.walk_durations = entry.durations;
    memory.walk_thresholds = thresholds;
}

/// Paces the walk loop: its direction follows the relative velocity's, its duration the
/// player's place between the zone's thresholds, and the footsteps follow unless the map is a
/// split-screen map (`func_80809740`).
///
/// # Panics
///
/// For a walk zone beyond 2 in the memory (the original's bounds are the stack's), and without
/// the primary animation controller.
#[doc(alias = "func_80809740_bsfirstp")]
pub fn pace_walk<W: MovementBounds>(world: &mut W, player: PlayerSlot) {
    let forward = relative_velocity(world, player).z >= 0.0;
    let [first, second] = memory(world, player).walk_thresholds;
    let zone = memory(world, player).walk_zone;
    memory_mut(world, player).walk_forward = u8::from(forward);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_direction(if forward {
            Direction::Forward
        } else {
            Direction::Backward
        });
    let level = relative_speed(world, player);
    let (low, high) = match zone {
        0 => (0.0, first),
        1 => (first, second),
        2 => (second, 1.0),
        other => panic!("first_person: the walk zone {other} has no bounds"),
    };
    let level = if low == high {
        1.0
    } else {
        clamp_f32((level - low) / (high - low), 0.0, 1.0)
    };
    let [slow, fast] = memory(world, player).walk_durations;
    let duration = (fast - slow) * level + slow;
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(duration);
    if !world.is_split_screen_map() {
        match zone {
            1 => {
                world.step_at_frame(player, 0.45, 4);
                world.step_at_frame(player, 0.9, 3);
            }
            2 => {
                world.step_at_frame(player, 0.45, 4);
                world.step_at_frame(player, 0.95, 3);
            }
            _ => {}
        }
    }
}

/// The walk's animation for this frame: the zone changes (the idle loop when the walk stops,
/// the new zone's loop otherwise) and the loop is paced (`func_80806BA0`).
#[doc(alias = "func_80806BA0_bsfirstp")]
pub fn update_walk_animation<W: MovementBounds>(world: &mut W, player: PlayerSlot) {
    let zone = memory(world, player).walk_zone;
    match next_walk_zone(world, player, zone) {
        next @ (1 | 2) => {
            if zone != next {
                enter_walk_zone(world, player, next);
            }
            pace_walk(world, player);
        }
        _ => {
            if zone != 0 {
                play_idle_loop(world, player);
                memory_mut(world, player).walk_zone = 0;
            }
        }
    }
}

// ================================================================== the turn

/// Plays the stop of the walk on the view model and holds it (`func_80809900`).
#[doc(alias = "func_80809900_bsfirstp")]
pub fn play_walk_stop<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let animation = tables(world).stop_animation(character(world, player));
    play_view_model_animation(
        world,
        player,
        i32::from(animation),
        1.0,
        None,
        false,
        PlaybackType::Once,
    );
    hold_view_model_animation(world, player);
}

/// The turn's rate as a fraction of the turn parameters' first (`func_80809938`).
#[must_use]
#[doc(alias = "func_80809938_bsfirstp")]
pub fn turn_ratio<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    let memory = memory(world, player);
    memory.yaw_rate[0] * (1.0 / memory.turn_params[0])
}

/// Starts the turn: the character's six turn parameters (the profile's last words), no turn
/// mode, no rate (`func_8080995C`).
#[doc(alias = "func_8080995C_bsfirstp")]
pub fn init_turn<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let params: [f32; 6] = std::array::from_fn(|i| profile_float(world, player, 0x74 + 4 * i));
    let memory = memory_mut(world, player);
    memory.turn_params = params;
    memory.yaw_mode = 0;
    memory.yaw_rate = [0.0; 2];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_2_PI, TAU};

    fn close(left: f32, right: f32) -> bool {
        (left - right).abs() <= 1.0e-6 * right.abs()
    }

    fn tables() -> FirstPersonTables {
        let rows = |tag: i16| {
            (0..6)
                .map(|row| ZoneAnimation {
                    animation: tag + row,
                    durations: [row as f32, row as f32 + 0.5],
                })
                .collect::<Vec<_>>()
        };
        FirstPersonTables {
            movement: MovementTables {
                thresholds: (0..6).map(|row| [row as f32, row as f32 * 2.0]).collect(),
                stop_animations: (0..6).map(|row| 100 + row).collect(),
                zone_animations: [rows(10), rows(20)],
            },
            ..FirstPersonTables::default()
        }
    }

    #[test]
    fn the_constants_are_their_exact_values() {
        assert!(close(ARC_TIME_UNIT, FRAC_2_PI));
        assert!(close(ORBIT_TURN, TAU));
        assert!(close(DEGREES_TO_TURNS, 1.0 / 360.0));
        assert!(close(SPEED_TO_RATIO, 1.0 / 300.0));
        assert!(close(STRAFE_STEP, 1.0 / 30.0));
    }

    #[test]
    fn half_of_the_value_goes_to_the_carry() {
        assert_eq!(halve_into_carry(10.0, 3.0), (8.0, 5.0));
        assert_eq!(halve_into_carry(0.0, -2.0), (-2.0, 0.0));
    }

    #[test]
    fn a_ramp_reaches_its_target_and_rests_there() {
        // 0 to 10 at 5 per second: 2 seconds under the ramp (area 10), 2 seconds at 10 (area 20).
        assert_eq!(ramp_toward(0.0, 10.0, 5.0, 4.0), (30.0, 10.0));
        // The same downwards, the rate's sign follows the direction.
        assert_eq!(ramp_toward(10.0, 0.0, 5.0, 4.0), (10.0, 0.0));
        // A short time stops on the ramp: area 2.5 and the value 5.
        assert_eq!(ramp_toward(0.0, 10.0, 5.0, 1.0), (2.5, 5.0));
        // No time, no distance; at the target the value only rests.
        assert_eq!(ramp_toward(3.0, 10.0, 5.0, 0.0), (0.0, 3.0));
        assert_eq!(ramp_toward(4.0, 4.0, 5.0, 2.0), (8.0, 4.0));
    }

    #[test]
    fn a_spring_at_rest_stays_at_rest() {
        assert_eq!(spring_travel(0.0, 0.0, 30.0, 0.1, 5.0), (0.0, 0.0));
    }

    #[test]
    fn the_rows_are_the_characters() {
        let tables = tables();
        assert_eq!(tables.walk_thresholds(FirstPersonCharacter(3)), &[3.0, 6.0]);
        assert_eq!(tables.stop_animation(FirstPersonCharacter(5)), 105);
        assert_eq!(
            tables.zone_animation(1, FirstPersonCharacter(2)).animation,
            12
        );
        assert_eq!(
            tables.zone_animation(2, FirstPersonCharacter(2)).animation,
            22
        );
        assert_eq!(
            tables.zone_animation(2, FirstPersonCharacter(4)).durations,
            [4.0, 4.5]
        );
    }

    #[test]
    #[should_panic(expected = "the walk zone 0 has no animation row")]
    fn the_standing_zone_has_no_loop() {
        let _ = tables().zone_animation(0, FirstPersonCharacter(1));
    }

    #[test]
    #[should_panic(expected = "the walk zone 3 has no animation row")]
    fn a_zone_beyond_the_run_has_no_loop() {
        let _ = tables().zone_animation(3, FirstPersonCharacter(1));
    }

    #[test]
    #[should_panic(expected = "walk thresholds")]
    fn a_character_beyond_the_rows_has_no_thresholds() {
        let _ = tables().walk_thresholds(FirstPersonCharacter(6));
    }
}
