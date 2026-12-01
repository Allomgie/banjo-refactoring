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

## Wave 4c rest

Plan `g6/shoes` (layer L7), worker w2 (session W4_P02), main 2e006c8. 54 functions: `shoes.c` 22, `shoessuck.c` 6, `hold.c` 4, `kaztorpedo.c` 7, `flameline.c` 8, `flamethrower.c` 7. The five size functions (`*_entrypoint_0`, 8 bytes each) are dropped (D-20). 9 further aliases were already on main (`bashoes_entrypoint_1`, `_12`, `bahold_entrypoint_4` to `_6`, `func_80800008_bahold`, `func_80800088_bahold`, `func_808000E0_bahold`, `bakaztorpedo_entrypoint_3`).

### Files and fragments

- Port: `crates/bt-game-core/src/actors/player/abilities/shoes.rs` (level-1 methods, lifecycle, update, puffs, wall walk), `carry.rs` (`init_carry`, `free_carry`, `update_carry`, `Carry::set_offsets`), `talon_torpedo.rs` (level-1 methods, `leave_`, `enter_`, `update_talon_torpedo`), `flamethrower.rs` (`FlameWorld`, the beam's setters and helpers, the flamethrower's functions).
- Specifications (`verification/specs/bt_game_core/actors/player/`): new `shoes_worn.toml`, `shoes_puffs.toml`, `shoes_suck.toml`, `shoes_carry_life.toml`, `shoes_torpedo_life.toml`, `shoes_flame.toml`; extended `shoes.toml` and `shoes_torpedo.toml`.
- Adapters (`mips-runner/port_tests/src/`): `actors_player_shoes.rs` extended (11 specifications in `SPECS`), new helpers `actors_player_shoes_rest.rs` and `actors_player_shoes_world.rs`.
- Fragments (`integration/`): `lib_rs.txt` (the two helper modules), `mapping.toml` (six TUs, `status = "ported"`), `deviations.md` (two rows), `deviations_sec5.md` (six B-10 rows). No `deferred.toml`, `types.toml` or `decomp_notes.md`.
- Gate commands: `source ./env.sh && bash claude-workspace/workers/oracle.sh run actors_player_shoes`, `bash claude-workspace/workers/gate_full.sh 2 --no-stamp`, `cargo clippy -p bt_game_core --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`, `python3 tools/lint_port.py`, `python3 tools/check_mapping.py tree|coverage`, `python3 tools/spec_skeleton.py --check`.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bashoes_entrypoint_2` | `Shoes::clamber_kind` | 200 | 0 | 0 |
| `bashoes_entrypoint_3` | `free_shoes` | 600 | 0 | 0 |
| `bashoes_entrypoint_4` | `init_shoes` | 600 | 0 | 0 |
| `bashoes_entrypoint_5` | `Shoes::set_alarm_muted` | 204 | 0 | 0 |
| `bashoes_entrypoint_6` (+ `func_80800020`, `_D4`, `_128`) | `set_shoes` | 607 | 0 | 0 |
| `bashoes_entrypoint_7` | `Shoes::set_on_change` | 202 | 0 | 0 |
| `bashoes_entrypoint_8` | `Shoes::set_on_update` | 202 | 0 | 0 |
| `bashoes_entrypoint_9` | `Shoes::has_grip` | 200 | 0 | 0 |
| `bashoes_entrypoint_10` | `Shoes::set_grip` | 211 | 0 | 0 |
| `bashoes_entrypoint_11` | `Shoes::set_clamber_kind` | 204 | 0 | 0 |
| `bashoes_entrypoint_13` (+ `func_80800180`) | `update_shoes` | 600 | 0 | 0 |
| `bashoes_entrypoint_14` | `leave_shoes_state` | 600 | 0 | 0 |
| `bashoes_entrypoint_15` | `enter_shoes_state` | 600 | 0 | 0 |
| `bashoes_entrypoint_16` | `spring_puff_small` | 400 | 0 | 0 |
| `bashoes_entrypoint_17` | `spring_puff_large` | 400 | 0 | 0 |
| `bashoes_entrypoint_18` | `left_foot_puff` | 400 | 0 | 0 |
| `bashoes_entrypoint_19` | `right_foot_puff` | 400 | 0 | 0 |
| `bashoes_entrypoint_20` | `turbo_dust` | 400 | 0 | 0 |
| `bashoessuck_entrypoint_0` | `wall_normal` | 608 | 0 | 0 |
| `bashoessuck_entrypoint_1` | `clamber_exit_point` | 600 | 0 | 0 |
| `bashoessuck_entrypoint_2` | `leave_wall_walk` | 600 | 0 | 0 |
| `bashoessuck_entrypoint_3` | `enter_wall_walk` | 600 | 0 | 0 |
| `bashoessuck_entrypoint_4` | `update_wall_walk` | 600 | 2 | 0 |
| `bashoessuck_entrypoint_5` | `attach_to_clamber` | 600 | 1 | 0 |
| `bahold_entrypoint_1` | `init_carry` | 500 | 0 | 0 |
| `bahold_entrypoint_2` | `free_carry` | 500 | 0 | 0 |
| `bahold_entrypoint_3` | `update_carry` | 500 | 0 | 0 |
| `bahold_entrypoint_7` | `Carry::set_offsets` | 590 | 0 | 0 |
| `bakaztorpedo_entrypoint_1` | `TalonTorpedo::time_left` | 100 | 0 | 0 |
| `bakaztorpedo_entrypoint_2` | `leave_talon_torpedo` | 600 | 0 | 0 |
| `bakaztorpedo_entrypoint_4` | `enter_talon_torpedo` | 600 | 0 | 0 |
| `bakaztorpedo_entrypoint_5` | `TalonTorpedo::set_bend_targets` | 181 | 0 | 0 |
| `bakaztorpedo_entrypoint_6` | `TalonTorpedo::set_mode` | 106 | 0 | 0 |
| `bakaztorpedo_entrypoint_7` | `TalonTorpedo::set_spin_rate` | 109 | 0 | 0 |
| `bakaztorpedo_entrypoint_8` | `update_talon_torpedo` | 600 | 0 | 0 |
| `baflameline_entrypoint_1` | `flame_burst` | 500 | 0 | 0 |
| `baflameline_entrypoint_2` | `free_beam` | 500 | 0 | 0 |
| `baflameline_entrypoint_3` | `set_up_beam` | 500 | 0 | 0 |
| `baflameline_entrypoint_4` | `FlameBeam::set_origin` | 508 | 0 | 0 |
| `baflameline_entrypoint_5` | `FlameBeam::set_direction` | 503 | 0 | 0 |
| `baflameline_entrypoint_6` | `FlameBeam::set_length` | 506 | 0 | 0 |
| `baflameline_entrypoint_7` | `update_beam` | 500 | 0 | 0 |
| `func_80800184_baflameline` | `flame_sprite` | 500 | 0 | 0 |
| `func_80800008_baflamethrower` | `feed_beam` | 500 | 0 | 0 |
| `func_80800088_baflamethrower` | `set_flame_mode` | 504 | 0 | 0 |
| `baflamethrower_entrypoint_1` | `stop_flamethrower` | 500 | 0 | 0 |
| `baflamethrower_entrypoint_2` | `start_flamethrower` | 502 | 0 | 0 |
| `baflamethrower_entrypoint_3` | `fire_flamethrower` | 500 | 0 | 0 |
| `baflamethrower_entrypoint_4` | `end_flamethrower` | 500 | 0 | 0 |
| `baflamethrower_entrypoint_5` | `update_flamethrower` | 500 | 0 | 0 |

(Oracle run w2-o0007: 58 entry lines, 0 mismatches, 0 undefined.)

### Mutation

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`: comparisons, logical operators, negations and numeric literals of the new functions, at most 8 per function, each with the oracle entries of its function as target).

