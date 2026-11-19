## Findings: bt_game_core::actors::framework::model_draw, model, vertices, metrics, resources (from core2/1EDAEA0.c and 1EDCA30.c; wave 4a, step K0-g1)

Specification: `verification/specs/bt_game_core/actors/framework/model_draw.toml`. Adapter: `port_tests/src/actors_framework_model_draw.rs`, oracle test `port_tests/tests/actors_framework_model_draw.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80101918` | `draw_offset` | 400 | 0 | 0 |  |
| `func_80101934` | `run_draw_mode` | 400 | 0 | 0 | draw mode 0 to 2; the blink's seeds on both sides of 0.03 |
| `func_80101A50` | `blink_eyes` | 400 | 0 | 0 | state 0 to 3, step 0 to 7, drawn bit both ways, seeds either side of 0.03 |
| `func_80101BA0` | `shut_eyes` | 400 | 0 | 0 |  |
| `func_80103930` | `resources_changed` | 400 | 0 | 0 |  |
| `func_80103964` | `model_asset_of` | 400 | 0 | 0 |  |
| `func_80103AE4` | `model_asset_of` | 400 | 0 | 0 |  |
| `func_801039A4` | `cached_model_of` | 400 | 0 | 0 |  |
| `func_80103AA0` | `cached_model_of` | 400 | 0 | 0 |  |
| `func_80103B24` | `instance_or_model_vertices` | 400 | 0 | 0 | two buffers, one buffer, none; bit 23 and the flip; asset NULL or an object |
| `func_80103D48` | `set_model_hold` | 400 | 0 | 0 |  |
| `func_80103D70` | `set_model_hold` | 400 | 0 | 0 |  |
| `func_801040A8` | `bone_matrices_of` | 400 | 0 | 0 |  |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/model_draw.md` F42, F43 (`blink_eyes`, `shut_eyes`; rows C30, C31) | ported in this step | the original reaches `func_80101A50` and `func_80101BA0` only through the data table `D_801243E8`, so the dependency scan missed them; `run_draw_mode` (F40, in the step's list) cannot be compared without them | the C of `func_80101934` and the table at the end of `core2/1EDAEA0.c` |
| `g1/model_draw.md` F13 (`instance_or_model_vertices`, private) | public | no caller until the next step and the oracle needs an entry point | the adapter |
| `g1/model_draw.md` 4 (`PresentationFlags::BLINK_*`) | private constants of `model_draw.rs` | `flags.rs` is not the step's file | the brief |
| `g1/model_draw.md` F30, F31 (aliases "on the field and on its clearing method") | on the field `KitState::routes` only | the clearing belongs to group 3's `RouteGraphs` | `state.rs` |
| `g1/model_draw.md` F10 (`func_80103AA0`, a K1 function) | aliased on `cached_model_of` and compared | the plan merges the two originals into the one item; the second only calls the first | `animation.md` / `model_draw.md` F10 |
| `g1/model_draw.md` F36 (`run_draw_mode` panics for modes 3 to 15) | with the message "run_draw_mode: draw mode N has no hook" (a glitch candidate) | the plan says "panic" | DEVIATIONS §1 row |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80101934` | unverifiable (rendering) | the mode is four bits; the table `D_801243E8` (data, six entries) is called for every mode but 0 with no argument; the hooks are `func_80101A50` and `func_80101BA0` |
| `func_80101A50`, `func_80101BA0` | unverifiable (rendering, randomness) | read to port them (pulled forward): the three-state blink, the `disabled` bit is activity bit 12, `count` three bits; the parts are set with `count + 1` after the update |
| `func_80101918` | unverifiable (rendering) | writes `flip[1] = -4.0 / scale` into `D_801243E0` and returns it |
| `func_80103B24` | unverifiable (rendering) | the bit fields: `flag70` is territory bit 24, `flag71` bit 23, `flag71_2` bit 21; `flip` is an int |
| `func_80103930`, `func_801039A4`, `func_80103AA0`, `func_80103964` | [D] site | empty; the id test is 0 or 0xFFFF; `func_80103AA0` only calls `func_801039A4` |
| `func_80103D48`, `func_80103D70`, `func_801040A8`, `func_801015B0`, `func_801015BC` | plan unclear | the hold reads the marker's id through the actor's first word without a test; `func_801040A8` returns `func_800AE080`'s result; the route block's address and `D_80135A94 = 0` |

### Findings

- **[G, latent]** `func_80101934`: draw modes 3 to 15 call a NULL entry (3 to 5) or an entry behind the six-entry table
  (6 to 15): the port panics with "run_draw_mode: draw mode N has no hook"; no actor of the game has such a mode (the
  setter is group 3's `func_8010A85C`, called with the kinds' constants). DEVIATIONS §1 (glitch candidate).
- **[D]** The draw-mode table `D_801243E8` is data: the two hooks (`func_80101A50`, `func_80101BA0`) are in no function body,
  so the plans' dependency scan put `func_80101934` at level 0 without them (DECOMP_NOTES).
- **[E]** `D_801243E0` (the draw offset) is `BodyState::draw_offset`; the initial pair is ROM content the world loads.
- **[A]** The flip argument of `func_80103B24` is an int exclusive-or'ed with the buffer bit; its callers (the next step) pass 0
  or 1 (the port takes a `bool`, O5).
- **[A]** `func_801015B0` and `func_801015BC` are merged into `KitState::routes`, not compared.

### Narrowed domains and glitch candidates

- Narrowed to `bool` (no panic): the `flip` of `instance_or_model_vertices`.
- Glitch candidate with a panic message and a DEVIATIONS row: `run_draw_mode`'s modes 3 to 15.


## Step K1 (wave 4a)

Ported (no oracle entry yet; the world-bound functions need the model renderer's stubs): `func_80103328` (`measure_model`), `func_80103BF0` (`loaded_vertices`), `func_80103C94`, `func_80103CDC`, `func_80103D00`, `func_80103D24`, `func_80103D98` (`hit_volumes_of`), `func_80103DFC` (`model_centre`), `func_80103EAC`, `func_80103EF4`, `func_80103F38` (`scaled_model_radius`, `scaled_model_height`, `sphere_centre`), `func_8010381C` (`release_resources`), `func_80103508` and `func_801039E4` (`acquire_resources`, `model_of`, together), `func_80103140` (`set_model`), `func_801032B0` (`set_model_keeping_animation`), `func_801015D0` (`standard_pre_draw`); `func_80103938` is the alias of `release_floor` (merged); `func_80103AA0` was ported by K0 (alias of `cached_model_of`) and has no new code. Declared: `ResourceWorld`, `DrawWorld` (without `DialogWorld`).

C lookups (all with the machine code of `func_80103140` and `func_80103508`): the C of `func_80103140` stores `actor->unk_74 = 0`, the machine code clears only the hits-set-up bit (bit 31) and the cached radius; the prop's bit 1 is a read-modify-write. The bits tested for the instance in `func_80103508` are territory bit 24 (two buffers), bit 21 (one buffer) and presentation bits 7 to 6, as the plan says.

Findings: **[G, latent]** an animation asset without a model in `func_80103508` (panics). The recursion `func_80103508` -> `func_801039E4` -> `func_80103508` is kept.

**Bridge:** `release_resources`, `release_floor_record` (= `release_floor`) and `actor_model` (= `model_of`) of `PendingFramework` are **not** removed in this step.
