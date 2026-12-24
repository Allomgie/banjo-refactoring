//! Game flags, abilities and the play time (ARCHITECTURE section 4.17).
//!
//! Ports `g4/progress.md`'s functions of `core2/1EB3750.c` (the game-flag
//! store), `core2/1EA0690.c` (the abilities, as two ranges of game flags) and
//! `core2/1EB45C0.c` (the play time per level). Wave 4b's step K0-D declared
//! the shared items: the flag id [`GameFlag`] (T7) with the constants of the
//! flags the 4b units test (one `impl GameFlag` block per group, 4b section
//! 5.5, last row), the state [`Progress`] (S11) with [`GameFlags`] (the six
//! stores of flags), [`PlayTime`] and [`ProgressTables`], the state trait
//! [`ProgressState`] (F31) and the service trait [`ProgressWorld`] (F31 and
//! the methods `g4/progress.md` adds by R-up). The module is one file
//! (`g4/progress.md` section 6); the functions come in parts.
//!
//! # Ported in the first part (`rest_progress_a`)
//!
//! - The flag accessors [`GameFlags::get`], [`GameFlags::store`],
//!   [`GameFlags::set`], [`GameFlags::clear`] and [`GameFlags::replace`]
//!   (`func_800DA298`, `func_800DA3B8`, `func_800DA544`, `func_800DA524`,
//!   `func_800DA9E4`), the block reset [`Progress::reset_first_block`]
//!   (`func_800DA0B4`) and the reset list [`Progress::clear_reset_flags`]
//!   (`func_800D9FFC`).
//! - The abilities: [`Progress::ability_used`], [`Progress::ability_learned`],
//!   [`Progress::set_ability_learned`], [`Progress::set_ability_used`],
//!   [`Progress::grant_starting_abilities`],
//!   [`Progress::grant_all_abilities`] and the empty [`abilities_hook`].
//! - The play time: [`PlayTime::reset`], [`PlayTime::total`],
//!   [`PlayTime::level_seconds`], [`PlayTime::SAVE_LEN`],
//!   [`PlayTime::write_save`], [`PlayTime::read_save`] and the frame's
//!   [`update_play_time`].
//!
//! # Ported in the second part (`rest_progress_b`)
//!
//! - The first-use jingle [`use_ability`] (`func_800C6DA0`) and the
//!   announcement [`learn_ability_announced`] (`func_800C7074`), which the
//!   first part left because `MusicWorld::start_track_if_free` and
//!   `FrameworkWorld::broadcast_message` were not declared; this part adds
//!   both methods.
//! - The flag counters [`GameFlags::counter`], [`GameFlags::set_counter`],
//!   [`GameFlags::increment_counter`] and [`GameFlags::count_set`]
//!   (`func_800DA564`, `func_800DA7A8`, `func_800DA944`, `func_800DA980`).
//! - The blocks: [`GameFlags::reset_block`] (`func_800DA054`),
//!   [`reset_second_block`] and [`reset_third_block`] (`func_800DA0D8`,
//!   `func_800DA104`), [`GameFlags::free_blocks`] (`func_800DA188`), the
//!   three zeroing functions [`GameFlags::clear_word`],
//!   [`GameFlags::clear_global`] and [`GameFlags::clear_extra`]
//!   (`func_800DA048`, `func_800DA238`, `func_800DA268`), the word's
//!   accessors [`GameFlags::word`] and [`GameFlags::set_word`]
//!   (`func_800DAA1C`, `func_800DAA28`), the save buffer's copies
//!   [`GameFlags::global_bytes`], [`GameFlags::first_block_len`],
//!   [`GameFlags::load_first_block`] and [`GameFlags::store_first_block`]
//!   (`func_800DABF0`, `func_800DAC08`, `func_800DAC10`, `func_800DAC50`).
//! - The readers of a save image: [`saved_flag`], [`saved_total_time`] and
//!   [`saved_level_time`] (`func_800DAC78`, `func_800DB7C0`,
//!   `func_800DB83C`), over the section lookup [`SaveDataWorld`].
//!
//! Dropped, as the plan decides (the functions keep their names as doc
//! aliases, so the coverage of the mapping sees them): `func_800DA1E0`, the
//! defragmentation of the three blocks (D-20: the heap is Rust ownership;
//! alias on [`GameFlags::blocks`]), and `func_800DA130`, which re-runs the
//! two anti-tamper fills every 1024 frames and has no caller in the game
//! (D-21, Q-4b4-4; alias on [`reset_second_block`]).
//!
//! Every function of the plan is ported or dropped; the module is complete.
//!
//! # Services declared here
//!
//! [`VerifyWorld`] (the two anti-tamper fills of the block resets) and
//! [`SaveDataWorld`] (the section lookup of a save image) are traits only
//! this module calls: they are declared here, as the plan's stand-ins say
//! (`g4/progress.md` section 0.2). The concrete world forwards them to
//! `bt_rom::verify` (computed state, D-11) and to 4d's save reader.
//!
//! # Original globals
//!
//! `D_8011B990`, `D_8012C770`, `D_8012C780` and `D_8012C78C` are
//! [`Progress::flags`], `D_8012C7A0` is [`Progress::play_time`], `D_8011B994`
//! is [`Progress::tables`]. The save files' slots ([`Progress::save_slots`])
//! are 4d's: provisional until it ports them.
//!
//! # Equivalence decisions
//!
//! - **The flag ranges.** The six ranges of flag numbers are one private
//!   function (`GameFlags::place`), which the accessors share (the original
//!   repeats the comparisons in each function). A flag inside a block is
//!   counted from 1: the first flag of a range is bit 1 of its block, bit 0
//!   is never a flag.
//! - **A flag of a missing block panics.** The original reads or writes
//!   through the block's pointer without a test (it is `NULL` between
//!   `GameFlags::free_blocks` and the next reset). The port panics with
//!   "progress: flag of a missing block" (DEVIATIONS, glitch candidate).
//! - **The global range's change test** compares the stored bit with the
//!   raw value: storing 2 into a set flag counts as a change and sets
//!   [`GameFlag::GLOBAL_FLAGS_CHANGED`].
//! - **A flag sum is cut to 16 bits.** `func_800C6E18` and its siblings add
//!   the ability to a flag base as an `int`; [`GameFlag::offset`] keeps the
//!   low 16 bits as the flag type does. For the abilities the game passes
//!   (0 to 0x50) no sum leaves the range.
//! - **The play time** is a float per level; the sums and the conversions
//!   are the original's (a conversion outside the `i32` range stops the game
//!   and panics here, R-4.5b).
//! - **A counter field past the end of its store panics.** `func_800DA564`
//!   and `func_800DA7A8` walk `length` bits from a flag; a field that leaves
//!   its block, the global or the extra bytes would read or write the
//!   neighbouring memory in the original. The port panics with "progress:
//!   counter field past the end of its store" (DEVIATIONS, glitch candidate;
//!   the callers pass fields that fit, not traced). In the word's range the
//!   shift count wraps modulo 32 as on the console, so a field over bit 31
//!   reads bits again from bit 0 and `set_counter` stores flag by flag
//!   through [`GameFlags::store`] into whatever range the later flags fall
//!   in. A length of zero or below touches no store, a missing block
//!   included (the original does not read its pointer then); the global
//!   range's change test of `set_counter` still runs on it.
//! - **A save image read outside the image panics.** The readers of a save
//!   image add an offset and an index the section lookup and the caller
//!   give; the original may read before the section (`saved_level_time` of
//!   a level under 0xE, `saved_flag` of a flag under 0x29) or after it (the
//!   count test lets the level `count + 0xE` through). The port reproduces
//!   that and panics only when the byte lies outside the image ("progress:
//!   ... reads outside the save image", DEVIATIONS, glitch candidate).
//! - **`func_800DADEC` of a level outside the fourteen** panics with "play
//!   time of a level outside the fourteen" (the original reads beside the
//!   array; DEVIATIONS, glitch candidate; P2-50).

pub mod fixups;
pub mod global_settings;
pub mod save_checksum;
pub mod save_data;
pub mod save_slots;
pub mod save_store;
pub mod world_unlocks;

use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{EngineWorld, FrameworkWorld, MusicWorld, PlayerWorld};
use crate::actors::player::AbilityId;
use crate::session::SessionWorld;
use crate::world::manager::{LevelId, ManagerWorld};
use bt_core::collections::{bit_array_get, bit_array_get_bits, bit_array_set, bit_array_set_bits};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};

/// A game flag: the original's index into the flags of the save data
/// (`flag_e`, `include/gameflags.h`), as it comes (O2, O5: the original
/// takes an `int` and the accessors answer for values outside the six
/// blocks).
///
/// The constants of the flags the 4b units test follow in `impl GameFlag`
/// blocks, one per group (4b §5.5, last row; named after the header
/// `include/gameflags.h` where it has a name).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameFlag(pub u16);

impl GameFlag {
    /// The flag stored in a descriptor: 0 stands for none (O4: one test).
    pub fn from_raw(raw: u16) -> Option<GameFlag> {
        (raw != 0).then_some(GameFlag(raw))
    }

    /// The stored value of an optional flag: 0 for none.
    pub fn to_raw(flag: Option<GameFlag>) -> u16 {
        flag.map_or(0, |flag| flag.0)
    }
}

impl GameFlag {
    /// The flag `offset` places after `self` (the original adds an `int`; the
    /// sum keeps the low 16 bits, as the `u16` field of the type does)
    /// \[O5, Q-4b-6\].
    pub const fn offset(self, offset: i32) -> GameFlag {
        GameFlag((self.0 as i32).wrapping_add(offset) as u16)
    }
}

