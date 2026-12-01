//! The physics block (`Physics`) and the integrators' dispatch.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the block's accessors and setters (`baphysics_get_target_horizontal_velocity`,
//! `baphysics_get_vertical_velocity`, `baphysics_set_gravity`, `baphysics_set_horizontal_velocity`,
//! `baphysics_set_target_horizontal_velocity`, `baphysics_set_target_yaw`, `baphysics_set_terminal_velocity`,
//! `baphysics_set_vertical_velocity`, `func_8009B94C`, `func_8009BA9C`, `func_8009BADC`, `func_8009BAE8`,
//! `func_8009BAF4`, `func_8009BB18`, `func_8009BB24`, `func_8009BB5C`, `func_8009BC08`, `func_8009BD18`);
//! the mode change (`baphysics_set_type`) and the resets of gravity and terminal velocity are on main as
//! well. The rest of the plan (wave 4c, `g4/movement_physics`) adds the other setters and getters
//! (`func_8009B7C0`, `_B98C`, `_B9F0`, `_BB0C`, `_BB94`, `_BBB8`, `_BC5C`, `_BCD4`, `_B4D0`), the
//! integrators (`func_8009AE08`, `_B08C`, `_B170`, `_B1FC`, `_B27C`, `_B3B8`, `_B414`, `_B450`), the
//! frame's step (`func_8009B590`) and the reset (`func_8009B4FC`).
//!
//! The original's `func_8009B94C`, `func_8009BA9C` copy "the second argument" (a pointer to a vector,
//! which the K&R definitions omit) or clear the vector when it is NULL: `Option<&Vec3>`.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::climb_target::ClimbKind;
use crate::actors::player::movement::modes::{
    goto::goto_step,
    hover::leave_hover,
    ledge::{enter_ledge, leave_ledge},
    spline::{leave_spline, spline_step},
    thrust::leave_thrust,
};
use crate::actors::player::movement::traction::{PropertyDefaultsAccess, traction};
use crate::actors::player::{Player, PlayerSlot, PlayersState};
use crate::subsystems::paths::PathWorld;
use bt_core::math::scalar::{fraction_of_period, remap_clamped, zero_small_components};
use bt_core::math::trig::{normalize_degrees, sin_degrees};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// T1. The physics block (+0xC8, 0xC4 bytes).
pub struct Physics<W> {
    pub mode: PlayerPhysicsMode,
    pub position: Vec3,
    pub velocity: Vec3,
    pub target_velocity: Vec3,
    pub step: Vec3,
    pub gravity: f32,
    pub terminal_velocity: f32,
    pub target_speed: f32,
    pub target_yaw: f32,
    pub approach_rate: f32,
    pub bob_base: f32,
    pub bob_time: f32,
    pub scale: f32,
    pub goto: GotoMove<W>,
    pub thrust: ThrustMove,
    pub spline: SplineMove,
    pub hover: HoverMove,
}

impl<W> Default for Physics<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            mode: Default::default(),
            position: Default::default(),
            velocity: Default::default(),
            target_velocity: Default::default(),
            step: Default::default(),
            gravity: Default::default(),
            terminal_velocity: Default::default(),
            target_speed: Default::default(),
            target_yaw: Default::default(),
            approach_rate: Default::default(),
            bob_base: Default::default(),
            bob_time: Default::default(),
            scale: Default::default(),
            goto: Default::default(),
            thrust: Default::default(),
            spline: Default::default(),
            hover: Default::default(),
        }
    }
}

/// T2.
pub struct GotoMove<W> {
    pub phase: GotoPhase,
    pub timed: u8,
    pub gravity: u8,
    pub origin: Vec3,
    pub destination: Vec3,
    pub duration: f32,
    pub time: f32,
    pub speed: f32,
    pub on_step: Option<GotoStepHook<W>>,
    pub easing: Option<GotoEasing<W>>,
}

