//! The water state (`WaterState`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the reset and the four getters of the block (`func_800A0FF0`,
//! `func_800A0E58`, `func_800A0FCC`, `func_800A0FD8`, `func_800A0FE4`); the update and the splash
//! are the plan's rest.

/// T2. +0x150.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterState {
    pub below: u8,
    pub dived: u8,
    pub contact: u8,
    pub surface_offset: f32,
    pub float_depth: f32,
    pub saved_surface_offset: f32,
    pub saved_float_depth: f32,
}

impl WaterState {
    /// Resets the state: in contact, not below, not dived, the two depths 50 and 70, nothing saved
    /// (`func_800A0FF0`; the saved float depth is not touched, nothing reads it while the saved
    /// surface offset is -1).
    #[doc(alias = "func_800A0FF0")]
    pub fn reset(&mut self) {
        self.contact = 1;
        self.below = 0;
        self.dived = 0;
        self.surface_offset = 50.0;
        self.float_depth = 70.0;
        self.saved_surface_offset = -1.0;
    }

    /// How far below the surface the collision holds the player in its mode 3 (`func_800A0E58`).
    #[doc(alias = "func_800A0E58")]
    pub fn float_depth(&self) -> f32 {
        self.float_depth
    }

    /// The collision's stable byte, copied (`func_800A0FCC`).
    #[doc(alias = "func_800A0FCC")]
    pub fn contact(&self) -> u8 {
        self.contact
    }

    /// Below the surface (`func_800A0FD8`).
    #[doc(alias = "func_800A0FD8")]
    pub fn below(&self) -> u8 {
        self.below
    }

    /// Under the water since the player last stood firm (`func_800A0FE4`).
    #[doc(alias = "func_800A0FE4")]
    pub fn dived(&self) -> u8 {
        self.dived
    }
}
