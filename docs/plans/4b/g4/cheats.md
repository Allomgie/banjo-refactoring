# Plan: `bt_game::subsystems::cheats` (from `core2/1EAD6C0.c`; decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The cheats are rows of a ROM table: four halfwords per cheat (the
progress flags that unlock it, disable it and hold it active, and the
text of its name). The unit answers the menus' and the code chamber's
queries from those flags, sets them, and applies the egg and feather
capacities that three cheats change, each capacity gated by the ability
that uses the item.

The shape: no state struct (4b's "none found" confirmed: every global
the TU touches is initialised data); the table as `CheatTables` (ROM);
free functions over `ProgressWorld` and `CollectiblesWorld`.

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800D3DD0` (2: 4d L3), `D3E14` (5), `D3E40` (many: 4a, 4c, 4d, ui, physics), `D3E6C`, `D3EC8` (1 each: code chamber), `D3FC0` (2: menus) | r the row | `progress_flag` of the row's column; `D3E6C`: `D3E14`, then the unlock flag if any; `D3EC8`: `D3E14` | none | the flag number as a halfword | none | cheats 0 to the table's end and one past it (panic); rows with unlock flag 0 | the table as `rom` | – |
| C2 | `D3EF4` (3: wave 5's cheat givers), `D3F2C` (1: the code chamber), `D3F58` (1: the cheat menu) | w the flags | `D3EF4`: `set_progress_flag(unlock)` if non-zero; `D3F2C`: `set_progress_flag(disabled)`; `D3F58`: `store_progress_flag(active of row index, on)`, then for `HONEYKING` with `on`: `main_player()`, `set_player_health(…, 999)` | none | `on` raw (O1) | none | `index` 9 and others; `on` 0, 1, 2 | – | – |
| C3 | `D3FD4` (1: `session::game_init`) | – | `cheat_active` of `NESTKING`; else of `EGGS`, `FEATHERS`; the gated setters per item in the original's order (C4); then the infinite switches (gold feathers always 0) | none | `enable` raw | none | each combination of the three cheats; `enable` 0, 1 | – | – |
| C4 | `D41D8` (4), `D4298`, `D42E8`, `D433C`, `D4398` (1 each: C3) | r `gating` | `D41D8`; if an ability: `ability_learned`; then `set_infinite(item, v)`, `set_capacity(item, -2, v)`, `set_capacity(item, base_capacity(item), v)`, `set_capacity(item, base_capacity(item) * 2, v)` | none | 0x3C: no ability (O4); the capacity -2 | `<< 1` in 32 bits | items of the table and one other; ability learned and not | – | – |

Exceptions to O6, O7: none. Translation notes [D]: `func_800D3E14`,
`D3E40` have no `return` (the flag's value is the result, from `$v0`);
`D3E6C` calls `D3E14` without an argument and `D3EC8` is declared without
a parameter (the cheat passes through in `$a0`); `D4298`, `D42E8` call
`D41D8` without an argument (the item passes through); `D3F58` passes
`on` to `func_800DA3B8` as its second argument without naming it. The
porter confirms each from the assembly (PORTING_GUIDE §6.5).

**`func_800D3F58`'s addressing:** the row's active flag is reached as
the previous row's +4 through a second symbol of the table, and the
health branch compares the row's address with a third symbol: both are
the row `index` (cheat 9 for the branch). The port indexes the table
(O14) and tests `Cheat::HONEYKING`.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8011B5B8` (with its aliases `D_8011B5BA`, `D_8011B5BC`, `D_8011B5BE`, `D_8011B5C0`, `D_8011B608`) | initialised data | `CheatTables::rows: Vec<CheatRow>` (T40, T41; ROM, O8: the aliases are columns and rows of one table) |
| `D_8011B620[7]` | initialised data | `CheatTables::gating` |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/cheats.rs`):

```rust
//! Unit 6: `bt_game::subsystems::cheats` (plan `cheats.md`; from
//! `core2/1EAD6C0.c`). Declarations only.
#![allow(dead_code, unused_variables)]

use crate::progress::{GameFlag, ProgressWorld};
use crate::standins::*;

