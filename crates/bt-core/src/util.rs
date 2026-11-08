//! Text helpers: number formatting into byte strings, the original's small
//! `sprintf`, and the helpers for strings with a delimiter.
//!
//! Ported from two TUs:
//!
//! - `core2/1EC0300.c`, Rare's string library (the mapping calls the unit
//!   `strings`): the 17 functions the mapping gives to this module. They
//!   append integers, floats, hex bytes and words and binary words to a
//!   string, format with `%b %c %d %f %p %s %x`, and compare, skip and copy
//!   delimited tokens.
//! - `core2/1EB45C0.c`: only [`append_clock_time`] (`func_800DB8BC`), which
//!   writes a number of seconds as `h:mm:ss`. The rest of that TU, the
//!   per-level play times, goes to `bt_game::subsystems::progress`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DB8BC` | [`append_clock_time`] |
//! | `func_800E6A90` | [`append_hex_bytes`] |
//! | `func_800E6AFC` | [`append_hex_byte`] |
//! | `func_800E6B7C` | [`sign_of`] |
//! | `func_800E6BAC` | [`append_float_two_decimals`] |
//! | `func_800E6CA8` | [`append_float`] |
//! | `func_800E6DB4` | [`append_int`] |
//! | `func_800E6DD8` | [`append_int_styled`] |
//! | `func_800E6F7C` | [`append_hex_word`] |
//! | `func_800E6FEC` | [`append_dotted_hex_word_upper`] |
//! | `func_800E705C` | [`append_hex_byte_upper`] |
//! | `func_800E71EC` | [`delimited_strings_equal`] |
//! | `func_800E7254` | [`skip_past_delimiter`] |
//! | `func_800E729C` | [`token_before_delimiter`] |
//! | `func_800E7368` | [`append_binary`] |
//! | `func_800E73DC` | [`format_replace`] |
//! | `func_800E7428`, `func_800E7480` | [`format_append`] |
//!
//! # Not ported here
//!
//! - `func_800E71B8` (add 2 to a dialog index when the dialog entry point
//!   says so) goes to `bt_assets::text` in the mapping.
//! - **Replaced by the standard library** (mapping target
//!   `none::replaced_by_std`, porting guide §6.6): `func_800E6A10` (string
//!   concatenation), `func_800E6A58` (append one character), `func_800E70DC`
//!   (string comparison), `func_800E715C` (copy), `func_800E7188` (length),
//!   `func_800E72E0` and `func_800E7324` (upper and lower case in place) and
//!   `func_800E73D4` (clear). A Rust string buffer is a `Vec<u8>`, so these
//!   become `Vec::extend_from_slice`, `Vec::push`, slice comparison,
//!   `len`, `make_ascii_uppercase`, `make_ascii_lowercase` and
//!   `Vec::clear`. The ported functions
//!   call them in that form, and the oracle compares every function that
//!   calls one of them against the original's, which runs the real
//!   `func_800E6A10` and `func_800E6A58` (see the equivalence decisions).
//!
//! # Strings are bytes
//!
//! The game's text is not ASCII everywhere: the font has glyph indices in
//! the digit range (`func_800E6DD8`, see [`append_int_styled`]), and a byte
//! above 0x7F is an ordinary byte for these functions (the original's `char`
//! is unsigned). All functions work on bytes; nothing here is UTF-8.
//!
//! The original writes into caller buffers of bytes and ends the string
//! with a zero byte, and every appender starts by walking to the first zero.
//! The port keeps the *string* and leaves the terminator to whoever needs
//! one: a destination is a `&mut Vec<u8>` that holds the string so far, and
//! the functions append to it. The vector never holds a zero byte (the
//! original could not tell such a byte from the end), which is why an
//! appended character of zero is dropped (see the equivalence decisions). Inputs are
//! `&[u8]`: where the original reads a string, the string ends at the first
//! zero byte, or at the end of the slice if there is none.
//!
//! The oracle test builds a `Vec` from the bytes before the first zero of the
//! original's buffer, calls the port, and writes the result back after
//! those bytes, followed by the zero. It then compares the whole buffer with
//! what the original left, so the original's own writes are checked
//! byte for byte: nothing is written before the first zero of the buffer or
//! after the terminator it writes, and the terminator is there. The one
//! exception is a character of zero (see the equivalence decisions), which the
//! oracle test compares by the string.
//!
//! # The `%f` family
//!
//! [`append_float_two_decimals`] and [`append_float`] do not round: they cut
//! the value into its integer part (a conversion that truncates, with the
//! console's stop outside the `i32` range, R-4.5b) and digits taken from the
//! fraction, with the arithmetic of the C in the C's order (R-4.5a). The
//! output is therefore not what Rust's float formatter gives: 1.01 prints as
//! `1.00`, because `(1.01 - 1.0) * 100.0` in `f32` is 0.99999..., which
//! truncates to 0. The oracle compares the arithmetic over the range of the
//! callers.
//!
//! # Equivalence decisions
//!
//! - **Strings are `Vec<u8>` buffers** (see above). The oracle checks the
//!   original's writes against this model on every case.
//! - **The standard-library replacements.** `func_800E6A10(dst, literal)`
//!   is `extend_from_slice`; `func_800E6A58(dst, c)` is `push`, except for
//!   `c == 0`. There the original writes the zero as a character and then
//!   its terminator behind it, so the string does not change but the byte
//!   behind the old terminator becomes zero; the port drops the byte. Only
//!   `%c` with an argument whose low byte is zero reaches it (and a format
//!   that ends in `%`, below). No reader of the string sees the difference:
//!   it is in the bytes behind the end, which the oracle test compares
//!   apart from the specification (the string up to the first zero, and the
//!   bytes before it).
//! - **`func_800E6B7C`** returns -1 for a negative value and 1 otherwise;
//!   its callers also have a `case 0` that would append an uninitialised
//!   pointer. The function cannot return 0, so that case is dead and is left
//!   out. The two float formatters of the port compare the result with -1
//!   instead of switching.
//! - **`func_800E6DD8` and the smallest `i32`.** The original negates a
//!   negative value and then divides `divisor` by ten while the value is
//!   below it. The negation of `i32::MIN` stays negative, so the loop never
//!   ends (the divisor reaches 0 and stays there). The port panics instead
//!   (G, latent: the callers print counters).
//! - **`func_800E6CA8` and a negative count of decimals.** The C loop
//!   `while (decimals--)` runs 2^32 times for a negative `decimals` and
//!   writes that many digits. The parameter is a `u32`; the oracle's range
//!   is 0 to 12 (G, latent, no caller).
//! - **Float to integer.** The conversions of `value` use
//!   [`truncate_to_i32`] (R-4.5b), which panics where the console stops the
//!   game. A '-' that was appended before such a stop stays in the buffer,
//!   as in the original (the oracle writes the buffer back after a panic).
//! - **The three `sprintf` functions.** `func_800E7480` is the engine with a
//!   `va_list`; `func_800E7428` finds the end of its destination and calls
//!   it; every appender it calls walks to the end anyway, so the two compute
//!   the same, and the port has one function for both ([`format_append`]).
//!   `func_800E73DC` clears the destination first ([`format_replace`]). The
//!   `va_list` is a pointer into the arguments in memory (the registers
//!   a2 and a3 saved by the callee, then the stack), read with an alignment
//!   rule per argument size (`va_arg`): that becomes a slice of
//!   [`FormatArg`]s. The oracle builds the memory image from the same
//!   arguments, including the 8-byte alignment of the double in front of
//!   which one word may be skipped, and compares the string. Only calls whose
//!   arguments fit the directives are modelled; a call that does not
//!   (an integer where `%s` expects a pointer) reads whatever the stack
//!   holds, and the port panics on it.
//! - **A format that ends in `%`** makes the original append nothing for
//!   the directive and go on scanning *behind* the terminator, in whatever the
//!   memory holds (G, latent: the three `sprintf` functions have no caller).
//!   The port stops at the end of the format.
//! - **The comparison and the token functions read behind the terminator**
//!   when the first characters of two strings are both zero
//!   ([`delimited_strings_equal`]) or when the delimiter is zero
//!   ([`skip_past_delimiter`]). They take the bytes as memory and index them,
//!   so the port reads what the slice holds behind the zero and panics at
//!   the end of the slice, where the original reads further memory (G,
//!   latent: no caller).
//! - **Missing returns.** `func_800E7368` and `func_800E73DC` are declared
//!   `int` and return no value (K&R); nothing uses it (the only caller of the
//!   first ignores it), the port returns nothing. `func_800E6A90` and the
//!   other `void` functions return nothing.
//!
//! # Callers
//!
//! Searched in the decomp at `dd255b2`, also as `jal` targets in the build:
//! `func_800E6DB4` has 16 calls (the clock, the info bars of `sc/custom.c`
//! and `sc/custom_big.c`, others), `func_800E6DD8` is called by the dialog
//! executor (`gc/dialog/exec.c`) with prefix 0 and the glyph flag from the
//! dialog entry, `func_800DB8BC` by `sc/custom.c` and `ch/gameselect.c`.
//! `func_800E6AFC` is called only by `func_800E6A90`, `func_800E6B7C` only by
//! the two float formatters, `func_800E6BAC`, `func_800E6F7C` and
//! `func_800E7368` only by `func_800E7480`. Without any caller: `func_800E6A90`,
//! `func_800E6CA8`, `func_800E6FEC`, `func_800E705C`, `func_800E71EC`,
//! `func_800E7254`, `func_800E729C`, `func_800E73DC`, `func_800E7428` (and
//! `func_800E7480` is called only by those two). They are ported and
//! compared like the others.

