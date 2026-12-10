//! `subsystems::progress::save_data`: the format of a game slot's image (TU `gl/gamedata.c`, wave 4d unit `l4/saves`).
//!
//! An image has 0x1C0 bytes: the magic word `KHJC`, then sections `{id, length, data}`, the last one the end section (id 0), and the
//! checksum of [`super::save_checksum`] in its last eight bytes. The sections come from seven providers, a table of the original
//! (`D_808004F0_glgamedata`, rows of length, read and write function); the port's [`SaveSection`] is that table as a closed enum
//! whose `match` arms call the provider of the section.
//!
//! Ported here: the 14 originals of the TU, and the four tiny functions of `gl/savegame.c` that are rows of that table.
//! - `func_80800000_glgamedata` (returns 2), `func_80800008_glgamedata` (the version byte), `glsavegame_entrypoint_5` (returns 1),
//!   `glsavegame_entrypoint_6` (the file number) → the `Version` and `File` arms of [`SaveSection::len`] and [`SaveSection::write`].
//! - the table → [`SaveSection`].
//! - `glgamedata_entrypoint_0` → [`image_len`] (no caller reads it; kept for the format's tests).
//! - `func_80800084_glgamedata`, `func_80800098_glgamedata`, `glgamedata_entrypoint_1` → [`build_image`].
//! - `func_808001E4_glgamedata`, `func_808001F0_glgamedata`, `glgamedata_entrypoint_2` → [`apply_image`].
//! - `func_808002CC_glgamedata`, `_3`, `_4`, `_5` → [`has_magic`], [`find_section`], [`version_matches`], [`validate`].
//! - `glgamedata_entrypoint_6` → [`clear_image`].
//!
//! Equivalence decisions:
//! - **Corrupt images.** [`apply_image`] does not validate (as the original; its callers do). A section id of 7 or more reads the
//!   original's table beside its end, and a chain without an end section runs past the image; the port panics ("save section beyond
//!   the provider table", "save image without end"). Glitch candidates (EEPROM content), DEVIATIONS rows.
//! - **A section length is one byte** (`p[1] = len`): the providers' lengths are all below 256.
//! - **The version section is two bytes** but only the first is written (the image is cleared before the build).

use super::save_checksum::write_checksum;
use super::save_store::SlotImage;
use crate::subsystems::progress::{GameFlags, PlayTime, ProgressState};

/// The magic word at the start of an image (`KHJC`).
const MAGIC: [u8; 4] = *b"KHJC";

/// The version byte of the save format, in the version section.
const VERSION: u8 = 0x1E;

/// The bytes of the version section (the second byte is padding).
const VERSION_LEN: usize = 2;

/// The bytes of the file-number section.
const FILE_LEN: usize = 1;

/// The sections' ids; id 0 is the end section.
const SECTION_COUNT: u8 = 7;

/// The bytes of a section's header: id and length.
const HEADER_LEN: usize = 2;

/// Where the first section starts: behind the magic.
const FIRST_SECTION: usize = MAGIC.len();

/// The save sections of the collectibles and the minigames, owned by wave 5 (Q-4dL4-19; the plan's R-up).
pub trait SaveProviders {
    /// `func_800D1C70`: the bytes of the collectibles' section.
    fn collectibles_save_len(&mut self) -> usize;
    /// `func_800D1C78`: reads the collectibles from their section.
    fn collectibles_save_read(&mut self, data: &[u8]);
    /// `func_800D1DFC`: writes the collectibles into their section (`data.len()` is the section's length).
    fn collectibles_save_write(&mut self, data: &mut [u8]);
    /// `func_800D2140`: the bytes of the minigames' section.
    fn minigames_save_len(&mut self) -> usize;
    /// `func_800D2148`: reads the minigames from their section.
    fn minigames_save_read(&mut self, data: &[u8]);
    /// `func_800D2188`: writes the minigames into their section.
    fn minigames_save_write(&mut self, data: &mut [u8]);
    /// `func_800D21B0`: the minigames' bytes of the global settings (the settings image's second provider).
    fn minigames_global_bytes(&mut self) -> &mut [u8];
}

