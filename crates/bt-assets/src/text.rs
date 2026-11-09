//! Dialog and other text: the dialog library, the string tables, and the
//! helper that steps over a text's alternate-text marker.
//!
//! Ported from `core2/1EC0300.c` (the one function of it that belongs here,
//! `func_800E71B8`; the rest of that TU is `bt_core::util` and the standard
//! library), `overlays/gl/dialog.c` ([`dialog`]) and `overlays/gl/dbstring.c`
//! ([`strings`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E71B8` | [`skip_alternate_marker`] |
//!
//! # What `func_800E71B8` does
//!
//! The decomp says it "adds 2 to an index when `_gldialog_entrypoint_1()` is
//! true". The argument is not an index: it is the address of a text, and
//! `gldialog_entrypoint_1` (called without an argument, so that it reads the
//! text from the register `func_800E71B8` got it in) tests whether the text
//! starts with the two bytes that mark alternate text
//! ([`dialog::ALTERNATE_TEXT_MARKER`]). The function gives the address where
//! the text proper starts: the same address, or two bytes on. Its two callers
//! (the intro text and the new-game board) pass the result on as the text
//! argument of a call into the `fx/kern` overlay, which draws it.
//! [`skip_alternate_marker`] gives the number of bytes to skip.
//!
//! # Equivalence decisions
//!
//! * **An address becomes an offset.** The original takes and gives an address
//!   (the argument as an `s32`); the port takes the text as a slice and gives
//!   the offset the text proper starts at (0 or 2).
//! * **The empty `if`.** The matching C has `if ((value && value) && value) {}`
//!   in the branch; it has no effect.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/text.md`.

pub mod dialog;
pub mod strings;

/// The offset at which the text proper starts: 2 if the text begins with the
/// alternate-text marker, else 0 (`func_800E71B8`).
#[doc(alias = "func_800E71B8")]
pub fn skip_alternate_marker(text: &[u8]) -> usize {
    if dialog::has_alternate_marker(text) {
        dialog::ALTERNATE_TEXT_MARKER.len()
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_the_marker_only() {
        assert_eq!(skip_alternate_marker(&[0xFD, 0x6A, b'a']), 2);
        assert_eq!(skip_alternate_marker(&[b'a', 0x6A]), 0);
        assert_eq!(skip_alternate_marker(&[]), 0);
    }
}
