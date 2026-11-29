# Port report: `actors::player` — plan `g5/sounds` (wave 4c step K0-c)

Worker w2. Status: **ported (3 of 3)**. Functions of this step: 3.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009DAAC` | `split_sound_flags` | 680 | – | 0 | – |
| `func_8009E0AC` | `PlayerSounds::set_positional` | 508 | – | 0 | – |
| `bacough_entrypoint_1` | `Cough::state` | 100 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

## Deviations from the plan

- `split_sound_flags` is bound by `W: LifecycleWorld` (the method `is_dragon_kazooie`); the plan names `SoundsBounds`, which no declaration provides. Returns `(id, pitch)`.
- The flag test is `flags == 0x4000` on the whole flag part (not a bit test), as the original compares.
- `Cough` is a separate specification (`sounds_cough.toml`, overlay `bacough`): one `tu` per specification.
- The oracle's test world gets the dragon answer from the stub (`random_bool`).

## C lookups

None needed.

## Glitch candidates and narrowed domains

None found.

## Declarations added or missing

None missing. Runner: macro `k0d_lifecycle_world_stubs_but_is_dragon_kazooie` added to `framework_stubs.rs` (see model_draw).

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K1a

Two functions: `Player::set_cough` (`bacough_entrypoint_4`, `effects/cough.rs`) and `impact_shake` (`bashake_entrypoint_0`, `effects/impact_shake.rs`). Specifications: `sounds_cough.toml` extended (the component switch block at +0xC4 and the wait at +0x04), `sounds_shake.toml` new; adapter `actors_player_sounds.rs` extended (`ShakeWorld`, `shake`; the macros `k1a_camera_world_shake` and `k1a_input_world_shake` of `scripts/worlds.txt`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bacough_entrypoint_4` | `Player::set_cough` | 108 | 0 | 0 |
| `bashake_entrypoint_0` | `impact_shake` | 430 | 0 | 0 |

### Deviations from the plan

- `impact_shake` is bounded by `PlayersState + CameraWorld + PlayerInputWorld` (the camera's `start_shake_at` and the one rumble door); the plan's `ModelBounds`-style bound name is not declared.
- The sibling `bashake_entrypoint_1` (`impact_shake_quiet`) is not in K1a and is not ported here.

### C lookups

The two bodies.

### Glitch candidates and narrowed domains

`impact_shake` panics ("impact_shake: the strength ... is beside the table", "... the duration ...") for a strength beyond 4 or a duration beyond 5 (the original reads beside the ROM tables; the callers pass literals); the specification draws the rows only. `set_cough` stores the state's low byte; the specification draws 0 to 3, 0x101, 0x102, -1 and 0xFF.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g5/sounds`: 7 functions (`uses_state_listener`, `play_sound`, `play_sound_at_normal_volume`, `play_sound_random_pitch`, `play_on_source`, ...).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009D3D8` | `uses_state_listener` | 500 | 0 | 0 | 0 |
| `func_8009DB04` | `play_sound` | 780 | 0 | 0 | 0 |
| `func_8009DBF0` | `play_sound_plain` | 556 | 0 | 0 | 0 |
| `func_8009DCCC` | `play_on_source` | 1620 | 0 | 0 | 0 |
| `func_8009DBB0` | `play_sound_random_pitch` | 980 | 0 | 0 | 0 |
| `func_8009DF94` | `play_effect_with_volume` | 780 | 0 | 0 | 0 |
| `func_8009DC98` | `play_sound_random_pitch_plain` | 596 | 0 | 0 | 0 |

### Deviations from the plan

`play_on_source` and `uses_state_listener` are `pub`; the sound services the original reaches are in `SoundsBounds`/`SoundWorldAdditions`.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`SoundWorldAdditions`, `SoundsBounds`.