/// The seven sections of an image, in the order of the original's provider table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveSection {
    /// The end section: no data.
    End = 0,
    /// The format's version byte.
    Version = 1,
    /// The number of the game file, plus one.
    File = 2,
    /// The play time per level.
    PlayTime = 3,
    /// The collectibles.
    Collectibles = 4,
    /// The minigames.
    Minigames = 5,
    /// The first block of game flags.
    FlagsBlock = 6,
}

impl SaveSection {
    /// The sections in id order.
    const ALL: [Self; SECTION_COUNT as usize] = [
        Self::End,
        Self::Version,
        Self::File,
        Self::PlayTime,
        Self::Collectibles,
        Self::Minigames,
        Self::FlagsBlock,
    ];

    /// The section with this id; `None` for 7 and up.
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.get(usize::from(id)).copied()
    }

    /// The bytes of the section's data (the length column of the original's table).
    #[doc(alias = "func_80800000_glgamedata")]
    #[doc(alias = "glsavegame_entrypoint_5")]
    pub fn len<W: ProgressState + SaveProviders>(self, world: &mut W) -> usize {
        match self {
            Self::End => 0,
            Self::Version => VERSION_LEN,
            Self::File => FILE_LEN,
            Self::PlayTime => PlayTime::SAVE_LEN,
            Self::Collectibles => world.collectibles_save_len(),
            Self::Minigames => world.minigames_save_len(),
            Self::FlagsBlock => GameFlags::first_block_len(),
        }
    }

    /// Hands the section's data to its provider (the read column; the version, the file number and the end have none).
    pub fn read<W: ProgressState + SaveProviders>(self, world: &mut W, data: &[u8]) {
        match self {
            Self::End | Self::Version | Self::File => {}
            Self::PlayTime => world.progress_mut().play_time.read_save(data),
            Self::Collectibles => world.collectibles_save_read(data),
            Self::Minigames => world.minigames_save_read(data),
            Self::FlagsBlock => world.progress_mut().flags.load_first_block(data),
        }
    }

    /// Lets the section's provider write its data (the write column; the end has none).
    #[doc(alias = "func_80800008_glgamedata")]
    #[doc(alias = "glsavegame_entrypoint_6")]
    pub fn write<W: ProgressState + SaveProviders>(self, world: &mut W, data: &mut [u8]) {
        match self {
            Self::End => {}
            Self::Version => data[0] = VERSION,
            Self::File => {
                let file = world.progress().save_slots.current_file;
                data[0] = file.map_or(0, |file| file.0.wrapping_add(1));
            }
            Self::PlayTime => {
                let data: &mut [u8; PlayTime::SAVE_LEN] = data
                    .try_into()
                    .expect("the play time's section has its length");
                world.progress().play_time.write_save(data);
            }
            Self::Collectibles => world.collectibles_save_write(data),
            Self::Minigames => world.minigames_save_write(data),
            Self::FlagsBlock => world.progress().flags.store_first_block(data),
        }
    }
}

/// The result of [`validate`] (the original's 0, 1 and 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageCheck {
    /// Magic, ids and lengths are right.
    Valid,
    /// A section's length differs from its provider's (the original answers 1; the slot loader accepts it).
    LengthMismatch,
    /// No magic word, or an unknown section id (the original answers 2).
    Malformed,
}

/// The bytes of an image without checking: the sum of the magic and every section with its header
/// (`glgamedata_entrypoint_0`; the result is unused by the original's callers).
#[doc(alias = "glgamedata_entrypoint_0")]
pub fn image_len<W: ProgressState + SaveProviders>(world: &mut W) -> usize {
    SaveSection::ALL
        .into_iter()
        .map(|section| section.len(world) + HEADER_LEN)
        .sum::<usize>()
        + FIRST_SECTION
}

