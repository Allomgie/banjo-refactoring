//! String tables: acquiring a text asset, finding a string in it by number,
//! and releasing it.
//!
//! Ported from `overlays/gl/dbstring.c` (all three functions,
//! `gldbstring_entrypoint_0` to `gldbstring_entrypoint_2`). Every menu,
//! credits, quiz and intro overlay that shows text goes through them.
//!
//! # The format
//!
//! A string table is a cached asset with the head of a dialog asset
//! (`bt_assets::text::dialog`): one byte, then a little-endian halfword per
//! language with the offset of that language's block. The block starts with a
//! count byte, followed by that many entries of an id byte, a length byte and
//! that many bytes of text. The id byte of the string numbered `n` is
//! `n + 0x80`; strings are looked up by number, in order, and the first with
//! that id wins.
//!
//! | Original | Rust |
//! |---|---|
//! | `gldbstring_entrypoint_0` | [`acquire`] |
//! | `gldbstring_entrypoint_1` | [`find_string`] |
//! | `gldbstring_entrypoint_2` | [`release`] |
//!
//! # Equivalence decisions
//!
//! * **Offsets instead of pointers.** The original hands out `asset + 1`, a
//!   pointer to the byte after the head, and the search takes it back as
//!   `text`. The port keeps the asset ([`AssetData`]) and [`find_string`]
//!   reads the asset's bytes from the start, so the offsets in the table
//!   (counted from `text`, one byte into the asset) and the count byte in
//!   front of the entries (`entry[-1]`, which is the asset's own byte at the
//!   block offset) need no pointer arithmetic. It returns the string as an
//!   offset and a length ([`StringRef`]) from the start of the asset.
//! * **The language is a value the caller passes**, the index the dialog
//!   library holds (`DialogState::language_index`); the original calls
//!   `gldialog_entrypoint_0`, which is in another overlay and returns 0.
//! * **The release is returned to the caller**, as in the dialog library
//!   (`Eviction`).
//! * **The id parameter of the release.** `gldbstring_entrypoint_2` is
//!   declared with an `Actor *` and has no return statement; every caller
//!   passes the asset id (a number) and none uses a result. The port takes
//!   the id.
//! * **The first parameter of the acquire** is overwritten at once by the
//!   cache's answer; the port has no such parameter. If the cache gives no
//!   asset (it is full), the original still holds and pins "the last entry"
//!   and returns 1; the port returns `None`, after the same calls.
//! * **A string number compares as an `int`.** The id is a signed halfword and
//!   is added to 0x80 before the comparison with the byte, so only the
//!   numbers -128 to 127 can match; [`find_string`] compares the same way.
//! * **Reads past the end.** The count and the lengths come from the data; the
//!   original would read beyond a malformed table, and [`find_string`]
//!   panics. No asset of the game is malformed (checked by the ROM test of
//!   the crate).
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/text.md`.

use bt_core::time::FrameCounter;
use bt_rom::read::RomSource;

use super::dialog::language_block_offset;
use crate::cache::{AnimatedTextures, AssetCache, AssetData, EncryptedAssetLoader, Eviction};

/// The number added to a string number to get the id byte of its entry.
const ID_BIAS: i32 = 0x80;

/// The bytes of an entry before its text: the id and the length.
const ENTRY_HEAD: usize = 2;

/// A string found in a table: where its text starts in the asset and how many
/// bytes the entry gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StringRef {
    /// The offset of the first byte of the text from the start of the asset.
    pub offset: usize,
    /// The length byte of the entry.
    pub len: usize,
}

/// Loads string table `asset_id` through the cache, holds and pins it, and
/// gives the asset (`gldbstring_entrypoint_0`). The original returns the
/// address one byte into it; the offsets of [`find_string`] already count
/// that byte.
#[doc(alias = "gldbstring_entrypoint_0")]
pub fn acquire<R: RomSource>(
    cache: &mut AssetCache,
    rom: &R,
    frames: &FrameCounter,
    encrypted: &mut impl EncryptedAssetLoader,
    textures: &mut impl AnimatedTextures,
    asset_id: i32,
) -> Option<AssetData> {
    let asset = cache.get(rom, frames, encrypted, textures, asset_id);
    cache.aged.adjust_holds_of_last(true);
    cache.aged.adjust_pins_of_last(true);
    asset
}

/// Finds the string numbered `id` in the block of `language`
/// (`gldbstring_entrypoint_1`): the first entry whose id byte is `id + 0x80`.
///
/// # Panics
///
/// If the table is malformed (an offset, the count or a length leads out of
/// the asset) or the language is negative.
#[doc(alias = "gldbstring_entrypoint_1")]
pub fn find_string(asset: &[u8], id: i16, language: i32) -> Option<StringRef> {
    // `text` of the original is one byte into the asset: its entries begin
    // that far past the block offset, and the count sits in front of them.
    let block = language_block_offset(asset, language);
    let mut entry = block + 1;
    let count = asset[block];
    for _ in 0..count {
        let entry_id = asset[entry];
        let len = usize::from(asset[entry + 1]);
        entry += ENTRY_HEAD;
        if i32::from(id) + ID_BIAS == i32::from(entry_id) {
            return Some(StringRef { offset: entry, len });
        }
        entry += len;
    }
    None
}

/// Lets go of string table `asset_id`: unpins and unholds it and takes it out
/// of the cache unless something else holds it (`gldbstring_entrypoint_2`).
/// Gives what the cache did.
#[doc(alias = "gldbstring_entrypoint_2")]
pub fn release(
    cache: &mut AssetCache,
    frames: &FrameCounter,
    textures: &mut impl AnimatedTextures,
    asset_id: i32,
) -> Eviction {
    cache.aged.adjust_pins_of(asset_id, false);
    cache.aged.adjust_holds_of(asset_id, false);
    cache.free_entry(asset_id, frames, textures)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table with two languages: the head byte, two offsets, then each
    /// language's count byte and entries.
    fn table() -> Vec<u8> {
        let mut bytes = vec![1, 0, 0, 0, 0];
        let first = bytes.len();
        bytes.extend([2, 0x80, 3, 10, 11, 12, 0x83, 0]);
        let second = bytes.len();
        bytes.extend([1, 0x81, 1, 99]);
        bytes[1..3].copy_from_slice(&(first as u16).to_le_bytes());
        bytes[3..5].copy_from_slice(&(second as u16).to_le_bytes());
        bytes
    }

    #[test]
    fn finds_the_first_entry_with_the_id() {
        let t = table();
        let found = find_string(&t, 0, 0).unwrap();
        assert_eq!(found, StringRef { offset: 8, len: 3 });
        assert_eq!(&t[found.offset..found.offset + found.len], &[10, 11, 12]);
    }

    #[test]
    fn walks_over_the_text_of_earlier_entries() {
        let found = find_string(&table(), 3, 0).unwrap();
        assert_eq!(found, StringRef { offset: 13, len: 0 });
    }

    #[test]
    fn a_missing_number_gives_none() {
        assert_eq!(find_string(&table(), 1, 0), None);
        // The count limits the search: number 1 is only in the second block.
        assert_eq!(find_string(&table(), 1, 1).unwrap().len, 1);
        assert_eq!(find_string(&table(), 200, 0), None);
        assert_eq!(find_string(&table(), -129, 0), None);
    }
}
