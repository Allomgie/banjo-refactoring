# Port report: `actors::player` eggs — wave 4c step K0-F

Closes the 23 functions K0-c deferred in `abilities/eggs` (plans `g6/eggs`, `g6/egg_kinds`): declarations, a runner actor with typed local data, oracle entries, mutation check.

## Types and the actor

| Item | Declared in | Plan row |
|---|---|---|
| `EggState`, `EggSprite`, `HomingMode`, `EggFlags`, `Homing` (stand-in) | `abilities/eggs/common.rs` | g6/eggs T1–T5, T22 |
| `KindStates`, `EggActorBounds` (blanket impl) | `abilities/eggs/common.rs` | g6/eggs §3, §4 |
| `EggServices` (9 methods, D-4b-5/D-4c-6) | `abilities/eggs/common.rs` | — |
| Runner actor `EggWorld` (typed `EggState` + `Motion` per actor) | `port_tests/src/actors_player_egg_support.rs` (helper, no registry entry) | — |

## Functions (23 of 23 oracle-green, 0 mismatches)

- gc/egg.c: `gcegg_entrypoint_6` → `types::egg_available`, `_7` → `types::egg_hit_kind` (spec `egg_types.toml`, 402–410 cases).
- su/egg.c (9 entrypoints + `func_8080000C`, `func_80800064`) → `common.rs` (spec `egg_library.toml`, 300 cases each, 305–354 for the u8 stores).
- su/eggmove.c (7 entrypoints + `func_80800000`, `func_80800108`) → `motion.rs` (spec `egg_motion.toml`, 300 cases).
- `func_808007DC_cheggclockwork` → `clockwork::start_history` (spec `egg_clockwork.toml`, 208 cases run).

Traps and fixes: `f32[3]`/`u32[3]` inputs are arrays, logged pointers must be layout objects (`Colour*`, `Point*`); `partner` made `ptr`; `func_8001B668` returns `i16`; `next_position` input `pos` ranged (denormals from random bits trip a float trap in the original); player-sense and frame time modelled as global state words (`allow` of the pure boot helpers); the `func_8010D930` script pointer is overlay data and is not logged (the `i20` relocation sweep compared it).

## Deviations from the plan

- `EggActorBounds` is narrower than the plan's list (no Collision/Combat/Lights/Sfx/WorldOptions/Clock/PlayerStates worlds): only what the 23 functions call.
- `clip_launch` is bound by `CollisionWorld` alone.
- Private plan functions are `pub` for the adapter; `suegg_entrypoint_15` kept as a no-op (`on_remove_end`); `next_position` takes the position as parameter.
- `Homing` is a stand-in in `eggs::common` (catalogue entry under `combat::homing`, origin 4d T22).
- Existing `EggLifecycleFlags` / `EggPendingFlags` / `EggInstanceState` entries are partial views of `EggState`; the coordinator may fold them in as aliases.
- `gcegg_7`: the existing `AbilitiesWorld::egg_hit_kind` trait method coexists with the free function.

## C lookups

`overlays/su/egg.c`, `su/eggmove.c`, `ch/egg/clockwork.c`: argument types of the K&R entrypoints and the order of state-stub calls ([D] register leaks).

## Glitch candidates and narrowed domains

- Sprite with 0 frames: the original divides by zero in fmod; port panics "egg sprite: no frames".
- Actor without marker / marker without prop: panics "eggs: the actor has no marker" / "eggs: the marker has no prop".
- Kind beyond the table (`gcegg_6/_7`): "egg types: kind beyond the table", DEVIATIONS row in `integration/deviations.md`.
- No DEVIATIONS row for the zero-frame panic (per plan).

## Declarations added

The nine `EggServices` methods (`lights_in_map`, `new_light`, `place_light`, `colour_light`, `size_light`, `sphere_visible`, `play_pooled_sound`, `sprite_frame_count`, `pane_zoom_of`), grep of main first (D-4b-5).

## Deferred entries closed

The 23 functions in `integration/deferred.toml` (remove fragment). The `check_mapping.py deferred` check stays red until the coordinator applies it.

## Unit tests

20 in `abilities::eggs` (common, motion, clockwork) on a shared in-crate test world. Four boundary tests (age 0.6, height 100, distance 70) were added after mutation round 1: the oracle's random inputs never hit those edges.

## Gate and oracle runs

Oracle: egg_overlays 4 red runs, then green (≈6 runs with re-runs after spec edits); egg_types green. Gate: run 1 red on the i20 sweep (fixed) and the expected deferred check. fmt, clippy (both repos), doc clean. No rustc ICE.

## Mutation

Round 1 (ticket w2-0001, 65 mutants): 60 caught, 5 survived. k0f-18, -19, -21, -22 (edges of `near_collect_point`) are now caught by unit tests (round 2, `--only`). k0f-15 (`truncate_to_i32(step) % frames` instead of `truncate_to_i32(time) % frames`) is equivalent: `time = fmod(step, frames)`, and `trunc(x) % n == trunc(fmod(x, n))` for every finite x; the two differ only where the i32 conversion of a huge step saturates, outside any play.
