//! The registry of the placed collectibles and the module's shared types
//! (`core2/1EA9160.c`, plan `5a/g5/collectibles.md`).
//!
//! The game places nine categories of collectibles ([`CollectibleCategory`]):
//! each is a numbered range of items, and every item has a ROM record (the
//! world it lies in, the byte that names its *spawned* flag) and two progress
//! flags: *collected* (a base flag per category plus the item's number) and
//! *spawned* (a base flag per category plus the item's byte, 0 for "no
//! flag"). This module answers what those flags and records say
//! ([`registry`]), keeps the ten movable jiggies of the current world and the
//! Jinjo families ([`Collectibles`]), and spawns the collectible actors.
//!
//! **Ported:** all 46 functions of the TU. The records and flag bases are
//! [`CollectiblesData`] (ROM content, read by `bt_game`'s loader, R-1.10),
//! the state is [`Collectibles`] (T30 to T32); the pure lookups are methods
//! of the two, the functions that need a service are free functions in
//! [`registry`] over the bundles named there. [`CollectiblesWorld`] is what
//! every caller outside this module reaches (R-reach); `bt_game` implements
//! it by forwarding to [`registry`].
//!
//! # Equivalence decisions
//!
//! - **Records are typed rows.** The original reads nine parallel byte tables
//!   with different strides and `-1` base offsets; here a category has its
//!   own array of rows, indexed by `index - 1`. An item outside its table
//!   (index 0 or past the end, or a category without a table where the
//!   original reads one) makes the original read the neighbouring table's
//!   bytes; the port panics ("collectibles: ..."; DEVIATIONS, glitch
//!   candidate). The callers pass the ranges of [`CollectibleCategory::indices`].
//! - **A category past the nine** has the explicit `-1` answers of the
//!   original's switches (`indices`, `world_of`, `spawn_flag`, the counts);
//!   the base flags of the two flag tables are read without a switch, so a
//!   category past the nine panics there.
//! - **The first movable jiggy** is `Option<u32>`, `None` being the original's
//!   `-1`. The slot formula still subtracts `-1` then, as the original does:
//!   [`Collectibles::jiggy_slot`] maps the jiggies 0 to 8 to the slots 1 to 9
//!   in a map without movable jiggies.
//! - **The flag numbers** are [`GameFlag`]s: base plus offset keep their low
//!   16 bits ([`GameFlag::offset`]); 0 is "no flag".
//! - **The framework's calls** (a message to an actor, the spawns, the
//!   activity radius, the marker and position of an actor) are the methods
//!   of [`CollectibleServices`]; `bt_game` forwards them to `actors::framework`.
//!   The marker an actor holds is the word the original keeps in the first
//!   field of the actor.

pub mod inventory;
#[cfg(test)]
mod inventory_tests;
pub mod map_setup;
#[cfg(test)]
mod map_setup_tests;
pub mod registry;
#[cfg(test)]
mod registry_tests;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::HudItem;
use crate::world::manager::MapId;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::Vec3;
use bt_render::lighting::light_list::LightId;
use std::ops::RangeInclusive;

/// A collectible category (T10). The callers pass computed numbers and the
/// original's switches have paths for the others, so this is an open set
/// (O2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CollectibleCategory(pub u32);

impl CollectibleCategory {
    /// The 45 Jinjos, in nine families.
    pub const JINJOS: Self = Self(0);
    /// The 90 jiggies.
    pub const JIGGIES: Self = Self(1);
    /// The 25 empty honeycombs.
    pub const EMPTY_HONEYCOMBS: Self = Self(2);
    /// The 17 Glowbos.
    pub const GLOWBOS: Self = Self(3);
    /// The 25 Cheato pages.
    pub const CHEATO_PAGES: Self = Self(4);
    /// The 25 Jade statues (no table: no spawned flag, world 0x10).
    pub const JADE_STATUES: Self = Self(5);
    /// The 153 note nests (a treble clef counts as five notes).
    pub const NOTES: Self = Self(6);
    /// The 30 doubloons.
    pub const DOUBLOONS: Self = Self(7);
    /// The 4 Big Top tickets.
    pub const BIG_TOP_TICKETS: Self = Self(8);

    /// The number of categories.
    pub const COUNT: usize = 9;

    /// The first and the last item number of the category, from the first
    /// item's 1: the original's two switches. A number past the nine has the
    /// range `-1..=-1` (both answers are -1).
    #[doc(alias = "func_800D0820")]
    #[doc(alias = "func_800D0894")]
    pub const fn indices(self) -> RangeInclusive<i32> {
        match self.0 {
            0 => 1..=0x2D,
            1 => 1..=0x5A,
            2 => 1..=0x19,
            3 => 1..=0x11,
            4 => 1..=0x19,
            5 => 1..=0x19,
            6 => 1..=0x99,
            7 => 1..=0x1E,
            8 => 1..=4,
            _ => -1..=-1,
        }
    }

