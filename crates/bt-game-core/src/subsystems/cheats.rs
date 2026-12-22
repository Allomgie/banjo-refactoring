//! The cheat table and the cheats' effects (`core2/1EAD6C0.c`, plan
//! `g4/cheats.md`).
//!
//! **Ported:** all 15 functions of the TU, as free functions over the
//! progress and collectibles services: the queries (`func_800D3DD0`,
//! `D3E14`, `D3E40`, `D3E6C`, `D3EC8`, `D3FC0`), the commands (`D3EF4`,
//! `D3F2C`, `D3F58`) and the egg and feather capacities (`D3FD4`, `D41D8`,
//! `D4298`, `D42E8`, `D433C`, `D4398`). Wave 4b's step K0-D declared the
//! cheat id [`Cheat`] (T29) and the service trait [`CheatWorld`] (F36 and the
//! methods the plan adds).
//!
//! **State:** none. The original's globals are initialised data (ROM
//! content): `D_8011B5B8` with its aliases (the four columns of the rows)
//! becomes [`CheatTables::rows`], `D_8011B620` becomes
//! [`CheatTables::gating`]; both come from `bt_game`'s loader behind
//! [`CheatTablesQuery`].
//!
//! **Decisions:** the original's missing `return`s (`D3E14`, `D3E40`) hand out
//! the progress flag's value, so they return it. `D3F58` reaches the row as the
//! previous row's third halfword and compares the row's address with a
//! symbol 9 rows on; the port indexes the table and tests
//! [`Cheat::HONEYKING`]. A cheat outside the table panics with
//! `cheats: cheat {n} is past the cheat table` (the original reads whatever
//! follows the table; glitch candidate). Items are `i32`, as in
//! [`CollectiblesWorld`]; the gating table's 0x3C ("no ability") is `None`. The
//! doubling of a base capacity wraps in 32 bits. `D3F58`'s health call is
//! `PlayerWorld::change_health` (4c's name for `func_800F4924`).

pub mod code_chamber;
pub mod menu;

use crate::actors::framework::world::{CollectiblesWorld, PlayerWorld};
use crate::actors::player::AbilityId;
use crate::actors::player::party::PartyWorld;
use crate::collectibles::inventory::ItemId;
use crate::subsystems::progress::{GameFlag, ProgressWorld};

/// A cheat: the row of the cheat table (T29 of the 4b interface plan; O2:
/// the callers pass a number).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cheat(pub i32);

impl Cheat {
    /// [P, Q-4b4-3: the names follow `gameflags.h`'s order of the "active" flags
    /// and what this unit does with the rows] Doubled feathers (F165).
    pub const FEATHERS: Self = Self(1);
    /// Doubled eggs (F165).
    pub const EGGS: Self = Self(2);
    /// \[P, P4-07: Q-4b2-23\] Cheat 8: the steps of `physics_steps` go 1.5 times
    /// as fast (4b-2's `STEP_SPEED_CHEAT`; the name follows `gameflags.h`'s order).
    pub const SUPERBADDY: Self = Self(8);
    /// The cheat whose activation fills the main player's health (F168).
    pub const HONEYKING: Self = Self(9);
    /// Infinite eggs and feathers (F165).
    pub const NESTKING: Self = Self(10);
    /// Opens every world's entrance (cheat 11).
    pub const OPEN_ALL_WORLDS: Self = Self(0xB);
}

