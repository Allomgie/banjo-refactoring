//! The pair's block and the split-off, rejoin and partner functions.
//!
//! Provenance: `overlays/ba/duo.c`, plan `4c/g1/duo.md` F3 (C3). This step (4c K0-a) ports the
//! block's accessors (level 0): [`Duo::meeting_requested`] (`baduo_entrypoint_3`),
//! [`Duo::apart`] (`_4`), [`Duo::set_meeting_requested`] (`_10`), [`Duo::set_apart`] (`_11`),
//! [`Duo::set_meeting_point`] (`_8`) and [`Duo::set_meeting_yaw`] (`_9`). The functions that
//! spawn, change states or move the camera are world functions of other steps.
//!
//! Equivalence decisions:
//! - The two flag setters store the low byte of the `int` they get (O1); the port's argument is
//!   the byte (`as u8` at the caller's door), the spec draws the `int` whole.
//! - `baduo_entrypoint_8` is declared with one parameter and copies the point its caller left in
//!   the second argument register (K&R, category D): the port takes the point explicitly.

use crate::actors::player::DuoState;
use bt_core::math::vec3::Vec3;

/// T20 (duo). The pair's block (+0x58, 0x14 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Duo {
    /// +0x00 (T25) \[O2\].
    pub state: DuoState,
    /// +0x01: a meeting point was given (set with the point and the yaw by the state
    /// machine's answers) [O1: `_baduo_entrypoint_10` stores the low byte of its argument]. (P)
    pub meeting_requested: u8,
    /// +0x02: 1 when split, 0 when together [O1: `_baduo_entrypoint_11` stores the low byte]. (P)
    pub apart: u8,
    /// +0x03: padding (O10).
    pub padding_03: u8,
    /// +0x04.
    pub meeting_yaw: f32,
    /// +0x08.
    pub meeting_point: Vec3,
}

/// T21. The four ways a second player leaves the first (4c's `SplitOff`, kept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitOff {
    ClockworkKazooie,
    Partner,
    Mumbo,
    GoldenGoliath,
}

impl Duo {
    /// Whether a meeting point was given.
    #[doc(alias = "baduo_entrypoint_3", alias = "_baduo_entrypoint_3")]
    pub fn meeting_requested(&self) -> u8 {
        self.meeting_requested
    }

    /// Whether the pair is split (1) or together (0).
    #[doc(alias = "baduo_entrypoint_4", alias = "_baduo_entrypoint_4")]
    pub fn apart(&self) -> u8 {
        self.apart
    }

    /// Stores the flag's byte.
    #[doc(alias = "baduo_entrypoint_10", alias = "_baduo_entrypoint_10")]
    pub fn set_meeting_requested(&mut self, value: u8) {
        self.meeting_requested = value;
    }

    /// Stores the flag's byte.
    #[doc(alias = "baduo_entrypoint_11", alias = "_baduo_entrypoint_11")]
    pub fn set_apart(&mut self, value: u8) {
        self.apart = value;
    }

    /// Copies the point the pair meets at.
    #[doc(alias = "baduo_entrypoint_8", alias = "_baduo_entrypoint_8")]
    pub fn set_meeting_point(&mut self, point: &Vec3) {
        self.meeting_point = *point;
    }

    /// Stores the yaw the pair meets at.
    #[doc(alias = "baduo_entrypoint_9", alias = "_baduo_entrypoint_9")]
    pub fn set_meeting_yaw(&mut self, yaw: f32) {
        self.meeting_yaw = yaw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_setter_reaches_its_own_getter_only() {
        let mut duo = Duo::default();
        duo.set_meeting_requested(1);
        assert_eq!((duo.meeting_requested(), duo.apart()), (1, 0));
        duo.set_apart(0xFF);
        duo.set_meeting_requested(0);
        assert_eq!((duo.meeting_requested(), duo.apart()), (0, 0xFF));
    }

    #[test]
    fn the_point_and_the_yaw_are_stored_whole() {
        let mut duo = Duo::default();
        duo.set_meeting_point(&Vec3 {
            x: 1.0,
            y: -2.0,
            z: 3.5,
        });
        duo.set_meeting_yaw(-0.25);
        assert_eq!(
            duo.meeting_point,
            Vec3 {
                x: 1.0,
                y: -2.0,
                z: 3.5
            }
        );
        assert_eq!(duo.meeting_yaw, -0.25);
    }
}
