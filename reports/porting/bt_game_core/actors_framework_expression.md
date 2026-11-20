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


## Step R-expression (wave 4a rest, worker w7)

The rest of group 1's `expression` plan: the 26 functions of the unit's list and, since the plan's update needs them, the four plan functions the list left out (`suexpression_entrypoint_12`, `_15`, `_16` and `func_808000EC_suexpressmorph`): **30 functions**, every function of the three TUs that was not on main. Modules `expression.rs`, `expression/joint.rs`, `expression/morph.rs`; no shared file changed. Specifications: `expression_rest.toml` (overlay `suexpression`), `expression_rest_calls.toml` (`overlays = [suexpression, suexpressjoint, suexpressmorph]`, outside the overlay sweep as `expression_calls.toml` is), `expression_joint_rest.toml` (overlay `suexpressjoint`), `expression_morph_rest.toml` (overlay `suexpressmorph`), all written by `scripts/gen_specs.py` of the worker (the model table's 600 fields and the shared stubs). Adapter: `port_tests/src/actors_framework_expression.rs` (extended), the helper world `port_tests/src/actors_framework_expression_world.rs` (a helper, no `SPEC`/`candidate`), test `port_tests/tests/actors_framework_expression.rs` (the first steps' test and a second one with the rest's own loop).

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `suexpression_entrypoint_0` | `ExpressionModels::head_height` | 2000 | 0 | 0 | models 0, 11, 12, 13, 209 to 211, 255 and random |
| `suexpression_entrypoint_2` | `head_position` | 2000 | 19 | 0 | models with and without a row; head points 0 to 22; the actor drawn or not (activity bit 12); the model's centre path (`func_80103DFC`, run for real with the model cache and the measuring as stubs, the traps are its conversions) |
| `suexpression_entrypoint_3` | `ExpressionTables::layout` | 3000 | 0 | 0 | ids from the build's joint and morph presets, from both, or random; three out-parameters |
| `suexpression_entrypoint_4` | `ExpressionBlock::set_presets` | 3000 | 0 | 0 | a block with or without the morph part and the joint part |
| `suexpression_entrypoint_5` | `ExpressionBlock::set_morph_enabled` | 3000 | 0 | 0 | the byte 0, 1, 2, 255 (the caller's second register, [D]) |
| `suexpression_entrypoint_6` | `ExpressionBlock::init` | 3000 | 0 | 0 | the test draws the model from the presets and the sizes to match it (a size 0 for a part in a quarter) |
| `suexpression_entrypoint_7` | `Actor::acquire_expression` | 3000 | 0 | 0 | slot 0 to 2, handles 0 to 3 (a block that exists is 8 bytes), models from the presets or random; the handle table's stubs are logged as `actors_framework_manager` logs them |
| `suexpression_entrypoint_8` | `Actor::release_expression` | 2000 | 0 | 0 | slot 0 to 2, every handle, the slot bits 0 to 3 |
| `suexpression_entrypoint_9` | `ExpressionBlock::ignore_dialog_once` | 2000 | 0 | 0 | |
| `suexpression_entrypoint_10` | `update_expression` (two entries) | 2 x 3000 | 80 + 5 | 0 | with a target (an array) and without (NULL); look fields all 0 and any; range 0 and up to 1500; look pause 0, 1, 2; follows 0, 1, 2; the player sense 0 and 1; the player's head a stub; the dialog's three words (run for real) with the speaker equal to the parts' ids in most cases; joint and morph parts present or not; the frame's step 0.0166 to 0.25 |
| `suexpression_entrypoint_12` | `ExpressionBlock::set_look_limits` | 2000 | 122 | 0 | limits around the 16-bit and 32-bit edges, 1e10 (a trap); **both converted before the first is stored (mismatch against the plan, below)** |
| `suexpression_entrypoint_13` | `ExpressionBlock::look_angles` | 2000 | 0 | 0 | |
| `suexpression_entrypoint_14` | `ExpressionBlock::set_head_shares` | 2000 | 78 | 0 | the first share is stored when the second conversion stops |
| `suexpression_entrypoint_15` | `look_at` (two entries) | 2 x 2000 | 50 + 12 | 0 | general; and with the actor at the origin without scale and the target's components 0, 100, -100: the angles are 0, 90, 180, 270 and the thresholds (limit, 1.5 times the limit) are met exactly. The marker's rotation (pitch and yaw words), limits 0 to 90 with 30, 45, 60, 90, offsets -120 to 120 |
| `suexpression_entrypoint_16` | `ExpressionBlock::decay_look` | 2000 | 0 | 0 | the full `i16` range |
| `suexpression_entrypoint_17` | `ExpressionBlock::set_range` | 2000 | 0 | 0 | |
| `suexpression_entrypoint_18` | `ExpressionBlock::set_look_pause` | 2000 | 0 | 0 | |
| `func_80800000_suexpressjoint` | `ExpressionTables::joint_preset_of` | 1500 | 0 | 0 | ids from the presets (70 percent), -5 to 200, 65535, 65536, the `s32` limits (the `s16` compare) |
| `suexpressjoint_entrypoint_0` | `ExpressionTables::joint_size` | 1500 | 0 | 0 | |
| `suexpressjoint_entrypoint_1` | `JointBlock::set_preset` | 1500 | 0 | 0 | |
| `suexpressjoint_entrypoint_2` | `JointBlock::init` | 1500 | 0 | 0 | ids of the joint presets (all 22), the pose rows decoded from the data |
| `suexpressjoint_entrypoint_3` | `JointBlock::ease` | 1500 | 0 | 0 | timer around 0 and +-0.05, intensity 0 to 255 with 98 to 101, preset 0 to 21, follows 0, 1, 2, -1, 256, speaker equal to the id or not, expression 0 to 2, line started or not |
| `func_80800000_suexpressmorph` | `ExpressionTables::morph_preset_of` | 1500 | 0 | 0 | as the joint search |
| `suexpressmorph_entrypoint_0` | `ExpressionTables::morph_size` | 1500 | 0 | 0 | |
| `func_808000EC_suexpressmorph` | `MorphBlock::blend` | 1500 | 0 | 0 | targets -1 to 1.5 with -1, 0, 0.5, 1; holds around 0; weights around 0 and 1; B-10 off (below) |
| `func_808002BC_suexpressmorph` | `MorphBlock::choose_targets` | 1500 | 0 | 0 | the expression drawn from the keys of the block's preset (its rows' keys: the test decodes them from the build), line started or not, holds around the rows' |
| `suexpressmorph_entrypoint_1` | `MorphBlock::update` | 1500 | 0 | 0 | the same, with the block's row 0 to 3; B-10 off |
| `suexpressmorph_entrypoint_3` | `MorphBlock::set_preset` | 1500 | 0 | 0 | |
| `suexpressmorph_entrypoint_4` | `MorphBlock::set_enabled` | 1500 | 0 | 0 | |
| `suexpressmorph_entrypoint_5` | `MorphBlock::init` | 1500 | 0 | 0 | ids of the morph presets (all 17) |

