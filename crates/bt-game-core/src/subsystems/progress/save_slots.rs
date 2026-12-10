//! `subsystems::progress::save_slots`: the three game files and their EEPROM slots (TU `gl/savegame.c`, wave 4d unit `l4/saves`).
//!
//! The EEPROM has four game slots for three files; the fourth is the spare. A save writes the file's new image to the spare, erases
//! the old slot and swaps the two in the map, so a power loss never destroys the only copy. [`SaveSlots`] is the record of the map
//! and of the cached images of the files (`D_80127618`, held by `Progress::save_slots`); the functions of this module change
//! it and talk to the EEPROM through [`StorageWorld`].
//!
//! Ported here: the 18 originals of the TU (the tiny table rows `glsavegame_entrypoint_5` and `_6` are arms of
//! [`save_data::SaveSection`](super::save_data::SaveSection)).
//! - `func_80800000_glsavegame` → the scratch arrays and the cache's `Box`es (the allocation is dropped).
//! - `func_80800020_glsavegame`, `func_808000CC_glsavegame` → [`load_slot`], [`file_of_image`].
//! - `glsavegame_entrypoint_0` → [`scan_slots`].
//! - `func_808002E0_glsavegame`, `func_8080036C_glsavegame` → [`store_slot`], [`wipe_slot`].
//! - `glsavegame_entrypoint_1` to `_4` → [`SaveSlots::free_cache`], [`SaveSlots::file_used`], [`SaveSlots::any_file_used`],
//!   [`SaveSlots::cached`].
//! - `func_808004B8_glsavegame`, `func_808004C4_glsavegame` → [`SaveSlots::select_file`], [`SaveSlots::clear_file`].
//! - `glsavegame_entrypoint_7` to `_10` → [`save_file`], [`load_file`], [`erase_file`], [`copy_file`].
//!
//! Equivalence decisions:
//! - **A crafted image** (valid checksum, structure and version, but a file number outside 1 to 3, or no file section) makes the
//!   original's scan index its map with -1 or 3 and up, beside the map. The port panics ("save file number outside the three
//!   files"); glitch candidate (EEPROM content), DEVIATIONS row.
//! - **A save before the first scan** has no slot map (the original's -1 bytes would address the EEPROM at a negative slot); the
//!   port panics ("the save slots are not scanned"); DEVIATIONS row.
//! - **`copy_file` applies the source to the running game** before it builds the destination: the game's state becomes the source
//!   file's. Reproduced.
//! - **`save_file` does not refresh the file's cached image** (it keeps the old content until the next scan); `erase_file` clears
//!   it. Reproduced.
//! - **The written slot is read back and the result ignored**; the read is kept (the EEPROM sees it).
//! - **The scan's spare** is the last slot that failed to load or held a duplicate file; a duplicate keeps the first slot.

use super::save_data::{
    ImageCheck, SaveProviders, apply_image, build_image, clear_image, find_section, validate,
    version_matches,
};
use super::save_store::{
    EepromSlot, SaveError, SaveFile, SlotImage, StorageWorld, erase_slot, read_slot, with_retries,
    write_slot,
};
use crate::subsystems::progress::ProgressState;

/// The files of a game and the slots of the EEPROM.
const FILES: usize = 3;
const SLOTS: usize = 4;

/// The save files' slots (`D_80127618`): which slot holds which file, the spare, and the cache of the files' images.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveSlots {
    /// The images of the three files read by the scan (`+0x00`; the original frees them to NULL).
    pub cache: [Option<Box<SlotImage>>; FILES],
    /// The slot of each file (`+0x0C`; -1 before the scan).
    pub slot_of_file: [Option<EepromSlot>; FILES],
    /// The slot no file uses (`+0x0F`; -1 before the scan).
    pub spare: Option<EepromSlot>,
    /// Whether the cache is held (`+0x10`; set by the scan, cleared by [`SaveSlots::free_cache`]).
    pub cache_enabled: bool,
    /// Whether a scan ran (`+0x11`; read by `core2/1EAD060.c`).
    pub scanned: bool,
    /// The file the running game saves into (`+0x12`; -1 outside a build of an image): written into the image's file section.
    pub current_file: Option<SaveFile>,
}

