//! Recorded input for the attract demos: the stream of controller records
//! that replaces the pad while a demo plays.
//!
//! Ports the overlay `overlays/gl/record.c` (`glrecord`), all five
//! functions, as the methods of [`DemoPlayback`]. Nothing in the retail game
//! records a demo; the overlay only plays one back.
//!
//! # What the original does
//!
//! The overlay keeps one global, `D_8012D5B0`, which is the playback state:
//! a pointer to the records, the handle of the asset they came from, the
//! index of the next record, the number of records and a fallback record.
//! The session starts a demo with `_glrecord_entrypoint_3(map, demo_index)`
//! and ends it with `_glrecord_entrypoint_4`. The per-frame update of the
//! controller (`func_8001608C`, not ported yet) calls `_glrecord_entrypoint_0`
//! once per frame instead of reading the pad: the record becomes pad 0's
//! buttons and stick, and the fifth byte becomes the frame's length in retrace
//! counts. When the records run out the call reports it and the session ends
//! the demo.
//!
//! | Original | Rust |
//! |---|---|
//! | `glrecord_entrypoint_0` | [`DemoPlayback::next_input`] |
//! | `glrecord_entrypoint_1` | [`DemoPlayback::load_records`] |
//! | `glrecord_entrypoint_2` | [`DemoPlayback::position_in_bytes`] |
//! | `glrecord_entrypoint_3` | [`DemoPlayback::start_demo`] |
//! | `glrecord_entrypoint_4` | [`DemoPlayback::stop_demo`] |
//! | `D_8012D5B0` +0 (records) and +0xC (count) | `records` |
//! | `D_8012D5B0` +4 (the asset) | `asset` |
//! | `D_8012D5B0` +8 (next record) | `cursor` |
//! | `D_8012D5B0` +0x10 (fallback record) | `fallback` |
//!
//! A record is 6 bytes in the demo asset (ROM data, big-endian): the stick x
//! and y as signed bytes, the button mask as a halfword, the frame's retrace
//! count as a byte, and a byte that nothing reads. The original's names for
//! the parts (`buttons`, `stick`, `held`) do not say that: they are the x, the
//! y and the mask, which `glrecord_entrypoint_0` copies into the stick x, the
//! stick y and the button mask of the `OSContPad` it is given.
//!
//! # The asset interface
//!
//! The demo's records live in an asset (id `section + 13 * demo_index +
//! 0xC57`, where the section is a number the map determines) that the asset
//! cache hands out with a reference count. `bt_input` depends only on
//! `bt_core` (R-3.2) and does not know the cache; [`DemoAssets`] is the
//! interface the owner implements. Its four methods are the calls the
//! original makes (`func_800D5B24`, `_gcsectionDll_entrypoint_4`,
//! `func_800D5B34`, `func_800D56C4`); the oracle test replaces them by
//! stubs, which is where the port crosses an interface of the architecture
//! (R-7.4). An asset is its handle and its bytes; the first four bytes are the
//! size of the records in bytes, the records follow.
//!
//! # Equivalence decisions
//!
//! - **Owned records.** The original points into the asset's memory and keeps
//!   the count separately; here [`DemoPlayback::records`] owns the records,
//!   decoded when they are loaded, and the count is their number. The two
//!   cannot differ in the game, where the count is computed from the size at
//!   the load. The asset's bytes are copied once per demo.
//! - **Release.** [`DemoPlayback::stop_demo`] releases the asset and, like the
//!   original, leaves the records and the cursor as they are. A later
//!   [`DemoPlayback::next_input`] would read memory the cache has freed in the
//!   original; here it reads the records that are still held. The session
//!   does not call it after the demo has ended.
//! - **Asset size.** The original takes the record count from the asset's size
//!   word (`size / 6`, unsigned) and does not check it against the asset.
//!   [`DemoPlayback::load_records`] panics if the bytes are shorter than that.
//!   A full asset table makes `func_800D5B34` return null, and the original
//!   then reads address 0; the interface requires the owner to supply an
//!   asset.
//! - **Reading past the end.** The original forms the pointer to the next
//!   record without reading it, and uses the fallback record once the index
//!   is no longer below the count. [`DemoPlayback::next_input`] reads a record
//!   only in the first case, and keeps counting after the end. The index is an
//!   `i32` that wraps at 2^31 calls (two years of frames), where the original's
//!   `s32` does the same; a negative index is not a state the game produces,
//!   and panics here where the original reads before the records.
//! - **The last record is not played.** The original moves the cursor on
//!   first and then tests it against the count, so the record at the last
//!   index is replaced by the fallback record and reported as the end
//!   ([`DemoPlayback::next_input`]). Kept as it is.
//! - **Unused parameter.** `glrecord_entrypoint_1` takes a third argument that
//!   it never reads; it has no counterpart here. The byte after the retrace
//!   count in a record is not read.
//! - **No return value.** `glrecord_entrypoint_4` is declared `int` and has no
//!   `return`; its callers ignore the value, so [`DemoPlayback::stop_demo`]
//!   returns nothing.
//! - **No float arithmetic** is involved, so B-10 does not apply.
//! - **Functions without a caller.** `glrecord_entrypoint_2`, the byte offset
//!   of the playback position, has no caller in the game (decomp `dd255b2`).
//!   `glrecord_entrypoint_1` is called only by `glrecord_entrypoint_3`.

