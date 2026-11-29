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