`ExpressionBlock::look_towards` and the helpers `update_joint`, `update_morph` are compared through `look_at` and `update_expression` (their entries); `JointBlock::ease` and `MorphBlock::update`, `blend`, `choose_targets` are also compared directly (the adapter builds the dialog's request and the step as the helpers do).

How the cases are made. The harness' own case list is not used for the rest's entries: the test decodes random bytes and draws the special values on top (`decode_case`, `draw_specials`), zeroes the bytes of the structs that no field covers (the fuzz codec's bytes would be random where the generator leaves 0), gives the stubs their objects (`stub_outputs`) and fixes the case up: the ids come from the build's presets (ROM content, read at run time by the adapter's decoder; none is in a specification), the actor array's one actor gets the marker the function is given as its first word, and the dialog's expression is a key of the block's preset. The specification's `special` combinations are therefore drawn, not enumerated.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C11, §2.1 (`_12`: each value converted and stored before the next) | `set_look_limits` converts both floats first and then stores both | the original's code converts both (`trunc.w.s` twice) before the first store (`sh`); a limit the conversion stops at leaves both unchanged. `_14` does store its first share before it converts the second, as the plan says | oracle: 55 of 2,000 cases of `suexpression_entrypoint_12` (the first limit stored by the port, not by the original); the assembly of `_12` and `_14` |
| §6, F16 (`look_at` a private helper) | `look_at` is `pub` and carries `#[doc(alias = "suexpression_entrypoint_15")]` (as `look_towards` does) | the adapter compares `_15` through it (the original takes the marker) | the adapter |
| §9 (the three dialog functions are stubs, `dialog_speaker` special the block's id) | the three functions (`func_800D52F4`, `func_800D52A4`, `func_800D5298`, pure readers of `D_8012B430` to `D_8012B432`) run for real, the words are state words of the specification with the speaker's special values 0, 1, 2 equal to the parts' ids | the expression must be a value whose key has a row (a stub's value cannot be ranged); the call order of three pure readers is then not compared by the oracle: unit tests (`the_joint_part_asks_the_dialog_in_the_originals_order_and_only_for_its_speaker`, `the_morph_part_asks_for_the_speaker_every_frame`) assert it against a recording world | the specification |
| §9 (one specification) | four specifications | the overlay sweep loads one overlay per file; the functions that call the joint and morph overlays have a file with `overlays` | VERIFICATION §4 |
| §9 (the three tables decoded "with the decoder `bt_game` uses, or by a test decoder") | the test decoder of K1-c1b, extended by the joint presets' pose rows (their number is the extent of the data object, the row count is not in the data) | Q-g1-13's decoder in `bt_game` is still open | the adapter |
| §5 (`Actor` methods as the trait `ActorExpression`) | inherent methods (`Actor::acquire_expression`, `Actor::release_expression`), as K0-g1's `Actor::expression` is | the plan's declarations are stand-ins | none |
| unit list | four functions of the plan that the coordinator's list omitted are ported (`_12`, `_15`, `_16`, `func_808000EC`) | `suexpression_entrypoint_10` and `suexpressmorph_entrypoint_1` call them; no other worker has them | the brief's own rule: the mapping is the authority |

### C lookups

| Function | Kind | What the C or the assembly showed that the plan did not say |
|---|---|---|
| `suexpression_entrypoint_2`, `_10`, `_15`, `_16`, `_12`, `_14`, `_6`, `_7`, `_3`, `_4`, joint `_3`, morph `_1`, `func_808000EC`, `func_808002BC` | plan unclear (the formulas: the plan has contract rows, no bodies) | read in full; nothing contradicted the plan's rows except `_12` below. Details the plan leaves to the body: the facing angles are the marker's rotation words (yaw = bits 31 to 23 of the second packed word, pitch = bits 47 to 39 of the pair: `MarkerPacked::rotation()` gives (pitch, yaw, roll)); the angle of a target straight above or below the head is 0 (`func_800F1E6C` stores 0.0 and returns 0); the row of the block (+0x05) is the one the targets start from, and the blend takes it again when a hold has run out; the key is the dialog's expression plus one |
| `suexpression_entrypoint_5`, `_8` | unverifiable (a K&R call with registers) | the assembly: `_5` adds the offset to `$a0` and calls the morph setter with `$a1` untouched (the enabled byte, [D]); `_8` calls `func_80100094` with `$a0`, `$a1` untouched |
| `suexpression_entrypoint_12`, `_14` | mismatch | the order of the conversions and the stores (the deviation above); `_14` stores the first share before the second conversion |
| `suexpression_entrypoint_2` | mismatch | the point buffer has a header word: the points start at +4 of the block (`ModelPoints`' own documentation says so; the specification's `PointBuffer` layout first lacked it) |
| `func_80800000_suexpressjoint` (and morph) | plan unclear | the id is an `s32` compared with the preset's `s16`; the search is the first match |

### Findings

- **\[D\]** `suexpression_entrypoint_5` is declared with one parameter; the morph part's enabled byte is the caller's second register. **\[D\]** `suexpression_entrypoint_8` calls `func_80100094()` without arguments. **\[D\]** `suexpressjoint_entrypoint_3`'s first parameter is never read. DECOMP_NOTES rows in `integration/decomp_notes.md`.
- **\[E\]** (plan wrong) `suexpression_entrypoint_12` converts both limits before it stores the first (above).
- **\[E\]** The test's model: `FrameTime::set_delta` clamps to 0.1 s but the original reads the raw global `D_8012C760`; the adapter builds the frame time from the word (`FrameTime::from_parts`); the update helpers read `delta()` only (a pure read).
- **\[G\]** Six latent or unreachable reads beside a table or a buffer, with their panic messages (`integration/deviations.md`, each a glitch candidate): the joint pose row past the preset's rows ("expression joint: pose row N is not a row of the preset"), the morph key without a row ("expression morph: no row for the speaker's voice key"), the morph block's own row past the preset's ("expression morph: row N is not a row of the preset"), the init of a part without a preset ("expression joint: preset -1 is not a preset of the table", "morph"), the head's point of a drawn actor without a point buffer ("expression head position: the drawn actor has no point buffer"), the slot of 3 or more (the panic of `Actor::resize_local_data`). Narrowed domains: none beyond these panics; the oracle's cases avoid them (the dialog's expression is 0 to 2, or a key of the block's preset; the head point 0 to 22).
- **\[B-10\]** `look_at` and `update_expression` with a target (a subtraction of the angle functions on a target component near 1.2e-38), and the blend and the update of the morph part (a weight decays by 0.8 per frame towards 0 and is subnormal after about 390 frames): `b10 = "..."` in the entries, rows in `integration/deviations_sec5.md` (unreachable and latent, invisible).
- **\[A\]** The oracle's expression values are 0 to 2 (joint rows: the presets have 2 to 5 rows, the data object's extent; morph keys 0 to 3 in every preset), and the block's morph row 0 to 3: wider values are the panics above, not compared. The point buffer is the block of 0x118 bytes with its header word. A joint preset's row count is the extent of its data symbol (the first preset's object continues into the pose data, so its "rows" are more than it has); only rows 0 and 1 and the default row are read by the cases.
- No function of K0 or K1 changed (a unit test of the header's views and the draw-time functions stay); no `PendingFramework` method is replaced by this unit: the framework's pre-draw calls `apply_look_at` and `apply_morph` already, and the kinds' calls (55 acquiring kinds) are wave 5's.

### Runs

Oracle runs until green: about 14 runs of the rest's entries (the world, the actor array's marker pointer needing a declared `ptr` field, the layouts' overlapping fields, the point buffer's header, the allowed math functions found one by one by the test's `LeftAllowedCode`, the frame time's clamp, and the one real mismatch, `_12`). Gate runs: see the final answer.

### Mutation check (R-expression)

Job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`): 271 mutants over the rest's functions of the three files. Tickets: `w7-0003` (all 271), `w7-0004` (the 31 that needed a second look, after the new unit tests, the third update entry and the model table's special head heights), `w7-0005` (r242, r243, r247 after a unit test of a negative key; the last result). w7-0001 and w7-0002 were cancelled by WSL crashes.

First round: 240 caught, 2 caught-unit, 29 survived. Second round: of the 29, r124 (a row without a head height) and r134 (the range test at equality) were gaps in the spec (head heights 0, 1, -1 are now special values; a third `update_expression` entry puts the actor at the origin and the player's head on the axes so that the squared distance meets the squared range): caught. r161 to r163, r209, r212, r213, r242, r247 (signed id compared as unsigned, last instead of first match, a pose row above the data's expressions, a hold equal to the row's) cannot be seen in the build's data (ids and keys are positive and unique, expressions are 0 to 2 in the oracle): caught by unit tests. r243 (key zero-extended) needed one more unit test (negative key). Expected-equivalent, with their reasons in the job file (20): the look-at's inclusive/exclusive comparisons that are contradictions or zero steps at equality (r067 to r090), the 360-degree shift of the facing angle (r062, r063), a release that frees an empty slot (r112), the step floor at exactly 2.0 (r192), and the blend's clamps at exactly 0.0 and 1.0 (r261, r263).

`build-error` and `not-applied`: 0.
