//! The cough (`Cough`, `overlays/ba/cough.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/sounds.md` fills it in. Step K0-c ports the
//! state getter `bacough_entrypoint_1` (level 0) as a method of the block; the setter, the
//! free, the init and the per-frame update need the player's components and the world and
//! are not part of this step.

/// T4. The cough (`BaCough`, 8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Cough {
    pub state: CoughState, // +0x00 [O2]
    /// +0x04: the time to the next cough.
    pub wait: f32,
}

/// T5. The cough's state \[O2: the setter stores the argument's low byte; 0 to 2 are passed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CoughState(pub u8);
impl CoughState {
    pub const RESET: Self = Self(0);
    pub const OFF: Self = Self(1);
    pub const ON: Self = Self(2);
}

impl Cough {
    /// The cough's state (`bacough_entrypoint_1`, `_bacough_entrypoint_1`): 0 reset, 1 off,
    /// 2 on, or whatever byte was stored.
    #[doc(alias = "bacough_entrypoint_1")]
    #[doc(alias = "_bacough_entrypoint_1")]
    pub fn state(&self) -> u8 {
        self.state.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_is_the_stored_byte() {
        for byte in [0, 1, 2, 3, 0xFF] {
            let cough = Cough {
                state: CoughState(byte),
                wait: 1.5,
            };
            assert_eq!(cough.state(), byte);
        }
    }
}