use crate::math::float::truncate_to_i32;

/// The result of `func_800E6A58`: appends `c` to the string, except that a
/// zero byte is not a character.
fn push_char(out: &mut Vec<u8>, c: u8) {
    if c != 0 {
        out.push(c);
    }
}

/// Hex digits of `value`, `digits` of them from the top nibble down, after
/// `0` and `marker` (`x` or `.`).
fn append_hex(out: &mut Vec<u8>, value: u32, digits: u32, marker: u8, uppercase: bool) {
    out.push(b'0');
    out.push(marker);
    let letters = if uppercase { b'A' } else { b'a' };
    for i in (0..digits).rev() {
        let digit = ((value >> (i * 4)) & 0xF) as u8;
        out.push(if digit < 10 {
            b'0' + digit
        } else {
            letters - 10 + digit
        });
    }
}

/// Appends a number of seconds as `h:mm:ss`: the hours without padding, the
/// minutes and seconds with a leading zero below ten.
///
/// The three parts are formatted with [`append_int`] and cut with the
/// integer division and remainder of the C. A negative time gives negative
/// parts (the sign comes from [`append_int`]), after the padding zero of the
/// part: -1 is `0:00:0-1`. The callers pass play times (never negative).
#[doc(alias = "func_800DB8BC")]
pub fn append_clock_time(out: &mut Vec<u8>, seconds: i32) {
    let hours = seconds / 3600;
    let minutes = (seconds / 60) % 60;
    let seconds = seconds % 60;

    append_int(out, hours);
    out.push(b':');

    if minutes < 10 {
        out.push(b'0');
    }
    append_int(out, minutes);
    out.push(b':');

    if seconds < 10 {
        out.push(b'0');
    }
    append_int(out, seconds);
}

