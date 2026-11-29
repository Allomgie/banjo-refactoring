//! The physics block (`Physics`) and the integrators' dispatch.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the block's accessors and setters (`baphysics_get_target_horizontal_velocity`,
//! `baphysics_get_vertical_velocity`, `baphysics_set_gravity`, `baphysics_set_horizontal_velocity`,
//! `baphysics_set_target_horizontal_velocity`, `baphysics_set_target_yaw`, `baphysics_set_terminal_velocity`,
//! `baphysics_set_vertical_velocity`, `func_8009B94C`, `func_8009BA9C`, `func_8009BADC`, `func_8009BAE8`,
//! `func_8009BAF4`, `func_8009BB18`, `func_8009BB24`, `func_8009BB5C`, `func_8009BC08`, `func_8009BD18`);
//! the integrators and the mode change are the plan's rest.
//!
//! The original's `func_8009B94C`, `func_8009BA9C` copy "the second argument" (a pointer to a vector,
//! which the K&R definitions omit) or clear the vector when it is NULL: `Option<&Vec3>`.

use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::modes::{
    hover::leave_hover,
    ledge::{enter_ledge, leave_ledge},
    spline::leave_spline,
    thrust::leave_thrust,
};
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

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
    pub fn set_vertical_velocity(&mut self, velocity: f32) {
        self.velocity.y = velocity;
    }

    /// The velocity (`func_8009BB24`).
    #[doc(alias = "func_8009BB24")]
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
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
}

impl PlayerPhysicsMode {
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
