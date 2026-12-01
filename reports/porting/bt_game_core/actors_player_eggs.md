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

## Wave 4c step K1a

Five of the six functions of the plan are ported; `func_8080012C_sueggmove` (the egg's step, C31) is left for a follow-up porter (see below). Ported: `settled` (`suegg_entrypoint_13`), `release_light` (`suegg_entrypoint_2`), `remove` (`suegg_entrypoint_4`) in `eggs/common.rs`; `init_motion` (`sueggmove_entrypoint_4`) in `eggs/motion.rs`; `egg_sparkle` (`sueggmisc_entrypoint_2`) in `eggs/common.rs`. New declarations: the traits `EggLightExit` (`free_light`, `fade_light`), `EggBurstWorld` (`spawn_egg_burst`) and `EggSparkleWorld` (`spawn_egg_sparkle`), the variant `EggSound::Removal`. Specifications: `egg_library.toml` (overlays `suegg`, `sueggmove`, `gcegg`; the egg table as state 2; the actor layout gains scale, lifecycle, ids, territory), `egg_motion.toml` (the actor's anchor at +0x18), `egg_sparkle.toml` (new); adapter `actors_player_egg_overlays.rs` and `actors_player_egg_support.rs` extended (`EggWorld` implements the three new traits and `MusicWorld`; new macro `k1a_music_world_sparkle`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `suegg_entrypoint_13` | `settled` | 300 | 0 | 0 |
| `suegg_entrypoint_2` | `release_light` | 300 | 0 | 0 |
| `suegg_entrypoint_4` | `remove` | 302 | 0 | 0 |
| `sueggmove_entrypoint_4` | `init_motion` | 300 | 0 | 0 |
| `sueggmisc_entrypoint_2` | `egg_sparkle` | 303 | 0 | 0 |
| `func_8080012C_sueggmove` | (not ported) | - | - | - |

### Deviations from the plan

- The light release, the removal burst and the sparkle are methods of new traits (`EggLightExit`, `EggBurstWorld`, `EggSparkleWorld`), not new required methods of `EggServices`: it has other implementors and the plan's `release_light`/`remove` need services the other functions do not (mapping: types.toml fragment).
- `release_light` calls the light fader for its effect only; the original stores the fader's handle in the egg block and clears it at once (a dead store): the port keeps no handle.
- `remove` marks the actor for deletion inside the "not already pending" branch, as the C does (the plan's table reads as if it were outside it). The sound's script (`D_80800E54_suegg`) is the variant `EggSound::Removal`; the oracle does not compare it (it is the fourth argument the specification does not log).
- `egg_sparkle` takes the kind and reads the table of `Players::egg_types`; it is bounded `PlayersState + EggSparkleWorld + MusicWorld`.
- Stub-call counts: the original asks `func_80100094` again inside the nested `contact` and `set_moving`; the adapter makes the same extra request so the two call logs agree. The mark for deletion (`func_800FFAB0`) is stubbed and logged by the adapter after the port ran, because the port marks the framework's array.

### C lookups

`suegg_entrypoint_2`, `_4`, `_13`, `sueggmove_entrypoint_4`, `sueggmisc_entrypoint_2` and `func_8080012C_sueggmove` (read for the plan; the step is not ported).

### Glitch candidates and narrowed domains

The kind of `egg_sparkle` is drawn 0 to 7 (a kind beyond the table reads beside it; the port panics as `EggTypes::row`). The egg table's actor ids are drawn 0 to 9 and the actor's id word 0 to 0x1400 (plus specials) so that rows match. The age of `settled` has 2.8 and 3.5 as special values.

### Left for a follow-up porter

`func_8080012C_sueggmove` (`step`): it needs `CollisionState` and `CollisionWorld` in the egg world (the marker-hit hook, `segment_hit_with_margin` with a stubbed triangle whose surface word is read at +8), the hook's function pointer as a stub argument, and the logging of `func_800EA600`/`func_800EA614`; the adapter's `EggWorld` has no collision state yet.

### Declarations added or missing

`EggLightExit`, `EggBurstWorld`, `EggSparkleWorld`, `EggSound::Removal`, none.

## Wave 4c step K1b

Plan `g6/eggs`: 10 functions (`update_motion` with `step`, `remove_if_player_out`, `finish`, `first_update`, `player_in_path`, `hit_test`, `hit_test_as`, `spawn_egg`, `update`, `collect`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `sueggmove_entrypoint_9` | `update_motion` | 400 | 0 | 0 | 0 |
| `func_80800DC0_suegg` | `remove_if_player_out` | 403 | 0 | 0 | 0 |
| `suegg_entrypoint_3` | `finish` | 400 | 0 | 0 | 0 |
| `suegg_entrypoint_5` | `first_update` | 400 | 0 | 0 | 0 |
| `func_80800390_suegg` | `player_in_path` | 400 | 0 | 0 | 0 |
| `suegg_entrypoint_8` | `hit_test` | 400 | 0 | 0 | 0 |
| `suegg_entrypoint_9` | `hit_test_as` | 402 | 0 | 0 | 0 |
| `suegg_entrypoint_11` | `spawn_egg` | 409 | 0 | 0 | 0 |
| `suegg_entrypoint_16` | `update` | 400 | 0 | 0 | 0 |
| `sueggmisc_entrypoint_1` | `collect` | 400 | 0 | 0 | 0 |

### Deviations from the plan

The `state+0x10` write of -9000 is not modelled in the port (the adapter replicates it). `step` is the closed K1a deferral, covered through `update_motion`. `player_in_path` asks `slot_count` on every loop turn (faithful). `spawn_egg` goes through the new `EggSpawnWorld::spawn_egg_actor` (`func_80108474`; the real world: `spawn_at_point(world, id, at, 0)`) and the trait method `has_flag_17`. `func_800F1988` zeroes its outputs.

### C lookups

None.

### Glitch candidates and narrowed domains

`spawn_egg` panics `eggs: no actor for the egg`. `collect` runs on a separate spec with fixed row ids (`actor_id` 1) and the marker prop layout.

### Declarations added or missing

`EggHomingWorld`, `EggPathWorld`, `EggSweepWorld`, `EggSpawnWorld`, `EggHitBounds`, `MarkerPacked::set_touches_triggers`.

## Wave 4c rest of g6/eggs

The rest of the plan `g6/eggs`: 10 functions (840 bytes) of `overlays/su/egg.c`, `eggmisc.c` and `eggmove.c`; everything else of the plan, and all of `overlays/gc/egg.c`, was on main already. After this unit every function of the four TUs is on main or dropped (alias grep). The functions are in `eggs::common` and `eggs::motion`; the specification is `egg_rest.toml` (the `overlays` form, the table address depends on the load address), the adapter `actors_player_egg_rest`.

### Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps | Undefined | Mismatches | Fix |
|---|---|---|---|---|---|---|
| `suegg_entrypoint_0` | `hit_handlers` | 300 | 0 | 0 | 0 | the table's address is the build's symbol, not a constant |
| `suegg_entrypoint_6` | `egg_impact` | 300 | 0 | 0 | 0 | – |
| `suegg_entrypoint_7` | `egg_owner` | 300 | 0 | 0 | 0 | – |
| `suegg_entrypoint_10` | `on_marker_hit` | 302 | 0 | 0 | 0 | – |
| `suegg_entrypoint_17` | `on_message` | 321 | 0 | 0 | 0 | allow list (`func_8010A610`), the marker's prop in the layout |
| `suegg_entrypoint_19` | `last_move` | 300 | 0 | 0 | 0 | – |
| `sueggmisc_entrypoint_0` | `is_egg` | 300 | 0 | 0 | 0 | – |
| `sueggmisc_entrypoint_3` | `disable_homing_eggs` | 300 | 0 | 0 | 0 | – |
| `sueggmove_entrypoint_1` | `egg_hit_marker` | 300 | 0 | 0 | 0 | the result is a pointer value |
| `sueggmove_entrypoint_2` | `egg_surface` | 300 | 0 | 0 | 0 | – |

### Deviations from the plan

- The plan's "added to `AbilitiesWorld`" methods (`egg_owner`, `egg_impact`, `is_egg`) are not added: the interface already declares them (`actors/player/abilities.rs`), and the world's implementation forwards to the library functions `egg_owner`, `egg_impact` and `is_egg`. No method was added to a widely implemented trait.
- `hit_handlers<W>() -> MarkerHandlers<W>` sets the hit hook only (`on_marker_hit`), as the original table's fourth word; the other four hooks are `None`. The original hands out the table's address; the adapter checks the table's shape and answers the build's address of `D_80800E40_suegg`.
- `on_marker_hit` needs the hit table's health counter and damage: a new narrow trait `EggHitTable` (`_glhittableDll_entrypoint_6` and `_9`), not `ContactWorld`, which is wide. The later implementation for the real world forwards to the combat module, like `ContactWorld::hit_health_counter` and `hit_damage`.
- `on_message` takes the message's player as a `PlayerSlot` and answers a `bool`; the descriptors' `MessageHook` has an `i32` argument and an `i32` result, so the descriptor entry is a one-line wrapper where the kinds' descriptors are built.
- `egg_impact` reads the kind from the marker's ten kind bits through `EggTypes::kind_of_marker_id`, the owner as the halfword it is (a value outside `i16` is unreachable and panics with the message "an egg's owner is a halfword").

### C lookups

The `[D]` rows of the plan were checked in the assembly of the original (`mips-linux-gnu-objdump` of the oracle build): `suegg_entrypoint_6`, `_7`, `_10`, `_17`, `_19`, `sueggmisc_entrypoint_0` and `_3`, `sueggmove_entrypoint_1` and `_2` (9 functions) and the handler table's getter `suegg_entrypoint_0`. Findings: `_6` and `_7` take the marker in the register without a new argument (`func_80106790` gets the caller's `a0`); `_10` tests the health counter and then the damage and sets the finished bit (the original has no `return`); `_17` answers 1 for five messages and 0 for the others; `_19` copies the vector at +0x18 of the actor (the last move); `sueggmisc_entrypoint_3` ends without a result; the two `sueggmove` getters read +0x3C of the actor and +0x34 of the egg block.

### Glitch candidates and narrowed domains

None. The marker's kind word and the table's marker ids have special values at the egg kinds, so that the cases reach the table search, the always-egg kinds and the descriptor comparison; the hit table's two answers are drawn as bits.

### Declarations added or missing

`EggHitTable` (eggs::common). `EggWorld` of the adapters implements it through the stubs of the hit table, and its `set_progress_flag` now logs `func_800DA544` (the support module of the egg adapters).

### Gate and oracle runs

Oracle runs: 3 (the first two with the allow list, the layout and the address fixes above). The gate runs (`gate_full.sh 5 --no-stamp`) are counted in the final report to the coordinator.