/// Up-calls into `subsystems::cheats` (4b's F36 with the methods
/// `g4/cheats.md` adds for 4d L3 and `session`).
pub trait CheatWorld {
    /// Whether a cheat is on (`func_800D3E40`).
    fn cheat_active(&mut self, cheat: Cheat) -> bool;
    // -- NEW: callers in 4d L3 (the menus, the code chamber), 4b `session::game_init`
    /// `func_800D3DD0`, `func_800D3E14`, `func_800D3E6C`, `func_800D3EC8`, `func_800D3FC0`.
    fn cheat_unlocked(&mut self, cheat: Cheat) -> bool;
    fn cheat_disabled(&mut self, cheat: Cheat) -> bool;
    fn cheat_enterable(&mut self, cheat: Cheat) -> bool;
    fn cheat_not_disabled(&mut self, cheat: Cheat) -> bool;
    fn cheat_text(&mut self, cheat: Cheat) -> u16;
    /// `func_800D3FD4`: the capacities of eggs and feathers from the cheats.
    fn apply_cheat_capacities(&mut self, enable: i32);
    /// `func_800D3EF4`, `func_800D3F2C`, `func_800D3F58`.
    fn unlock_cheat(&mut self, cheat: Cheat);
    fn disable_cheat(&mut self, cheat: Cheat);
    fn set_cheat_active(&mut self, cheat: Cheat, on: i32);
    /// An egg hit the code chamber's letter wall: the marker that hit
    /// (`_chcoderoombits_entrypoint_1`, an enter handler of the trigger
    /// tables; 4d's leaf `code_chamber`, whose `code_chamber_hit(world, hit)`
    /// takes the marker; the original's first argument, the node, is unused
    /// and dropped). `g1/triggers.md`, step `rest_triggers`, D-4b-5.
    fn code_chamber_hit(&mut self, hit: crate::actors::framework::markers::MarkerId);
}

// ---------------------------------------------------------------------------
// The ported functions (core2/1EAD6C0.c, `g4/cheats.md`)
// ---------------------------------------------------------------------------

/// One row of the cheat table (ROM content, loaded by `bt_game`'s loader):
/// four halfwords (T40).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheatRow {
    /// The progress flag that unlocks the cheat; 0: the row has none.
    pub unlock: u16,
    /// The progress flag that disables the cheat.
    pub disabled: u16,
    /// The progress flag that holds whether the cheat is on.
    pub active: u16,
    /// The text of the cheat's name in the menus.
    pub text: u16,
}

/// The unit's ROM tables (T41): the cheat rows and the seven pairs (item,
/// ability that gates it) of the capacity cheats.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheatTables {
    /// The rows of the cheat table, indexed by [`Cheat`].
    pub rows: Vec<CheatRow>,
    /// The items and the abilities that gate them.
    pub gating: [(i16, i16); 7],
}

/// The ROM tables (state, not a call).
pub trait CheatTablesQuery {
    /// The cheat rows and the gating pairs.
    fn cheat_tables(&self) -> &CheatTables;
}

/// The ability the capacity cheats of an item need; `None` for an item without one.
pub type GatingAbility = Option<AbilityId>;

/// The items whose capacity the cheats change: the five eggs, then the red and gold feathers.
const CHEAT_ITEMS: [ItemId; 7] = [
    ItemId::BLUE_EGGS,
    ItemId::FIRE_EGGS,
    ItemId::ICE_EGGS,
    ItemId::GRENADE_EGGS,
    ItemId::CLOCKWORK_EGGS,
    ItemId::RED_FEATHERS,
    ItemId::GOLD_FEATHERS,
];

/// The gating table's "no ability" value.
const NO_ABILITY: i16 = 0x3C;
/// The health the cheat `HONEYKING` gives the main player.
const HONEYKING_HEALTH: i32 = 999;

/// The row of a cheat.
///
/// # Panics
/// `cheats: cheat {n} is past the cheat table` for a cheat outside the table
/// (the original reads the words after it; glitch candidate).
fn row_of(tables: &CheatTables, cheat: Cheat) -> CheatRow {
    usize::try_from(cheat.0)
        .ok()
        .and_then(|index| tables.rows.get(index).copied())
        .unwrap_or_else(|| panic!("cheats: cheat {} is past the cheat table", cheat.0))
}

/// [`row_of`] through the world's tables.
fn row<W: CheatTablesQuery>(world: &W, cheat: Cheat) -> CheatRow {
    row_of(world.cheat_tables(), cheat)
}

/// Whether the cheat's unlock flag is set; `false` for a row without one.
#[doc(alias = "func_800D3DD0")]
pub fn cheat_unlocked<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool {
    match row(world, cheat).unlock {
        0 => false,
        flag => world.progress_flag(GameFlag(flag)),
    }
}