impl GameFlag {
    /// N1 \[fixed\]. `FLAG_0ED_ABILITY_BK_BEAK_BARGE`: the first "ability learned"
    /// flag; ability `a` is learned in flag `0xED + a` (`func_800C6E38`).
    pub const ABILITY_LEARNED_FIRST: Self = Self(0x0ED);
    /// N2 \[preferred\]. The first "ability used" flag; ability `a` is used in
    /// flag `0xEE + a` (`func_800C6E18`; the header names 0xEE as a learned
    /// ability, the code uses it as the base of the used ones: Q-4b4-3).
    pub const ABILITY_USED_FIRST: Self = Self(0x0EE);
    /// N3 \[fixed\]. `FLAG2_641_CUTSCENE_STORAGE_ACTIVE` (`func_800DB9B0`).
    pub const CUTSCENE_STORAGE_ACTIVE: Self = Self(0x641);
    /// N4 \[preferred\]. `FLAG2_6B6_UNK`: while set the health display does not
    /// show itself (`func_800A1294`, its only reader in the core; Q-4b4-3).
    pub const HEALTH_DISPLAY_SUPPRESSED: Self = Self(0x6B6);
    /// N5 \[fixed\]. `FLAG5_D54_IF_GLOBALFLAGS_CHANGED`: set by a store that
    /// changes a global flag (`func_800DA3B8`, `func_800DA7A8`).
    pub const GLOBAL_FLAGS_CHANGED: Self = Self(0xD54);
    /// N6 \[P, P4-07: Q-4b2-12\]. While set, the movers stop (4b-2's
    /// `collision_resolve` T8, `MOVER_OFF_FLAG`).
    pub const MOVER_OFF: Self = Self(0x664);
    /// N7 \[P, P1-08: Q-4b3-5, Q-4c4-6, Q-4dL7-49\]. `FLAG2_6B5_UNK`: a map
    /// starts with the "in water" handling (4b-3's camera creation, 4c-4's
    /// airborne probe, L7); named once here by the common meaning.
    pub const START_UNDERWATER: Self = Self(0x6B5);
    /// N8 \[P, P1-05: Q-4dT3-4\]. Set and cleared by the kickball's ball
    /// controller; the stony's jump tests it (T3's name).
    pub const KICKBALL_NO_JUMP: Self = Self(0x65A);
    /// N9 \[P, P1-05: Q-4dL2-5\]. The director's warp into a cutscene (L2's name).
    pub const FORCE_CUTSCENE_WARP: Self = Self(0xA52);
    /// N10 \[P, P1-05: `ch/door.c`\]. While it is clear, the doors that follow a game flag do not open,
    /// and a flag that is set does not open one at its build (the door library's name).
    pub const DOORS_MAY_OPEN: Self = Self(0x9CC);
    /// N10 \[P, P1-05: `ch/swit.c`\]. While it is set, a player who stands on a switch is walked onto it
    /// (the switch library's name; the decomp has none).
    pub const SWITCHES_ACCEPT_PLAYERS: Self = Self(0x9D4);
}

impl GameFlag {
    /// `FLAG2_647_UNK` (`g1/manager.md` F1; named after what `change_map` does
    /// with it, P): while set, the map change skips the store of the old map's
    /// state, once.
    pub const SKIP_MAP_STATE_STORE_ONCE: GameFlag = GameFlag(0x647);
    /// `FLAG2_650_UNK` (`g1/manager.md` F2; named after what `change_map` does
    /// with it, P): while set, the map change does not store the old map's
    /// state.
    pub const MAP_STATE_STORE_OFF: GameFlag = GameFlag(0x650);
}

impl GameFlag {
    /// `FLAG_09C`: Mr. Patch is beaten (`ch/inflatableboss.c`; Conga and the arena door test it).
    pub const MR_PATCH_BEATEN: Self = Self(0x9C);
}

/// The save files' slots (4d L4, T1; `D_80127618`): defined by `progress::save_slots`, the leaf that owns the record
/// (Q-4dL4-17, R-leaf), and held by [`Progress::save_slots`].
pub use save_slots::SaveSlots;

/// T1 \[fixed 4b S11; fields T2, T3 preferred\]. The state of `subsystems::progress`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// `D_8011B990`, `D_8012C770`, `D_8012C780`, `D_8012C78C` \[fixed 4b\].
    pub flags: GameFlags,
    /// `D_8012C7A0`: the play time per level.
    pub play_time: PlayTime,
    /// `D_8011B994`: the flags cleared on every map change (ROM content).
    pub tables: ProgressTables,
    /// `D_80127618` \[P4-07: Q-4dL4-17\]: the save files' slots, 4d L4's record
    /// (`progress::save_slots`, R-leaf: a core variable the leaf owns).
    pub save_slots: SaveSlots,
}

/// T3 \[preferred\]. The play time per level (`D_8012C7A0`, `f32[14]`), in seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayTime {
    /// Index `level - PlayTime::FIRST_LEVEL` (`func_800DADEC` reads
    /// `D_8012C768[level]`, the same array 14 entries earlier).
    pub seconds: [f32; PlayTime::LEVEL_COUNT],
}

impl PlayTime {
    /// The level of `seconds[0]` and the count (code: the TU's bounds).
    pub const FIRST_LEVEL: u8 = 0x0E;
    pub const LEVEL_COUNT: usize = 14;

    /// F34 \[fixed\]. `func_800DAFC4`: the bytes of the save section (0x1C).
    #[doc(alias = "func_800DAFC4")]
    pub const SAVE_LEN: usize = 0x1C;

    /// F30 \[fixed\]. Every level to zero.
    #[doc(alias = "func_800DACD0")]
    pub fn reset(&mut self) {
        self.seconds = [0.0; Self::LEVEL_COUNT];
    }

    /// F31 \[fixed, C6\]. The total in whole seconds. In index order the
    /// running sum goes to a float, takes the level's time and is truncated
    /// again (the original's `int +=` of a float), so the float sum rounds
    /// before every truncation.
    ///
    /// # Panics
    ///
    /// Where the conversion stops the game: a sum outside the `i32` range.
    #[doc(alias = "func_800DAD10")]
    pub fn total(&self) -> i32 {
        let mut sum = 0;
        for seconds in self.seconds {
            sum = truncate_to_i32(sum as f32 + seconds);
        }
        sum
    }

    /// F32 \[fixed, O5, Q-4b4-6, P2-50; C6\]. A level's whole seconds as
    /// `u16` (the float goes through the unsigned conversion, then is cut to
    /// 16 bits).
    ///
    /// # Panics
    ///
    /// With "play time of a level outside the fourteen" for a level outside
    /// 0xE to 0x1B (the original reads beside the array; DEVIATIONS, glitch
    /// candidate); where the conversion stops the game.
    #[doc(alias = "func_800DADEC")]
    pub fn level_seconds(&self, level: LevelId) -> u16 {
        let index = usize::from(level.0)
            .checked_sub(usize::from(Self::FIRST_LEVEL))
            .filter(|&index| index < Self::LEVEL_COUNT)
            .expect("play time of a level outside the fourteen");
        truncate_to_u32(self.seconds[index]) as u16
    }

    /// F35 \[fixed, C6\]. Writes the fourteen times into `target` (the save
    /// section), each as the low 16 bits of its whole seconds, big-endian.
    ///
    /// # Panics
    ///
    /// Where a conversion stops the game; the levels before it are written.
    #[doc(alias = "func_800DAFCC")]
    pub fn write_save(&self, target: &mut [u8; Self::SAVE_LEN]) {
        for (i, seconds) in self.seconds.into_iter().enumerate() {
            let whole = truncate_to_u32(seconds);
            target[i * 2] = (whole >> 8) as u8;
            target[i * 2 + 1] = whole as u8;
        }
    }

    /// F36 \[fixed\]. Resets, then reads `min(14, len / 2)` times from the
    /// big-endian halfwords of `source`.
    #[doc(alias = "func_800DB67C")]
    pub fn read_save(&mut self, source: &[u8]) {
        self.reset();
        let count = Self::LEVEL_COUNT.min(source.len() / 2);
        for (i, pair) in source.chunks_exact(2).take(count).enumerate() {
            self.seconds[i] = f32::from(u16::from_be_bytes([pair[0], pair[1]]));
        }
    }
}

/// T4 \[fixed R-1.10\]. Initialised data of the TU, read from the ROM by
/// `bt_game`'s loader (D-11).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProgressTables {
    /// `D_8011B994`: the list `func_800D9FFC` clears (one entry).
    pub reset_flags: [GameFlag; 1],
}

/// T2 \[fixed 4b\]. The six stores of game flags, by flag range (the ranges are
/// code: the comparisons of `func_800DA298` and its siblings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameFlags {
    /// `D_8011B990`: flags 0..0x20, bit `n` is flag `n`.
    pub word: u32,
    /// `D_8012C770[3]`: the heap blocks of flags 0x29..0x5A5, 0x641..0x6ED,
    /// 0x9C5..0xAC4 (bit 1 of a block is its first flag) [O4: the original
    /// tests `NULL` once, in `func_800DA054`; a read of a missing block panics, C3].
    /// The defragmentation of the blocks (`func_800DA1E0`) is dropped (D-20).
    #[doc(alias = "func_800DA1E0")]
    pub blocks: [Option<Vec<u8>>; 3],
    /// `D_8012C780`: flags 0xBB9..0xC16 (the "global" flags of the settings save).
    pub global: [u8; 12],
    /// `D_8012C78C`: flags 0xD49..0xD75.
    pub extra: [u8; 6],
}

/// The store a flag number falls in, and its bit there.
enum Store {
    /// `D_8011B990`: the bit is the flag number.
    Word,
    /// One of the three heap blocks.
    Block(usize),
    /// `D_8012C780`.
    Global,
    /// `D_8012C78C`.
    Extra,
}

impl GameFlags {
    /// The block lengths in bytes (`D_8012C770_n_LENGTH`; code: macros of the
    /// TU, R-1.10) \[fixed\].
    pub const BLOCK_LENGTHS: [usize; 3] = [176, 22, 32];

    /// The store and the bit of a flag; `None` outside every range. The
    /// first flag of a block's range is bit 1 (the subtracted base is one
    /// below the range's start).
    fn place(flag: GameFlag) -> Option<(Store, i32)> {
        let index = i32::from(flag.0);
        match index {
            0..=0x1F => Some((Store::Word, index)),
            0x29..=0x5A4 => Some((Store::Block(0), index - 0x28)),
            0x641..=0x6EC => Some((Store::Block(1), index - 0x640)),
            0x9C5..=0xAC3 => Some((Store::Block(2), index - 0x9C4)),
            0xBB9..=0xC15 => Some((Store::Global, index - 0xBB8)),
            0xD49..=0xD74 => Some((Store::Extra, index - 0xD48)),
            _ => None,
        }
    }

    /// The bytes of a block.
    ///
    /// # Panics
    ///
    /// If the block is missing: the original reads through its null pointer.
    fn block(&self, block: usize) -> &[u8] {
        self.blocks[block]
            .as_deref()
            .expect("progress: flag of a missing block")
    }

    /// The bytes of a block, to change (panics like [`GameFlags::block`]).
    fn block_mut(&mut self, block: usize) -> &mut [u8] {
        self.blocks[block]
            .as_deref_mut()
            .expect("progress: flag of a missing block")
    }

    /// F10 \[fixed\]. The flag's value; `false` outside every range.
    ///
    /// # Panics
    ///
    /// If the flag lies in the range of a missing block.
    #[doc(alias = "func_800DA298")]
    pub fn get(&self, flag: GameFlag) -> bool {
        match Self::place(flag) {
            Some((Store::Word, bit)) => self.word & (1 << bit) != 0,
            Some((Store::Block(block), bit)) => bit_array_get(self.block(block), bit),
            Some((Store::Global, bit)) => bit_array_get(&self.global, bit),
            Some((Store::Extra, bit)) => bit_array_get(&self.extra, bit),
            None => false,
        }
    }

