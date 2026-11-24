//! The egg fire (`EggFire`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/first_person.md` fills it in. Step K0-c ports
//! [`EggFire::shot_pending`] (`baeggfire_entrypoint_8`).

use crate::actors::player::EggKind;

/// U3 T4. +0x6C (0x14 bytes).
#[derive(Default)]
pub struct EggFire {
    pub cooldown: f32,
    pub burst_count: i32,
    pub state: EggFireState,
    pub requested: bool,
    pub kind: EggKind,
    pub kind_sounds: u8,
    pub launch_sounds: u8,
    pub sound_timer_running: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EggFireState(pub i32);

impl EggFire {
    /// Whether a shot is under way: the fire state is 2 or more.
    #[must_use]
    #[doc(alias = "baeggfire_entrypoint_8")]
    pub fn shot_pending(&self) -> bool {
        self.state.0 >= 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_is_pending_from_state_two_on() {
        let fire = |state| EggFire {
            cooldown: 0.0,
            burst_count: 0,
            state: EggFireState(state),
            requested: false,
            kind: EggKind::NONE,
            kind_sounds: 0,
            launch_sounds: 0,
            sound_timer_running: false,
        };
        assert!(!fire(1).shot_pending());
        assert!(fire(2).shot_pending());
        assert!(!fire(-5).shot_pending());
        assert!(fire(i32::MAX).shot_pending());
    }
}
