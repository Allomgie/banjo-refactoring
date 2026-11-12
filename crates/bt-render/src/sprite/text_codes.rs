//! The control codes of the game's text format, and the helpers that append
//! them to a string (`overlays/fx/fontstring.c`, five functions).
//!
//! # What the original does
//!
//! A string of the game is bytes, ended by a zero. The text printer
//! (`bt_render::sprite::print_queue`) treats three kinds of byte as control
//! codes: `0xFD` starts an escape sequence of a letter and, for some
//! letters, arguments; `0xFE` and `0xFF` set a marker of the printer. The
//! overlay `fontstring` has four helpers that append an escape sequence to a
//! string, and one that finds the end of a string (the original returns its
//! address). The dialog box uses the icon helper to turn the characters that
//! stand for icons into escape sequences.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxfontstring` | [`end_of_string`] |
//! | `fxfontstring_entrypoint_0` | [`append_jitter`] |
//! | `fxfontstring_entrypoint_1` | [`append_alpha`] |
//! | `fxfontstring_entrypoint_2` | [`append_colour`] |
//! | `fxfontstring_entrypoint_3` | [`append_icon`] |
//!
//! | Sequence | Bytes | What the printer does |
//! |---|---|---|
//! | [`TextCode::JitterOff`] | `FD 'l'` | stops shaking the glyphs |
//! | [`TextCode::JitterOn`] | `FD 'h'` | shakes the glyphs |
//! | [`TextCode::Alpha`] | `FD 'a' n` | sets the alpha of the following text |
//! | [`TextCode::Colour`] | `FD 'c' r g b` | sets the colour of the following text |
//! | [`TextCode::Icon`] | `FD 'i' lo hi size+1` | draws the sprite `hi:lo` inline |
//!
//! The printer also knows `FD 'j'` (selects font 2), `FD 'p'` (does nothing)
//! and the markers `FE` and `FF`; no helper writes them, so they are
//! [`EscapeLetter`]s and constants only, for the printer's parser.
//!
//! # Equivalence decisions
//!
//! * **Strings are `Vec<u8>` without a terminator** (the convention of
//!   `bt_core::util`): the helpers append to the string, and the original's
//!   terminating zero after the appended bytes is the end of the vector. The
//!   oracle adapter builds the vector from the bytes before the first zero
//!   and writes the result back with a zero.
//! * **The codes are an enum.** The bytes are written where the helpers
//!   append ([`TextCode::append_to`]); the printer's parser reads the
//!   letters through [`EscapeLetter`].
//! * **The clamp.** The alpha and the three colour channels are clamped to
//!   1 to 255 (a zero byte would end the string): a value of 0 or less
//!   becomes 1, 256 or more becomes 255.
//! * **No return values.** `fxfontstring_entrypoint_2` is declared to
//!   return a pointer and `fxfontstring_entrypoint_3` an `int`, but neither
//!   has a return statement (the C ends with a store), and the one caller
//!   of the game (the dialog box calls the icon helper) ignores the result:
//!   D finding. The port returns nothing.
//! * **The icon's size byte.** The helper writes `size + 1` as one byte: the
//!   port wraps like the original's store does.
//! * **Which helpers have a caller.** Only `fxfontstring_entrypoint_3` is
//!   called (`overlays/gc/zoombox.c`); the other three have no caller in the
//!   game (decomp `dd255b2`), and the string finder is only called by them.

/// The byte that starts an escape sequence.
pub const ESCAPE: u8 = 0xFD;

/// The marker byte that sets the printer's marker to 1 (`0xFE`).
pub const MARKER_LOW: u8 = 0xFE;

/// The marker byte that sets the printer's marker to 2 (`0xFF`).
pub const MARKER_HIGH: u8 = 0xFF;

/// The letters that follow the escape byte, as the printer reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapeLetter {
    /// `'l'`: stop shaking the glyphs.
    JitterOff,
    /// `'h'`: shake the glyphs.
    JitterOn,
    /// `'j'`: select font 2 and clear the marker.
    SelectFont2,
    /// `'a'`: one byte follows, the alpha.
    Alpha,
    /// `'c'`: three bytes follow, the colour.
    Colour,
    /// `'i'`: three bytes follow, the sprite id (low byte first) and the
    /// size plus one.
    Icon,
    /// `'p'`: no effect.
    Pause,
}

impl EscapeLetter {
    /// The letter as it stands in a string.
    pub const fn byte(self) -> u8 {
        match self {
            EscapeLetter::JitterOff => b'l',
            EscapeLetter::JitterOn => b'h',
            EscapeLetter::SelectFont2 => b'j',
            EscapeLetter::Alpha => b'a',
            EscapeLetter::Colour => b'c',
            EscapeLetter::Icon => b'i',
            EscapeLetter::Pause => b'p',
        }
    }

    /// The code of a letter, or `None` for a letter the printer does not
    /// know.
    pub const fn from_byte(byte: u8) -> Option<EscapeLetter> {
        match byte {
            b'l' => Some(EscapeLetter::JitterOff),
            b'h' => Some(EscapeLetter::JitterOn),
            b'j' => Some(EscapeLetter::SelectFont2),
            b'a' => Some(EscapeLetter::Alpha),
            b'c' => Some(EscapeLetter::Colour),
            b'i' => Some(EscapeLetter::Icon),
            b'p' => Some(EscapeLetter::Pause),
            _ => None,
        }
    }
}

