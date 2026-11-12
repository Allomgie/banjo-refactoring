//! ROM identification (R-1.2, R-1.4). The anti-tamper checks become plain
//! verification; the results the game uses are computed (R-1.8).
//!
//! Ported from `core1/crc.c`, the anti-tamper parts of `overlays/gl/dbDll.c`
//! (entry points 1 and 2), `overlays/gl/eeprom.c` (entry point 0) and
//! `overlays/gl/reflight.c`: 8 functions, of which 7 are ported and one, the
//! check that hangs the game, is dropped (see below). The key stream and the
//! decryption of `dbDll.c` are in [`crate::crypt`]. The SHA-1 identification of
//! the ROM (R-1.2) is not part of this unit.
//!
//! # What the unit ports
//!
//! * **The code checksum** (`core1/crc.c`, [`CodeCrcCheck`]). The original
//!   checksums eight regions of its own machine code, one word per call, with
//!   Rare's two accumulators, and compares each with the pair of values that
//!   the ROM compressor stores in the `build_data` block of the ROM. The port
//!   keeps the algorithm and the state machine word for word
//!   ([`CodeCrcCheck::restart`], [`CodeCrcCheck::select_region`] and
//!   [`CodeCrcCheck::advance`]), but reads the code from the user's ROM
//!   instead of from RAM: [`CrcSource`] hands out the word at a RAM address,
//!   and [`LoadedCode`] does so from core1 and core2 inflated out of the
//!   cartridge image, as the game loads them to their link addresses. Where
//!   the code lies, [`CODE_REGIONS`] and [`CODE_SEGMENTS`], is layout
//!   knowledge of the supported version (D-21, R-1.1), a code constant. The expected values are not in the port: they
//!   are read from the ROM's `build_data`. [`check_code_regions`] runs the
//!   machine over all regions and is the "plain verification" of the module.
//! * **The tamper values** the game uses (`gleeprom_entrypoint_0`,
//!   `glreflight_entrypoint_0`), and the flags that `gldbDll` derives from them
//!   (`gldbDll_entrypoint_2`, `gldbDll_entrypoint_1`): [`TamperInputs`] and the
//!   functions beside it. They are XORs of three words that the original takes
//!   from the stack of two of its threads (see below); the flags
//!   `0x648..` are read by game code (the Game Select cursor, ARCHITECTURE
//!   §4.9), so they are computed, not dropped.
//!
//! The original names of the ported items are `#[doc(alias)]`.
//!
//! # The checks that are dropped (D-21)
//!
//! The checks no longer run during play, and what the original does when one
//! fails is not ported, not even as dead code. With the supported ROM every
//! check passes, so a player of an unmodified game sees no difference. Each is
//! also a row of DEVIATIONS §3.
//!
//! | Check | Original | What it does on failure |
//! |---|---|---|
//! | `do_crc_check` (`core1/crc.c`), called by the main loop of `core1/1E29B60.c` | one step of the code checksum per call (`advance_crc_check`), keeping the result in the flag `crc_good` | the game hangs in an endless loop |
//!
//! The state of that check (`crc_good`) is not modelled; nothing but
//! `do_crc_check` reads it. [`CodeCrcCheck`] keeps the machine, which is the
//! checksum itself and is exercised by [`check_code_regions`] and the oracle;
//! nothing calls it during play.
//!
//! The thread of the hand-written unit `core1/1E35920` that compares two words
//! of RAM with two instruction words and keeps the result in one byte, and the
//! callers of the tamper values in other overlays (`ch/nests`,
//! `gc/collectDll`, `su/jiggy`) are not part of this unit; their penalty
//! effects are for the modules that hold them.
//!
//! # Where the tamper words come from (A, Q-10)
//!
//! The three words of [`TamperInputs`] are not set by any C source:
//!
//! * `D_8007DB54` and `D_8007DB50` (the `gleeprom` function reads
//!   `D_8007DA60 + 0xF0`, which is the second) are the two stack slots at
//!   `0x1C` and `0x18` above the stack pointer of the thread entry
//!   `func_8001DE64` of `core1/1E35920`. That function loads the words at
//!   RAM `0x802FB1F4` and `0x802FE1C0` into them, XORs both with the
//!   words it expects (they decode as two `sw` instructions) and keeps the
//!   result in one byte.
//!   The thread then calls its main loop (`func_8001DEE8`), which never
//!   returns and keeps its own frame below, so the two slots stay as they
//!   are.
//! * `D_80079D70 + 0x1EC` is the slot `0x14` below the top of the stack of
//!   the joy thread, which holds the local `eeprom_type` of the thread entry
//!   `func_800166DC` (the result of `osEepromProbe`: 1 for 4 Kbit, 2 for
//!   16 Kbit).
//!
//! The port cannot read RAM of a running console. What lies at those two
//! addresses is not worked out (the addresses are far above the statically
//! linked code), so the words are inputs of [`TamperInputs`], and
//! [`TamperInputs::SUPPORTED_ROM`] is the temporary constant `TODO(Q-10)`
//! (R-1.8) with the values of a clean game. They are listed in DEVIATIONS §3.
//!
//! # Equivalence decisions
//!
//! * **Reads of RAM become reads of the loaded code.** `advance_crc_check` reads
//!   `*next_crc_word` from RAM, or from the ROM through `rom_read_word` when
//!   `in_rom` is set. No region has `in_rom` set; the port keeps the flag and
//!   the branch ([`CrcSource::code_word`]). `rom_read_word` of the build data
//!   is [`CrcSource::build_data_word`]; the original's function is a PI bus
//!   access, and the port has no bus.
//! * **`crc_entries` is a code constant.** The table is initialised data in the
//!   C (R-1.10), and it holds link addresses. D-21 makes the places of the
//!   checksummed code layout knowledge of the supported ROM, so the table is
//!   [`CODE_REGIONS`].
//! * **The checksum words are `u32`.** The original keeps them as `s32`
//!   globals and does the arithmetic in `u32` locals; the bits are the same.
//! * **`byte_count` is decremented by four with wrapping,** as the
//!   original's `u32` does; a count that is not a multiple of four would run
//!   on, as it does there. The ROM compressor writes multiples of four.
//! * **The signed shifts of `gldbDll_entrypoint_1`.** The original shifts the
//!   masked byte of a signed word right, so a top byte of 0x80 or more gives a
//!   negative flag number. The port does the same arithmetic on `i32`, so the
//!   flag numbers of a tampered word come out as they do there.
//! * **`gldbDll_entrypoint_1` has no `return`.** The C declares `int` and
//!   returns nothing; the callers ignore the value (`core2/1EB3750.c`
//!   declares the function `void`), so the port returns the flags it sets.
//! * **Flags instead of calls.** The two flag functions return the flag
//!   writes the original makes through `func_800DA3B8` and `func_800DA544` (the
//!   global flag store, `core2/1EB3750.c`): the caller applies them in order.
//! * **The ranges in the comments of `dbDll.c` are wrong.** The code writes
//!   the bits 0..8 to `0x648..0x64F`, 8..16 to `0x660..0x667`, 16..24 to
//!   `0x680..0x687` and 24..32 to `0x698..0x69F` (`bit + 0x648`, `bit + 0x658`,
//!   `bit + 0x670`, `bit + 0x680`); its comment and the mapping say `0x688..0x68F` and
//!   `0x6A0..0x6A7` for the last two. The port follows the code.
//!
//! # Findings
//!
//! See `reports/porting/bt_rom/verify.md`.

