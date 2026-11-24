//! The talon torpedo (`TalonTorpedo`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ports
//! [`TalonTorpedo::restart`] (`bakaztorpedo_entrypoint_3`).

use bt_audio::sfx::SourceId;

/// U2 T3. +0xB0 (0x20 bytes).
#[derive(Default)]
pub struct TalonTorpedo {
    pub tail_bend: f32,
    pub tail_bend_target: f32,
    pub body_bend: f32,
    pub mode: u8,
    pub time_left: f32,
    pub spin_angle: f32,
    pub spin_rate: f32,
    pub motor_sound: SourceId,
}

impl TalonTorpedo {
    /// The time a torpedo lasts, in seconds.
    pub const DURATION: f32 = 20.0;

    /// Gives the torpedo its whole time again.
    #[doc(alias = "bakaztorpedo_entrypoint_3")]
    pub fn restart(&mut self) {
        self.time_left = Self::DURATION;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restart_gives_the_whole_time() {
        let mut torpedo = TalonTorpedo {
            tail_bend: 1.0,
            tail_bend_target: 2.0,
            body_bend: 3.0,
            mode: 4,
            time_left: 0.5,
            spin_angle: 5.0,
            spin_rate: 6.0,
            motor_sound: SourceId::default(),
        };
        torpedo.restart();
        assert_eq!(torpedo.time_left, 20.0);
        assert_eq!(torpedo.mode, 4);
    }
}
