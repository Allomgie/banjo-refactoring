## Findings: bt_game_core::actors::player::states::drone (wave 4d, s1/drone_transform, TUs `overlays/bs/drone/xform.c` and `overlays/bs/drone/vanish.c`)

The 30 functions (5804 bytes) of the drone's change of transformation (21) and its vanish (9). The five one-store setters of `xform.c` (`func_808003BC`, `func_808003CC`, `func_808003DC`, `func_80800704`, `func_80800714`) are fields of `DroneMemory` and run for real inside the oracle entries that call them (`enter_phase`, `drone_transform_update`); the other 25 functions have one spec entry each.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_bsdronexform` | `start_emitter` | 2500 | 0 | 0 |
| `func_80800050_bsdronexform` | `aim_sparkles` | 2500 | 0 | 0 |
| `func_808000E4_bsdronexform` | `step_spirals` | 2500 | 0 | 0 |
| `func_808002CC_bsdronexform` | `free_spirals` | 2500 | 0 | 0 |
| `func_80800304_bsdronexform` | `create_spirals` | 2500 | 0 | 0 |
| `func_808003EC_bsdronexform` | `burst_sparkles` | 2500 | 0 | 0 |
| `func_8080051C_bsdronexform` | `run_spirals` | 2500 | 0 | 0 |
| `bsdronexform_entrypoint_0` | `wobble_pose` | 2500 | 0 | 0 |
| `func_8080069C_bsdronexform` | `stop_wobble` | 2500 | 0 | 0 |
| `func_808006BC_bsdronexform` | `start_wobble` | 2500 | 0 | 0 |
| `func_80800724_bsdronexform` | `advance_wobble` | 2500 | 0 | 0 |
| `func_80800758_bsdronexform` | `enter_phase` | 2500 | 0 | 0 |
| `func_80800B5C_bsdronexform` | `timer_progress` | 2500 | 0 | 0 |
| `bsdronexform_entrypoint_1` | `drone_transform_exit` | 2500 | 0 | 0 |
| `bsdronexform_entrypoint_2` | `drone_transform_enter` | 2500 | 0 | 0 |
| `bsdronexform_entrypoint_3` | `drone_transform_update` | 2500 | 0 | 0 |
| `func_80800000_bsdronevanish` | `enter_vanish_phase` | 2500 | 0 | 0 |
| `func_808000CC_bsdronevanish` | `spawn_vanish_sparkles` | 2500 | 0 | 0 |
| `func_8080019C_bsdronevanish` | `start_emitter (vanish's copy)` | 2500 | 0 | 0 |
| `func_808001E4_bsdronevanish` | `free_vanish_emitters` | 2500 | 0 | 0 |
| `func_8080021C_bsdronevanish` | `create_vanish_emitters` | 2500 | 0 | 0 |
| `func_808002A4_bsdronevanish` | `run_vanish_sparkles` | 2500 | 0 | 0 |
| `bsdronevanish_entrypoint_0` | `drone_vanish_enter` | 2500 | 0 | 0 |
| `bsdronevanish_entrypoint_1` | `drone_vanish_update` | 2500 | 0 | 0 |
| `bsdronevanish_entrypoint_2` | `drone_vanish_exit` | 2500 | 0 | 0 |

Plus the two thin hooks `drone_answer_interrupt` and `drone_answer_interrupt_later` (T8, in `states/drone.rs`): no oracle entry (the aliases stay with 4c's functions); unit test with `fn_addr_eq` and a swapped-body mutant each.

### Design

`states/drone.rs` (root file) holds the sparkle part both modes share: `start_emitter` (`func_80800000_bsdronexform`, `func_8080019C_bsdronevanish`), `DroneSparkleScripts` and the trait `DroneSparkleTablesWorld` with one method that returns it (the scripts are ROM tables, given as the case's declared state: no value is in the code), `DroneSparkleServices` (frame time, emitters, the particle script run, the emitter's asset) and the thin interrupt hooks over `DroneInterruptServices`. `drone/transform.rs` and `drone/vanish.rs` hold the modes. `states/memory.rs`: `VanishMemory`, `DroneMemory` (five setters as fields, aliased on the fields), `TransformPhase`, `StateMemory::vanish()`.

The services are narrow traits of the unit (`DroneTransformServices`, `DroneVanishServices`), one method per original callee that has no method on main; the bounds `DroneTransformBounds` and `DroneVanishBounds` stand for the plan's T3 `DroneModesBounds` until the unit drone declares it. The player's timers, flags and the memory blocks are used directly (`world.player(slot)`).

The adapter (`port_tests/src/actors_player_states_drone.rs`) loads the player's flags, timers and memory block from the case, runs the port and writes them back (the memory block is written in place, allocated on the served heap or freed as the port's value says). The enter hooks always allocate a new block, as the original does (it does not free a block the record held), so the adapter does not load the stale block for them. Two tests: `drone_transform_matches_the_original` and `drone_vanish_matches_the_original` (about 95 s together).

