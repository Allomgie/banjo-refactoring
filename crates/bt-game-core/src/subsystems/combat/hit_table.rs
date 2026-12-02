//! `subsystems::combat::hit_table` (TU `gl/hittableDll.c`): the table of hits.
//!
//! One row per marker kind that can be hit (ROM content), 32 columns, each a rule on the attacker;
//! the first column whose cell is not empty and whose rule holds gives the hit, a packed halfword of
//! six fields. This module ports the overlay's 13 functions (plan `l9/combat.md` F7 to F15):
//!
//! | Original | Rust |
//! |---|---|
//! | `_glhittableDll_entrypoint_0` | [`HitTable::build_row_index`] |
//! | `_glhittableDll_entrypoint_1` | [`resolve_hit`] |
//! | `_glhittableDll_entrypoint_2` | [`HitMatch::is_cell`] |
//! | `_glhittableDll_entrypoint_3` | [`resolve_matched_hit`] |
//! | `_glhittableDll_entrypoint_4` | [`match_hit`] |
//! | `_glhittableDll_entrypoint_5` to `_10` | [`HitTable::player_response`], [`HitTable::health_counter`], [`HitTable::knock_back`], [`HitTable::player_damage`], [`HitTable::damage`], [`HitTable::reward`] |
//! | `func_80800444` | [`attacker_kind`] |
//! | `func_808004D8` | [`attack_kind`] |
//!
//! `func_800D8F40` (4b-2's getter of the row index, which the overlay reads through) is not a
//! function here: the index is the field [`HitTable::row_of_kind`] (D-20).
//!
//! **State.** The original's three tables are `D_8012C030` (the row of each marker kind, built by
//! entry 0), `D_80800530` (the rows, 153 of 0x44 bytes, initialised data) and `D_80802DD4` (32
//! pairs of a rule function and a value, and a terminator pair). All three are ROM content: the
//! loader of `bt_game` hands over the rows and, for each pair, a [`RuleTest`] (the loader maps the
//! pair's function address to one of the two rule tests) and the value ([`HitTable::new`]).
//!
//! **Calls into the rest of the game** go through [`HitTableWorld`], one method per original callee
//! (the player's attack and transformation queries of the rules, and the dispatch of a hit to a
//! marker's handlers).
//!
//! **Unusual forms of the original.**
//! - Entry 1 and entry 4 are old-style (K&R) definitions: entry 1 calls entry 4 without
//!   arguments, which therefore sees entry 1's own two argument registers (attacker, target). The
//!   port passes them.
//! - The two rule functions are called by the loop with the attacker and the target; the second one
//!   of them passes its second register on, so the player's attack query is asked about the
//!   target. The port passes the target.
//! - Entry 4's loop keeps a running pointer to the cell and ORs the row's default into it: the cell
//!   it tests is the cell OR the default, as the six field entries combine them.
//!
//! **Glitch candidates** (`docs/DEVIATIONS.md`): a target marker kind of 920 or more reads past the
//! row index (G1, [`match_hit`]); a field read of a match without a cell reads row 0xFFFF past the
//! table (G2, [`HitTable::cell`]).

use crate::actors::framework::markers::{Marker, MarkerId};
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::{AttackKind, PlayerSlot, TransformationMask};
use crate::subsystems::combat::CombatState;

/// T24. What the hit table answers for an attacker and a target (`_glhittableDll_entrypoint_4`): the
/// row in the high and the column in the low halfword, or one of two sentinels \[O4: two "none" that the
/// callers treat differently, so a typed id, not an `Option`\]. The value passes through (O2). Owner:
/// group L9 (4a's K0-D declared it provisionally in `actors::framework::handlers`, which re-exports it).
/// Used by the player's collision (4c group 4), the eggs (4c group 6), `subsystems::combat` and the
/// kinds of wave 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitMatch(pub i32);

impl HitMatch {
    /// -1: the target's kind has no row (`resolve_hit` answers `false`).
    pub const NO_ROW: HitMatch = HitMatch(-1);
    /// -2: the row has no rule for the attacker (`resolve_hit` answers `true` without a hit).
    pub const NO_RULE: HitMatch = HitMatch(-2);

    /// Whether the word names a cell: it is neither sentinel.
    #[doc(alias = "_glhittableDll_entrypoint_2")]
    pub fn is_cell(self) -> bool {
        self != HitMatch::NO_ROW && self != HitMatch::NO_RULE
    }

