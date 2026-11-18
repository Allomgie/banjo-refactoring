# Plan: `bt_game_core::world::manager::level` (from `gc/level.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-16 to Q-4dL7-18.

## 1. Summary

The level of the current map: setting it from the map table when a map
is entered, the work of entering a level (the per-map store cleared, the
health display, the timers, the air, a progress block, the player's
handover, the return point, the zone music) and of leaving one, a rule
table that sets a level's "entered" flag (for some levels only when it
is entered from a given map and exit) and answers whether a level is
open, and a table of feature bits per level. Shape: R-leaf of
`world::manager`; the leaf's state is `Levels` (the last entered level,
the two ROM tables), a field of `WorldManager`; the current level is the
root's `WorldManager::level`. Free functions generic over the world,
reached through the `ManagerWorld` methods 4b-1 and the interface plan
name (`enter_level`, `leave_level`, `level_feature`, F10's
`level_is_open`) and one new one (`set_level_from_map`).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8080016C_gclevel` (C5) | – | (old ≠ new and (`starting_transformation() == 1` or `in_story_mode`)): new `HUB`: nothing; new `RETURNS_ONLY_FROM_AWAY` from `HUB`: nothing; new `RETURNS_TO_JINJO_VILLAGE`: map and exit replaced (Jinjo Village, 3); then `push_return_point(map, exit)`; **then in every case but the two "nothing"s**: if `return_point_count() == 0`: `push_return_point(map, exit)`, with `CS_ABOUT_TO_BOB` replaced by (Cauldron Keep, 1) | none | – | **map and exit passed as halfwords** | from C5 | – | – |
| C2 | `func_80800270_gclevel` (C5) | r the level's rule | C3; `set_progress_flag(rule.flag)` or `progress_flag(rule.flag)` | none | `true` without a rule, after a set; else the flag | none | – | – | – |
| C3 | `func_80800314_gclevel` (C2, C8) | r the ten rules, in order | – | none | the first rule of the level | none | any level | `D_808003D0` (rom) | – |
| C4 | `gclevel_entrypoint_2` (C5; `prepare_map` [D]) | w `WorldManager::level` | `map_level(map)` | none (`map_level`'s panic, G-L7-3) | the level | none | a known map | `D_8012762C` | – |
| C5 | `_0` (4b-1 `load_map` via `enter_level`; `session`) | r `level` (old, first); w `level` (C4), `last_entered` (when C2 says so) | C4; `keep_level` → `clear_keep_level` and stop; C2; `MapStateStore::clear`; `note_level_entered`; the timers' reset (R-up); `init_air`; `reset_third_block`; `reset_handover_for_game`; C1; `reset_zone_music` | as C4 | – | **`last_entered` keeps the low byte** | `map` from 4b-1's `load_map`; `exit` its entrance | `D_8012762D` | – |
| C6 | `_1` (4b-1 via `leave_level`; `session`) | – | unless `keep_level`: `level_entered` (player), `forget_air`, the timers' free (R-up), `MapStateStore::free_all`, `end_zone_music` | none | – | none | – | – | – |
| C7 | `_3` (6 callers; F10 `level_is_open`) | – | C3; `progress_flag(rule.flag)` | none | `true` without a rule | none | levels 0 to 0x1F (literals and the level's own) | – | – |
| C8 | `_4` (4 callers; `level_feature`) | r `level`, the features | – | none | `features[level - HUB] & mask`, 0 outside `HUB..=0x1B` | none | masks: literals | `D_808003C0` (rom) | – |

**Exceptions.** None (O6, O7, O9).

**[D] forms.** C4 is called by `gcsectionDll_entrypoint_0` without its
argument; the register still holds the map (`map_table.md` C6 passes it,
PORTING_GUIDE §6.5). C1, C2 and C3 are `NONMATCHING` in the matching
build; their asm was read for this plan and agrees with the partial C
(rule rows of 8 bytes: level `s16`, flag `u16`, map `s16`, two exits
`s8`; C1 falls through from the first push into the count test). No
undefined locals.

**G rows.** None of its own (C4 inherits G-L7-3).

## 3. State (ids T)

- `WorldManager::level` (`D_8012762C`, the root's): written by C4.
- `WorldManager::levels: Levels` (R-leaf, demand on 4b-1, Q-4dL7-7):
  `last_entered` (`D_8012762D`, read by the pause menu, L4), the ten
  rules (`D_808003D0`) and the fifteen feature bytes (`D_808003C0`), both
  ROM content of the overlay.

## 4. Types (ids T)

```rust
/// T7 [fixed]. The leaf's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Levels {
    /// `D_8012762D` [O4 form: an `s8` the pause menu shows].
    pub last_entered: i8,
    /// `D_808003D0` (ten rows).
    pub rules: Vec<LevelRule>,
    /// `D_808003C0`: the feature bits of the levels `HUB` to 0x1B.
    pub features: Vec<u8>,
}

/// T8 [fixed]. A rule (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelRule {
    pub level: i16,          // +0
    pub flag: GameFlag,      // +2
    /// +4: the map the entry must come from; `None` (-1) for any.
    pub from_map: Option<MapId>,
    pub exits: [i8; 2],      // +6, +7
}

