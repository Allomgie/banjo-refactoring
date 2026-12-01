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

## Wave 4c rest

Plan `g2/vitals`: 35 functions of the rest list (the plan's 46 minus the 9 that carry aliases from K0-a and K1b, `func_800D4DD0`, `func_800D4FB8`, `func_800D5034`, `func_800D5234`, `func_800D5240`, `func_8009BD38`, `func_8009BD44`, `func_8009BDAC`, `func_8009BD88`, and the 2 size functions dropped by D-20, `func_80095380` and `func_8009BD30`).

Files: `actors/player/vitals.rs` (the player's health, `HealthDisplayWorld`), `vitals/health.rs` (the table's reads, `add_health`, `init_health`, the deathmatch's healths), `vitals/extra_health.rs`, `vitals/fall_damage.rs` (`FallRow`, `FallDamageServices`), `vitals/invulnerability.rs`; specifications `vitals_rest_{health,slots,extra,player,fall,invulnerability}.toml`; adapter `actors_player_vitals_rest.rs` with the helper `actors_player_vitals_rest_world.rs` and the test `actors_player_vitals_rest.rs` (port_tests). Fragments: `mapping.toml` (the six TUs, all `ported`), `lib_rs.txt`.

### Functions: cases, traps, mismatches, fix

Several entries per original draw the stubs' answers (the extra honeycombs 0 to 7 of `func_800D517C` and `gcextra_entrypoint_2`, the movement class of `func_8009561C`, the focus table of `func_80095388`).

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800D4E7C` | `HealthTable::current` | 610 | 0 | 0 | 0 |
| `func_800D4EB8` | `HealthTable::max` | 610 | 0 | 0 | 0 |
| `func_800D5210` | `HealthTable::hud_icon` | 610 | 0 | 0 | 0 |
| `func_800D4E18` | `add_health` | 680 | 0 | 0 | 0 |
| `func_800D4EF4` | `base_health` | 610 | 0 | 0 | 0 |
| `func_800D4F9C` | `takes_extra_health` | 610 | 0 | 0 | 0 |
| `func_800D517C` | `init_health` | 5400 (9 entries) | 0 | 0 | 0 |
| `func_800F9EC0` | `change_slot_health` | 524 | 0 | 0 | 0 |
| `func_800F9F04` | `slot_health` | 503 | 0 | 0 | 0 |
| `func_800F9F18` | `slot_max_health` | 503 | 0 | 0 | 0 |
| `func_800F9F2C` | `set_slot_health` | 527 | 0 | 0 | 0 |
| `func_800F9F74` | `set_slot_max_health` | 530 | 0 | 0 | 0 |
| `gcextra_entrypoint_0` | `extra_health` | 400 | 0 | 0 | 0 |
| `gcextra_entrypoint_1` | `EXTRA_HEALTH_MAX` | 400 | 0 | 0 | 0 |
| `gcextra_entrypoint_2` | `add_extra_health` | 2454 (6 entries) | 0 | 0 | 0 |
| `func_800A1618` | `set_damage_blocked` | 607 | 0 | 0 | 0 |
| `func_800A16F4` | `Player::init_regeneration` | 600 | 0 | 0 | 0 |
| `func_800A1718` | `health` | 600 | 0 | 0 | 0 |
| `func_800A1760` | `max_health` | 600 | 0 | 0 | 0 |
| `func_800A17A8` | `change_health` | 606 | 0 | 0 | 0 |
| `func_800A1870` | `set_health` | 606 | 0 | 0 | 0 |
| `func_800A18C8` | `init_deathmatch_health` | 610 | 0 | 0 | 0 |
| `func_800A18E8` | `regenerate` | 600 | 0 | 0 | 0 |
| `func_80095388` | `damage_of` | 1428 (2 entries) | 0 | 0 | 0 |
| `func_800953E0` | `fall_damage_for` | 639 | 0 | 0 | 0 |
| `func_80095490` | `update_fall_damage (the conditions answered no)` | 600 | 0 | 0 | 0 |
| `func_800954E8` | `fall_damage` | 603 | 0 | 0 | 0 |
| `func_80095534` | `fall_height` | 600 | 0 | 0 | 0 |
| `func_8009557C` | `FallDamage::mode` | 600 | 0 | 0 | 0 |
| `func_80095588` | `set_fall_mode` | 608 | 0 | 0 | 0 |
| `func_800955CC` | `init_fall_damage` | 600 | 0 | 0 | 0 |
| `func_8009561C` | `update_fall_damage` | 2400 (4 entries) | 0 | 0 | 0 |
| `func_800956B8` | `reset_fall_height` | 600 | 0 | 0 | 0 |
| `func_8009BD50` | `Player::init_invulnerability` | 400 | 0 | 0 | 0 |
| `func_8009BDE4` | `Player::update_invulnerability` | 400 | 0 | 0 | 0 |

Runs: oracle run 1 (`w5-o0001`) and run 2 (`w5-o0002`) failed on the specifications only (allowed code missing: the vector copy `func_800EE7F8` behind the position, `func_800F0E00` of the step timers' countdown, `bastatetimer_set` behind `bastatetimer_clear`, `func_800A17A8` for the regeneration; the stub named by its map name `player_isStable`; the state timers' hold flag byte, which the function does not write, is no longer written back); run 3 (`w5-o0003`) 0 mismatches in all 52 entries; run 4 (`w5-o0004`), after a focus entry for `func_800953E0` at the edges of the tolerance plus Banjo's bonus (a mutation survivor) and the removal of a redundant id mapping in `add_health`, 0 mismatches in all 53 entries; run 5 (`w5-o0005`), after the first row of the fall table was drawn small so that Banjo's bonus edge is reached (a second survivor of the same mutant), 0 mismatches in all 53 entries.; run 6 (`w5-o0006`), after the focus entry answered the state class yes and kept the heights at the edge (the same mutant still survived), 0 mismatches in all 53 entries. Gate runs: see the final message.

### Deviations from the plan

- `VitalsWorld` is left as it is: its 14 health and fall methods have callers on main (`subsystems::ui`, the api) and stay declared until the wiring step; the new items are free functions and methods next to it. The plan's air methods of `VitalsWorld` (`update_air`, `pause_air`, `show_air_meter`, `enter_water`, `leave_water`, `init_air`, `save_air`, `forget_air`, `learn_air_upgrade`) are not ported a second time: g2/air's free functions in `vitals/air.rs` are their ports, and the trait methods stay unwired, untouched.
- Two narrow traits: `HealthDisplayWorld` (one method, `health_changed`, for `func_800A1294` of the ui; `change_health` and `set_health` call it) and `FallDamageServices` (five methods: the ROM table `fall_rows`, `state_class_is`, `movement_class`, `is_stable`, `medium_class`). `is_stable` repeats `PlayerWorld::is_stable` on purpose: that trait has more than forty methods and every adapter world would implement them all. The existing narrow services are reused as they are: `MusicWorld::start_track` for the jingles, `CheatWorld::cheat_active`, `ProgressWorld::progress_counter` and `set_progress_counter`, the player's own position, state and timer blocks.
- The plan's `FallTable = Vec<FallRow>` is a slice the services hand out (`FallDamageServices::fall_rows`, from the table's fourth word, where the original starts to walk); `damage_of` returns `Option<(kind, amount)>`, `None` where the original leaves the out-parameter alone.
- `init_regeneration`, `init_invulnerability` and `update_invulnerability` are methods of `Player` (they need only the player); the plan's `init_regeneration(world, player)` is `Player::init_regeneration`.
- `regenerate` takes the frame's time as an argument (the original reads it inside `_batimer_decrement`).
- The float to `i32` conversion of the fall's height is `truncate_to_i32` (the plan said `as i32`): it panics where the console stops (R-4.5b).
- `HealthTable::init(extra)` is public: the table half of `init_health`, which asks the game flags first (`extra_health`).
- `func_800A18C8` and `func_800A1870`: the original hands the slot only to the slot's function and leaves the value in the register; the port passes the value (planned explicit); the specification gives `func_800A18C8` the second input.
- The state ids 0xBE and 0x15C of the fall's restart and the cheats 3 and 4 are private named constants of their files (`FALL_RESTART_STATE_A`, `FALL_RESTART_STATE_B`, `NO_FALL_KIND_CHEAT`, `REGENERATION_CHEAT`).
- `store_fall_damage` (`func_80095490`) stays private; the adapter reaches it through `update_fall_damage` with the update's conditions answered "no" and the state outside the two restart states.

### C lookups

`core2/1EAE6C0.c`, `core2/1E7AB30.c`, `core2/1ED37B0.c`, `overlays/gc/extra.c`, `core2/1E6EC70.c` and `core2/1E75620.c` read in full. The signedness of the icon byte read by `func_800D5210` (the cast `char`) and the byte read by `func_8009557C` were settled by the oracle (the icon read as an unsigned byte, the mode as an unsigned byte).

### Glitch candidates and narrowed domains

- The ids a table function takes are 0 to 0x14 (the table's 21 entries); a larger id panics `the health table has no entry N` where the original reads beside the table. The slots are 0 to 7 (a larger one panics where the original reads beside the array).
- The specification's fall heights are within +-6000 (the position's and the start's heights -1000 to 5000): no float to int conversion reaches 2^31, so the entries declare `traps = "float_to_int"` and see 0 traps.
- The extra honeycombs of the progress counter are the 3-bit field: the stub's answers run through 0 to 7 in the focus entries and any 32-bit word in the random entry (`max as u8`, as in the original).
- The fall table of the original has a negative height at its end; the specification forces one in the last row. A table without one ends at the slice's end in the port where the original would run off.
- `FallDamage::mode` equals the original's unsigned byte read.

### Declarations added or missing

`HealthDisplayWorld` and `FallDamageServices` (above), `FallRow`, `HealthTable::{current, max, hud_icon, init}`, `base_health`, `takes_extra_health`, `EXTRA_HEALTH_MAX`; private constants `HURT_JINGLE` (0x74), `REGENERATION_TIMER` (0xE), `REGENERATION_TIME` (3.0), `REGENERATION_JINGLE` (8), `REGENERATION_CHEAT`, `INIT_ENTRIES`, `EXTRA_HEALTH_FLAG`, `EXTRA_HEALTH_BITS`, `FALL_TOLERANCE`, `BANJO_FALL_BONUS` and the fall's three above. Missing: nothing; the wiring of the new items into the world that implements `VitalsWorld` is a later step.

### Helpers

`port_tests/src/actors_player_vitals_rest_world.rs` (the world of the cases: no `SPEC`). The adapter `actors_player_vitals_rest.rs` has `SPEC` and `SPECS`.

### Deferred entries

None added, none closed.