    /// The match of a cell: the row in the high halfword, the column in the low one.
    pub fn cell(row: usize, column: usize) -> HitMatch {
        HitMatch((((row & 0xFFFF) << 16) | (column & 0xFFFF)) as i32)
    }

    /// The row of the match (the high halfword).
    pub fn row(self) -> usize {
        ((self.0 >> 16) & 0xFFFF) as usize
    }

    /// The column of the match (the low halfword).
    pub fn column(self) -> usize {
        (self.0 & 0xFFFF) as usize
    }
}

/// T5. The number of marker kinds the row index covers (entry 0's loop).
pub const MARKER_KIND_COUNT: usize = 0x398;

/// T5. The rules (columns) of a row (entry 4's loop).
pub const HIT_RULES: usize = 32;

/// T8 \[O3: one halfword, six fields read through views\]. A cell of a row: bits 15 to 12
/// `player_response`, 11 to 10 `health_counter`, 9 to 7 `knock_back`, 6 to 5 `player_damage`, 4 to 2
/// `damage`, 1 to 0 `reward`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitCell(pub u16);

impl HitCell {
    /// The field of `width` bits whose lowest bit is `shift`.
    fn field(self, shift: u32, width: u32) -> i32 {
        i32::from((self.0 >> shift) & ((1 << width) - 1))
    }

    /// Whether the word is 0: the column has no hit.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// What the player does in response (bits 15 to 12).
    pub fn player_response(self) -> i32 {
        self.field(12, 4)
    }

    /// The health counter the hit works on (bits 11 to 10).
    pub fn health_counter(self) -> i32 {
        self.field(10, 2)
    }

    /// The knock back (bits 9 to 7).
    pub fn knock_back(self) -> i32 {
        self.field(7, 3)
    }

    /// The damage the hit does to a player (bits 6 to 5).
    pub fn player_damage(self) -> i32 {
        self.field(5, 2)
    }

    /// The damage (bits 4 to 2).
    pub fn damage(self) -> i32 {
        self.field(2, 3)
    }

    /// The reward (bits 1 to 0).
    pub fn reward(self) -> i32 {
        self.field(0, 2)
    }
}

impl core::ops::BitOr for HitCell {
    type Output = HitCell;

    fn bitor(self, other: HitCell) -> HitCell {
        HitCell(self.0 | other.0)
    }
}

/// T7. One row of the table (0x44 bytes): the marker kind it serves, the default cell that is OR-ed
/// into every cell, and the 32 cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitRow {
    pub marker_kind: u16,
    pub default: HitCell,
    pub cells: [HitCell; HIT_RULES],
}

/// T9 \[R-hook\]. The two tests a column can make on the attacker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleTest {
    /// `func_80800444`: the attacker marker's kind (-1 for none or for a player who cannot hit).
    AttackerKind,
    /// `func_808004D8`: the attacking player's attack kind (6 for none, 0 for a non-player).
    AttackKind,
}

/// T6. The hit table: the state of `subsystems::combat::hit_table`, a field of
/// [`Combat`](crate::subsystems::combat::Combat).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HitTable {
    /// T1. The row of each marker kind; `None` where no row names it. Built by
    /// [`build_row_index`](Self::build_row_index) at map load (the original's `D_8012C030`, which
    /// `func_800D8F40` hands out).
    #[doc(alias = "D_8012C030")]
    #[doc(alias = "func_800D8F40")]
    pub row_of_kind: Box<[Option<u8>; MARKER_KIND_COUNT]>,
    /// T2 (ROM content, `D_80800530`).
    #[doc(alias = "D_80800530")]
    pub rows: Vec<HitRow>,
    /// T3 (ROM content, `D_80802DD4`): each column's test and the value it must answer.
    #[doc(alias = "D_80802DD4")]
    pub rules: [(RuleTest, i32); HIT_RULES],
}

impl Default for HitTable {
    /// No rows, no index, every rule the attack kind's test with the value 0.
    fn default() -> Self {
        HitTable {
            row_of_kind: Box::new([None; MARKER_KIND_COUNT]),
            rows: Vec::new(),
            rules: [(RuleTest::AttackKind, 0); HIT_RULES],
        }
    }
}

impl HitTable {
    /// A table over the ROM's rows and rules; the row index is empty until
    /// [`build_row_index`](Self::build_row_index) runs.
    pub fn new(rows: Vec<HitRow>, rules: [(RuleTest, i32); HIT_RULES]) -> HitTable {
        HitTable {
            rows,
            rules,
            ..HitTable::default()
        }
    }