### Service methods that duplicate a method on main (the unit drone folds them in)

`player_own_position` (`func_8009C128`, `MovementWorld::player_own_position`), `player_position` (`func_8008FE68`, `PlayerWorld::player_position`), `player_position_of` (`func_800F3BB0`, `PlayerWorld::player_position_of`), `set_modes` (`func_8009FFD8`, `StateMachineWorld::set_modes`), `set_state` (`bs_setState`, `StateMachineWorld::set_state`), `set_physics_mode` (`baphysics_set_type`, `MovementWorld::set_physics_mode`), `set_transformation` (`func_800A3410`, `LifecycleWorld::set_transformation`), `reload_model` (`func_80092778`, `AppearanceWorld::reload_model`), `answer_interrupt` and `answer_interrupt_later` (`func_80099B94`, `func_80099AA8`, `StateMachineWorld`). The same original is also a method of sibling 4d unit traits (not of 4c): `set_collision_mode` (`func_800961AC`), `play_voice` (`func_8009DE38`), `play_voice_with_volume` (`func_8009DF18`), `move_towards_view` (`func_800CA3F4`), `start_shake_at` (`func_800E1610`), `player_view` (`func_800A4C48`), `set_velocity_box` (`func_800BA930`), `set_start_size_range` (`func_800BA7C4`), `spawn_particles` (`func_800BA22C`), `set_model_shown` (`func_80093370`), `stop_music_track_at_zero` (`func_800FCA90`), `fade_music_track` (`func_800FCAE0`), `add_emitter`, `remove_emitter`, `set_emitter_asset`.

Methods only this unit declares (original in brackets): `own_height` (`func_8009C150`), `set_own_height` (`func_8009C118`), `set_emitter_origin` (`func_800BA75C`), `set_screen_tint` (`func_800C59F0`), `set_bone_scale` (`func_800DFF64`), `set_pose_hook` (`func_8008C9D8`), `state_animation` (`_badata_entrypoint_2/3/5`), `play_loop_smooth` (`baanim_playForDuration_loopSmooth`), `clear_velocity` (`func_8009BA9C`), `clear_target_velocity` (`func_8009B94C`), `set_pitch_ideal` (`func_8009BF5C`), `set_roll_ideal` (`baroll_setIdeal`), `transformation` (`func_800A3274`), `wanted_transformation` (`func_800A33F8`), `refill_on_change` (`func_800D5034`), `announce_again` (`func_8009CEE8`), `resting_state` (`_badata_entrypoint_34`), `set_model_alpha` (`func_80092EBC`), `start_music_track` (`func_800FC618`), `run_particle_script` (`func_800BABB8`).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| S1 unit `drone` (declares T3 `DroneModesBounds`, T11 tables) is not on main | `DroneTransformBounds`, `DroneVanishBounds` (narrow bundles of traits on main) and `DroneSparkleTablesWorld` (one method) stand in; the coordinator accepted this | the unit is planned later (L16) | coordinator message 2026-12-10 |
| T8 thin hooks | `drone_answer_interrupt`, `drone_answer_interrupt_later` in `states/drone.rs`, no aliases | the aliases stay with 4c's functions | unit tests, swapped-pointer mutants |
| Services pattern instead of the plan's T3 bundle | see Design | see above | oracle |

### C lookups

`xform.c` and `vanish.c` were read in full. The vanish's copy of the emitter setter declares the asset argument as a pointer; it carries the asset number. `bsdronevanish_entrypoint_1` asks `bs_setState` in every frame (with 0 unless phase 3 ends): the port does the same (`NONE` changes nothing); the oracle found it. The pose hook the wobble installs is the exported entry `_bsdronexform_entrypoint_0` (0x800831B0), not the overlay's address.