/// An escape sequence the helpers of the overlay write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextCode {
    /// Stop shaking the glyphs: `FD 'l'`.
    JitterOff,
    /// Shake the glyphs: `FD 'h'`.
    JitterOn,
    /// Set the alpha of the following text: `FD 'a' n`. The byte is never
    /// zero for a code made by [`append_alpha`].
    Alpha(u8),
    /// Set the colour of the following text: `FD 'c' r g b`.
    Colour {
        /// Red.
        r: u8,
        /// Green.
        g: u8,
        /// Blue.
        b: u8,
    },
    /// Draw a sprite inline: `FD 'i' lo hi size+1`.
    Icon {
        /// The sprite's asset id (16 bits).
        id: u16,
        /// The byte after the id: the icon's size plus one.
        size_plus_one: u8,
    },
}

impl TextCode {
    /// Appends the sequence's bytes to `text`.
    pub fn append_to(self, text: &mut Vec<u8>) {
        text.push(ESCAPE);
        match self {
            TextCode::JitterOff => text.push(EscapeLetter::JitterOff.byte()),
            TextCode::JitterOn => text.push(EscapeLetter::JitterOn.byte()),
            TextCode::Alpha(alpha) => text.extend_from_slice(&[EscapeLetter::Alpha.byte(), alpha]),
            TextCode::Colour { r, g, b } => {
                text.extend_from_slice(&[EscapeLetter::Colour.byte(), r, g, b]);
            }
            TextCode::Icon { id, size_plus_one } => {
                let [low, high] = id.to_le_bytes();
                text.extend_from_slice(&[EscapeLetter::Icon.byte(), low, high, size_plus_one]);
            }
        }
    }
}

/// A channel or alpha value as a byte of the string: 1 to 255.
fn non_zero_byte(value: i32) -> u8 {
    value.clamp(1, 255) as u8
}

/// The index of the end of the string: the length of the vector, which is
/// where the original's terminating zero stands (`func_80800000_fxfontstring`,
/// the original returns the address of the zero). The string ends at the
/// first zero byte of `text`, or at its end if it has none.
#[doc(alias = "func_80800000_fxfontstring")]
pub fn end_of_string(text: &[u8]) -> usize {
    text.iter().position(|&b| b == 0).unwrap_or(text.len())
}

/// Appends the jitter code: on if `on` (the original's argument is not
/// zero), else off (`fxfontstring_entrypoint_0`). No caller in the game
/// (decomp `dd255b2`).
#[doc(alias = "fxfontstring_entrypoint_0")]
pub fn append_jitter(text: &mut Vec<u8>, on: bool) {
    let code = if on {
        TextCode::JitterOn
    } else {
        TextCode::JitterOff
    };
    code.append_to(text);
}

/// Appends the alpha code with `alpha` clamped to 1 to 255
/// (`fxfontstring_entrypoint_1`). No caller in the game (decomp `dd255b2`).
#[doc(alias = "fxfontstring_entrypoint_1")]
pub fn append_alpha(text: &mut Vec<u8>, alpha: i32) {
    TextCode::Alpha(non_zero_byte(alpha)).append_to(text);
}

/// Appends the colour code with each channel clamped to 1 to 255
/// (`fxfontstring_entrypoint_2`). No caller in the game (decomp `dd255b2`).
#[doc(alias = "fxfontstring_entrypoint_2")]
pub fn append_colour(text: &mut Vec<u8>, r: i32, g: i32, b: i32) {
    TextCode::Colour {
        r: non_zero_byte(r),
        g: non_zero_byte(g),
        b: non_zero_byte(b),
    }
    .append_to(text);
}

/// Appends the icon code for the sprite `icon_id` (its low 16 bits) and the
/// size byte `size + 1` (`fxfontstring_entrypoint_3`).
#[doc(alias = "fxfontstring_entrypoint_3")]
pub fn append_icon(text: &mut Vec<u8>, icon_id: u32, size: i32) {
    TextCode::Icon {
        id: icon_id as u16,
        size_plus_one: size.wrapping_add(1) as u8,
    }
    .append_to(text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_written_as_the_printer_reads_them() {
        let mut text = b"ab".to_vec();
        append_jitter(&mut text, true);
        append_jitter(&mut text, false);
        assert_eq!(text, [b'a', b'b', 0xFD, b'h', 0xFD, b'l']);
        let mut text = Vec::new();
        append_icon(&mut text, 0x1_0B59, 3);
        assert_eq!(text, [0xFD, b'i', 0x59, 0x0B, 4]);
        let mut text = Vec::new();
        append_icon(&mut text, 0, 255);
        assert_eq!(text, [0xFD, b'i', 0, 0, 0]);
    }

    #[test]
    fn alpha_and_colour_are_clamped_to_one_to_255() {
        let alpha = |n: i32| {
            let mut text = Vec::new();
            append_alpha(&mut text, n);
            text
        };
        assert_eq!(alpha(i32::MIN), [0xFD, b'a', 1]);
        assert_eq!(alpha(0), [0xFD, b'a', 1]);
        assert_eq!(alpha(1), [0xFD, b'a', 1]);
        assert_eq!(alpha(255), [0xFD, b'a', 255]);
        assert_eq!(alpha(256), [0xFD, b'a', 255]);
        assert_eq!(alpha(i32::MAX), [0xFD, b'a', 255]);
        let mut text = Vec::new();
        append_colour(&mut text, -5, 100, 300);
        assert_eq!(text, [0xFD, b'c', 1, 100, 255]);
    }

    #[test]
    fn the_end_of_a_string_is_its_first_zero() {
        assert_eq!(end_of_string(b"abc\0def"), 3);
        assert_eq!(end_of_string(b"abc"), 3);
        assert_eq!(end_of_string(b""), 0);
    }

    #[test]
    fn every_letter_round_trips() {
        for byte in 0..=255u8 {
            if let Some(letter) = EscapeLetter::from_byte(byte) {
                assert_eq!(letter.byte(), byte);
            }
        }
        assert_eq!(EscapeLetter::from_byte(b'x'), None);
    }
}