/// Appends each byte of `bytes` (up to the first zero) as `0xNN` in lowercase
/// hex ([`append_hex_byte`]), each followed by a space.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E6A90")]
pub fn append_hex_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    for &byte in bytes.iter().take_while(|&&b| b != 0) {
        append_hex_byte(out, byte);
        out.push(b' ');
    }
}

/// Appends a byte as `0xNN`, lowercase hex with two digits.
///
/// Only [`append_hex_bytes`] calls it in the game.
#[doc(alias = "func_800E6AFC")]
pub fn append_hex_byte(out: &mut Vec<u8>, value: u8) {
    append_hex(out, u32::from(value), 2, b'x', false);
}

/// The sign of a float for the formatters: -1 for a value below zero, 1
/// otherwise (zero, negative zero and positive values).
///
/// The original's callers switch on the result and have a `case 0` for it;
/// the function never returns 0 (see the module documentation). A NaN stops
/// the console in the comparison and gives 1 here; the callers' ranges do
/// not reach it (B-7).
#[doc(alias = "func_800E6B7C")]
pub fn sign_of(value: f32) -> i32 {
    if value < 0.0 { -1 } else { 1 }
}

/// Appends a float as its integer part, a point and two decimals: the sign
/// when the value is below zero, the integer part, `.`, a zero when the
/// fraction times 100 truncates to less than 10, and that truncated number.
///
/// The decimals are truncated, not rounded (see the module documentation).
/// The conversions use [`truncate_to_i32`]: a value of 2^31 or more in
/// magnitude panics where the console stops, after a `-` was appended.
///
/// Only `func_800E7480` (the `%f` directive of [`format_append`]) calls it in
/// the game.
#[doc(alias = "func_800E6BAC")]
pub fn append_float_two_decimals(out: &mut Vec<u8>, value: f32) {
    let mut value = value;
    if sign_of(value) == -1 {
        out.push(b'-');
        value = -value;
    }
    let int_part = truncate_to_i32(value);
    append_int(out, int_part);
    out.push(b'.');
    if truncate_to_i32((value - int_part as f32) * 100.0) < 10 {
        out.push(b'0');
    }
    append_int(out, truncate_to_i32((value - int_part as f32) * 100.0));
}