use crate::compression::{InflateFailure, NO_LIMIT, inflate};
use crate::tables::{
    CORE1_COMPRESSED_ROM_END, CORE1_COMPRESSED_ROM_START, CORE2_COMPRESSED_ROM_END,
    CORE2_COMPRESSED_ROM_START,
};

/// Bytes of one entry of the `build_data` block: the two checksums and the
/// number of bytes (`CrcValues`).
const BUILD_DATA_ENTRY_CRC1: u32 = 0;
const BUILD_DATA_ENTRY_CRC2: u32 = 4;
const BUILD_DATA_ENTRY_BYTE_COUNT: u32 = 8;

/// The ROM offset of the `build_data` block in the supported ROM
/// (`build_data_ROM_START`; layout knowledge, D-21).
pub const BUILD_DATA_ROM_OFFSET: u32 = 0x50F0;

/// One region of code that the original checksums.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeRegion {
    /// The RAM address the checksum starts at (a function of the game).
    pub address: u32,
    /// The index of the region's entry in the build data, in words
    /// (`rom_word_offset`).
    pub build_data_word: u8,
    /// Whether the code is read from the ROM instead of from RAM.
    pub in_rom: bool,
}

/// The number of regions (`ARRLEN(crc_entries)`); also the region index that
/// means "finished".
pub const REGION_COUNT: usize = 8;