    /// F11 \[fixed O1\]. Stores `value` (raw: any non-zero value sets). In
    /// the global range a value that differs from the stored bit as an
    /// integer sets [`GameFlag::GLOBAL_FLAGS_CHANGED`] first. A flag outside
    /// every range is ignored.
    ///
    /// # Panics
    ///
    /// If the flag lies in the range of a missing block.
    #[doc(alias = "func_800DA3B8")]
    pub fn store(&mut self, flag: GameFlag, value: i32) {
        match Self::place(flag) {
            Some((Store::Word, bit)) => {
                if value != 0 {
                    self.word |= 1 << bit;
                } else {
                    self.word &= !(1 << bit);
                }
            }
            Some((Store::Block(block), bit)) => {
                bit_array_set(self.block_mut(block), bit, value != 0);
            }
            Some((Store::Global, bit)) => {
                if i32::from(bit_array_get(&self.global, bit)) != value {
                    self.set(GameFlag::GLOBAL_FLAGS_CHANGED);
                }
                bit_array_set(&mut self.global, bit, value != 0);
            }
            Some((Store::Extra, bit)) => bit_array_set(&mut self.extra, bit, value != 0),
            None => {}
        }
    }

    /// F12 \[fixed\]. Sets a flag: [`GameFlags::store`] of 1.
    #[doc(alias = "func_800DA544")]
    pub fn set(&mut self, flag: GameFlag) {
        self.store(flag, 1);
    }

    /// F13 \[fixed\]. Clears a flag: [`GameFlags::store`] of 0.
    #[doc(alias = "func_800DA524")]
    pub fn clear(&mut self, flag: GameFlag) {
        self.store(flag, 0);
    }

    /// F14 \[fixed\]. Returns the flag's old value and stores the new one
    /// (raw, as [`GameFlags::store`]).
    #[doc(alias = "func_800DA9E4")]
    pub fn replace(&mut self, flag: GameFlag, value: i32) -> bool {
        let old = self.get(flag);
        self.store(flag, value);
        old
    }

    /// F19 \[fixed\]. Resets block `block`: allocates it if it is missing,
    /// then zeroes it. The original takes the block's length as an argument;
    /// every caller passes the block's own, [`GameFlags::BLOCK_LENGTHS`].
    ///
    /// # Panics
    ///
    /// With "progress: flag block above 2" for a block above 2 (the original
    /// indexes beside its three pointers; the callers pass literals 0 to 2).
    #[doc(alias = "func_800DA054")]
    pub fn reset_block(&mut self, block: usize) {
        assert!(block < 3, "progress: flag block above 2");
        let length = Self::BLOCK_LENGTHS[block];
        match &mut self.blocks[block] {
            Some(bytes) => bytes.fill(0),
            missing => *missing = Some(vec![0; length]),
        }
    }

    /// F20 \[fixed\]. Frees the three blocks; a block that is missing stays
    /// so.
    #[doc(alias = "func_800DA188")]
    pub fn free_blocks(&mut self) {
        self.blocks = [None, None, None];
    }

    /// The flag `offset` places after `first`; `None` where the sum leaves
    /// the original's flag numbers (the original adds in an `int` and no
    /// range holds a number above 0xFFFF).
    fn flag_after(first: GameFlag, offset: i32) -> Option<GameFlag> {
        let index = i32::from(first.0).wrapping_add(offset);
        u16::try_from(index).ok().map(GameFlag)
    }

    /// F15 \[fixed\]. `bits` flags from `first` as an integer; flag `first`
    /// is bit 0. 0 outside every range and for `bits` of 0 or below. In the
    /// word's range the shifts take their amount modulo 32 (MIPS).
    ///
    /// # Panics
    ///
    /// If the field lies in the range of a missing block, or leaves its
    /// store (see the module doc).
    #[doc(alias = "func_800DA564")]
    pub fn counter(&self, first: GameFlag, bits: i32) -> i32 {
        let Some((store, bit)) = Self::place(first) else {
            return 0;
        };
        if bits <= 0 {
            return 0;
        }
        match store {
            Store::Word => (0..bits).fold(0, |value, i| {
                let flag = self.word & 1u32.wrapping_shl(bit.wrapping_add(i) as u32) != 0;
                value | i32::from(flag).wrapping_shl(i as u32)
            }),
            Store::Block(block) => read_field(self.block(block), bit, bits),
            Store::Global => read_field(&self.global, bit, bits),
            Store::Extra => read_field(&self.extra, bit, bits),
        }
    }

    /// F16 \[fixed O1, O7\]. Stores `value` into `bits` flags from `first`
    /// (bit 0 of `value` into flag `first`). The word's range stores one flag
    /// at a time through [`GameFlags::store`] with the raw masked bit, so a
    /// field that runs past flag 0x1F stores into the range the later flags
    /// fall in. The global range tests the whole field against the raw
    /// `value` as an integer and sets [`GameFlag::GLOBAL_FLAGS_CHANGED`]
    /// first when they differ. `bits` of 0 or below stores nothing (the
    /// global range's change test still runs).
    ///
    /// # Panics
    ///
    /// As [`GameFlags::counter`].
    #[doc(alias = "func_800DA7A8")]
    pub fn set_counter(&mut self, first: GameFlag, value: i32, bits: i32) {
        let Some((store, bit)) = Self::place(first) else {
            return;
        };
        match store {
            Store::Word => {
                for i in 0..bits {
                    if let Some(flag) = Self::flag_after(first, i) {
                        self.store(flag, 1i32.wrapping_shl(i as u32) & value);
                    }
                }
            }
            Store::Block(block) => {
                if bits > 0 {
                    write_field(self.block_mut(block), bit, value, bits);
                }
            }
            Store::Global => {
                if read_field(&self.global, bit, bits) != value {
                    self.set(GameFlag::GLOBAL_FLAGS_CHANGED);
                }
                write_field(&mut self.global, bit, value, bits);
            }
            Store::Extra => write_field(&mut self.extra, bit, value, bits),
        }
    }

    /// F17 \[fixed\]. Adds one to the counter, stores it back and returns it.
    /// The sum wraps in 32 bits; the store cuts it to the field.
    #[doc(alias = "func_800DA944")]
    pub fn increment_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
        let value = self.counter(first, bits).wrapping_add(1);
        self.set_counter(first, value, bits);
        value
    }

    /// F18 \[fixed\]. How many of `count` flags from `first` are set.
    #[doc(alias = "func_800DA980")]
    pub fn count_set(&self, first: GameFlag, count: i32) -> i32 {
        (0..count).fold(0, |sum: i32, i| {
            let flag = Self::flag_after(first, i).is_some_and(|flag| self.get(flag));
            sum.wrapping_add(i32::from(flag))
        })
    }

    /// F29 \[fixed\]. The word of flags 0 to 0x1F as an `int`.
    #[doc(alias = "func_800DAA1C")]
    pub fn word(&self) -> i32 {
        self.word as i32
    }

    /// F29 \[fixed\]. Replaces the word of flags 0 to 0x1F whole.
    #[doc(alias = "func_800DAA28")]
    pub fn set_word(&mut self, word: i32) {
        self.word = word as u32;
    }

    /// F21 \[fixed\]. Zeroes the global flags' bytes.
    #[doc(alias = "func_800DA238")]
    pub fn clear_global(&mut self) {
        self.global = [0; 12];
    }

    /// F21 \[fixed\]. Zeroes the extra flags' bytes.
    #[doc(alias = "func_800DA268")]
    pub fn clear_extra(&mut self) {
        self.extra = [0; 6];
    }

    /// F21 \[fixed\]. Zeroes the word of flags 0 to 0x1F.
    #[doc(alias = "func_800DA048")]
    pub fn clear_word(&mut self) {
        self.word = 0;
    }

    /// F22 \[fixed O6: returned\]. The global flags' bytes (the original
    /// writes their length and address through two out-parameters).
    #[doc(alias = "func_800DABF0")]
    pub fn global_bytes(&mut self) -> &mut [u8; 12] {
        &mut self.global
    }

    /// F23 \[fixed\]. The length of block 0 in bytes.
    #[doc(alias = "func_800DAC08")]
    pub const fn first_block_len() -> usize {
        Self::BLOCK_LENGTHS[0]
    }

    /// F24 \[fixed\]. Copies `source`, at most block 0's length of it, to the
    /// start of block 0 (the save buffer coming in; the original's length
    /// argument is the slice's).
    ///
    /// # Panics
    ///
    /// With "progress: the first flag block is missing" if block 0 is missing.
    #[doc(alias = "func_800DAC10")]
    pub fn load_first_block(&mut self, source: &[u8]) {
        let block = self.blocks[0]
            .as_deref_mut()
            .expect("progress: the first flag block is missing");
        let length = source.len().min(Self::first_block_len());
        block[..length].copy_from_slice(&source[..length]);
    }

    /// F25 \[fixed O6: the caller's buffer\]. Copies block 0 to the start of
    /// `target` (the save buffer going out).
    ///
    /// # Panics
    ///
    /// With "progress: the first flag block is missing" if block 0 is missing;
    /// with "progress: save buffer shorter than the first flag block" if
    /// `target` is shorter than block 0 (the original writes past the
    /// caller's buffer; DEVIATIONS, glitch candidate).
    #[doc(alias = "func_800DAC50")]
    pub fn store_first_block(&self, target: &mut [u8]) {
        let block = self.blocks[0]
            .as_deref()
            .expect("progress: the first flag block is missing");
        assert!(
            target.len() >= block.len(),
            "progress: save buffer shorter than the first flag block"
        );
        target[..block.len()].copy_from_slice(block);
    }
}

/// The error of a counter field that leaves its store.
const FIELD_PAST_STORE: &str = "progress: counter field past the end of its store";

/// `bits` flags from bit `bit` of `bytes` as an integer (`bits` of 0 or below
/// read nothing).
fn read_field(bytes: &[u8], bit: i32, bits: i32) -> i32 {
    if bits <= 0 {
        return 0;
    }
    assert!(field_fits(bytes.len(), bit, bits), "{FIELD_PAST_STORE}");
    bit_array_get_bits(bytes, bit, bits)
}

/// Stores the low bits of `value` into `bits` flags from bit `bit` of `bytes`
/// (`bits` of 0 or below store nothing).
fn write_field(bytes: &mut [u8], bit: i32, value: i32, bits: i32) {
    if bits <= 0 {
        return;
    }
    assert!(field_fits(bytes.len(), bit, bits), "{FIELD_PAST_STORE}");
    bit_array_set_bits(bytes, bit, value, bits);
}

