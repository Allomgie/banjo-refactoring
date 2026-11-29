# Port report: `actors::player` — plan `g2/vitals` (wave 4c step K0-a)

Worker w2. Status: **ported (5 of 5)**. Functions of this step: 5.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_800D4DD0` | `HealthTable::entry_of` | 509 | – | 0 | – |
| `func_800D5234` | `HealthTable::set_shared` | 504 | – | 0 | – |
| `func_800D5240` | `HealthTable::shared` | 500 | – | 0 | – |
| `func_8009BD38` | `Invulnerability::set_state` | 505 | – | 0 | – |
| `func_8009BD44` | `Invulnerability::state` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/vitals.toml`, `verification/specs/bt_game_core/actors/player/vitals_invulnerability.toml`.

## Deviations from the plan

`HealthTable::entry_of` is `pub` where the plan says private: the oracle's adapter lives in another crate (a deviation of visibility only). The id is the byte, drawn whole (`type = "u8"`).

### Module docs (provenance and equivalence decisions)

From `vitals/health.rs`:

> The health of the transformations and of the slots (`core2/1EAE6C0.c`).
>
> This step (4c K0-a) ports the shared-health switch's accessors [`HealthTable::set_shared`]
> (`func_800D5234`) and [`HealthTable::shared`] (`func_800D5240`) and the lookup
> [`HealthTable::entry_of`] (`func_800D4DD0`) that the health functions of later steps share.
>
> Equivalence decisions:
>
> * [`HealthTable::entry_of`] is public where the plan keeps it private (H1): the oracle's
> adapter lives in another crate. Its callers, the health reads and writes, are in this module
> later; the result is an index that is not checked against the table here (the original
> does not either; its callers index with it).
> * The shared switch is any word (O1): only 0 and not 0 matter, and the setter stores the
> argument as it comes.

From `vitals/invulnerability.rs`:

> Invulnerability (`Invulnerability`, `core2/1E75620.c`).
>
> The block at +0xD4 of a player: one byte, 1 for vulnerable and 3 for invulnerable. This step
> (4c K0-a) ports its accessors [`Invulnerability::set_state`] (`func_8009BD38`) and
> [`Invulnerability::state`] (`func_8009BD44`).
>
> The setter stores the low byte of its argument and the getter hands the byte out as it is
> (O1: the byte stays a byte).

## C lookups

`core2/1EAE6C0.c`, `core2/1E75620.c`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_vitals -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

Two functions: `func_800D4FB8` (`core2/1EAE6C0.c`, `HealthTable::set_current` in `vitals/health.rs`) and `func_8009BDAC` (`core2/1E75620.c`, `Player::make_invulnerable` in `vitals/invulnerability.rs`). Specifications: the new `vitals_k1a.toml` (the health table `D_8011B640`, 21 entries of 3 bytes, and the shared switch; `func_800D4DD0` runs for real) and `vitals_make.toml` (`bastatetimer_set` and `func_8009BD38` run for real); adapter `actors_player_vitals.rs` (extended: `set_current`, `make`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800D4FB8` | `HealthTable::set_current` | 556 | 0 | 0 |
| `func_8009BDAC` | `Player::make_invulnerable` | 510 | 0 | 0 |

### Deviations from the plan

- F5: `set_current(&mut self, transformation: TransformationId, value: i32)`; the id 9 counts as 1, then the shared switch maps it (`entry_of`); the value is clamped with `i32::clamp(0, max)`.
- F25: only `make_invulnerable` is in this unit (`func_8009BD88`, the briefly variant, is another porter's); its argument is the float (the callers that pass bits, `1E76500`, are their planners' category D).

### C lookups

None beyond the two bodies.

### Glitch candidates and narrowed domains

`set_current` panics for an id whose entry is beyond the table of 21 (the original writes beside it): the specification draws the ids 0 to 0x13, as the callers pass.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g2/vitals`: 2 functions (`HealthTable::refill_on_change`, `Player::make_invulnerable_briefly`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800D5034` | `HealthTable::refill_on_change` | 600 | 0 | 0 | 0 |
| `func_8009BD88` | `Player::make_invulnerable_briefly` | 500 | 0 | 0 | 0 |

### Deviations from the plan

`refill_on_change` reads the raw ids and writes through `set_current`.

### C lookups

Both read in full.

### Glitch candidates and narrowed domains

`refill_on_change` panics `refill_on_change: the health table has no entry N` for ids above 0x14.

### Declarations added or missing

Private constant `BRIEF_INVULNERABILITY` 0.6.