pub const RULE_COUNT: usize = 10;
/// Names (P), Q-4dL7-16.
pub const HUB: LevelId = LevelId(0xD);
pub const RETURNS_ONLY_FROM_AWAY: LevelId = LevelId(0x19);
pub const RETURNS_TO_JINJO_VILLAGE: LevelId = LevelId(0x1A);
```

The maps (`JV_JINJO_VILLAGE`, `CK_CAULDRON_KEEP`, `CS_ABOUT_TO_BOB`)
are `MapId`'s values (the header's names, Q-4dL7-8). Catalogue:
`Levels`, `LevelRule`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_8080016C_gclevel` | `fn update_return_point<W: LevelWorld>(world, old: LevelId, new: LevelId, map: MapId, exit: i32)` | ported (asm) | C1 | fixed |
| F2 | `func_80800270_gclevel` | `fn note_level_entry<W: LevelWorld>(world, map: MapId, exit: i32, level: LevelId) -> bool` | ported (asm) | C2 | fixed |
| F3 | `func_80800314_gclevel` | `Levels::rule(&self, level: LevelId) -> Option<&LevelRule>` | ported (asm) | C3 | fixed |
| F4 | `gclevel_entrypoint_2` | `set_level_from_map<W: ManagerState + ManagerWorld>(world, map) -> LevelId`; `ManagerWorld::set_level_from_map` (new, Q-4dL7-17) | ported [D] | C4 | fixed |
| F5 | `_0` | `enter_level<W: LevelWorld>(world, map: MapId, exit: i32)`; `ManagerWorld::enter_level` (4b-1) | ported | C5 | fixed |
| F6 | `_1` | `leave_level<W: LevelWorld>(world)`; `ManagerWorld::leave_level` (4b-1) | ported | C6 | fixed |
| F7 | `_3` | `level_is_open<W: ManagerState + ProgressWorld>(world, level) -> bool`; `ManagerWorld::level_is_open` (interface F10) | ported | C7 | fixed |
| F8 | `_4` | `WorldManager`-level `level_feature(&Levels, level: LevelId, mask: i32) -> i32`; `ManagerWorld::level_feature` (4b-1) | ported | C8 | fixed |

`LevelWorld` [preferred]: bound alias of `ManagerState + ManagerWorld +
TransitWorld + PlayerWorld + SessionWorld + ProgressWorld + UiWorld +
VitalsWorld + TimerWorld + LifecycleWorld (4c's, the handover) +
MusicWorld`. Every function once: 8 ported.

## 7. Idioms

- F1 as two steps: the level change's push (a `match` on the new level
  with an early return for the two "nothing" cases), then the count's
  push; the fall-through of the original is the order of the two.
- F3 is `rules.iter().find(|r| r.level == level)`.
- F8 returns `i32` (callers mask; 4b-1's signature).

## 8. Names (ids N)

N1 `update_return_point`, `note_level_entry`, `Levels::rule`,
`set_level_from_map`, `enter_level`, `leave_level`, `level_is_open`,
`level_feature`. N2 (P): `HUB`, `RETURNS_ONLY_FROM_AWAY`,
`RETURNS_TO_JINJO_VILLAGE`, `last_entered`.

## 9. For the specification and the adapter

- `overlay = "gclevel"`; the rules and features `[[rom]]`; `D_8012762C`,
  `D_8012762D` state words.
- C1: the four callees stubs (`random_bool` for the two tests; the
  count `0`/`1`); levels `special` 0xD, 0x19, 0x1A and others; maps
  0x194 and others.
- C5, C6: all callees stubs; C4 runs (with `map_level` a stub that
  returns levels from 0 to 0x1F).

## 10. Considered and rejected

- **The current level as a field of `Levels`:** it is the root's
  (`WorldManager::level`, 4b-1), which other modules read.

## 11. Open questions

- **Q-4dL7-16 (level names).** The levels 0xD, 0x19 and 0x1A and the
  feature bits have no names in the decomp or the plans. Names (P) by
  behaviour; whoever names `LevelId`'s values renames them.
  **Answered (2026-11-18, P2-137):** accepted as (P), named by behaviour until `LevelId`'s owner names them.
- **Q-4dL7-17 (against 4b-1: `set_level_from_map`).** `map_table.md`'s
  `prepare_map` calls it, and 4b-1's own `load_map` may: a new
  `ManagerWorld` method.
  **Answered (2026-11-18, P4-04):** `set_level_from_map` is added to `ManagerWorld` (applied to 4b-1 by part A).
- **Q-4dL7-18 (`last_entered` as `i8`).** Stored as a signed byte, read
  by the pause menu (L4). Kept raw until L4's plan says how it reads it.
  **Answered (2026-11-18, P4-14):** kept `i8` as stored; L4's `pause_menu.md` (§7, `func_808011BC`) now says that the pause menu reads it as an unsigned byte (`as u8`, zero-extended) and compares it with its table's signed halfword level.
  **Answered (2026-11-18, APPLY_DECISIONS #18):** the read is unsigned, as the oracle build loads the byte and `pause_menu.md` says; P4-14's "a signed byte" does not change it.

## 12. Checks

- [x] Every function once (8); C1 to C3 checked against the asm.
- [x] O5: C5's map and exit from 4b-1's `load_map`; C7's levels named.
- [x] Declarations compile (`src/level.rs`).
- [ ] Not checked: the timers' function names (R-up, Q-4dL7-3).
