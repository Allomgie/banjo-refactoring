## Findings: bt_game_core::actors::framework::animation (from core2/1EDB4D0.c, 1EDDA60.c, 1EDD9C0.c; wave 4a, step K0-g1)

Specification: `verification/specs/bt_game_core/actors/framework/animation.toml`. Adapter: `port_tests/src/actors_framework_animation.rs`, oracle test `port_tests/tests/actors_framework_animation.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80102190` | `Actor::freeze_animation` | 400 | 0 | 0 | the behaviour word random, the flag both ways |
| `func_8010262C` | `bone_overrides_of` | 405 | 0 | 0 | no matrices / capacity 0 (no call), an existing list, a new one |
| `func_80104200` | `ActorAnimations::get` | 403 | 0 | 0 | handle 0, 1 and the last slot; every slot holds a controller |
| `func_80104268` | `ActorAnimations::acquire` | 401 | 0 | 0 | free chain, an empty chain (growth by ten slots), the pose cache of bt_render's controller_pool |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/animation.md` 6 (`animation/{pool,playback,posing,shared}.rs`) | the cut is made (K0-D had kept one file) | the mapping names the four child modules as targets in `integration/mapping_targets.toml`; on a scratch copy of the mapping with them `check_mapping.py tree` and `coverage` report 0 problems; the raw worktree's `tree` reports the four files until the targets are applied | `check_mapping.py tree` |
| `g1/animation.md` F12 (`func_80102394`) | not ported; a `deferred.toml` entry | the function reads the reply pointer as a table, which needs `ReplyRef::AnimationTable` in `messages.rs`, a shared file the step may not edit | the brief (shared files); `integration/pending_func_80102394.md` has the code |
| `g1/animation.md` F38 (`func_8010413C`) | the alias is on `KitState` itself, not on a field | the block `D_80136D10` is the list group 3's search returns as a `Vec` (`search_links.md`); the struct has no field for it | `search_links.md` C12, T-table |
| `g1/animation.md` F4 (`get`) | a slot without a controller answers `None` | the plan leaves it open; the pool's element is an `Option`; a slot in use always holds `Some` | the plan's T5 |
| `g1/animation.md` F6 (`acquire`) | the callback argument and the span flag of the old slot bytes are not kept | `func_8008B518` leaves them; nothing reads them before a setter writes them (\[A\]); the adapter keeps them | `animation.toml` header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80102190` | plan unclear (the parameter's polarity) | the parameter clears the animates bit when non-zero, sets it otherwise: `freeze = clear`, as F35 says |
| `func_8010262C` | unverifiable (rendering) | the lookup, the existing list, the creation and the two setters in the plan's order; `func_800AE080` is called once and its block is used by the creation (the adapter keeps it) |
| `func_80104200`, `func_80104268` | unverifiable (the pool) | `freelist_at` for a non-zero handle; `freelist_next` then `func_8008B518(ctrl, 0)`, the handle stored through the argument last |
| `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C` | [D] site | each returns the address of a static block (or, `func_80104124`, `D_80124400` itself) |
| `func_80102394` | [D] site | `uses_message` bit then `func_8010108C(actor, 0x99, 0)` and `func_80101080()`, else the descriptor's table |

### Findings

- **[Q]** `func_80102394` is not ported (`ReplyRef::AnimationTable` is needed in `messages.rs`): the coordinator
  adds the variant; the code is in `integration/pending_func_80102394.md`; a `deferred.toml` entry waits for it.
- **[A]** A slot without a controller (a free slot) answers `None` from `get`; the original answers the pointer of the
  element. A slot in use always holds a controller, and the callers hold the ids they were given.
- **[A]** The callback argument and the span flag of a recycled slot keep their old bytes in the original and are 0 and
  `false` in the port (nothing reads them before they are set); the adapter keeps the old bytes.
- **[G, latent]** `func_80104200` with a handle beyond the pool reads behind the block: the port panics ("animation handle
  N lies beyond the pool of M slots"), DEVIATIONS §1 (glitch candidate).
- **[E]** The four accessors of static blocks (`func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C`) and the
  two route accessors (`func_801015B0`, `func_801015BC`, model_draw) are merged into fields of `BodyState` and `KitState`; they
  have no Rust function and no oracle entry. \[A\]: nothing else reads the raw storage.
- **[E]** The pool's growth is `FreeListPool::take_slot` (ten slots); the adapter lays the old and the new block out as the
  original's `heap_realloc` leaves them.
- **[D]** The accessors return addresses; `func_80102190` is a matching artifact for a bit set and clear (decomp notes).

### Deferred entries

None closed; one added (`func_80102394`, above).


## Step K1 (wave 4a)

Ported (all written from the plan and the C; **no oracle entry yet**, unit tests only for the pure helpers): `func_80104248` (`ActorAnimations::of_actor`), `func_801042B8` (`acquire_animation`), `func_801042D8` (`release_controller`), `func_80104328` (`release_animation`), `func_80101E14` (`has_passed`), `func_80101F64` (`animation_differs`), `func_80101BE0` (`load_animation`), `func_80101FDC` (`start_animation`), `func_80102424` (`play_animation`) and the K0-blocked `func_80102394` (`animation_table_of`, from the prepared draft, now with the variant on main). Helpers: `with_controller` (F10), `update_animation` (F11, the manager's per-frame call), `apply_entry_flags`.

C lookups: `func_80104248`, `func_80104328`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`, `func_80102424` (plan unclear: the orders; the C and the plan agree). Note: `func_80101F64` compares the controller's index (`s16`) with the entry's `u16`; the port compares as `i32` of both, as C's promotion does.

