//! The physics block (`Physics`) and the integrators' dispatch.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_physics.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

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

/// T5.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoverMove {
    pub anchor: Vec3,
    pub anchor_velocity: Vec3,
}

/// T4.
#[derive(Clone, Copy, Debug, PartialEq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GotoPhase {
    Idle = 0,
    StartTimed = 2,
    Timed = 3,
    StartAtSpeed = 4,
    AtSpeed = 5,
    Arrived = 6,
}

/// The goto hooks (R-hook).
pub type GotoStepHook<W> = fn(&mut W, PlayerSlot, &mut Vec3, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SplinePhase {
    Off = 0,
    Reset = 1,
    Find = 2,
    Approach = 3,
    Follow = 4,
}