/// The eight checksummed regions of the supported ROM, in the original's
/// order (`crc_entries`): the functions at these RAM addresses of core1 and
/// core2 start them, and the number of bytes comes from the build data.
#[doc(alias = "crc_entries")]
pub const CODE_REGIONS: [CodeRegion; REGION_COUNT] = [
    CodeRegion {
        address: 0x8001_E840,
        build_data_word: 9,
        in_rom: false,
    },
    CodeRegion {
        address: 0x8008_1E00,
        build_data_word: 12,
        in_rom: false,
    },
    CodeRegion {
        address: 0x800A_1364,
        build_data_word: 15,
        in_rom: false,
    },
    CodeRegion {
        address: 0x8009_65D4,
        build_data_word: 18,
        in_rom: false,
    },
    CodeRegion {
        address: 0x8009_B7C0,
        build_data_word: 21,
        in_rom: false,
    },
    CodeRegion {
        address: 0x8001_C1C0,
        build_data_word: 24,
        in_rom: false,
    },
    CodeRegion {
        address: 0x800C_FA90,
        build_data_word: 27,
        in_rom: false,
    },
    CodeRegion {
        address: 0x800D_1510,
        build_data_word: 30,
        in_rom: false,
    },
];

/// A segment of code: stored compressed in the ROM, inflated to a fixed RAM
/// address when the game loads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeSegment {
    /// The link address the segment is loaded to.
    pub ram_address: u32,
    /// The first byte of the compressed segment in the ROM.
    pub rom_start: u32,
    /// One past its last byte.
    pub rom_end: u32,
    /// The bytes it inflates to: its code, then its data.
    pub length: u32,
}

/// The code of the supported ROM: core1 and core2 (layout knowledge, D-21).
pub const CODE_SEGMENTS: [CodeSegment; 2] = [
    CodeSegment {
        ram_address: 0x8001_2030,
        rom_start: CORE1_COMPRESSED_ROM_START,
        rom_end: CORE1_COMPRESSED_ROM_END,
        length: 0x3_1350,
    },
    CodeSegment {
        ram_address: 0x8008_15C0,
        rom_start: CORE2_COMPRESSED_ROM_START,
        rom_end: CORE2_COMPRESSED_ROM_END,
        length: 0xA_5170,
    },
];

/// The segment holding a RAM address and the offset into it, `None` outside
/// the code segments.
fn segment_offset(ram_address: u32) -> Option<(usize, usize)> {
    CODE_SEGMENTS
        .iter()
        .enumerate()
        .find_map(|(index, segment)| {
            let delta = ram_address.checked_sub(segment.ram_address)?;
            (delta < segment.length).then_some((index, delta as usize))
        })
}

/// Where the checksum reads from: the code and the build data of the ROM.
pub trait CrcSource {
    /// The word of the checksummed code at `address`, as its four bytes in
    /// memory order (big-endian). With `in_rom` the address is a ROM
    /// address (`rom_read_word`), otherwise a RAM address.
    fn code_word(&self, address: u32, in_rom: bool) -> [u8; 4];

    /// The word at `offset` bytes into the build data (`rom_read_word` of
    /// `build_data_ROM_START + offset`).
    fn build_data_word(&self, offset: u32) -> u32;
}

/// Why the code of a cartridge image could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeLoadError {
    /// The image ends before the compressed segment does.
    TooShort { segment: usize },
    /// A stream of the segment does not inflate.
    Inflate {
        segment: usize,
        failure: InflateFailure,
    },
    /// The segment inflates to another length than the supported ROM's.
    Length { segment: usize, length: usize },
}

