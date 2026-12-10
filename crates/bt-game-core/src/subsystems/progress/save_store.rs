//! `subsystems::progress::save_store`: the EEPROM's layout and its block operations (TU `gl/gamestore.c`, wave 4d unit `l4/saves`).
//!
//! The EEPROM holds two settings copies of 0x80 bytes, then four game slots of 0x1C0 bytes (three game files and one spare, see
//! [`super::save_slots`]). Every block ends in the checksum of [`super::save_checksum`]. This module reads a block and checks it,
//! writes it (only on an EEPROM of kind 2) and erases it; the statuses of the original (`s32`) are [`SaveError`].
//!
//! Ported here: the 12 originals of the TU.
//! - `func_80800030_glgamestore`, `func_80800038_glgamestore` → [`EepromBlock::offset`] (one layout, two cases).
//! - `func_80800000_glgamestore`, `func_8080006C_glgamestore` → [`read_block`].
//! - `glgamestore_entrypoint_0`, `_1` → [`read_slot`], [`read_settings`].
//! - `func_8080013C_glgamestore`, `_2`, `_3` → [`write_block`], [`write_slot`], [`write_settings`].
//! - `func_808001E0_glgamestore`, `_4`, `_5` → [`erase_block`], [`erase_slot`], [`erase_settings`].
//!
//! Equivalence decisions:
//! - **Pass-through arguments.** The original's `func_80800000_glgamestore`, `func_8080013C_glgamestore` and the erase entries call
//!   their helpers without arguments; the helpers use the registers the caller left (`a0` to `a2`). The port passes them.
//! - **The erase writes eight zero bytes** from the TU's `.bss` object `B_80800270_glgamestore`, which nothing writes. It is not
//!   gated by the EEPROM kind (as the original: only the write is).
//! - **No range checks** of slot and copy numbers, as the original: [`EepromBlock::offset`] is arithmetic. Only the callers keep
//!   them in range.

use super::global_settings::settings_version_matches;
use super::save_checksum::checksum_matches;

/// A game slot's image (the EEPROM's 0x1C0 bytes).
pub type SlotImage = [u8; 0x1C0];

/// A settings copy's image (the EEPROM's 0x80 bytes).
pub type SettingsImage = [u8; 0x80];

/// The original's status codes (the nonzero values its functions return).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// The EEPROM write failed.
    WriteFailed = 1,
    /// The EEPROM read failed, or a settings copy has the wrong version.
    ReadFailed = 2,
    /// The block's checksum does not match, or the slot's structure or version is wrong.
    Corrupt = 3,
}

/// An EEPROM slot (0 to 3): three game files and the spare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EepromSlot(pub u8);

/// A game file (0 to 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveFile(pub u8);

/// Where a block lies in the EEPROM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EepromBlock {
    /// One of the two settings copies.
    Settings(u8),
    /// One of the four game slots.
    Slot(EepromSlot),
}

impl EepromBlock {
    /// The bytes of a settings copy.
    pub const SETTINGS_LEN: u32 = 0x80;
    /// The bytes of a game slot.
    pub const SLOT_LEN: u32 = 0x1C0;
    /// The copies before the first slot.
    const SETTINGS_COPIES: u32 = 2;

    /// The block's offset in the EEPROM (`func_80800030_glgamestore` for a copy, `func_80800038_glgamestore` for a slot: the
    /// slots start behind the two copies).
    #[doc(alias = "func_80800030_glgamestore")]
    #[doc(alias = "func_80800038_glgamestore")]
    pub fn offset(self) -> u32 {
        match self {
            Self::Settings(copy) => u32::from(copy) * Self::SETTINGS_LEN,
            Self::Slot(slot) => {
                Self::SETTINGS_COPIES * Self::SETTINGS_LEN + u32::from(slot.0) * Self::SLOT_LEN
            }
        }
    }
}