impl SaveSlots {
    /// Selects the file the next image is built for (`func_808004B8_glsavegame`).
    #[doc(alias = "func_808004B8_glsavegame")]
    pub fn select_file(&mut self, file: SaveFile) {
        self.current_file = Some(file);
    }

    /// Clears the selection (`func_808004C4_glsavegame`).
    #[doc(alias = "func_808004C4_glsavegame")]
    pub fn clear_file(&mut self) {
        self.current_file = None;
    }

    /// Frees the cached images and turns the cache off (`glsavegame_entrypoint_1`).
    #[doc(alias = "glsavegame_entrypoint_1")]
    pub fn free_cache(&mut self) {
        self.cache = [None, None, None];
        self.cache_enabled = false;
    }

    /// Whether the file's cached image is not empty (`glsavegame_entrypoint_2`): an image that holds a game starts with the magic.
    ///
    /// # Panics
    ///
    /// "the save cache is not held" when there is no cached image.
    #[doc(alias = "glsavegame_entrypoint_2")]
    pub fn file_used(&self, file: SaveFile) -> bool {
        self.cached(file)[0] != 0
    }

    /// Whether any of the three files is not empty (`glsavegame_entrypoint_3`).
    ///
    /// # Panics
    ///
    /// As [`SaveSlots::file_used`].
    #[doc(alias = "glsavegame_entrypoint_3")]
    pub fn any_file_used(&self) -> bool {
        (0..FILES as u8).any(|file| self.file_used(SaveFile(file)))
    }

    /// The cached image of a file (`glsavegame_entrypoint_4`).
    ///
    /// # Panics
    ///
    /// "the save cache is not held" when there is no cached image (the original hands out NULL).
    #[doc(alias = "glsavegame_entrypoint_4")]
    pub fn cached(&self, file: SaveFile) -> &SlotImage {
        self.cache[usize::from(file.0)]
            .as_deref()
            .expect("the save cache is not held")
    }

    /// The slot of a file.
    fn slot_of(&self, file: SaveFile) -> EepromSlot {
        self.slot_of_file[usize::from(file.0)].expect(NOT_SCANNED)
    }

    /// The spare slot.
    fn spare_slot(&self) -> EepromSlot {
        self.spare.expect(NOT_SCANNED)
    }
}

/// The panic of a use of the slot map before the first scan.
const NOT_SCANNED: &str = "the save slots are not scanned";

/// The save code's state of a world.
fn slots<W: ProgressState>(world: &mut W) -> &mut SaveSlots {
    &mut world.progress_mut().save_slots
}

/// The environment of the save files: the EEPROM, the game's state and the providers of the sections.
pub trait SaveWorld: ProgressState + StorageWorld + SaveProviders {}

impl<W: ProgressState + StorageWorld + SaveProviders> SaveWorld for W {}

/// Reads a slot into `image`, up to three tries, and checks its structure and version; the image is cleared when the slot is not
/// usable (`func_80800020_glsavegame`).
///
/// # Errors
///
/// The last read's error, or [`SaveError::Corrupt`] for a bad structure or version (a length mismatch passes).
#[doc(alias = "func_80800020_glsavegame")]
pub fn load_slot<W: SaveWorld>(
    world: &mut W,
    slot: EepromSlot,
    image: &mut SlotImage,
) -> Result<(), SaveError> {
    let mut result = with_retries(|| read_slot(world, slot, image));
    if result.is_ok() && validate(world, image) == ImageCheck::Malformed {
        result = Err(SaveError::Corrupt);
    }
    if result.is_ok() && !version_matches(image) {
        result = Err(SaveError::Corrupt);
    }
    if result.is_err() {
        clear_image(image);
    }
    result
}

/// The file an image belongs to: the number in its file section, less one (`func_808000CC_glsavegame`). `None` without a file
/// section or for the number 0 (the original's -1). A number above 3 is returned as it is: the caller decides.
#[doc(alias = "func_808000CC_glsavegame")]
pub fn file_of_image(image: &SlotImage) -> Option<SaveFile> {
    let (offset, _) = find_section(image, 2)?;
    image[offset].checked_sub(1).map(SaveFile)
}

