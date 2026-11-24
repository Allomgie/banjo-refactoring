//! The face: the blink sequences, the eyes and the appearance block (`core2/1E6E870.c`,
//! `core2/1E79FD0.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/face.md` fills it in. Step K0-c ports the
//! level-0 setters of the two blocks: [`EyeBlink::close_to_idle`] (`func_80095124`),
//! [`EyeBlink::open`] (`func_8009518C`), [`Appearance::set_expression_after`] (`func_800A0D14`),
//! [`Appearance::set_banjo_alone`] (`func_800A0D68`) and [`Appearance::set_feet`]
//! (`func_800A0DB8`). `func_800A0714` (the part selectors) needs the player's blocks and the
//! model world and is deferred (`mapping/deferred.toml`).
//!
//! Equivalence decisions:
//! - The channel of an eyelid setter is an `int` in the original and indexes the four channels
//!   without a test; a channel beyond the four writes beside the block. The callers pass
//!   literals (glitch candidate): the port panics with a message of its own.
//! - `func_8009518C` is declared `int` in the original and returns nothing a caller reads.

/// T1. The blink sequence (`BaUnknown20`, 0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BlinkSequence(pub i32);
impl BlinkSequence {
    pub const ONCE: Self = Self(0);
    pub const IDLE: Self = Self(1);
    pub const DOUBLE: Self = Self(2);
}

/// T6. One eyelid channel (8 bytes; +0x05 to +0x07 padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct EyelidChannel {
    pub duration: f32,      // +0x00
    pub state: EyelidState, // +0x04 [O2]
}

/// T7. What an eyelid does [O2: the update's switch has no default; the
/// table's channel entries start state 1 only].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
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

impl EyeBlink {
    /// The channel `channel` of the four, or a panic for a channel beyond them (the original
    /// writes beside the block; glitch candidate, the callers pass literals).
    fn channel_mut(&mut self, channel: i32, setter: &str) -> &mut EyelidChannel {
        usize::try_from(channel)
            .ok()
            .and_then(|channel| self.channels.get_mut(channel))
            .unwrap_or_else(|| {
                panic!("EyeBlink::{setter}: the channel {channel} is not one of the four channels (0 to 3)")
            })
    }

    /// Starts a channel closing and then going back to idle, in `duration` seconds
    /// (`func_80095124`: the state 5, the duration).
    ///
    /// # Panics
    ///
    /// For a channel outside 0 to 3 (the original writes beside the block).
    #[doc(alias = "func_80095124")]
    pub fn close_to_idle(&mut self, channel: i32, duration: f32) {
        let channel = self.channel_mut(channel, "close_to_idle");
        channel.state = EyelidState::CLOSING_TO_IDLE;
        channel.duration = duration;
    }

    /// Starts a channel opening at once, in `duration` seconds (`func_8009518C`: the state 4,
    /// the duration).
    ///
    /// # Panics
    ///
    /// For a channel outside 0 to 3 (the original writes beside the block).
    #[doc(alias = "func_8009518C")]
    pub fn open(&mut self, channel: i32, duration: f32) {
        let channel = self.channel_mut(channel, "open");
        channel.state = EyelidState::OPENING_NOW;
        channel.duration = duration;
    }
}

impl Appearance {
    /// Sets the expression, after `delay` seconds (`func_800A0D14`; at once for a delay of 0).
    ///
    /// The delay and the pending expression are stored first; the expression itself changes
    /// only for a delay equal to 0 (also -0), else the countdown of the update applies the
    /// pending one. The expression keeps the low byte of its argument.
    #[doc(alias = "func_800A0D14")]
    pub fn set_expression_after(&mut self, expression: i32, delay: f32) {
        self.expression_delay = delay;
        self.pending_expression = expression as u8;
        if delay == 0.0 {
            self.expression = expression as u8;
        }
    }

    /// Sets whether Banjo is alone (`func_800A0D68`; the low byte of the argument).
    #[doc(alias = "func_800A0D68")]
    pub fn set_banjo_alone(&mut self, value: i32) {
        self.banjo_alone = value as u8;
    }

    /// Sets the shoes' feet (`func_800A0DB8`; the low byte of the argument).
    #[doc(alias = "func_800A0DB8")]
    pub fn set_feet(&mut self, value: i32) {
        self.feet = value as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eyes() -> EyeBlink {
        EyeBlink {
            channels: [EyelidChannel {
                duration: 0.0,
                state: EyelidState::IDLE,
            }; 4],
        }
    }

    fn appearance() -> Appearance {
        Appearance {
            eyelids: [0.0; 2],
            expression_delay: 9.0,
            pending_expression: 9,
            beak_pose: 1,
            leg_pose: 2,
            feet: 3,
            expression: 4,
            long_legs: 5,
            pack_shown: 6,
            idle_hands: 7,
            casting_hands: 8,
            torpedo_pose: 9,
            first_person_part: 10,
            banjo_alone: 11,
        }
    }

    #[test]
    fn eyelid_setters_write_state_and_duration_of_their_channel() {
        let mut blink = eyes();
        blink.close_to_idle(2, 0.09);
        blink.open(3, 0.034);
        assert_eq!(blink.channels[2].state, EyelidState::CLOSING_TO_IDLE);
        assert_eq!(blink.channels[2].duration, 0.09);
        assert_eq!(blink.channels[3].state, EyelidState::OPENING_NOW);
        assert_eq!(blink.channels[3].duration, 0.034);
        assert_eq!(blink.channels[0], eyes().channels[0]);
        assert_eq!(blink.channels[1], eyes().channels[1]);
    }

    #[test]
    #[should_panic(expected = "EyeBlink::close_to_idle: the channel 4 is not one of the four")]
    fn a_fifth_channel_panics_in_close_to_idle() {
        eyes().close_to_idle(4, 1.0);
    }

    #[test]
    #[should_panic(expected = "EyeBlink::open: the channel -1 is not one of the four")]
    fn a_negative_channel_panics_in_open() {
        eyes().open(-1, 1.0);
    }

    #[test]
    fn the_expression_changes_at_once_only_without_a_delay() {
        let mut block = appearance();
        block.set_expression_after(0x105, 0.2);
        assert_eq!((block.pending_expression, block.expression), (5, 4));
        assert_eq!(block.expression_delay, 0.2);
        block.set_expression_after(0x106, -0.0);
        assert_eq!((block.pending_expression, block.expression), (6, 6));
        assert_eq!(block.expression_delay.to_bits(), (-0.0f32).to_bits());
    }

    #[test]
    fn the_byte_setters_keep_the_low_byte() {
        let mut block = appearance();
        block.set_banjo_alone(0x1FF);
        block.set_feet(-2);
        assert_eq!((block.banjo_alone, block.feet), (0xFF, 0xFE));
        assert_eq!(block.beak_pose, 1);
    }
}