/// Appends a section, header and data, at `offset` and answers the offset behind it (`func_80800098_glgamedata`).
fn write_section<W: ProgressState + SaveProviders>(
    world: &mut W,
    image: &mut SlotImage,
    offset: usize,
    section: SaveSection,
) -> usize {
    let len = section.len(world);
    let data = offset + HEADER_LEN;
    image[offset] = section as u8;
    image[offset + 1] = len as u8;
    section.write(world, &mut image[data..data + len]);
    data + len
}

/// Builds the image of the running game: clears it, writes the magic, every section from the version to the flags block, the end
/// section, and the checksum (`glgamedata_entrypoint_1`, `func_80800084_glgamedata`, `func_80800098_glgamedata`).
///
/// # Panics
///
/// When the providers' sections do not fit the image (the original writes past its buffer).
#[doc(alias = "glgamedata_entrypoint_1")]
#[doc(alias = "func_80800084_glgamedata")]
#[doc(alias = "func_80800098_glgamedata")]
pub fn build_image<W: ProgressState + SaveProviders>(world: &mut W, image: &mut SlotImage) {
    clear_image(image);
    image[..FIRST_SECTION].copy_from_slice(&MAGIC);
    let mut offset = FIRST_SECTION;
    for section in &SaveSection::ALL[1..] {
        offset = write_section(world, image, offset, *section);
    }
    write_section(world, image, offset, SaveSection::End);
    write_checksum(image);
}

/// Hands every section of the image to its provider, up to the end section (`glgamedata_entrypoint_2`, `func_808001F0_glgamedata`,
/// `func_808001E4_glgamedata`). The image is not validated first, as the original.
///
/// # Panics
///
/// "save section beyond the provider table" for a section id of 7 or more; "save image without end" when the chain of sections
/// leaves the image. Both are glitch candidates: the original reads beside the table, or beyond its buffer.
#[doc(alias = "glgamedata_entrypoint_2")]
#[doc(alias = "func_808001E4_glgamedata")]
#[doc(alias = "func_808001F0_glgamedata")]
pub fn apply_image<W: ProgressState + SaveProviders>(world: &mut W, image: &SlotImage) {
    let mut offset = FIRST_SECTION;
    loop {
        let header = image
            .get(offset..offset + HEADER_LEN)
            .expect("save image without end");
        let section =
            SaveSection::from_id(header[0]).expect("save section beyond the provider table");
        let start = offset + HEADER_LEN;
        let end = start + usize::from(header[1]);
        section.read(
            world,
            image.get(start..end).expect("save image without end"),
        );
        offset = end;
        if section == SaveSection::End {
            return;
        }
    }
}

/// Whether the image starts with the magic word (`func_808002CC_glgamedata`).
#[doc(alias = "func_808002CC_glgamedata")]
pub fn has_magic(image: &SlotImage) -> bool {
    image[..FIRST_SECTION] == MAGIC
}

/// Finds the section with this id: the offset of its data and its length (`glgamedata_entrypoint_3`). The search stops after the
/// end section, so only the end section's own id finds it.
///
/// # Panics
///
/// "save image without end" when the chain of sections leaves the image.
#[doc(alias = "glgamedata_entrypoint_3")]
pub fn find_section(image: &SlotImage, id: u8) -> Option<(usize, usize)> {
    if !has_magic(image) {
        return None;
    }
    let mut offset = FIRST_SECTION;
    loop {
        let header = image
            .get(offset..offset + HEADER_LEN)
            .expect("save image without end");
        let (found, len) = (header[0], usize::from(header[1]));
        offset += HEADER_LEN;
        if found == id {
            return Some((offset, len));
        }
        if found == 0 {
            return None;
        }
        offset += len;
    }
}

/// Whether the version section holds the current version byte (`glgamedata_entrypoint_4`).
///
/// # Panics
///
/// As [`find_section`].
#[doc(alias = "glgamedata_entrypoint_4")]
pub fn version_matches(image: &SlotImage) -> bool {
    find_section(image, SaveSection::Version as u8)
        .is_some_and(|(offset, _)| image[offset] == VERSION)
}