/// Reads the four slots, caches each valid image under its file and builds the map from files to slots (`glsavegame_entrypoint_0`).
/// The slot that fails to load, or holds a file already found, becomes the spare; a file without an image gets an unused slot.
///
/// # Panics
///
/// "save file number outside the three files" for a valid image whose file number is not 1 to 3 (glitch candidate).
#[doc(alias = "glsavegame_entrypoint_0")]
#[doc(alias = "func_80800000_glsavegame")]
pub fn scan_slots<W: SaveWorld>(world: &mut W) {
    let record = slots(world);
    record.current_file = None;
    record.spare = None;
    record.slot_of_file = [None; FILES];
    record.cache = std::array::from_fn(|_| Some(Box::new([0; 0x1C0])));
    let mut used = [false; SLOTS];
    let mut image = [0u8; 0x1C0];
    for slot in 0..SLOTS as u8 {
        let mut result = load_slot(world, EepromSlot(slot), &mut image);
        if result.is_ok() {
            let file = file_of_image(&image)
                .filter(|file| usize::from(file.0) < FILES)
                .expect("save file number outside the three files");
            let record = slots(world);
            if record.slot_of_file[usize::from(file.0)].is_none() {
                record.slot_of_file[usize::from(file.0)] = Some(EepromSlot(slot));
                used[usize::from(slot)] = true;
                record.cache[usize::from(file.0)] = Some(Box::new(image));
            } else {
                result = Err(SaveError::ReadFailed);
            }
        }
        if result.is_err() {
            slots(world).spare = Some(EepromSlot(slot));
        }
    }
    let record = slots(world);
    used[usize::from(record.spare_slot().0)] = true;
    for file in &mut record.slot_of_file {
        if file.is_none()
            && let Some(free) = used.iter().position(|taken| !taken)
        {
            used[free] = true;
            *file = Some(EepromSlot(free as u8));
        }
    }
    record.cache_enabled = true;
    record.scanned = true;
}

/// Writes an image to a slot, up to three tries, and reads it back (the read's result is ignored) (`func_808002E0_glsavegame`).
///
/// # Errors
///
/// The last write's error.
#[doc(alias = "func_808002E0_glsavegame")]
pub fn store_slot<W: SaveWorld>(
    world: &mut W,
    slot: EepromSlot,
    image: &SlotImage,
) -> Result<(), SaveError> {
    with_retries(|| {
        write_slot(world, slot, image)?;
        let mut verify = [0u8; 0x1C0];
        let _ = load_slot(world, slot, &mut verify);
        Ok(())
    })
}

/// Erases a slot, up to three tries (`func_8080036C_glsavegame`).
///
/// # Errors
///
/// The last erase's error.
#[doc(alias = "func_8080036C_glsavegame")]
pub fn wipe_slot<W: SaveWorld>(world: &mut W, slot: EepromSlot) -> Result<(), SaveError> {
    with_retries(|| erase_slot(world, slot))
}

/// Saves the running game into a file: the image goes to the spare slot, the file's old slot is erased and becomes the spare
/// (`glsavegame_entrypoint_7`). The file's cached image is not refreshed.
///
/// # Errors
///
/// The error of the write or of the erase; the map changes only without one.
///
/// # Panics
///
/// "the save slots are not scanned" before the first scan.
#[doc(alias = "glsavegame_entrypoint_7")]
pub fn save_file<W: SaveWorld>(world: &mut W, file: SaveFile) -> Result<(), SaveError> {
    let (old_slot, spare) = {
        let record = slots(world);
        (record.slot_of(file), record.spare_slot())
    };
    let mut image = [0u8; 0x1C0];
    build_image_of(world, file, &mut image);
    let result = store_slot(world, spare, &image).and_then(|()| wipe_slot(world, old_slot));
    if result.is_ok() {
        let record = slots(world);
        record.slot_of_file[usize::from(file.0)] = Some(spare);
        record.spare = Some(old_slot);
    }
    result
}

/// Builds the image of the running game as file `file`: the file number is in the record while the image is built.
fn build_image_of<W: SaveWorld>(world: &mut W, file: SaveFile, image: &mut SlotImage) {
    slots(world).select_file(file);
    build_image(world, image);
    slots(world).clear_file();
}

