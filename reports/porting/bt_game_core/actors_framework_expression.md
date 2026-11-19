## Findings: bt_game_core::actors::framework::expression (from overlays/su/expression.c; wave 4a, step K0-g1)

Specification: `verification/specs/bt_game_core/actors/framework/expression.toml`. Adapter: `port_tests/src/actors_framework_expression.rs`, oracle test `port_tests/tests/actors_framework_expression.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80800CF4_suexpression` | `ExpressionModels::get` | 411 | 0 | 0 | models around 0xC and 0xD2, negatives, the int limits |
| `suexpression_entrypoint_20` | `Actor::expression` | 400 | 0 | 0 | slot 0 to 3, handles 0 to 3 (no block) |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/expression.md` T10 (`ExpressionBlock<'a>` with all views) | only the bytes are declared (`new`, `bytes`, `bytes_mut`) | `Actor::expression` (F21) needs the type; the views are the unit's rest | `suexpression_entrypoint_20` |
| `g1/expression.md` T2 (`ExpressionModels`) | declared with `get`; no decoder | `get` (F22) needs the table; the decoder is Q-g1-13's, the rest's | `func_80800CF4_suexpression` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `suexpression_entrypoint_20` | plan unclear (the slot arithmetic) | the slot is `(word << 12) >> 30` of +0x94, minus one; the block is `func_80100094(actor, slot - 1)` |
| `func_80800CF4_suexpression` | plan unclear (the table type) | `D_80800D60_suexpression` is `u8[200][6]`; the index is `model - 0xC`, unsigned, below 0xC6 |

### Findings

- **[A]** The loaded model table holds at least 198 rows; `get` indexes it after the range test.
- **[E]** `ExpressionBlock` declares the bytes only; the views of the fields are the unit's rest.
- **[Q]** The three ROM tables' decoder (Q-g1-13) is the rest's.


## Step K1 (wave 4a)

