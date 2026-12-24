## Findings: bt_game_content::actors::enemies::piranha (from overlays/ch/piranha.c)

5b-3 of layer 5b: the piranha schools of Jolly Roger's Lagoon, 22 functions. `rest_fns.py` shows 0 open for the plan `5b/g3/piranha.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/piranha.c` | `piranha` | 22 | 22 | 1500 each |

### The port

- The module joins `enemy_kinds`, `EnemiesWorld` and `Enemies` (`PiranhaData`). The three `KindEntry` carry `kind_data(458, ...)` with the addresses of `D_80801B60`, `D_80801BA8` and `D_80801BF0`.
- The data block 0 is the typed `School` with a `Vec<Fish>`; the local block is main's `Motion` (the anchor, the speed and the velocity of the centre).
- The states are named `AnimationIndex` constants, since the state is the animation the school plays. The three schools are the enum `SchoolKind`.
- `update` is split into its parts: `silence_when_far`, `bounce_off_walls`, `guard`, `chase`, `bite`, `lose_fish`. The bite's condition, which the original writes out three times, is `can_bite`.

Differences to the plan:

- `draw_target` takes the world instead of the generator, since the draw is a service; `spring_step` gets the time step.
- The spring's acceleration, an output no caller reads, is a function of its own (`spring_acceleration`), so that the adapter can fill the original's output with the port's value.
- `find_guard`: without a living actor of the kind 0x211 the first other one found keeps the distance 0 of the empty search and becomes the partner from anywhere. Ported as it is and named in the module's documentation.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`). That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `PiranhaServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `PiranhaServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `PiranhaServices` | `next_int_in` | `func_800DC128` | `Rng::next_int_in`; `EngineWorld` |
| `PiranhaServices` | `start_animation` | `func_80101FDC` | `animation::playback::start_animation`; `AnimationWorld + EngineWorld` |
| `PiranhaServices` | `finish_source` | `func_800C2FDC` | `SoundWorld::finish_source`; `SoundWorld` |
| `PiranhaServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `PiranhaServices` | `store_progress_flag` | `func_800DA3B8` | `ProgressWorld::store_progress_flag`; `ProgressWorld` |
| `PiranhaServices` | `in_cutscene` | `func_800DB9B0` | `CutsceneWorld::in_cutscene`; `CutsceneWorld` |
| `PiranhaServices` | `player_in_territory` | `func_8010C500` | `player_sense::player_in_territory`; `ActorWorld + SpatialWorld` |
| `PiranhaServices` | `main_player_anchor` | `func_8008FE94` | `main_player::main_player_anchor`; `PartyWorld + PlayerWorld` |
| `PiranhaServices` | `main_player_yaw` | `func_80090010` | `main_player::main_player_yaw`; `PlayersState` |
| `PiranhaServices` | `main_player_velocity` | `func_8008FFBC` | `main_player::main_player_velocity`; `PlayersState` |
| `PiranhaServices` | `main_player_hit` | `func_80090434` | `main_player::main_player_hit`; `PartyWorld + StateMachineWorld` |
| `PiranhaServices` | `map_segment_hit` | `func_800BEF00` | `spatial::map_query::map_segment_hit`; `MapQueryWorld` |
| `PiranhaServices` | `map_sweep_hit` | `func_800BF0E0` | `spatial::map_query::map_sweep_hit`; `MapQueryWorld` |
| `PiranhaServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `PiranhaServices` | `model_of` | `func_801039E4` | `model::model_of`; `ResourceWorld` |
| `PiranhaServices` | `cached_asset` | `func_800D674C` | `ModelWorld::cached_asset`; `ModelWorld` |
| `PiranhaServices` | `set_env_alpha` | `func_800DF410` | `ModelRenderWorld::set_env_alpha`; `ModelRenderWorld` |
| `PiranhaServices` | `set_render_mode` | `func_800DF830` | `ModelRenderWorld::set_render_mode`; `ModelRenderWorld` |
| `PiranhaServices` | `draw_model` | the state word (`func_800D8FF8`) | `ModelRenderWorld::draw_model`; `ModelRenderWorld` |

