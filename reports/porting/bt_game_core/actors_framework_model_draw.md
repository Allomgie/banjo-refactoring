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


## Step K1-c2 (wave 4a): oracle entries for K1's model and vertex functions

Adapter: `port_tests/src/actors_framework_model_draw.rs` (now on the world `actors_framework_k1c2_world.rs`, a helper: a copy of
K0's `G1World` with the model asset's up-calls answered by stubs). Specification: `model_draw.toml` (the `ActorWithMarker` layout gains
position, scale, the cached radii, the bounds; `Marker` gains the cached radius word and the centre; a `ModelHeader` layout holds the
two header radii at +0x12 and +0x14).

| Original | Rust | Cases | Traps | Mismatches | Cases and traps |
|---|---|---|---|---|---|
| `func_80103328` | `measure_model` | 400 | 13 | 0 | first radius 0 and not (the first radius is drawn 0 to 2); asset or none; header radii, extent (random `i32`, the port keeps the low 16 bits), bounds (+-70000, the low 16 bits kept), centre 1e10 (stops after the five stores), radius 1e10, -1, 2048 (11 bits kept) |
| `func_80103DFC` | `model_centre` | 400 | 15 | 0 | marker model 0xFFFF (position only), 0, a real id; the centre is the output array |
| `func_80103EAC` | `scaled_model_radius` | 400 | 13 | 0 | radius halfwords 0x7FFF, 0x8000, 0xFFFF (read unsigned) |
| `func_80103EF4` | `scaled_model_height` | 400 | 12 | 0 | min/max y at the `i16` ends |
| `func_80103F38` | `sphere_centre` | 800 | 24 | 0 | two entries: an output array, and a NULL output |
| `func_80103BF0` | `loaded_vertices` | 400 | 0 | 0 | asset given or not (then loaded: model 0, 0xFFFF, real); territory bits 24, 21; instance 0, -1, 5 |
| `func_80103C94`, `func_80103D24` | `vertices_of`, `other_vertices_of` | 400 each | 0 | 0 | |
| `func_80103CDC`, `func_80103D00` | `vertices_for`, `other_vertices_for` | 400 each | 0 | 0 | |
| `func_80103D98` | `hit_volumes_of` | 400 | 0 | 0 | count 0 and not; bone-matrix handle 0, 1, 0xFFFF, 0x8000; model 0, 0xFFFF; asset cached or not |

No mismatch in this group; no change to K1's code.