/// The EEPROM (`bt_platform::storage`, not yet ported; wave 4d's plan demands these three methods, Q-4dL4-18).
pub trait StorageWorld {
    /// Reads `buf.len()` bytes at `offset` (`_gleeprom_entrypoint_2`); `true` when the read failed.
    fn eeprom_read(&mut self, offset: u32, buf: &mut [u8]) -> bool;
    /// Writes `buf` at `offset` (`_gleeprom_entrypoint_1`); `true` when the write failed.
    fn eeprom_write(&mut self, offset: u32, buf: &[u8]) -> bool;
    /// The kind of EEPROM (`D_80079D70[0x7B]`): 2 for the one games can write.
    fn eeprom_kind(&mut self) -> u8;
}

/// The EEPROM kind whose blocks the game writes.
const WRITABLE_KIND: u8 = 2;

/// The bytes the erase writes.
const ERASED: [u8; 8] = [0; 8];

/// Reads a block into `buf` and checks its checksum (`func_8080006C_glgamestore`, `func_80800000_glgamestore`).
///
/// # Errors
///
/// [`SaveError::ReadFailed`] when the EEPROM read fails, [`SaveError::Corrupt`] when the checksum does not match.
#[doc(alias = "func_80800000_glgamestore")]
#[doc(alias = "func_8080006C_glgamestore")]
pub fn read_block<W: StorageWorld>(
    world: &mut W,
    block: EepromBlock,
    buf: &mut [u8],
) -> Result<(), SaveError> {
    if world.eeprom_read(block.offset(), buf) {
        return Err(SaveError::ReadFailed);
    }
    if checksum_matches(buf) {
        Ok(())
    } else {
        Err(SaveError::Corrupt)
    }
}

/// Reads a game slot (`glgamestore_entrypoint_0`).
///
/// # Errors
///
/// As [`read_block`].
#[doc(alias = "glgamestore_entrypoint_0")]
pub fn read_slot<W: StorageWorld>(
    world: &mut W,
    slot: EepromSlot,
    image: &mut SlotImage,
) -> Result<(), SaveError> {
    read_block(world, EepromBlock::Slot(slot), image)
}

/// Reads a settings copy; a copy of the wrong version counts as a failed read (`glgamestore_entrypoint_1`).
///
/// # Errors
///
/// As [`read_block`], and [`SaveError::ReadFailed`] for a wrong version byte.
#[doc(alias = "glgamestore_entrypoint_1")]
pub fn read_settings<W: StorageWorld>(
    world: &mut W,
    copy: u8,
    image: &mut SettingsImage,
) -> Result<(), SaveError> {
    read_block(world, EepromBlock::Settings(copy), image)?;
    if settings_version_matches(image) {
        Ok(())
    } else {
        Err(SaveError::ReadFailed)
    }
}

/// Writes a block; nothing happens on an EEPROM that is not of the writable kind (`func_8080013C_glgamestore`).
///
/// # Errors
///
/// [`SaveError::WriteFailed`] when the EEPROM write fails.
#[doc(alias = "func_8080013C_glgamestore")]
pub fn write_block<W: StorageWorld>(
    world: &mut W,
    block: EepromBlock,
    image: &[u8],
) -> Result<(), SaveError> {
    if world.eeprom_kind() == WRITABLE_KIND && world.eeprom_write(block.offset(), image) {
        return Err(SaveError::WriteFailed);
    }
    Ok(())
}

/// Writes a game slot (`glgamestore_entrypoint_2`).
///
/// # Errors
///
/// As [`write_block`].
#[doc(alias = "glgamestore_entrypoint_2")]
pub fn write_slot<W: StorageWorld>(
    world: &mut W,
    slot: EepromSlot,
    image: &SlotImage,
) -> Result<(), SaveError> {
    write_block(world, EepromBlock::Slot(slot), image)
}

/// Writes a settings copy (`glgamestore_entrypoint_3`).
///
/// # Errors
///
/// As [`write_block`].
#[doc(alias = "glgamestore_entrypoint_3")]
pub fn write_settings<W: StorageWorld>(
    world: &mut W,
    copy: u8,
    image: &SettingsImage,
) -> Result<(), SaveError> {
    write_block(world, EepromBlock::Settings(copy), image)
}