Ported (no oracle entry yet; unit tests for the block's getters and the capacity): `suexpression_entrypoint_1` (`ExpressionModels::override_capacity`), `suexpressjoint_entrypoint_4` (`joint::apply_joint_pose`), `suexpression_entrypoint_19` (`apply_look_at`), `suexpressmorph_entrypoint_2` and `suexpression_entrypoint_11` (`morph::apply_morph`). Types and views added: `ExpressionTables`, `ExpressionWorld`, `JointBone`, `JointSigns`, `JointPreset`, `MorphRow`, `MorphPreset`, `JointBlock`, `MorphBlock` and `ExpressionBlock`'s getters.

Findings: **[D]** `suexpressjoint_entrypoint_4` passes the pose row's first three floats to the translation override (`func_800E0C20`) and the second three to the rotation override (`func_800E0AFC`); the plan's T3 lists them as (rotation, translation, scale). The port keeps the order of the floats and names the triples by use (`JointPose`). **[G, latent]** a preset index outside the table (panics). `suexpression_entrypoint_11` forwards to `suexpressmorph_entrypoint_2`; both are `apply_morph`.


## Step K1-c1 (wave 4a): oracle entries

Specification `expression.toml` (overlay `suexpression`), adapter `port_tests/src/actors_framework_expression.rs`.

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `suexpression_entrypoint_1` | `ExpressionModels::override_capacity` | 408 | 0 | 0 | models 0, 11, 12, 13, 209, 210, 211, 255 and random bytes (only the low byte of an id is looked up: the input is a `u8`) |

**Not compared in this step (no oracle entry; the unit tests of K1 stay):** `suexpressjoint_entrypoint_4` (`joint::apply_joint_pose`), `suexpression_entrypoint_19` (`apply_look_at`), `suexpressmorph_entrypoint_2` and `suexpression_entrypoint_11` (`morph::apply_morph`). They need a test world with the bone-override, vertex and model-section up-calls of `ModelRenderWorld` (`add_bone_override`, `model_section`, `apply_morph_weights`, `transform_morphed_vertices` are `unreachable!` in the shared `G1World`), the expression tables as ROM objects, and for `_19` the joint overlay's function through the loader (`overlays = ["suexpressjoint"]`). The porter ran out of capacity before these (see the final report).


## Step K1-c1b (wave 4a): oracle entries for the draw-time functions

Specifications: the new `expression_calls.toml` (no `overlay`, `overlays = ["suexpression", "suexpressjoint", "suexpressmorph"]`: the two functions of `su/expression.c` that call into the other overlays; the overlay sweep relocates only the overlay a file names, so a file that needs three loads them all, as `manager.toml` does for its zone overlay), `expression_joint.toml` (overlay `suexpressjoint`) and `expression_morph.toml` (overlay `suexpressmorph`; a specification's functions must lie in the overlay it names); `expression.toml` stays K0-g1's and K1-c1's. Adapter `port_tests/src/actors_framework_expression.rs` (`SPECS` lists the four), test `port_tests/tests/actors_framework_expression.rs` (all three; `EX_ONLY` filters by original). The test world is the new `port_tests/src/actors_framework_k1c1b_world.rs` (a copy of group 1's shared world with the up-calls of these functions added: the model section `func_800B2768`, the three bone overrides, the two `dbmorph` calls, the expression's tables; the shared world is unchanged).

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `suexpression_entrypoint_19` | `apply_look_at` | 4 x 400 | 0 | 0 | four entries by block: a joint part and a look; no joint part; all four look fields 0 (only the joint pose); sparse look fields (0 or 1 each: exactly one field set). Models 11, 12, 13, 209 to 211, 255, 268 and random low bytes (the capacity of the list is a random row byte, 0 in a share of the cases: no list); shares 0, 50, 100; the marker's matrix handle 0, 1, 5, 0xFFFF and 1 to 8; the list found or new (`func_800AE6BC` nullable); `func_8010262C`, `func_801040A8` and the joint overlay's `suexpressjoint_entrypoint_4` (through its loader stub) run for real |
| `suexpression_entrypoint_11` | `morph::apply_morph` | 400 | 0 | 0 | a block with a morph part (+0x20) and without one (offset 0); preset 0 to 16, the enabled byte 0, 1, 2, 255; model 0, 1, 0xFFFE, 0xFFFF and 2 to 500 (no model: nothing); the vertex instance and territory words that choose the instance's buffer or the model's list; the section and the cache's answers NULL in a quarter of the cases; `suexpressmorph_entrypoint_2` and `func_80103AA0`, `func_80103CDC` run for real |
| `suexpressjoint_entrypoint_4` | `joint::apply_joint_pose` | 400 | 0 | 0 | all 22 presets of the build (index 0 to 21, each a special value), intensity 0, 1, 100, 255 and 0 to 100, weights -2 to 2 with 0, -0, 1, -1; the matrix handle 0 (no list) and others; the three override calls in the original's order with the triples' order of K1's [D] finding |
| `suexpressmorph_entrypoint_2` | `morph::apply_morph` | 400 | 0 | 0 | all 17 presets of the build (weight counts 1 to 3; the presets that transform the vertices have the low bit of their byte +8 set); the enabled byte 0, 1, 2, 255; the same model and vertex cases as `_11`; the weights arrive as the address of the block's weights (compared as a reference) and the world checks the slice's length (the preset's weight count) and values against the block |

Mismatches found: none; the four functions of K1 matched on the first run with the world and the tables in place. No float traps are reachable (the stopping inputs of the plan's section 2.1 belong to the setters and the easing functions, which are not in this step).

### How the tables and blocks are given

- **The presets are ROM content** (the model table is a state block of the specification, as K0-g1 made it). The adapter decodes the 22 joint presets (`D_80801818_suexpressjoint`: the bones, their sign flags and pose rows, the weight count; the pose rows' count and the `rows` are not read by these functions and stay empty) and the 17 morph presets (`D_80801320_suexpressmorph`: id, rows, weight count, the vertex-transform flag) from the build's overlay data (`Image::load_overlay`): **a test decoder in the adapter**, Q-g1-13's decoder in `bt_game` is still open. The original reads the same data from its overlay.
- **Blocks.** The original takes the block (or its joint or morph part) and the actor; the port takes the actor and finds the block through its expression slot. The adapter makes the actor's local data 0 from the object (the whole block, or a header of zeros with the part's offset and the part behind it) and writes it back after the call, so that a write of the port into the block is compared.
- **The bone overrides.** `func_8010262C` (the list of a marker's matrices) and `func_801040A8` run for real; the lookups (`func_800AE080`, `func_800AE6BC`, `func_800E09B8`, `func_800AE6FC`, `func_800E0A28`) and the override calls (`func_800E0AFC` rotation, `func_800E0B8C` scale, `func_800E0C20` translation; arguments: list, bone, weight and three floats) are stubs of the case.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/expression.md` 9 (one specification) | three specifications | a specification loads one overlay (the overlay sweep); the look-at and `suexpression_entrypoint_11` call into the other two overlays through their loader stubs (`overlays`, `allow`) and the functions of the joint and morph overlays have specifications of their own | VERIFICATION 4 |
| `g1/expression.md` 9 (the tables decoded "with the decoder `bt_game` uses, or by a test decoder: the porter reports which") | a test decoder in the adapter, from the build's overlay data | no decoder of Q-g1-13 exists yet | the adapter |

No function of the expression module changed in this step (only the module docs name the step).

### C lookups (K1-c1b)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `suexpression_entrypoint_11` | plan unclear (the arity) | declared with one parameter, it calls `_suexpressmorph_entrypoint_2` with the morph part only; the assembly passes `$a1` (the actor) on, and the morph function's second parameter is the actor. Both entries are compared with two arguments (DECOMP_NOTES) |
| `suexpressmorph_entrypoint_2` | unverifiable (rendering) | `MorphParameters1358.weights` is declared `f32[3]` but the callee reads the preset's weight count of them (DECOMP_NOTES); `vertices[0x17] |= 1` is the function's own store before `_dbmorph_entrypoint_4` (the port's world does it in the up-call, O8); the vertex-transform flag is bit 0 of the byte at +8 of the preset entry (`D_80801328[preset].unk_8 : 1`); the model section is `func_800B2768` (`Section::AtOffset40`) |
| `suexpressjoint_entrypoint_4`, `suexpression_entrypoint_19` | unverifiable (the bone overrides are calls the runner logs) | nothing beyond the plan and K1's [D] finding (the order of the pose triples) |

### Assumptions \[A\]

- The morph call is given the preset's weight count of weights: the callee (`_dbmorph_entrypoint_3`) is a stub, so the oracle compares the address of the block's weights and the world asserts that the port's slice has the preset's count and the block's values; that the callee reads exactly that many is not seen.
- The vertex buffer's flag byte (+0x17) is the original function's own store; the port's world writes it in the up-call (O8); the oracle compares the vertex object, so a wrong decision of the port about whether to transform shows.
- The preset index of a block is 0 to 21 (joint) and 0 to 16 (morph): an index outside the table is K1's latent G finding (the port panics) and not compared.
- No morph preset of the build has a fourth weight (the weight counts are 1 to 3), so a weight limit of 3 would not be seen by the data (mutant k087, equivalent).

### Findings

- **[E]** The four draw-time functions match the original on all cases; K1's order of the pose triples ([D]) is confirmed by the oracle (the three override calls with their float arguments are compared).
- **[D]** `suexpression_entrypoint_11` forwards the actor in `$a1`; `MorphParameters1358` holds up to the preset's weights, not three (DECOMP_NOTES rows).
- **[Q]** The morph presets have 1 to 3 weights (preset 0: one); the blocks' room for four weights is not used by the data.

### Runs

Oracle runs until green: 3 for the expression entries (a marker's prop and handlers fields needed NULLs in the layouts; the joint's actor layout lacked the kind, partner and link fields); the first run of every entry after that was green. Mutation: see below.

### Mutation check (K1-c1b)

Job file `scripts/mutants.toml` (generated by `scripts/gen_mutants_k1c1b.py`): 168 mutants over the five functions (the expression's look-at, joint pose and morph draw with their block views, `hit_volumes_of`, the volume's walk, shapes, placement and decoder). Tickets: `w3-0005` (all 168; `workers/w3/mut/w3-0005/result.md`), `w3-0006` (the nine that needed a second look; `workers/w3/mut/w3-0006/result.md`) and `w3-0007` (k071 and k088 again, after the reports were written, so that the last result belongs to the final tree: `workers/w3/mut/w3-0007/result.md`).

| Verdict | Mutants (after both tickets) |
|---|---|
| caught | 159 (the mutants of the expression functions: 83, of the volume: 76) |
| timeout (a loop; caught) | 1 (k106: one point too few per volume never reaches the count: the original's loop for `per_volume` 0 as well) |
| caught-unit | 6 |
| expected-equivalent | 2 |
| build-error, not-applied | 0 |

First round survivors and what was done: k020, k021, k022 (the look test without the yaw, the yaw limit or the pitch) and k029 (the yaw limit read at +4): a gap in the specification (a block with exactly one look field set is rare among random ones): the fourth entry of `suexpression_entrypoint_19` with sparse look fields (0 or 1), and a unit test; now caught by the oracle. k088 (`hit_volumes_of` without the guard for a marker without a block): the test world answered the original's 1 for no block; it now answers the trait's 0, so the guard matters; caught. k084 was a build error (an import) and was rewritten, caught. k071 (the morph weights read one past the count): the function is always asked for all four weights, so the oracle cannot see it; a unit test fixes the zeros past the count (caught-unit).

Explained, not caught by the oracle:
- **k031** (`joint()` for an offset of 0, caught-unit): the look-at asks only when the joint offset is not 0, so no oracle case reaches it; the unit test of the header's views catches it.
- **k118 to k121** (the three glitch-candidate panics of `surface_points`, caught-unit): the original reads in front of its lists or never ends there, so there is nothing to compare; the unit tests of `first_volume` fix the panics and their messages.
- **k087** (at most three morph weights, expected-equivalent): no morph preset of the build has more than three weights (counts 1 to 3), so the data never reaches the limit.
- **k096** (`bone_matrices_of` before `hit_volumes_of`, expected-equivalent): the function is a pure read of the marker; no up-call, so the order is not observable.