/// Appends a float with `decimals` digits after the point (none, and no
/// point, for 0): the sign when below zero, the integer part, and then per
/// decimal the fraction times ten, truncated to a digit.
///
/// Each step removes the integer part of the running value in `f32` and
/// multiplies by ten, so the digits can differ from the exact decimal
/// expansion (see the module documentation). The conversions panic where the
/// console stops, as in [`append_float_two_decimals`]. `decimals` is
/// unsigned: the original's `s32` loops 2^32 times for a negative value.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E6CA8")]
pub fn append_float(out: &mut Vec<u8>, value: f32, decimals: u32) {
    let mut value = value;
    if sign_of(value) == -1 {
        out.push(b'-');
        value = -value;
    }
    append_int(out, truncate_to_i32(value));
    if decimals != 0 {
        out.push(b'.');
        for _ in 0..decimals {
            value -= truncate_to_i32(value) as f32;
            value *= 10.0;
            append_int(out, truncate_to_i32(value));
        }
    }
}

/// Appends an integer in decimal: `-` for a negative value, then the digits
/// without leading zeros (a single `0` for zero).
///
/// `func_800E6DB4` is `func_800E6DD8` without prefix and glyphs; see
/// [`append_int_styled`] for the one value that does not terminate.
#[doc(alias = "func_800E6DB4")]
pub fn append_int(out: &mut Vec<u8>, value: i32) {
    append_int_styled(out, value, 0, false);
}

/// Appends an integer in decimal, with an optional prefix character and
/// optionally with glyph digits.
///
/// A negative value starts with `-`; otherwise a `prefix` other than zero is
/// appended first (a negative number gets no prefix). The digits are
/// `'0' + d`, or `0x10 + d` with `glyph_digits`: the game font keeps its digit
/// glyphs at those indices, and the dialog executor asks for them when the
/// dialog entry uses the alternative text set.
///
/// # Panics
///
/// For `i32::MIN`, where the original never returns (the module
/// documentation has the details).
#[doc(alias = "func_800E6DD8")]
pub fn append_int_styled(out: &mut Vec<u8>, value: i32, prefix: u8, glyph_digits: bool) {
    let mut value = value;
    if value < 0 {
        out.push(b'-');
        value = value.wrapping_neg();
    } else {
        push_char(out, prefix);
    }
    assert!(
        value >= 0,
        "the original never returns for the smallest i32: its negation stays negative"
    );
    let mut divisor = 1_000_000_000;
    while value < divisor {
        divisor /= 10;
    }
    if divisor == 0 {
        out.push(b'0');
    } else {
        let base = if glyph_digits { 0x10 } else { b'0' };
        while divisor > 0 {
            out.push(base + (value / divisor) as u8);
            value %= divisor;
            divisor /= 10;
        }
    }
}

/// Appends a word as `0x` and eight lowercase hex digits.
///
/// Only `func_800E7480` (the `%p` and `%x` directives of [`format_append`])
/// calls it in the game.
#[doc(alias = "func_800E6F7C")]
pub fn append_hex_word(out: &mut Vec<u8>, value: u32) {
    append_hex(out, value, 8, b'x', false);
}