use crate::controller::PadData;

/// Bytes of one record in the demo asset.
pub const RECORD_SIZE: usize = 6;

/// The retrace count of the fallback record: two retraces per frame, 30
/// frames a second.
pub const FALLBACK_FRAME_RETRACES: u8 = 2;

/// The first asset id of the demos; the demos of a section follow it.
const DEMO_ASSET_BASE: i32 = 0xC57;

/// Asset ids between the demos of one section.
const DEMO_ASSET_STRIDE: i32 = 13;

/// A reference to an asset that the owner of the asset cache has handed out.
/// The original's value is the address of the asset in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetHandle(pub u32);

/// An asset the cache has handed out: the reference and the bytes behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoAsset {
    pub handle: AssetHandle,
    pub bytes: Vec<u8>,
}

/// What a demo needs from the asset cache; see the module documentation.
pub trait DemoAssets {
    /// Flags the next [`DemoAssets::acquire`] (`func_800D5B24` sets a flag
    /// that the cache's next get reads and clears; the cache's decompression
    /// option, not yet worked out).
    fn flag_next_acquire(&mut self);

    /// The section number of a map (`_gcsectionDll_entrypoint_4`).
    fn section_of_map(&mut self, map: i32) -> i32;

    /// Gets an asset by id, counting a reference (`func_800D5B34`).
    fn acquire(&mut self, asset_id: i32) -> DemoAsset;

    /// Gives a reference back (`func_800D56C4`).
    fn release(&mut self, handle: AssetHandle);
}

/// One frame of recorded input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputRecord {
    /// The stick's x axis (the original's `buttons`).
    pub stick_x: i8,
    /// The stick's y axis (the original's `stick`).
    pub stick_y: i8,
    /// The button mask of the pad (the original's `held`).
    pub buttons: u16,
    /// The frame's length in retraces (the original's `state`), which the
    /// frame timer takes as the elapsed retrace count.
    pub frame_retraces: u8,
}

impl InputRecord {
    /// The record from its 6 bytes in the demo asset.
    pub fn from_bytes(bytes: [u8; RECORD_SIZE]) -> InputRecord {
        InputRecord {
            stick_x: bytes[0] as i8,
            stick_y: bytes[1] as i8,
            buttons: u16::from_be_bytes([bytes[2], bytes[3]]),
            frame_retraces: bytes[4],
        }
    }
}

/// What [`DemoPlayback::next_input`] reports besides the pad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackStep {
    /// The frame's length in retraces.
    pub frame_retraces: u8,
    /// Whether the records have not run out. When not, the input is the
    /// fallback record's and the session ends the demo.
    pub has_more: bool,
}

/// The playback of a demo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[doc(alias = "RecordPlaybackState")]
pub struct DemoPlayback {
    /// The records of the demo being played.
    pub records: Vec<InputRecord>,
    /// The asset the records came from, held until [`DemoPlayback::stop_demo`].
    pub asset: Option<AssetHandle>,
    /// The index of the next record.
    pub cursor: i32,
    /// The record that stands in for the real ones after the end.
    pub fallback: InputRecord,
}