/// Whether the last bit of a field of `bits` (above 0) bits from `bit` lies in
/// a store of `length` bytes.
fn field_fits(length: usize, bit: i32, bits: i32) -> bool {
    let last = i64::from(bit) + i64::from(bits) - 1;
    last / 8 < length as i64
}

impl Progress {
    /// F2 \[fixed, O13\]. The ability's "used" flag. The original is K&R
    /// without a `return`: the value is `func_800DA298`'s, left in `$v0`.
    #[doc(alias = "func_800C6E18")]
    pub fn ability_used(&self, ability: AbilityId) -> bool {
        self.flags
            .get(GameFlag::ABILITY_USED_FIRST.offset(ability.0))
    }

    /// F3 \[fixed\]. The ability's "learned" flag.
    #[doc(alias = "func_800C6E38")]
    pub fn ability_learned(&self, ability: AbilityId) -> bool {
        self.flags
            .get(GameFlag::ABILITY_LEARNED_FIRST.offset(ability.0))
    }

    /// F4 \[fixed, O1\]. Stores the ability's "learned" flag (raw value).
    #[doc(alias = "func_800C70B0")]
    pub fn set_ability_learned(&mut self, ability: AbilityId, learned: i32) {
        self.flags
            .store(GameFlag::ABILITY_LEARNED_FIRST.offset(ability.0), learned);
    }

    /// F4 \[fixed, O1\]. Stores the ability's "used" flag (raw value).
    #[doc(alias = "func_800C70D0")]
    pub fn set_ability_used(&mut self, ability: AbilityId, used: i32) {
        self.flags
            .store(GameFlag::ABILITY_USED_FIRST.offset(ability.0), used);
    }

    /// F5 \[fixed\]. The starting abilities: twenty learned (0 to 0x13 and
    /// 0x31) and thirteen "used" (0x3C to 0x48), in the original's order.
    #[doc(alias = "func_800C6E60")]
    pub fn grant_starting_abilities(&mut self) {
        for ability in (0..=0x13).chain([0x31]) {
            self.set_ability_learned(AbilityId(ability), 1);
        }
        for ability in 0x3C..=0x48 {
            self.set_ability_used(AbilityId(ability), 1);
        }
    }

    /// F6 \[fixed\]. Every ability: learned for 0 to 0x3B, "used" for 0x3C to
    /// 0x4F.
    #[doc(alias = "func_800C7010")]
    pub fn grant_all_abilities(&mut self) {
        for ability in 0..0x3C {
            self.set_ability_learned(AbilityId(ability), 1);
        }
        for ability in 0x3C..0x50 {
            self.set_ability_used(AbilityId(ability), 1);
        }
    }

    /// F8 \[fixed\]. Clears the flags of the reset list.
    #[doc(alias = "func_800D9FFC")]
    pub fn clear_reset_flags(&mut self) {
        for flag in self.tables.reset_flags {
            self.flags.clear(flag);
        }
    }

    /// F9 \[fixed\]. Resets block 0 of the flags: allocated if missing, then
    /// zeroed.
    #[doc(alias = "func_800DA0B4")]
    pub fn reset_first_block(&mut self) {
        self.flags.reset_block(0);
    }
}

/// F0 \[fixed\]. Empty; kept as an entry point (a caller in 4c).
#[doc(alias = "func_800C6E58")]
pub fn abilities_hook() {}

/// The music track of the first-use jingle.
const FIRST_USE_JINGLE_TRACK: i32 = 0xE;

/// The ability whose first use plays no jingle (`func_800C6DA0`'s switch:
/// the one case that clears the flag of the music).
const SILENT_FIRST_USE: AbilityId = AbilityId(0x42);

/// F1 \[fixed\]. Unless the ability has been used, plays the first-use
/// jingle (music track 0xE, started only if the music is free; not for the
/// ability 0x42) and marks the ability used. The original's debug call is
/// dead code and is not ported.
#[doc(alias = "func_800C6DA0")]
pub fn use_ability<W: ProgressState + MusicWorld>(world: &mut W, ability: AbilityId) {
    if world.progress().ability_used(ability) {
        return;
    }
    if ability != SILENT_FIRST_USE {
        world.start_track_if_free(FIRST_USE_JINGLE_TRACK);
    }
    world.progress_mut().set_ability_used(ability, 1);
}

/// F7 \[fixed\]. Stores the ability's "learned" flag (raw value); if `learned`
/// is not 0, broadcasts the message 0x1A with the ability to the actors.
#[doc(alias = "func_800C7074")]
pub fn learn_ability_announced<W: ProgressState + FrameworkWorld>(
    world: &mut W,
    ability: AbilityId,
    learned: i32,
) {
    world.progress_mut().set_ability_learned(ability, learned);
    if learned != 0 {
        world.broadcast_message(Message::ABILITY_LEARNED, ability.0);
    }
}

/// The anti-tamper fills of the block resets (`bt_rom::verify`, ARCHITECTURE
/// 4.9, D-11): overlay functions that write flags into the stores from values
/// computed out of the ROM. A service trait because the original calls into
/// the overlay `gldbDll` (R-reach); the oracle's world logs each call.
pub trait VerifyWorld {
    /// The original's `_gldbDll_entrypoint_2`: the flag writes of
    /// `bt_rom::verify::tamper_flag_writes`.
    fn apply_tamper_flag_writes(&mut self);
    /// The original's `_gldbDll_entrypoint_1`: the flags of
    /// `bt_rom::verify::tamper_marker_flag`.
    fn apply_tamper_marker_flags(&mut self);
}

/// The section lookup of a save image (4d's save reader).
pub trait SaveDataWorld {
    /// The original's `_glgamedata_entrypoint_3`: the offset and the length in
    /// bytes of section `section` of the save image, `None` if the image has
    /// no such section.
    fn save_section(&mut self, save: &[u8], section: i32) -> Option<(usize, usize)>;
}

/// F26 \[fixed\]. Resets block 1 of the flags ([`GameFlags::reset_block`]),
/// then runs the anti-tamper fill of its flags (Q-4b4-4).
///
/// The original's `func_800DA130`, which runs both fills again every 1024
/// frames, has no caller in the game and is dropped as anti-tamper code
/// (D-21).
#[doc(alias = "func_800DA0D8")]
#[doc(alias = "func_800DA130")]
pub fn reset_second_block<W: ProgressState + VerifyWorld>(world: &mut W) {
    world.progress_mut().flags.reset_block(1);
    world.apply_tamper_flag_writes();
}

/// F27 \[fixed\]. Resets block 2 of the flags ([`GameFlags::reset_block`]),
/// then runs the anti-tamper fill of its flags.
#[doc(alias = "func_800DA104")]
pub fn reset_third_block<W: ProgressState + VerifyWorld>(world: &mut W) {
    world.progress_mut().flags.reset_block(2);
    world.apply_tamper_marker_flags();
}

/// The section of a save image that holds the play times.
const SAVED_TIMES_SECTION: i32 = 3;

/// The section of a save image that holds block 0 of the flags.
const SAVED_FLAGS_SECTION: i32 = 6;

/// The flag number below block 0's first flag: `saved_flag` counts the bit
/// from it, so flag 0x29 is bit 1 as in the block.
const SAVED_FLAGS_BASE: i32 = 0x28;

/// The byte of a save image at `index`.
///
/// # Panics
///
/// With "progress: `reader` reads outside the save image" outside the image
/// (the original reads the memory beside it).
fn save_byte(save: &[u8], index: i64, reader: &str) -> u8 {
    usize::try_from(index)
        .ok()
        .and_then(|index| save.get(index))
        .copied()
        .unwrap_or_else(|| panic!("progress: {reader} reads outside the save image"))
}

/// The big-endian halfword of a save image at `index`.
fn save_halfword(save: &[u8], index: i64, reader: &str) -> i32 {
    let high = i32::from(save_byte(save, index, reader));
    let low = i32::from(save_byte(save, index + 1, reader));
    (high << 8) | low
}

/// F28 \[fixed\]. A flag of block 0 read from a save image: `None` when the
/// image has no flag section (the original's -1). The bit is counted from
/// flag 0x28, so a flag below 0x29 reads before the section: the division of
/// its negative bit index truncates towards zero and the bit is the low three
/// bits of the index, as in the original's bit helper.
///
/// # Panics
///
/// With "progress: saved_flag reads outside the save image" for a byte
/// outside `save`.
#[doc(alias = "func_800DAC78")]
pub fn saved_flag<W: SaveDataWorld>(world: &mut W, save: &[u8], flag: GameFlag) -> Option<bool> {
    let (offset, _) = world.save_section(save, SAVED_FLAGS_SECTION)?;
    let bit = i32::from(flag.0) - SAVED_FLAGS_BASE;
    let byte = save_byte(save, offset as i64 + i64::from(bit / 8), "saved_flag");
    Some(byte & (1 << (bit & 7)) != 0)
}

/// F38 \[fixed\]. The sum of the big-endian halfword times of a save image,
/// `None` without a time section (the original's -1).
///
/// # Panics
///
/// With "progress: saved_total_time reads outside the save image" if the
/// section's length reaches past `save`.
#[doc(alias = "func_800DB7C0")]
pub fn saved_total_time<W: SaveDataWorld>(world: &mut W, save: &[u8]) -> Option<i32> {
    let (offset, length) = world.save_section(save, SAVED_TIMES_SECTION)?;
    let count = length / 2;
    Some((0..count).fold(0i32, |sum, i| {
        let time = save_halfword(save, (offset + 2 * i) as i64, "saved_total_time");
        sum.wrapping_add(time)
    }))
}

/// F39 \[fixed C8, O4\]. One level's time in a save image: `None` (the
/// original's -1) without a time section or for a level past the count. The
/// test lets the level `count + 0xE` through, which reads the halfword after
/// the section, and a level below 0xE reads before it (G: reproduced).
///
/// # Panics
///
/// With "progress: saved_level_time reads outside the save image" for a
/// halfword outside `save`.
#[doc(alias = "func_800DB83C")]
pub fn saved_level_time<W: SaveDataWorld>(
    world: &mut W,
    save: &[u8],
    level: LevelId,
) -> Option<i32> {
    let (offset, length) = world.save_section(save, SAVED_TIMES_SECTION)?;
    let index = i32::from(level.0) - i32::from(PlayTime::FIRST_LEVEL);
    let count = (length as u32 / 2) as i32;
    if count < index {
        return None;
    }
    let position = offset as i64 + 2 * i64::from(index);
    Some(save_halfword(save, position, "saved_level_time"))
}