/// The code of a cartridge image as the game has it in RAM, the source of
/// the checksum: core1 and core2 inflated out of the image, and the image
/// itself for the build data.
#[derive(Debug, Clone)]
pub struct LoadedCode {
    rom: Vec<u8>,
    segments: [Vec<u8>; CODE_SEGMENTS.len()],
}

impl LoadedCode {
    /// Inflates the [`CODE_SEGMENTS`] of a cartridge image. Each segment is
    /// two streams, its code and then its data, stored one after the other;
    /// the data lands at the code's end rounded up to 16 bytes, as the boot
    /// code loads core1.
    ///
    /// # Errors
    ///
    /// If a segment lies past the end of `rom`, does not inflate, or does not
    /// have the length of the supported ROM's.
    pub fn from_rom(rom: Vec<u8>) -> Result<LoadedCode, CodeLoadError> {
        let mut segments: [Vec<u8>; CODE_SEGMENTS.len()] = Default::default();
        for (index, (segment, out)) in CODE_SEGMENTS.iter().zip(&mut segments).enumerate() {
            let stored = rom
                .get(segment.rom_start as usize..segment.rom_end as usize)
                .ok_or(CodeLoadError::TooShort { segment: index })?;
            let inflate = |stored: &[u8]| {
                inflate(stored, NO_LIMIT).map_err(|failure| CodeLoadError::Inflate {
                    segment: index,
                    failure,
                })
            };
            let code = inflate(stored)?;
            let data = inflate(&stored[code.input_len()..])?;
            *out = code.data().to_vec();
            out.resize(code.aligned_len(), 0);
            out.extend_from_slice(data.data());
            if out.len() != segment.length as usize {
                return Err(CodeLoadError::Length {
                    segment: index,
                    length: out.len(),
                });
            }
        }
        Ok(LoadedCode { rom, segments })
    }

    /// The byte of code at a RAM address, `None` outside [`CODE_SEGMENTS`].
    /// Mutable for a test that changes the code.
    pub fn byte_mut(&mut self, ram_address: u32) -> Option<&mut u8> {
        let (segment, offset) = segment_offset(ram_address)?;
        Some(&mut self.segments[segment][offset])
    }

    fn rom_word(&self, offset: u32) -> [u8; 4] {
        let at = offset as usize;
        let bytes = self.rom.get(at..at + 4).unwrap_or_else(|| {
            panic!(
                "ROM offset {offset:#x} is outside the ROM image of {} bytes",
                self.rom.len()
            )
        });
        [bytes[0], bytes[1], bytes[2], bytes[3]]
    }
}

impl CrcSource for LoadedCode {
    /// # Panics
    ///
    /// If a RAM address is outside [`CODE_SEGMENTS`] (or its word runs past
    /// the segment's end), or a ROM offset is outside the image.
    fn code_word(&self, address: u32, in_rom: bool) -> [u8; 4] {
        if in_rom {
            return self.rom_word(address);
        }
        let (segment, offset) = segment_offset(address)
            .unwrap_or_else(|| panic!("RAM address {address:#x} is outside the game's code"));
        let bytes = &self.segments[segment][offset..offset + 4];
        [bytes[0], bytes[1], bytes[2], bytes[3]]
    }

    fn build_data_word(&self, offset: u32) -> u32 {
        u32::from_be_bytes(self.rom_word(BUILD_DATA_ROM_OFFSET + offset))
    }
}

/// The incremental code checksum of `core1/crc.c`: one word of one region per
/// [`advance`](CodeCrcCheck::advance).
///
/// The fields are the globals of the original (`next_crc_word`,
/// `calculated_crc1`, `calculated_crc2`, `crc_bytes_remaining`,
/// `crc_symbol_index`). A zeroed state is the BSS before `init_crc_check`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CodeCrcCheck {
    /// The RAM (or ROM) address of the next word.
    pub next_word: u32,
    /// The first accumulator, a sum of the bytes.
    pub crc1: u32,
    /// The second accumulator, an XOR of shifted bytes.
    pub crc2: u32,
    /// Bytes of the region that are not summed yet.
    pub bytes_remaining: u32,
    /// The current region, `REGION_COUNT` when all are done.
    pub region: usize,
}