    /// The category's position in the per-category tables.
    ///
    /// # Panics
    ///
    /// "collectibles: category {n} is past the nine" (the original reads
    /// the words behind its flag tables; glitch candidate).
    fn table_index(self) -> usize {
        match usize::try_from(self.0) {
            Ok(index) if index < Self::COUNT => index,
            _ => panic!("collectibles: category {} is past the nine", self.0),
        }
    }
}

/// An item: its number and its category (T11). The original passes the two
/// as a pair everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CollectibleRef {
    /// The item's number, from 1.
    pub index: u32,
    /// The item's category.
    pub category: CollectibleCategory,
}

impl CollectibleRef {
    /// The item `index` of `category`.
    pub const fn new(index: u32, category: CollectibleCategory) -> Self {
        CollectibleRef { index, category }
    }

    /// The number the spawn path carries: the index in the upper half, the
    /// category's low half below (`func_800D0DAC`'s `packed_id`).
    pub const fn packed(self) -> u32 {
        (self.index << 16) | (self.category.0 & 0xFFFF)
    }

    /// The item a packed number stands for ([`CollectibleRef::packed`]).
    pub const fn unpack(word: u32) -> Self {
        CollectibleRef {
            index: word >> 16,
            category: CollectibleCategory(word & 0xFFFF),
        }
    }

    /// Whether the number lies within its category's range (`func_800CFFBC`).
    #[doc(alias = "func_800CFFBC")]
    pub fn is_in_range(self) -> bool {
        self.category.indices().contains(&(self.index as i32))
    }
}

/// A row of the small item tables: an item's number and category as the ROM
/// stores them, two halfwords.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemKey {
    /// The item's number.
    pub index: i16,
    /// The item's category.
    pub category: i16,
}

impl ItemKey {
    /// Whether the key names the item (the original compares the arguments
    /// as ints with the sign-extended halfwords).
    pub fn matches(self, item: CollectibleRef) -> bool {
        i32::from(self.index) == item.index as i32
            && i32::from(self.category) == item.category.0 as i32
    }
}

/// A row of the light table (`D_8011AE74`, 16 bytes): the item that has a
/// light and the light's radii, colour and flags.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightRow {
    /// The item the row is for.
    pub key: ItemKey,
    /// The inner and the outer radius.
    pub radii: [f32; 2],
    /// The colour, one byte per channel.
    pub colour: [u8; 3],
    /// The light's flags.
    pub flags: u8,
}

/// A row of the per-item tables of the Jinjos, jiggies, honeycombs, Glowbos
/// and Cheato pages: the world the item lies in and the byte that names its
/// spawned flag (0: no flag).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemRecord {
    /// The world (the level number the counts group by).
    pub world: u8,
    /// The spawned flag's offset from the category's base plus 1; 0 for none.
    pub spawn_flag: u8,
}

/// A row of the note nests' table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NestRecord {
    /// The world the nest lies in.
    pub world: u8,
    /// Whether the nest is a treble clef (worth more than a plain nest).
    pub treble_clef: bool,
}

impl NestRecord {
    /// The id of the nest's actor, which `_chnests_entrypoint_13` turns into
    /// the number of notes: the treble clef's or the plain nest's.
    pub const fn actor_id(self) -> i32 {
        if self.treble_clef { 0x1DA } else { 0x1D9 }
    }
}

/// The unit's ROM tables (T33): read from the ROM by `bt_game`'s loader, as
/// the original's initialised data (R-1.10, R-4.8).
#[derive(Clone, Debug, PartialEq)]
pub struct CollectiblesData {
    /// `D_8011AE64`: the items that stay active everywhere.
    pub always_active: [ItemKey; 2],
    /// `D_8011AE6C`: the items that fall in when they appear.
    pub falls: [ItemKey; 2],
    /// `D_8011AE74`: the items that carry a light.
    pub lights: [LightRow; 9],
    /// `D_8011AF04`: the base of each category's *collected* flags.
    pub collected_flags: [i32; CollectibleCategory::COUNT],
    /// `D_8011AF28`: the base of each category's *spawned* flags.
    pub spawned_flags: [i32; CollectibleCategory::COUNT],
    /// `D_8011AB40`: the Jinjos' worlds and flag bytes (the families are state).
    pub jinjos: [ItemRecord; 45],
    /// `D_8011ABC8`: the jiggies.
    pub jiggies: [ItemRecord; 90],
    /// `D_8011AC7C`: the empty honeycombs.
    pub honeycombs: [ItemRecord; 25],
    /// `D_8011ACB0`: the Glowbos.
    pub glowbos: [ItemRecord; 17],
    /// `D_8011ACD4`: the Cheato pages.
    pub cheato_pages: [ItemRecord; 25],
    /// `D_8011AD08`: the note nests.
    pub nests: [NestRecord; 153],
    /// `D_8011AE3B`: the doubloons' spawned-flag bytes.
    pub doubloons: [u8; 30],
    /// `D_8011AE5B`: the Big Top tickets' spawned-flag bytes.
    pub big_top_tickets: [u8; 4],
    /// The set-up overlay's tables (`gc/collectDll.c`'s data).
    pub map_setup: map_setup::MapSetupData,
}