The marker object of an actor input does not get the special values of its fields (only a top-level input does), so the test sets the marker's model id to 0 or 0xFFFF in half of the cases (`populate` of the oracle test); the asset input of every function that has one is an object of the case in three quarters of the cases. The world's `model_section` asserts the section it is asked for (the original's callee does not take one).

### Not compared in this step (stopped for lack of context)

`func_80103508` (`acquire_resources`), `func_801039E4` (`model_of`), `func_8010381C` (`release_resources`), `func_80103140` (`set_model`), `func_801032B0` (`set_model_keeping_animation`) and `func_801015D0` (`standard_pre_draw`) have **no oracle entry**: each needs the resource world (the animation pool, the floor pool with the served heap, the kind getter and message hooks, the mesh effect and surface attachment stubs, the prop bridge; the draw adds the posed-model drawing). The step ran out of context before it. `func_80103938` is the alias of `release_floor` and is compared in `rotation_flags_floor.toml`. Everything below is therefore still K1 code that was never compared: the recursion `acquire_resources` -> `model_of` -> `acquire_resources`, the order of the up-calls, the `set_model` writes, `standard_pre_draw`'s order.

### C lookups (this step)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80103328`, `func_80103D98`, `func_80103BF0` | callee names for the stubs | the header radii are the halfwords at +0x12 and +0x14 of the vertex list (named `unk_12`, `unk_14` in the C); `func_800B2824` takes the model only |

### Mutation check (this step, together with `rotation_flags_floor`)

Jobs `w5-0002` (70 mutants over `metrics.rs`, `vertices.rs`, `floor.rs`, `rotation.rs`, `kind.rs`; results in `workers/w5/mut/w5-0002/result.md`), `w5-0003` (re-run of the two mutants closed by the spec) and `w5-0004` (re-run of the equivalent one, on the final tree). 69 caught, 1 equivalent. Of the first round's 8 survivors and 1 build error, six were gaps in the test or the spec and were closed: the vertex entries `func_80103CDC` and `func_80103D00` never got an asset (the test only gave one to `func_80103B24`); the marker's model id 0 and 0xFFFF were never drawn (the pointee's special values are not drawn); the section asked of the model was not seen (the stub takes none: the world now asserts it); two `colour_at` guards need a tiny or 0/1 triangle (two more entries in the probe specification). **Equivalent:** `m07` (the radius's mask 0xFFF in place of 0x7FF in `measure_model`: `Marker::set_cached_radius` keeps 11 bits itself).


## Step K1-c2b (wave 4a): oracle entries for the resource lifecycle and the standard pre-draw

Specifications (new): `model_draw_resources.toml` (`func_80103508` acquire_resources, `func_8010381C` release_resources, `func_801039E4` model_of, `func_80103140` set_model, `func_801032B0` set_model_keeping_animation; TU core2/1EDCA30.c, overlays `subaddiefade` and `subaddiecustomhits`) and `model_draw_pre_draw.toml` (`func_801015D0` standard_pre_draw; TU core2/1EDAEA0.c, overlays also `subaddieskeleton`, `suexpression`). Adapter: `port_tests/src/actors_framework_model_draw.rs` (`SPECS` has the three files) with the new helper `actors_framework_k1c2_resources.rs` (the resource world: `with_world`, the animation pool, the floor pool, the pose cache, the props, the traits `AnimationWorld`, `MeshFxWorld`, `PhysicsWorld`, `PendingFramework` and the draw traits on `K1c2World`); `K1c2World` (K1-c2's helper) gained the pools, the kind descriptor and message hook (`kind_a.info`, `a.on_message`, I19), pose buffer stubs, and the stubs of the renderer's setters. Test: `tests/actors_framework_model_draw.rs` runs the three files (`populate_resources`; the candidate now runs with the build for `address_of`).

The case: the actor is element 0 of the actor vector (`D_80136EE0`; the original finds an actor from its marker there, `func_80106790`), its marker and the marker's prop are objects; floor pool (served heap), animation pool, pose cache are state words. The asset cache's `func_800D674C` and `func_800D6B0C` return values per call (I23) built from the case's objects: the first `func_800D6B0C` answers "not cached" in half the cases and the later ones answer the asset, as the real cache does after the load; this is what makes the recursion acquire -> model_of -> acquire finish (with an object-returning stub it would never end). The components' "empty" fields are zero in half the cases (the pointee fields get no special values).

| Original | Rust | Cases | Traps | Mismatches | Cases and traps |
|---|---|---|---|---|---|
| `func_80103508` | `acquire_resources` | 400 | 8 | 0 | bit set (nothing) and clear; each of the five kind flags alone and combined; one/two buffers, variant, tint; the animation asset (recolour of both buffers, free); the recursion (stub 1: not cached); `play_animation` with the table NULL; floor pool full and not; message with the model |
| `func_8010381C` | `release_resources` | 400 | 0 | 0 | every component present/absent, the controller released through the pool (pose slots in the cache), the floor released, both messages |
| `func_801039E4` | `model_of` | 400 | 4 | 0 | no model (0, 0xFFFF), asset none, custom hits (prop is a model, hit volumes, set-up bit, marker hits), the hold order, the inner acquisition |
| `func_80103140` | `set_model` | 400 | 19 | 0 | both ids equal / only the model / only the animation equal; asset type 0 or not; had resources and not; controller present |
| `func_801032B0` | `set_model_keeping_animation` | 400 | 13 | 0 | as set_model with the controller handle saved and restored |
| `func_801015D0` | `standard_pre_draw` | 400 | 7 | 0 | with/without controller (drawn already or not), bone matrices (built, set, resized), one/two buffers, three draw modes (blink seed both sides of 0.03), texture slot 0 and not, point buffer (marker's, shared by the kind's flag) |

(`traps` are float-to-int stops of the measure inside the call.) **No mismatch; no change to K1's or K1-c2's production code.** The first runs differed only through the adapter: an `i32` message argument holding a pointer is logged raw (the original's registers hold arena addresses for a stub's first value and raw references for its later ones), so the hook's third argument is declared `ptr`; the marker's point buffer is a `ptr` field; the table of custom hits the original stores is the constant `0x80089FF8` of `func_801039E4` (the port's `CustomHitsRef::MODEL`).

### Deviations from the plan
None.

### C lookups
| Function | Kind | What it showed |
|---|---|---|
| `func_80103508`, `func_801039E4` | mismatch (chasing the message argument) | the machine code: `model_asset` lives at 80(sp) and is the return of `func_801039E4`; nothing clobbers it; the difference was the harness' representation (above). Also the constant stored as the kit's table (0x80089FF8). |
| `func_80101BE0`, `func_80102424`, `func_80102394` | plan clear, table NULL | with a NULL table only the kind state is stored and the kind's getter is asked; no controller is made |
| `_subaddieskeleton_entrypoint_4` | plan unclear | marker's points, else `func_80102F74(actor, 2)` (the getter) then `func_80104130` (the shared block `D_80136BF8`, the adapter derives the handle from its address) |

### Narrowed domains and assumptions
- **\[A\]** The kind's animation table is NULL in these cases and the animation table by message (presentation bit 19) is off: the table-driven start of `play_animation` is compared in `animation.toml`. So the new controller `set_model_keeping_animation` releases after `set_model` (its second branch) is never made here (survivor k105).
- **\[A\]** The actors have no expression (components bits 19 and 18 are 0): the calls of `apply_look_at` and `apply_morph` in the pre-draw are not seen (k139, k140).
- Draw modes 3 to 15 (panic of K0) are not drawn.
- Glitch candidates of K1 left out of the oracle (the original goes on with a NULL model, the port panics): an animation asset without a model asset in `acquire_resources` (DEVIATIONS row exists), bone matrices without a model in `standard_pre_draw` (new row, fragment `deviations.md`). Both panics are checked by `the_glitch_candidates_panic_with_their_messages` (candidate only).
- **\[A\]** The pose cache has four entries and the controllers' pose slots lie in them; pools hold 9 slots (the pool never grows in these functions' oracle cases except the floor pool).

### Mutation check
Jobs `w5-0005` (141 mutants over `resources.rs`, `model.rs`, `model_draw.rs`; `workers/w5/mut/w5-0005/result.md`): 134 caught, 1 caught-panic (k001: an acquisition that always loads recurses without end), 3 survived, 1 build error, 2 expected-equivalent. Survivors: k080 (floor released before the resources: equivalent, the floor is released by either call and nothing observable lies between), k099 (the reload without the bit test: equivalent, the bit is always clear after the release), k105 (the controller `set_model_keeping_animation` releases is never made with a NULL table: unreachable in this oracle, see \[A\]); k108 was rewritten (`w5-0006`). k139/k140: no expression in the cases.

### Fragments
`integration/mapping.toml` (both TUs' notes), `integration/deviations.md` (one row), `integration/lib_rs.txt` (adds the helper `actors_framework_k1c2_resources`, no registry entry; the adapter `actors_framework_model_draw` exposes `SPEC` and `candidate`). No `deferred.toml`, `types.toml`, `decomp_notes.md` (no new catalogue type; the DrawMode/Resource traits are traits).


## Step K1-c2c (wave 4a): the two gaps of K1-c2b's oracle

The author's rule (2026-11-19): a clean port comes first, so the two gaps K1-c2b left in the oracle of `model_draw` are closed. No function of the port is new or changed.

### New entries and cases

| Specification | Original | Rust | Cases | Traps | Mismatches | What the entry adds |
|---|---|---|---|---|---|---|
| `model_draw_resources.toml` | `func_80103508` | `acquire_resources` | 400 | 6 | 0 | a kind with an animation table (descriptor `ActorInfoAT`, 16 entries, the kind state names one): an actor that starts animated gets its controller from the table's entry (the animation pool takes a slot or grows, the pose cache grows) |
| `model_draw_resources.toml` | `func_80103140` | `set_model` | 400 | 16 | 0 | as above: an actor that had resources releases its controller and makes a new one |
| `model_draw_resources.toml` | `func_801032B0` | `set_model_keeping_animation` | 400 | 13 | 0 | as above: the controller handle is cleared for `set_model`, the new model makes a new controller, which the function releases before it puts the saved handle back (**k105**) |
| `model_draw_pre_draw.toml` | `func_801015D0` | `standard_pre_draw` | 400 | 2 | 0 | an actor with an expression in five of six cases (a handle of the table of movable blocks `D_8007BF10`, read by `func_8001B798` for real), the block with or without a joint part and a morph part, with or without a look: the order of `apply_look_at` and `apply_morph` among the other calls is compared (**k139, k140**) |

The resource specification gains the state word `primary_seed` (the entry flags 0x800 and 0x400 draw random numbers) and the layouts `ActorInfoAT`, `KindTable`; the pre-draw specification gains `ModelTable` (the overlay's model table, as in `expression_calls.toml`), `HandleTable`, `ExprBlock` and the states `models`, `handles`, and loads the overlays `suexpressjoint` and `suexpressmorph` as well. In the second pre-draw entry the look-at's bone overrides (`func_800E0AFC`, `func_800E0B8C`, `func_800E0C20`, ...) are seen in 47 of 400 cases, the morph (`_dbmorph_entrypoint_3`) in 47 and the transformed vertices (`_dbmorph_entrypoint_4`) in 11.

**Mismatches: none; no change to the port.** The first runs differed only through the adapter, each of which the oracle showed on its own case:

- the real callees of the table-driven start must be `allow`ed (the controller's functions, `func_80102190` (the freeze), the random number `func_800DC0C0` and `func_800DC298`);
- the original hands a new controller the callback argument and span flag of the slot's old bytes, and a controller released within the call stays in its slot with the link of the free chain over its first two bytes; the port drops it. The resource world's `PoolShadow` looks at the pool every time the framework asks for it (`animations_mut`) and keeps the last bytes of each slot, tells a taken slot by the move of the chain's head and a released one by a `None` at the end, and lays the pool's block out as the original leaves it; a pool that grew is a new block (`heap_alloc`, `heap_free` of the old one);
- the pose cache grows in the claim of the new controller's second pose slot; the **old block keeps the entries as they were then** (the release after it is in the new block): `render_animation::finish_grown_pool` (new, beside `finish_pool`, which is unchanged) writes the old entries the world saw when it first saw the longer cache. This was the first and only difference in `set_model_keeping_animation` (`e1.used` 1 against 0);
- the heap's order: the animation pool grows before the pose cache before the floor pool, as the original does it;
- the expression's block is held by the actor in the port: the adapter copies it from the object the handle table names and back (`with_world`); a `ptr` of the second entry's `func_80100A74` stub is a 32-byte object (the morph sets a byte at +0x17).

### Deviations from the plan
None.

### C lookups
| Function | Kind | What it showed |
|---|---|---|
| `func_80104328`, `func_801042D8`, `func_8008B5E8`, `func_8008C0D8`, `func_8008B954`, `func_8008B8E0` | mismatch (`e1.used`) | the release frees the controller's pose slots (the third only for mode 1) by their entries; the claim marks the entry and resets its ttl. Both sides do the same, the difference was the old block of the grown pose cache (above) |
| `func_8001B798`, `func_80100094`, `suexpression_entrypoint_20`, `_19`, `_11` | plan clear | the block is `D_8007BF10[handle]`'s first word; the pre-draw asks for it once (entry 20) and hands it to 19 and 11 |

### Narrowed domains and assumptions
- **\[A\]** The entries with a table keep the head of the animation pool's free chain from linking to itself and the actor's controller handle from being the head (a release then makes a self-link, after which the adapter cannot tell the next take by the move of the head). The population code of the oracle test sets such a case to another.
- **\[A\]** The table's 16 entries are indexed by the kind state (kept below 16); the animation table by message (presentation bit 19) is off, as before.
- **\[A\]** The expression's slot handle is 1 to 3 (the table of movable blocks has 4 entries; the third has no block in a quarter of the cases, where the original gets NULL and goes on without an expression); the morph part's preset is one of the 17 (another is the glitch `expression_morph.toml` documents), the model table of the overlay is random rows.
- The look-at, the joint pose and the morph are compared against the original on their own in `expression*.toml`; here only their place and their effects on the stub log are new.
- The comparison is by the order of the stub log, so a swap of the look-at or the morph with a neighbour that makes stub calls is seen; the three mutants of the job below remove the calls (the brief's mutants).

### Mutation check
Job `w3-0001` (3 mutants, one per gap, `workers/w3/mut/w3-0001/result.md`; the job file `scripts/mutants.toml` is rebuilt from K1-c2b's report): **3 caught**. k105 (`set_model_keeping_animation` without the release of the new controller): 36 of 400 cases differ; k139 (`standard_pre_draw` without `apply_look_at`): 56; k140 (without `apply_morph`): 77. No survivor, no build error. The final tree (after the report was written) was checked by the one-mutant re-run of k105, ticket `w3-0002` (`workers/w3/mut/w3-0002/result.md`), whose result is not stale. `gate_full.sh 3 --no-stamp`: GREEN (381 of 381 tests).

### Counts
About 30 runs of the oracle test (12 to 35 seconds each), one run of the port's gate, one of the runner's, one of the whole suite (`gate_full.sh 3 --no-stamp`), two mutation jobs (the second is the one-mutant re-run on the final tree).

### Fragments
`integration/mapping.toml` (the notes of both TUs). No `deferred.toml`, `types.toml`, `deviations.md`, `decomp_notes.md`, `lib_rs.txt` (no new module, no new finding).

---

## Findings: the rest of model_draw (from core2/1EDCA30.c, 1EDAEA0.c, 1EB2130.c; wave 4a, step R-model-draw, worker w10)

Specifications: `verification/specs/bt_game_core/actors/framework/model_draw_rest.toml` (plain actor world) and `model_draw_rest_draw.toml` (resource world, as `model_draw_resources.toml`). Adapter: `port_tests/src/actors_framework_model_draw.rs` (two new arms groups, `SPEC_REST`, `SPEC_REST_DRAW`), helpers `actors_framework_k1c2_world.rs` and `actors_framework_k1c2_resources.rs` (the group's own world); oracle test `port_tests/tests/actors_framework_model_draw.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_8010347C` | `metrics::prepare_model_override` | 400 | 18 | 0 | the return 0 is the adapter's; measure stores before a stop are compared |
| `func_80103AC0` | `model::model_cached` | 400 | 0 | 0 | model ids 0, 0xFFFF and others reach the cache unfiltered; the stub answers 0 or 1 |
| `func_80103BBC` | `vertices::cached_vertices_of` | 400 | 0 | 0 | all territory bit combinations, instance NULL or not, asset NULL or an object |
| `func_80103CB8` | `vertices::vertices_with` | 400 | 0 | 0 | asset given or loaded |
| `func_80103FB8` | `metrics::scaled_draw_radius` | 400 | 2 | 0 | the metrics stub's stopping inputs |
| `func_80104004` | `metrics::scaled_model_bounds` | 400 | 8 | 0 | through `model_of` on the whole resource world; outputs written only with a model |
| `func_801017D0` | `model_draw::pre_draw_by_message` | 400 | 7 | 0 | message 0x1F with the model as an object reference |
| `func_80101808` | `model_draw::draw_with_hook` | 400 | 11 | 0 | hook is a `fn` input (I21) of the two hooks; position, rotation (actor's or `D_80135AA0`) and offset (`D_801243E0` or NULL) compared as pointees |
| `func_80101870` | `model_draw::set_standard_draw` | 400 | 9-13 | 0 | distance 0 or not (forced half), map option, far distance, frustum |
| `func_801018A4` | `model_draw::draw_with_message_setup` | 400 | 11 | 0 | as above with the other hook |
| `func_801018D8` | `model_draw::draw_offset_of` | 400 | 0 | 0 | components bit 16 both ways, scale specials |
| `func_80101970` | `model_draw::set_draw_distance_of` | 400 | 0 | 0 | |
| `func_800D8840` | `PropertyDefaults::value` | 400 | 0 | 0 | the table is a state block of 11 entries |
| `func_800D8854` | `PropertyDefaults::flag` | 400 | 0 | 0 | |
| `func_801015C8` | none | | | | dropped (D-20): empty, called only by the pools' defragmentation pass; documented in the module doc |

The B-10 specials stay on (no `b10` switch). Runs until green: 4 oracle runs, 3 port gate runs, 1 runner gate run, 1 full gate.

### Deviations from the plan

| Plan id | Done instead | Why / evidence |
|---|---|---|
| T2 (`DrawWorld`, fixed), F36, F37, F41 (`W: DrawWorld`) | `set_standard_draw`, `draw_with_message_setup` and `set_draw_distance_of` are bound `DrawWorld + ManagerWorld`; `DrawWorld` is unchanged | the map option test `func_800EA068` is `ManagerWorld::map_has` (R-D report, "section_flag"); `DrawWorld` does not include it. Compiler: no other trait has the method |
| F32 (`func_801015C8`, D) | no item, as the plan | the brief lists the function; the plan drops it (D-20). Needs the coordinator's confirmation |
| §6 (`draw.rs`) | the draw functions are in `model_draw.rs` (as K0/K1 did) | `draw.rs` is group 3's |
| F34, F35 (hook result) | the hooks return nothing | the plan's `ActorHook`; the original's `int` is read by no caller (E, module doc) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80101808` | unverifiable (draw) | the order of the calls is hook, `func_801027F4` (rotation: the actor's or `D_80135AA0`), `func_801018D8`, `func_8010347C`, draw; position and scale are read after the override (assembly) |
| `func_80101970` | unverifiable (draw) | "marker inside the grid" is the word at marker +0x10 & 1: bit 0 of the stamp at +0x12 |
| `func_80103AC0`, `func_80104004` | plan unclear | no `return` (result register); the corners are converted with `func_800EE84C` then scaled with `func_800EF334` |
| `func_800D8840`, `func_800D8854` | plan unclear | the index is multiplied by 8 and not checked |

### Glitch candidates and narrowed domains

- `PropertyDefaults::value` / `::flag`: an index outside the 11 entries panics ("property defaults: index N lies outside the table of M entries"); DEVIATIONS row in `integration/deviations.md`, latent (callers pass 1 to 4 and 2). Unit tests cover the panic; the oracle cases stay inside.
- Narrowed domains of the resource world as in `model_draw_resources.toml` (a marker without a model has no animation asset; the descriptor has no animation table). The draw modes are not involved.
- \[A\] The oracle cannot see the dropped return value of `func_801017D0`; the log of the hook call shows the hook's address, and the list given to `draw_with_hook` is the port's own (the original draws into the frame's list).
- \[A\] `K1c2World::set_pre_draw_hook` identifies the hook by function-pointer address (`fn_addr_eq`); it panics for an unknown hook.

### Bridge methods replaced (for the coordinator, D-4a-5; nothing removed)

`PendingFramework::model_cached` is replaced by `model::model_cached` (`func_80103AC0`). The draw call sites of kinds (wave 5) use `set_standard_draw`/`draw_with_message_setup`.

### Changes to code on main

None to production code of other units. Adapter helpers of the group's own world changed: `K1c2World` (new answers for `asset_cached`, the draw distance/fade/frustum setters, the pre-draw hook, the model override and the draw; `ActorInfo::draw_distance`; field `draw_blocks`, `pre_draw_hooks`), `k1c2_resources` (`SceneWorld::far_distance`, `ManagerWorld::map_has`, the draw offset and rotation buffer blocks, `HookWords`); test `populate_resources` (marker input for `prepare_model_override`, draw distance 0 in half of the cases).

### Mutation check

Ticket w10-0001 (58 mutants): caught 58; survived, caught-unit, build-error, not-applied 0. `source hash of the result = source hash of the final tree: yes`.