/// Whether the cheat's disabled flag is set (the original has no `return`;
/// the flag's value is the result).
#[doc(alias = "func_800D3E14")]
pub fn cheat_disabled<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool {
    let flag = row(world, cheat).disabled;
    world.progress_flag(GameFlag(flag))
}

/// Whether the cheat is on (the original has no `return` either).
#[doc(alias = "func_800D3E40")]
pub fn cheat_active<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool {
    let flag = row(world, cheat).active;
    world.progress_flag(GameFlag(flag))
}

/// Not disabled and either without an unlock flag or with it set.
#[doc(alias = "func_800D3E6C")]
pub fn cheat_enterable<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool {
    if cheat_disabled(world, cheat) {
        return false;
    }
    match row(world, cheat).unlock {
        0 => true,
        flag => world.progress_flag(GameFlag(flag)),
    }
}

/// Whether the cheat is not disabled.
#[doc(alias = "func_800D3EC8")]
pub fn cheat_not_disabled<W: ProgressWorld + CheatTablesQuery>(
    world: &mut W,
    cheat: Cheat,
) -> bool {
    !cheat_disabled(world, cheat)
}

/// Sets the unlock flag of the cheat, for a row that has one.
#[doc(alias = "func_800D3EF4")]
pub fn unlock_cheat<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) {
    let flag = row(world, cheat).unlock;
    if flag != 0 {
        world.set_progress_flag(GameFlag(flag));
    }
}

/// Sets the disabled flag of the cheat.
#[doc(alias = "func_800D3F2C")]
pub fn disable_cheat<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) {
    let flag = row(world, cheat).disabled;
    world.set_progress_flag(GameFlag(flag));
}

/// Stores `on` raw into the cheat's active flag; switching `HONEYKING` on
/// also raises the main player's health by 999 (the original addresses the
/// row as the previous row's second flag; the port indexes the table).
#[doc(alias = "func_800D3F58")]
pub fn set_cheat_active<W: ProgressWorld + PlayerWorld + PartyWorld + CheatTablesQuery>(
    world: &mut W,
    cheat: Cheat,
    on: i32,
) {
    let flag = row(world, cheat).active;
    world.store_progress_flag(GameFlag(flag), on);
    if cheat == Cheat::HONEYKING && on != 0 {
        let player = world.main_player();
        world.change_health(player, HONEYKING_HEALTH);
    }
}

/// The text of the cheat's name.
#[doc(alias = "func_800D3FC0")]
pub fn cheat_text(tables: &CheatTables, cheat: Cheat) -> u16 {
    row_of(tables, cheat).text
}

/// The ability that gates the capacity cheats of an item; `None` for an
/// item the table does not list.
#[doc(alias = "func_800D41D8")]
pub fn gating_ability(tables: &CheatTables, item: i32) -> GatingAbility {
    tables
        .gating
        .iter()
        .find(|&&(key, _)| i32::from(key) == item)
        .map(|&(_, ability)| ability)
        .filter(|&ability| ability != NO_ABILITY)
        .map(|ability| AbilityId(i32::from(ability)))
}

/// `value`, or 0 when the item's gating ability is not learned.
fn gated_value<W: ProgressWorld + CheatTablesQuery>(world: &mut W, item: i32, value: i32) -> i32 {
    match gating_ability(world.cheat_tables(), item) {
        Some(ability) if !world.ability_learned(ability) => 0,
        _ => value,
    }
}

/// Switches the item's infinite flag (gated by its ability).
#[doc(alias = "func_800D4298")]
pub fn set_gated_infinite<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(
    world: &mut W,
    item: i32,
    value: i32,
) {
    let value = gated_value(world, item, value);
    world.refresh_item(item, value);
}

/// Sets the item's capacity to the "unlimited" capacity -2 (gated).
#[doc(alias = "func_800D42E8")]
pub fn set_gated_unlimited<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(
    world: &mut W,
    item: i32,
    value: i32,
) {
    let value = gated_value(world, item, value);
    world.set_capacity(item, -2, value);
}

