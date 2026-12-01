//! The health of the transformations and of the slots (`core2/1EAE6C0.c`).
//!
//! This step (4c K0-a) ports the shared-health switch's accessors [`HealthTable::set_shared`]
//! (`func_800D5234`) and [`HealthTable::shared`] (`func_800D5240`) and the lookup
//! [`HealthTable::entry_of`] (`func_800D4DD0`) that the health functions of later steps share.
//!
//! Wave 4c's rest adds the reads [`HealthTable::current`] (`func_800D4E7C`), [`HealthTable::max`]
//! (`func_800D4EB8`) and [`HealthTable::hud_icon`] (`func_800D5210`), the bases [`base_health`]
//! (`func_800D4EF4`) and [`takes_extra_health`] (`func_800D4F9C`), [`add_health`]
//! (`func_800D4E18`), [`init_health`] (`func_800D517C`) and the deathmatch's healths per slot
//! ([`change_slot_health`], [`slot_health`], [`slot_max_health`], [`set_slot_health`] and
//! [`set_slot_max_health`], `core2/1ED37B0.c`).
//!
//! Equivalence decisions:
//!
//! * [`HealthTable::entry_of`] is public where the plan keeps it private (H1): the oracle's
//!   adapter lives in another crate. Its callers, the health reads and writes, are in this module
//!   later; the result is an index that is not checked against the table here (the original
//!   does not either; its callers index with it).
//! * The shared switch is any word (O1): only 0 and not 0 matter, and the setter stores the
//!   argument as it comes.

use crate::actors::framework::world::MusicWorld;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::vitals::extra_health::extra_health;
use crate::subsystems::progress::ProgressWorld;

/// The track of the hurt jingle (`func_800FC660(0x74)`).
const HURT_JINGLE: i32 = 0x74;

/// T32. Current and highest health of one transformation (3 bytes of `D_8011B640`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealthEntry {
    /// +0x00: the icon the health display shows for the transformation (`func_800D5210`).
    pub hud_icon: u8,
    pub current: u8, // +0x01
    pub max: u8,     // +0x02
}

/// The health of every transformation (`D_8011B640`, 21 entries of 3 bytes: the icons are ROM
/// content, the healths game state) and the shared-health switch (`D_8012B420`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct HealthTable {
    /// Indexed by the transformation id; the init writes entries 0 to 0x13.
    pub entries: [HealthEntry; HealthTable::ENTRIES],
    /// `D_8012B420`: Banjo and Kazooie apart share one health [O1: the setter stores the
    /// argument as it is].
    pub shared: i32,
    /// `D_80127092` (byte 2 of the ui's `D_80127090`): damage is refused (Q-4c2-5).
    pub damage_blocked: u8,
}
impl HealthTable {
    pub const ENTRIES: usize = 21;
}

impl HealthTable {
    /// The entry of a table index; the original reads beside the table for an index past it.
    fn entry_at(&self, index: usize, function: &str) -> &HealthEntry {
        self.entries
            .get(index)
            .unwrap_or_else(|| panic!("{function}: the health table has no entry {index}"))
    }

    /// The first person's id 9 counts as Banjo-Kazooie.
    fn counted(transformation: TransformationId) -> TransformationId {
        if transformation == TransformationId::FIRST_PERSON {
            TransformationId::BANJO_KAZOOIE
        } else {
            transformation
        }
    }

    /// The current health of a transformation (`func_800D4E7C`; the first person's id 9 counts as
    /// 1, the shared switch maps the id as [`HealthTable::entry_of`]).
    ///
    /// # Panics
    ///
    /// For an id whose entry is beyond the table (the original reads beside it).
    #[doc(alias = "func_800D4E7C")]
    pub fn current(&self, transformation: TransformationId) -> u8 {
        let index = self.entry_of(Self::counted(transformation));
        self.entry_at(index, "current").current
    }

    /// The highest health of a transformation (`func_800D4EB8`), asked as
    /// [`HealthTable::current`].
    ///
    /// # Panics
    ///
    /// As [`HealthTable::current`].
    #[doc(alias = "func_800D4EB8")]
    pub fn max(&self, transformation: TransformationId) -> u8 {
        let index = self.entry_of(Self::counted(transformation));
        self.entry_at(index, "max").max
    }