impl CodeCrcCheck {
    /// Starts at the first region (`init_crc_check`). The original also sets
    /// `crc_good`, the flag of the dropped check `do_crc_check`.
    #[doc(alias = "init_crc_check")]
    pub fn restart(&mut self, source: &impl CrcSource) {
        self.select_region(0, source);
    }

    /// Moves to a region and sets up its sums (`set_crc_entry`). The region
    /// `REGION_COUNT` is the end and leaves the sums alone.
    ///
    /// # Panics
    ///
    /// If `region` is larger than `REGION_COUNT`; the original would read
    /// beyond its table, and no caller passes such a value.
    #[doc(alias = "set_crc_entry")]
    pub fn select_region(&mut self, region: usize, source: &impl CrcSource) {
        self.region = region;
        if region != REGION_COUNT {
            let entry = CODE_REGIONS[region];
            self.next_word = entry.address;
            self.crc1 = 0;
            self.crc2 = 0;
            self.bytes_remaining = source.build_data_word(
                u32::from(entry.build_data_word) * 4 + BUILD_DATA_ENTRY_BYTE_COUNT,
            );
        }
    }

    /// Advances the checksum by one word, or compares the finished sums
    /// with the build data and moves on (`advance_crc_check`). Returns
    /// `false` on a mismatch, `true` otherwise (also when all regions are
    /// done).
    #[doc(alias = "advance_crc_check")]
    pub fn advance(&mut self, source: &impl CrcSource) -> bool {
        if self.region == REGION_COUNT {
            return true;
        }
        let entry = CODE_REGIONS[self.region];
        if self.bytes_remaining != 0 {
            let data = source.code_word(self.next_word, entry.in_rom);
            let mut crc1 = self.crc1;
            let mut crc2 = self.crc2;
            for byte in data {
                crc1 = crc1.wrapping_add(u32::from(byte));
                crc2 ^= u32::from(byte) << (crc1 & 0x17);
            }
            self.crc1 = crc1;
            self.crc2 = crc2;
            self.next_word = self.next_word.wrapping_add(4);
            self.bytes_remaining = self.bytes_remaining.wrapping_sub(4);
        } else {
            let base = u32::from(entry.build_data_word) * 4;
            let expected1 = source.build_data_word(base + BUILD_DATA_ENTRY_CRC1);
            let expected2 = source.build_data_word(base + BUILD_DATA_ENTRY_CRC2);
            if expected1 != self.crc1 {
                return false;
            }
            if expected2 != self.crc2 {
                return false;
            }
            self.select_region(self.region + 1, source);
        }
        true
    }
}

/// A region whose checksum differs from the build data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeMismatch {
    /// The index in [`CODE_REGIONS`].
    pub region: usize,
}

/// Runs the checksum over all regions and compares them with the build data:
/// the plain verification that replaces the per-frame check. Not an original
/// function; it loops `restart` and `advance` the way the main loop does, one
/// word per step, until the end.
pub fn check_code_regions(source: &impl CrcSource) -> Result<(), CodeMismatch> {
    let mut check = CodeCrcCheck::default();
    check.restart(source);
    while check.region != REGION_COUNT {
        let region = check.region;
        if !check.advance(source) {
            return Err(CodeMismatch { region });
        }
    }
    Ok(())
}

/// The XOR constant of `glreflight_entrypoint_0` (a literal of the C).
const REFLIGHT_TAMPER_KEY: u32 = 0xACC9_03EE;

/// The XOR constant of `gleeprom_entrypoint_0` (a literal of the C).
const EEPROM_TAMPER_KEY: u32 = 0xBD1F_0416;

/// The flag number that `gldbDll_entrypoint_1` adds the masked byte to.
const MARKER_FLAG_BASE: i32 = 0x9C4;

/// The anti-tamper value derived from the word `D_8007DB54`
/// (`glreflight_entrypoint_0`): `0x01C003FE` when the word is the clean
/// one. `ch/nests`, `gc/collectDll` and `su/jiggy` use it as a value, and
/// `gldbDll` copies its bits into game flags.
#[doc(alias = "glreflight_entrypoint_0")]
#[doc(alias = "_glreflight_entrypoint_0")]
pub fn reflight_tamper_value(reflight_word: u32) -> u32 {
    reflight_word ^ REFLIGHT_TAMPER_KEY
}

