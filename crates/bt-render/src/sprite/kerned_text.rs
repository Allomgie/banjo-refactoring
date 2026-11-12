//! Kerned text: the layout of a string with the glyphs moved by a table of
//! kerning pairs, and its printing at a position or centred on the screen
//! (`overlays/fx/kern.c`, all seven functions).
//!
//! # What the original does
//!
//! The overlay `fx/kern` prints the titles of the intro and the pause menu.
//! It lays a string out in two steps. The *layout* gives each character an
//! offset from the start of the string: the previous character's offset plus
//! half the width of the previous glyph and half the width of this one (the
//! glyphs are centred on their position), minus 4 pixels, plus the kerning of
//! the pair, all times the overlay's scale; the vertical offset is the pair's
//! vertical kerning times the scale. The widths are those of font 1. Strings
//! are laid out up to 64 characters. The *printing* then draws the
//! characters from the last to the first at the position plus their offsets,
//! with font 1, between the begin and the end of the text printer. The
//! centred print places the string so that its last character's offset is
//! centred on the 304-pixel screen.
//!
//! The kerning pairs are a table of the overlay's data: the character before
//! (or `*` for any), the character, and the horizontal and vertical
//! correction in pixels; the table ends with an entry whose first character is
//! 0.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxkern` | [`kerning`] |
//! | `func_80800084_fxkern` | [`KernedText::lay_out`] |
//! | `func_80800224_fxkern` | [`KernedText::print`] |
//! | `fxkern_entrypoint_0` | [`KernedText::print_at`] |
//! | `fxkern_entrypoint_1` | [`KernedText::print_centered`] |
//! | `fxkern_entrypoint_2` | [`KernedText::reset`] |
//! | `fxkern_entrypoint_3` | [`KernedText::set_scale`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `B_80800480_fxkern` | [`KernedText::scale`] |
//! | `B_80800488_fxkern` (65 entries) | [`KernedText::offsets`] |
//! | `D_80800420_fxkern` (24 entries) | the `table` argument, ROM content (R-1.10): [`KerningPair`] |
//!
//! # Equivalence decisions
//!
//! * **The overlay's state is a struct**, passed in, with the capacity of
//!   the original's array ([`OFFSET_CAPACITY`], R-4.11): the layout writes
//!   the entries 0 to 63 at most ([`MAX_CHARACTERS`]); the 65th entry of
//!   the array is never written.
//! * **The table is an argument** of the layout, as it is the overlay's
//!   ROM data; the lookup stops at the first entry whose first character is
//!   0 or at the end of the slice, where the original goes on into whatever
//!   follows the table (the table has its end entry).
//! * **The glyph widths are those of font 1** (`func_800D36C4(1, ...)`,
//!   `bt_render::sprite::font`), and the text printer is
//!   `bt_render::sprite::bitmap_font`. The printing sets the printer's font to
//!   1 and does not restore it.
//! * **Return values.** `fxkern_entrypoint_0`, `func_80800224_fxkern` and
//!   `fxkern_entrypoint_2` are declared to return an `int` and have no `return`
//!   statement; the callers (the intro text and the pause menu) ignore the
//!   result, so the port returns nothing (D finding).
//! * **The positions are converted to the printer's integers** by the
//!   call: `(s32)(offset + position)` for each character, with the console's
//!   stop outside the `i32` range ([`truncate_to_i32`], R-4.5b).
//! * **The layout of a short string.** The first entry is written (0, 0) and
//!   the loop starts at the second character, so a string of one character,
//!   or an empty one, returns 0; a zero as the first character does not end
//!   the string, since only the characters from the second on are tested.
//!   The end of the slice ends the string too, where the original reads the
//!   bytes behind it.
//! * **The printed count.** `func_80800224_fxkern` takes the index of the
//!   last character, -1 for none; [`KernedText::print`] takes the number of
//!   characters, that index plus one.
//!
//! # Findings
//!
//! See `reports/porting/bt_render/sprite.md`.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;

use crate::gfx::display_list::DisplayList;

use super::SpriteAssets;
use super::bitmap_font::{SCREEN_WIDTH, TextStyle};
use super::font::FontTable;