/// The asset id of a demo.
fn demo_asset_id(section: i32, demo_index: i32) -> i32 {
    section
        .wrapping_add(demo_index.wrapping_mul(DEMO_ASSET_STRIDE))
        .wrapping_add(DEMO_ASSET_BASE)
}

impl DemoPlayback {
    /// Hands out the next record: its stick and buttons go to `pad` (its error
    /// byte is left alone), and the step carries the frame's retrace count
    /// and whether the records have not run out. The record at the old cursor
    /// is used while the moved cursor is below the number of records, so the
    /// last record is never played: that call, and every one after it, uses
    /// the fallback record and reports the end.
    #[doc(alias = "glrecord_entrypoint_0")]
    #[doc(alias = "_glrecord_entrypoint_0")]
    pub fn next_input(&mut self, pad: &mut PadData) -> PlaybackStep {
        let index = self.cursor;
        self.cursor = index.wrapping_add(1);
        let has_more = self.cursor < self.records.len() as i32;
        let record = if has_more {
            self.records[index as usize]
        } else {
            self.fallback
        };
        pad.stick_x = record.stick_x;
        pad.stick_y = record.stick_y;
        pad.buttons = record.buttons;
        PlaybackStep {
            frame_retraces: record.frame_retraces,
            has_more,
        }
    }

    /// Takes the records of a demo asset: `size` bytes of 6-byte records at
    /// the start of `records`, and rewinds to the first. Panics if `records`
    /// is shorter than `size / 6` records.
    #[doc(alias = "glrecord_entrypoint_1")]
    #[doc(alias = "_glrecord_entrypoint_1")]
    pub fn load_records(&mut self, records: &[u8], size: u32) {
        let count = (size / RECORD_SIZE as u32) as usize;
        self.records = records[..count * RECORD_SIZE]
            .chunks_exact(RECORD_SIZE)
            .map(|chunk| InputRecord::from_bytes(chunk.try_into().unwrap()))
            .collect();
        self.cursor = 0;
    }

    /// How many bytes of records have been played.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "glrecord_entrypoint_2")]
    #[doc(alias = "_glrecord_entrypoint_2")]
    pub fn position_in_bytes(&self) -> i32 {
        self.cursor.wrapping_mul(RECORD_SIZE as i32)
    }

    /// Starts the demo with index `demo_index` of the section of `map`:
    /// ends the demo that is playing, if any, sets the fallback record's
    /// retrace count to 2, gets the demo's asset and loads its records.
    #[doc(alias = "glrecord_entrypoint_3")]
    #[doc(alias = "_glrecord_entrypoint_3")]
    pub fn start_demo(&mut self, assets: &mut impl DemoAssets, map: i32, demo_index: i32) {
        if self.asset.is_some() {
            self.stop_demo(assets);
        }
        self.fallback.frame_retraces = FALLBACK_FRAME_RETRACES;
        assets.flag_next_acquire();
        let section = assets.section_of_map(map);
        let asset = assets.acquire(demo_asset_id(section, demo_index));
        self.asset = Some(asset.handle);
        let size = u32::from_be_bytes(asset.bytes[..4].try_into().unwrap());
        self.load_records(&asset.bytes[4..], size);
    }