/// Loads a file into the running game (`glsavegame_entrypoint_8`).
///
/// # Errors
///
/// The error of [`load_slot`]; the game is not touched then.
///
/// # Panics
///
/// "the save slots are not scanned" before the first scan.
#[doc(alias = "glsavegame_entrypoint_8")]
pub fn load_file<W: SaveWorld>(world: &mut W, file: SaveFile) -> Result<(), SaveError> {
    let slot = slots(world).slot_of(file);
    let mut image = [0u8; 0x1C0];
    load_slot(world, slot, &mut image)?;
    apply_image(world, &image);
    Ok(())
}

/// Erases a file: its slot is erased and becomes the spare, and the file's cached image is cleared (`glsavegame_entrypoint_9`).
///
/// # Errors
///
/// The error of the erase.
///
/// # Panics
///
/// "the save slots are not scanned" before the first scan; "the save cache is not held" when the cache is on but the file has no
/// image.
#[doc(alias = "glsavegame_entrypoint_9")]
pub fn erase_file<W: SaveWorld>(world: &mut W, file: SaveFile) -> Result<(), SaveError> {
    let (old_slot, spare) = {
        let record = slots(world);
        (record.slot_of(file), record.spare_slot())
    };
    wipe_slot(world, old_slot)?;
    let record = slots(world);
    record.slot_of_file[usize::from(file.0)] = Some(spare);
    record.spare = Some(old_slot);
    if record.cache_enabled {
        clear_image(
            record.cache[usize::from(file.0)]
                .as_deref_mut()
                .expect("the save cache is not held"),
        );
    }
    Ok(())
}

/// Copies file `src` over file `dst` through the spare slot (`glsavegame_entrypoint_10`). The source is applied to the running game
/// first (also when its load failed: the image is then cleared, which applies nothing), then the image is built as `dst`.
///
/// # Errors
///
/// The first error of the load, the write or the erase; the map and the cache change only without one.
///
/// # Panics
///
/// "the save slots are not scanned" before the first scan; "the save cache is not held" when the cache is on but a file has no
/// image.
#[doc(alias = "glsavegame_entrypoint_10")]
pub fn copy_file<W: SaveWorld>(
    world: &mut W,
    dst: SaveFile,
    src: SaveFile,
) -> Result<(), SaveError> {
    let (src_slot, dst_old, spare) = {
        let record = slots(world);
        (
            record.slot_of(src),
            record.slot_of(dst),
            record.spare_slot(),
        )
    };
    let mut image = [0u8; 0x1C0];
    let loaded = load_slot(world, src_slot, &mut image);
    apply_image(world, &image);
    build_image_of(world, dst, &mut image);
    let result = loaded
        .and_then(|()| store_slot(world, spare, &image))
        .and_then(|()| wipe_slot(world, dst_old));
    if result.is_ok() {
        let record = slots(world);
        record.slot_of_file[usize::from(dst.0)] = Some(spare);
        record.spare = Some(dst_old);
        if record.cache_enabled {
            let copy = *record.cached(src);
            *record.cache[usize::from(dst.0)]
                .as_deref_mut()
                .expect("the save cache is not held") = copy;
        }
    }
    result
}

/// A world for the tests of the save code: a progress record, an EEPROM that can fail, and providers that keep their bytes.
#[cfg(test)]
pub(super) mod test_support {
    use super::super::save_data::SaveProviders;
    use super::super::save_store::StorageWorld;
    use crate::subsystems::progress::{GameFlags, Progress, ProgressState};

    /// The EEPROM's bytes and the three providers' lengths.
    pub struct World {
        pub progress: Progress,
        pub eeprom: Vec<u8>,
        pub kind: u8,
        /// The next reads and writes (in this order of calls) that fail.
        pub fail_reads: usize,
        pub fail_writes: usize,
        /// The log: `(is_write, offset, length)`.
        pub calls: Vec<(bool, u32, usize)>,
        pub collectibles: [u8; 6],
        pub minigames: [u8; 4],
        pub minigame_globals: [u8; 5],
    }

