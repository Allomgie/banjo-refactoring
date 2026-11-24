//! The egg cursor (`EggCursor`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/first_person.md` fills it in
//! its own step (nothing is ported here yet).

/// U3 T3. +0x68 (0x1C bytes).
#[derive(Default)]
pub struct EggCursor {
    pub x: f32,
    pub y: f32,
    pub visible: bool,
    pub mode: EggCursorMode,
    pub enabled: u8,
    pub timer: f32,
    pub curve: u8,
    pub alpha: i32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum EggCursorMode {
    #[default]
    Off = 0,
    Idle = 1,
    Aiming = 2,
    Opening = 3,
    Closing = 4,
    Pulse = 5,
}