/// The most characters the layout handles (the loop stops at the 64th).
pub const MAX_CHARACTERS: usize = 0x40;

/// The entries of the original's offset array (the layout writes at most the
/// first [`MAX_CHARACTERS`]).
pub const OFFSET_CAPACITY: usize = MAX_CHARACTERS + 1;

/// The font the kerned text is printed in.
pub const FONT: i32 = 1;

/// The width of the screen the centred print uses, in pixels: the text
/// printer's, as a float.
const SCREEN: f32 = SCREEN_WIDTH as f32;

/// The pixels the glyphs are moved together by, before the kerning.
const SPACING: f32 = -4.0;

/// One entry of the table of kerning pairs (`FxKernPair59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KerningPair {
    /// The character before, or `*` for any (0 ends the table).
    pub previous: u8,
    /// The character.
    pub current: u8,
    /// The horizontal correction in pixels.
    pub dx: i8,
    /// The vertical correction in pixels.
    pub dy: i8,
}

/// The offset of one character from the start of the string (`KernPos`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct KernOffset {
    /// The horizontal offset.
    pub x: f32,
    /// The vertical offset.
    pub y: f32,
}

/// The kerning of the pair (`previous`, `current`): the correction of the
/// first entry of the table that has the current character and has the
/// previous one or `*`, and (0, 0) if there is none (`func_80800000_fxkern`).
#[doc(alias = "func_80800000_fxkern")]
pub fn kerning(table: &[KerningPair], current: u8, previous: u8) -> (i32, i32) {
    table
        .iter()
        .take_while(|pair| pair.previous != 0)
        .find(|pair| {
            pair.current == current && (pair.previous == previous || pair.previous == b'*')
        })
        .map_or((0, 0), |pair| (i32::from(pair.dx), i32::from(pair.dy)))
}

/// The state of the overlay `fx/kern`: the scale and the offsets of the last
/// layout.
#[derive(Debug, Clone, PartialEq)]
pub struct KernedText {
    /// The scale of the spacing (`B_80800480_fxkern`); the same value as the
    /// printer's size after [`KernedText::set_scale`].
    pub scale: f32,
    /// The offsets of the characters of the last layout
    /// (`B_80800488_fxkern`).
    pub offsets: [KernOffset; OFFSET_CAPACITY],
}

impl KernedText {
    /// The overlay's state as its bss starts: zeros.
    pub const fn new() -> KernedText {
        KernedText {
            scale: 0.0,
            offsets: [KernOffset { x: 0.0, y: 0.0 }; OFFSET_CAPACITY],
        }
    }

    /// Lays `string` out: the offsets of its characters, from the first (0, 0)
    /// to the 64th; returns the index of the last character that has one
    /// (`func_80800084_fxkern`). The loop starts at the second character and
    /// stops at the first zero byte from there on (a zero as the first
    /// character does not end it: the original tests from the second), at the
    /// end of the slice, or at the 64th character.
    ///
    /// # Panics
    ///
    /// As [`FontTable::glyph_width`].
    #[doc(alias = "func_80800084_fxkern")]
    pub fn lay_out(
        &mut self,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        table: &[KerningPair],
        string: &[u8],
    ) -> usize {
        self.offsets[0] = KernOffset::default();
        let pairs = string.iter().zip(string.iter().skip(1));
        let mut last = 0;
        for (index, (&previous, &current)) in (1..MAX_CHARACTERS).zip(pairs) {
            if current == 0 {
                break;
            }
            let scale = self.scale;
            let mut x = self.offsets[index - 1].x;
            x += scale * (fonts.glyph_width(FONT, i32::from(previous), assets) / 2) as f32;
            x += scale * (fonts.glyph_width(FONT, i32::from(current), assets) / 2) as f32;
            x += scale * SPACING;
            let (dx, dy) = kerning(table, current, previous);
            x += scale * dx as f32;
            let mut y = dy as f32;
            y *= scale;
            self.offsets[index] = KernOffset { x, y };
            last = index;
        }
        last
    }