/// Erases a block by writing eight zero bytes at its start, whatever the EEPROM's kind (`func_808001E0_glgamestore`).
///
/// # Errors
///
/// [`SaveError::WriteFailed`] when the EEPROM write fails.
#[doc(alias = "func_808001E0_glgamestore")]
pub fn erase_block<W: StorageWorld>(world: &mut W, block: EepromBlock) -> Result<(), SaveError> {
    if world.eeprom_write(block.offset(), &ERASED) {
        Err(SaveError::WriteFailed)
    } else {
        Ok(())
    }
}

/// Erases a game slot (`glgamestore_entrypoint_4`).
///
/// # Errors
///
/// As [`erase_block`].
#[doc(alias = "glgamestore_entrypoint_4")]
pub fn erase_slot<W: StorageWorld>(world: &mut W, slot: EepromSlot) -> Result<(), SaveError> {
    erase_block(world, EepromBlock::Slot(slot))
}

/// Erases a settings copy (`glgamestore_entrypoint_5`).
///
/// # Errors
///
/// As [`erase_block`].
#[doc(alias = "glgamestore_entrypoint_5")]
pub fn erase_settings<W: StorageWorld>(world: &mut W, copy: u8) -> Result<(), SaveError> {
    erase_block(world, EepromBlock::Settings(copy))
}

/// Runs `attempt` until it succeeds, at most [`TRIES`] times, and answers the last result (the original's three-try loops of
/// `func_80800020_glsavegame`, `func_808002E0_glsavegame`, `func_8080036C_glsavegame` and the settings' counterparts).
pub(super) fn with_retries(
    mut attempt: impl FnMut() -> Result<(), SaveError>,
) -> Result<(), SaveError> {
    let mut result = attempt();
    for _ in 1..TRIES {
        if result.is_ok() {
            break;
        }
        result = attempt();
    }
    result
}