**Bridge:** `PendingFramework::update_animation` and `release_animation` are **not** removed in this step (see the final report); `update_animation` and `release_animation` exist as the ports the manager will call.


## Step K1-c1 (wave 4a): oracle entries for the K1 functions

Specifications: `animation.toml` (TU `core2/1EDDA60.c`: `func_80104248`, `func_801042B8`, `func_801042D8`, `func_80104328` added) and the new `animation_playback.toml` (TU `core2/1EDB4D0.c`: `func_80102394`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`, `func_80102424`, `func_80101E14`). Adapter `port_tests/src/actors_framework_animation.rs` (`SPECS` lists both), test `tests/actors_framework_animation.rs`.

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `func_80104248` | `ActorAnimations::of_actor` | 400 | 0 | 0 | handle 0, 1, 8 and random in the pool |
| `func_801042B8` | `acquire_animation` | 400 | 0 | 0 | pool growth; the recycled slot keeps its callback argument and span flag |
| `func_801042D8` | `release_controller` | 403 | 0 | 0 | handles 0, 1, 8; the handle is cleared by the adapter |
| `func_80104328` | `release_animation` | 400 | 0 | 0 | |
| `func_80102394` | `animation_table_of` | 600 | 0 | 0 | descriptor table (nullable), message path (bit 19 of +0x78, bit 28 of +0x74), reply pointer nullable; the kind is a callback, the hook a callback |
| `func_80101BE0` | `load_animation` | 607 | 0 | 0 | index 0..3 and the specials 63, 64, 65 (the six low bits are stored, the entry is read with the whole index); entries with and without an animation; playback type 3 |
| `func_80101F64` | `animation_differs` | 607 | 0 | 0 | **mismatch found and fixed** (below) |
| `func_80101FDC` | `start_animation` | 607 | 0 | 0 | the pool's free chain may pass an in-use slot (random case): the adapter keeps the controller's bytes unless the call moved the link |
| `func_80102424` | `play_animation` | 607 | 0 | 0 | every flag alone and together (entries 0..3, 63..65); a controller without a table stops the original with a NULL read at the entry's flags: the adapter maps the port's panic to that stop text; the original's freed controller keeps the smooth-transition write made before the release (the adapter lays the block out so) |
| `func_80101E14` | `has_passed` | 607 | 0 | 0 | time 0, 0.5, 0.999, 1 |

### Mismatches found and fixed

- **`func_80101F64` (`animation_differs`)**: K1's draft compared the controller's *index* (`animation_index`, the one `start` plays) with the entry's animation. The original's `anctrl_getIndex` reads the *animation object's* id (`func_8008C0C0`), which is `AnimationController::animation_id`. Fixed in `animation/playback.rs` (81 of 607 cases differed before).

### C lookups (K1-c1)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80101F64` | mismatch | `anctrl_getIndex(ctrl)` is `func_8008C0C0(ctrl + 0x1C)`, the animation object's id, not the controller's own index word |
| `anctrl_getIndex` | mismatch | returns `AssetId`; the oracle compares it with the entry's `u16` as `i32` of both (the layouts keep the ids in 0..5, so the signedness of `AssetId` is [A]) |


## Step w4a rest (wave 4a): the rest of the animation unit

Worker w2, branch `port/w4a-rest-animation`. Plan: `g1/animation.md`, the rows that K0 and K1 had not ported. Specifications (new): `animation_rest.toml` (TU `core2/1EDB4D0.c`), `animation_pool_init.toml` (`core2/1EDDA60.c`), `animation_pose.toml` (`core2/1EDB4D0.c`), `animation_shared.toml` and `animation_shared_apply.toml` (`core2/1EE73D0.c`). Adapter `port_tests/src/actors_framework_animation.rs` (extended: `SPECS` lists the generic specifications, `SPECS_RESOURCE` the two that need a hand-built case), helper `port_tests/src/actors_framework_animation_world.rs` (a world with the model renderer's up-calls; a helper, no `SPEC`, no registry entry), oracle test `port_tests/tests/actors_framework_animation.rs` (two tests: the generic loop over `SPECS`, and `the_pose_and_the_shared_draw_match_the_original` with the model draw's resource case).

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80104170` | `ActorAnimations::init` | 200 | 0 | 0 | the new block's header and chain (0x21 slots) against `freelist_new`; the cell's old block is left |
| `func_801041A0` | `ActorAnimations::free` | 200 | 0 | 0 | the block is freed, the cell cleared |
| `func_80101CDC` | `set_duration` | 607 | 0 | 0 | actor with and without a controller (handle 0); seconds 0, 0.2, 1, 2.5 |
| `func_80101D0C` | `duration` | 600 | 0 | 0 | 0.0 without a controller |
| `func_80101D4C`, `func_80101D7C` | `set_playback_type` | 600 each | 0 | 0 | the original has no argument for the type: 1 (once) and 2 (loop); one Rust function, two entries |
| `func_80101DAC` | `set_looping` | 600 | 0 | 0 | the bool both ways |
| `func_80101DDC` | `is_stopped` | 600 | 0 | 0 | playback types 0 to 4 |
| `func_80101E4C` | `first_passed` | 600 | 0 | 0 | a list of three times and the terminator; a time of -1.0 among them ends the list early; the adapter maps `None`/`Some(i)` to 0/i+1 |
| `func_80101EE4` | `set_timer` | 607 | 0 | 0 | timer 0, 0.5, 0.999999, 1 |
| `func_80101F24` | `timer` | 600 | 0 | 0 | |
| `func_8010203C` | `entry_duration` | 607 | 0 | 0 | index 0..3 and 63, 64, 65 of a table of 66; no table: 0.0 |
| `func_80102078` | `set_transition_duration` | 607 | 0 | 0 | |
| `func_801020A8` | `set_default_transition_duration` | 600 | 0 | 0 | 0.2 |
| `func_801020DC` | `set_smooth_transition` | 600 | 0 | 0 | the bool both ways (the original tests `== 1`; callers pass 0) |
| `func_80102128` | `play_animation_randomly` | 1752 | 0 | 0 | the frame counter masked (masks 0, 1, 3, 7, 15, -1; values 0 to 3), chance 0, 0.5, 1 (the draw is made only when the frame test passes), index -1 (none) to 3 and 63 to 65 |
| `func_801021BC` | `has_animation_entry` | 607 | 0 | 0 | |
| `func_801022E4` | `animation_id` | 600 | 0 | 0 | |
| `func_80102320` | `timer_within` | 649 | 0 | 0 | both ends inclusive: start 0 to 0.999, end 0 to 1, the timer at 0, 0.5, 0.999999 |
| `func_801023E4` | `entry_flags` | 607 | 0 | 0 | every flag alone and all |
| `func_801026CC` | `set_duration_by_speed` | 789 (3840 with the B-10 values on) | 0 | 0 (41 with the B-10 values on, below) | speed 0, 66.66, 66.666664, 66.66667 (the cheat's threshold), 99.99, 100, 100.01 to 300; the cheat answers yes or no per case; the Vec3f's three floats are passed as three f32 |
| `func_80102204` | `pose_vertices_now` | 800 | 4 | 0 | the model draw's resource case (the traps are float stops of the standard evaluation, both sides stop): no controller (the function returns), controller with and without a second buffer (territory bit 24), the model's sections and the renderer's calls in order |
| `func_8010DAE0` | `configure_shared` | 504 | 0 | 0 | every flag of the entry alone and together, the two random draws (flags 0x800 and 0x400) in order; the animation settings' default mode flag |
| `func_8010DC50` | `acquire_shared` | 504 | 0 | 0 | users 0, 1, 2, 254, 255 (the byte wraps); pool growth; the stub for the bone matrices answers a random handle |
| `func_8010DCB4` | `release_shared` | 504 | 0 | 0 | users 0, 1, 2; with and without a vertex instance |
| `func_8010DD20` | `apply_shared` | 1500 | 12 | 0 | the standard pre-draw runs for real; modes 0 to 3, applied and not, with and without a controller, an instance or not, the skinning word of the model asset (+0x28) |
| `func_8010DEFC` | `reset_shared_applied` | 500 | 0 | 0 | |
| `func_8010DF3C` | `update_shared` | 500 | 0 | 0 | the frame delta, a stopped and a looping controller, timing modes 0 to 2 (the intro synchronisation's step is a stub) |
| `func_8010DF98` | `free_shared` | 500 | 0 | 0 | |

Merged or dropped, no entry: `func_801041C8` (the pool's defragmentation, D-20), `func_8010410C` (alias on `BodyState::taxi_flight`), `func_80104148` (alias on `BodyState::shared_animations`; the original runs for real in every entry of `animation_shared.toml`). `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C` were K0's.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F36 / C34 (`pose_vertices_now<W: ResourceWorld>`) | the bound is `ResourceWorld + ClearBoneMatrixVariant`, a new trait of `animation/posing.rs` | the original ends with `func_800DF41C(0)` (the draw's bone-matrix variant cleared); `ModelRenderWorld::set_bone_matrix_variant` takes a pose buffer (`Self::Buffer`), which cannot be 0; R-D declared no way to clear it | compiler: no `Buffer` value stands for NULL (`PoseBuffers::Buffer: Copy` only). The model-draw unit should fold `clear_bone_matrix_variant` into `ModelRenderWorld` at integration |
| F43 / C41 (`apply_shared<W>`) | the bound is `DrawWorld + GfxWorld + SharedAnimationTable` | `standard_pre_draw` needs `DrawWorld`; `matrix_cursor` is `GfxWorld`'s | compiler |
| F8 / F41 (acquisition of a controller) | `acquire_controller` (`pool.rs`, `pub(crate)`): the world's pose cache and settings around `ActorAnimations::acquire`; K1's `acquire_animation` now calls it | both callers of `func_80104268` (the actor's, and the shared animations') need the same three lines | R-4.12 (repeated block). The only change to a function on main (see below) |
| C40 (`release_shared`) | a slot whose last user leaves without bone matrices panics ("release_shared: the slot has no bone matrices") | the original frees the handle without a test; `func_800ADFE0(0)` reads through NULL (checked in the C, `core2/1E875C0.c`) | C lookup below; glitch candidate, DEVIATIONS row |
| C41 (`apply_shared`) | a model without a skeleton panics ("apply_shared: the model has no skeleton") | the plan's `build_bone_matrices_with_overrides` takes a skeleton, not an `Option`; the original passes the NULL on | glitch candidate, DEVIATIONS row |
| C34 (`pose_vertices_now`) | a controller without a model panics ("pose_vertices_now: the actor has no model", "pose_vertices_now: the actor has no marker") | the original asks the NULL model for its sections | glitch candidate, DEVIATIONS row |
| C34 (the order of `func_800DF330`) | the adapter does not log `func_800DF330`: the specification runs it for real (`allow`), with the word it points to (`D_8012C840`) as a state word | the original calls it before the vertices (`func_80103CDC`), the port's `update_settings_matrices` stands for both it and `func_800AE160`, which come after them; a stub would differ in the order of the log. The function is a getter of a constant address | the C |
| C34 (`set_bone_matrices(None)`) | the world's method is called with `None`; the adapter logs `func_800DF72C(0)` only (no `func_800AE080` lookup) | the original passes the literal 0 | the oracle run (a log difference at call 19 before the fix) |

None of the plan's fixed decisions changed. `SharedAnimationTable` is declared in `animation/shared.rs` (the plan names it as this unit's trait) with the three methods of the plan.

### Changes to code on main and why

- `animation/pool.rs`: `ActorAnimations::init` and `free` added (K1 left them), `acquire_controller` added and called by `acquire_animation` (a pure move of three lines, the oracle entry of `acquire_animation` is green with it), the module doc brought up to date.
- `animation/playback.rs`: the functions F17 to F34 appended, the module doc extended, unit tests (`rest_tests`); nothing of K1's code changed.
- `animation/posing.rs`: `pose_vertices_now`, `ClearBoneMatrixVariant`; `animation/shared.rs`: the functions, `SharedAnimationTable`, unit tests; `animation.rs`: docs and the export of `SharedAnimationTable`.
- `state.rs`: `#[doc(alias)]` `func_8010410C` on `BodyState::taxi_flight` and `func_80104148` on `BodyState::shared_animations` (doc only).
- **Bridge methods the port replaces** (not removed, the coordinator switches the call sites): `PendingFramework::init_animations` (`ActorAnimations::init`), `free_animations` (`ActorAnimations::free`), `reset_shared_animations` (`reset_shared_applied`), `update_shared_animations` (`update_shared`), `free_shared_animations` (`free_shared`); K1's `update_animation` and `release_animation` ports exist already.
- No shared file was edited; no `PendingFramework` method was removed.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8010DD20` | unverifiable (the renderer's calls, the model asset's word) | the vertex mode is the two bits that the first view of the table names `unused` (the second word's high half `& 3`); the applied byte is set only inside the `enabled` block (the plan's row says "w slot +5" without the condition); `*(s32 *)(model + 0x28)` is read and written directly |
| `func_800ADFE0` (via `func_8010DCB4`) | plan unclear (is the handle tested?) | `func_800AE080(0)` answers NULL and `func_800ADFE0` reads `list[6]` of it: the call with handle 0 stops the original |
| `func_80102204` | unverifiable | the order of the calls: `func_800DF330` before `func_80103CDC`, the section calls `func_800B26F0` then `func_800B27E0` as the arguments of the later calls |
| `func_80102128`, `func_801026CC` | plan unclear (parameter order) | `func_8001210C(mask) == value`, then the chance; the floats of the by-value vector are base, slope, minimum |

### Mismatches found and fixed

- `func_801026CC` (`set_duration_by_speed`): 41 of 3840 cases differed with the B-10 values on; all are a slope just above the smallest normal float with a speed above 100: the product is subnormal, the console flushes it to zero, the port keeps it. Not a port fault: the entry switches the values off with a reason, DEVIATIONS §5 row (fragment `deviations_sec5.md`).
- `func_8010DF3C` (`update_shared`): the first run reached `_glintrosyncDll_entrypoint_5` (a controller with timing mode 2): not a mismatch but a missing stub; the specification now stubs the overlay function (1/30) and the adapter answers `intro_sync_delta` with it. Then one case stopped both sides in a float trap (a controller whose subrange has start equal to end, `phase = x / 0`): the port panics where the console traps, but with the controller taken out of the pool (`with_controller`) the state after the stop cannot match the console's partial update. The specification keeps the subrange's start below its end (specials 0, 0.25 and 1, 0.9) and says so in its header.

No divergence between the port and the original was found in a ported function.

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "release_shared: the slot has no bone matrices" | `release_shared` | §1 `func_8010DCB4` (fragment `deviations.md`) |
| "apply_shared: the model has no skeleton" | `apply_shared` | §1 `func_8010DD20` |
| "pose_vertices_now: the actor has no model", "pose_vertices_now: the actor has no marker" | `pose_vertices_now` | §1 `func_80102204` |
| "shared animation N lies beyond the 11 slots" | the shared functions that index a slot | none (R-4.11: the original indexes past its table; unit-tested) |
| "animation entry N lies beyond the table of M entries" | the table readers (K1's `entry_of`) | K1's |

Narrowed domains of the specifications (assumptions, each with its header comment): `applied` is 0 or 1 (O1); the slots of the shared animations hold non-zero bone matrices; the subrange of the pool's controllers has start below end; `func_80102204` and `func_8010DD20` have a marker with a model the cache gives (an actor without one is given no controller / does not animate); the model has a skeleton; the pre-draw's two narrowings (no expression, a draw mode with a hook).

### Deferred entries

None closed, none added.

### Fragments

`integration/mapping.toml` (the four TUs), `deviations.md` (three §1 rows), `deviations_sec5.md` (one B-10 row), `decomp_notes.md` (five rows), `lib_rs.txt` (`pub mod actors_framework_animation_world;`, a helper: no `SPEC`, no registry entry). No `types.toml` (this step adds no struct: the types of the plan's T6 to T13 were K0-D's; `SharedAnimationTable` and `ClearBoneMatrixVariant` are traits), no `deferred.toml`, no `cargo_deps.txt`.

### Mutation check

Runs needed: about twenty runs of the animation oracle test until every entry was green (most functions were green at their first run; the findings above are the exceptions), one run of `gate_full.sh 2 --no-stamp` on the final tree (its result is in the final answer).

Job `w2-0001` (127 mutants, submitted when every function was green; `workers/w2/mut/w2-0001/result.md`): caught 123, `caught-unit` 1, survived 3, `build-error` 0, `not-applied` 0.

| id | mutant | verdict | why |
|---|---|---|---|
| r015 | `set_timer`: the two setters swapped | survived | equivalent: the animation object's timer and the controller's timer are different fields, neither setter reads the other |
| r044 | `set_duration_by_speed`: `speed <= 100.0` for `speed < 100.0` | survived | equivalent: at a speed of exactly 100 the excess is 0 and both branches give the base |
| r049 | `set_duration_by_speed`: `seconds <= minimum` for `seconds < minimum` | survived | equivalent: at equal values the minimum and the duration are the same float |
| r114 | `slot_index`: `index <= 11` for `index < 11` | caught-unit | only a unit test sees it: slot 11 is outside the specification's domain (a slot is 0 to 10, R-4.11); both versions panic (the mutant with an array-bounds message instead of the unique one); the original reads past its table |

Round 2: job `w2-0002` re-runs these four with `expect = "equivalent"` (and the reasons above) on the first three; `workers/w2/mut/w2-0002/result.md`. The mutants cover the comparisons, boundaries, constants, branches, writes and orders of every ported function; the draw (`apply_shared`) is covered by 27 mutants over its modes, its applied mark and the skinning word.

