//! `subsystems::progress::world_unlocks` (TU `su/jiggy.c`, overlay `sujiggy`; the first twelve of its functions): the worlds
//! Jiggywiggy opens. A table of the eleven worlds holds each world's jiggy cost, the hidden ROM values of its puzzle picture and
//! opening cutscene, and its door data; the number of opened worlds is a 4-bit flag counter; the functions here answer how many
//! jiggies the next world still needs, whether a world's entrance may open, and play a world's opening cutscene.
//!
//! # What is ported
//!
//! Twelve functions of the TU (`l4/world_unlocks.md` C3 to C6): the hidden-value read ([`HiddenRomValue::read`]), the opened
//! count ([`opened_worlds`]), the table's length ([`WorldTable::LEN`]), the row accessors (fields of [`WorldRow`]), the opening
//! cutscene ([`play_opening_cutscene`]), the jiggies needed ([`jiggies_needed`], [`enough_jiggies`]) and the entrance test
//! ([`entrance_may_open`]). The challenge itself (the TU's other fifteen functions) is wave 5's; it reads this table.
//!
//! # State
//!
//! The table `D_808008E0_sujiggy` (ROM: eleven rows of 0x18 bytes) is read at run time by the loader of `bt_game` into
//! [`WorldTable`]; no value of it is written here. The two hidden values of a row are packed ROM offsets: they are read from the
//! ROM at every call, as the original does.
//!
//! # Equivalence decisions
//!
//! - **The five row accessors** (`sujiggy_entrypoint_2`, `_6`, `_7`, `_22`, `_23`) are fields of [`WorldRow`] behind
//!   [`WorldTable::row`], which carry their aliases; `sujiggy_entrypoint_1` (the table's length) is [`WorldTable::LEN`].
//! - **A world beyond the table** (a crafted flag counter, up to 15) makes the original read beside the table: the port panics
//!   "world beyond the world table" (glitch candidate).
//! - **The hidden value** picks the halfword of the aligned ROM word the address names: the high one when bit 1 of the address
//!   is set. A non-zero high halfword of the packed value names a second offset whose halfword is added.
//! - **The cutscene services take the map as the original's word** (`i32`): the opening's map is a hidden ROM value, a whole
//!   word, and the director's map id is 16 bits; the world that forwards to the director converts it.
//! - **`sujiggy_entrypoint_17`'s -1** (every world open) is `None`.

use crate::subsystems::progress::GameFlag;
use bt_rom::read::RomSource;

/// The counter of opened worlds (`FLAG_35C`), four bits.
const OPENED_WORLDS: GameFlag = GameFlag(0x35C);
/// The flag that is set once a world's first opening cutscene played (`FLAG_58A`).
const FIRST_OPENING_SEEN: GameFlag = GameFlag(0x58A);
/// The first world's "opened" flag (`0x392`): the world index is added.
const WORLD_OPEN_FIRST: i32 = 0x392;
/// The cutscene id of a world's opening: the world index is added (`0x7A`).
const OPENING_CUTSCENE_FIRST: i32 = 0x7A;
/// The collectible category of jiggies.
const JIGGIES: i32 = 1;
/// The short opening's map and cutscene.
const SHORT_OPENING: (i32, i32) = (0x14F, 0x67);
/// The map the keeping-music opening returns to.
const OPENING_RETURN_MAP: i32 = 0x151;
/// The sum's constant of a hidden value.
const HIDDEN_BASE: i32 = 0xA0;

/// A world (0 to 10: the order Jiggywiggy opens them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldIndex(pub u8);

/// A value the ROM hides: one or two ROM offsets packed in a word; the value is the sum of the halfwords there, plus 0xA0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiddenRomValue(pub u32);

impl HiddenRomValue {
    /// F4. `func_80800000_sujiggy`: the value, read from the ROM.
    #[doc(alias = "func_80800000_sujiggy")]
    pub fn read(self, rom: &(impl RomSource + ?Sized)) -> i32 {
        let mut sum = halfword_at(rom, self.0 & 0xFFFF);
        let second = self.0 >> 16;
        if second != 0 {
            sum += halfword_at(rom, second);
        }
        sum + HIDDEN_BASE
    }
}

/// The halfword the ROM address `offset` names: the high one of the aligned word when bit 1 is set, else the low one of the word
/// at the address itself.
fn halfword_at(rom: &(impl RomSource + ?Sized), offset: u32) -> i32 {
    if offset & 2 != 0 {
        (rom.read_word(offset & !3) >> 16) as i32
    } else {
        (rom.read_word(offset) & 0xFFFF) as i32
    }
}

/// T1. One row (0x18 bytes) of `D_808008E0_sujiggy`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldRow {
    /// The jiggies the world costs (+0x00).
    #[doc(alias = "sujiggy_entrypoint_2")]
    pub cost: u8,
    /// The puzzle picture (+0x04; the challenge's, wave 5).
    pub picture: HiddenRomValue,
    /// The challenge kind (+0x08; wave 5).
    pub challenge: u8,
    /// The time limit (+0x09; masked there; wave 5).
    pub time_limit: u8,
    /// The opening cutscene's map (+0x0C).
    pub cutscene: HiddenRomValue,
    /// The pieces given and the extra pieces of the jigsaw (+0x11, +0x12).
    #[doc(alias = "sujiggy_entrypoint_6")]
    #[doc(alias = "sujiggy_entrypoint_7")]
    pub puzzle_counts: [u8; 2],
    /// The door's style (+0x13).
    #[doc(alias = "sujiggy_entrypoint_22")]
    pub door_style: u8,
    /// The door's target (+0x14).
    #[doc(alias = "sujiggy_entrypoint_23")]
    pub door_target: u16,
}