/// The tries of every read, write and erase of the save code.
const TRIES: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::progress::save_checksum::write_checksum;

    /// An EEPROM of 0x800 bytes that logs its calls and can fail a number of them.
    #[derive(Default)]
    struct Eeprom {
        bytes: Vec<u8>,
        kind: u8,
        fail_next: usize,
        reads: Vec<(u32, usize)>,
        writes: Vec<(u32, Vec<u8>)>,
    }

    impl Eeprom {
        fn new(kind: u8) -> Self {
            Self {
                bytes: vec![0; 0x800],
                kind,
                ..Self::default()
            }
        }

        fn fails(&mut self) -> bool {
            let fail = self.fail_next > 0;
            self.fail_next = self.fail_next.saturating_sub(1);
            fail
        }
    }

    impl StorageWorld for Eeprom {
        fn eeprom_read(&mut self, offset: u32, buf: &mut [u8]) -> bool {
            self.reads.push((offset, buf.len()));
            if self.fails() {
                return true;
            }
            let start = offset as usize;
            buf.copy_from_slice(&self.bytes[start..start + buf.len()]);
            false
        }

        fn eeprom_write(&mut self, offset: u32, buf: &[u8]) -> bool {
            self.writes.push((offset, buf.to_vec()));
            if self.fails() {
                return true;
            }
            let start = offset as usize;
            self.bytes[start..start + buf.len()].copy_from_slice(buf);
            false
        }

        fn eeprom_kind(&mut self) -> u8 {
            self.kind
        }
    }

    #[test]
    fn the_blocks_lie_where_the_layout_puts_them() {
        assert_eq!(EepromBlock::Settings(0).offset(), 0);
        assert_eq!(EepromBlock::Settings(1).offset(), 0x80);
        assert_eq!(EepromBlock::Slot(EepromSlot(0)).offset(), 0x100);
        assert_eq!(EepromBlock::Slot(EepromSlot(1)).offset(), 0x2C0);
        assert_eq!(EepromBlock::Slot(EepromSlot(3)).offset(), 0x100 + 3 * 0x1C0);
    }

    #[test]
    fn the_status_codes_are_the_originals() {
        assert_eq!(SaveError::WriteFailed as i32, 1);
        assert_eq!(SaveError::ReadFailed as i32, 2);
        assert_eq!(SaveError::Corrupt as i32, 3);
    }

    #[test]
    fn a_read_block_with_a_good_checksum_is_accepted() {
        let mut eeprom = Eeprom::new(2);
        let mut image = [7u8; 0x1C0];
        write_checksum(&mut image);
        eeprom.bytes[0x2C0..0x480].copy_from_slice(&image);
        let mut read = [0u8; 0x1C0];
        assert_eq!(read_slot(&mut eeprom, EepromSlot(1), &mut read), Ok(()));
        assert_eq!(read, image);
        assert_eq!(eeprom.reads, [(0x2C0, 0x1C0)]);
    }

    #[test]
    fn a_failed_read_is_a_read_error_and_a_wrong_checksum_is_corrupt() {
        let mut eeprom = Eeprom::new(2);
        eeprom.fail_next = 1;
        let mut read = [0u8; 0x1C0];
        assert_eq!(
            read_slot(&mut eeprom, EepromSlot(0), &mut read),
            Err(SaveError::ReadFailed)
        );
        assert_eq!(
            read_slot(&mut eeprom, EepromSlot(0), &mut read),
            Err(SaveError::Corrupt)
        );
    }

    #[test]
    fn a_settings_copy_needs_the_version_byte_too() {
        let mut eeprom = Eeprom::new(2);
        let mut image = [0u8; 0x80];
        write_checksum(&mut image);
        eeprom.bytes[..0x80].copy_from_slice(&image);
        let mut read = [0u8; 0x80];
        assert_eq!(
            read_settings(&mut eeprom, 0, &mut read),
            Err(SaveError::ReadFailed)
        );
        image[0] = 8;
        write_checksum(&mut image);
        eeprom.bytes[..0x80].copy_from_slice(&image);
        assert_eq!(read_settings(&mut eeprom, 0, &mut read), Ok(()));
    }

    #[test]
    fn a_write_happens_only_on_the_writable_kind() {
        let image = [1u8; 0x80];
        let mut other = Eeprom::new(1);
        assert_eq!(write_settings(&mut other, 1, &image), Ok(()));
        assert!(other.writes.is_empty());
        let mut writable = Eeprom::new(2);
        assert_eq!(write_settings(&mut writable, 1, &image), Ok(()));
        assert_eq!(writable.writes, [(0x80, image.to_vec())]);
        writable.fail_next = 1;
        assert_eq!(
            write_settings(&mut writable, 1, &image),
            Err(SaveError::WriteFailed)
        );
    }

    #[test]
    fn the_erase_writes_eight_zero_bytes_on_every_kind() {
        let mut eeprom = Eeprom::new(1);
        assert_eq!(erase_slot(&mut eeprom, EepromSlot(2)), Ok(()));
        assert_eq!(erase_settings(&mut eeprom, 1), Ok(()));
        assert_eq!(eeprom.writes, [(0x480, vec![0; 8]), (0x80, vec![0; 8])]);
        eeprom.fail_next = 1;
        assert_eq!(erase_settings(&mut eeprom, 0), Err(SaveError::WriteFailed));
    }

    #[test]
    fn retries_stop_at_the_first_success_or_after_three_tries() {
        let mut calls = 0;
        let result = with_retries(|| {
            calls += 1;
            if calls < 3 {
                Err(SaveError::ReadFailed)
            } else {
                Ok(())
            }
        });
        assert_eq!((result, calls), (Ok(()), 3));
        let mut calls = 0;
        let result = with_retries(|| {
            calls += 1;
            Err(SaveError::Corrupt)
        });
        assert_eq!((result, calls), (Err(SaveError::Corrupt), 3));
        let mut calls = 0;
        assert_eq!(
            with_retries(|| {
                calls += 1;
                Ok(())
            }),
            Ok(())
        );
        assert_eq!(calls, 1);
    }
}