/// Checks the image's structure: the magic, every section's id and its length against the provider's (`glgamedata_entrypoint_5`).
///
/// # Panics
///
/// "save image without end" when the chain of sections leaves the image.
#[doc(alias = "glgamedata_entrypoint_5")]
pub fn validate<W: ProgressState + SaveProviders>(world: &mut W, image: &SlotImage) -> ImageCheck {
    if !has_magic(image) {
        return ImageCheck::Malformed;
    }
    let mut offset = FIRST_SECTION;
    loop {
        let header = image
            .get(offset..offset + HEADER_LEN)
            .expect("save image without end");
        let Some(section) = SaveSection::from_id(header[0]) else {
            return ImageCheck::Malformed;
        };
        if section.len(world) != usize::from(header[1]) {
            return ImageCheck::LengthMismatch;
        }
        offset += usize::from(header[1]) + HEADER_LEN;
        if section == SaveSection::End {
            return ImageCheck::Valid;
        }
    }
}

/// Clears the image to zero (`glgamedata_entrypoint_6`).
#[doc(alias = "glgamedata_entrypoint_6")]
pub fn clear_image(image: &mut SlotImage) {
    *image = [0; 0x1C0];
}

#[cfg(test)]
mod tests {
    use super::super::save_checksum::checksum_matches;
    use super::super::save_slots::test_support::World;
    use super::super::save_store::SaveFile;
    use super::*;

    fn built(world: &mut World) -> SlotImage {
        let mut image = [0xEEu8; 0x1C0];
        build_image(world, &mut image);
        image
    }

    #[test]
    fn the_image_has_the_magic_the_sections_in_order_and_a_checksum() {
        let mut world = World::new();
        world.progress.save_slots.current_file = Some(SaveFile(1));
        world.collectibles = [1, 2, 3, 4, 5, 6];
        world.minigames = [7, 8, 9, 10];
        let image = built(&mut world);
        assert_eq!(&image[..4], b"KHJC");
        // id, length, data of each section.
        assert_eq!(image[4..9], [1, 2, 0x1E, 0, 2]);
        assert_eq!(image[8..10], [2, 1]);
        assert!(checksum_matches(&image));
        assert_eq!(validate(&mut world, &image), ImageCheck::Valid);
        assert!(has_magic(&image) && version_matches(&image));
    }

    #[test]
    fn the_sections_lie_end_to_end() {
        let mut world = World::new();
        world.progress.save_slots.current_file = Some(SaveFile(2));
        world.collectibles = [1, 2, 3, 4, 5, 6];
        world.minigames = [7, 8, 9, 10];
        let image = built(&mut world);
        let lens = [(1, 2), (2, 1), (3, 0x1C), (4, 6), (5, 4), (6, 176)];
        let mut offset = 4;
        for (id, len) in lens {
            assert_eq!(image[offset], id);
            assert_eq!(image[offset + 1], len);
            assert_eq!(
                find_section(&image, id),
                Some((offset + 2, usize::from(len)))
            );
            offset += 2 + usize::from(len);
        }
        assert_eq!(image[offset..offset + 2], [0, 0]);
        assert_eq!(find_section(&image, 0), Some((offset + 2, 0)));
        // The file section holds the file number plus one; the collectibles' data is the provider's.
        let (file, _) = find_section(&image, 2).unwrap();
        assert_eq!(image[file], 3);
        let (collectibles, _) = find_section(&image, 4).unwrap();
        assert_eq!(image[collectibles..collectibles + 6], [1, 2, 3, 4, 5, 6]);
        let (minigames, _) = find_section(&image, 5).unwrap();
        assert_eq!(image[minigames..minigames + 4], [7, 8, 9, 10]);
        assert_eq!(find_section(&image, 7), None);
    }

    #[test]
    fn an_image_built_outside_a_save_has_file_number_zero() {
        let mut world = World::new();
        let image = built(&mut world);
        let (file, _) = find_section(&image, 2).unwrap();
        assert_eq!(image[file], 0);
    }