    /// Builds the row index: each marker kind's first row, or none.
    ///
    /// # Panics
    ///
    /// For a row beyond 255 (the index holds a byte; the table has 153 rows).
    #[doc(alias = "_glhittableDll_entrypoint_0")]
    pub fn build_row_index(&mut self) {
        for (kind, slot) in self.row_of_kind.iter_mut().enumerate() {
            *slot = self
                .rows
                .iter()
                .position(|row| usize::from(row.marker_kind) == kind)
                .map(|row| u8::try_from(row).expect("hit table: more rows than the index holds"));
        }
    }

    /// The cell of a hit OR-ed with its row's default: the word the six field views read.
    ///
    /// # Panics
    ///
    /// "hit table: field of a match without a cell" for a sentinel (the original indexes row 0xFFFF,
    /// past the table; G2) and for a column of 32 or more.
    pub fn cell(&self, hit: HitMatch) -> HitCell {
        let row = self
            .rows
            .get(hit.row())
            .filter(|_| hit.column() < HIT_RULES)
            .unwrap_or_else(|| panic!("hit table: field of a match without a cell"));
        row.default | row.cells[hit.column()]
    }

    /// What the player does in response to the hit (bits 15 to 12 of the cell and the default).
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_5")]
    pub fn player_response(&self, hit: HitMatch) -> i32 {
        self.cell(hit).player_response()
    }

    /// The health counter the hit works on.
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_6")]
    pub fn health_counter(&self, hit: HitMatch) -> i32 {
        self.cell(hit).health_counter()
    }

    /// The knock back of the hit.
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_7")]
    pub fn knock_back(&self, hit: HitMatch) -> i32 {
        self.cell(hit).knock_back()
    }

    /// The damage the hit does to a player.
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_8")]
    pub fn player_damage(&self, hit: HitMatch) -> i32 {
        self.cell(hit).player_damage()
    }

    /// The damage of the hit.
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_9")]
    pub fn damage(&self, hit: HitMatch) -> i32 {
        self.cell(hit).damage()
    }

    /// The reward of the hit.
    ///
    /// # Panics
    ///
    /// As [`cell`](Self::cell).
    #[doc(alias = "_glhittableDll_entrypoint_10")]
    pub fn reward(&self, hit: HitMatch) -> i32 {
        self.cell(hit).reward()
    }
}

/// What the hit table asks of the rest of the game: one method per original callee.
pub trait HitTableWorld: ActorWorld + CombatState {
    /// `func_800F52B8`. The player's attack on a target; `NONE` (0) without one.
    fn player_attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind;
    /// `func_800F64A4`. Whether the player's transformation is in the mask.
    fn player_has_transformation_in(
        &mut self,
        player: PlayerSlot,
        transformations: TransformationMask,
    ) -> bool;
    /// `func_800EB2DC`. Tells the marker's handlers of a hit by the attacker.
    fn dispatch_hit_to(&mut self, marker: MarkerId, attacker: Option<MarkerId>, hit: HitMatch);
}

/// The transformations that cannot attack (`func_80800444`'s mask, 0x42000).
const CANNOT_ATTACK: TransformationMask = TransformationMask(0x42000);

/// The attack kind the rules read for no attacker (`func_808004D8`).
const NO_ATTACKER_KIND: i32 = 6;

/// The kind of a marker (its packed word's top ten bits) and, for a player's marker (kind 0), the
/// slot (the marker's actor index).
fn kind_and_slot(marker: &Marker) -> (u32, PlayerSlot) {
    (
        marker.packed.kind(),
        PlayerSlot(marker.actor_index().0 as i32),
    )
}

/// F12. The first rule's test: the attacker marker's kind, -1 for none, and -1 for a player who
/// cannot hit (its attack on the target is 6, or its transformation is in the mask 0x42000).
///
/// \[D\]: the original's player query takes one argument and the second register still holds the
/// rule's second argument, the target; the port passes it.
#[doc(alias = "func_80800444")]
pub fn attacker_kind<W: HitTableWorld>(
    world: &mut W,
    attacker: Option<MarkerId>,
    target: MarkerId,
) -> i32 {
    let Some(attacker) = attacker else {
        return -1;
    };
    let (kind, slot) = kind_and_slot(world.markers().get(attacker));
    if kind == 0
        && (world.player_attack_on(slot, Some(target)).0 == NO_ATTACKER_KIND
            || world.player_has_transformation_in(slot, CANNOT_ATTACK))
    {
        return -1;
    }
    kind as i32
}