    impl World {
        pub fn new() -> Self {
            let mut progress = Progress::default();
            progress.flags.blocks[0] = Some(vec![0; GameFlags::BLOCK_LENGTHS[0]]);
            Self {
                progress,
                eeprom: vec![0; 0x800],
                kind: 2,
                fail_reads: 0,
                fail_writes: 0,
                calls: Vec::new(),
                collectibles: [0; 6],
                minigames: [0; 4],
                minigame_globals: [0; 5],
            }
        }
    }

    impl ProgressState for World {
        fn progress(&self) -> &Progress {
            &self.progress
        }
        fn progress_mut(&mut self) -> &mut Progress {
            &mut self.progress
        }
    }

    impl StorageWorld for World {
        fn eeprom_read(&mut self, offset: u32, buf: &mut [u8]) -> bool {
            self.calls.push((false, offset, buf.len()));
            if self.fail_reads > 0 {
                self.fail_reads -= 1;
                return true;
            }
            let start = offset as usize;
            buf.copy_from_slice(&self.eeprom[start..start + buf.len()]);
            false
        }
        fn eeprom_write(&mut self, offset: u32, buf: &[u8]) -> bool {
            self.calls.push((true, offset, buf.len()));
            if self.fail_writes > 0 {
                self.fail_writes -= 1;
                return true;
            }
            let start = offset as usize;
            self.eeprom[start..start + buf.len()].copy_from_slice(buf);
            false
        }
        fn eeprom_kind(&mut self) -> u8 {
            self.kind
        }
    }

