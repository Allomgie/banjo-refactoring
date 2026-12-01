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

## Wave 4c rest

Plan `g5/sounds`: the rest of the 51 originals: 36 ported in 36 Rust items plus the private `play_on_step_source` (`func_8009D940`, no entry of its own: checked through `func_8009D9D4` and `func_8009DA40`, which call it, and `set_up_own_source`, a private helper of three originals). Port: `effects/sounds.rs`, `timer_alarm.rs`, `cough.rs`, `impact_shake.rs`. Dropped as the plan has it (D-20): `func_8009D3D0`, `baalarm_get_size`, `bacough_entrypoint_0`. The five overlay entries (`baalarm_entrypoint_3`, `bacough_entrypoint_2`, `_3`, `_5`, `bashake_entrypoint_1`) port the overlay's body and carry both aliases (the overlay's name and the resident `_ba..._entrypoint_N`); their sizes are unknown (no symbols).

### Functions: cases, traps, mismatches

Specifications `sounds_rest.toml`, `sounds_cough_rest.toml`, `sounds_alarm.toml` (three entries of `baalarm_entrypoint_3`: the source's policy is 2, 3 or another one) and `sounds_shake_rest.toml`; the last three list `overlays` (plural, the overlay addresses matter).

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009D3F8` | `on_slide_loop_end` | 512 | 0 | 0 | 0 |
| `func_8009D454` | `start_source` | 516 | 0 | 0 | 0 |
| `func_8009D4D8` | `init_sounds` | 500 | 0 | 0 | 0 |
| `func_8009D5E0` | `free_sounds` | 500 | 0 | 0 | 0 |
| `func_8009D658` | `play_slide_loop` | 500 | 0 | 0 | 0 |
| `func_8009D7A4` | `play_hop_cycle` | 512 | 0 | 0 | 0 |
| `func_8009D820` | `play_random_cry` | 507 | 0 | 0 | 0 |
| `func_8009D874` | `play_squawk` | 500 | 0 | 0 | 0 |
| `func_8009D89C` | `play_step_cycle` | 507 | 0 | 0 | 0 |
| `func_8009DDD0` | `PlayerSounds::voice` | 500 | 0 | 0 | 0 |
| `func_8009DDDC` | `place_effect_source` | 500 | 0 | 0 | 0 |
| `func_8009DE14` | `voice_playing` | 500 | 0 | 0 | 0 |
| `func_8009DE38` | `play_voice` | 556 | 0 | 0 | 0 |
| `func_8009DE74` | `play_voice_random_pitch` | 596 | 0 | 0 | 0 |
| `func_8009DEC0` | `play_voice_random` | 2036 | 0 | 0 | 0 |
| `func_8009DF18` | `play_voice_with_volume` | 780 | 0 | 0 | 0 |
| `func_8009DF58` | `play_effect` | 556 | 0 | 0 | 0 |
| `func_8009DFD4` | `play_effect_random` | 2036 | 0 | 0 | 0 |
| `func_8009E02C` | `play_death_cry_full` | 500 | 0 | 0 | 0 |
| `func_8009E058` | `play_death_cry_low` | 500 | 0 | 0 | 0 |
| `func_8009E084` | `play_death_cry` | 500 | 0 | 0 | 0 |
| `func_8009E0B8` | `stop_step_source` | 500 | 0 | 0 | 0 |
| `func_8009E0DC` | `stop_voice` | 500 | 0 | 0 | 0 |
| `func_8009E100` | `stop_effect_source` | 500 | 0 | 0 | 0 |
| `bacough_entrypoint_2` | `Player::free_cough` | 4000 | 0 | 0 | 0 |
| `bacough_entrypoint_3` | `Player::init_cough` | 4000 | 0 | 0 | 0 |
| `bashake_entrypoint_1` | `impact_shake_quiet` | 430 | 0 | 0 | 0 |
| `func_8009D4A8` | `play_script_at_player` | 504 | 0 | 0 | 0 |
| `func_8009D9D4` | `play_step_sound` | 500 | 0 | 0 | 0 |
| `func_8009DA40` | `play_step_sound` | 500 | 0 | 0 | 0 |
| `bacough_entrypoint_5` | `update_cough` | 4000 | 0 | 0 | 0 |
| `baalarm_new` | `new_alarm` | 500 | 0 | 0 | 0 |
| `baalarm_free` | `free_alarm` | 500 | 0 | 0 | 0 |
| `baalarm_entrypoint_3` | `alarm_beep` | 756 | 0 | 0 | 0 |
| `baalarm_entrypoint_3` | `alarm_beep` | 756 | 0 | 0 | 0 |
| `baalarm_entrypoint_3` | `alarm_beep` | 756 | 0 | 0 | 0 |

Traps: none (the narrowed domains below keep the cases inside the tables). Undefined results: none.

### Deviations from the plan

- Names: `alarm_beep` (the plan's), `Player::free_cough`, `Player::init_cough`, `update_cough`, `impact_shake_quiet` as the plan has them; `set_policy` and `play_on_step_source` are private.
- `play_step_sound(world, player, second_list)` is bound by the new narrow trait `StepSoundWorld`: the two step lists are `_badata_entrypoint_17` and `_19` of `g3/form_data` (layer L9, later than this file); the adapter stubs the two overlay originals (answer of the coordinator, 2026-11-30). No deferred entry.
- The original passes the step source's `sound`, `pitch` and `volume` of the list's getter through three out-parameters and returns whether more entries follow: `StepSound { sound, pitch, volume, more }`.
- The stop callback is registered by `SoundSourceServices::set_slide_loop_stop_callback(source, slot)` (`func_800C3394`: id, the callback's address, the slot read at +0x184 of the player's state).
- `start_source` takes `Option<SourceId>` and `SoundScriptRef` as the plan's Q-4c5-13 answer; the table's script (`D_80119210`, an address in the original) is a field of `SoundTables`, the adapter maps one reference value to the address.
- The cough's per-frame update takes the delta from the frame time (`func_800D9078`), the noticing from `Noticeability`.

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| all of `core2/1E76CC0.c` | asm only (every function is `GLOBAL_ASM` in the decomp) | Read from the build's code with `objdump`: offsets (+0x00 step, +1 loop, +2 voice, +3 effect, +4 spare, +8 step cycle, +0xC step index, +0x10 cleared, +0x14 loop pitch, +0x18 hop cycle, +0x1C positional), tables `D_80119200` (four `i16`), `D_80119208` (three), `D_80119210` (the setup script), constants (volumes 22000, 25000, 32767, 18000, 14000; pitches 0.8, 1.0, 1.117). |
| `bashake_entrypoint_1` | asm only | `func_8009C128`, then `func_800E1610(0, strength row 0, duration row 0, &position)`; no rumble. |
| `overlays/ba/alarm.c`, `cough.c` | C | The C of the plan's reading; the cough's draws in the order `func_800DC0C0` then `func_800DC178`; the chances `func_800DC298(0.1)` then `(0.4)`. |

### Glitch candidates and narrowed domains

- `on_slide_loop_end`: an empty slot panics ("player slot N holds no player"); the specification's slots are 0 to 3 in use. DEVIATIONS row.
- `play_hop_cycle`: a cycle outside 0 to 2 panics ("play_hop_cycle: the hop cycle N is beside the table"); the specification draws 0 to 2. DEVIATIONS row.
- `play_step_cycle`: a cycle outside 0 to 3 panics ("play_step_cycle: the step cycle N is beside the table"); the specification draws 0 to 3. DEVIATIONS row.
- `impact_shake_quiet`: as `impact_shake` (strength 0 to 4, duration 0 to 5; the shared panics). DEVIATIONS row.
- `start_source` and `play_script_at_player`: the script word is 0 to 65534 in the specification (the adapter maps 0xFFFF to the table's address).
- The step index of the lists is 0 to 6 in the specification (the original passes it on as it is).

### Declarations added or missing

New narrow traits in `effects/sounds.rs`: `SoundSourceServices` (`func_800C3394`, `func_800C3CE8`, `func_800C3D78`, `func_800C39A0`, `func_800C4AF0`) and `StepSoundWorld` (`_badata_entrypoint_17`, `_19`) with `StepSound`; `AlarmBounds` in `timer_alarm.rs`. Unit tests: two trivial ones (no test world exists for the sound services; the behaviour is covered by the oracle).

### For later plans

`g3/form_data`'s rest must implement `StepSoundWorld` with its `step_sound` (F10: the first and the second step list of the transformation's data, `_badata_entrypoint_17` and `_19`); until then the adapters stub the two originals.

### Helpers

None: the one new module, `actors_player_sounds_rest`, is an adapter (`pub const SPEC` and `SPECS`); the oracle test reaches it through `actors_player_sounds::candidate`.

### Gate and oracle runs

Oracle: 3 runs (the third over `bacough_entrypoint_5` alone with 4000 cases after the mutation round showed the update's thresholds thinly covered; the first over all 34 new entries: 7 originals red, the causes were the script sentinel colliding with the specification's range, two missing `allow` entries for `func_8009C128`/`func_800EE7F8` in the step entries, `func_800F1574`/`func_800D91B8` in the cough update, and the adapter reading the state block the alarm does not have; the second over those 7 originals green). Gate: one final run after the last edit (its result goes to the coordinator).
