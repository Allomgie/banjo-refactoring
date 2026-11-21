//! Game flags and the contents of the save data (ARCHITECTURE section 4.17).
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the flag id [`GameFlag`] (T7) with the
//! constants of the flags the 4b units test (one `impl GameFlag` block per
//! group, 4b section 5.5, last row), the state [`Progress`] (S11) with
//! [`GameFlags`] (the six blocks of flags), [`PlayTime`] and
//! [`ProgressTables`], the state trait [`ProgressState`] (F11) and the service
//! trait [`ProgressWorld`] (F31 and the methods `g4/progress.md` adds by R-up).
//! The module is one file (`g4/progress.md` section 6), which the functions of
//! `core2/1EA0690.c`, `core2/1EB3750.c` and `core2/1EB45C0.c` fill.
//!
//! Original globals: `D_8011B990`, `D_8012C770`, `D_8012C780` and `D_8012C78C`
//! are [`Progress::flags`], `D_8012C7A0` is [`Progress::play_time`],
//! `D_8011B994` is [`Progress::tables`]. The save files\' slots
//! ([`Progress::save_slots`]) are 4d\'s: provisional until it ports them.

use crate::actors::player::AbilityId;
use crate::world::manager::LevelId;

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

impl GameFlags {
    /// The block lengths in bytes (`D_8012C770_n_LENGTH`; code: macros of the
    /// TU, R-1.10) \[fixed\].
    pub const BLOCK_LENGTHS: [usize; 3] = [176, 22, 32];
}

// =============================================================== F: functions

/// The state trait \[fixed 4b F11\].
pub trait ProgressState {
    fn progress(&self) -> &Progress;
    fn progress_mut(&mut self) -> &mut Progress;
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

    #[test]
    fn zero_is_no_flag() {
        assert_eq!(GameFlag::from_raw(0), None);
        assert_eq!(GameFlag::from_raw(1), Some(GameFlag(1)));
        assert_eq!(GameFlag::from_raw(0xFFFF), Some(GameFlag(0xFFFF)));
        assert_eq!(GameFlag::to_raw(None), 0);
        assert_eq!(GameFlag::to_raw(Some(GameFlag(0x2A))), 0x2A);
    }
}