/// Appends a word as `0.` and eight uppercase hex digits: the form of
/// [`append_hex_word`] with a point instead of the `x`.
///
/// No caller in the game (decomp `dd255b2`). The prefix looks like a slip
/// for `0x`; the port keeps it (the output reaches the screen only through a
/// caller that does not exist).
#[doc(alias = "func_800E6FEC")]
pub fn append_dotted_hex_word_upper(out: &mut Vec<u8>, value: u32) {
    append_hex(out, value, 8, b'.', true);
}

/// Appends a byte as `0xNN`, uppercase hex with two digits.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E705C")]
pub fn append_hex_byte_upper(out: &mut Vec<u8>, value: u8) {
    append_hex(out, u32::from(value), 2, b'x', true);
}

/// Whether two delimited strings agree: `true` when they are equal up to a
/// position where both end, a zero byte or the `delimiter`.
///
/// The original reads the delimiter from the first byte of a string; that
/// byte is the parameter. The comparison starts on the first bytes without
/// asking whether they end the string, so two empty strings are compared on
/// the bytes *behind* their terminators (the module documentation has the
/// consequence). The slices stand for the memory: a string needs a zero (or
/// the delimiter) inside the slice, and the function panics where it would
/// read past the end.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E71EC")]
pub fn delimited_strings_equal(delimiter: u8, a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    while a[i] == b[i] {
        i += 1;
        if (a[i] == 0 || a[i] == delimiter) && (b[i] == 0 || b[i] == delimiter) {
            return true;
        }
    }
    false
}

/// The rest of `text` behind the first `delimiter`: the bytes after it, or
/// the empty rest at the terminator when there is no delimiter.
///
/// The scan stops at a zero byte or at the delimiter. It steps over the stop
/// byte when that byte *equals the delimiter*, so with a delimiter of zero it
/// steps over the terminator and returns the bytes behind it. The slice must
/// hold the zero or the delimiter (it panics otherwise, where the original
/// reads further).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E7254")]
pub fn skip_past_delimiter(delimiter: u8, text: &[u8]) -> &[u8] {
    let mut i = 0;
    while text[i] != 0 && text[i] != delimiter {
        i += 1;
    }
    if text[i] == delimiter {
        i += 1;
    }
    &text[i..]
}

/// The bytes of `source` before the first zero or `delimiter`: the token the
/// original copies into its destination (and terminates there).
///
/// The slice must hold the zero or the delimiter (it panics otherwise).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E729C")]
pub fn token_before_delimiter(delimiter: u8, source: &[u8]) -> &[u8] {
    let mut end = 0;
    while source[end] != 0 && source[end] != delimiter {
        end += 1;
    }
    &source[..end]
}

/// Appends a word as 32 binary digits, the top bit first.
///
/// Only `func_800E7480` (the `%b` directive of [`format_append`]) calls it
/// in the game.
#[doc(alias = "func_800E7368")]
pub fn append_binary(out: &mut Vec<u8>, value: u32) {
    for bit in (0..32).rev() {
        out.push(if (value >> bit) & 1 != 0 { b'1' } else { b'0' });
    }
}

/// One argument of [`format_append`] and [`format_replace`]: what the
/// original reads from its argument list for a directive.
///
/// The original's list is a pointer into the saved argument registers and
/// the stack; this is the typed form of the words it reads there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FormatArg<'a> {
    /// A 32-bit word: `%d` prints it as signed; `%b`, `%p` and `%x` use its
    /// bits.
    Int(i32),
    /// A character for `%c` (the low byte of the argument word). A zero is
    /// not appended.
    Char(u8),
    /// A double for `%f`, narrowed to `f32` before it is formatted by
    /// [`append_float_two_decimals`].
    Double(f64), // lint: allow(f64) the original's %f reads a double from the argument list
    /// A string for `%s`, up to its first zero byte.
    Text(&'a [u8]),
}

