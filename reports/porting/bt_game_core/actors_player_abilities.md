# Port report: `actors::player` — plan `g6/abilities` (wave 4c step K0-c)

Worker w2. Status: **ported (7 of 7)**. Functions of this step: 7.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80094348` | `EggSelection::has` | 409 | – | 0 | – |
| `func_800947EC` | `EggSelection::set_option` | 436 | – | 0 | – |
| `func_800944E0` | `EggLists::burst` | 404 | – | 0 | – |
| `func_800944F8` | `EggLists::rapid` | 404 | – | 0 | – |
| `func_80094510` | `EggSelection::selected` | 400 | – | 0 | – |
| `func_80094C64` | `EggSelection::kind_at` | 404 | – | 0 | – |
| `badeathmatch_entrypoint_4` | `DeathmatchAmmo::egg_of_item` | 213 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

## Deviations from the plan

- The option mask is the byte `EggOptions`; the bits above the low byte do not reach the byte in the original either.
- The lists are ROM content in `EggLists` (the per-mode lists and the shot table): state blocks of the specification build it; the `char` tables are unsigned in this build (the oracle draws whole bytes).
- `DeathmatchAmmo::egg_of_item` uses `wrapping_sub(0x40)` and a match on 0 to 5.

## C lookups

None needed.

## Glitch candidates and narrowed domains

`func_800944E0`, `func_800944F8`: a kind beyond the 18 rows of the shot table reads beside it; the port panics with "egg shot table: kind out of range". `func_80094510`, `func_80094C64`: a mode beyond the three lists reads a wild pointer, an index beyond a list reads beside it; the port panics with "egg list: the mode N has no list" and "egg list: the index N lies beyond the list of the mode M" (DEVIATIONS rows, unit tests). The oracle draws the mode 0 to 2 and the index 0 to 3 (and the kind 0 to 17).

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K1a

Three functions: `area_hit_filter` (`func_8008EE1C`, `abilities.rs`), `show_current_egg_count` (`func_80094AB4`) and `spend_egg` (`func_80094C0C`, `abilities/egg_selection.rs`). New declaration: the trait `EggItemsWorld` (`show_item`, `use_item`: the item counters' show and use, `func_800D1824` and `func_800D1804`). Specifications (new): `abilities_eggs.toml` (with the overlay `gcegg`'s table as a state block), `abilities_hit_filter.toml`; adapter `actors_player_abilities.rs` extended (`EggItems`, `egg_items`, `hit_filter`; new macro `k1a_progress_world_eggs`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8008EE1C` | `area_hit_filter` | 503 | 0 | 0 |
| `func_80094AB4` | `show_current_egg_count` | 500 | 0 | 0 |
| `func_80094C0C` | `spend_egg` | 505 | 0 | 0 |

### Deviations from the plan

- The item counters' show and use are the methods of a new trait `EggItemsWorld`, not of `CollectiblesWorld`: a new required method of `CollectiblesWorld` would break its 38 implementors (ports and test worlds); step 4d's world implements the new trait too (mapping: types.toml fragment).
- `area_hit_filter` reads the beak barge's test as bit 16 of the behaviour word: the original tests the low bit of the *halfword* at +0x74, which on the console (big endian) is the word's high half (the plan says "bit 0 of the halfword"; the oracle confirms bit 16). The beak buster's state 0xF is a private constant (`BEAK_BUSTER_STATE`) as `PlayerStateId` has no constant for it.
- `show_current_egg_count` and `spend_egg` are bounded `PlayersState + ProgressWorld + EggItemsWorld` and `PlayersState + LifecycleWorld + EggItemsWorld`.

### C lookups

The three bodies.

### Glitch candidates and narrowed domains

The lists' kinds are drawn 0 to 7 (the table's rows; a kind beyond them reads beside the table, the port panics); the player slot of the filter is 0 to 7.

### Declarations added or missing

`EggItemsWorld` (types.toml fragment).

## Wave 4c step K1b

