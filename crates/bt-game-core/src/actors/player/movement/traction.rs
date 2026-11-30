//! The traction override (`TractionOverride`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in its own step.
//! The rest of the plan (wave 4c, `g4/movement_physics`) ports `func_80094E78`, `func_80094E98`,
//! `func_80094EEC`, `func_80094F14` and `func_80094F38`; `func_80094E70` (the size of the block) is
//! dropped with the block (plan F9).
//!
//! The override holds, for each of the five media of the ground table, a switch byte and a factor.
//! The media 1 to 4 are the closed set [`Medium`]; index 0 is never used. The switch is stored as
//! the byte comes and counts as on when it is not 0.

use crate::actors::framework::state::PropertyDefaults;
use crate::actors::player::collision::Medium;
use crate::actors::player::{Player, PlayerSlot, PlayersState};
use bt_render::animation::AnimationEvaluator;

/// T6 (+0x74).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TractionOverride {
    pub enabled: [u8; 5],
    pub factors: [f32; 5],
}

/// A state accessor of the property defaults (`D_8011B960`, the table `func_800D8840` reads): ROM
/// content the world holds (4a's `BodyState::property_defaults`). Declared by the plan of
/// `g4/movement_physics` for the traction; the concrete `World` implements it by returning the
/// framework's table.
pub trait PropertyDefaultsAccess {
    /// The table of property defaults.
    fn property_defaults(&self) -> &PropertyDefaults;
}

impl TractionOverride {
    /// Switches every override off; the factors stay (`func_80094F38`).
    #[doc(alias = "func_80094F38")]
    pub fn reset(&mut self) {
        self.enabled = [0; 5];
    }

    /// Sets the switch of a medium, as the byte comes, and its factor (`func_80094F14`).
    #[doc(alias = "func_80094F14")]
    pub fn set(&mut self, medium: Medium, enabled: u8, factor: f32) {
        self.enabled[medium as usize] = enabled;
        self.factors[medium as usize] = factor;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// The medium the traction is looked up for: the one the player's collision is in. The
    /// original's definition passes the player on to the collision's getter without declaring it, as
    /// a K&R call (`func_80094E78`).
    #[doc(alias = "func_80094E78")]
    pub fn traction_medium(&self) -> Medium {
        self.collision.medium()
    }

    /// Whether the player is in a medium (`func_80094EEC`; no caller in the game).
    #[doc(alias = "func_80094EEC")]
    pub fn in_medium(&self, medium: Medium) -> bool {
        self.collision.medium() == medium
    }
}

/// The traction of the player's medium: the override's factor when its switch is on, else the
/// table's default for the medium (`func_80094E98`).
#[doc(alias = "func_80094E98")]
pub fn traction<W: PlayersState + PropertyDefaultsAccess>(world: &W, player: PlayerSlot) -> f32 {
    let player = world.player(player);
    let medium = player.traction_medium();
    let traction = &player.traction_override;
    if traction.enabled[medium as usize] != 0 {
        return traction.factors[medium as usize];
    }
    world.property_defaults().value(medium as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reset_switches_off_and_keeps_the_factors() {
        let mut traction = TractionOverride::default();
        traction.set(Medium::Water, 7, 0.25);
        assert_eq!(traction.enabled[Medium::Water as usize], 7);
        traction.reset();
        assert_eq!(traction.enabled, [0; 5]);
        assert_eq!(traction.factors[Medium::Water as usize], 0.25);
    }
}