/// F12. The second rule's test: the attacking player's attack kind (6 for no attacker, 0 for a
/// marker that is not a player's). \[D\]: the target is passed on as in [`attacker_kind`].
#[doc(alias = "func_808004D8")]
pub fn attack_kind<W: HitTableWorld>(
    world: &mut W,
    attacker: Option<MarkerId>,
    target: MarkerId,
) -> i32 {
    let Some(attacker) = attacker else {
        return NO_ATTACKER_KIND;
    };
    let (kind, slot) = kind_and_slot(world.markers().get(attacker));
    if kind == 0 {
        world.player_attack_on(slot, Some(target)).0
    } else {
        0
    }
}

/// F15. Whether the column's rule holds: its test on the attacker and the target answers the
/// column's value.
fn test_rule<W: HitTableWorld>(
    world: &mut W,
    (test, value): (RuleTest, i32),
    attacker: MarkerId,
    target: MarkerId,
) -> bool {
    let answer = match test {
        RuleTest::AttackerKind => attacker_kind(world, Some(attacker), target),
        RuleTest::AttackKind => attack_kind(world, Some(attacker), target),
    };
    answer == value
}

/// F8. The first rule of the target's row that matches the attacker: [`HitMatch::NO_ROW`] when the
/// target's marker kind has no row; else the first column, in ascending order, whose cell (OR the
/// row's default) is not empty and whose rule holds (the rule runs only for a non-empty cell);
/// [`HitMatch::NO_RULE`] when none does.
///
/// \[D\]: `_glhittableDll_entrypoint_1` calls the original with its own two argument registers.
///
/// # Panics
///
/// "hit table: no row index for marker kind K" for a target of marker kind 920 or more (the
/// original reads past the index; a marker kind is ten bits; G1).
#[doc(alias = "_glhittableDll_entrypoint_4")]
pub fn match_hit<W: HitTableWorld>(
    world: &mut W,
    attacker: MarkerId,
    target: MarkerId,
) -> HitMatch {
    let kind = world.markers().get(target).packed.kind() as usize;
    let index = world.combat().hit_table.row_of_kind.get(kind).copied();
    let Some(index) = index else {
        panic!("hit table: no row index for marker kind {kind}");
    };
    let Some(row) = index.map(usize::from) else {
        return HitMatch::NO_ROW;
    };
    let table = &world.combat().hit_table;
    let Some(hit_row) = table.rows.get(row) else {
        panic!("hit table: no row {row}");
    };
    let (hit_row, rules) = (*hit_row, table.rules);
    (0..HIT_RULES)
        .find(|&column| {
            !(hit_row.cells[column] | hit_row.default).is_empty()
                && test_rule(world, rules[column], attacker, target)
        })
        .map_or(HitMatch::NO_RULE, |column| HitMatch::cell(row, column))
}

/// F9. Sends a match's hit to both markers: `false` for [`HitMatch::NO_ROW`]; `true` without a hit
/// for [`HitMatch::NO_RULE`]; else the hit goes to the target (the attacker as the source), then to
/// the attacker (the target as the source), and the answer is `true`.
#[doc(alias = "_glhittableDll_entrypoint_3")]
pub fn resolve_matched_hit<W: HitTableWorld>(
    world: &mut W,
    attacker: MarkerId,
    target: MarkerId,
    hit: HitMatch,
) -> bool {
    if hit == HitMatch::NO_ROW {
        return false;
    }
    if hit == HitMatch::NO_RULE {
        return true;
    }
    world.dispatch_hit_to(target, Some(attacker), hit);
    world.dispatch_hit_to(attacker, Some(target), hit);
    true
}

