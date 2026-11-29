# Port report: `actors::player` — plan `g6/shoes` (wave 4c step K0-c)

Worker w2. Status: **ported (4 of 5)**. Functions of this step: 5.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bashoes_entrypoint_1` | `Shoes::mode` | 200 | – | 0 | – |
| `bashoes_entrypoint_12` | `Shoes::set_time` | 209 | – | 0 | – |
| `bahold_entrypoint_5` | `Carry::held` | 200 | – | 0 | – |
| `bakaztorpedo_entrypoint_3` | `TalonTorpedo::restart` | 100 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_80800088_bahold` | `place_carried` (the plan merges `88` into `E0`; the tail that places the carried actor from the main player's rotation and model mid point) | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- `Carry::held` returns `Option<MarkerId>`: the original's word is a pointer, the port's `MarkerId` is a marker number, so the oracle draws the word 0 to 255 (the type's whole domain, 0 meaning none); the pointer to marker mapping belongs to the world.
- `TalonTorpedo::DURATION` (20.0) is a constant added for `restart`.
- `Shoes<W>` is generic; the adapter uses `Shoes<()>`.
- Four specifications (one `tu` each): `shoes.toml`, `shoes_carry.toml`, `shoes_torpedo.toml`.

## C lookups

`overlays/ba/shoes.c`, `hold.c`, `kaztorpedo.c` (the five functions).

## Glitch candidates and narrowed domains

None found. Narrowed domain: the held word (above).

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K0-G

`func_80800088_bahold` is merged with its caller `func_808000E0_bahold` into `carry::place_carried` (F22); 500 cases, 0 mismatches (`shoes_carry_place.toml`; `allow` names `func_800136D0`, the holder of the label `func_800136E4`, I13). The carried word is narrowed to the marker table's 1 to 199 (I18); marker 0 is a glitch candidate (the port panics "place_carried: the player carries nothing"). The main player's rotation and the actor of the marker are plain port functions: the adapter asks their stubs itself in the original's order (see `actors_player_k0g_4c.md`). Details: `actors_player_k0g_4c.md`.

## Wave 4c step K1a

Two functions: `Player::set_carried` (`func_80800008_bahold`, `abilities/carry.rs`) and `place_carried` (`func_808000E0_bahold`, ported and verified in step K0-G; the specification `shoes_carry_place.toml` still passes: 500 cases). Specification: `shoes_carry.toml` extended (the switch block at +0xC4); adapter `actors_player_shoes.rs` extended (`set_carried`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800008_bahold` | `Player::set_carried` | 203 | 0 | 0 |
| `func_808000E0_bahold` | `place_carried` (K0-G) | 500 | 0 | 0 |

### Deviations from the plan

None. The held word is a marker number: `held` is drawn 0 to 255, the whole domain of `MarkerId`.

### C lookups

`func_80800008_bahold` and its callers' use.

### Glitch candidates and narrowed domains

None beyond the held domain above.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g6/shoes`: 2 functions (`release_held`, `hold`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `bahold_entrypoint_4` | `release_held` | 500 | 0 | 0 | 0 |
| `bahold_entrypoint_6` | `hold` | 503 | 0 | 0 | 0 |

### Deviations from the plan

`hold` takes the marker explicitly (the original reads it from a register).

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`release_held`, `hold` in `abilities/carry.rs`.