impl<W> Default for GotoMove<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            phase: Default::default(),
            timed: Default::default(),
            gravity: Default::default(),
            origin: Default::default(),
            destination: Default::default(),
            duration: Default::default(),
            time: Default::default(),
            speed: Default::default(),
            on_step: Default::default(),
            easing: Default::default(),
        }
    }
}

/// T5.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoverMove {
    pub anchor: Vec3,
    pub anchor_velocity: Vec3,
}

/// T4.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SplineMove {
    pub phase: SplinePhase,
    pub at_end: bool,
    pub side_flag: bool,
    pub path: i16,
    pub progress: f32,
    pub approach_from: Vec3,
    pub step: f32,
}

/// T3.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThrustMove {
    pub drag: f32,
    pub spare_factor: f32,
    pub speed: f32,
}

pub type GotoEasing<W> = fn(&mut W, PlayerSlot, f32) -> f32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum GotoPhase {
    #[default]
    Idle = 0,
    StartTimed = 2,
    Timed = 3,
    StartAtSpeed = 4,
    AtSpeed = 5,
    Arrived = 6,
}

/// The goto hooks (R-hook).
pub type GotoStepHook<W> = fn(&mut W, PlayerSlot, &mut Vec3, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum SplinePhase {
    #[default]
    Off = 0,
    Reset = 1,
    Find = 2,
    Approach = 3,
    Follow = 4,
}

impl<W> Physics<W> {
    /// The integrator in use (`func_8009BAF4`).
    #[doc(alias = "func_8009BAF4")]
    pub fn mode(&self) -> PlayerPhysicsMode {
        self.mode
    }

    /// The speed the walk aims at (`baphysics_get_target_horizontal_velocity`).
    #[doc(alias = "baphysics_get_target_horizontal_velocity")]
    pub fn target_speed(&self) -> f32 {
        self.target_speed
    }

    /// Sets the speed the walk aims at (`baphysics_set_target_horizontal_velocity`).
    #[doc(alias = "baphysics_set_target_horizontal_velocity")]
    pub fn set_target_speed(&mut self, speed: f32) {
        self.target_speed = speed;
    }

    /// The yaw the walk aims at, in degrees (`func_8009BB18`).
    #[doc(alias = "func_8009BB18")]
    pub fn target_yaw(&self) -> f32 {
        self.target_yaw
    }

    /// Sets the yaw the walk aims at, normalised into degrees (`baphysics_set_target_yaw`).
    #[doc(alias = "baphysics_set_target_yaw")]
    pub fn set_target_yaw(&mut self, yaw: f32) {
        self.target_yaw = normalize_degrees(yaw);
    }

    /// The vertical velocity (`baphysics_get_vertical_velocity`).
    #[doc(alias = "baphysics_get_vertical_velocity")]
    pub fn vertical_velocity(&self) -> f32 {
        self.velocity.y
    }

    /// Sets the vertical velocity (`baphysics_set_vertical_velocity`).
    #[doc(alias = "baphysics_set_vertical_velocity")]
    #[doc(alias = "func_800F83E4")]
    pub fn set_vertical_velocity(&mut self, velocity: f32) {
        self.velocity.y = velocity;
    }

    /// The velocity (`func_8009BB24`).
    #[doc(alias = "func_8009BB24")]
    #[doc(alias = "func_800F5D70")]
    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    /// Sets the velocity to a vector, or clears it when there is none (`func_8009BA9C`).
    #[doc(alias = "func_8009BA9C")]
    pub fn set_velocity(&mut self, velocity: Option<&Vec3>) {
        match velocity {
            Some(velocity) => vec3::copy(&mut self.velocity, velocity),
            None => vec3::clear(&mut self.velocity),
        }
    }

    /// Sets the velocity the walk aims at to a vector, or clears it when there is none
    /// (`func_8009B94C`).
    #[doc(alias = "func_8009B94C")]
    pub fn set_target_velocity(&mut self, velocity: Option<&Vec3>) {
        match velocity {
            Some(velocity) => vec3::copy(&mut self.target_velocity, velocity),
            None => vec3::clear(&mut self.target_velocity),
        }
    }

    /// Points the horizontal velocity along a yaw with a speed, and clears its height
    /// (`baphysics_set_horizontal_velocity`).
    ///
    /// # Panics
    ///
    /// As [`vec3::set_xz_direction`]: where the sine of the yaw stops the console (the number of turns
    /// does not fit an `i32`). The velocity is left as it was then.
    #[doc(alias = "baphysics_set_horizontal_velocity")]
    pub fn set_horizontal_velocity(&mut self, yaw: f32, speed: f32) {
        vec3::set_xz_direction(&mut self.velocity, yaw, speed);
    }

    /// The horizontal speed: the length of the velocity in the XZ plane (`func_8009BB5C`).
    #[doc(alias = "func_8009BB5C")]
    pub fn horizontal_speed(&self) -> f32 {
        vec3::length_xz(&self.velocity)
    }

    /// The gravity (`func_8009BADC`).
    #[doc(alias = "func_8009BADC")]
    pub fn gravity(&self) -> f32 {
        self.gravity
    }

    /// Sets the gravity (`baphysics_set_gravity`).
    #[doc(alias = "baphysics_set_gravity")]
    pub fn set_gravity(&mut self, gravity: f32) {
        self.gravity = gravity;
    }

    /// The terminal velocity (`func_8009BAE8`).
    #[doc(alias = "func_8009BAE8")]
    pub fn terminal_velocity(&self) -> f32 {
        self.terminal_velocity
    }

    /// Sets the goto mode's phase; idle and arrived also stop the walk and clear the velocity
    /// (`func_80800000_bamovegoto`).
    #[doc(alias = "func_80800000_bamovegoto")]
    pub fn set_goto_phase(&mut self, phase: GotoPhase) {
        if matches!(phase, GotoPhase::Idle | GotoPhase::Arrived) {
            self.set_target_speed(0.0);
            self.set_velocity(None);
        }
        self.goto.phase = phase;
    }

    /// Leaves the goto mode: the walk is idle again (`bamovegoto_entrypoint_5`).
    #[doc(alias = "bamovegoto_entrypoint_5")]
    pub fn leave_goto(&mut self) {
        self.set_goto_phase(GotoPhase::Idle);
    }

    /// Sets the terminal velocity (`baphysics_set_terminal_velocity`).
    #[doc(alias = "baphysics_set_terminal_velocity")]
    pub fn set_terminal_velocity(&mut self, terminal_velocity: f32) {
        self.terminal_velocity = terminal_velocity;
    }

    /// The position the integrators work on (`func_8009BC08`).
    #[doc(alias = "func_8009BC08")]
    pub fn work_position(&self) -> Vec3 {
        self.position
    }

    /// Sets the scale of the step (`func_8009BD18`).
    #[doc(alias = "func_8009BD18")]
    #[doc(alias = "func_800F849C")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
}

impl PlayerPhysicsMode {
    /// No integrator.
    pub const NONE: Self = Self(0);
    /// The fall: gravity only.
    pub const FALL: Self = Self(1);
    /// The walk along the player's ideal yaw.
    pub const WALK: Self = Self(2);
    /// The walk that keeps its target.
    pub const WALK_KEEP_TARGET: Self = Self(3);
    /// The walk backwards from the ideal yaw.
    pub const WALK_BACKWARDS: Self = Self(5);
    /// The walk by the stick.
    pub const WALK_BY_STICK: Self = Self(6);
    /// The plain integration.
    pub const INTEGRATE: Self = Self(8);
    /// The velocity approaches its target.
    pub const APPROACH: Self = Self(9);
    /// The climb.
    pub const CLIMB: Self = Self(10);
    /// The walk along the player's yaw.
    pub const WALK_ALONG_YAW: Self = Self(14);
    /// The first person.
    pub const FIRST_PERSON: Self = Self(16);
    /// The first person's fall.
    pub const FIRST_PERSON_FALL: Self = Self(17);
    /// The bobbing integrator (`func_8009B450`): the mode change stores its centre and time.
    pub const BOB: Self = Self(11);
    /// The goto integrator.
    pub const GOTO: Self = Self(12);
    /// The ledge integrator.
    pub const LEDGE: Self = Self(13);
    /// The thrust integrator.
    pub const THRUST: Self = Self(15);
    /// The spline integrator.
    pub const SPLINE: Self = Self(18);
    /// The hover integrator.
    pub const HOVER: Self = Self(19);
}

/// Changes the integrator: nothing when it is the same; else the old mode's leave function, the
/// store, the new mode's enter function (`baphysics_set_type`). Modes without a function are
/// stored as they come \[O2\].
#[doc(alias = "baphysics_set_type")]
pub fn set_physics_mode<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    mode: PlayerPhysicsMode,
) {
    let player = world.player_mut(player);
    let old = player.physics.mode;
    if old == mode {
        return;
    }
    match old {
        PlayerPhysicsMode::LEDGE => leave_ledge(),
        PlayerPhysicsMode::THRUST => leave_thrust(),
        PlayerPhysicsMode::GOTO => player.physics.leave_goto(),
        PlayerPhysicsMode::SPLINE => leave_spline(),
        PlayerPhysicsMode::HOVER => leave_hover(),
        _ => {}
    }
    player.physics.mode = mode;
    match mode {
        PlayerPhysicsMode::GOTO => player.physics.goto.enter(),
        PlayerPhysicsMode::LEDGE => enter_ledge(),
        PlayerPhysicsMode::BOB => {
            player.physics.bob_base = player.physics.position.y;
            player.physics.bob_time = 0.0;
        }
        PlayerPhysicsMode::THRUST => player.physics.thrust.enter(),
        PlayerPhysicsMode::SPLINE => player.enter_spline(),
        PlayerPhysicsMode::HOVER => player.physics.enter_hover(),
        _ => {}
    }
}