/// F9. Matches an attacker and a target ([`match_hit`]) and sends the hit to both
/// ([`resolve_matched_hit`]).
///
/// # Panics
///
/// As [`match_hit`].
#[doc(alias = "_glhittableDll_entrypoint_1")]
pub fn resolve_hit<W: HitTableWorld>(world: &mut W, attacker: MarkerId, target: MarkerId) -> bool {
    let hit = match_hit(world, attacker, target);
    resolve_matched_hit(world, attacker, target, hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cell with every bit set, and with one bit set.
    #[test]
    fn the_six_views_read_their_bits() {
        let all = HitCell(0xFFFF);
        assert_eq!(all.player_response(), 0xF);
        assert_eq!(all.health_counter(), 3);
        assert_eq!(all.knock_back(), 7);
        assert_eq!(all.player_damage(), 3);
        assert_eq!(all.damage(), 7);
        assert_eq!(all.reward(), 3);
        for bit in 0..16 {
            let cell = HitCell(1 << bit);
            let views = [
                cell.reward(),
                cell.damage(),
                cell.player_damage(),
                cell.knock_back(),
                cell.health_counter(),
                cell.player_response(),
            ];
            let lowest = [0, 2, 5, 7, 10, 12];
            let widths = [2, 3, 2, 3, 2, 4];
            for ((view, low), width) in views.into_iter().zip(lowest).zip(widths) {
                let inside = (low..low + width).contains(&bit);
                assert_eq!(view, if inside { 1 << (bit - low) } else { 0 }, "bit {bit}");
            }
        }
    }

    #[test]
    fn a_cell_is_empty_only_when_the_word_is_zero() {
        assert!(HitCell(0).is_empty());
        assert!(!HitCell(1).is_empty());
        assert!(!HitCell(0x8000).is_empty());
    }

    #[test]
    fn the_two_sentinels_are_the_originals_negative_answers() {
        assert_eq!(HitMatch::NO_ROW, HitMatch(-1));
        assert_eq!(HitMatch::NO_RULE, HitMatch(-2));
        assert_ne!(HitMatch::NO_ROW, HitMatch::NO_RULE);
        assert!(!HitMatch::NO_ROW.is_cell());
        assert!(!HitMatch::NO_RULE.is_cell());
        assert!(HitMatch(0).is_cell());
        assert!(HitMatch(-3).is_cell());
        assert!(HitMatch(1).is_cell());
    }

    #[test]
    fn a_match_holds_the_row_high_and_the_column_low() {
        let hit = HitMatch::cell(0x98, 31);
        assert_eq!(hit.0, 0x0098_001F);
        assert_eq!(hit.row(), 0x98);
        assert_eq!(hit.column(), 31);
        assert_eq!(HitMatch::NO_ROW.row(), 0xFFFF);
        assert_eq!(HitMatch::NO_ROW.column(), 0xFFFF);
        assert_eq!(HitMatch::NO_RULE.row(), 0xFFFF);
        assert_eq!(HitMatch::NO_RULE.column(), 0xFFFE);
    }

    fn table() -> HitTable {
        let mut rows = vec![HitRow::default(); 5];
        for (index, row) in rows.iter_mut().enumerate() {
            row.marker_kind = [0x10, 0x20, 0x10, 0x397, 0][index];
        }
        rows[1].default = HitCell(0x0004);
        rows[1].cells[3] = HitCell(0x1000);
        HitTable::new(rows, [(RuleTest::AttackKind, 0); HIT_RULES])
    }

    #[test]
    fn the_row_index_names_the_first_row_of_each_kind() {
        let mut table = table();
        assert!(table.row_of_kind.iter().all(Option::is_none));
        table.build_row_index();
        assert_eq!(table.row_of_kind[0x10], Some(0));
        assert_eq!(table.row_of_kind[0x20], Some(1));
        assert_eq!(table.row_of_kind[0x397], Some(3));
        assert_eq!(table.row_of_kind[0], Some(4));
        assert_eq!(table.row_of_kind[1], None);
        assert_eq!(table.row_of_kind[0x396], None);
    }

    #[test]
    fn a_field_is_the_cell_or_the_rows_default() {
        let table = table();
        let hit = HitMatch::cell(1, 3);
        assert_eq!(table.cell(hit), HitCell(0x1004));
        assert_eq!(table.player_response(hit), 1);
        assert_eq!(table.damage(hit), 1);
        assert_eq!(table.reward(hit), 0);
        // A column without a cell still has the default.
        assert_eq!(table.damage(HitMatch::cell(1, 4)), 1);
        assert_eq!(table.damage(HitMatch::cell(0, 4)), 0);
    }

    #[test]
    #[should_panic(expected = "hit table: field of a match without a cell")]
    fn the_field_of_no_row_panics() {
        table().player_response(HitMatch::NO_ROW);
    }

    #[test]
    #[should_panic(expected = "hit table: field of a match without a cell")]
    fn the_field_of_no_rule_panics() {
        table().damage(HitMatch::NO_RULE);
    }

    #[test]
    #[should_panic(expected = "hit table: field of a match without a cell")]
    fn the_field_of_a_column_past_the_row_panics() {
        table().damage(HitMatch::cell(0, 32));
    }
}
