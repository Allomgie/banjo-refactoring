//! The hover mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovehover_entrypoint_0` (leave: nothing) and
//! `bamovehover_entrypoint_1` (enter); the rest is the plan's rest.

use crate::actors::player::movement::physics::{HoverMove, Physics};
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
}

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