impl Default for CollectiblesData {
    /// Empty tables: every record zero, no item in the small tables.
    fn default() -> Self {
        CollectiblesData {
            always_active: Default::default(),
            falls: Default::default(),
            lights: Default::default(),
            collected_flags: Default::default(),
            spawned_flags: Default::default(),
            jinjos: [ItemRecord::default(); 45],
            jiggies: [ItemRecord::default(); 90],
            honeycombs: [ItemRecord::default(); 25],
            glowbos: [ItemRecord::default(); 17],
            cheato_pages: [ItemRecord::default(); 25],
            nests: [NestRecord::default(); 153],
            doubloons: [0; 30],
            big_top_tickets: [0; 4],
            map_setup: map_setup::MapSetupData::default(),
        }
    }
}

/// The row of a table for an item number counted from 1.
///
/// # Panics
///
/// "collectibles: {what} {index} is past its table" (the original reads the
/// bytes of the neighbouring table; glitch candidate).
fn row<'a, T>(table: &'a [T], index: u32, what: &str) -> &'a T {
    index
        .checked_sub(1)
        .and_then(|at| table.get(at as usize))
        .unwrap_or_else(|| panic!("collectibles: {what} {index} is past its table"))
}

impl CollectiblesData {
    /// Whether an item stays active everywhere (`func_800CF888`: the first
    /// table). The original's end test reads the next table's first
    /// halfword and multiplies it by 0 \[D\].
    #[doc(alias = "func_800CF888")]
    pub fn stays_active(&self, item: CollectibleRef) -> bool {
        self.always_active.iter().any(|key| key.matches(item))
    }

    /// Whether an item falls in when it appears (`func_800CF8D0`: the second
    /// table; as [`CollectiblesData::stays_active`]).
    #[doc(alias = "func_800CF8D0")]
    pub fn falls_in(&self, item: CollectibleRef) -> bool {
        self.falls.iter().any(|key| key.matches(item))
    }

    /// The row of the light table an item has, in the table's order
    /// (`func_800CF918`; `func_800CFA70` calls it with its own arguments
    /// passed through and has no result of its own \[D\]).
    #[doc(alias = "func_800CF918")]
    #[doc(alias = "func_800CFA70")]
    pub fn light_row(&self, item: CollectibleRef) -> Option<u8> {
        self.lights
            .iter()
            .position(|row| row.key.matches(item))
            .map(|row| row as u8)
    }

    /// The world an item lies in (`func_800D06D4`): the Jade statues are in
    /// world 0x10, the notes and the categories past the nine have none
    /// (-1), and so have the doubloons and the tickets.
    ///
    /// # Panics
    ///
    /// For an item outside the table of its category (see the module's
    /// equivalence decisions).
    #[doc(alias = "func_800D06D4")]
    pub fn world_of(&self, item: CollectibleRef) -> i32 {
        let CollectibleRef { index, category } = item;
        match category {
            CollectibleCategory::JINJOS => i32::from(row(&self.jinjos, index, "Jinjo").world),
            CollectibleCategory::JIGGIES => i32::from(row(&self.jiggies, index, "jiggy").world),
            CollectibleCategory::EMPTY_HONEYCOMBS => {
                i32::from(row(&self.honeycombs, index, "honeycomb").world)
            }
            CollectibleCategory::GLOWBOS => i32::from(row(&self.glowbos, index, "Glowbo").world),
            CollectibleCategory::CHEATO_PAGES => {
                i32::from(row(&self.cheato_pages, index, "Cheato page").world)
            }
            CollectibleCategory::JADE_STATUES => 0x10,
            _ => -1,
        }
    }

    /// The byte of the item's spawned flag in its table; `None` for the
    /// categories without one.
    fn spawn_flag_byte(&self, item: CollectibleRef) -> Option<u8> {
        let CollectibleRef { index, category } = item;
        match category {
            CollectibleCategory::JINJOS => Some(row(&self.jinjos, index, "Jinjo").spawn_flag),
            CollectibleCategory::JIGGIES => Some(row(&self.jiggies, index, "jiggy").spawn_flag),
            CollectibleCategory::EMPTY_HONEYCOMBS => {
                Some(row(&self.honeycombs, index, "honeycomb").spawn_flag)
            }
            CollectibleCategory::GLOWBOS => Some(row(&self.glowbos, index, "Glowbo").spawn_flag),
            CollectibleCategory::CHEATO_PAGES => {
                Some(row(&self.cheato_pages, index, "Cheato page").spawn_flag)
            }
            CollectibleCategory::DOUBLOONS => Some(*row(&self.doubloons, index, "doubloon")),
            CollectibleCategory::BIG_TOP_TICKETS => {
                Some(*row(&self.big_top_tickets, index, "ticket"))
            }
            _ => None,
        }
    }

