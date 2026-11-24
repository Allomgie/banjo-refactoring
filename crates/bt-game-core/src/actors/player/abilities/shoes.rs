//! The shoes (`Shoes`) and the claw clamber boots' wall walk.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ports
//! [`Shoes::mode`] (`bashoes_entrypoint_1`) and [`Shoes::set_time`] (`bashoes_entrypoint_12`).

use crate::actors::player::PlayerSlot;
use crate::actors::player::ShoesMode;

/// U2 T1. +0x10C (0x18 bytes).
pub struct Shoes<W> {
    pub time: f32,
    pub mode: ShoesMode,
    pub alarm_muted: u8,
    pub on_change: Option<fn(&mut W, PlayerSlot, ShoesMode, ShoesMode)>,
    pub on_update: Option<fn(&mut W, PlayerSlot, ShoesMode)>,
    pub clamber_kind: u8,
    pub grip: f32,
}

impl<W> Shoes<W> {
    /// The shoes' mode (1 none, 2 available, 3 to 5 worn).
    #[must_use]
    #[doc(alias = "bashoes_entrypoint_1")]
    pub fn mode(&self) -> ShoesMode {
        self.mode
    }

    /// Sets the time the worn shoes have left.
    #[doc(alias = "bashoes_entrypoint_12")]
    pub fn set_time(&mut self, time: f32) {
        self.time = time;
    }
}

impl<W> Default for Shoes<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            time: Default::default(),
            mode: Default::default(),
            alarm_muted: Default::default(),
            on_change: Default::default(),
            on_update: Default::default(),
            clamber_kind: Default::default(),
            grip: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_read_and_the_time_is_stored() {
        let mut shoes: Shoes<()> = Shoes {
            time: 0.0,
            mode: ShoesMode::AVAILABLE,
            alarm_muted: 0,
            on_change: None,
            on_update: None,
            clamber_kind: 0,
            grip: 0.0,
        };
        assert_eq!(shoes.mode(), ShoesMode::AVAILABLE);
        shoes.set_time(12.5);
        assert_eq!(shoes.time, 12.5);
    }
}