    /// The icon the health display shows for a transformation (`func_800D5210`; the first
    /// person's id 9 counts as 1, the shared switch does not map).
    ///
    /// # Panics
    ///
    /// For an id beyond the table (the original reads beside it).
    #[doc(alias = "func_800D5210")]
    pub fn hud_icon(&self, transformation: TransformationId) -> u8 {
        self.entry_at(usize::from(Self::counted(transformation).0), "hud_icon")
            .hud_icon
    }

    /// Fills every entry the game starts with (the table part of `func_800D517C`): the shared
    /// switch off, each of the ids 0 to 0x13 at its base health plus `extra` where it has a base
    /// and takes the extra, current and highest alike.
    pub fn init(&mut self, extra: i32) {
        self.shared = 0;
        for id in 0..INIT_ENTRIES {
            let transformation = TransformationId(id);
            let base = base_health(transformation);
            let mut max = base;
            if base != 0 && takes_extra_health(transformation) {
                max = max.wrapping_add(extra);
            }
            let entry = &mut self.entries[usize::from(id)];
            entry.max = max as u8;
            entry.current = max as u8;
        }
    }

    /// The entry a transformation reads: while the health is shared, Banjo (0xA) reads Banjo and
    /// Kazooie's (1), and the two others (4 and 0xB) read entry 0; any other id reads its own.
    #[doc(alias = "func_800D4DD0")]
    pub fn entry_of(&self, transformation: TransformationId) -> usize {
        match (self.shared != 0, transformation) {
            (true, TransformationId::BANJO) => 1,
            (true, TransformationId(4)) | (true, TransformationId::KAZOOIE) => 0,
            _ => usize::from(transformation.0),
        }
    }

    /// Sets a transformation's current health, kept between 0 and its highest (`func_800D4FB8`;
    /// the first person's id 9 counts as 1, the shared switch maps the id as
    /// [`HealthTable::entry_of`]).
    ///
    /// # Panics
    ///
    /// For an id whose entry is beyond the table (the original writes beside it; the callers pass
    /// the ids 0 to 0x13).
    #[doc(alias = "func_800D4FB8")]
    pub fn set_current(&mut self, transformation: TransformationId, value: i32) {
        let index = self.entry_of(Self::counted(transformation));
        let entry = self
            .entries
            .get_mut(index)
            .unwrap_or_else(|| panic!("set_current: the health table has no entry {index}"));
        entry.current = value.clamp(0, i32::from(entry.max)) as u8;
    }

    /// Sets the health a transformation starts with when the player changes into it from
    /// `from` (`func_800D5034`; the original is K&R and numbers the source first). The entries of
    /// the rules are read by the raw ids (no shared-health mapping, only the first person's 9
    /// counts as 1); the writes go through [`HealthTable::set_current`], which maps. By the
    /// target:
    ///
    /// * Banjo-Kazooie (1): the highest health from 0, 2, 6, 7, 8, 12, 15, 16, 18 and 19; the
    ///   sum of Banjo's and Kazooie's from 0xA and 0xB; else the health stays.
    /// * 2 (the snowball): 1.
    /// * 6, 7, 8 and 12 to 0x13: the highest health.
    /// * Banjo (0xA) and Kazooie (0xB): from 0 both get their highest health (the other is set
    ///   first); else half of the source's health, rounded down, with the odd one to Banjo, at
    ///   least 1.
    /// * Any other: the health stays (it is set again, clamped).
    ///
    /// # Panics
    ///
    /// For a source or a target whose entry is beyond the table (the original reads beside it).
    #[doc(alias = "func_800D5034")]
    pub fn refill_on_change(&mut self, from: TransformationId, to: TransformationId) {
        let to = Self::counted(to);
        let entry = |table: &Self, id: TransformationId| {
            *table.entries.get(usize::from(id.0)).unwrap_or_else(|| {
                panic!("refill_on_change: the health table has no entry {}", id.0)
            })
        };
        let HealthEntry { current, max, .. } = entry(self, to);
        let mut health = i32::from(current);
        let max = i32::from(max);
        match to.0 {
            1 => match from.0 {
                0 | 2 | 6 | 7 | 8 | 12 | 15 | 16 | 18 | 19 => health = max,
                10 | 11 => {
                    health = i32::from(entry(self, TransformationId::BANJO).current)
                        + i32::from(entry(self, TransformationId::KAZOOIE).current);
                }
                _ => {}
            },
            2 => health = 1,
            6..=8 | 12..=19 => health = max,
            10 | 11 => {
                if from.0 == 0 {
                    health = max;
                    let other = if to == TransformationId::BANJO {
                        TransformationId::KAZOOIE
                    } else {
                        TransformationId::BANJO
                    };
                    self.set_current(other, max);
                } else {
                    let source = i32::from(entry(self, from).current);
                    health = source / 2;
                    if to == TransformationId::BANJO {
                        health += source % 2;
                    }
                    if health == 0 {
                        health = 1;
                    }
                }
            }
            _ => {}
        }
        self.set_current(to, health);
    }

