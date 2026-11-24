//! The stick (`Stick`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/input.md` fills it in
//! its own step (nothing is ported here yet).

/// The stick's block (`BaStick`, +0x128, 0x68 bytes).
pub struct Stick {
    /// +0x00: the zones pushed by `push_zones` (room for two; the third place is `zones`
    /// itself, a fourth panics: input.md §2, Q-4c2-9).
    pub saved: [StickZones; Stick::SAVED_ROOM],
    pub zones: StickZones, // +0x38
    pub value: [f32; 2],   // +0x54: x, y
    pub angle: f32,        // +0x5C
    pub distance: f32,     // +0x60
    /// +0x64: frozen by the api \[O1: stores its argument\].
    pub frozen: u8,
    /// +0x65: held by the clockwork Kazooie's launch \[O1\].
    pub clockwork_hold: u8,
    /// +0x66: the number of saved zones.
    pub saved_count: u8,
    /// +0x67: set by the reset; the first update reads a resting stick and clears it \[O1\].
    pub fresh: bool,
}
impl Stick {
    pub const SAVED_ROOM: usize = 2;
}

/// The zones' bounds and where the stick is in its zone (`BaStickZone`, 0x1C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickZones {
    pub position: f32,   // +0x00
    pub zone: StickZone, // +0x04
    pub upper: [f32; 5], // +0x08: the upper end of each zone
}

/// A zone of the stick (`BsStickZoneId`, 0 to 4) \[O2: closed; the update stores literals\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum StickZone {
    #[default]
    Dead = 0,
    First = 1,
    Second = 2,
    Third = 3,
    Fourth = 4,
}