// =============================================================== F: functions

/// The state trait \[fixed 4b F11\].
pub trait ProgressState {
    fn progress(&self) -> &Progress;
    fn progress_mut(&mut self) -> &mut Progress;
}

/// The play time's cap in seconds (the `MIN` of `func_800DAE9C`).
const PLAY_TIME_CAP: f32 = 65535.0;

/// The sum of a level's time and the frame's time, capped at
/// [`PLAY_TIME_CAP`] (the original's `MIN(65535.0f, sum)`).
fn capped_sum(seconds: f32, frame: f32) -> f32 {
    let sum = seconds + frame;
    if PLAY_TIME_CAP < sum {
        PLAY_TIME_CAP
    } else {
        sum
    }
}

/// F33 \[fixed, C7\]. In a running game (the mode is not 4, the main player
/// is present) and a counted level (0xF to 0x1B but not 0x11), adds the
/// frame's unclamped time to the level's time: a sum below one second makes
/// the time 1.0, otherwise the sum capped at 65535. The original evaluates
/// the frame time again for each use of its `MIN` macro; the frame time is
/// state, so the port reads it at the same places.
#[doc(alias = "func_800DAE9C")]
pub fn update_play_time<W>(world: &mut W)
where
    W: ProgressState + SessionWorld + PlayerWorld + EngineWorld + ManagerWorld,
{
    let level = world.current_level().0;
    if world.game_mode() == 4
        || world.main_player_present() == 0
        || !(0x0F..0x1C).contains(&level)
        || level == 0x11
    {
        return;
    }
    let index = usize::from(level - PlayTime::FIRST_LEVEL);
    let frame = world.frame_time().unclamped_delta();
    let total = capped_sum(world.progress().play_time.seconds[index], frame);
    if total < 1.0 {
        world.progress_mut().play_time.seconds[index] = 1.0;
        return;
    }
    let frame = world.frame_time().unclamped_delta();
    let new_total = capped_sum(world.progress().play_time.seconds[index], frame);
    world.progress_mut().play_time.seconds[index] = new_total;
}