    #[test]
    fn what_a_build_writes_an_apply_restores() {
        let mut source = World::new();
        source.collectibles = [1, 2, 3, 4, 5, 6];
        source.minigames = [7, 8, 9, 10];
        source.progress.play_time.seconds[3] = 77.0;
        source.progress.flags.blocks[0].as_mut().unwrap()[5] = 0xA5;
        let image = built(&mut source);
        let mut target = World::new();
        apply_image(&mut target, &image);
        assert_eq!(target.collectibles, source.collectibles);
        assert_eq!(target.minigames, source.minigames);
        assert_eq!(target.progress.play_time, source.progress.play_time);
        assert_eq!(
            target.progress.flags.blocks[0],
            source.progress.flags.blocks[0]
        );
    }

    #[test]
    fn a_cleared_image_applies_nothing_and_has_no_magic() {
        let mut world = World::new();
        let mut image = built(&mut world);
        clear_image(&mut image);
        assert_eq!(image, [0; 0x1C0]);
        world.collectibles = [4; 6];
        apply_image(&mut world, &image);
        assert_eq!(world.collectibles, [4; 6]);
        assert!(!has_magic(&image));
        assert_eq!(find_section(&image, 1), None);
        assert!(!version_matches(&image));
        assert_eq!(validate(&mut world, &image), ImageCheck::Malformed);
    }

    #[test]
    fn a_wrong_version_byte_does_not_match() {
        let mut world = World::new();
        let mut image = built(&mut world);
        image[6] = 0x1D;
        assert!(!version_matches(&image));
    }

    #[test]
    fn a_wrong_length_is_a_mismatch_and_an_unknown_id_is_malformed() {
        let mut world = World::new();
        let mut image = built(&mut world);
        image[5] = 3;
        assert_eq!(validate(&mut world, &image), ImageCheck::LengthMismatch);
        image[5] = 2;
        image[4] = 7;
        assert_eq!(validate(&mut world, &image), ImageCheck::Malformed);
    }

    #[test]
    fn every_section_checks_its_own_length() {
        let mut world = World::new();
        let image = built(&mut world);
        for id in 1..7u8 {
            let mut image = image;
            let (offset, _) = find_section(&image, id).unwrap();
            image[offset - 1] += 1;
            assert_eq!(
                validate(&mut world, &image),
                ImageCheck::LengthMismatch,
                "{id}"
            );
        }
        let mut image = image;
        let (end, _) = find_section(&image, 0).unwrap();
        image[end - 1] = 1;
        assert_eq!(validate(&mut world, &image), ImageCheck::LengthMismatch);
    }

    #[test]
    fn the_total_length_is_the_magic_plus_every_section_with_its_header() {
        let mut world = World::new();
        assert_eq!(
            image_len(&mut world),
            4 + 7 * 2 + 2 + 1 + 0x1C + 6 + 4 + 176
        );
    }

    #[test]
    fn the_sections_are_found_by_their_ids() {
        for (id, section) in SaveSection::ALL.into_iter().enumerate() {
            assert_eq!(SaveSection::from_id(id as u8), Some(section));
            assert_eq!(section as usize, id);
        }
        assert_eq!(SaveSection::from_id(7), None);
    }

    #[test]
    #[should_panic(expected = "save section beyond the provider table")]
    fn an_apply_of_an_unknown_section_panics() {
        let mut world = World::new();
        let mut image = built(&mut world);
        image[4] = 7;
        apply_image(&mut world, &image);
    }

    #[test]
    #[should_panic(expected = "save image without end")]
    fn an_apply_of_a_chain_without_an_end_panics() {
        let mut image = [0u8; 0x1C0];
        image[..4].copy_from_slice(b"KHJC");
        for chunk in image[4..].chunks_exact_mut(2) {
            chunk.copy_from_slice(&[1, 0]);
        }
        apply_image(&mut World::new(), &image);
    }

    #[test]
    #[should_panic(expected = "save image without end")]
    fn a_search_through_a_chain_without_an_end_panics() {
        let mut image = [0u8; 0x1C0];
        image[..4].copy_from_slice(b"KHJC");
        for chunk in image[4..].chunks_exact_mut(2) {
            chunk.copy_from_slice(&[9, 0]);
        }
        find_section(&image, 3);
    }
}