Plan `g6/abilities`: 2 functions (`area_hit`, `can_fire_egg`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8008EEC4` | `area_hit` | 528 | 0 | 0 | 0 |
| `func_80094B14` | `can_fire_egg` | 500 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

`area_hit` panics `area_hit: the player of slot N has no marker`.

### Declarations added or missing

`AreaHitWorld` (uses `CollisionWorld::{set,clear}_querier`).

## Wave 4c rest of g6/abilities (worker w2, session W4_P02)

Plan `g6/abilities`, layer L8: the 44 functions the plan's §2 and §5 list and main does not carry
yet (after the 12 that already had an alias and the 8-byte block sizes): `core2/1E68670.c` 14
(`func_8008ED88` .. `func_8008F880`), `core2/1E6B900.c` 16 (`func_800946C4` .. `func_80094E40`),
`overlays/su/inv.c` 1 (`suinv_entrypoint_0`) and `overlays/ba/deathmatch.c` 13. Rust: `abilities.rs`
(`walk_to_actor`, `if_flag`, `area_hit_at_player`, `attack_on`, `touch_attack`, `hand_item`,
`hold_spawned_item`, `hold_item`, `move_to_prop`, `item_word`, `item_count`, `show_item`,
`use_held_item`, `marker_position`), `abilities/egg_selection.rs` (the cycle, the HUD and the unlimited
timer), `abilities/deathmatch_ammo.rs` (rewritten around `DeathmatchAmmo` and `DeathmatchCycle`) and
`abilities/ammo.rs` (`spend_item`). Specs: `abilities_actions.toml`, `abilities_egg_cycle.toml`,
`abilities_egg_pick.toml`, `abilities_deathmatch_ammo.toml`, `abilities_inv.toml`. Correction to the
rest list I sent: the subtotal of `core2/1E68670.c` is 2,624 bytes, not 2,224.

### Functions: cases, traps, mismatches

Oracle runs w2-o0006, w2-o0007 (`attack_on` and `touch_attack`, after the second mutation round) and w2-o0008 (the deathmatch entries, after the cycle table became state of the case; the units' entries only; one row per original, the entries of an original summed:
the pinned focus entries are the extra entries).

| Original | Rust item | Entries | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|---|
| `suinv_entrypoint_0` | `spend_item` | 2 | 1592 | 0 | 0 | 0 |
| `func_80800000_badeathmatch` | `DeathmatchAmmo::new` | 1 | 400 | 0 | 0 | 0 |
| `func_80800028_badeathmatch` | `DeathmatchCycle::next` | 1 | 406 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_0` | `cycle_deathmatch_egg` | 2 | 800 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_1` | `init_deathmatch_ammo` | 1 | 400 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_2` | `free_deathmatch_ammo` | 1 | 400 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_3` | `update_deathmatch_ammo` | 1 | 400 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_5` | `change_ammo` | 1 | 435 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_6` | `DeathmatchAmmo::shown_egg` | 1 | 400 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_7` | `DeathmatchAmmo::set_current` | 1 | 405 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_8` | `set_deathmatch_unlimited` | 1 | 413 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_9` | `deathmatch_count` | 6 | 2430 | 209 | 0 | 0 |
| `badeathmatch_entrypoint_10` | `DeathmatchAmmo::set_ammo` | 1 | 550 | 0 | 0 | 0 |
| `badeathmatch_entrypoint_11` | `DeathmatchAmmo::set_locks` | 1 | 412 | 0 | 0 | 0 |
| `func_8008ED88` | `walk_to_actor` | 1 | 500 | 0 | 0 | 0 |
| `func_8008EE04` | `if_flag` | 1 | 509 | 0 | 0 | 0 |
| `func_8008EE88` | `area_hit_at_player` | 1 | 507 | 0 | 0 | 0 |
| `func_8008EF3C` | `attack_on` | 22 | 11066 | 0 | 0 | 0 |
| `func_8008F4F0` | `touch_attack` | 2 | 1000 | 0 | 0 | 0 |
| `func_8008F568` | `hand_item` | 2 | 1008 | 0 | 0 | 0 |
| `func_8008F62C` | `hold_spawned_item` | 3 | 1524 | 0 | 0 | 0 |
| `func_8008F6B8` | `hold_item` | 2 | 1008 | 0 | 0 | 0 |
| `func_8008F748` | `move_to_prop` | 1 | 504 | 0 | 0 | 0 |
| `func_8008F788` | `item_word` | 1 | 504 | 0 | 0 | 0 |
| `func_8008F7B4` | `use_held_item` | 2 | 1008 | 0 | 0 | 0 |
| `func_8008F828` | `item_count` | 1 | 504 | 0 | 0 | 0 |
| `func_8008F854` | `show_item` | 1 | 504 | 0 | 0 | 0 |
| `func_8008F880` | `marker_position` | 1 | 503 | 0 | 0 | 0 |
| `func_800946C4` | `EggSelection::set_mode` | 1 | 405 | 0 | 0 | 0 |
| `func_80094370` | `EggSelection::reset_mode` | 1 | 400 | 0 | 0 | 0 |
| `func_80094430` | `set_unlimited_eggs` | 1 | 411 | 0 | 0 | 0 |
| `func_80094390` | `update_unlimited_timer` | 4 | 1600 | 194 | 0 | 0 |
| `func_80094538` | `save_egg_selection` | 1 | 400 | 0 | 0 | 0 |
| `func_800949BC` | `cycling_blocked` | 1 | 400 | 0 | 0 | 0 |
| `func_80094A10` | `cycle_egg` | 1 | 400 | 0 | 0 | 0 |
| `func_80094824` | `update_egg_hud` | 1 | 400 | 0 | 0 | 0 |
| `func_80094864` | `update_egg_selection` | 1 | 400 | 0 | 0 | 0 |
| `func_80094C88` | `show_egg_counts` | 1 | 400 | 0 | 0 | 0 |
| `func_80094D04` | `hide_other_egg_counts` | 3 | 1200 | 0 | 0 | 0 |
| `func_80094DA8` | `egg_counters_settled` | 1 | 400 | 0 | 0 | 0 |
| `func_80094E40` | `play_selection_sound` | 1 | 405 | 0 | 0 | 0 |
| `func_80094BC0` | `egg_supply` | 1 | 400 | 0 | 0 | 0 |
| `func_80094574` | `select_egg` | 1 | 405 | 0 | 0 | 0 |
| `func_80094644` | `init_egg_selection` | 9 | 3600 | 400 | 0 | 0 |

Total 41,718 cases; 0 mismatches. The two traps rows are the pinned entries with a timer of 3e9: the
original stops at the float-to-int conversion, the port panics at `truncate_to_i32` (`traps =
"float_to_int"`).

### Deviations from the plan

- The plan reads the step timers, the state and the flags directly (`StepTimers`, `EggBounds`,
  `AttackBounds`). I used narrow traits instead, each method one stub call of the original in the oracle
  world: `EggCycleWorld` (19 methods), `DeathmatchWorld` (5), `SpendWorld` (5), `AbilityActionsWorld`
  (33) and `PlayerPositionWorld` (1; `func_8009C128`, split off so that `area_hit_at_player` does not
  demand the 33). Reason: the services (timers, the hand-over, the item counters, the drone, the holds)
  are other subsystems' (4a/4d); a stub per method is what the oracle can pin.
- `Players::deathmatch_cycle` (`DeathmatchCycle`, the ROM table `D_80800550_badeathmatch` as bytes) is a
  new field; the adapter fills it from the case's memory: the table (`D_80800550_badeathmatch`, 16 bytes) is declared as state in the spec and drawn.
- Names: `update_egg_hud` = `func_80094824`, `update_egg_selection` = `func_80094864`,
  `cycling_blocked` = `func_800949BC`, `egg_supply` = `func_80094BC0`.
- `hand_item` does not write the receiver's actor pointer back (the original refreshes its caller's
  pointer through `func_80106790`; heap business, D-20); the adapter issues that last stub call and the
  write itself.