    /// Prints the first `count` characters of `string`, the last first, at
    /// (`x`, `y`) plus their offsets, in font 1, between the begin and the end
    /// of the text printer (`func_80800224_fxkern`; see the module doc for the
    /// count).
    ///
    /// # Panics
    ///
    /// If `count` is beyond the string or the offsets, and as
    /// [`TextStyle::draw_character`].
    #[doc(alias = "func_80800224_fxkern")]
    #[allow(clippy::too_many_arguments)]
    pub fn print(
        &self,
        style: &mut TextStyle,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        x: i32,
        y: i32,
        string: &[u8],
        count: usize,
    ) {
        style.set_font(FONT);
        style.begin(list, fonts, assets);
        let characters = self.offsets[..count].iter().zip(&string[..count]);
        for (offset, &ch) in characters.rev() {
            style.draw_character(
                list,
                fonts,
                assets,
                rng,
                truncate_to_i32(offset.x + x as f32),
                truncate_to_i32(offset.y + y as f32),
                ch,
            );
        }
        style.end(list);
    }

    /// Lays `string` out and prints it at (`x`, `y`) (`fxkern_entrypoint_0`).
    ///
    /// # Panics
    ///
    /// As [`KernedText::lay_out`] and [`KernedText::print`].
    #[doc(alias = "fxkern_entrypoint_0")]
    #[allow(clippy::too_many_arguments)]
    pub fn print_at(
        &mut self,
        style: &mut TextStyle,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        table: &[KerningPair],
        x: i32,
        y: i32,
        string: &[u8],
    ) {
        let last = self.lay_out(fonts, assets, table, string);
        self.print(style, list, fonts, assets, rng, x, y, string, last + 1);
    }

    /// Lays `string` out and prints it at height `y` with its last character's
    /// offset centred on the screen (`fxkern_entrypoint_1`): the x of the
    /// first character is `(304 - offset) / 2`, truncated.
    ///
    /// # Panics
    ///
    /// As [`KernedText::lay_out`] and [`KernedText::print`].
    #[doc(alias = "fxkern_entrypoint_1")]
    #[allow(clippy::too_many_arguments)]
    pub fn print_centered(
        &mut self,
        style: &mut TextStyle,
        list: &mut DisplayList,
        fonts: &mut FontTable,
        assets: &mut impl SpriteAssets,
        rng: &mut Rng,
        table: &[KerningPair],
        y: i32,
        string: &[u8],
    ) {
        let last = self.lay_out(fonts, assets, table, string);
        let x = truncate_to_i32((SCREEN - self.offsets[last].x) / 2.0_f32);
        self.print(style, list, fonts, assets, rng, x, y, string, last + 1);
    }

    /// Resets the text printer's style and sets the overlay's scale to 1
    /// (`fxkern_entrypoint_2`).
    #[doc(alias = "fxkern_entrypoint_2")]
    pub fn reset(&mut self, style: &mut TextStyle) {
        style.reset();
        self.scale = 1.0;
    }

    /// Sets the text printer's size and the overlay's scale to `scale`
    /// (`fxkern_entrypoint_3`).
    #[doc(alias = "fxkern_entrypoint_3")]
    pub fn set_scale(&mut self, style: &mut TextStyle, scale: f32) {
        style.set_scale(scale);
        self.scale = scale;
    }
}

impl Default for KernedText {
    fn default() -> KernedText {
        KernedText::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(previous: u8, current: u8, dx: i8, dy: i8) -> KerningPair {
        KerningPair {
            previous,
            current,
            dx,
            dy,
        }
    }

    #[test]
    fn the_first_matching_pair_decides_and_a_star_matches_any_previous() {
        let table = [
            pair(b'A', b'V', -3, 0),
            pair(b'*', b'V', 1, 2),
            pair(b'X', b'V', 9, 9),
            pair(0, 0, 0, 0),
            pair(b'Q', b'Z', 5, 5),
        ];
        assert_eq!(kerning(&table, b'V', b'A'), (-3, 0));
        assert_eq!(kerning(&table, b'V', b'B'), (1, 2));
        assert_eq!(kerning(&table, b'V', b'X'), (1, 2));
        assert_eq!(kerning(&table, b'W', b'A'), (0, 0));
        // The table ends at the entry whose first character is 0.
        assert_eq!(kerning(&table, b'Z', b'Q'), (0, 0));
    }
}