/// Sets the player's gravity to the default of the movement's ROM content
/// (`baphysics_reset_gravity`).
#[doc(alias = "baphysics_reset_gravity")]
pub fn reset_gravity<W: PlayersState + MovementDataAccess>(world: &mut W, player: PlayerSlot) {
    let gravity = world.movement_data().default_gravity;
    world.player_mut(player).physics.set_gravity(gravity);
}

/// Sets the player's terminal velocity to the default of the movement's ROM content
/// (`baphysics_reset_terminal_velocity`).
#[doc(alias = "baphysics_reset_terminal_velocity")]
pub fn reset_terminal_velocity<W: PlayersState + MovementDataAccess>(
    world: &mut W,
    player: PlayerSlot,
) {
    let terminal_velocity = world.movement_data().default_terminal_velocity;
    world
        .player_mut(player)
        .physics
        .set_terminal_velocity(terminal_velocity);
}

/// Sets gravity and terminal velocity to their defaults (`func_8009BC34`).
#[doc(alias = "func_8009BC34")]
pub fn reset_fall_limits<W: PlayersState + MovementDataAccess>(world: &mut W, player: PlayerSlot) {
    reset_gravity(world, player);
    reset_terminal_velocity(world, player);
}

/// The first-person step the physics modes 16 and 17 start with (`_bsfirstp_entrypoint_27`, 4d's
/// group S5). A narrow trait of this step (wave 4c, `g4/movement_physics`); the concrete `World`
/// implements it by calling the owner.
pub trait FirstPersonMovementWorld {
    /// `_bsfirstp_entrypoint_27`. The first-person state's movement step.
    fn update_first_person_movement(&mut self, player: PlayerSlot);
}

