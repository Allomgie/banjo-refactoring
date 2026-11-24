//! The table of the egg kinds (`EggTypes`; `overlays/gc/egg.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/eggs.md` fills it in. Step K0-c ports the
//! six level-0 lookups: [`EggTypes::kind_of_marker_id`] (`gcegg_entrypoint_0`),
//! [`EggTypes::kind_of_actor_id`] (`gcegg_entrypoint_1`), [`EggTypes::selection_sound`]
//! (`gcegg_entrypoint_2`), [`EggTypes::jingle`] (`gcegg_entrypoint_3`),
//! [`EggTypes::sparkle_colour`] (`gcegg_entrypoint_4`) and [`EggTypes::item`]
//! (`gcegg_entrypoint_5`), and the two functions that ask the world, [`egg_available`]
//! (`gcegg_entrypoint_6`) and [`egg_hit_kind`] (`gcegg_entrypoint_7`); the table is the roster's
//! ([`Players::egg_types`](crate::actors::player::Players::egg_types)).
//!
//! Equivalence decisions:
//! - The original searches the 14-byte records unrolled by four; the port searches them in
//!   order, which finds the same first record. Its ids are `int`s compared with the records'
//!   halfwords, so an id outside the halfword range matches no record.
//! - The field reads index the table with the kind and no test. A kind beyond the table reads
//!   beside it there (a glitch candidate; the callers keep to the table): the port panics.

use crate::actors::player::{AbilityId, EggKind, PlayersState};
use crate::session::SessionWorld;
use crate::subsystems::progress::ProgressWorld;

/// T4. The egg table (`gc/egg`).
#[derive(Default)]
pub struct EggTypes {
    pub rows: Vec<EggTypeRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggTypeRow {
    pub marker_id: i16,
    pub selection_sound: i16,
    pub actor_id: i16,
    pub jingle: i16,
    pub kind: EggKind,
    pub item: u8,
    pub ability: u8,
    pub hit_kind: u8,
    pub sparkle_colour: u8,
}

impl EggTypes {
    /// The row of a kind.
    ///
    /// # Panics
    /// With "egg types: kind beyond the table" for a kind the table has no row for.
    #[must_use]
    pub fn row(&self, kind: EggKind) -> &EggTypeRow {
        self.rows
            .get(usize::from(kind.0))
            .unwrap_or_else(|| panic!("egg types: kind beyond the table"))
    }

    /// The kind of the first row whose marker id is `id`; none (kind 0) when no row has it.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_0")]
    pub fn kind_of_marker_id(&self, id: i32) -> EggKind {
        self.rows
            .iter()
            .find(|row| i32::from(row.marker_id) == id)
            .map_or(EggKind::NONE, |row| row.kind)
    }

    /// The kind of the first row whose actor id is `id`; none (kind 0) when no row has it.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_1")]
    pub fn kind_of_actor_id(&self, id: i32) -> EggKind {
        self.rows
            .iter()
            .find(|row| i32::from(row.actor_id) == id)
            .map_or(EggKind::NONE, |row| row.kind)
    }

    /// The sound played when the kind is selected.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_2")]
    pub fn selection_sound(&self, kind: EggKind) -> i16 {
        self.row(kind).selection_sound
    }

    /// The jingle of the kind.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_3")]
    pub fn jingle(&self, kind: EggKind) -> i16 {
        self.row(kind).jingle
    }

    /// The colour of the kind's sparkle.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_4")]
    pub fn sparkle_colour(&self, kind: EggKind) -> u8 {
        self.row(kind).sparkle_colour
    }

    /// The item of the kind.
    #[must_use]
    #[doc(alias = "gcegg_entrypoint_5")]
    pub fn item(&self, kind: EggKind) -> u8 {
        self.row(kind).item
    }
}

/// The ability a row names when the egg needs none: the egg is always available.
const ALWAYS_AVAILABLE: u8 = 0x3C;

/// Whether the player has the egg: its row's ability is the "always" value, or the ability is
/// learned (`gcegg_entrypoint_6`). The ability is asked only for the other rows.
///
/// # Panics
/// As [`EggTypes::row`].
#[must_use]
#[doc(alias = "gcegg_entrypoint_6")]
pub fn egg_available<W: PlayersState + ProgressWorld>(world: &mut W, kind: EggKind) -> bool {
    let ability = world.players().egg_types.row(kind).ability;
    ability == ALWAYS_AVAILABLE || world.ability_learned(AbilityId(i32::from(ability)))
}

/// What the egg of a kind does to what it hits: 1 outside a multiplayer game, else the row's
/// hit kind (`gcegg_entrypoint_7`). The row is read only in a multiplayer game.
///
/// # Panics
/// As [`EggTypes::row`], in a multiplayer game.
#[must_use]
#[doc(alias = "gcegg_entrypoint_7")]
pub fn egg_hit_kind<W: PlayersState + SessionWorld>(world: &mut W, kind: EggKind) -> u8 {
    if world.in_multiplayer() {
        world.players().egg_types.row(kind).hit_kind
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> EggTypes {
        let row = |marker_id, actor_id, kind| EggTypeRow {
            marker_id,
            selection_sound: i16::from(kind) * 10,
            actor_id,
            jingle: i16::from(kind) * 100,
            kind: EggKind(kind),
            item: kind + 0x40,
            ability: 0,
            hit_kind: 0,
            sparkle_colour: kind + 0x30,
        };
        EggTypes {
            rows: vec![row(1, 2, 0), row(3, 4, 1), row(3, 6, 2)],
        }
    }

    #[test]
    fn the_first_matching_row_gives_the_kind() {
        let table = table();
        assert_eq!(table.kind_of_marker_id(3), EggKind(1));
        assert_eq!(table.kind_of_actor_id(6), EggKind(2));
    }

    #[test]
    fn an_unknown_or_out_of_range_id_gives_none() {
        let table = table();
        assert_eq!(table.kind_of_marker_id(99), EggKind::NONE);
        assert_eq!(table.kind_of_marker_id(0x10001), EggKind::NONE);
        assert_eq!(table.kind_of_actor_id(-1), EggKind::NONE);
    }

    #[test]
    fn the_field_reads_take_the_row_of_the_kind() {
        let table = table();
        let kind = EggKind(2);
        assert_eq!(table.selection_sound(kind), 20);
        assert_eq!(table.jingle(kind), 200);
        assert_eq!(table.sparkle_colour(kind), 0x32);
        assert_eq!(table.item(kind), 0x42);
    }

    #[test]
    #[should_panic(expected = "egg types: kind beyond the table")]
    fn a_kind_beyond_the_table_panics() {
        let _ = table().item(EggKind(3));
    }
}