### Glitch candidates and narrowed domains

- Narrowed domain 1: `func_80800B5C_bsdronexform`'s timer index is always 0 at every call (the spec fixes `range = [0, 0]`).
- Narrowed domain 2 (B-10): `timer_progress` and `drone_transform_update` carry `b10`: the same subnormal divergence as `remap_clamped` (accepted by the author 2026-11-04); the callers pass code literals. Row in `integration/deviations_sec5.md`.
- `bsdronexform_entrypoint_2` (enter): both variants of the particle script run at the start are reachable in the original only through phase 5, which the enter never enters; the spec's stub is the start variant (`FORCE_START`).
- The enter hooks leak a block the record held (original); not modelled.
- The burst's script order and the vanish's emitter and asset order are verified by the oracle only (no other source).
- Glitch candidates: none found.

### Declarations

`integration/types.toml`: `VanishMemory`, `DroneMemory`, `TransformPhase`, `VanishPhase`, `DroneSparkleScripts`. The mapping fragment sets both TUs to ported. `integration/deviations_sec5.md`: one B-10 row.

### Deferred (what the unit drone replaces or widens)

No entry in `mapping/deferred.toml` for these TUs, so no `deferred.toml` fragment. For the unit drone: `DroneTransformBounds`/`DroneVanishBounds` -> `DroneModesBounds` (T3); `DroneSparkleTablesWorld` -> the part of `StateTablesWorld` (T11) for the sparkle scripts; the methods above that duplicate main's -> fold into the 4c traits; `DroneInterruptServices` -> 4c's answers directly.

### Helpers

None: the adapter module `actors_player_states_drone` has `pub const SPEC`.

### Oracle and gate runs

12 oracle runs (`w2-o0001` to `w2-o0012`); the last passed (2 tests, 25 entries x 2500 cases, 0 mismatches, 94 s). Earlier runs failed on the spec (overlays of both memory modules, trig labels that are not symbols, internal callees in `allow`, `func_800F0E00`), the adapter (hook address, stub objects of the pose hook's player lookup, burst position pointer) and one port difference (the vanish's per-frame `set_state`). Final gate: `gate_full.sh 2 --no-stamp`: GREEN in 1047 s on 24 cores (after two reds on fmt, clippy, doc links and `lint_port` float casts, fixed; 4 gate runs in all).

### Unit tests

31 tests under `states::drone` (probe world `DroneProbe`): the phases and their stores, the spirals' loop, the NaN skip, the pose hook (`fn_addr_eq`), the vanish's phases and its rest, the thin hooks (`fn_addr_eq`).

### Mutation check

Generated once (`scripts/make_mutants.py`, frozen as `scripts/mutants.toml`): 146 mutants: operator mutants of every production line of the three files, hand mutants for constants, stores, setter fields (swapped fields for each of the five setters), hook swaps and the removal of calls, and 25 mutants of the adapter. Every aliased function has at least one.

| Round | Ticket | Mutants | Result |
|---|---|---|---|
| 1 | w2-0001 (m000 to m089) | 90 | 87 caught by the oracle, 1 caught by the unit tests (m068), 2 survived (m027, m086): both equivalent (a store of 0 into a field that is 0 or overwritten before any read), marked `expect = "equivalent"` with the reason |
| 2 | w2-0002 (m090 to m145 and m027, m086) | 58 | 36 caught by the oracle, 2 caught by the unit tests (the thin hooks, m096, m097), 2 expected equivalent (m027, m086), 15 build errors (`+` in trait bounds became `-`, and the phase width `i8` to `i16`: they do not compile), 3 survived: m099 (the text of an unreachable panic: equivalent, marked), m111 and m112 (`<` to `<=` in the two fixed-step loops: a countdown of exactly 0.0) |
| 3 | w2-0003 (`--only` m099, m111, m112) | 3 | m111 and m112 closed by two new unit tests (`a_countdown_that_reaches_exactly_zero_runs_no_step` in each mode); m099 expected equivalent; result in `mut.sh result w2-0003` (see the final message) |
| 4 | w2-0004 (`--only` the mutants of the lines touched by the gate fixes) | see the final message | rerun on the final tree after the fmt, clippy, doc and lint fixes (no behaviour change); result in `mut.sh result w2-0004` |