/// The size of the vector's squared length, summed as the original does: `(x*x + y*y) + z*z`.
fn squared_length(vector: &Vec3) -> f32 {
    (vector.x * vector.x + vector.y * vector.y) + vector.z * vector.z
}

impl<W> Physics<W> {
    /// Sets the position the integrators work on (`func_8009B98C`; the original's definition omits
    /// the vector it copies: the caller's second argument).
    #[doc(alias = "func_8009B98C")]
    pub fn set_work_position(&mut self, position: &Vec3) {
        vec3::copy(&mut self.position, position);
    }

    /// Sets how fast the velocity approaches its target in the mode 9 (`func_8009BC5C`).
    #[doc(alias = "func_8009BC5C")]
    pub fn set_approach_rate(&mut self, rate: f32) {
        self.approach_rate = rate;
    }

    /// Stops the horizontal motion: no target speed, no horizontal velocity (`func_8009B7C0`).
    #[doc(alias = "func_8009B7C0")]
    pub fn stop_horizontal(&mut self) {
        self.set_target_speed(0.0);
        self.velocity.z = 0.0;
        self.velocity.x = self.velocity.z;
    }

    /// Starts moving at a speed along the aimed yaw: the target velocity is that, and so is the
    /// horizontal velocity (`func_8009B9F0`).
    #[doc(alias = "func_8009B9F0")]
    pub fn start_at_speed(&mut self, speed: f32) {
        self.set_target_speed(speed);
        vec3::set_xz_direction(
            &mut self.target_velocity,
            self.target_yaw,
            self.target_speed,
        );
        self.target_velocity.y = 0.0;
        self.velocity.x = self.target_velocity.x;
        self.velocity.z = self.target_velocity.z;
    }