    impl SaveProviders for World {
        fn collectibles_save_len(&mut self) -> usize {
            self.collectibles.len()
        }
        fn collectibles_save_read(&mut self, data: &[u8]) {
            self.collectibles.copy_from_slice(data);
        }
        fn collectibles_save_write(&mut self, data: &mut [u8]) {
            data.copy_from_slice(&self.collectibles);
        }
        fn minigames_save_len(&mut self) -> usize {
            self.minigames.len()
        }
        fn minigames_save_read(&mut self, data: &[u8]) {
            self.minigames.copy_from_slice(data);
        }
        fn minigames_save_write(&mut self, data: &mut [u8]) {
            data.copy_from_slice(&self.minigames);
        }
        fn minigames_global_bytes(&mut self) -> &mut [u8] {
            &mut self.minigame_globals
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::World;
    use super::*;
    use crate::subsystems::progress::save_checksum::write_checksum;
    use crate::subsystems::progress::save_data::build_image;

    /// A world whose EEPROM holds the game `marker` in slot `slot` as file `file`.
    fn put_file(world: &mut World, slot: u8, file: u8, marker: u8) {
        world.progress.save_slots.current_file = Some(SaveFile(file));
        world.collectibles = [marker; 6];
        let mut image = [0u8; 0x1C0];
        build_image(world, &mut image);
        world.progress.save_slots.current_file = None;
        let start = 0x100 + usize::from(slot) * 0x1C0;
        world.eeprom[start..start + 0x1C0].copy_from_slice(&image);
    }

    #[test]
    fn the_selection_of_a_file_is_set_and_cleared() {
        let mut record = SaveSlots::default();
        record.select_file(SaveFile(2));
        assert_eq!(record.current_file, Some(SaveFile(2)));
        record.select_file(SaveFile(1));
        assert_eq!(record.current_file, Some(SaveFile(1)));
        record.clear_file();
        assert_eq!(record.current_file, None);
    }

    #[test]
    fn a_scan_of_an_empty_eeprom_makes_the_last_slot_the_spare() {
        let mut world = World::new();
        scan_slots(&mut world);
        let record = &world.progress.save_slots;
        assert_eq!(record.spare, Some(EepromSlot(3)));
        assert_eq!(
            record.slot_of_file,
            [
                Some(EepromSlot(0)),
                Some(EepromSlot(1)),
                Some(EepromSlot(2))
            ]
        );
        assert!(record.cache_enabled && record.scanned);
        assert!(record.cache.iter().all(Option::is_some));
        assert!(!record.any_file_used());
        assert_eq!(record.current_file, None);
    }

    #[test]
    fn a_scan_maps_the_files_to_the_slots_that_hold_them() {
        let mut world = World::new();
        put_file(&mut world, 2, 0, 0x11);
        put_file(&mut world, 0, 2, 0x22);
        scan_slots(&mut world);
        let record = &world.progress.save_slots;
        assert_eq!(record.slot_of_file[0], Some(EepromSlot(2)));
        assert_eq!(record.slot_of_file[2], Some(EepromSlot(0)));
        // File 1 has no image: the first slot nobody uses; the spare is the last failed slot.
        assert_eq!(record.spare, Some(EepromSlot(3)));
        assert_eq!(record.slot_of_file[1], Some(EepromSlot(1)));
        assert!(record.file_used(SaveFile(0)) && !record.file_used(SaveFile(1)));
        assert!(record.any_file_used());
        assert_eq!(
            record.cached(SaveFile(0))[..],
            world.eeprom[0x100 + 2 * 0x1C0..0x100 + 3 * 0x1C0]
        );
    }

    #[test]
    fn a_file_found_twice_keeps_its_first_slot_and_the_second_is_the_spare() {
        let mut world = World::new();
        put_file(&mut world, 0, 1, 0x33);
        put_file(&mut world, 2, 1, 0x44);
        scan_slots(&mut world);
        let record = &world.progress.save_slots;
        assert_eq!(record.slot_of_file[1], Some(EepromSlot(0)));
        assert_eq!(record.spare, Some(EepromSlot(3)));
        assert_eq!(record.slot_of_file[0], Some(EepromSlot(1)));
        assert_eq!(record.slot_of_file[2], Some(EepromSlot(2)));
        assert_eq!(record.cached(SaveFile(1))[0x80], world.eeprom[0x100 + 0x80]);
    }

    #[test]
    #[should_panic(expected = "save file number outside the three files")]
    fn a_crafted_file_number_panics_the_scan() {
        let mut world = World::new();
        put_file(&mut world, 0, 3, 1);
        scan_slots(&mut world);
    }

    #[test]
    fn the_file_of_an_image_is_its_number_less_one() {
        let mut world = World::new();
        put_file(&mut world, 0, 2, 1);
        let image: SlotImage = world.eeprom[0x100..0x2C0].try_into().unwrap();
        assert_eq!(file_of_image(&image), Some(SaveFile(2)));
        assert_eq!(file_of_image(&[0; 0x1C0]), None);
    }

    #[test]
    fn a_save_goes_to_the_spare_and_swaps_it_with_the_old_slot() {
        let mut world = World::new();
        scan_slots(&mut world);
        world.collectibles = [9; 6];
        world.calls.clear();
        assert_eq!(save_file(&mut world, SaveFile(1)), Ok(()));
        // Written to the spare (slot 3), read back, then the old slot (1) erased.
        assert_eq!(
            world.calls,
            [
                (true, 0x100 + 3 * 0x1C0, 0x1C0),
                (false, 0x100 + 3 * 0x1C0, 0x1C0),
                (true, 0x100 + 0x1C0, 8)
            ]
        );
        let record = &world.progress.save_slots;
        assert_eq!(record.slot_of_file[1], Some(EepromSlot(3)));
        assert_eq!(record.spare, Some(EepromSlot(1)));
        assert_eq!(record.current_file, None);
        // The cached image is not refreshed by a save.
        assert!(!record.file_used(SaveFile(1)));
        // A new scan finds the file in its new slot.
        scan_slots(&mut world);
        assert_eq!(
            world.progress.save_slots.slot_of_file[1],
            Some(EepromSlot(3))
        );
        assert!(world.progress.save_slots.file_used(SaveFile(1)));
    }

    #[test]
    fn a_failed_save_leaves_the_map_alone() {
        let mut world = World::new();
        scan_slots(&mut world);
        world.fail_writes = 3;
        assert_eq!(
            save_file(&mut world, SaveFile(0)),
            Err(SaveError::WriteFailed)
        );
        assert_eq!(
            world.progress.save_slots.slot_of_file[0],
            Some(EepromSlot(0))
        );
        assert_eq!(world.progress.save_slots.spare, Some(EepromSlot(3)));
    }

    #[test]
    fn a_write_is_tried_three_times() {
        let mut world = World::new();
        let image = [0u8; 0x1C0];
        world.fail_writes = 2;
        assert_eq!(store_slot(&mut world, EepromSlot(0), &image), Ok(()));
        assert_eq!(world.calls.iter().filter(|call| call.0).count(), 3);
        let mut world = World::new();
        world.fail_writes = 5;
        assert_eq!(
            store_slot(&mut world, EepromSlot(0), &image),
            Err(SaveError::WriteFailed)
        );
        assert_eq!(world.calls.len(), 3);
    }

    #[test]
    fn a_wipe_is_tried_three_times() {
        let mut world = World::new();
        world.fail_writes = 3;
        assert_eq!(
            wipe_slot(&mut world, EepromSlot(2)),
            Err(SaveError::WriteFailed)
        );
        world.fail_writes = 1;
        assert_eq!(wipe_slot(&mut world, EepromSlot(2)), Ok(()));
    }

    #[test]
    fn a_load_reads_up_to_three_times_and_clears_a_bad_image() {
        let mut world = World::new();
        put_file(&mut world, 0, 0, 5);
        let mut image = [0xAAu8; 0x1C0];
        world.fail_reads = 2;
        assert_eq!(load_slot(&mut world, EepromSlot(0), &mut image), Ok(()));
        assert_eq!(world.calls.len(), 3);
        world.fail_reads = 3;
        assert_eq!(
            load_slot(&mut world, EepromSlot(0), &mut image),
            Err(SaveError::ReadFailed)
        );
        assert_eq!(image, [0; 0x1C0]);
        // A slot that was never written has no valid checksum.
        let mut image = [0xAAu8; 0x1C0];
        assert_eq!(
            load_slot(&mut world, EepromSlot(1), &mut image),
            Err(SaveError::Corrupt)
        );
        assert_eq!(image, [0; 0x1C0]);
    }

    #[test]
    fn a_load_rejects_a_wrong_version_and_a_malformed_image() {
        let mut world = World::new();
        put_file(&mut world, 0, 0, 5);
        // Version byte 0x1F: the checksum is repaired, the version still fails.
        let start = 0x100;
        let version = start + 4 + 2;
        world.eeprom[version] = 0x1F;
        let mut image: SlotImage = world.eeprom[start..start + 0x1C0].try_into().unwrap();
        write_checksum(&mut image);
        world.eeprom[start..start + 0x1C0].copy_from_slice(&image);
        assert_eq!(
            load_slot(&mut world, EepromSlot(0), &mut [0; 0x1C0]),
            Err(SaveError::Corrupt)
        );
        // A section id of 7: malformed.
        put_file(&mut world, 1, 0, 5);
        let start = 0x100 + 0x1C0;
        world.eeprom[start + 4] = 7;
        let mut image: SlotImage = world.eeprom[start..start + 0x1C0].try_into().unwrap();
        write_checksum(&mut image);
        world.eeprom[start..start + 0x1C0].copy_from_slice(&image);
        assert_eq!(
            load_slot(&mut world, EepromSlot(1), &mut [0; 0x1C0]),
            Err(SaveError::Corrupt)
        );
    }

    #[test]
    fn a_length_mismatch_is_accepted_by_a_load() {
        let mut world = World::new();
        put_file(&mut world, 0, 0, 5);
        // The collectibles' section (id 4) gets the length 7 instead of 6 and the checksum is repaired.
        let start = 0x100;
        let image: SlotImage = world.eeprom[start..start + 0x1C0].try_into().unwrap();
        let (offset, len) = find_section(&image, 4).unwrap();
        assert_eq!(len, 6);
        world.eeprom[start + offset - 1] = 7;
        let mut image: SlotImage = world.eeprom[start..start + 0x1C0].try_into().unwrap();
        write_checksum(&mut image);
        world.eeprom[start..start + 0x1C0].copy_from_slice(&image);
        assert_eq!(
            load_slot(&mut world, EepromSlot(0), &mut [0; 0x1C0]),
            Ok(())
        );
    }

    #[test]
    fn a_load_of_a_file_applies_it_to_the_game() {
        let mut world = World::new();
        put_file(&mut world, 1, 0, 0x77);
        scan_slots(&mut world);
        world.collectibles = [0; 6];
        assert_eq!(load_file(&mut world, SaveFile(0)), Ok(()));
        assert_eq!(world.collectibles, [0x77; 6]);
        // A failed load leaves the game alone.
        world.collectibles = [1; 6];
        world.fail_reads = 3;
        assert_eq!(
            load_file(&mut world, SaveFile(0)),
            Err(SaveError::ReadFailed)
        );
        assert_eq!(world.collectibles, [1; 6]);
    }

    #[test]
    fn an_erase_frees_the_slot_as_the_spare_and_clears_the_cache() {
        let mut world = World::new();
        put_file(&mut world, 0, 0, 0x55);
        scan_slots(&mut world);
        assert!(world.progress.save_slots.file_used(SaveFile(0)));
        world.calls.clear();
        assert_eq!(erase_file(&mut world, SaveFile(0)), Ok(()));
        assert_eq!(world.calls, [(true, 0x100, 8)]);
        let record = &world.progress.save_slots;
        assert_eq!(record.slot_of_file[0], Some(EepromSlot(3)));
        assert_eq!(record.spare, Some(EepromSlot(0)));
        assert!(!record.file_used(SaveFile(0)));
        // Without the cache a successful erase touches no image.
        let mut world = World::new();
        scan_slots(&mut world);
        world.progress.save_slots.free_cache();
        assert_eq!(erase_file(&mut world, SaveFile(2)), Ok(()));
        assert_eq!(world.progress.save_slots.spare, Some(EepromSlot(2)));
    }

    #[test]
    fn a_failed_erase_changes_nothing() {
        let mut world = World::new();
        scan_slots(&mut world);
        world.fail_writes = 3;
        assert_eq!(
            erase_file(&mut world, SaveFile(0)),
            Err(SaveError::WriteFailed)
        );
        assert_eq!(world.progress.save_slots.spare, Some(EepromSlot(3)));
    }

    #[test]
    fn freeing_the_cache_drops_the_images() {
        let mut world = World::new();
        scan_slots(&mut world);
        world.progress.save_slots.free_cache();
        let record = &world.progress.save_slots;
        assert!(record.cache.iter().all(Option::is_none) && !record.cache_enabled);
    }

    #[test]
    #[should_panic(expected = "the save cache is not held")]
    fn a_file_without_a_cache_cannot_be_asked_for() {
        SaveSlots::default().file_used(SaveFile(0));
    }

    #[test]
    fn a_copy_applies_the_source_builds_the_destination_and_swaps_the_slots() {
        let mut world = World::new();
        put_file(&mut world, 0, 0, 0x61);
        scan_slots(&mut world);
        world.collectibles = [0; 6];
        world.calls.clear();
        assert_eq!(copy_file(&mut world, SaveFile(2), SaveFile(0)), Ok(()));
        // The running game is now file 0's.
        assert_eq!(world.collectibles, [0x61; 6]);
        let record = &world.progress.save_slots;
        assert_eq!(record.slot_of_file[2], Some(EepromSlot(3)));
        assert_eq!(record.spare, Some(EepromSlot(2)));
        assert_eq!(record.current_file, None);
        assert_eq!(record.cached(SaveFile(2)), record.cached(SaveFile(0)));
        // The image written is file 2's: its file section says 3.
        let written: SlotImage = world.eeprom[0x100 + 3 * 0x1C0..0x100 + 4 * 0x1C0]
            .try_into()
            .unwrap();
        assert_eq!(file_of_image(&written), Some(SaveFile(2)));
    }

    #[test]
    fn a_copy_of_an_unreadable_source_fails_without_a_write() {
        let mut world = World::new();
        scan_slots(&mut world);
        world.collectibles = [3; 6];
        world.calls.clear();
        assert_eq!(
            copy_file(&mut world, SaveFile(1), SaveFile(0)),
            Err(SaveError::Corrupt)
        );
        assert!(world.calls.iter().all(|call| !call.0));
        // The cleared image applied nothing.
        assert_eq!(world.collectibles, [3; 6]);
        assert_eq!(world.progress.save_slots.spare, Some(EepromSlot(3)));
    }

    #[test]
    #[should_panic(expected = "the save slots are not scanned")]
    fn a_save_before_the_first_scan_panics() {
        let _ = save_file(&mut World::new(), SaveFile(0));
    }
}