/// Appends the text `fmt` describes to `out`: literal bytes, and the
/// directives `%b` (binary word), `%c` (character), `%d` (signed decimal),
/// `%f` (float, two decimals), `%p` and `%x` (hex word) and `%s` (string).
///
/// Control bytes below 0x20 in the format are skipped; any other byte after
/// a `%` is appended itself (so `%%` gives `%`). The format ends at its first
/// zero byte, or at the end of the slice. Each directive consumes the next
/// of `args`, in order.
///
/// # Panics
///
/// If an argument is missing or is not the kind the directive reads
/// (the original takes whatever the stack holds).
///
/// `func_800E7428` (which first walks to the end of its destination) and
/// `func_800E7480` (which takes a `va_list`) are the same function. No
/// caller of either in the game (decomp `dd255b2`); `func_800E7480` is
/// called only by `func_800E7428` and `func_800E73DC`.
#[doc(alias = "func_800E7428")]
#[doc(alias = "func_800E7480")]
pub fn format_append(out: &mut Vec<u8>, fmt: &[u8], args: &[FormatArg<'_>]) {
    let mut args = args.iter();
    let mut i = 0;
    while i < fmt.len() && fmt[i] != 0 {
        if fmt[i] != b'%' {
            if fmt[i] >= 0x20 {
                push_char(out, fmt[i]);
            }
        } else {
            i += 1;
            let Some(&directive) = fmt.get(i) else {
                // A format that ends in '%': the original goes on behind it.
                break;
            };
            if directive == 0 {
                break;
            }
            match directive {
                b'b' => append_binary(out, next_int(&mut args, directive) as u32),
                b'c' => match args.next() {
                    Some(&FormatArg::Char(c)) => push_char(out, c),
                    other => bad_argument(directive, other),
                },
                b'd' => append_int(out, next_int(&mut args, directive)),
                b'f' => match args.next() {
                    Some(&FormatArg::Double(value)) => {
                        append_float_two_decimals(out, value as f32);
                    }
                    other => bad_argument(directive, other),
                },
                b'p' | b'x' => append_hex_word(out, next_int(&mut args, directive) as u32),
                b's' => match args.next() {
                    Some(&FormatArg::Text(text)) => {
                        out.extend(text.iter().take_while(|&&b| b != 0));
                    }
                    other => bad_argument(directive, other),
                },
                other => push_char(out, other),
            }
        }
        i += 1;
    }
}

fn next_int(args: &mut std::slice::Iter<'_, FormatArg<'_>>, directive: u8) -> i32 {
    match args.next() {
        Some(&FormatArg::Int(value)) => value,
        other => bad_argument(directive, other),
    }
}

fn bad_argument(directive: u8, found: Option<&FormatArg<'_>>) -> ! {
    panic!(
        "format directive %{} has no argument of its kind: {found:?}",
        char::from(directive)
    );
}

/// Clears `out`, then formats like [`format_append`]: the original's
/// `sprintf` whose arguments start in its third parameter register.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E73DC")]
pub fn format_replace(out: &mut Vec<u8>, fmt: &[u8], args: &[FormatArg<'_>]) {
    out.clear();
    format_append(out, fmt, args);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(f: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut out = Vec::new();
        f(&mut out);
        out
    }

    #[test]
    fn the_clock_pads_minutes_and_seconds() {
        assert_eq!(built(|o| append_clock_time(o, 0)), b"0:00:00");
        assert_eq!(built(|o| append_clock_time(o, 59)), b"0:00:59");
        assert_eq!(built(|o| append_clock_time(o, 3661)), b"1:01:01");
        assert_eq!(
            built(|o| append_clock_time(o, 36000 + 600 + 9)),
            b"10:10:09"
        );
        assert_eq!(built(|o| append_clock_time(o, -1)), b"0:00:0-1");
    }

    #[test]
    fn integers_print_in_decimal_with_the_options() {
        assert_eq!(built(|o| append_int(o, 0)), b"0");
        assert_eq!(built(|o| append_int(o, -5)), b"-5");
        assert_eq!(built(|o| append_int(o, i32::MAX)), b"2147483647");
        assert_eq!(built(|o| append_int(o, i32::MIN + 1)), b"-2147483647");
        assert_eq!(built(|o| append_int_styled(o, 12, b'+', false)), b"+12");
        assert_eq!(built(|o| append_int_styled(o, -12, b'+', false)), b"-12");
        assert_eq!(
            built(|o| append_int_styled(o, 907, 0, true)),
            [0x19, 0x10, 0x17]
        );
    }

    #[test]
    #[should_panic(expected = "never returns")]
    fn the_smallest_integer_is_a_hang_in_the_original() {
        append_int(&mut Vec::new(), i32::MIN);
    }

    #[test]
    fn hex_forms() {
        assert_eq!(built(|o| append_hex_byte(o, 0xAB)), b"0xab");
        assert_eq!(built(|o| append_hex_byte_upper(o, 0x0F)), b"0x0F");
        assert_eq!(built(|o| append_hex_word(o, 0xDEAD_BEEF)), b"0xdeadbeef");
        assert_eq!(
            built(|o| append_dotted_hex_word_upper(o, 0xDEAD_BEEF)),
            b"0.DEADBEEF"
        );
        assert_eq!(
            built(|o| append_hex_bytes(o, &[1, 0xFF, 0, 7])),
            b"0x01 0xff "
        );
        assert_eq!(
            built(|o| append_binary(o, 0x8000_0005)),
            b"10000000000000000000000000000101"
        );
    }

    #[test]
    fn floats_are_cut_not_rounded() {
        assert_eq!(built(|o| append_float_two_decimals(o, 1.5)), b"1.50");
        assert_eq!(built(|o| append_float_two_decimals(o, -0.25)), b"-0.25");
        assert_eq!(built(|o| append_float_two_decimals(o, 3.0)), b"3.00");
        assert_eq!(built(|o| append_float_two_decimals(o, -0.0)), b"0.00");
        // (1.01 - 1.0) * 100.0 is 0.99999905 in f32: cut to 0, not rounded to 1.
        assert_eq!(built(|o| append_float_two_decimals(o, 1.01)), b"1.00");
        assert_eq!(built(|o| append_float(o, 2.5, 0)), b"2");
        assert_eq!(built(|o| append_float(o, -2.5, 3)), b"-2.500");
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_float_outside_the_integer_range_stops_the_conversion() {
        append_float_two_decimals(&mut Vec::new(), 3.0e9);
    }

    #[test]
    fn a_minus_sign_stays_when_the_conversion_stops() {
        let mut out = Vec::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            append_float(&mut out, -3.0e9, 2);
        }));
        assert!(result.is_err());
        assert_eq!(out, b"-");
    }

    #[test]
    fn delimiter_helpers() {
        assert!(delimited_strings_equal(b';', b"abc;x\0", b"abc;y\0"));
        assert!(delimited_strings_equal(b';', b"ab\0", b"ab;q\0"));
        assert!(!delimited_strings_equal(b';', b"ab\0", b"ac\0"));
        assert_eq!(skip_past_delimiter(b';', b"ab;cd\0"), b"cd\0");
        assert_eq!(skip_past_delimiter(b';', b"abcd\0"), b"\0");
        assert_eq!(skip_past_delimiter(0, b"ab\0xy\0"), b"xy\0");
        assert_eq!(token_before_delimiter(b';', b"ab;cd\0"), b"ab");
        assert_eq!(token_before_delimiter(b';', b"abcd\0"), b"abcd");
    }

    #[test]
    fn the_formatter_reads_its_directives_in_order() {
        let args = [
            FormatArg::Int(-42),
            FormatArg::Char(b'z'),
            FormatArg::Double(1.5),
            FormatArg::Text(b"txt\0ignored"),
            FormatArg::Int(0x1234),
            FormatArg::Int(5),
        ];
        let out = built(|o| format_append(o, b"a%d%c|%f|%s|%x|%b%%\x01!%q", &args));
        assert_eq!(
            out,
            b"a-42z|1.50|txt|0x00001234|00000000000000000000000000000101%!q"
        );
        let mut out = b"old".to_vec();
        format_replace(&mut out, b"%d", &[FormatArg::Int(7)]);
        assert_eq!(out, b"7");
        let mut out = b"old".to_vec();
        format_append(&mut out, b"x%c%", &[FormatArg::Char(0)]);
        assert_eq!(out, b"oldx");
    }

    #[test]
    fn a_format_that_ends_in_a_percent_sign_stops_there() {
        // The original goes on behind the terminator here (module documentation);
        // the port stops, and does not read the bytes behind the end.
        let mut out = Vec::new();
        format_append(&mut out, b"x%\0yy", &[]);
        assert_eq!(out, b"x");
        let mut out = Vec::new();
        format_append(&mut out, b"x%", &[]);
        assert_eq!(out, b"x");
    }

    #[test]
    #[should_panic(expected = "no argument of its kind")]
    fn a_directive_without_an_argument_panics() {
        format_append(&mut Vec::new(), b"%d", &[]);
    }
}