    /// The flag that says an item is spawned (`func_800D0908`): the
    /// category's base plus the item's byte, less 1; `None` for no flag (a
    /// zero byte, a category without a table, or a sum of 0).
    ///
    /// # Panics
    ///
    /// For an item outside its table, as [`CollectiblesData::world_of`], and
    /// for a category past the nine that the switch does not name only when
    /// the byte is read (it is not: the answer is `None`).
    #[doc(alias = "func_800D0908")]
    pub fn spawn_flag(&self, item: CollectibleRef) -> Option<GameFlag> {
        let byte = self.spawn_flag_byte(item).filter(|&byte| byte != 0)?;
        let sum = self.spawned_flags[item.category.table_index()]
            .wrapping_add(i32::from(byte))
            .wrapping_sub(1);
        flag_of_sum(sum)
    }

    /// The record of a note nest.
    ///
    /// # Panics
    ///
    /// For a nest outside 1 to 153.
    pub fn nest(&self, item: CollectibleRef) -> &NestRecord {
        row(&self.nests, item.index, "nest")
    }

    /// The flag that says an item is collected (`func_800D0A80`): the
    /// category's base plus the item's number, less 1; `None` for a sum of 0.
    ///
    /// # Panics
    ///
    /// "collectibles: category {n} is past the nine".
    #[doc(alias = "func_800D0A80")]
    pub fn collected_flag(&self, item: CollectibleRef) -> Option<GameFlag> {
        let sum = self.collected_flags[item.category.table_index()]
            .wrapping_add(item.index as i32)
            .wrapping_sub(1);
        flag_of_sum(sum)
    }
}

/// The flag a sum of base and offset names; 0 is no flag. The flag type
/// keeps the sum's low 16 bits ([`GameFlag::offset`]).
fn flag_of_sum(sum: i32) -> Option<GameFlag> {
    (sum != 0).then_some(GameFlag(sum as u16))
}

/// One of the ten movable jiggies of the current world (T31, 0x14 bytes at
/// `D_8012B180`; the two bytes after the map are padding nothing reads).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovableJiggy {
    /// Where the jiggy is placed.
    pub position: Vec3,
    /// The marker of its actor while it is spawned.
    pub marker: Option<MarkerId>,
    /// The map it was spawned in, as the halfword the caller stores (raw:
    /// `func_800D0594` writes the caller's halfword, O3).
    pub map: i16,
}

/// The registry's state (T30 to T32 and the ROM tables of T33).
#[derive(Clone, Debug, PartialEq)]
pub struct Collectibles {
    /// `D_8011AE60`: the number of the first of the world's ten movable
    /// jiggies; `None` is the original's -1. The original's word is
    /// initialised data; its initial value is the loader's.
    pub first_jiggy: Option<u32>,
    /// `D_8012B180`: the ten movable jiggies, slot = number - first.
    pub movable_jiggies: [MovableJiggy; 10],
    /// The Jinjos' families, 0 to 8 (the family byte of each `D_8011AB40`
    /// record; `shuffle_jinjo_families` writes them). The loader fills them
    /// from the ROM.
    pub jinjo_families: [u8; 45],
    /// The ROM tables.
    pub data: CollectiblesData,
}

impl Default for Collectibles {
    /// No first jiggy, ten empty slots, every family 0, empty tables.
    fn default() -> Self {
        Collectibles {
            first_jiggy: None,
            movable_jiggies: [MovableJiggy::default(); 10],
            jinjo_families: [0; 45],
            data: CollectiblesData::default(),
        }
    }
}

impl Collectibles {
    /// The family of a Jinjo, 0 to 8 (`func_800D0CC8`).
    ///
    /// # Panics
    ///
    /// For a Jinjo outside 1 to 45 (the original reads the bytes beside the
    /// table; glitch candidate).
    #[doc(alias = "func_800D0CC8")]
    pub fn jinjo_family(&self, jinjo: u32) -> u32 {
        u32::from(*row(&self.jinjo_families, jinjo, "Jinjo"))
    }

    /// How many Jinjos a family has (`func_800D129C`).
    #[doc(alias = "func_800D129C")]
    pub fn jinjos_total(&self, family: u32) -> i32 {
        let members = self
            .jinjo_families
            .iter()
            .filter(|&&jinjo| u32::from(jinjo) == family);
        members.count() as i32
    }

    /// The number of the note nest before the first of a world's, 0 for a
    /// category that is not the notes or a world without a nest
    /// (`func_800D13E8`).
    #[doc(alias = "func_800D13E8")]
    pub fn notes_before_world(&self, category: CollectibleCategory, world: i32) -> i32 {
        if category != CollectibleCategory::NOTES {
            return 0;
        }
        let first = self
            .data
            .nests
            .iter()
            .position(|nest| i32::from(nest.world) == world);
        first.map_or(0, |at| at as i32)
    }