/// T29 [fixed 4b; O2 newtype: the cheats' numbers pass through from the
/// cheat menus (4d L3) and the code chamber unchecked]. The row of the cheat table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cheat(pub i32);
impl Cheat {
    /// [P, Q-4b4-3: the names follow `gameflags.h`'s order of the "active" flags
    /// and what this unit does with the rows] Doubled feathers (F165).
    pub const FEATHERS: Self = Self(1);
    /// Doubled eggs (F165).
    pub const EGGS: Self = Self(2);
    /// [P, P4-07: Q-4b2-23] Cheat 8: the steps of `physics_steps` go 1.5 times
    /// as fast (4b-2's `STEP_SPEED_CHEAT`; the name follows `gameflags.h`'s order).
    pub const SUPERBADDY: Self = Self(8);
    /// The cheat whose activation fills the main player's health (F168).
    pub const HONEYKING: Self = Self(9);
    /// Infinite eggs and feathers (F165).
    pub const NESTKING: Self = Self(10);
}

/// T40 [fixed R-1.10]. One row of the cheat table `D_8011B5B8` (ROM content,
/// loaded by `bt_game`'s loader): four halfwords.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheatRow {
    /// The progress flag that unlocks the cheat; 0: always unlocked [O4 not:
    /// the original tests 0 in two places with different results, F160, F161].
    pub unlock: u16,
    /// The progress flag that disables the cheat.
    pub disabled: u16,
    /// The progress flag that holds whether it is on.
    pub active: u16,
    /// The text of its name in the menus (`func_800D3FC0`).
    pub text: u16,
}

/// T41 [fixed R-1.10]. The unit's ROM tables: the cheat rows and the seven
/// pairs (item, ability that gates it) of `D_8011B620`.
#[derive(Clone, Debug, PartialEq)]
pub struct CheatTables {
    pub rows: Vec<CheatRow>,
    pub gating: [(i16, i16); 7],
}

/// The ROM tables (state, not a call).
pub trait CheatTablesQuery {
    fn cheat_tables(&self) -> &CheatTables;
}

/// T42 [preferred; O4: `func_800D41D8`'s 0x3C is tested in four places, all
/// the same way]. The ability an item needs; `None` for an item without one.
pub type GatingAbility = Option<AbilityId>;

/// The items of F165: the five eggs and the two feathers [P, Q-4b4-3].
pub const EGG_ITEMS: [ItemId; 5] = [ItemId(0x40), ItemId(0x41), ItemId(0x42), ItemId(0x43), ItemId(0x44)];
pub const RED_FEATHERS: ItemId = ItemId(0x46);
pub const GOLD_FEATHERS: ItemId = ItemId(0x47);

/// F160 [fixed 4b F36 for `cheat_active`; NEW by R-up for the rest]. The
/// cheats' queries and commands as the other modules call them.
pub trait CheatWorld {
    /// `func_800D3E40` [fixed 4b, D: no `return`].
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
    // The leaf `code_chamber`'s `code_chamber_hit(node, marker)` (4d L3) is
    // declared by 4b-1 (`triggers.md`, NEW in this trait); not repeated.
}

// =============================================================== F: the queries (1EAD6C0)

/// F161 [fixed]. `func_800D3DD0`: the unlock flag; `false` for a row without one.
#[doc(alias = "func_800D3DD0")]
pub fn cheat_unlocked<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool { todo!() }
/// F162 [fixed; D: no `return`, the flag's value is the result]. `func_800D3E14`,
/// `func_800D3E40`: the disabled flag; the active flag.
#[doc(alias = "func_800D3E14")]
pub fn cheat_disabled<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool { todo!() }
#[doc(alias = "func_800D3E40")]
pub fn cheat_active<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool { todo!() }
/// F163 [fixed; D: `func_800D3E14` called without argument, the cheat passes
/// through]. `func_800D3E6C`: not disabled and (no unlock flag, or it is set).
#[doc(alias = "func_800D3E6C")]
pub fn cheat_enterable<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool { todo!() }
/// F164 [fixed; D: declared without parameter; the caller's cheat passes
/// through to `func_800D3E14`]. `func_800D3EC8`: not disabled.
#[doc(alias = "func_800D3EC8")]
pub fn cheat_not_disabled<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) -> bool { todo!() }
/// F166 [fixed]. `func_800D3FC0`: the row's text.
#[doc(alias = "func_800D3FC0")]
pub fn cheat_text(tables: &CheatTables, cheat: Cheat) -> u16 { todo!() }