/// The anti-tamper value derived from the word at `D_8007DA60 + 0xF0`
/// (`gleeprom_entrypoint_0`): its top byte is `0x10` when the word is the
/// clean one. `ch/nests` gives a reward only for that top byte.
#[doc(alias = "gleeprom_entrypoint_0")]
#[doc(alias = "_gleeprom_entrypoint_0")]
pub fn eeprom_tamper_value(eeprom_word: u32) -> u32 {
    eeprom_word ^ EEPROM_TAMPER_KEY
}

/// A write to one game flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagWrite {
    /// The flag number.
    pub flag: u32,
    /// The value to store.
    pub value: bool,
}

/// The 32 flag writes of `gldbDll_entrypoint_2`, in the original's order,
/// from the three terms it combines: the word `probe` (the stack slot
/// `D_80079D70 + 0x1EC`), and the values of the two tamper functions.
///
/// Bit `b` of `probe | reflight | eeprom` goes to the flag `0x648 + b` for the
/// bits 0..8, `0x658 + b` for 8..16, `0x670 + b` for 16..24 and `0x680 + b`
/// for 24..32. The caller applies the writes in order to the global flag
/// store.
#[doc(alias = "gldbDll_entrypoint_2")]
#[doc(alias = "_gldbDll_entrypoint_2")]
pub fn tamper_flag_writes(probe: u32, reflight_value: u32, eeprom_value: u32) -> [FlagWrite; 32] {
    let tamper = (probe | reflight_value) | eeprom_value;
    let mut writes = [FlagWrite {
        flag: 0,
        value: false,
    }; 32];
    for (bit, write) in writes.iter_mut().enumerate() {
        let base = match bit {
            0..8 => 0x648,
            8..16 => 0x658,
            16..24 => 0x670,
            _ => 0x680,
        };
        *write = FlagWrite {
            flag: bit as u32 + base,
            value: (tamper >> bit) & 1 == 1,
        };
    }
    writes
}

/// The flag that `gldbDll_entrypoint_1` sets for byte `byte` (0 is the lowest)
/// of a tamper value: `0x9C4` plus the masked byte, where the byte is
/// shifted down arithmetically in a signed word, as the original does.
#[doc(alias = "gldbDll_entrypoint_1")]
#[doc(alias = "_gldbDll_entrypoint_1")]
pub fn tamper_marker_flag(tamper_value: u32, byte: u32) -> i32 {
    let shift = byte * 8;
    ((tamper_value as i32 & (0xFF << shift)) >> shift) + MARKER_FLAG_BASE
}

/// The eight flags `gldbDll_entrypoint_1` sets: the four bytes of the
/// `gleeprom` value from the lowest, then the four of the `glreflight`
/// value.
pub fn tamper_marker_flags(eeprom_value: u32, reflight_value: u32) -> [i32; 8] {
    let mut flags = [0; 8];
    for byte in 0..4 {
        flags[byte as usize] = tamper_marker_flag(eeprom_value, byte);
        flags[4 + byte as usize] = tamper_marker_flag(reflight_value, byte);
    }
    flags
}

/// The three words that the anti-tamper values are derived from (see the
/// module documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TamperInputs {
    /// `D_8007DB54`: the word at RAM `0x802FB1F4`, as the thread of
    /// `core1/1E35920` read it. The stick scale of the controller is derived
    /// from it too.
    pub reflight_word: u32,
    /// `D_8007DB50` (`D_8007DA60 + 0xF0`): the word at RAM `0x802FE1C0`.
    pub eeprom_word: u32,
    /// `D_80079D70 + 0x1EC`: the result of `osEepromProbe`.
    pub eeprom_probe: u32,
}