- `attack_on` takes `Option<MarkerId>` for the target; the original's 0 is `None`. `touch_attack` is
  `attack_on` with `None` (the original calls `func_8008EF3C` with the stale second register).

### C lookups

`core2/1E68670.c` lines 36-300 (whole file once), `core2/1E6B900.c` lines 1401-1790 (the egg selection),
and `overlays/ba/deathmatch.c`, which has no C: dumped with `mips-linux-gnu-objdump -d -j .badeathmatch`
from `oracle_build/us/banjotooie_decompressed.elf` into `workers/w2/asm/deathmatch.txt` (the cycle table,
the offsets of the block and the three player reads were taken from it).

### Glitch candidates and narrowed domains

The panics and their messages (DEVIATIONS rows are in the fragment): `"abilities: no prop for
move_to_prop"` (N-1); the egg list's mode and index (N-3, N-4); `"deathmatch ammo: <function> without the
block"` (N-5); `"deathmatch cycle: kind 0"` (N-6, the original reads the byte in front of the table);
`"deathmatch cycle: kind N beyond the table"` and `"deathmatch ammo: kind N has no entry"` (N-7); and the
float-to-int stops of `update_unlimited_timer`, `init_egg_selection` and `deathmatch_count`. G-1: the
falling states of `attack_on` fall through as in the original (`falling_attack`).