// =============================================================== F: the commands

/// F167 [fixed; no `return` read]. `func_800D3EF4`, `func_800D3F2C`:
/// sets the unlock flag (rows with one); sets the disabled flag
/// (callers: wave 5's cheat givers, the code chamber).
#[doc(alias = "func_800D3EF4")]
pub fn unlock_cheat<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) { todo!() }
#[doc(alias = "func_800D3F2C")]
pub fn disable_cheat<W: ProgressWorld + CheatTablesQuery>(world: &mut W, cheat: Cheat) { todo!() }
/// F168 [fixed; D: `func_800DA3B8`'s second argument is `on`, passed through].
/// `func_800D3F58`: stores `on` into the cheat's active flag (the row
/// `index`, addressed as the previous row's +4); for `HONEYKING` with `on`,
/// the main player's health to 999 (caller: the cheat menu, 4d L3).
#[doc(alias = "func_800D3F58")]
pub fn set_cheat_active<W: ProgressWorld + PlayerWorld + CheatTablesQuery + PlayerHealth>(world: &mut W, cheat: Cheat, on: i32) { todo!() }
/// `func_800F4924` (NEW in 4c's `PlayerWorld`): sets a player's health.
pub trait PlayerHealth {
    fn set_player_health(&mut self, player: PlayerSlot, health: i32);
}

// =============================================================== F: the capacities

/// F165 [fixed C50: the calls in the original's order]. `func_800D3FD4`:
/// infinite eggs and feathers for `NESTKING`; else doubled eggs (`EGGS`),
/// doubled feathers (`FEATHERS`); else the base capacities; then the
/// infinite switches (gold feathers always off).
#[doc(alias = "func_800D3FD4")]
pub fn apply_cheat_capacities<W: CheatWorld + ProgressWorld + CollectiblesWorld + CheatTablesQuery>(world: &mut W, enable: i32) { todo!() }
/// F169 [fixed; O4]. `func_800D41D8`: the ability that gates `item`; `None` (0x3C).
#[doc(alias = "func_800D41D8")]
pub fn gating_ability(tables: &CheatTables, item: ItemId) -> GatingAbility { todo!() }
/// F170 [fixed; D: `func_800D41D8` called without argument in the first two,
/// the item passes through]. `func_800D4298`, `func_800D42E8`, `func_800D433C`,
/// `func_800D4398`: `value` forced to 0 when the gating ability is not learned,
/// then infinite; capacity "−2"; base capacity; twice the base capacity.
#[doc(alias = "func_800D4298")]
pub fn set_gated_infinite<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(world: &mut W, item: ItemId, value: i32) { todo!() }
#[doc(alias = "func_800D42E8")]
pub fn set_gated_unlimited<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(world: &mut W, item: ItemId, value: i32) { todo!() }
#[doc(alias = "func_800D433C")]
pub fn set_gated_base_capacity<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(world: &mut W, item: ItemId, value: i32) { todo!() }
#[doc(alias = "func_800D4398")]
pub fn set_gated_double_capacity<W: ProgressWorld + CollectiblesWorld + CheatTablesQuery>(world: &mut W, item: ItemId, value: i32) { todo!() }

const _: Option<GameFlag> = None;
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F161 | `func_800D3DD0` | `cheat_unlocked` | ported | C1 | fixed |
| F162 | `D3E14`, `D3E40` | `cheat_disabled`, `cheat_active` | ported | C1 | fixed |
| F163, F164 | `D3E6C`, `D3EC8` | `cheat_enterable`, `cheat_not_disabled` | ported | C1 | fixed |
| F166 | `D3FC0` | `cheat_text` | ported | C1 | fixed |
| F167 | `D3EF4`, `D3F2C` | `unlock_cheat`, `disable_cheat` | ported | C2 | fixed |
| F168 | `D3F58` | `set_cheat_active` | ported | C2 | fixed |
| F165 | `D3FD4` | `apply_cheat_capacities` | ported | C3 | fixed |
| F169 | `D41D8` | `gating_ability` | ported | C4 | fixed |
| F170 | `D4298`, `D42E8`, `D433C`, `D4398` | `set_gated_infinite`, `set_gated_unlimited`, `set_gated_base_capacity`, `set_gated_double_capacity` | ported | C4 | fixed |