/// T1. `D_808008E0_sujiggy`: the world table (ROM, read by `bt_game`'s loader).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldTable {
    /// The rows, one per world.
    pub rows: Vec<WorldRow>,
}

impl WorldTable {
    /// F6. `sujiggy_entrypoint_1`: the number of worlds.
    #[doc(alias = "sujiggy_entrypoint_1")]
    pub const LEN: i32 = 11;

    /// F7. The row of a world.
    ///
    /// # Panics
    ///
    /// "world beyond the world table" for a world the table has no row for.
    pub fn row(&self, world: WorldIndex) -> &WorldRow {
        self.rows
            .get(usize::from(world.0))
            .expect("world beyond the world table")
    }
}

/// What the world unlocks need of the world: the table, the flags, the collectibles, the cutscene director and the ROM.
pub trait WorldUnlockServices {
    /// `D_808008E0_sujiggy`.
    fn world_table(&self) -> &WorldTable;
    /// The ROM (`rom_read_word`, for the hidden values).
    fn rom_source(&self) -> &dyn RomSource;
    /// `func_800DA298`. A progress flag.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a progress flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA564`. A counter of `bits` flag bits from `first`.
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800D035C`. The collected count of a category of collectibles.
    fn collected_count(&mut self, category: i32) -> i32;
    /// `_glcutDll_entrypoint_6`. Starts a cutscene in a map.
    fn start_cutscene(&mut self, map: i32, cutscene: i32);
    /// `_glcutDll_entrypoint_24`. Starts a cutscene in a map and keeps the music.
    fn start_cutscene_keeping_music(
        &mut self,
        map: i32,
        return_map: Option<i32>,
        cutscene: Option<i32>,
    );
    /// `_glcutDll_entrypoint_19`. Whether the cutscene of an id runs.
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
}

/// F5. `sujiggy_entrypoint_0`: the number of opened worlds.
#[doc(alias = "sujiggy_entrypoint_0")]
pub fn opened_worlds<W: WorldUnlockServices>(world: &mut W) -> i32 {
    world.progress_counter(OPENED_WORLDS, 4)
}

/// F8. `sujiggy_entrypoint_15`: plays the opening cutscene of a world. Once the first opening was seen every world's opening is
/// the plain one; before it, `short` plays the short opening and otherwise the first opening plays (keeping the music) and
/// the flag is set.
///
/// # Panics
///
/// "world beyond the world table" for a world the table has no row for.
#[doc(alias = "sujiggy_entrypoint_15")]
pub fn play_opening_cutscene<W: WorldUnlockServices>(
    world: &mut W,
    index: WorldIndex,
    short: bool,
) {
    let cutscene = OPENING_CUTSCENE_FIRST + i32::from(index.0);
    if world.progress_flag(FIRST_OPENING_SEEN) {
        let map = opening_map(world, index);
        world.start_cutscene(map, cutscene);
        return;
    }
    if short {
        world.start_cutscene(SHORT_OPENING.0, SHORT_OPENING.1);
        return;
    }
    world.set_progress_flag(FIRST_OPENING_SEEN);
    let map = opening_map(world, index);
    world.start_cutscene_keeping_music(map, Some(OPENING_RETURN_MAP), Some(cutscene));
}

/// The map of a world's opening cutscene: its hidden value, read from the ROM.
fn opening_map<W: WorldUnlockServices>(world: &mut W, index: WorldIndex) -> i32 {
    let hidden = world.world_table().row(index).cutscene;
    hidden.read(world.rom_source())
}

/// F9. `sujiggy_entrypoint_16`: the jiggies still needed to open the next world (0 when every world is open or enough are held).
///
/// # Panics
///
/// "world beyond the world table" for a crafted opened count above the table.
#[doc(alias = "sujiggy_entrypoint_16")]
pub fn jiggies_needed<W: WorldUnlockServices>(world: &mut W) -> i32 {
    let opened = opened_worlds(world);
    if opened == WorldTable::LEN {
        return 0;
    }
    let cost = i32::from(next_cost(world, opened));
    let missing = cost - world.collected_count(JIGGIES);
    if missing > 0 { missing } else { 0 }
}

/// F9. `sujiggy_entrypoint_17`: whether the jiggies held pay for the next world; `None` when every world is open.
///
/// # Panics
///
/// As [`jiggies_needed`].
#[doc(alias = "sujiggy_entrypoint_17")]
pub fn enough_jiggies<W: WorldUnlockServices>(world: &mut W) -> Option<bool> {
    let opened = opened_worlds(world);
    if opened == WorldTable::LEN {
        return None;
    }
    let held = world.collected_count(JIGGIES);
    Some(held >= i32::from(next_cost(world, opened)))
}

/// The jiggy cost of the world numbered `opened`.
fn next_cost<W: WorldUnlockServices>(world: &W, opened: i32) -> u8 {
    let index = u8::try_from(opened).expect("world beyond the world table");
    world.world_table().row(WorldIndex(index)).cost
}

/// F10. `sujiggy_entrypoint_20`: whether a world's entrance may open: its opening cutscene is not running, the world is among the
/// opened ones, and its own "opened" flag is clear.
#[doc(alias = "sujiggy_entrypoint_20")]
pub fn entrance_may_open<W: WorldUnlockServices>(world: &mut W, index: WorldIndex) -> bool {
    let number = i32::from(index.0);
    !world.cutscene_runs(number + OPENING_CUTSCENE_FIRST)
        && number < opened_worlds(world)
        && !world.progress_flag(GameFlag((WORLD_OPEN_FIRST + number) as u16))
}

#[cfg(test)]
mod tests;
