//! The health of the transformations and of the slots (`core2/1EAE6C0.c`).
//!
//! This step (4c K0-a) ports the shared-health switch's accessors [`HealthTable::set_shared`]
//! (`func_800D5234`) and [`HealthTable::shared`] (`func_800D5240`) and the lookup
//! [`HealthTable::entry_of`] (`func_800D4DD0`) that the health functions of later steps share.
//!
//! Equivalence decisions:
//!
//! * [`HealthTable::entry_of`] is public where the plan keeps it private (H1): the oracle's
//!   adapter lives in another crate. Its callers, the health reads and writes, are in this module
//!   later; the result is an index that is not checked against the table here (the original
//!   does not either; its callers index with it).
//! * The shared switch is any word (O1): only 0 and not 0 matter, and the setter stores the
//!   argument as it comes.

use crate::actors::player::TransformationId;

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
        let transformation = if transformation == TransformationId::FIRST_PERSON {
            TransformationId::BANJO_KAZOOIE
        } else {
            transformation
        };
        let index = self.entry_of(transformation);
        let entry = self
            .entries
            .get_mut(index)
            .unwrap_or_else(|| panic!("set_current: the health table has no entry {index}"));
        entry.current = value.clamp(0, i32::from(entry.max)) as u8;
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
    fn the_shared_switch_is_stored_as_it_comes() {
        let mut table = table(0);
        table.set_shared(-7);
        assert_eq!(table.shared(), -7);
    }
}