Called directly (inside the bound): `noticeable_player_within`, `movement_class`, `nearest_to_point`, `of_marker`, `mark_marker_for_deletion`, the data block and all arithmetic.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `PiranhaData` (`Enemies::piranha`) | `D_80801B10_chpiranha` |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of the services trait) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the field, the module, the bundle and the kind list.
- `mips-runner/port_tests/src/lib.rs`: one `pub mod` line and one `MODULES` entry.
- `mips-runner/port_tests/src/content_actors_enemies_gargoyle_world.rs`: `at` is `pub(crate)` and `marker_arg` is new, both with the text of the boxing glove's unit (w5); the merge has to keep one copy.

No helper adapter without `SPEC`. The spec is generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** no entry carries a `b10` switch; two entries leave out the operands that were measured as the cause, the other 20 get every small number.
  - `update`: a component of a wall's normal. Nine limits in one ticket (w6-o0008): 31 of 1500 cases differ without a limit, none from 3e-38 on, so only the harness's three magnitudes just above the smallest normal float are drawn as 0.
  - `rescale`: the factor `new_length / length`. Where the quotient is subnormal, the new length is 0. Where the quotient or its product with a component overflows, the original traps (6 of 1500 cases); the cases leave that out.
  - Rows in `integration/deviations_sec5.md` and `deviations.md`.
- **The search for a guard without a living 0x211** has directed cases: a far 0x199 alone, and a 0x199 with a nearer 0x19A.
- **A bite at a school without fish** wraps the count; the original then walks foreign memory, the port panics. The cases with 0 fish have the school out of view. Row in `integration/deviations.md`.
- **The state after a change** is a stub's effect in the cases (`func_80101FDC` sets it), so it stays there on both sides; the unit tests check the visibility and the retreat's speed after a real change.
- **The data block's allocation** (`func_80100074`) is a stub: the adapter passes it the size of the block, and the unit tests check that a filled school keeps its place and that a school that leaves loses its block.
- **The kinds' tables** (ids, descriptors, hooks) are unit tests; the `info` getters are compared by the descriptor's address.

### Verification

- Oracle: twelve tickets.
  - w6-o0001: the first seven entries green, then three faults of the harness side. `update` differed in 14 cases (subnormal products, above); `player_speed_squared` had no input, so that the harness built no actors for it (the specification now gives it one the original does not read); the test then stopped at an object with an unknown layout. Gargoyle and the lava hand, whose shared world changed, are green in the same run.
  - w6-o0002: 21 entries green, `rescale` differs in 175 cases and traps in 7 (tiny lengths, above).
  - w6-o0003: a build error of the test, submitted by mistake.
  - w6-o0004: green, 22 entries, 33,000 cases, 0 mismatches. w6-o0005: the same after an edit of the port.
  - w6-o0006 to w6-o0008: the measurement of the small numbers (above), which first had been left out by fixed lists of values; w6-o0007 was cancelled before its start.
  - w6-o0009 and w6-o0011 were cancelled before their start. w6-o0010: green with the narrow filters. w6-o0012, the final cases: green, 22 entries, 33,000 cases, 0 mismatches.
- Mutation: final round w6-0008 on the final tree, the whole job of 354 mutants: 351 caught by the oracle, 1 by a unit test alone, 2 equivalent, 0 survived, 0 build errors; 166 of the verdicts are carried over from w6-0007 (the second half on the same sources); source hash of the result = source hash of the final tree: yes.
  - Caught by a unit test alone: the overlay number (`m0000`), which only the registry reads.
  - Equivalent: `m0211` (`speed > 100` in a branch that is reached only from 250 on) and `m0299` (`top_speed <= speed`: at the equality the factor is exactly 1.0).
  - Eight tickets in all, one of them cancelled (w6-0006). The first round (w6-0001, 355 mutants, estimate 18 min, 25 min in fact) had four build errors: `m0013`, `m0103` and `m0329` have compiling copies (`m0355` to `m0357`); `m0086` changes the length of an array type in a signature, for which there is no compiling form. 358 mutants are frozen.
  - After the filters were narrowed, `m0212` (a chase at a squared distance of exactly 2750) survived w6-0004 and w6-0005: no drawn distance met it, and the first round had caught it in one case by chance. A third of the cases of `update` are now a chase at the edges of its distances and speeds; it is caught in 54 cases.
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos, `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green.
