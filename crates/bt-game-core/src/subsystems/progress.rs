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
//! Not ported in this part: `func_800C6DA0` (`use_ability`) and
//! `func_800C7074` (`learn_ability_announced`), which need a method of a
//! service trait that no step has declared yet (`MusicWorld::
//! start_track_if_free` and `FrameworkWorld::broadcast_message`); the
//! coordinator adds them on main. The rest of the module (the counters, the
//! block allocation, the save image's readers) is the next part's.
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
//! - **`func_800DADEC` of a level outside the fourteen** panics with "play
//!   time of a level outside the fourteen" (the original reads beside the
//!   array; DEVIATIONS, glitch candidate; P2-50).

use crate::actors::framework::world::{EngineWorld, PlayerWorld};
use crate::actors::player::AbilityId;
use crate::session::SessionWorld;
use crate::world::manager::{LevelId, ManagerWorld};
use bt_core::collections::{bit_array_get, bit_array_set};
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

/// The save files' slots (4d L4 `progress::save_slots`, T1;
/// `D_80127618`). **Provisional declaration of wave 4b's step K0-D**
/// (R-leaf, P4-07: Q-4dL4-17): the owner is 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveSlots {}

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

    /// The reset of block `block` (`func_800DA054` with the block's
    /// length): allocates it if it is missing, then zeroes it. Ported in this
    /// part because [`Progress::reset_first_block`] needs it; the next part
    /// gives it its entry point and the other two blocks' resets.
    fn reset_block(&mut self, block: usize) {
        let length = Self::BLOCK_LENGTHS[block];
        match &mut self.blocks[block] {
            Some(bytes) => bytes.fill(0),
            missing => *missing = Some(vec![0; length]),
        }
    }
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
    fn zero_is_no_flag() {
        assert_eq!(GameFlag::from_raw(0), None);
        assert_eq!(GameFlag::from_raw(1), Some(GameFlag(1)));
        assert_eq!(GameFlag::from_raw(0xFFFF), Some(GameFlag(0xFFFF)));
        assert_eq!(GameFlag::to_raw(None), 0);
        assert_eq!(GameFlag::to_raw(Some(GameFlag(0x2A))), 0x2A);
    }
}
