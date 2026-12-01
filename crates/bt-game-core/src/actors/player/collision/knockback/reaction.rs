//! The hit reaction (`HitReaction`): which entry of the overlay's reaction table the current hit uses.
//!
//! The table (`D_808000B0_bareact`, ROM content of `ba/react`) is a list of entries of 16 bytes that
//! ends with an entry whose kind is 0. The player's word +0xEC points into it \[O14\]: here it is the
//! index of the entry. `bareact_entrypoint_0` (the size) is dropped (D-20).
//!
//! A getter before any kind has matched reads through the NULL pointer of the original: it panics
//! ("no hit reaction", a glitch candidate).

// ---------------------------------------------------------------- collision_knockback
/// T1. +0xEC \[O14\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitReaction {
    pub entry: Option<HitReactionRef>,
}

/// The index of an entry of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitReactionRef(pub u16);

/// An entry of the reaction table (16 bytes: the kind and the class, then three floats).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitReactionEntry {
    /// The hit kind the entry answers (+0x00). 0 ends the table.
    pub kind: u8,
    /// +0x01. 2 pushes the player on the stick's physics.
    pub class: u8,
    /// +0x04.
    pub vertical_speed: f32,
    /// +0x08.
    pub gravity: f32,
    /// +0x0C.
    pub horizontal_speed: f32,
}

/// The reaction table (`D_808000B0_bareact`): ROM content. The entries before the terminator.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitReactionTable {
    pub entries: Vec<HitReactionEntry>,
}

impl HitReactionTable {
    /// The first entry whose kind is `kind`. The kind 0 never matches (it ends the table), and a
    /// kind beyond a byte matches none.
    pub fn find(&self, kind: i32) -> Option<HitReactionRef> {
        self.entries
            .iter()
            .position(|entry| i32::from(entry.kind) == kind)
            .map(|index| HitReactionRef(index as u16))
    }
}

impl HitReaction {
    /// Takes the first entry whose kind is `kind`; the reference stays when none matches. The kind 0
    /// never matches (it ends the table), and a kind beyond a byte matches none
    /// (`bareact_entrypoint_1`, `_bareact_entrypoint_1`).
    #[doc(alias = "bareact_entrypoint_1")]
    #[doc(alias = "_bareact_entrypoint_1")]
    pub fn select(&mut self, table: &HitReactionTable, kind: i32) {
        if let Some(found) = table.find(kind) {
            self.entry = Some(found);
        }
    }

    /// The entry the reference names.
    ///
    /// # Panics
    ///
    /// "no hit reaction" when no kind has matched yet (the original reads through NULL).
    fn entry<'t>(&self, table: &'t HitReactionTable) -> &'t HitReactionEntry {
        let reference = self.entry.expect("no hit reaction");
        &table.entries[usize::from(reference.0)]
    }

    /// The class of the entry (`bareact_entrypoint_2`, `_bareact_entrypoint_2`).
    ///
    /// # Panics
    ///
    /// "no hit reaction" before a kind has matched.
    #[doc(alias = "bareact_entrypoint_2")]
    #[doc(alias = "_bareact_entrypoint_2")]
    pub fn class(&self, table: &HitReactionTable) -> u8 {
        self.entry(table).class
    }

    /// The vertical speed of the entry (`bareact_entrypoint_3`, `_bareact_entrypoint_3`).
    ///
    /// # Panics
    ///
    /// "no hit reaction" before a kind has matched.
    #[doc(alias = "bareact_entrypoint_3")]
    #[doc(alias = "_bareact_entrypoint_3")]
    pub fn vertical_speed(&self, table: &HitReactionTable) -> f32 {
        self.entry(table).vertical_speed
    }

    /// The horizontal speed of the entry (`bareact_entrypoint_4`, `_bareact_entrypoint_4`).
    ///
    /// # Panics
    ///
    /// "no hit reaction" before a kind has matched.
    #[doc(alias = "bareact_entrypoint_4")]
    #[doc(alias = "_bareact_entrypoint_4")]
    pub fn horizontal_speed(&self, table: &HitReactionTable) -> f32 {
        self.entry(table).horizontal_speed
    }

    /// The gravity of the entry (`bareact_entrypoint_5`, `_bareact_entrypoint_5`).
    ///
    /// # Panics
    ///
    /// "no hit reaction" before a kind has matched.
    #[doc(alias = "bareact_entrypoint_5")]
    #[doc(alias = "_bareact_entrypoint_5")]
    pub fn gravity(&self, table: &HitReactionTable) -> f32 {
        self.entry(table).gravity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> HitReactionTable {
        let entry = |kind, class| HitReactionEntry {
            kind,
            class,
            vertical_speed: f32::from(kind) * 10.0,
            gravity: -1.0,
            horizontal_speed: 5.0,
        };
        HitReactionTable {
            entries: vec![entry(1, 1), entry(2, 2), entry(2, 3)],
        }
    }

    #[test]
    fn takes_the_first_entry_of_the_kind() {
        let table = table();
        let mut reaction = HitReaction::default();
        reaction.select(&table, 2);
        assert_eq!(reaction.entry, Some(HitReactionRef(1)));
        assert_eq!(reaction.class(&table), 2);
        assert_eq!(reaction.vertical_speed(&table), 20.0);
    }

    #[test]
    fn keeps_the_reference_when_nothing_matches() {
        let table = table();
        let mut reaction = HitReaction::default();
        reaction.select(&table, 1);
        reaction.select(&table, 0);
        reaction.select(&table, 257);
        assert_eq!(reaction.entry, Some(HitReactionRef(0)));
    }

    #[test]
    #[should_panic(expected = "no hit reaction")]
    fn a_getter_before_a_match_panics() {
        let _ = HitReaction::default().gravity(&table());
    }
}