    /// Sets the first movable jiggy's number (`func_800CF870`).
    #[doc(alias = "func_800CF870")]
    pub fn set_first_jiggy(&mut self, first: Option<u32>) {
        self.first_jiggy = first;
    }

    /// The first movable jiggy's number (`func_800CF87C`).
    #[doc(alias = "func_800CF87C")]
    pub fn first_jiggy(&self) -> Option<u32> {
        self.first_jiggy
    }

    /// The slot of a movable jiggy, 0 to 9 (`func_800CFC5C`); `None` for a
    /// jiggy outside the ten. Without a first jiggy the original's -1 is
    /// subtracted all the same \[D\].
    #[doc(alias = "func_800CFC5C")]
    pub fn jiggy_slot(&self, jiggy: u32) -> Option<usize> {
        let first = self.first_jiggy.map_or(-1, |first| first as i32);
        let slot = (jiggy as i32).wrapping_sub(first);
        usize::try_from(slot)
            .ok()
            .filter(|&slot| slot < self.movable_jiggies.len())
    }

    /// The slot of an item: only the jiggies have one (the guard of
    /// `func_800D053C` and its siblings); `None` for the others and for a
    /// jiggy outside the ten.
    pub fn slot_of(&self, item: CollectibleRef) -> Option<usize> {
        if item.category == CollectibleCategory::JIGGIES {
            self.jiggy_slot(item.index)
        } else {
            None
        }
    }

    /// Stores the map of a movable jiggy's slot (`func_800D0594`); nothing
    /// for another category or a jiggy outside the slots.
    #[doc(alias = "func_800D0594")]
    pub fn set_map(&mut self, item: CollectibleRef, map: i16) {
        if let Some(slot) = self.slot_of(item) {
            self.movable_jiggies[slot].map = map;
        }
    }

    /// The map stored in a movable jiggy's slot (`func_800D0684`); 0 if the
    /// item has no slot.
    #[doc(alias = "func_800D0684")]
    pub fn map(&self, item: CollectibleRef) -> i32 {
        self.slot_of(item)
            .map_or(0, |slot| i32::from(self.movable_jiggies[slot].map))
    }

    /// Stores the marker of a movable jiggy's actor (`func_800D05E4`).
    #[doc(alias = "func_800D05E4")]
    pub fn set_marker(&mut self, item: CollectibleRef, marker: Option<MarkerId>) {
        if let Some(slot) = self.slot_of(item) {
            self.movable_jiggies[slot].marker = marker;
        }
    }

    /// The marker of a movable jiggy's actor (`func_800D0634`); `None` if the
    /// item has no slot or no actor.
    #[doc(alias = "func_800D0634")]
    pub fn marker(&self, item: CollectibleRef) -> Option<MarkerId> {
        self.slot_of(item)
            .and_then(|slot| self.movable_jiggies[slot].marker)
    }

    /// Stores the position of a movable jiggy's slot (`func_800D0778`).
    #[doc(alias = "func_800D0778")]
    pub fn set_position(&mut self, item: CollectibleRef, position: &Vec3) {
        if let Some(slot) = self.slot_of(item) {
            self.movable_jiggies[slot].position = *position;
        }
    }

    /// The position of a movable jiggy's slot (`func_800D07CC`); `None` if
    /// the item has no slot (the original leaves the caller's vector alone).
    #[doc(alias = "func_800D07CC")]
    pub fn position(&self, item: CollectibleRef) -> Option<Vec3> {
        self.slot_of(item)
            .map(|slot| self.movable_jiggies[slot].position)
    }
}

/// The registry's state, as the world holds it (4b's module pattern).
pub trait CollectiblesState {
    /// The registry's state.
    fn collectibles(&self) -> &Collectibles;
    /// The registry's state, to change.
    fn collectibles_mut(&mut self) -> &mut Collectibles;
}