### Declarations added or missing

New traits and fields as above. No deferred entry was needed or closed. The TUs `core2/1E68670.c`,
`overlays/su/inv.c` and `overlays/ba/deathmatch.c` are complete (`func_8008ED80`, the block's size, is
dropped); `core2/1E6B900.c` stays `in_progress` (the model, appearance and the other parts).

### Helpers

`port_tests/src/actors_player_abilities_rest.rs` has no `pub const SPEC: `: it is the adapter helper of the
five specs above (`candidate`, `RestWorld`, the dispatch by the first function's original). The specs are
listed in `actors_player_abilities.rs`'s `SPECS`.

### Decisions to check

1. The stub-per-method traits (above) instead of the plan's direct access.
2. `Players::deathmatch_cycle` as a field (the table is ROM data; the loader must fill it).
3. The pinned yaw entries of `hold_spawned_item` (123.75, 359.99, 0.0) and the vertical velocities around
   -1400 (focus entries; a stub's `values` is a sequence, not a draw).

### Gate and oracle runs

Oracle: 8 runs (`w2-o0001` the spend spec, `w2-o0002` first run of all specs: 5 entries with mismatches,
`w2-o0003` 4 entries, `w2-o0004` 0 mismatches; after the first mutation job closed spec gaps `w2-o0005`: 1 entry,
`w2-o0006` 0 mismatches; after the second round `w2-o0007` for the attack entries: 0 mismatches; `w2-o0008` for the deathmatch entries: 0 mismatches). The fixes: the receiver cell of `hand_item`, the old block
kept by the deathmatch init, the maximum of `set_ammo`, the float-to-int stop of the three timer
conversions (port and `traps` key), the layout of the mode spec, and the type of the hand-over egg's stub (`u8`). Mutation: one full job (`w2-0001`: 237 mutants, 49 survivors, which led to focus entries for `attack_on` (a layout per transformation, independent flags), the three egg lists with a drawn mode, and an empty-ammunition entry for the deathmatch cycle) and
the survivors rounds (`w2-0002`: 52 mutants, 10 survived: the plain states 0x2A, 6, 0x11 and 0x31 of `attack_on` were drawn too rarely, closed by one entry per state), after the coordinator's review the deathmatch's cycle table moved from a constant of the adapter into drawn state of the spec (`w2-0004`: the deathmatch mutants again), the planned last ticket is **w2-0004**; the result lines are in the final message.
The gate (`gate_full.sh 2 --no-stamp`) runs after the last edit; its result is in the final message.