/// Up-calls into `subsystems::progress` (4b's F31 with the methods the plans
/// add by R-up and R-leaf). The first three methods are 4a's committed ones,
/// the next two the interface plan's, the rest `g4/progress.md`'s additions
/// for 5-0, 4c and 4d.
pub trait ProgressWorld {
    /// Whether a game flag is set (`func_800DA298`; false outside the six
    /// blocks).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// Sets a game flag (`func_800DA544`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// Clears a game flag (`func_800DA524`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4` \[fixed 4b\].
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_800DAE9C` \[fixed 4b\].
    fn update_play_time(&mut self);
    /// `func_800DA3B8` (5-0's demand; NEW): the raw store \[O1\].
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DA564`, `func_800DA7A8`, `func_800DA944`, `func_800DA980` (5-0; NEW).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);
    fn increment_progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    fn count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32;
    /// `func_800C6E38` (4c's demand; NEW).
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800C6E18` (NEW).
    fn ability_used(&mut self, ability: AbilityId) -> bool;
    /// `func_800C6DA0` (NEW).
    fn use_ability(&mut self, ability: AbilityId);
    /// `func_800C7074`, `func_800C70B0`, `func_800C70D0` (NEW).
    fn learn_ability_announced(&mut self, ability: AbilityId, learned: i32);
    fn set_ability_learned(&mut self, ability: AbilityId, learned: i32);
    fn set_ability_used(&mut self, ability: AbilityId, used: i32);
    /// 4d L4 (`glglobalsettings`), declared in 4d's F7 \[fixed 4d\].
    fn save_settings_if_changed(&mut self) -> i32;
    fn widescreen_enabled(&mut self) -> bool;
    /// `func_800C6E58` (NEW; caller 4c `actors::player::lifecycle`): empty.
    fn abilities_hook(&mut self);
    /// `func_800DAA1C`, `func_800DAA28` (NEW; caller 4d L7 `map_state_store`).
    fn progress_word(&mut self) -> i32;
    fn set_progress_word(&mut self, word: i32);
    /// `func_800DAC78`, `func_800DB7C0`, `func_800DB83C` (NEW; callers: `collectibles`, the game select).
    fn saved_flag(&mut self, save: &[u8], flag: GameFlag) -> Option<bool>;
    fn saved_total_time(&mut self, save: &[u8]) -> Option<i32>;
    fn saved_level_time(&mut self, save: &[u8], level: LevelId) -> Option<i32>;
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_flag_constants_have_the_headers_values() {
        assert_eq!(GameFlag::ABILITY_LEARNED_FIRST, GameFlag(0x0ED));
        assert_eq!(GameFlag::ABILITY_USED_FIRST, GameFlag(0x0EE));
        assert_eq!(GameFlag::CUTSCENE_STORAGE_ACTIVE, GameFlag(0x641));
        assert_eq!(GameFlag::SKIP_MAP_STATE_STORE_ONCE, GameFlag(0x647));
        assert_eq!(GameFlag::MAP_STATE_STORE_OFF, GameFlag(0x650));
        assert_eq!(GameFlag::KICKBALL_NO_JUMP, GameFlag(0x65A));
        assert_eq!(GameFlag::MOVER_OFF, GameFlag(0x664));
        assert_eq!(GameFlag::START_UNDERWATER, GameFlag(0x6B5));
        assert_eq!(GameFlag::HEALTH_DISPLAY_SUPPRESSED, GameFlag(0x6B6));
        assert_eq!(GameFlag::FORCE_CUTSCENE_WARP, GameFlag(0xA52));
        assert_eq!(GameFlag::GLOBAL_FLAGS_CHANGED, GameFlag(0xD54));
    }

    #[test]
    fn the_block_lengths_and_the_play_time_range() {
        assert_eq!(GameFlags::BLOCK_LENGTHS, [176, 22, 32]);
        assert_eq!(PlayTime::FIRST_LEVEL, 0x0E);
        assert_eq!(PlayTime::LEVEL_COUNT, 14);
        assert_eq!(PlayTime::SAVE_LEN, 0x1C);
    }

    use super::*;

    /// Flags with every block present and zeroed.
    fn flags() -> GameFlags {
        let mut flags = GameFlags::default();
        for (block, length) in GameFlags::BLOCK_LENGTHS.into_iter().enumerate() {
            flags.blocks[block] = Some(vec![0; length]);
        }
        flags
    }

    /// Progress with every block present and zeroed.
    fn fresh_progress() -> Progress {
        Progress {
            flags: flags(),
            ..Progress::default()
        }
    }

    #[test]
    fn each_range_has_its_ends_and_one_flag_outside() {
        // (first flag, last flag, flag before, flag after)
        let ranges = [
            (0x00, 0x1F, None, Some(0x20)),
            (0x29, 0x5A4, Some(0x28), Some(0x5A5)),
            (0x641, 0x6EC, Some(0x640), Some(0x6ED)),
            (0x9C5, 0xAC3, Some(0x9C4), Some(0xAC4)),
            (0xBB9, 0xC15, Some(0xBB8), Some(0xC16)),
            (0xD49, 0xD74, Some(0xD48), Some(0xD75)),
        ];
        for (first, last, before, after) in ranges {
            for flag in [first, last] {
                let mut flags = flags();
                flags.set(GameFlag(flag));
                assert!(flags.get(GameFlag(flag)), "{flag:#x} is set");
                flags.clear(GameFlag(flag));
                assert!(!flags.get(GameFlag(flag)), "{flag:#x} is clear");
            }
            for flag in before.into_iter().chain(after) {
                let mut flags = flags();
                flags.set(GameFlag(flag));
                assert!(!flags.get(GameFlag(flag)), "{flag:#x} is in no range");
                assert_eq!(flags.word, 0);
                assert!(flags.global.iter().chain(&flags.extra).all(|&b| b == 0));
                assert!(flags.blocks.iter().flatten().flatten().all(|&b| b == 0));
            }
        }
    }

    #[test]
    fn a_block_counts_its_flags_from_bit_one() {
        let mut flags = flags();
        flags.set(GameFlag(0x29));
        assert_eq!(flags.blocks[0].as_ref().unwrap()[0], 0b10);
        flags.set(GameFlag(0x5A4));
        assert_eq!(flags.blocks[0].as_ref().unwrap()[175], 0x10);
        flags.set(GameFlag(0x641));
        assert_eq!(flags.blocks[1].as_ref().unwrap()[0], 0b10);
        flags.set(GameFlag(0x9C5));
        assert_eq!(flags.blocks[2].as_ref().unwrap()[0], 0b10);
        flags.set(GameFlag(0xBB9));
        assert_eq!(flags.global[0], 0b10);
        flags.set(GameFlag(0xD49));
        assert_eq!(flags.extra[0], 0b10);
    }

    #[test]
    fn the_word_holds_flag_n_in_bit_n() {
        let mut flags = flags();
        flags.set(GameFlag(0));
        flags.set(GameFlag(0x1F));
        assert_eq!(flags.word, 0x8000_0001);
        flags.clear(GameFlag(0));
        assert_eq!(flags.word, 0x8000_0000);
    }

    #[test]
    fn any_non_zero_value_sets() {
        for value in [1, 2, -1, i32::MIN] {
            let mut flags = flags();
            flags.store(GameFlag(0x30), value);
            assert!(flags.get(GameFlag(0x30)), "{value}");
        }
        let mut flags = flags();
        flags.store(GameFlag(0x30), 0);
        assert!(!flags.get(GameFlag(0x30)));
    }

    #[test]
    fn replace_returns_the_old_value() {
        let mut flags = flags();
        assert!(!flags.replace(GameFlag(0x30), 1));
        assert!(flags.replace(GameFlag(0x30), 0));
        assert!(!flags.get(GameFlag(0x30)));
    }

    #[test]
    fn a_global_flag_that_changes_sets_the_changed_flag() {
        let changed = GameFlag::GLOBAL_FLAGS_CHANGED;
        let mut flags = flags();
        flags.store(GameFlag(0xBBA), 0);
        assert!(!flags.get(changed), "0 over 0 is no change");
        flags.store(GameFlag(0xBBA), 1);
        assert!(flags.get(changed), "1 over 0 is a change");
        flags.clear(changed);
        flags.store(GameFlag(0xBBA), 1);
        assert!(!flags.get(changed), "1 over 1 is no change");
        flags.store(GameFlag(0xBBA), 2);
        assert!(flags.get(changed), "2 over a set flag counts as a change");
        assert!(flags.get(GameFlag(0xBBA)));
        flags.clear(changed);
        flags.store(GameFlag(0x30), 1);
        assert!(!flags.get(changed), "only the global range tests");
    }

    #[test]
    #[should_panic(expected = "progress: flag of a missing block")]
    fn a_read_of_a_missing_block_panics() {
        let _ = GameFlags::default().get(GameFlag(0x29));
    }

    #[test]
    #[should_panic(expected = "progress: flag of a missing block")]
    fn a_store_into_a_missing_block_panics() {
        GameFlags::default().store(GameFlag(0x9C5), 1);
    }

    #[test]
    fn a_missing_block_matters_only_in_its_range() {
        let mut flags = GameFlags::default();
        assert!(!flags.get(GameFlag(0x2000)));
        flags.set(GameFlag(1));
        flags.set(GameFlag(0xBB9));
        assert!(flags.get(GameFlag(1)) && flags.get(GameFlag(0xBB9)));
    }

    #[test]
    fn abilities_are_two_flag_ranges() {
        let mut progress = fresh_progress();
        progress.set_ability_learned(AbilityId(3), 1);
        assert!(progress.ability_learned(AbilityId(3)));
        assert!(progress.flags.get(GameFlag(0xED + 3)));
        assert!(!progress.ability_used(AbilityId(3)));
        progress.set_ability_used(AbilityId(3), 5);
        assert!(progress.flags.get(GameFlag(0xEE + 3)));
        // The "used" flag of ability a is the "learned" flag of a + 1.
        assert!(progress.ability_learned(AbilityId(4)));
    }

    #[test]
    fn a_flag_sum_keeps_the_low_16_bits() {
        assert_eq!(GameFlag(0xED).offset(0x50), GameFlag(0x13D));
        assert_eq!(GameFlag(0xED).offset(-0xEE), GameFlag(0xFFFF));
        assert_eq!(GameFlag(0xED).offset(0x10000), GameFlag(0xED));
    }

    #[test]
    fn the_starting_abilities_and_all_abilities() {
        let mut progress = fresh_progress();
        progress.grant_starting_abilities();
        let learned: Vec<i32> = (0..0x50)
            .filter(|&a| progress.flags.get(GameFlag(0xED + a as u16)))
            .collect();
        assert!(learned.contains(&0x31) && learned.contains(&0x13));
        assert!(!learned.contains(&0x14));
        let mut all = fresh_progress();
        all.grant_all_abilities();
        for ability in 0..0x3C {
            assert!(all.ability_learned(AbilityId(ability)), "{ability:#x}");
        }
        for ability in 0x3C..0x50 {
            assert!(all.ability_used(AbilityId(ability)), "{ability:#x}");
        }
        // The "used" flag of a is the "learned" flag of a + 1: flag 0x129,
        // between the two ranges, is neither written nor set.
        assert!(!all.ability_used(AbilityId(0x3B)) && !all.ability_learned(AbilityId(0x3C)));
    }

    #[test]
    fn the_reset_list_clears_its_flags() {
        let mut progress = fresh_progress();
        progress.tables.reset_flags = [GameFlag(0x6C9)];
        progress.flags.set(GameFlag(0x6C9));
        progress.flags.set(GameFlag(0x6CA));
        progress.clear_reset_flags();
        assert!(!progress.flags.get(GameFlag(0x6C9)));
        assert!(progress.flags.get(GameFlag(0x6CA)));
    }

    #[test]
    fn the_first_block_reset_allocates_or_zeroes() {
        let mut progress = Progress::default();
        progress.reset_first_block();
        assert_eq!(progress.flags.blocks[0], Some(vec![0; 176]));
        progress.flags.blocks[0].as_mut().unwrap()[7] = 0xFF;
        progress.reset_first_block();
        assert_eq!(progress.flags.blocks[0], Some(vec![0; 176]));
        assert_eq!(progress.flags.blocks[1], None);
    }

    #[test]
    fn the_total_rounds_the_float_sum_before_each_truncation() {
        let mut time = PlayTime::default();
        assert_eq!(time.total(), 0);
        time.seconds[0] = 1.9;
        time.seconds[1] = 2.9;
        // 0 + 1.9 -> 1; 1 + 2.9 = 3.9 -> 3 (not 4.8 -> 4).
        assert_eq!(time.total(), 3);
        // Above 2^24 the float sum cannot hold the odd second: the running
        // sum of 2^24 and 1.0 rounds back to 2^24.
        time.seconds = [0.0; 14];
        time.seconds[0] = 16_777_216.0;
        time.seconds[1] = 1.0;
        assert_eq!(time.total(), 16_777_216);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn the_total_stops_where_the_conversion_stops() {
        let mut time = PlayTime::default();
        time.seconds[13] = 3.0e9;
        let _ = time.total();
    }

    #[test]
    fn a_level_has_its_time_as_a_halfword() {
        let mut time = PlayTime::default();
        time.seconds[0] = 65_535.9;
        time.seconds[13] = 0.999;
        assert_eq!(time.level_seconds(LevelId(0xE)), 0xFFFF);
        assert_eq!(time.level_seconds(LevelId(0x1B)), 0);
        time.seconds[1] = 65_536.0 + 7.5;
        assert_eq!(time.level_seconds(LevelId(0xF)), 7);
    }

    #[test]
    #[should_panic(expected = "play time of a level outside the fourteen")]
    fn a_level_below_the_fourteen_panics() {
        let _ = PlayTime::default().level_seconds(LevelId(0xD));
    }

    #[test]
    #[should_panic(expected = "play time of a level outside the fourteen")]
    fn a_level_above_the_fourteen_panics() {
        let _ = PlayTime::default().level_seconds(LevelId(0x1C));
    }

    #[test]
    fn the_save_section_is_fourteen_big_endian_halfwords() {
        let mut time = PlayTime::default();
        time.seconds[0] = 258.7;
        time.seconds[13] = 65_535.0;
        time.seconds[5] = 65_537.0;
        let mut bytes = [0xAA; PlayTime::SAVE_LEN];
        time.write_save(&mut bytes);
        assert_eq!(&bytes[..2], [1, 2]);
        assert_eq!(&bytes[26..], [0xFF, 0xFF]);
        assert_eq!(&bytes[10..12], [0, 1]);
        let mut read = PlayTime { seconds: [9.0; 14] };
        read.read_save(&bytes);
        assert_eq!(read.seconds[0], 258.0);
        assert_eq!(read.seconds[13], 65_535.0);
        assert_eq!(read.seconds[5], 1.0);
        read.read_save(&bytes[..5]);
        assert_eq!(&read.seconds[..3], [258.0, 0.0, 0.0]);
        assert_eq!(read.seconds[3], 0.0);
        read.read_save(&[]);
        assert_eq!(read, PlayTime::default());
    }

    #[test]
    fn a_save_longer_than_the_section_reads_fourteen_times() {
        let bytes = [0, 1].repeat(20);
        let mut time = PlayTime::default();
        time.read_save(&bytes);
        assert_eq!(time.seconds, [1.0; 14]);
    }

    #[test]
    fn a_time_past_the_halfword_is_cut_when_saved() {
        let mut time = PlayTime::default();
        time.seconds[2] = 70_000.0;
        let mut bytes = [0; PlayTime::SAVE_LEN];
        time.write_save(&mut bytes);
        assert_eq!(u16::from_be_bytes([bytes[4], bytes[5]]), 70_000u32 as u16);
    }

    #[test]
    fn a_counter_in_the_word_reads_flag_n_as_bit_n() {
        let mut flags = flags();
        flags.word = 0b1011_0000;
        assert_eq!(flags.counter(GameFlag(4), 4), 0b1011);
        assert_eq!(flags.counter(GameFlag(5), 2), 0b01);
        assert_eq!(flags.counter(GameFlag(4), 0), 0);
        assert_eq!(flags.counter(GameFlag(4), -3), 0);
        // Outside every range: 0.
        assert_eq!(flags.counter(GameFlag(0x20), 4), 0);
    }

    #[test]
    fn a_counter_in_the_word_wraps_its_shifts_modulo_32() {
        let mut flags = flags();
        flags.word = 0x8000_0001;
        // Flags 0x1F, 0x20 (bit 0 again, the shift count wraps), 0x21.
        assert_eq!(flags.counter(GameFlag(0x1F), 3), 0b011);
        flags.word = 0x8000_0000;
        assert_eq!(flags.counter(GameFlag(0), 33), i32::MIN);
    }

    #[test]
    fn a_counter_in_a_block_round_trips() {
        let mut flags = flags();
        flags.set_counter(GameFlag(0x30), 0b1011, 4);
        assert!(flags.get(GameFlag(0x30)) && flags.get(GameFlag(0x31)));
        assert!(!flags.get(GameFlag(0x32)) && flags.get(GameFlag(0x33)));
        assert_eq!(flags.counter(GameFlag(0x30), 4), 0b1011);
        // Bits above the field are cut.
        flags.set_counter(GameFlag(0x30), 0xFF, 2);
        assert_eq!(flags.counter(GameFlag(0x30), 4), 0b1011 | 0b11);
        // A field may cross a byte of the block.
        flags.set_counter(GameFlag(0x2F), 0b1_0000_0001, 9);
        assert_eq!(flags.counter(GameFlag(0x2F), 9), 0b1_0000_0001);
    }

    #[test]
    fn a_counter_in_the_extra_bytes_and_a_field_that_ends_at_the_store() {
        let mut flags = flags();
        // The last flag of the extra range is bit 0x2C of 48; 0xD74 is the last.
        flags.set_counter(GameFlag(0xD74), 1, 1);
        assert_eq!(flags.counter(GameFlag(0xD74), 1), 1);
        flags.set_counter(GameFlag(0xD49), 0b101, 3);
        assert_eq!(flags.extra[0], 0b1010);
    }

    #[test]
    fn the_word_range_stores_flag_by_flag_through_store() {
        let mut flags = flags();
        flags.set_counter(GameFlag(0x1E), 0b1111, 4);
        // Flags 0x1E, 0x1F in the word; 0x20 and 0x21 in no range.
        assert_eq!(flags.word, 0xC000_0000);
        // A field from the word's end into block 0: flag 0x29 is bit 1.
        let mut flags = self::flags();
        flags.set_counter(GameFlag(0x1F), u32::MAX as i32, 0x12);
        assert!(flags.get(GameFlag(0x1F)) && flags.get(GameFlag(0x29)));
        assert!(flags.get(GameFlag(0x2A)));
        // The raw masked value reaches the global change test as an integer.
        let mut flags = self::flags();
        flags.set_counter(GameFlag(0), -1, 0xBBA);
        assert!(flags.get(GameFlag(0xBB9)));
        assert!(flags.get(GameFlag::GLOBAL_FLAGS_CHANGED));
    }

    #[test]
    fn a_counter_into_the_global_range_tests_the_whole_field() {
        let changed = GameFlag::GLOBAL_FLAGS_CHANGED;
        let mut flags = flags();
        flags.set_counter(GameFlag(0xBB9), 0, 3);
        assert!(!flags.get(changed), "0 over 0");
        flags.set_counter(GameFlag(0xBB9), 5, 3);
        assert!(flags.get(changed), "5 over 0");
        flags.clear(changed);
        flags.set_counter(GameFlag(0xBB9), 5, 3);
        assert!(!flags.get(changed), "5 over 5");
        // The raw value is compared as an integer: 0xD does not equal the
        // field 5 although both give the same three bits.
        flags.set_counter(GameFlag(0xBB9), 0xD, 3);
        assert!(flags.get(changed), "0xD over 5");
        assert_eq!(flags.counter(GameFlag(0xBB9), 3), 5);
        // A length of zero stores nothing but still tests: 1 over an empty field.
        flags.clear(changed);
        flags.set_counter(GameFlag(0xBB9), 0, 0);
        assert!(!flags.get(changed));
        flags.set_counter(GameFlag(0xBB9), 1, 0);
        assert!(flags.get(changed));
    }

    #[test]
    fn a_counter_that_stores_nothing_does_not_touch_a_missing_block() {
        let mut flags = GameFlags::default();
        assert_eq!(flags.counter(GameFlag(0x30), 0), 0);
        assert_eq!(flags.counter(GameFlag(0x30), -1), 0);
        flags.set_counter(GameFlag(0x30), 7, 0);
        flags.set_counter(GameFlag(0x9C5), 7, -4);
        assert_eq!(flags.count_set(GameFlag(0x30), 0), 0);
    }

    #[test]
    #[should_panic(expected = "progress: flag of a missing block")]
    fn a_counter_of_a_missing_block_panics() {
        let _ = GameFlags::default().counter(GameFlag(0x641), 1);
    }

    #[test]
    #[should_panic(expected = "progress: flag of a missing block")]
    fn a_set_counter_of_a_missing_block_panics() {
        GameFlags::default().set_counter(GameFlag(0x641), 1, 1);
    }

    #[test]
    #[should_panic(expected = "progress: counter field past the end of its store")]
    fn a_counter_past_the_end_of_a_block_panics() {
        // Block 1 has 22 bytes = 176 bits; flag 0x6EC is bit 0xAC.
        let _ = flags().counter(GameFlag(0x6EC), 5);
    }

    #[test]
    #[should_panic(expected = "progress: counter field past the end of its store")]
    fn a_set_counter_past_the_end_of_the_global_bytes_panics() {
        flags().set_counter(GameFlag(0xC15), 1, 4);
    }

    #[test]
    fn a_field_up_to_the_last_bit_of_a_store_fits() {
        let mut flags = flags();
        // The global bytes hold 96 bits; flag 0xC15 is bit 93: three more.
        flags.set_counter(GameFlag(0xC15), 0b1111, 3);
        assert_eq!(flags.global[11], 0b1110_0000);
        assert_eq!(flags.counter(GameFlag(0xC15), 3), 0b111);
    }

    #[test]
    fn increment_adds_one_and_cuts_to_the_field() {
        let mut flags = flags();
        assert_eq!(flags.increment_counter(GameFlag(0x30), 3), 1);
        assert_eq!(flags.increment_counter(GameFlag(0x30), 3), 2);
        flags.set_counter(GameFlag(0x30), 7, 3);
        // The result is the sum, the store keeps the field's bits.
        assert_eq!(flags.increment_counter(GameFlag(0x30), 3), 8);
        assert_eq!(flags.counter(GameFlag(0x30), 3), 0);
        // In no range: the sum is 1 and nothing is stored.
        assert_eq!(flags.increment_counter(GameFlag(0x20), 3), 1);
    }

    #[test]
    fn count_set_counts_across_the_ranges() {
        let mut flags = flags();
        for flag in [0x1E, 0x1F, 0x29, 0x2B] {
            flags.set(GameFlag(flag));
        }
        assert_eq!(flags.count_set(GameFlag(0x1E), 12), 3);
        assert_eq!(flags.count_set(GameFlag(0x1E), 0), 0);
        assert_eq!(flags.count_set(GameFlag(0x1E), -2), 0);
        // A flag number past 0xFFFF is in no range.
        assert_eq!(flags.count_set(GameFlag(0xFFFE), 8), 0);
    }

    #[test]
    fn the_blocks_are_allocated_zeroed_and_freed() {
        let mut flags = GameFlags::default();
        for block in 0..3 {
            flags.reset_block(block);
            assert_eq!(
                flags.blocks[block],
                Some(vec![0; GameFlags::BLOCK_LENGTHS[block]])
            );
        }
        flags.blocks[1].as_mut().unwrap()[3] = 9;
        flags.reset_block(1);
        assert_eq!(flags.blocks[1], Some(vec![0; 22]));
        flags.free_blocks();
        assert_eq!(flags.blocks, [None, None, None]);
        flags.free_blocks();
        assert_eq!(flags.blocks, [None, None, None]);
    }

    #[test]
    #[should_panic(expected = "progress: flag block above 2")]
    fn a_block_above_two_does_not_exist() {
        GameFlags::default().reset_block(3);
    }

    #[test]
    fn the_stores_are_zeroed_one_by_one() {
        let mut flags = flags();
        flags.word = 5;
        flags.global = [7; 12];
        flags.extra = [9; 6];
        flags.clear_word();
        assert_eq!((flags.word, flags.global[0], flags.extra[0]), (0, 7, 9));
        flags.clear_global();
        assert_eq!((flags.global, flags.extra[0]), ([0; 12], 9));
        flags.clear_extra();
        assert_eq!(flags.extra, [0; 6]);
    }

    #[test]
    fn the_word_is_read_and_replaced_whole() {
        let mut flags = flags();
        flags.set_word(-1);
        assert_eq!(flags.word, u32::MAX);
        assert_eq!(flags.word(), -1);
        flags.set_word(i32::MIN);
        assert!(flags.get(GameFlag(0x1F)) && !flags.get(GameFlag(0x1E)));
    }

    #[test]
    fn the_global_bytes_are_handed_out() {
        let mut flags = flags();
        flags.global_bytes()[3] = 0x55;
        assert_eq!(flags.global[3], 0x55);
        assert_eq!(flags.global_bytes().len(), 12);
    }

    #[test]
    fn the_first_block_goes_to_and_from_a_save_buffer() {
        assert_eq!(GameFlags::first_block_len(), 176);
        let mut flags = flags();
        let source: Vec<u8> = (0..200).map(|n| n as u8).collect();
        flags.load_first_block(&source);
        assert_eq!(flags.blocks[0].as_ref().unwrap()[..], source[..176]);
        // A shorter source leaves the rest of the block.
        flags.load_first_block(&[0xFF; 4]);
        let block = flags.blocks[0].as_ref().unwrap();
        assert_eq!(block[..5], [0xFF, 0xFF, 0xFF, 0xFF, 4]);
        let mut target = vec![0xAA; 180];
        flags.store_first_block(&mut target);
        assert_eq!(target[..176], flags.blocks[0].as_ref().unwrap()[..]);
        assert_eq!(target[176..], [0xAA; 4]);
    }

    #[test]
    #[should_panic(expected = "progress: the first flag block is missing")]
    fn loading_into_a_missing_first_block_panics() {
        GameFlags::default().load_first_block(&[1]);
    }

    #[test]
    #[should_panic(expected = "progress: the first flag block is missing")]
    fn storing_a_missing_first_block_panics() {
        GameFlags::default().store_first_block(&mut [0; 176]);
    }

    #[test]
    #[should_panic(expected = "progress: save buffer shorter than the first flag block")]
    fn storing_into_a_short_buffer_panics() {
        flags().store_first_block(&mut [0; 175]);
    }

    #[test]
    fn a_buffer_of_exactly_the_blocks_length_is_enough() {
        let mut flags = flags();
        flags.blocks[0].as_mut().unwrap()[175] = 0x7E;
        let mut target = [0; 176];
        flags.store_first_block(&mut target);
        assert_eq!(target[175], 0x7E);
    }

    use crate::actors::framework::array::ActorIndex;
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::framework::world::{AssetRef, VertexBufferRef};
    use bt_core::math::vec3::Vec3;

    /// A world with the progress state and a log of the calls out.
    #[derive(Default)]
    struct LogWorld {
        progress: Progress,
        log: Vec<String>,
    }

    impl ProgressState for LogWorld {
        fn progress(&self) -> &Progress {
            &self.progress
        }
        fn progress_mut(&mut self) -> &mut Progress {
            &mut self.progress
        }
    }

    impl MusicWorld for LogWorld {
        #[allow(unused_variables)]
        fn fade_track(&mut self, track: i32, volume: i32, step: i32) {
            unreachable!("MusicWorld::fade_track is not called by this test world")
        }
        #[allow(unused_variables)]
        fn start_track_at(&mut self, track: i32, volume: i32) {
            unreachable!("MusicWorld::start_track_at is not called by this test world")
        }
        #[allow(unused_variables)]
        fn remove_duck(&mut self, request: u32) {
            unreachable!("MusicWorld::remove_duck is not called by this test world")
        }
        fn stop_theme(&mut self) {
            unreachable!("MusicWorld::stop_theme is not called by this test world")
        }

        fn stop_track(&mut self, _: i32) {
            unreachable!("MusicWorld::stop_track is not called by this test world")
        }

        fn set_track_tempo(&mut self, _: i32, _: i32) {
            unreachable!("MusicWorld::set_track_tempo is not called by this test world")
        }

        fn switch_level_theme(&mut self, _: i32) {
            unreachable!("MusicWorld::switch_level_theme is not called by this test world")
        }

        fn start_track(&mut self, _: i32) {
            unreachable!()
        }
        fn start_track_if_free(&mut self, track: i32) {
            self.log.push(format!("track {track:#x}"));
        }

        #[allow(unused_variables)]
        fn update_music(&mut self) {
            unreachable!("MusicWorld::update_music is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_theme_volume_enabled(&mut self, on: bool) {
            unreachable!("MusicWorld::set_theme_volume_enabled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_theme_volume(&mut self, volume: f32) {
            unreachable!("MusicWorld::set_theme_volume is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_default_pair(&mut self, on: bool, value: f32) {
            unreachable!("MusicWorld::set_default_pair is not called by this test world")
        }
        #[allow(unused_variables)]
        fn preload_level_theme(&mut self, map: crate::world::manager::MapId) {
            unreachable!("MusicWorld::preload_level_theme is not called by this test world")
        }
    }

    impl FrameworkWorld for LogWorld {
        #[allow(unused_variables)]
        fn marker_alive(&mut self, marker: crate::actors::framework::markers::MarkerId) -> bool {
            unreachable!("FrameworkWorld::marker_alive is not called by this test world")
        }
        #[allow(unused_variables)]
        fn send_message(
            &mut self,
            marker: crate::actors::framework::markers::MarkerId,
            message: crate::actors::framework::messages::Message,
            argument: i32,
        ) -> i32 {
            unreachable!("FrameworkWorld::send_message is not called by this test world")
        }
        fn draw_actor(&mut self, _: MarkerId, _: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!()
        }
        fn target_points(&mut self, _: ActorIndex) -> Vec<Vec3> {
            unreachable!()
        }
        fn dispatch_contact(
            &mut self,
            _: MarkerId,
            _: Option<MarkerId>,
            _: crate::actors::framework::handlers::ContactSlot,
        ) {
            unreachable!()
        }
        fn other_vertices_for(
            &mut self,
            _: ActorIndex,
            _: Option<AssetRef>,
        ) -> Option<VertexBufferRef> {
            unreachable!()
        }
        fn measure_model(&mut self, _: ActorIndex) {
            unreachable!("FrameworkWorld::measure_model is not called by LogWorld")
        }
        fn acquire_resources(&mut self, _: ActorIndex) {
            unreachable!("FrameworkWorld::acquire_resources is not called by LogWorld")
        }
        fn model_of(&mut self, _: MarkerId) -> Option<AssetRef> {
            unreachable!("FrameworkWorld::model_of is not called by LogWorld")
        }
        fn custom_hit_bounds(&mut self, _: ActorIndex) -> (f32, Vec3) {
            unreachable!("FrameworkWorld::custom_hit_bounds is not called by LogWorld")
        }
        fn release_resources(&mut self, _: ActorIndex) {
            unreachable!()
        }
        fn cached_model_of(&mut self, _: MarkerId) -> Option<AssetRef> {
            unreachable!()
        }
        fn vertices_for(&mut self, _: ActorIndex, _: Option<AssetRef>) -> Option<VertexBufferRef> {
            unreachable!()
        }
        fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
            unreachable!()
        }
        fn marker_bounds(&mut self, _: MarkerId) -> (f32, Vec3) {
            unreachable!()
        }
        fn release_stale_resources(&mut self, _: bool) {
            unreachable!()
        }
        fn broadcast_message(&mut self, message: Message, argument: i32) {
            self.log
                .push(format!("message {:#x} {argument}", message.0));
        }

        #[allow(unused_variables)]
        fn update_world_objects(&mut self) {
            unreachable!("FrameworkWorld::update_world_objects is not called by this test world")
        }
        #[allow(unused_variables)]
        fn finish_frame(&mut self) {
            unreachable!("FrameworkWorld::finish_frame is not called by this test world")
        }
        #[allow(unused_variables)]
        fn spawn_after_load(&mut self) {
            unreachable!("FrameworkWorld::spawn_after_load is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_spawn_after_load(&mut self, value: i32) {
            unreachable!("FrameworkWorld::set_spawn_after_load is not called by this test world")
        }
        #[allow(unused_variables)]
        fn reset_world_objects(&mut self) {
            unreachable!("FrameworkWorld::reset_world_objects is not called by this test world")
        }
        fn vertex_list_of(&mut self, _: ActorIndex) -> Option<bt_assets::model::VertexList> {
            unreachable!()
        }
        fn fill_draw_lists_with_actors(
            &mut self,
            _list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(
                "FrameworkWorld::fill_draw_lists_with_actors is not called by this test world"
            )
        }
    }

    impl VerifyWorld for LogWorld {
        fn apply_tamper_flag_writes(&mut self) {
            self.log.push("fill 2".into());
        }
        fn apply_tamper_marker_flags(&mut self) {
            self.log.push("fill 1".into());
        }
    }

    fn log_world() -> LogWorld {
        LogWorld {
            progress: fresh_progress(),
            log: Vec::new(),
        }
    }

    #[test]
    fn the_first_use_of_an_ability_plays_the_jingle_once() {
        let mut world = log_world();
        use_ability(&mut world, AbilityId(5));
        assert_eq!(world.log, ["track 0xe"]);
        assert!(world.progress.ability_used(AbilityId(5)));
        use_ability(&mut world, AbilityId(5));
        assert_eq!(world.log, ["track 0xe"], "the second use is silent");
    }

    #[test]
    fn the_ability_0x42_is_marked_used_without_a_jingle() {
        let mut world = log_world();
        use_ability(&mut world, AbilityId(0x42));
        assert!(world.log.is_empty());
        assert!(world.progress.ability_used(AbilityId(0x42)));
        for ability in [0x41, 0x43] {
            use_ability(&mut world, AbilityId(ability));
        }
        assert_eq!(world.log, ["track 0xe", "track 0xe"]);
    }

    #[test]
    fn a_learned_ability_is_announced_only_when_set() {
        let mut world = log_world();
        learn_ability_announced(&mut world, AbilityId(7), 1);
        assert!(world.progress.ability_learned(AbilityId(7)));
        assert_eq!(world.log, ["message 0x1a 7"]);
        learn_ability_announced(&mut world, AbilityId(7), 0);
        assert!(!world.progress.ability_learned(AbilityId(7)));
        learn_ability_announced(&mut world, AbilityId(8), -1);
        assert_eq!(world.log, ["message 0x1a 7", "message 0x1a 8"]);
    }

    #[test]
    fn the_second_and_third_block_reset_then_run_their_fill() {
        let mut world = LogWorld::default();
        reset_second_block(&mut world);
        reset_third_block(&mut world);
        assert_eq!(world.log, ["fill 2", "fill 1"]);
        assert_eq!(world.progress.flags.blocks[0], None);
        assert_eq!(world.progress.flags.blocks[1], Some(vec![0; 22]));
        assert_eq!(world.progress.flags.blocks[2], Some(vec![0; 32]));
    }

    /// A save image with one section lookup the test sets.
    struct Image {
        section: Option<(usize, usize)>,
        asked: Vec<i32>,
    }

    impl SaveDataWorld for Image {
        fn save_section(&mut self, _: &[u8], section: i32) -> Option<(usize, usize)> {
            self.asked.push(section);
            self.section
        }
    }

    fn image(section: Option<(usize, usize)>) -> Image {
        Image {
            section,
            asked: Vec::new(),
        }
    }

    #[test]
    fn a_saved_flag_is_a_bit_of_the_section_counted_from_flag_0x28() {
        let mut save = [0u8; 64];
        save[10 + 1] = 0b0000_0100; // flag 0x28 + 8 + 2
        let mut world = image(Some((10, 22)));
        assert_eq!(saved_flag(&mut world, &save, GameFlag(0x32)), Some(true));
        assert_eq!(saved_flag(&mut world, &save, GameFlag(0x33)), Some(false));
        assert_eq!(world.asked, [6, 6]);
        assert_eq!(saved_flag(&mut image(None), &save, GameFlag(0x32)), None);
    }

    #[test]
    fn a_saved_flag_below_0x29_reads_before_the_section() {
        let mut save = [0u8; 64];
        save[10] = 0x80;
        save[9] = 0x01;
        let mut world = image(Some((10, 22)));
        // Flag 0x21 is bit -7: byte -7 / 8 = 0 (truncated), bit -7 & 7 = 1.
        assert_eq!(saved_flag(&mut world, &save, GameFlag(0x21)), Some(false));
        save[10] = 0x02;
        assert_eq!(saved_flag(&mut world, &save, GameFlag(0x21)), Some(true));
        // Flag 0x20 is bit -8: byte -1, bit 0.
        assert_eq!(saved_flag(&mut world, &save, GameFlag(0x20)), Some(true));
    }

    #[test]
    #[should_panic(expected = "progress: saved_flag reads outside the save image")]
    fn a_saved_flag_outside_the_image_panics() {
        saved_flag(&mut image(Some((0, 4))), &[0; 8], GameFlag(0x20));
    }

    #[test]
    fn the_saved_times_are_big_endian_halfwords() {
        let mut save = [0u8; 40];
        save[8..16].copy_from_slice(&[0, 1, 1, 0, 0xFF, 0xFF, 0, 2]);
        let mut world = image(Some((8, 8)));
        assert_eq!(
            saved_total_time(&mut world, &save),
            Some(1 + 256 + 65535 + 2)
        );
        assert_eq!(world.asked, [3]);
        assert_eq!(
            saved_total_time(&mut image(Some((8, 9))), &save),
            Some(1 + 256 + 65535 + 2)
        );
        assert_eq!(saved_total_time(&mut image(Some((8, 0))), &save), Some(0));
        assert_eq!(saved_total_time(&mut image(None), &save), None);
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0xE)), Some(1));
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0xF)), Some(256));
        assert_eq!(
            saved_level_time(&mut world, &save, LevelId(0x10)),
            Some(65535)
        );
        assert_eq!(
            saved_level_time(&mut image(None), &save, LevelId(0xE)),
            None
        );
    }

    #[test]
    fn a_saved_level_time_reads_one_halfword_past_the_count_and_before_the_start() {
        let mut save = [0u8; 40];
        save[6..8].copy_from_slice(&[0, 7]);
        save[8..12].copy_from_slice(&[0, 1, 0, 2]);
        save[12..14].copy_from_slice(&[0, 9]);
        // Two times: levels 0xE and 0xF; level 0x10 (count) passes the test
        // and reads the halfword after the section, level 0x11 is refused.
        let mut world = image(Some((8, 4)));
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0xF)), Some(2));
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0x10)), Some(9));
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0x11)), None);
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0xFF)), None);
        // Level 0xD is index -1: the halfword before the section.
        assert_eq!(saved_level_time(&mut world, &save, LevelId(0xD)), Some(7));
    }

    #[test]
    #[should_panic(expected = "progress: saved_level_time reads outside the save image")]
    fn a_saved_level_time_before_the_image_panics() {
        saved_level_time(&mut image(Some((0, 4))), &[0; 8], LevelId(0xD));
    }

    #[test]
    #[should_panic(expected = "progress: saved_total_time reads outside the save image")]
    fn a_time_section_past_the_image_panics() {
        saved_total_time(&mut image(Some((4, 8))), &[0; 8]);
    }

    #[test]
    fn zero_is_no_flag() {
        assert_eq!(GameFlag::from_raw(0), None);
        assert_eq!(GameFlag::from_raw(1), Some(GameFlag(1)));
        assert_eq!(GameFlag::from_raw(0xFFFF), Some(GameFlag(0xFFFF)));
        assert_eq!(GameFlag::to_raw(None), 0);
        assert_eq!(GameFlag::to_raw(Some(GameFlag(0x2A))), 0x2A);
    }
}
