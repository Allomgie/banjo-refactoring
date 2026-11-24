# Port report: `actors::player` — plan `g6/eggs` (wave 4c step K0-c)

Worker w2. Status: **ported (6 of 28)**. Functions of this step: 28.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `gcegg_entrypoint_0` | `EggTypes::kind_of_marker_id` | 410 | – | 0 | – |
| `gcegg_entrypoint_1` | `EggTypes::kind_of_actor_id` | 410 | – | 0 | – |
| `gcegg_entrypoint_2` | `EggTypes::selection_sound` | 402 | – | 0 | – |
| `gcegg_entrypoint_3` | `EggTypes::jingle` | 402 | – | 0 | – |
| `gcegg_entrypoint_4` | `EggTypes::sparkle_colour` | 402 | – | 0 | – |
| `gcegg_entrypoint_5` | `EggTypes::item` | 402 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `gcegg_entrypoint_6, gcegg_entrypoint_7` | `egg_available`, `egg_hit_kind` | the service bound (`ability_learned`, `in_multiplayer`) and a test world for it |
| `suegg_entrypoint_1, _12, _14, _15, _18, _20, _21, _22, _23, func_8080000C_suegg, func_80800064_suegg (11)` | plan F1 to F19 (the egg actor's state, light, sprite clock, tests) | `EggState`, `EggActorBounds`, `KindStates`, a typed egg actor |
| `sueggmove_entrypoint_0, _3, _5, _6, _7, _8, _10, func_80800000_sueggmove, func_80800108_sueggmove (9)` | plan F24 to F33 (the egg's motion) | `EggState`, `EggActorBounds`, `KindStates`, a typed egg actor |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- Only the table lookups are ported (`gcegg_entrypoint_0` to `_5`, plan F35, F36). `EggTypes::row(kind)` is the public helper of F36 with the panic of N-1.
- 22 functions are deferred (see the table): the plan expects `EggState` (block 0 of every egg actor, T1), `EggActorBounds` and `KindStates` as declarations and none exists on main; the actor's local data is raw bytes and no oracle test can build an actor with a typed block. I did not invent them (brief: a missing declaration other than a service method stops at that function). `egg_available` and `egg_hit_kind` also need a bound the plan names without declaring (F37, F38).
- The table is a state block of eight 14-byte rows at `D_80800200_gcegg` (the overlay's data, two C arrays that follow each other).

## C lookups

`overlays/gc/egg.c` (the six lookups and `_6`, `_7`) and the first lines of `overlays/su/egg.c` to classify the actor functions.

## Glitch candidates and narrowed domains

`gcegg_entrypoint_2` to `_5`: the field reads index the eight-row table with the kind and no test; a kind beyond reads beside the table. The port panics with "egg types: kind beyond the table" (plan N-1; DEVIATIONS row, unit test). The oracle draws the kind 0 to 7. The searches compare the `int` id with the records' halfwords, so ids outside the halfword range match nothing (drawn: ±32768, 0x10001, the `i32` ends).

## Declarations added or missing

Missing (the reason for the 22 deferred functions): `EggState`, `Homing`, `KindStates`, `EggActorBounds` (plan g6/eggs §3, §4) and a typed per-actor data block; `ProgressWorld`/`SessionWorld` bound for `egg_available`, `egg_hit_kind`.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Step K0-F: deferred functions closed

The 22 deferred functions (and `gcegg_entrypoint_6`/`_7` of egg_kinds) are ported in step K0-F: `EggState`, `KindStates`, `EggActorBounds` declared; see `actors_player_k0f_4c.md`. Oracle-green, 0 mismatches.