| Ticket | Mutants | Result |
|---|---|---|
| w2-0001 (first full job, source hash 50264a9e0dc5) | 170 | 99 caught, 55 survived, 16 build-error; void: the generator mutated test modules, trait declarations and signatures, and gave the helpers of `set_shoes` the original names that are no entries of the specification |
| w2-0002 (corrected full job, 83e55318b0fd) | 131 | 114 caught, 15 survived, 2 build-error (signature of `update_carry`, mis-attributed to `free_carry`) |
| w2-0003 (survivors only, 990d189f729f) | 9 | 3 caught (`update_carry`'s `!kept`, two `wall_angles` line 661), 6 survived |

The generator was corrected a third time after w2-0002 (function ranges); the specification of `update_wall_walk` got the boundary values 0.98999, 0.99 and 0.995 for the wall's normal.

Survivors, judged:

- `puff_run_script` and `puff_burst` (blanket impl of `PuffWorld` over the wide traits): the oracle's world implements the narrow trait itself, the forwarding is not reached by any entry; two lines of forwarding.
- `wall_angles` lines 658 and 659 (`normal.y > 0.99` and its zero result): equivalent in the game, dead code that the port keeps: the normal comes from `wall_normal`, which returns a wall (y below 0.8) or reports none, so the branch is never taken (original `shoessuck.c` `bashoessuck_entrypoint_4`, `if (bashoessuck_entrypoint_0(...))` before the test).
- `wall_angles` line 661 (the up vector's component scaled): `sine_between` normalises, the scale does not show.
- `attach_to_clamber` lines 761 and 767 (`<` and `>` boundaries of 42 units and 45 degrees): exact equality of a float that the oracle's draws do not produce; line 766 (`unwrap_or(0.0)` of the yaw): the case needs the two points equal.
- `right_foot_puff` line 827 (point 10 as 11): `foot_puff` takes every index but 9 as the right foot.
- `drain_rate` (`2 | 3` as `3 | 3`): equivalent; `drain` (`<=` as `<` at the warning time): exact equality of a float.

source hash of the result = source hash of the final tree: yes (ticket w2-0004, the survivors again on the final tree, source hash 6f7a77fba6ba; same 3 caught and 6 survived as w2-0003).

### Findings

- Random words of the player block that no layout declares look like object references to the adapter; the new adapters follow only the pointer fields the specification's `PlayerState` declares (`Words::player_pointers`).
- A caller's `f32[3]` buffer that the original hands on to a callee (`bashoessuck_entrypoint_1`, `_5`, `func_80800184_baflameline`) is a `PointBlock*` input in the specification; as an array the pointer is not comparable with the port's.
- `allow` takes only sized symbols of the ELF: a label such as `func_800136E4` inside `func_800136D0` is "not found". The new specifications carry the vector-math range as `allow` (`func_800EE7F8` to `func_800F2200`, `func_80013600` to `func_80013C00`, `func_800D8F50` to `func_800D9200`, `sqrtf`, `mlAbsF`).
- `bashoessuck_entrypoint_5` reuses its argument as scratch (the first path point is written into it); the port works on a copy and the adapter writes the stub's point into the buffer, as the caller never reads it (plan §7).

### Decisions to check

- The world's side of each function is a narrow trait (`ShoesWorld`, `ZoneMusic`, `PuffWorld`, `ClamberWorld`, `TorpedoWorld`, `FlameWorld`), not the plan's wide bounds; blanket impls forward to the wide traits where one exists.
- `flame_ray` is a method of `FlameWorld`, not of `PlayerStatesWorld`.
- The ROM tables (particle records, the eight wall probes, the clamber markers' ids) stay behind `ShoesScripts` and `ClamberWorld`; the specifications draw them as case data.
- The clamber path is `ClamberSpline(u32)`, one method per original call (`clamber_spline` = `func_800D7520`, `nearest_path_parameter`, `clamber_path_position`).

### Open questions

None.

### Helpers

Modules of `port_tests/src` without `pub const SPEC: `: `actors_player_shoes_rest` (the load and save of the port's player from the case's blocks, and the dispatch of the new entries), `actors_player_shoes_world` (`ShoesOracle`, the stub-call world of the narrow traits).

### Deviations from the plan

Narrow traits instead of the wide bounds of the plan §5; `flame_ray` in `FlameWorld`; `ZoneMusic` is a new trait (no zone-music service on main); private constants `PlayerFlagId(0x37/0x38)` and `StateTraits(0x80)`; the 4d searches (`GridWorld`'s names) are reached through `ClamberWorld`.

### C lookups

`shoes.c` lines 60 to 330 (constants of the lifecycle), `shoessuck.c` (whole file: stub signatures and the order of the attach's calls). The stub signatures of the torpedo and the flame specifications were taken from the decomp declarations; no lookup of a function body beyond these.

### Glitch candidates and narrowed domains

- `update_flamethrower` before a start: the original calls the null ray function; the port panics with "flamethrower: no ray source" (DEVIATIONS §1 row).
- `update_talon_torpedo` on a model without bone overrides: the original writes through NULL; the port panics with "talon torpedo: the model has no bone overrides" (DEVIATIONS §1 row).
- Narrowed: the flame mode byte is drawn from 0 to 3; the shoes' mode from 0 to 5.
- B-10: the six flame functions that normalise a direction carry `b10` (DEVIATIONS §5 rows).

### Deferred entries closed

None.

### Gate and oracle runs

Oracle runs: 7 (w2-o0001 to w2-o0007; the seventh is green; the gate ran the suite again after the last specification edit). Gate: `gate_full.sh 2 --no-stamp` GREEN in 466 s (532 tests passed).

### Declarations added

`ClamberSpline`, `ZoneMusic`, `ShoesWorld`, `ShoesScripts`, `PuffWorld` (with `puff_main_yaw`), `ClamberWorld`, `TorpedoWorld`, `TorpedoSound`, `FlameWorld` (with `flame_ray`), `FlameBeam::set_origin`, `set_direction`, `set_length`; the public functions listed in the table above.