    /// The height of the velocity the walk aims at (`func_8009BB0C`).
    #[doc(alias = "func_8009BB0C")]
    pub fn target_velocity_y(&self) -> f32 {
        self.target_velocity.y
    }

    /// The length of the velocity (`func_8009BB94`; the original declares no result, its callers
    /// read the length's register).
    #[doc(alias = "func_8009BB94")]
    pub fn speed(&self) -> f32 {
        vec3::length(&self.velocity)
    }

    /// The horizontal speed as a fraction of the target speed; 1 from the target speed on
    /// (`func_8009BBB8`).
    #[doc(alias = "func_8009BBB8")]
    pub fn speed_ratio(&self) -> f32 {
        let speed = self.horizontal_speed();
        let target = self.target_speed();
        if speed < target { speed / target } else { 1.0 }
    }

    /// Whether the squared horizontal speed does not exceed the squared limit (`func_8009BCD4`).
    #[doc(alias = "func_8009BCD4")]
    pub fn slower_than(&self, limit: f32) -> bool {
        self.velocity.x * self.velocity.x + self.velocity.z * self.velocity.z <= limit * limit
    }

    /// The last step the position took (`func_8009B4D0`).
    #[doc(alias = "func_8009B4D0")]
    pub fn step(&self) -> Vec3 {
        self.step
    }

    /// The mode 9: the velocity approaches the target by the approach rate times the delta, and
    /// takes it when the squared difference is below 0.02; the position moves on (`func_8009B08C`).
    #[doc(alias = "func_8009B08C")]
    pub fn approach_step(&mut self, delta: f32) {
        let mut blend = Vec3::default();
        vec3::subtract(&mut blend, &self.target_velocity, &self.velocity);
        vec3::scale_assign(&mut blend, self.approach_rate * delta);
        if squared_length(&blend) < 0.02 {
            vec3::copy(&mut self.velocity, &self.target_velocity);
        } else {
            vec3::add_assign(&mut self.velocity, &blend);
        }
        vec3::scale_into(&mut self.step, &self.velocity, delta);
        vec3::add_assign(&mut self.position, &self.step);
    }

    /// The mode 1: gravity acts on the vertical velocity down to the terminal one; the position
    /// moves on (`func_8009B170`).
    #[doc(alias = "func_8009B170")]
    pub fn fall_step(&mut self, delta: f32) {
        self.velocity.y += self.gravity * delta;
        if self.velocity.y < self.terminal_velocity {
            self.velocity.y = self.terminal_velocity;
        }
        vec3::scale_into(&mut self.step, &self.velocity, delta);
        vec3::add_assign(&mut self.position, &self.step);
    }

