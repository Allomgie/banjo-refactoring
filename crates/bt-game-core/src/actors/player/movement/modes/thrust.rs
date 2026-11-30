//! The thrust mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovethrust_entrypoint_0` (leave: nothing) and
//! `bamovethrust_entrypoint_1` (enter); the rest of the plan (wave 4c, `g4/movement_physics`) ports
//! `func_80800000_bamovethrust` and `_2` to `_6`.

use crate::actors::player::Player;
use crate::actors::player::movement::physics::ThrustMove;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// Leaves the mode: the original does nothing (`bamovethrust_entrypoint_0`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamovethrust_entrypoint_0")]
pub fn leave_thrust() {}

impl ThrustMove {
    /// Enters the mode: the drag, the spare factor and the speed are 1 (`bamovethrust_entrypoint_1`).
    #[doc(alias = "bamovethrust_entrypoint_1")]
    pub fn enter(&mut self) {
        self.speed = 1.0;
        self.drag = 1.0;
        self.spare_factor = 1.0;
    }
}

impl ThrustMove {
    /// Sets the speed of the thrust (`bamovethrust_entrypoint_3`; declared `int`, it returns nothing).
    #[doc(alias = "bamovethrust_entrypoint_3")]
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    /// Sets the drag of the velocity (`bamovethrust_entrypoint_4`).
    #[doc(alias = "bamovethrust_entrypoint_4")]
    pub fn set_drag(&mut self, drag: f32) {
        self.drag = drag;
    }

    /// The speed of the thrust (`bamovethrust_entrypoint_6`).
    #[doc(alias = "bamovethrust_entrypoint_6")]
    pub fn speed(&self) -> f32 {
        self.speed
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// The thrust of a speed along the player's pitch and yaw (`func_80800000_bamovethrust`).
    #[doc(alias = "func_80800000_bamovethrust")]
    pub fn thrust_vector(&self, speed: f32) -> Vec3 {
        let mut thrust = Vec3::default();
        vec3::rotate_x_then_y(
            &mut thrust,
            self.pitch.get(),
            self.yaw.get(),
            0.0,
            0.0,
            speed,
        );
        thrust
    }

    /// Sets the velocity to the thrust of a speed (`bamovethrust_entrypoint_2`).
    #[doc(alias = "bamovethrust_entrypoint_2")]
    pub fn thrust_velocity(&mut self, speed: f32) {
        self.physics.velocity = self.thrust_vector(speed);
    }

    /// The frame's step of the thrust: the velocity is the dragged velocity plus the thrust of the
    /// stored speed, gravity acts with the terminal clamp, the position moves on
    /// (`bamovethrust_entrypoint_5`).
    #[doc(alias = "bamovethrust_entrypoint_5")]
    pub fn thrust_step(&mut self, delta: f32) {
        let thrust = self.thrust_vector(self.physics.thrust.speed);
        let physics = &mut self.physics;
        let mut dragged = physics.velocity;
        vec3::scale_assign(&mut dragged, physics.thrust.drag);
        vec3::add(&mut physics.velocity, &dragged, &thrust);
        physics.velocity.y += physics.gravity * delta;
        if physics.velocity.y < physics.terminal_velocity {
            physics.velocity.y = physics.terminal_velocity;
        }
        vec3::scale_into(&mut physics.step, &physics.velocity, delta);
        vec3::add_assign(&mut physics.position, &physics.step);
    }
}
