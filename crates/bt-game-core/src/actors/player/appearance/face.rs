//! The face: the blink sequences, the eyes and the appearance block.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/face.md` fills it in
//! its own step (nothing is ported here yet).

/// T1. The blink sequence (`BaUnknown20`, 0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceSequence {
    /// +0x00: the running sequence [O2: only `start_sequence` writes it, with the three ids].
    pub sequence: BlinkSequence,
    /// +0x04: the time left of the current entry.
    pub timer: f32,
    /// +0x08: the current entry.
    pub entry: u8,
    /// +0x09: 1 stopped, 2 running \[O2: the setter stores its argument\].
    pub mode: u8,
}

/// T5. The eyelids (0x20 bytes): four channels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeBlink {
    pub channels: [EyelidChannel; 4],
}
impl EyeBlink {
    pub const ENDED: i32 = 1;
    pub const RUNNING: i32 = 2;
}

/// T8. The appearance parameters (0x18 bytes). Bytes +0x0D to +0x17 are
/// part selectors the states set; each setter stores its argument's low
/// byte \[O1\].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// +0x00, +0x04: the eyelids of channels 0 and 1, 0 open to 1 closed.
    pub eyelids: [f32; 2],
    pub expression_delay: f32,  // +0x08
    pub pending_expression: u8, // +0x0C
    pub beak_pose: u8,          // +0x0D (egg assault)
    pub leg_pose: u8,           // +0x0E (talon trot, hatch)
    /// +0x0F: the shoes' feet (the interface's `set_byte_0f`).
    pub feet: u8,
    pub expression: u8,        // +0x10
    pub long_legs: u8,         // +0x11
    pub pack_shown: u8,        // +0x12
    pub idle_hands: u8,        // +0x13 (Mumbo)
    pub casting_hands: u8,     // +0x14 (Mumbo)
    pub torpedo_pose: u8,      // +0x15
    pub first_person_part: u8, // +0x16
    /// +0x17: Banjo is alone; the pair's parts are not set (the interface's `set_byte_17`).
    pub banjo_alone: u8,
}

/// T2. A blink sequence of the ROM (`D_80117D80`, `D_80117CFC`, `D_80117CC0`) \[O2: 0 to 2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlinkSequence(pub i32);
impl BlinkSequence {
    pub const ONCE: Self = Self(0);
    pub const IDLE: Self = Self(1);
    pub const DOUBLE: Self = Self(2);
}

/// T6. One eyelid channel (8 bytes; +0x05 to +0x07 padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyelidChannel {
    pub duration: f32,      // +0x00
    pub state: EyelidState, // +0x04 [O2]
}

/// T7. What an eyelid does [O2: the update's switch has no default; the
/// table's channel entries start state 1 only].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EyelidState(pub u8);
impl EyelidState {
    pub const IDLE: Self = Self(0);
    pub const CLOSING: Self = Self(1);
    pub const CLOSED: Self = Self(2);
    pub const OPENING: Self = Self(3);
    pub const OPENING_NOW: Self = Self(4);
    pub const CLOSING_TO_IDLE: Self = Self(5);
}

/// T4. The three sequences (ROM content, loaded at run time into `Players::appearance`).
#[derive(Clone, Debug, Default)]
pub struct BlinkTables {
    pub sequences: [Vec<BlinkEntry>; 3],
}

/// T3. One entry of a blink sequence (ROM content, 0xC bytes; R-1.10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlinkEntry {
    /// The time until the next entry.
    pub wait: f32,
    /// The eyelid channel to close (4: the end, or the loop when `wait` is not 0).
    pub channel: u8,
    /// The time the eyelid takes to close.
    pub close_time: f32,
}
