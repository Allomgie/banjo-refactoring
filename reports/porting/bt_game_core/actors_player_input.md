# Port report: `actors::player` — plan `g2/input` (wave 4c step K0-a)

Worker w2. Status: **ported (15 of 15)**. Functions of this step: 15.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bakey_setState` | `Buttons::set_lock` | 506 | – | 0 | – |
| `bakey_func_80091964` | `Buttons::clockwork_hold` | 500 | – | 0 | – |
| `bakey_getControllerIndex` | `Buttons::controller` | 500 | – | 0 | – |
| `bakey_setControllerIndex` | `Buttons::set_controller` | 503 | – | 0 | – |
| `bakey_held` | `Buttons::held` | 504 | – | 0 | – |
| `bakey_pressed` | `Buttons::pressed` | 504 | – | 0 | – |
| `bakey_getBitfield` | `Buttons::all_locked` | 500 | – | 0 | – |
| `bastick_getAngle` | `Stick::angle` | 500 | – | 0 | – |
| `bastick_distance` | `Stick::distance` | 500 | – | 0 | – |
| `bastick_getX` | `Stick::x` | 500 | – | 0 | – |
| `bastick_getY` | `Stick::y` | 500 | – | 0 | – |
| `bastick_func_8009F1A4` | `Stick::is_frozen` | 500 | – | 0 | – |
| `bastick_func_8009EEF8` | `Stick::clockwork_hold` | 500 | – | 0 | – |
| `bastick_func_8009F18C` | `Stick::set_frozen` | 504 | – | 0 | – |
| `bastick_setZoneMax` | `Stick::set_zone_max` | 518 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/input.toml`, `verification/specs/bt_game_core/actors/player/input_mask.toml`, `verification/specs/bt_game_core/actors/player/input_stick.toml`.

## Deviations from the plan

- `held` and `pressed` ask the history through `bt_input::mapping`'s `func_800BCE84` / `func_800BD030`. The statics those call have no ELF symbol and lie in another TU than `bakey.c`, which the harness cannot let run, so the callees are **stubbed** (`random_bool`) and the adapter hands the port a history that answers the stub's value. The history's own equivalence is bt_input's specification's. The adapter asks the stub only while the button's last lock is free, as the original does.
- The mask of locked buttons (+0x04) is no field of the port (plan §3). `input.toml` keeps it in step in the adapter (a refused one-frame lock stores nothing, the mask included); `input_mask.toml` answers `bakey_getBitfield` from locks built out of the mask's bits (the mask is drawn over the fourteen bits).
- `setControllerIndex` stores the low byte (the history goes live); `ButtonLock::from_raw` is the door that panics for a lock outside 0 to 2 (no caller passes one).

### Module docs (provenance and equivalence decisions)

From `input/buttons.rs`:

> The button layer (`Buttons`).
>
> Provenance: `core2/bakey.c`, plan `4c/g2/input.md` F3 to F6 (B3 to B8). This step (4c K0-a)
> ports the block's accessors and queries: [`Buttons::set_lock`] (`bakey_setState`),
> [`Buttons::all_locked`], [`Buttons::clockwork_hold`], [`Buttons::controller`],
> [`Buttons::set_controller`], [`Buttons::held`] and [`Buttons::pressed`]. The constructor, the
> update and the other queries are other steps'.
>
> Equivalence decisions:
> - The original keeps a mask of the locked buttons beside the locks (+0x04); it is derived
> here ([`Buttons::all_locked`] asks the locks), input.md §3.
> - The lock is a closed enum; `bakey_setState` takes an `int`, [`ButtonLock::from_raw`] is the
> door and panics for a value outside 0 to 2 (no caller passes one: O5).
> - `held` and `pressed` read `previous_locks`, not `locks`: a lock set this frame takes effect
> after the next update (B8).

From `input/stick.rs`:

> The stick (`Stick`).
>
> Provenance: `core2/bastick.c`, plan `4c/g2/input.md` F11 and F13 (K3, K5, K7). This step
> (4c K0-a) ports the plain accessors: [`Stick::angle`], [`Stick::distance`], [`Stick::x`],
> [`Stick::y`], [`Stick::is_frozen`], [`Stick::clockwork_hold`], [`Stick::set_frozen`] and
> [`Stick::set_zone_max`]. The zone machinery and the update are other steps'.
>
> Equivalence decisions:
> - The two flag setters store the low byte of their `int` (O1).
> - `bastick_setZoneMax` indexes the five bounds with any `int`; the original writes beside the
> array into the block for an index past 4 (no caller passes one), the port panics with a
> message of its own (K5, a stop).

## C lookups

`core2/bakey.c`, `core2/bastick.c`; the callee `func_800BCE84`'s helper at 0x800BCCC0 has no symbol (seen in the ELF's disassembly).

## Glitch candidates and narrowed domains

A zone index past 4 in `setZoneMax` panics in the port (the original writes beside the array into the block; no caller passes one). The locks are drawn over the closed set 0 to 2.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_input -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

Two functions: `bakey_func_80091C14` (`core2/bakey.c`, `Buttons::lock_all` in `input/buttons.rs`) and `bastick_resetZones` (`core2/bastick.c`, `Stick::reset_zones` in `input/stick.rs`). Specifications: entries added to `input.toml` and `input_stick.toml` (the K0 callees `bakey_setState` and `bastick_setZoneMax` run for real); adapter `actors_player_input.rs` (extended; for `lock_all` the adapter keeps the original's mask of locked buttons in step, store by store).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bakey_func_80091C14` | `Buttons::lock_all` | 503 | 0 | 0 |
| `bastick_resetZones` | `Stick::reset_zones` | 500 | 0 | 0 |

### Deviations from the plan

- K5: `reset_zones` stores the five bounds as an array (the plan's `set_zone_max` calls, merged: the indices are literals 0 to 4, the panic of an index past 4 cannot occur).
- B5: `lock_all(lock: i32)` calls `set_lock` for the 14 buttons in ascending order (the lock outside 0 to 2 panics at the first call, as in `set_lock`).

### C lookups

None beyond the two bodies.

### Glitch candidates and narrowed domains

None new: the lock is drawn 0 to 2 (the domain of the closed `ButtonLock`, as `set_lock`'s).

### Declarations added or missing

None.