15 functions, all ported; none merged, split, deferred or dropped.
`CheatWorld` (F160) carries 4b's `cheat_active` and the NEW methods for
the callers outside the unit; `PlayerHealth` stands for 4c's
`func_800F4924` (NEW in `PlayerWorld`).

## 6. The cut

One file `subsystems/cheats.rs` (about 200 lines of C). H1 (preferred,
private): `gated_value(world, item, value) -> i32`, the test the four
setters of F170 repeat (ability, learned, else 0); it stores nothing (O7
holds).

## 7. Idioms

- **"Unlocked" and "enterable" treat a row without an unlock flag
  oppositely:** F161 answers `false`, F163 `true` (when not disabled).
- **F165** sets the base capacities only when none of the three cheats
  is on, and the infinite switches always, gold feathers to 0.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_8011B5B8` columns 0 to 3 | **unlock**, **disabled**, **active** flags; the **text** |
| `D_8011B620` | the **gating** abilities of items |
| cheat 8 | `Cheat::SUPERBADDY` (P; P4-07: Q-4b2-23; 4b-2's step speed) |
| `func_800D3DD0`, `D3E14`, `D3E40`, `D3E6C`, `D3EC8`, `D3FC0` | `cheat_unlocked`, `cheat_disabled`, `cheat_active` (4b), `cheat_enterable`, `cheat_not_disabled`, `cheat_text` |
| `func_800D3EF4`, `D3F2C`, `D3F58` | `unlock_cheat`, `disable_cheat`, `set_cheat_active` |
| `func_800D3FD4`, `D41D8`, `D4298` … `D4398` | `apply_cheat_capacities`, `gating_ability`, `set_gated_*` |
| cheats 1, 2, 9, 10 | `FEATHERS`, `EGGS`, `HONEYKING`, `NESTKING` (Q-4b4-3) |

## 9. For the specification and the adapter

- **State:** the table as `rom` (rows and the gating pairs); the flags
  through the `progress_flag` stubs.
- **Stubs:** `progress_flag` (a set of flags returned set),
  `set_progress_flag`, `store_progress_flag`, `ability_learned`,
  `set_infinite`, `set_capacity`, `base_capacity` (a value per item),
  `main_player`, `set_player_health`; all logged in order.
- **Specials:** C1 a row with unlock 0 and one with a flag; C2 index 9
  and 8, `on` 0/1/2; C3 the eight combinations of the three cheats with
  `enable` 0 and 1; C4 an item with and without a gating ability.
- **Unit tests only:** a cheat past the table (panic).

## 10. Considered and rejected

- **A `Cheats` state struct:** no game state in the TU (4b S-list).
- **An enum of all cheats:** O2: the numbers pass through from menus and
  the code chamber's table (T29 is fixed by 4b as a newtype).
- **`func_800D3F58` as written (previous row + 4):** O14, the row index.
- **0x3C as `AbilityId` with a constant:** O4, one "none" test per call.

## 11. Open questions

Q-4b4-3 (the cheats' and items' names). None of its own.

## 12. Checks

- [x] The C of all 15 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: none (equality tests on flags and items).
- [x] Pointers into tables: the rows by index (O14), the aliases named (O8).
- [x] Sentinels: 0x3C (O4); `on`, `enable` raw (O1).
- [x] No `&mut` output.
- [x] No duplicate type: `Cheat` is 4b's T29; grepped `Cheat` in the
      snapshot and the 4b-1 plans.
- [x] Initialised data as ROM content; no values.
- [x] The declarations compile.
- [ ] Not checked: which items 0x40 to 0x47 are in the eyes of
      `collectibles` (names, Q-4b4-3).
