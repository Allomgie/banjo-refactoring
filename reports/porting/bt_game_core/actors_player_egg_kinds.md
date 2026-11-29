# Port report: `actors::player` — plan `g6/egg_kinds` (wave 4c step K0-c)

Worker w2. Status: **deferred (0 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

No function of this plan is ported in this step.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_808007DC_cheggclockwork` | `start_history` | `EggState`, `EggActorBounds`, `KindStates`, a typed egg actor |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

None: nothing is ported. `start_history` allocates the clockwork egg's position history in the actor's local data (`Box<[Vec3; 3]>` in the plan) and fills it with the launch point. The actor's typed local data (`EggState` and the kind's own block) is not declared by K0-D (the local data is raw bytes) and no test can build an actor.

## C lookups

`overlays/ch/egg/clockwork.c` `func_808007DC_cheggclockwork`, read to classify (it takes the actor and a point and works on the actor's data).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

Missing: the typed per-actor data and the bound `EggActorBounds` the plan names (plan g6/eggs §3 and §4).

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Step K0-F: `gcegg_entrypoint_6` and `_7`

Ported as `egg_available` and `egg_hit_kind` (`abilities/eggs/types.rs`), oracle entries in `egg_types.toml` (402–410 cases, 0 mismatches). Details in `actors_player_k0f_4c.md`.

## Wave 4c step K1b

Plan `g6/egg_kinds`: 12 launches (`plain::launch` for the normal, fire, ice, golden and grenade egg, `clockwork::launch`, `proximity::launch`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `cheggclockwork_entrypoint_1` | `launch` | 412 | 0 | 0 | 0 |
| `cheggfire_entrypoint_1` | `launch` | 403 | 0 | 0 | 0 |
| `cheggfire_entrypoint_2` | `launch` | 403 | 0 | 0 | 0 |
| `chegggolden_entrypoint_1` | `launch` | 403 | 0 | 0 | 0 |
| `chegggolden_entrypoint_2` | `launch` | 403 | 0 | 0 | 0 |
| `chegggrenade_entrypoint_2` | `launch` | 403 | 0 | 0 | 0 |
| `chegggrenade_entrypoint_3` | `launch` | 403 | 0 | 0 | 0 |
| `cheggice_entrypoint_1` | `launch` | 403 | 0 | 0 | 0 |
| `cheggice_entrypoint_2` | `launch` | 403 | 0 | 0 | 0 |
| `cheggnormal_entrypoint_1` | `launch` | 403 | 0 | 0 | 0 |
| `cheggnormal_entrypoint_2` | `launch` | 403 | 0 | 0 | 0 |
| `cheggproximity_entrypoint_1` | `launch` | 403 | 0 | 0 | 0 |

### Deviations from the plan

The clip result is not written back to the caller's buffer by the port's launch. The plan's direction of `func_8010A570`/`A590` was wrong. `LaunchWay` is declared in `spawn.rs` early (the plan assigns it to another plan).

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`PlainEgg`, `LaunchWay`, `EggLaunchBounds` (`common.rs`).