    /// Sets the shared-health switch, as it comes.
    #[doc(alias = "func_800D5234")]
    pub fn set_shared(&mut self, shared: i32) {
        self.shared = shared;
    }

    /// The shared-health switch.
    #[doc(alias = "func_800D5240")]
    pub fn shared(&self) -> i32 {
        self.shared
    }
}

/// The transformations `init` fills (`func_800D517C` loops over the ids 0 to 0x13).
const INIT_ENTRIES: u8 = 0x14;

/// The health a transformation starts with, before the extra honeycombs (`func_800D4EF4`).
#[doc(alias = "func_800D4EF4")]
pub fn base_health(transformation: TransformationId) -> i32 {
    match transformation.0 {
        1 | 2 | 8 => 5,
        6 => 3,
        7 => 6,
        10 => 3,
        11 => 2,
        12 => 5,
        13 => 4,
        15 | 18 => 4,
        _ => 0,
    }
}

/// Whether the extra honeycombs raise a transformation's health (`func_800D4F9C`): all but the
/// snowball's.
#[doc(alias = "func_800D4F9C")]
pub fn takes_extra_health(transformation: TransformationId) -> bool {
    transformation != TransformationId::SNOWBALL
}

/// Adds `delta` to a transformation's health, kept between 0 and its highest, and plays the hurt
/// jingle for a negative `delta` (`func_800D4E18`).
///
/// # Panics
///
/// For an id whose entry is beyond the table.
#[doc(alias = "func_800D4E18")]
pub fn add_health<W: PlayersState + MusicWorld>(
    world: &mut W,
    transformation: TransformationId,
    delta: i32,
) {
    if delta < 0 {
        world.start_track(HURT_JINGLE);
    }
    let table = &mut world.players_mut().health;
    let value = i32::from(table.current(transformation)).wrapping_add(delta);
    table.set_current(transformation, value);
}

/// Fills the health table the game starts with (`func_800D517C`): the extra honeycombs come from
/// the game flags ([`extra_health`]).
#[doc(alias = "func_800D517C")]
pub fn init_health<W: PlayersState + ProgressWorld>(world: &mut W) {
    let extra = extra_health(world);
    world.players_mut().health.init(extra);
}

/// Adds `delta` to a slot's health in a deathmatch, kept between 0 and its highest, and plays the
/// hurt jingle for a negative `delta` (`func_800F9EC0`; the original has no `return`).
///
/// # Panics
///
/// For a slot outside 0 to 7 (the original reads beside the array).
#[doc(alias = "func_800F9EC0")]
pub fn change_slot_health<W: PlayersState + MusicWorld>(
    world: &mut W,
    slot: PlayerSlot,
    delta: i32,
) {
    if delta < 0 {
        world.start_track(HURT_JINGLE);
    }
    let value = i32::from(slot_health(world, slot)).wrapping_add(delta);
    set_slot_health(world, slot, value);
}

/// A slot's current health in a deathmatch (`func_800F9F04`).
///
/// # Panics
///
/// As [`change_slot_health`].
#[doc(alias = "func_800F9F04")]
pub fn slot_health<W: PlayersState>(world: &W, slot: PlayerSlot) -> i16 {
    world.players().slot_health[slot.index()].current
}

/// A slot's highest health in a deathmatch (`func_800F9F18`).
///
/// # Panics
///
/// As [`change_slot_health`].
#[doc(alias = "func_800F9F18")]
pub fn slot_max_health<W: PlayersState>(world: &W, slot: PlayerSlot) -> i16 {
    world.players().slot_health[slot.index()].max
}

