//! Dialog assets: opening and closing the text asset of a dialog, the
//! language block it holds, and the marker of alternate text.
//!
//! Ported from `overlays/gl/dialog.c` (all six functions,
//! `gldialog_entrypoint_0` to `gldialog_entrypoint_5`; the overlay is a
//! library that the dialog box, the options menu, the zoom box and the world
//! loader call).
//!
//! # The format
//!
//! A dialog asset (and a string table, `bt_assets::text::strings`, which has
//! the same head) is a byte image that the game reads in place. It starts with
//! one byte the port does not read, followed by one little-endian halfword per
//! language: the offset, from the start of the asset, of that language's block.
//! The rest is the blocks. Everything else in the game is big-endian, and the
//! halfword is assembled from two single-byte reads (the low byte first), so
//! the port reads it the same way ([`language_block_offset`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `gldialog_entrypoint_0` | [`DialogState::language_index`] |
//! | `gldialog_entrypoint_1` | [`has_alternate_marker`] |
//! | `gldialog_entrypoint_2` | [`DialogState::reset`] |
//! | `gldialog_entrypoint_3` | [`on_world_free`] |
//! | `gldialog_entrypoint_4` | [`DialogState::open`] |
//! | `gldialog_entrypoint_5` | [`DialogState::close`] |
//!
//! # Global state
//!
//! The overlay owns two words, the pointer to the open asset and its id.
//! The decomp declares them as `D_801275E0.data` and `D_801275E0.asset_id`, a
//! struct with 0x20 bytes of padding at the symbol `D_801275E0`; the symbol
//! `D_80127600` that the reset writes is the same memory (`D_801275E0` plus
//! 0x20). The symbol is the animation flag of `bt_assets::anim`
//! ([`AnimationSettings`](crate::anim::AnimationSettings), one byte at
//! `D_801275E0`); the struct view only borrows its name, the two words live
//! 0x20 bytes behind it and nothing else uses them. They are
//! [`DialogState`], a value of its own, not a second copy of the animation
//! flag. The two words start as zero, so the asset is `None` and the id 0
//! until the first open; a reset sets the asset to none and the id to -1.
//!
//! # Equivalence decisions
//!
//! * **The language is a setting, not a function.** `gldialog_entrypoint_0`
//!   returns 0 in this build and nothing sets it. [`DialogState`] holds it as
//!   a field that starts at 0 ([`DialogState::language_index`]); the open and
//!   the string-table search take the index as a value. The other
//!   languages of the table format are reachable only by setting it.
//! * **A text pointer is an offset.** [`DialogState::open`] returns the
//!   asset and the offset of the block in it ([`TextBlock`]), where the
//!   original returns `asset + offset`.
//! * **The release is returned to the caller.** The original's `func_800D6CEC`
//!   frees the asset through the heap; the cache returns what it freed
//!   ([`Eviction`]), and [`DialogState::close`] passes that on.
//! * **A missing asset stops the port.** If the cache gives no asset (it is
//!   full), the original goes on to read the first bytes of address 0 and
//!   stops with a bad-address exception. [`DialogState::open`] panics with
//!   "undefined in the port". The cache is full only with 135 entries (or 130
//!   slots in use), which nothing in the game is known to reach.
//! * **The unused parameter.** `gldialog_entrypoint_5` takes a parameter and
//!   ignores it; the port has none.
//! * **`gldialog_entrypoint_1` reads two bytes.** The original reads
//!   `text[1]` only if `text[0]` matches; a slice shorter than two bytes has
//!   no marker in the port (the original reads beyond it).
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/text.md`.

use bt_core::time::FrameCounter;
use bt_rom::read::RomSource;

use crate::cache::{AnimatedTextures, AssetCache, AssetData, EncryptedAssetLoader, Eviction};

/// The two bytes that mark a text as alternate text: the dialog box then
/// counts and replaces another placeholder character (`0xAE` instead of
/// `0x7E`), and the text starts after the marker.
pub const ALTERNATE_TEXT_MARKER: [u8; 2] = [0xFD, 0x6A];

/// The bytes of the head of a dialog asset before the language offsets.
const HEAD_SIZE: usize = 1;

/// The offset of the block of `language` in a dialog asset or string table:
/// the little-endian halfword after the head byte and `language` earlier
/// halfwords.
///
/// # Panics
///
/// If the language is negative or the halfword is not inside the asset (the
/// original reads whatever lies there).
#[doc(alias = "gldialog_entrypoint_4")]
#[doc(alias = "gldbstring_entrypoint_1")]
pub fn language_block_offset(asset: &[u8], language: i32) -> usize {
    let at = usize::try_from(i64::from(language) * 2 + HEAD_SIZE as i64)
        .expect("undefined in the port: a negative language index");
    usize::from(asset[at]) + (usize::from(asset[at + 1]) << 8)
}

/// Whether a text starts with [`ALTERNATE_TEXT_MARKER`].
#[doc(alias = "gldialog_entrypoint_1")]
pub fn has_alternate_marker(text: &[u8]) -> bool {
    text.first() == Some(&ALTERNATE_TEXT_MARKER[0])
        && text.get(1) == Some(&ALTERNATE_TEXT_MARKER[1])
}

/// The empty hook the world loader calls when a world is freed
/// (`gldialog_entrypoint_3`; the original does nothing).
#[doc(alias = "gldialog_entrypoint_3")]
pub fn on_world_free() {}

/// A block of a dialog asset: the asset and the offset of the block in it.
#[derive(Clone, Debug)]
pub struct TextBlock {
    /// The cached asset the block is in.
    pub asset: AssetData,
    /// The offset of the block from the start of the asset.
    pub offset: usize,
}

/// The state of the dialog library: the language, the asset that is open and
/// its id.
#[derive(Clone, Debug, Default)]
pub struct DialogState {
    language: i32,
    asset: Option<AssetData>,
    asset_id: i32,
}

impl DialogState {
    /// The state at the start of the game: language 0, nothing open, id 0.
    pub fn new() -> DialogState {
        DialogState::default()
    }

    /// A state with another language index (the table format allows more
    /// than the build's one).
    pub fn with_language(language: i32) -> DialogState {
        DialogState {
            language,
            ..DialogState::default()
        }
    }

    /// The state with an asset open; for a test of the original's state words.
    pub fn from_parts(language: i32, asset: Option<AssetData>, asset_id: i32) -> DialogState {
        DialogState {
            language,
            asset,
            asset_id,
        }
    }

    /// The language index (`gldialog_entrypoint_0`): 0 in this build.
    #[doc(alias = "gldialog_entrypoint_0")]
    pub fn language_index(&self) -> i32 {
        self.language
    }

    /// The asset that is open.
    pub fn asset(&self) -> Option<&AssetData> {
        self.asset.as_ref()
    }

    /// The id of the asset that is open (-1 after a reset).
    pub fn asset_id(&self) -> i32 {
        self.asset_id
    }

    /// Forgets the open asset (`gldialog_entrypoint_2`, called when a world
    /// is loaded; also the end of [`DialogState::close`]).
    #[doc(alias = "gldialog_entrypoint_2")]
    pub fn reset(&mut self) {
        self.asset = None;
        self.asset_id = -1;
    }

    /// Opens dialog asset `asset_id` through the cache, holds and pins it,
    /// and gives the block of the current language
    /// (`gldialog_entrypoint_4`).
    ///
    /// # Panics
    ///
    /// If the cache gives no asset ("undefined in the port", see the module
    /// doc).
    #[doc(alias = "gldialog_entrypoint_4")]
    pub fn open<R: RomSource>(
        &mut self,
        cache: &mut AssetCache,
        rom: &R,
        frames: &FrameCounter,
        encrypted: &mut impl EncryptedAssetLoader,
        textures: &mut impl AnimatedTextures,
        asset_id: i32,
    ) -> TextBlock {
        self.asset = cache.get(rom, frames, encrypted, textures, asset_id);
        cache.aged.adjust_holds_of_last(true);
        cache.aged.adjust_pins_of_last(true);
        let asset = self
            .asset
            .clone()
            .expect("undefined in the port: the cache gave no dialog asset");
        let offset = language_block_offset(&asset.bytes(), self.language_index());
        self.asset_id = asset_id;
        TextBlock { asset, offset }
    }

    /// Lets go of the open asset: unpins and unholds it, takes it out of the
    /// cache unless something else holds it, and resets the state
    /// (`gldialog_entrypoint_5`). Gives what the cache did.
    #[doc(alias = "gldialog_entrypoint_5")]
    pub fn close(
        &mut self,
        cache: &mut AssetCache,
        frames: &FrameCounter,
        textures: &mut impl AnimatedTextures,
    ) -> Eviction {
        cache.aged.adjust_pins_of(self.asset_id, false);
        cache.aged.adjust_holds_of(self.asset_id, false);
        let eviction = cache.free_entry(self.asset_id, frames, textures);
        self.reset();
        eviction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny asset: the head byte, two language offsets, and the blocks.
    fn asset() -> Vec<u8> {
        vec![7, 5, 0, 0x12, 0x01, 9, 9, 9]
    }

    #[test]
    fn the_offset_is_little_endian_and_follows_the_head_byte() {
        assert_eq!(language_block_offset(&asset(), 0), 5);
        assert_eq!(language_block_offset(&asset(), 1), 0x0112);
    }

    #[test]
    #[should_panic(expected = "negative language")]
    fn a_negative_language_stops() {
        language_block_offset(&asset(), -1);
    }

    #[test]
    fn the_marker_is_two_bytes() {
        assert!(has_alternate_marker(&[0xFD, 0x6A, 1]));
        assert!(!has_alternate_marker(&[0xFD, 0x6B]));
        assert!(!has_alternate_marker(&[0xFC, 0x6A]));
        assert!(!has_alternate_marker(&[0xFD]));
        assert!(!has_alternate_marker(&[]));
    }

    #[test]
    fn reset_forgets_the_asset() {
        let mut state = DialogState::from_parts(0, Some(AssetData::from_vec(asset())), 77);
        assert_eq!(state.asset_id(), 77);
        state.reset();
        assert!(state.asset().is_none());
        assert_eq!(state.asset_id(), -1);
        assert_eq!(DialogState::new().asset_id(), 0);
        assert_eq!(DialogState::with_language(2).language_index(), 2);
        on_world_free();
    }
}