impl TamperInputs {
    /// The words of a clean game with the supported ROM and a 16 Kbit
    /// EEPROM. `TODO(Q-10)`: a temporary constant; the words are instruction
    /// words of the running game and the probe result of the console, whose
    /// source is not worked out (module documentation, DEVIATIONS §3).
    pub const SUPPORTED_ROM: TamperInputs = TamperInputs {
        reflight_word: 0xAD09_0010, // TODO(Q-10)
        eeprom_word: 0xAD17_0014,   // TODO(Q-10)
        eeprom_probe: 2,            // TODO(Q-10)
    };

    /// The value of `glreflight_entrypoint_0`.
    pub fn reflight_value(&self) -> u32 {
        reflight_tamper_value(self.reflight_word)
    }

    /// The value of `gleeprom_entrypoint_0`.
    pub fn eeprom_value(&self) -> u32 {
        eeprom_tamper_value(self.eeprom_word)
    }

    /// The flag writes of `gldbDll_entrypoint_2`.
    pub fn flag_writes(&self) -> [FlagWrite; 32] {
        tamper_flag_writes(
            self.eeprom_probe,
            self.reflight_value(),
            self.eeprom_value(),
        )
    }

    /// The flags of `gldbDll_entrypoint_1`.
    pub fn marker_flags(&self) -> [i32; 8] {
        tamper_marker_flags(self.eeprom_value(), self.reflight_value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_offsets_follow_the_segments() {
        assert_eq!(segment_offset(0x8001_2030), Some((0, 0)));
        assert_eq!(segment_offset(0x8001_2030 + 0x3_134C), Some((0, 0x3_134C)));
        assert_eq!(segment_offset(0x8001_2030 + 0x3_1350), None);
        assert_eq!(segment_offset(0x8008_15C0), Some((1, 0)));
        assert_eq!(segment_offset(0x8008_15C0 + 0xA_516C), Some((1, 0xA_516C)));
        assert_eq!(segment_offset(0x8008_15C0 + 0xA_5170), None);
        assert_eq!(segment_offset(0x8001_202C), None);
        assert_eq!(segment_offset(0x8030_0000), None);
    }

    #[test]
    fn every_region_starts_inside_the_code() {
        for region in CODE_REGIONS {
            assert!(segment_offset(region.address).is_some());
        }
    }

    #[test]
    fn a_short_image_is_refused() {
        assert_eq!(
            LoadedCode::from_rom(vec![0; 16]).unwrap_err(),
            CodeLoadError::TooShort { segment: 0 }
        );
    }

    /// A source with one word per address and a build data block.
    struct Words {
        code: Vec<u32>,
        build_data: Vec<u32>,
    }

    impl CrcSource for Words {
        fn code_word(&self, address: u32, _in_rom: bool) -> [u8; 4] {
            self.code[((address - CODE_REGIONS[0].address) / 4) as usize].to_be_bytes()
        }

        fn build_data_word(&self, offset: u32) -> u32 {
            self.build_data[(offset / 4) as usize]
        }
    }

    /// The sums of the C, written once more over a byte string.
    fn sums(bytes: &[u8]) -> (u32, u32) {
        let (mut crc1, mut crc2) = (0u32, 0u32);
        for byte in bytes {
            crc1 = crc1.wrapping_add(u32::from(*byte));
            crc2 ^= u32::from(*byte) << (crc1 & 0x17);
        }
        (crc1, crc2)
    }

    #[test]
    fn one_region_is_summed_and_compared() {
        let code: Vec<u32> = (0..6)
            .map(|i| 0x0102_0304u32.wrapping_mul(i + 3) ^ 0xF00D)
            .collect();
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_be_bytes()).collect();
        let (crc1, crc2) = sums(&bytes);
        let mut build_data = vec![0u32; 40];
        build_data[9] = crc1;
        build_data[10] = crc2;
        build_data[11] = bytes.len() as u32;
        let source = Words { code, build_data };

        let mut check = CodeCrcCheck::default();
        check.restart(&source);
        assert_eq!(check.region, 0);
        assert_eq!(check.next_word, CODE_REGIONS[0].address);
        assert_eq!(check.bytes_remaining, 24);
        for step in 0..6u32 {
            assert!(check.advance(&source));
            assert_eq!(check.bytes_remaining, 20 - 4 * step);
        }
        assert_eq!((check.crc1, check.crc2), (crc1, crc2));
        // The next step compares and selects region 1, whose block is empty.
        assert!(check.advance(&source));
        assert_eq!(check.region, 1);
        assert_eq!(check.bytes_remaining, 0);
        assert_eq!((check.crc1, check.crc2), (0, 0));
    }

    #[test]
    fn a_wrong_sum_is_a_mismatch_and_stays_on_the_region() {
        let mut build_data = vec![0u32; 40];
        build_data[9] = 1; // crc1 of region 0, but there are no bytes
        let source = Words {
            code: vec![],
            build_data,
        };
        let mut check = CodeCrcCheck::default();
        check.restart(&source);
        assert!(!check.advance(&source));
        assert_eq!(check.region, 0);
        // The second sum is compared after the first.
        let mut build_data = vec![0u32; 40];
        build_data[10] = 7;
        let source = Words {
            code: vec![],
            build_data,
        };
        let mut check = CodeCrcCheck::default();
        check.restart(&source);
        assert!(!check.advance(&source));
        assert_eq!(check_code_regions(&source), Err(CodeMismatch { region: 0 }));
    }

    #[test]
    fn the_end_region_always_passes() {
        let source = Words {
            code: vec![],
            build_data: vec![0; 40],
        };
        let mut check = CodeCrcCheck::default();
        check.select_region(REGION_COUNT, &source);
        check.crc1 = 5;
        assert!(check.advance(&source));
        assert_eq!(check.region, REGION_COUNT);
        assert_eq!(check.crc1, 5, "selecting the end leaves the sums alone");
    }

    #[test]
    fn empty_build_data_passes_every_region() {
        let source = Words {
            code: vec![],
            build_data: vec![0; 40],
        };
        assert_eq!(check_code_regions(&source), Ok(()));
    }

    #[test]
    fn the_clean_game_gives_the_known_values() {
        // R-1.8: the expected values of the supported ROM. The top byte of
        // the eeprom value is what `ch/nests` tests.
        let clean = TamperInputs::SUPPORTED_ROM;
        assert_eq!(clean.reflight_value(), 0x01C0_03FE);
        assert_eq!(clean.eeprom_value(), 0x1008_0402);
        assert_eq!(clean.eeprom_value() >> 24, 0x10);
        // The three terms ORed are the bits that become flags.
        let tamper = clean.eeprom_probe | clean.reflight_value() | clean.eeprom_value();
        assert_eq!(tamper, 0x11C8_07FE);
    }

    #[test]
    fn the_flags_of_a_clean_game() {
        let clean = TamperInputs::SUPPORTED_ROM;
        let tamper = clean.eeprom_probe | clean.reflight_value() | clean.eeprom_value();
        let writes = clean.flag_writes();
        for (bit, write) in writes.iter().enumerate() {
            assert_eq!(write.value, (tamper >> bit) & 1 == 1);
        }
        assert_eq!(writes[0].flag, 0x648);
        assert_eq!(writes[7].flag, 0x64F);
        assert_eq!(writes[8].flag, 0x660);
        assert_eq!(writes[15].flag, 0x667);
        assert_eq!(writes[16].flag, 0x680);
        assert_eq!(writes[23].flag, 0x687);
        assert_eq!(writes[24].flag, 0x698);
        assert_eq!(writes[31].flag, 0x69F);
        // The Game Select cursor needs the flag 0x64A (ARCHITECTURE §4.9).
        assert!(writes[2].value);
    }

    #[test]
    fn the_marker_flags_shift_signed() {
        let clean = TamperInputs::SUPPORTED_ROM;
        let flags = clean.marker_flags();
        assert_eq!(flags[0], 0x9C4 + (clean.eeprom_value() & 0xFF) as i32);
        assert_eq!(flags[3], 0x9C4 + (clean.eeprom_value() >> 24) as i32);
        assert_eq!(flags[7], 0x9C4 + 0x01);
        // A top byte of 0x80 or more is negative after the shift.
        assert_eq!(tamper_marker_flag(0x8000_0000, 3), 0x9C4 - 128);
        assert_eq!(tamper_marker_flag(0xFF00_0000, 3), 0x9C4 - 1);
    }
}