/// Sets the item's capacity to its base capacity (gated).
#[doc(alias = "func_800D433C")]
pub fn set_gated_base_capacity<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(
    world: &mut W,
    item: i32,
    value: i32,
) {
    let value = gated_value(world, item, value);
    let capacity = world.base_capacity(item);
    world.set_capacity(item, capacity, value);
}

/// Sets the item's capacity to twice its base capacity (gated; the
/// doubling wraps in 32 bits).
#[doc(alias = "func_800D4398")]
pub fn set_gated_double_capacity<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(
    world: &mut W,
    item: i32,
    value: i32,
) {
    let value = gated_value(world, item, value);
    let capacity = world.base_capacity(item);
    world.set_capacity(item, capacity.wrapping_shl(1), value);
}

/// Applies the capacities the cheats and `enable` give: infinite eggs and
/// feathers for `NESTKING`; else doubled eggs (`EGGS`) and doubled feathers
/// (`FEATHERS`); with none of the three, the base capacities; then the
/// infinite switches (the gold feathers' always off).
#[doc(alias = "func_800D3FD4")]
pub fn apply_cheat_capacities<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(
    world: &mut W,
    enable: i32,
) {
    let mut has_effect = false;
    let mut eggs_on = 0;
    let mut feathers_on = 0;
    if cheat_active(world, Cheat::NESTKING) {
        for ItemId(item) in CHEAT_ITEMS {
            set_gated_unlimited(world, item, enable);
        }
        has_effect = true;
        eggs_on = 1;
        feathers_on = 1;
    } else {
        if cheat_active(world, Cheat::EGGS) {
            for ItemId(item) in ItemId::EGGS {
                set_gated_double_capacity(world, item, enable);
            }
            has_effect = true;
            eggs_on = 1;
        }
        if cheat_active(world, Cheat::FEATHERS) {
            set_gated_double_capacity(world, ItemId::RED_FEATHERS.0, enable);
            has_effect = true;
            set_gated_double_capacity(world, ItemId::GOLD_FEATHERS.0, enable);
            feathers_on = 1;
        }
    }
    if !has_effect {
        eggs_on = 1;
        feathers_on = 1;
        for ItemId(item) in CHEAT_ITEMS {
            set_gated_base_capacity(world, item, enable);
        }
    }
    if enable == 0 {
        eggs_on = 0;
        feathers_on = 0;
    }
    for ItemId(item) in ItemId::EGGS {
        set_gated_infinite(world, item, eggs_on);
    }
    set_gated_infinite(world, ItemId::RED_FEATHERS.0, feathers_on);
    set_gated_infinite(world, ItemId::GOLD_FEATHERS.0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct W {
        tables: Option<CheatTables>,
        flags: Vec<u16>,
        learned: bool,
        log: Vec<String>,
    }
    impl CheatTablesQuery for W {
        fn cheat_tables(&self) -> &CheatTables {
            self.tables.as_ref().unwrap()
        }
    }
    impl ProgressWorld for W {
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.log.push(format!("flag {}", flag.0));
            self.flags.contains(&flag.0)
        }
        fn set_progress_flag(&mut self, flag: GameFlag) {
            self.log.push(format!("set {}", flag.0));
        }
        fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
            self.log.push(format!("store {} {value}", flag.0));
        }
        fn ability_learned(&mut self, ability: AbilityId) -> bool {
            self.log.push(format!("learned {}", ability.0));
            self.learned
        }
        fn clear_progress_flag(&mut self, _: GameFlag) {
            unreachable!()
        }
        fn replace_progress_flag(&mut self, _: GameFlag, _: bool) -> bool {
            unreachable!()
        }
        fn update_play_time(&mut self) {
            unreachable!()
        }
        fn progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!()
        }
        fn set_progress_counter(&mut self, _: GameFlag, _: i32, _: i32) {
            unreachable!()
        }
        fn increment_progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!()
        }
        fn count_progress_flags(&mut self, _: GameFlag, _: i32) -> i32 {
            unreachable!()
        }
        fn ability_used(&mut self, _: AbilityId) -> bool {
            unreachable!()
        }
        fn use_ability(&mut self, _: AbilityId) {
            unreachable!()
        }
        fn learn_ability_announced(&mut self, _: AbilityId, _: i32) {
            unreachable!()
        }
        fn set_ability_learned(&mut self, _: AbilityId, _: i32) {
            unreachable!()
        }
        fn set_ability_used(&mut self, _: AbilityId, _: i32) {
            unreachable!()
        }
        fn save_settings_if_changed(&mut self) -> i32 {
            unreachable!()
        }
        fn widescreen_enabled(&mut self) -> bool {
            unreachable!()
        }
        fn abilities_hook(&mut self) {
            unreachable!()
        }
        fn progress_word(&mut self) -> i32 {
            unreachable!()
        }
        fn set_progress_word(&mut self, _: i32) {
            unreachable!()
        }
        fn saved_flag(&mut self, _: &[u8], _: GameFlag) -> Option<bool> {
            unreachable!()
        }
        fn saved_total_time(&mut self, _: &[u8]) -> Option<i32> {
            unreachable!()
        }
        fn saved_level_time(&mut self, _: &[u8], _: crate::world::manager::LevelId) -> Option<i32> {
            unreachable!()
        }
    }
    fn tables() -> CheatTables {
        let rows = (0..13u16)
            .map(|i| CheatRow {
                unlock: if i < 3 { 0 } else { 100 + i },
                disabled: 200 + i,
                active: 300 + i,
                text: 400 + i,
            })
            .collect();
        CheatTables {
            rows,
            gating: [
                (0x40, 6),
                (0x41, 0x3C),
                (1, 2),
                (3, 4),
                (5, 6),
                (7, 8),
                (9, 10),
            ],
        }
    }
    fn world(flags: &[u16]) -> W {
        W {
            tables: Some(tables()),
            flags: flags.to_vec(),
            ..W::default()
        }
    }

    #[test]
    fn unlocked_and_enterable_treat_a_row_without_a_flag_oppositely() {
        let mut w = world(&[]);
        assert!(!cheat_unlocked(&mut w, Cheat(1)));
        assert!(cheat_enterable(&mut w, Cheat(1)));
        assert!(!cheat_enterable(&mut world(&[201]), Cheat(1)));
        assert!(!cheat_enterable(&mut world(&[]), Cheat(5)));
        assert!(cheat_enterable(&mut world(&[105]), Cheat(5)));
        assert!(cheat_not_disabled(&mut world(&[]), Cheat(5)));
    }

    #[test]
    fn gating_table_has_no_ability_for_unknown_items_and_0x3c() {
        let t = tables();
        assert_eq!(gating_ability(&t, 0x40), Some(AbilityId(6)));
        assert_eq!(gating_ability(&t, 0x41), None);
        assert_eq!(gating_ability(&t, 0x99), None);
        assert_eq!(cheat_text(&t, Cheat(4)), 404);
    }

    #[test]
    fn a_gated_value_is_zero_without_the_ability() {
        let mut w = world(&[]);
        w.learned = false;
        let mut w2 = world(&[]);
        w2.learned = true;
        // Item 0x40 is gated; the test world does not implement
        // CollectiblesWorld, so look at the gate alone.
        assert_eq!(gated_value(&mut w, 0x40, 1), 0);
        assert_eq!(gated_value(&mut w2, 0x40, 1), 1);
        assert_eq!(gated_value(&mut w, 0x99, 7), 7);
    }

    #[test]
    #[should_panic(expected = "cheats: cheat 13 is past the cheat table")]
    fn a_cheat_past_the_table_panics() {
        cheat_text(&tables(), Cheat(13));
    }

    #[test]
    fn the_named_cheats_have_the_tables_rows() {
        assert_eq!(Cheat::FEATHERS, Cheat(1));
        assert_eq!(Cheat::EGGS, Cheat(2));
        assert_eq!(Cheat::SUPERBADDY, Cheat(8));
        assert_eq!(Cheat::HONEYKING, Cheat(9));
        assert_eq!(Cheat::NESTKING, Cheat(10));
    }
}