    /// Ends the demo: gives the asset back, if one is held.
    #[doc(alias = "glrecord_entrypoint_4")]
    #[doc(alias = "_glrecord_entrypoint_4")]
    pub fn stop_demo(&mut self, assets: &mut impl DemoAssets) {
        if let Some(handle) = self.asset.take() {
            assets.release(handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cache with one asset, logging what is asked of it.
    #[derive(Default)]
    struct Cache {
        calls: Vec<String>,
        asset: Vec<u8>,
    }

    impl DemoAssets for Cache {
        fn flag_next_acquire(&mut self) {
            self.calls.push("flag".to_string());
        }

        fn section_of_map(&mut self, map: i32) -> i32 {
            self.calls.push(format!("section {map}"));
            100 * map
        }

        fn acquire(&mut self, asset_id: i32) -> DemoAsset {
            self.calls.push(format!("acquire {asset_id}"));
            DemoAsset {
                handle: AssetHandle(0x8000_1000),
                bytes: self.asset.clone(),
            }
        }

        fn release(&mut self, handle: AssetHandle) {
            self.calls.push(format!("release {:#x}", handle.0));
        }
    }

    /// An asset of three records: x, y, mask, retraces and a spare byte.
    fn three_records() -> Vec<u8> {
        let mut bytes = 18u32.to_be_bytes().to_vec();
        bytes.extend([0x10, 0xF0, 0x80, 0x01, 3, 0xEE]);
        bytes.extend([0x20, 0xE0, 0x40, 0x02, 4, 0xEE]);
        bytes.extend([0x30, 0xD0, 0x20, 0x04, 5, 0xEE]);
        bytes
    }

    #[test]
    fn a_record_is_stick_mask_and_retraces() {
        let record = InputRecord::from_bytes([0x7F, 0x80, 0x80, 0x01, 9, 0xFF]);
        assert_eq!(
            record,
            InputRecord {
                stick_x: 127,
                stick_y: -128,
                buttons: 0x8001,
                frame_retraces: 9,
            }
        );
    }

    #[test]
    fn the_demo_id_follows_the_section_and_the_index() {
        assert_eq!(demo_asset_id(0, 0), 0xC57);
        assert_eq!(demo_asset_id(10, 2), 10 + 26 + 0xC57);
    }

    #[test]
    fn a_demo_plays_its_records_and_then_the_fallback() {
        let mut cache = Cache {
            asset: three_records(),
            ..Cache::default()
        };
        let mut playback = DemoPlayback::default();
        playback.start_demo(&mut cache, 7, 1);
        assert_eq!(
            cache.calls,
            [
                "flag",
                "section 7",
                &format!("acquire {}", 700 + 13 + 0xC57)
            ]
        );
        assert_eq!(playback.records.len(), 3);
        assert_eq!(playback.fallback.frame_retraces, 2);
        assert_eq!(playback.asset, Some(AssetHandle(0x8000_1000)));

        let mut pad = PadData {
            error: 5,
            ..PadData::default()
        };
        let step = playback.next_input(&mut pad);
        assert_eq!(
            (pad.stick_x, pad.stick_y, pad.buttons),
            (0x10, -0x10, 0x8001)
        );
        assert_eq!(
            step,
            PlaybackStep {
                frame_retraces: 3,
                has_more: true
            }
        );
        assert_eq!(pad.error, 5);
        assert_eq!(playback.position_in_bytes(), 6);
        let step = playback.next_input(&mut pad);
        assert_eq!(pad.buttons, 0x4002);
        assert!(step.has_more);
        // The last record is not played: the fallback takes its place, as
        // the original's check is made after the cursor has moved on.
        let step = playback.next_input(&mut pad);
        assert_eq!(
            step,
            PlaybackStep {
                frame_retraces: 2,
                has_more: false
            }
        );
        assert_eq!((pad.stick_x, pad.stick_y, pad.buttons), (0, 0, 0));
        let step = playback.next_input(&mut pad);
        assert!(!step.has_more);
        assert_eq!(playback.position_in_bytes(), 24);
    }

    #[test]
    fn starting_a_demo_releases_the_one_that_plays() {
        let mut cache = Cache {
            asset: three_records(),
            ..Cache::default()
        };
        let mut playback = DemoPlayback::default();
        playback.start_demo(&mut cache, 0, 0);
        cache.calls.clear();
        playback.start_demo(&mut cache, 0, 0);
        assert_eq!(cache.calls[0], "release 0x80001000");
        playback.stop_demo(&mut cache);
        playback.stop_demo(&mut cache);
        let releases = cache
            .calls
            .iter()
            .filter(|c| c.starts_with("release"))
            .count();
        assert_eq!(releases, 2);
        assert_eq!(playback.asset, None);
        // The records stay after the release.
        assert_eq!(playback.records.len(), 3);
    }

    #[test]
    fn loading_rewinds_and_counts_whole_records() {
        let bytes = three_records();
        let mut playback = DemoPlayback {
            cursor: 9,
            ..DemoPlayback::default()
        };
        playback.load_records(&bytes[4..], 17);
        assert_eq!(playback.records.len(), 2);
        assert_eq!(playback.cursor, 0);
    }

    #[test]
    #[should_panic]
    fn records_shorter_than_their_size_panic() {
        DemoPlayback::default().load_records(&[0; 11], 12);
    }
}
