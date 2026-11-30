//! The hover mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovehover_entrypoint_0` (leave: nothing) and
//! `bamovehover_entrypoint_1` (enter); the rest of the plan (wave 4c, `g4/movement_physics`) ports
//! `_2` (the step), `_3` and `_4` (the anchor).

use crate::actors::player::movement::physics::{HoverMove, Physics};
use bt_core::math::scalar::{abs_f32, approach, remap_clamped};
use bt_core::math::vec3::{self, Vec3};

/// Leaves the mode: the original does nothing (`bamovehover_entrypoint_0`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamovehover_entrypoint_0")]
pub fn leave_hover() {}

impl HoverMove {
    /// Clears the anchor and its velocity.
    #[doc(alias = "bamovehover_entrypoint_1")]
    pub fn enter(&mut self) {
        vec3::clear(&mut self.anchor);
        vec3::clear(&mut self.anchor_velocity);
    }

    /// Sets the point the hover springs towards (`bamovehover_entrypoint_3`; the original's definition
    /// omits the vector it copies: the caller's second argument).
    #[doc(alias = "bamovehover_entrypoint_3")]
    pub fn set_anchor(&mut self, anchor: &Vec3) {
        vec3::copy(&mut self.anchor, anchor);
    }

    /// Sets the velocity of the anchor, or clears it when there is none (`bamovehover_entrypoint_4`;
    /// the original's definition omits the vector it copies: its second argument, a pointer, NULL for none).
    #[doc(alias = "bamovehover_entrypoint_4")]
    pub fn set_anchor_velocity(&mut self, velocity: Option<&Vec3>) {
        match velocity {
            Some(velocity) => vec3::copy(&mut self.anchor_velocity, velocity),
            None => vec3::clear(&mut self.anchor_velocity),
        }
    }
}

/// The distance from the anchor beyond which the velocity is pulled towards it.
const SLACK: f32 = 5.0;
/// The distance at which the pull reaches its strongest.
const FULL_PULL_DISTANCE: f32 = 40.0;
/// The pull's speed at the slack and at the full distance.
const WEAK_PULL: f32 = 50.0;
const STRONG_PULL: f32 = 150.0;
/// How fast the velocity may change, per second.
const ACCELERATION: f32 = 220.0;

impl<W> Physics<W> {
    /// Enters the hover mode: the anchor and its velocity are cleared, the velocity is set to a fixed
    /// vector (`bamovehover_entrypoint_1`).
    #[doc(alias = "bamovehover_entrypoint_1")]
    pub fn enter_hover(&mut self) {
        self.hover.enter();
        vec3::set(
            &mut self.velocity,
            ENTER_VELOCITY.x,
            ENTER_VELOCITY.y,
            ENTER_VELOCITY.z,
        );
    }
}

impl<W> Physics<W> {
    /// The frame's step of the hover: the anchor moves on with its velocity; on each axis, in the order
    /// x, y, z, that lies farther from the anchor than the slack, the velocity approaches the pull
    /// (from 50 to 150 over the distances 5 to 40) towards the anchor by 220 times the delta; the
    /// position moves on with the velocity (`bamovehover_entrypoint_2`).
    #[doc(alias = "bamovehover_entrypoint_2")]
    pub fn hover_step(&mut self, delta: f32) {
        vec3::add_assign_scaled(&mut self.hover.anchor, &self.hover.anchor_velocity, delta);
        let anchor = [
            self.hover.anchor.x,
            self.hover.anchor.y,
            self.hover.anchor.z,
        ];
        let position = [self.position.x, self.position.y, self.position.z];
        let mut velocity = [self.velocity.x, self.velocity.y, self.velocity.z];
        for axis in 0..3 {
            let offset = anchor[axis] - position[axis];
            let mut distance = abs_f32(offset);
            if distance > SLACK {
                let max_step = ACCELERATION * delta;
                distance =
                    remap_clamped(distance, SLACK, FULL_PULL_DISTANCE, WEAK_PULL, STRONG_PULL);
                let target = if offset > 0.0 { distance } else { -distance };
                velocity[axis] = approach(velocity[axis], target, max_step);
            }
        }
        self.velocity = Vec3::new(velocity[0], velocity[1], velocity[2]);
        vec3::add_assign_scaled(&mut self.position, &self.velocity, delta);
    }
}

/// The velocity the hover starts with (code literals of the original: 50/3, 100/3 and 50).
const ENTER_VELOCITY: Vec3 = Vec3 {
    x: 16.666668,
    y: 33.333336,
    z: 50.0,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_enter_velocity_is_the_originals_literals() {
        // 0x41855556, 0x42055556 and 0x42480000.
        assert_eq!(ENTER_VELOCITY.x.to_bits(), 0x4185_5556);
        assert_eq!(ENTER_VELOCITY.y.to_bits(), 0x4205_5556);
        assert_eq!(ENTER_VELOCITY.z.to_bits(), 0x4248_0000);
    }
}