    /// The mode 17: as [`Physics::fall_step`], but only the height of the step and of the position
    /// are written (`func_8009B1FC`).
    #[doc(alias = "func_8009B1FC")]
    pub fn fall_step_vertical(&mut self, delta: f32) {
        self.velocity.y += self.gravity * delta;
        if self.velocity.y < self.terminal_velocity {
            self.velocity.y = self.terminal_velocity;
        }
        self.step.y = self.velocity.y * delta;
        self.position.y += self.step.y;
    }

    /// The mode 8: the plain integration, the position moves on by the velocity times the delta
    /// (`func_8009B3B8`).
    #[doc(alias = "func_8009B3B8")]
    pub fn integrate_step(&mut self, delta: f32) {
        vec3::copy(&mut self.step, &self.velocity);
        vec3::scale_assign(&mut self.step, delta);
        vec3::add_assign(&mut self.position, &self.step);
    }

    /// The mode 11: the height bobs around its base with a period of 1.2 seconds and an amplitude of
    /// 5 (`func_8009B450`).
    #[doc(alias = "func_8009B450")]
    pub fn bob_step(&mut self, delta: f32) {
        self.bob_time += delta;
        self.position.y =
            self.bob_base + sin_degrees(fraction_of_period(self.bob_time, 1.2) * 360.0) * 5.0;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// The mode 16's second half: the step is the work position minus the player's position
    /// (`func_8009B414`).
    #[doc(alias = "func_8009B414")]
    pub fn follow_position_step(&mut self) {
        let here = self.position.get();
        vec3::subtract(&mut self.physics.step, &self.physics.position, &here);
    }

    /// The mode 10: the work position is the climb's bottom plus the radius away along the facing
    /// (turned by 180 degrees for the kind 2, the player's yaw otherwise), the horizontal speeds are
    /// cleared, and the mode 9's step follows (`func_8009B27C`).
    #[doc(alias = "func_8009B27C")]
    pub fn climb_step(&mut self, delta: f32) {
        let bottom = self.climb_target.bottom();
        self.physics.position.x = bottom.x;
        self.physics.position.z = bottom.z;
        let yaw = if self.climb_target.kind() == ClimbKind::WALL {
            normalize_degrees(self.climb_target.facing() + 180.0)
        } else {
            self.yaw.get()
        };
        let mut offset = Vec3::default();
        vec3::set_xz_direction(&mut offset, yaw, -self.climb_target.radius());
        self.physics.position.x += offset.x;
        self.physics.position.y += offset.y;
        self.physics.position.z += offset.z;
        let physics = &mut self.physics;
        physics.velocity.z = 0.0;
        physics.velocity.x = 0.0;
        physics.target_velocity.z = 0.0;
        physics.target_velocity.x = 0.0;
        physics.approach_step(delta);
    }
}

/// The slope's effect on the walk's target: shrunk going up (half the dot, blended towards -1 on a
/// hazardous floor by the slip), grown going down (a fifth of the dot).
fn slope_stretch<W: PlayersState>(world: &W, player: PlayerSlot, target: &mut Vec3) {
    let player = world.player(player);
    if player.collision.stable() == 0 {
        return;
    }
    let normal = player.collision.floor_normal();
    let mut direction = Vec3::default();
    vec3::normalize_into(&mut direction, target);
    let dot = vec3::dot(&direction, &normal);
    let mut slip = player.common.slip();
    if dot != 0.0 {
        if dot < 0.0 {
            if player.on_hazard_floor() {
                slip = remap_clamped(slip, 0.0, 1.0, dot * 0.5, -1.0);
            } else {
                slip = dot * 0.5;
            }
            vec3::scale_assign(target, 1.0 + slip);
        } else {
            vec3::scale_assign(target, 1.0 + dot * 0.2);
        }
    }
}

/// The walk's integrator (the modes 2, 3, 5, 6, 14, 16; `func_8009AE08`): the velocity the walk aims
/// at, stretched by the slope, scaled by the traction, pulls the horizontal velocity by 30 times the
/// delta; gravity acts down to the terminal velocity; the position moves on; small components of the
/// velocity are zeroed.
#[doc(alias = "func_8009AE08")]
pub fn walk_step<W: PlayersState + EngineWorld + PropertyDefaultsAccess>(
    world: &mut W,
    player: PlayerSlot,
) {
    let physics = &mut world.player_mut(player).physics;
    vec3::set_xz_direction(
        &mut physics.target_velocity,
        physics.target_yaw,
        physics.target_speed * physics.scale,
    );
    let horizontal_velocity = Vec3::new(physics.velocity.x, 0.0, physics.velocity.z);
    let mut horizontal_target = physics.target_velocity;
    horizontal_target.y = 0.0;
    slope_stretch(&*world, player, &mut horizontal_target);
    let traction_of_target = traction(&*world, player);
    let mut scaled_target = Vec3::default();
    vec3::scale_into(&mut scaled_target, &horizontal_target, traction_of_target);
    let traction_of_velocity = traction(&*world, player);
    let mut scaled_velocity = Vec3::default();
    vec3::scale_into(
        &mut scaled_velocity,
        &horizontal_velocity,
        traction_of_velocity,
    );
    vec3::subtract_assign(&mut scaled_target, &scaled_velocity);
    let delta = world.frame_time().delta();
    vec3::scale_assign(&mut scaled_target, delta * 30.0);
    let physics = &mut world.player_mut(player).physics;
    vec3::add_assign(&mut physics.velocity, &scaled_target);
    physics.velocity.y += physics.gravity * delta;
    if physics.velocity.y < physics.terminal_velocity {
        physics.velocity.y = physics.terminal_velocity;
    }
    vec3::scale_into(&mut physics.step, &physics.velocity, delta);
    vec3::add_assign(&mut physics.position, &physics.step);
    let mut velocity = [physics.velocity.x, physics.velocity.y, physics.velocity.z];
    zero_small_components(&mut velocity, 0.0001);
    physics.velocity = Vec3::new(velocity[0], velocity[1], velocity[2]);
}

/// Resets the physics block: no mode, a scale of 1, a velocity of (0, -1, 0), no target velocity, step
/// or position, an approach rate of 2, and the default gravity and terminal velocity
/// (`func_8009B4FC`).
#[doc(alias = "func_8009B4FC")]
pub fn reset_physics<W: PlayersState + MovementDataAccess>(world: &mut W, player: PlayerSlot) {
    let physics = &mut world.player_mut(player).physics;
    physics.mode = PlayerPhysicsMode::NONE;
    physics.scale = 1.0;
    vec3::set(&mut physics.velocity, 0.0, -1.0, 0.0);
    vec3::clear(&mut physics.target_velocity);
    vec3::clear(&mut physics.step);
    vec3::clear(&mut physics.position);
    physics.approach_rate = 2.0;
    reset_fall_limits(world, player);
}

/// The frame's step of the physics (`func_8009B590`): the work position is the player's, the scale
/// is multiplied by the size factor, the integrator of the mode moves the work position, which is then
/// the player's, and the scale is 1 again. The modes 0, 4, 7 and the values outside 0 to 19 do not
/// step.
#[doc(alias = "func_8009B590")]
pub fn update_physics<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + EngineWorld
        + LifecycleWorld
        + PlayerInputWorld
        + FirstPersonMovementWorld
        + PathWorld
        + PropertyDefaultsAccess,
{
    let here = world.player(player).position.get();
    world.player_mut(player).physics.position = here;
    let size = world.size_factor(player);
    let physics = &mut world.player_mut(player).physics;
    physics.scale *= size;
    let delta = world.frame_time().delta();
    match world.player(player).physics.mode {
        PlayerPhysicsMode::GOTO => goto_step(world, player),
        PlayerPhysicsMode::BOB => world.player_mut(player).physics.bob_step(delta),
        PlayerPhysicsMode::INTEGRATE => world.player_mut(player).physics.integrate_step(delta),
        PlayerPhysicsMode::FALL => world.player_mut(player).physics.fall_step(delta),
        PlayerPhysicsMode::APPROACH => world.player_mut(player).physics.approach_step(delta),
        PlayerPhysicsMode::WALK => {
            let ideal = world.player(player).yaw.ideal();
            world.player_mut(player).physics.set_target_yaw(ideal);
            walk_step(world, player);
        }
        PlayerPhysicsMode::WALK_BACKWARDS => {
            let ideal = world.player(player).yaw.ideal();
            world
                .player_mut(player)
                .physics
                .set_target_yaw(normalize_degrees(ideal + 180.0));
            walk_step(world, player);
        }
        PlayerPhysicsMode::WALK_KEEP_TARGET => walk_step(world, player),
        PlayerPhysicsMode::LEDGE => world.player_mut(player).physics.ledge_step(delta),
        PlayerPhysicsMode::WALK_BY_STICK => {
            if world.player(player).stick.distance() > 0.0 {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).physics.set_target_yaw(angle);
            }
            walk_step(world, player);
        }
        PlayerPhysicsMode::CLIMB => world.player_mut(player).climb_step(delta),
        PlayerPhysicsMode::FIRST_PERSON => {
            world.update_first_person_movement(player);
            walk_step(world, player);
            world.player_mut(player).follow_position_step();
        }
        PlayerPhysicsMode::FIRST_PERSON_FALL => {
            world.update_first_person_movement(player);
            world.player_mut(player).physics.fall_step_vertical(delta);
        }
        PlayerPhysicsMode::WALK_ALONG_YAW => {
            let yaw = world.player(player).yaw.get();
            world.player_mut(player).physics.set_target_yaw(yaw);
            walk_step(world, player);
        }
        PlayerPhysicsMode::THRUST => world.player_mut(player).thrust_step(delta),
        PlayerPhysicsMode::SPLINE => spline_step(world, player),
        PlayerPhysicsMode::HOVER => world.player_mut(player).physics.hover_step(delta),
        _ => {}
    }
    let player = world.player_mut(player);
    let position = player.physics.position;
    player.position.set(&position);
    player.physics.scale = 1.0;
}

