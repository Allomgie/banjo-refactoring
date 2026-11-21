//! Map trigger volumes and their handlers.
//!
//! **Wave 4b's step K0-D declares this module's shared items.** What is declared
//! here: the state [`Triggers`] (S5) with the state trait [`TriggerState`] (F1),
//! the trigger kinds [`TriggerKind`] and the table row [`TriggerMarkerRow`], and
//! the service trait [`TriggerWorld`] (F24 and the methods `g1/triggers.md`
//! adds). The functions of the TUs `core2/1EA78C0.c` and `core2/1EAEB40.c` and the
//! two handler enums (`EnterTriggerHandler`, `TouchTriggerHandler`, R-hook)
//! come with the unit `g1/triggers.md`, which is this one file.
//!
//! Original globals: `D_8012B020` is [`Triggers::kinds_present`], `D_8011AA10`
//! is [`Triggers::marker_kinds`] (ROM content, loaded by `bt_game`). The player
//! control zone's tables ([`Triggers::zone_tables`]) are 4d's: provisional until
//! it ports them.

use crate::actors::framework::markers::MarkerId;
use bt_core::collections::BitFieldBuffer;

/// T1 \[fixed\]. A kind of trigger: the byte of a trigger node, the second
/// column of the marker table, a bit of the map's set. \[O2\]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TriggerKind(pub u8);

/// T2 \[fixed\]. A row of `D_8011AA10` (ROM content): markers of a kind set off triggers of a kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerMarkerRow {
    pub marker_kind: u16,
    pub trigger_kind: u16,
}

/// R-4.11: the map's set has one word of bits; the table has seven rows.
pub const TRIGGER_KIND_COUNT: i32 = 7;

/// The tables of the player control zone: two points and three sound scripts
/// (4d L8 `player_control_zone`; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (R-leaf, P4-04: Q-4dL8-15): the owner is 4d's leaf.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoneTables {}

/// S5 \[fixed, 4b\]. The state of `world::triggers`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Triggers {
    /// `D_8012B020`: the trigger kinds the map has (the bit count and one word of bits).
    pub kinds_present: BitFieldBuffer,
    /// `D_8011AA10` (ROM content, seven rows; loaded at start-up by `bt_game`).
    pub marker_kinds: Vec<TriggerMarkerRow>,
    /// NEW \[P4-04: Q-4dL8-15; R-1.10, filled by the loader\]: L8's player
    /// control zone's tables (the two points, the three sound scripts).
    pub zone_tables: ZoneTables,
}

/// F1 \[fixed, 4b\]. The state trait.
pub trait TriggerState {
    fn triggers(&self) -> &Triggers;
    fn triggers_mut(&mut self) -> &mut Triggers;
}

/// Up-calls into `world::triggers` (4b's F24 with the methods the plans add
/// by R-up and R-leaf): the touch of a marker, the set-up of the map's
/// trigger kinds and the camera's spline queries.
pub trait TriggerWorld {
    /// Lets a marker that has moved set off the triggers it touches. The
    /// original's `func_800CDFD0`.
    fn touch_triggers(&mut self, marker: MarkerId);
    /// `func_800CE2DC`, `func_800CE308` (the leaf `cube_grid` calls them).
    fn init_trigger_kinds(&mut self);
    fn collect_trigger_kinds(&mut self);
    /// `func_800D5424`, `func_800D542C` (the camera's spline mode calls them).
    fn camera_path_of_selector(&mut self, selector: i32) -> i32;
    fn camera_path_node_id(&mut self, path: i32) -> i32;
}