/// Sets a slot's current health in a deathmatch, kept between 0 and its highest (`func_800F9F2C`).
///
/// # Panics
///
/// As [`change_slot_health`].
#[doc(alias = "func_800F9F2C")]
pub fn set_slot_health<W: PlayersState>(world: &mut W, slot: PlayerSlot, value: i32) {
    let entry = &mut world.players_mut().slot_health[slot.index()];
    let max = i32::from(entry.max);
    // The original tests the highest health only for a value of 0 and above, so a negative
    // highest health is stored as it is.
    let value = if value < 0 {
        0
    } else if max < value {
        max
    } else {
        value
    };
    entry.current = value as i16;
}

/// Sets a slot's highest health in a deathmatch (`func_800F9F74`; the original has no `return`).
///
/// # Panics
///
/// As [`change_slot_health`].
#[doc(alias = "func_800F9F74")]
pub fn set_slot_max_health<W: PlayersState>(world: &mut W, slot: PlayerSlot, max: i32) {
    world.players_mut().slot_health[slot.index()].max = max as i16;
}

/// The healths of a deathmatch, per slot (`D_80135530`: current and highest, `s16` each).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotHealth {
    pub current: i16,
    pub max: i16,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(shared: i32) -> HealthTable {
        HealthTable {
            entries: [HealthEntry::default(); HealthTable::ENTRIES],
            shared,
            damage_blocked: 0,
        }
    }

    #[test]
    fn entry_of_maps_banjo_and_kazooie_only_while_shared() {
        let (apart, shared) = (table(0), table(1));
        for id in 0..=u8::MAX {
            assert_eq!(apart.entry_of(TransformationId(id)), usize::from(id));
        }
        assert_eq!(shared.entry_of(TransformationId::BANJO), 1);
        assert_eq!(shared.entry_of(TransformationId::KAZOOIE), 0);
        assert_eq!(shared.entry_of(TransformationId(4)), 0);
        assert_eq!(shared.entry_of(TransformationId(5)), 5);
        assert_eq!(table(-3).entry_of(TransformationId::BANJO), 1);
    }

    #[test]
    fn the_reads_map_the_first_person_and_the_shared_switch() {
        let mut shared = table(1);
        shared.entries[1] = HealthEntry {
            hud_icon: 7,
            current: 3,
            max: 5,
        };
        shared.entries[0] = HealthEntry {
            hud_icon: 8,
            current: 1,
            max: 2,
        };
        // The first person reads Banjo-Kazooie; the icon read does not map the shared switch.
        assert_eq!(shared.current(TransformationId::FIRST_PERSON), 3);
        assert_eq!(shared.current(TransformationId::BANJO), 3);
        assert_eq!(shared.max(TransformationId::KAZOOIE), 2);
        assert_eq!(shared.hud_icon(TransformationId::FIRST_PERSON), 7);
        assert_eq!(shared.hud_icon(TransformationId::KAZOOIE), 0);
    }

    #[test]
    #[should_panic(expected = "the health table has no entry")]
    fn a_read_beyond_the_table_panics() {
        let _ = table(0).current(TransformationId(HealthTable::ENTRIES as u8));
    }

    #[test]
    fn init_fills_the_bases_plus_the_extra_where_they_take_it() {
        let mut filled = table(5);
        filled.entries[20].max = 9;
        filled.init(2);
        assert_eq!(filled.shared, 0);
        for id in 0..INIT_ENTRIES {
            let transformation = TransformationId(id);
            let base = base_health(transformation);
            let expected = if base != 0 && takes_extra_health(transformation) {
                base + 2
            } else {
                base
            };
            let entry = filled.entries[usize::from(id)];
            assert_eq!(i32::from(entry.max), expected);
            assert_eq!(entry.current, entry.max);
        }
        assert_eq!(
            filled.entries[20].max, 9,
            "the entry past the init's ids stays"
        );
        assert_eq!(
            i32::from(filled.entries[usize::from(TransformationId::SNOWBALL.0)].max),
            base_health(TransformationId::SNOWBALL),
            "the snowball takes no extra"
        );
    }

    #[test]
    fn the_snowball_takes_no_extra_health() {
        assert!(!takes_extra_health(TransformationId::SNOWBALL));
        assert!(takes_extra_health(TransformationId::BANJO_KAZOOIE));
    }

    #[test]
    fn the_shared_switch_is_stored_as_it_comes() {
        let mut table = table(0);
        table.set_shared(-7);
        assert_eq!(table.shared(), -7);
    }
}