#[cfg(test)]
mod rest_tests {
    use super::*;

    #[test]
    fn the_approach_takes_the_target_when_it_is_close() {
        let mut physics = Physics::<()> {
            target_velocity: Vec3::new(1.0, 0.0, 0.0),
            velocity: Vec3::new(0.9, 0.0, 0.0),
            approach_rate: 2.0,
            ..Physics::default()
        };
        physics.approach_step(0.5);
        assert_eq!(physics.velocity, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(physics.position, Vec3::new(0.5, 0.0, 0.0));
    }

    #[test]
    fn the_vertical_fall_writes_the_height_only() {
        let mut physics = Physics::<()> {
            velocity: Vec3::new(3.0, 0.0, 4.0),
            gravity: -10.0,
            terminal_velocity: -4.0,
            ..Physics::default()
        };
        physics.fall_step_vertical(1.0);
        assert_eq!(physics.velocity.y, -4.0);
        assert_eq!(physics.step, Vec3::new(0.0, -4.0, 0.0));
        assert_eq!(physics.position, Vec3::new(0.0, -4.0, 0.0));
    }

    #[test]
    fn stopping_clears_the_target_speed_and_the_horizontal_velocity() {
        let mut physics = Physics::<()> {
            target_speed: 9.0,
            velocity: Vec3::new(1.0, 2.0, 3.0),
            ..Physics::default()
        };
        physics.stop_horizontal();
        assert_eq!(physics.target_speed, 0.0);
        assert_eq!(physics.velocity, Vec3::new(0.0, 2.0, 0.0));
    }
}