/// What the registry asks of the rest of the game, one method per original
/// callee that the oracle replaces by a stub (R-reach). `bt_game` forwards
/// each to the module that holds it. The methods carry no `doc(alias)`: the
/// doc names the original.
pub trait CollectibleServices: CollectiblesState + Sized {
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800DA298`: a game flag's value.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a game flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4`: stores `on` into a game flag; its old value.
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_800DA564`: the counter of `bits` flags that starts at `first`.
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800DA7A8`: stores a counter of `bits` flags.
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);
    /// `func_800DAC78`: a flag's value in a save image; `None` for a bad one.
    fn saved_flag(&mut self, save: &[u8], flag: GameFlag) -> Option<bool>;
    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs.
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `func_800D395C`: whether the game replays a finished one.
    fn in_replay_mode(&mut self) -> bool;
    /// The random number generator (`func_800DC128` and its siblings; they
    /// are ported and run for real).
    fn rng(&mut self) -> &mut Rng;
    /// `func_800D24E8`: sets a HUD counter's target; whether it showed it.
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool;
    /// `func_80101238`: sends a message to every actor.
    fn broadcast_message(&mut self, message: Message, argument: i32);
    /// `func_8010114C`: sends a message to the actor of a marker.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_8010108C`: sends a message to an actor; the reply.
    fn send_to_actor(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;
    /// `func_800FC660`: starts a music track.
    fn start_track(&mut self, track: i32);
    /// `_subaddieDll_entrypoint_4`: lets an actor be active everywhere
    /// (`everywhere`) or only within its kind's radius.
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `_chbounce_entrypoint_7`: spawns the bounce row's objects at a point
    /// as the actor id says; the last object's actor.
    fn spawn_bounce_as(
        &mut self,
        row: usize,
        position: &Vec3,
        actor_id: ActorId,
    ) -> Option<ActorIndex>;
    /// `func_80108474`: spawns an actor at a point, with yaw 0.
    fn spawn_at_point(&mut self, actor_id: ActorId, position: &Vec3) -> Option<ActorIndex>;
    /// The marker an actor holds (the word at its start; not a call).
    fn actor_marker(&mut self, actor: ActorIndex) -> Option<MarkerId>;
    /// `func_80101074`: puts a marker into the pointer register.
    fn set_reply_pointer(&mut self, marker: Option<MarkerId>);
    /// Whether a marker belongs to an actor (bit 0 of its halfword at +0x18;
    /// not a call).
    fn marker_has_actor(&mut self, marker: MarkerId) -> bool;
    /// `func_800FFA88`: marks the actor of a marker for deletion.
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// The position an actor holds (+4; not a call).
    fn actor_position(&mut self, actor: ActorIndex) -> Vec3;
    /// Stores an actor's position (+4; not a call).
    fn set_actor_position(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_80103014`: lets the actor's marker follow the actor.
    fn sync_marker_rotation(&mut self, actor: ActorIndex);
    /// `_chbaddiesetup_entrypoint_6`: queues a call of a hook with words
    /// for after the actor loop.
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]);
    /// `_chnests_entrypoint_13`: how many notes a nest of this actor id is
    /// worth.
    fn nest_value(&mut self, nest_actor_id: i32) -> i32;
    /// `func_800C8D4C`: sets the inner and outer radius of a light.
    fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]);
    /// `func_800C8E84`: colours a light.
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb);
    /// `func_800C8F64`: sets the flags of a light.
    fn set_light_flags(&mut self, light: LightId, flags: i32);
}

/// The one service `framework::manager::free` needs of the content: the count of live honey drops
/// (`D_80127194`, `ch/honey.c`) is the content's, no longer a framework field (stage F record Q-F9,
/// narrow bound by decision of the coordinator, wave 5 unit 5a-5).
pub trait HoneyDropsWorld {
    /// Resets the count of live honey drops when all actors are freed.
    fn reset_honey_drops(&mut self);
}

/// Up-calls into `collectibles` (the registry's and, as the other units of
/// the module land, the inventory's and the map set-up's: one service per
/// module, 4b section 3.1). `bt_game` implements every method by forwarding
/// to [`registry`] or the unit that holds it.
pub trait CollectiblesWorld {
    /// Registers the map's collectibles (`_gccollectDll_entrypoint_4`).
    fn register_map_collectibles(&mut self);

    /// How many of a category the player has collected (`func_800D035C`,
    /// `func_800D1A04`, `func_800D1864`).
    fn collected_count(&mut self, category: i32) -> i32;

    /// How many of an item the player has.
    fn item_count(&mut self, item: i32) -> i32;

    /// Sets the count of an item, showing it or not.
    fn set_item_count(&mut self, item: i32, count: u32, show: bool);

    /// The counter an item id is counted in (`func_800D1B34`; the id is the
    /// actor's, the counter the HUD's). Step R-D, `g3/talk_control.md` C19.
    fn item_for_actor(&mut self, item: i32) -> i32;

    /// Adds to a counter (`func_800D175C`). Step R-D, `g3/talk_control.md`
    /// C19.
    fn add_to_counter(&mut self, counter: i32, amount: i32);

    /// Reads an item's count and stores it again, showing it as `show` says
    /// (`func_800D192C`). `show` stays the original's raw word: the cheats'
    /// oracle passes values other than 0 and 1 (D-W5-36). `g4/cheats.md` C4.
    fn refresh_item(&mut self, item: i32, show: i32);

    /// Sets an item's capacity (`-2`: unlimited) and whether it is on
    /// (`func_800D1960`). Same step; same owner.
    fn set_capacity(&mut self, item: i32, capacity: i32, on: i32);

    /// An item's base capacity (`func_800D1ACC`). Same step; same owner.
    fn base_capacity(&mut self, item: i32) -> i32;

    /// Whether an item has been spawned (`func_800D0A9C`; 1 for an item
    /// without a flag and in the two cutscenes and the replay).
    fn is_spawned(&mut self, item: CollectibleRef) -> bool;

    /// 1 if the item is collected, 0 if not, -1 if it has no flag
    /// (`func_800D0B68`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;

    /// Marks an item collected (`func_800D0BD4`): the flag, the HUD count
    /// and the message to every actor.
    fn mark_collected(&mut self, item: CollectibleRef);

    /// Collects a jiggy (`func_800D0C78`); `silent` leaves out the jingle.
    fn collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool);

    /// How many items of a category the player has collected in a world
    /// (`func_800D0018`).
    fn collected_in_world(&mut self, category: CollectibleCategory, world: i32) -> i32;

    /// How many items of a category lie in a world (`func_800CFC8C`).
    fn located_in_world(&mut self, category: CollectibleCategory, world: i32) -> i32;

    /// Spawns an item through the deferred calls unless it is spawned or
    /// collected (`func_800D1000`); without a position the slot's.
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );

    /// As [`CollectiblesWorld::spawn_collectible`], at once; the new actor's
    /// marker (`func_800D10D4`).
    fn spawn_collectible_now(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    ) -> Option<MarkerId>;

    /// Takes a spawned, uncollected item away (`func_800D119C`).
    fn despawn_collectible(&mut self, item: CollectibleRef);

    /// The marker of a movable jiggy's actor (`func_800D0634`).
    fn collectible_marker(&mut self, item: CollectibleRef) -> Option<MarkerId>;

    /// The position of an item's actor (`func_800D1218`); `None` without one.
    fn collectible_position(&mut self, item: CollectibleRef) -> Option<Vec3>;

    /// Moves an item's actor (`func_800D1254`).
    fn move_collectible(&mut self, item: CollectibleRef, position: &Vec3);

    /// A Jinjo's family, 0 to 8 (`func_800D0CC8`).
    fn jinjo_family(&mut self, jinjo: u32) -> u32;

    /// How many Jinjos a family has (`func_800D129C`).
    fn jinjos_total(&mut self, family: u32) -> i32;

    /// How many Jinjos of a family are collected (`func_800D1338`).
    fn jinjos_found(&mut self, family: u32) -> i32;

    /// The number of the note nest before a world's first (`func_800D13E8`).
    fn notes_before_world(&mut self, category: CollectibleCategory, world: i32) -> i32;

    /// Stores the marker of a movable jiggy's actor (`func_800D05E4`).
    fn set_jiggy_marker(&mut self, jiggy: u32, marker: Option<MarkerId>);

    /// Stores a movable jiggy's position (`func_800D0778`).
    fn set_jiggy_position(&mut self, jiggy: u32, position: &Vec3);

    /// The row of the light table an item has (`func_800CF918`).
    fn light_row(&mut self, item: CollectibleRef) -> Option<u8>;

    /// Sets a light up from an item's row (`func_800CF9E4`).
    fn set_up_light(&mut self, item: CollectibleRef, light: LightId);

    /// Whether an item is collected in a save image (`func_800D046C`).
    fn collected_in_save(&mut self, save: &[u8], item: CollectibleRef) -> Option<bool>;

    /// How many items of a category a save image has collected
    /// (`func_800D04A0`).
    fn count_in_save(&mut self, save: &[u8], category: CollectibleCategory) -> i32;

    /// The most of an item the player can hold: 999 if infinite, 50 for the
    /// default cap (`func_800D1A6C`).
    fn capacity(&mut self, item: i32) -> i32;

    /// Whether the player has none of an item (`func_800D1C38`).
    fn has_no_items(&mut self, item: i32) -> bool;

    /// The HUD counter of an item (`func_800D1C5C`).
    fn hud_item(&mut self, item: i32) -> HudItem;

    /// Refreshes the HUD counter of every item (`func_800D162C`).
    fn refresh_all_items(&mut self);

    /// Sets every count to 0 (`func_800D1490`).
    fn reset_items(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(index: u32, category: CollectibleCategory) -> CollectibleRef {
        CollectibleRef::new(index, category)
    }

    #[test]
    fn the_ranges_are_the_categories_sizes() {
        let sizes = [0x2D, 0x5A, 0x19, 0x11, 0x19, 0x19, 0x99, 0x1E, 4];
        for (category, size) in sizes.into_iter().enumerate() {
            let range = CollectibleCategory(category as u32).indices();
            assert_eq!(
                (*range.start(), *range.end()),
                (1, size),
                "category {category}"
            );
        }
        assert_eq!(CollectibleCategory(9).indices(), -1..=-1);
    }

    #[test]
    fn a_category_without_items_accepts_only_minus_one() {
        let past = CollectibleCategory(12);
        assert!(CollectibleRef::new(u32::MAX, past).is_in_range());
        assert!(!CollectibleRef::new(0, past).is_in_range());
        assert!(!item(0, CollectibleCategory::JINJOS).is_in_range());
        assert!(item(0x2D, CollectibleCategory::JINJOS).is_in_range());
        assert!(!item(0x2E, CollectibleCategory::JINJOS).is_in_range());
    }

    #[test]
    fn the_packed_word_has_the_index_above_and_the_category_below() {
        let packed = item(0x5A, CollectibleCategory::JIGGIES).packed();
        assert_eq!(packed, 0x005A_0001);
        assert_eq!(
            CollectibleRef::unpack(packed),
            item(0x5A, CollectibleCategory::JIGGIES)
        );
        // The category keeps 16 bits, the index the rest.
        assert_eq!(item(1, CollectibleCategory(0x1_0002)).packed(), 0x0001_0002);
    }

    #[test]
    fn the_flags_are_base_plus_offset_and_zero_is_none() {
        let mut data = CollectiblesData::default();
        data.collected_flags[1] = 0x400;
        data.spawned_flags[1] = 0x500;
        data.jiggies[2].spawn_flag = 3;
        let third = item(3, CollectibleCategory::JIGGIES);
        assert_eq!(data.collected_flag(third), Some(GameFlag(0x402)));
        assert_eq!(data.spawn_flag(third), Some(GameFlag(0x502)));
        // A zero byte, a category without a table, and a sum of zero.
        assert_eq!(data.spawn_flag(item(1, CollectibleCategory::JIGGIES)), None);
        assert_eq!(data.spawn_flag(item(1, CollectibleCategory::NOTES)), None);
        data.collected_flags[0] = 0;
        assert_eq!(
            data.collected_flag(item(1, CollectibleCategory::JINJOS)),
            None
        );
    }

    #[test]
    fn worlds_follow_the_table_and_the_two_fixed_answers() {
        let mut data = CollectiblesData::default();
        data.glowbos[16].world = 0x17;
        assert_eq!(data.world_of(item(17, CollectibleCategory::GLOWBOS)), 0x17);
        assert_eq!(
            data.world_of(item(1, CollectibleCategory::JADE_STATUES)),
            0x10
        );
        assert_eq!(data.world_of(item(1, CollectibleCategory::NOTES)), -1);
        assert_eq!(data.world_of(item(1, CollectibleCategory(40))), -1);
    }

    #[test]
    #[should_panic(expected = "Glowbo 18 is past its table")]
    fn an_item_past_its_table_panics() {
        CollectiblesData::default().world_of(item(18, CollectibleCategory::GLOWBOS));
    }

    #[test]
    fn a_light_row_is_found_in_the_tables_order() {
        let mut data = CollectiblesData::default();
        for row in [3, 5] {
            data.lights[row].key = ItemKey {
                index: 7,
                category: 1,
            };
        }
        assert_eq!(
            data.light_row(item(7, CollectibleCategory::JIGGIES)),
            Some(3)
        );
        assert_eq!(data.light_row(item(8, CollectibleCategory::JIGGIES)), None);
    }

    #[test]
    fn the_movable_slots_count_from_the_first_jiggy() {
        let mut state = Collectibles::default();
        state.set_first_jiggy(Some(11));
        assert_eq!(state.first_jiggy(), Some(11));
        assert_eq!(state.jiggy_slot(10), None);
        assert_eq!(state.jiggy_slot(11), Some(0));
        assert_eq!(state.jiggy_slot(20), Some(9));
        assert_eq!(state.jiggy_slot(21), None);
        // Without a first jiggy the original subtracts -1.
        state.set_first_jiggy(None);
        assert_eq!(state.jiggy_slot(0), Some(1));
        assert_eq!(state.jiggy_slot(8), Some(9));
        assert_eq!(state.jiggy_slot(9), None);
        assert_eq!(state.jiggy_slot(u32::MAX), Some(0));
    }

    #[test]
    fn only_a_jiggy_in_the_slots_has_a_slot() {
        let mut state = Collectibles::default();
        state.set_first_jiggy(Some(1));
        let jiggy = item(3, CollectibleCategory::JIGGIES);
        state.set_marker(jiggy, Some(MarkerId(9)));
        state.set_map(jiggy, -2);
        state.set_position(jiggy, &Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(state.marker(jiggy), Some(MarkerId(9)));
        assert_eq!(state.map(jiggy), -2);
        assert_eq!(state.position(jiggy), Some(Vec3::new(1.0, 2.0, 3.0)));
        // The same number in another category, and a jiggy outside.
        let other = item(3, CollectibleCategory::JINJOS);
        state.set_marker(other, Some(MarkerId(1)));
        assert_eq!(state.marker(other), None);
        assert_eq!(state.map(other), 0);
        assert_eq!(state.position(other), None);
        let far = item(12, CollectibleCategory::JIGGIES);
        state.set_map(far, 5);
        assert_eq!(state.map(far), 0);
    }
}
