## Findings: bt_game_core::actors::framework::{kit::fade, shadow, kit::audio} (from overlays/su/baddie/fade.c, ch/bad/shad.c, su/baddie/audioquick.c; wave 4a, step K0-g1)

Specification: `presentation.toml`, `presentation_shadow.toml`, `presentation_audio.toml` (same directory). Adapter: `port_tests/src/actors_framework_presentation.rs`, oracle test `port_tests/tests/actors_framework_presentation.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `subaddiefade_entrypoint_0` | `Actor::alpha` | 400 | 0 | 0 |  |
| `subaddiefade_entrypoint_2` | `Actor::start_fade_in` | 400 | 0 | 0 |  |
| `subaddiefade_entrypoint_5` | `Actor::start_fade_out` | 400 | 0 | 0 | all four states |
| `subaddiefade_entrypoint_9` | `Actor::tint_as` | 400 | 0 | 0 |  |
| `func_80800450_subaddiefade` | `grey` | 400 | 0 | 0 |  |
| `func_8080082C_chbadshad` | `remove` | 400 | 0 | 0 | 1 to 4 actors, a link in three quarters, the id 0x243 in a quarter |
| `subaddieaudioquick_entrypoint_0` | `set_source_mode` | 400 | 0 | 0 |  |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/presentation.md` 9 (one specification per plan) | three specifications: `presentation.toml` (fade, overlay `subaddiefade`), `presentation_shadow.toml` (overlay `chbadshad`), `presentation_audio.toml` (overlay `subaddieaudioquick`) | a specification loads one overlay; the functions lie in three | VERIFICATION §4 |
| `g1/presentation.md` F51 (`func_80800450_subaddiefade` merged into `grey`) | compared in `presentation.toml` and in `rotation_flags_floor.toml` | each original stays in the specification of its own TU | PORTING_GUIDE 6.7 |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddiefade_entrypoint_9` | [D] site | writes the tint widened to integers through the second argument; no return |
| `subaddiefade_entrypoint_0`, `_2`, `_5`, `func_80800450_subaddiefade` | plan unclear (the bit positions) | byte +0x79's low two bits are the fade state; `_2` sets 1, `_5` ORs 3; the grey's body is `func_80105390`'s |
| `subaddieaudioquick_entrypoint_0` | unverifiable (I/O) | `func_800C3418(sound, 1)` then `func_800C32C4(sound, 0x40)` for a positional source, else `func_800C3418(sound, 2)` |
| `func_8080082C_chbadshad` | unverifiable (I/O) | the owner is the actor of the shadow's link, its link word cleared; the shadow is marked by `func_800FFAB0` |

### Findings

- **[E]** `func_80800450_subaddiefade` and `func_80105390` are one function, `grey`; each original is compared against it in its
  own specification.
- **[A]** The mode argument of `subaddieaudioquick_entrypoint_0` is an int that is only tested; the port takes a `bool` (its callers pass
  bit 0 of the territory word).
- **[E]** `shadow::remove` clears the owner's link first and marks the shadow after, as the original (the shadow's own link
  is read before and left to `mark_for_deletion`).


## Step K1 (wave 4a)

Ported (no oracle entry yet): `subaddiefade_entrypoint_11` (`kit::fade::set_tint`), `_12` (`set_tint_components`), `subaddieaudioquick_entrypoint_1` (`new_one_shot`), `_2` (`play_one_shot`), `subaddieskeleton_entrypoint_4` (`point_buffer_of`), `func_8080078C_chbadshad` (`settles_this_frame`), `func_8080086C_chbadshad` (`cast_to_floor`), `func_8080028C_chbadshad` (`settle_on_floor`), `chbadshad_entrypoint_4` (`spawn_deferred`, `spawn`), `chbadshad_entrypoint_1` (`place_shadow`), `func_80800664_chbadshad` (`refresh`). **Not ported: `subaddievolume_entrypoint_0`** (needs the hit volumes' decoder and the matrix-stack calls, which no K0 declaration provides; out of capacity).

Deviations from the plan: `new_one_shot` takes `Option<&Vec3>` (the plan's `&Vec3`), because `play_one_shot`'s position is optional (P2-10) and the original passes it on. `ShadowWorld` is declared in `shadow.rs` as a bound bundle without `DrawWorld`, which only the draw hook (not in this step) needs. `KitScripts` numbers the five scripts 0 to 3 in the plan's order (a place in the world's table, O14). Findings: **[D]** `subaddiefade_entrypoint_11` and `_12` and `subaddieaudioquick_entrypoint_2` rely on argument registers (see DECOMP_NOTES fragment).


## Step K1-c1 (wave 4a): oracle entries

Specifications: `presentation.toml` (overlay `subaddiefade`), `presentation_audio.toml` (overlay `subaddieaudioquick`), the new `presentation_skeleton.toml` (overlay `subaddieskeleton`). Adapter `port_tests/src/actors_framework_presentation.rs` (`SPECS` lists four specifications), test `tests/actors_framework_presentation.rs`.

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `subaddiefade_entrypoint_11` | `kit::fade::set_tint` | 409 | 0 | 0 | territory bit 2 (grey) set and clear; components 0, 1, 3, 128, 255, 256, -1 and the `i32` limits (the low byte is stored; the grey is the sum divided by 3) |
| `subaddiefade_entrypoint_12` | `kit::fade::set_tint_components` | 1129 | 0 | 0 | the same specials on each of the three components (every combination); `func_800EFA88` (the builder of the integer vector) runs for real |
| `subaddieaudioquick_entrypoint_1` | `kit::audio::new_one_shot` | 400 | 0 | 0 | territory bit 0 (positional) set and clear; the script runner's source 0 (none) and any other; the position is an object of the case |
| `subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot` | 403 | 0 | 0 | as `_1`, plus the sound word (100, 101, 59999 and random); the call order (script on the source, then play) is in the log |
| `subaddieskeleton_entrypoint_4` | `kit::skeleton::point_buffer_of` | 400 | 0 | 0 | marker with and without a buffer; descriptor flag word with bit 1 set and clear (`func_80102F74` and the getter callback run for real); the shared buffer's address is the result |

Mismatches found: none in these five.

### Assumptions \[A\]

- The position of `new_one_shot`/`play_one_shot` is never NULL in the cases (the oracle passes a vector object): the port's `None` path (P2-10) is not compared; there the original passes a NULL pointer on to the sound library, which the stub would log as a pointer argument.
- `play_one_shot`'s second sound word is a case input; the kit's own script word is the place of `D_808001D0_subaddieaudioquick` in the build.

### C lookups (K1-c1)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddiefade_entrypoint_12` | plan unclear | the C passes no components to `func_800EFA88(rgb)`; the assembly gives it three (the oracle's three integer arguments) |
| `subaddieskeleton_entrypoint_4` | unverifiable (I/O) | `marker->points`, else `func_80102F74(actor, 2) ? func_80104130() : NULL` (`D_80136BF8`) |

### Not done in this step

`func_8080078C_chbadshad` (`settles_this_frame`), `func_8080086C_chbadshad` (`cast_to_floor`), `func_8080028C_chbadshad` (`settle_on_floor`), `chbadshad_entrypoint_4` (`spawn_deferred`), `chbadshad_entrypoint_1` (`place_shadow`), `func_80800664_chbadshad` (`refresh`) have no oracle entry: they need a test world with the floor records, the cutscene test, the ray cast and the deferred queue, and a runner step for a function address as case data. `subaddievolume_entrypoint_0` is not ported (no hit-volume decoder, no matrix-stack up-call; see the K1 section) and not compared. The porter ran out of capacity.


## Step K1-c1b (wave 4a): `subaddievolume_entrypoint_0` ported and compared

Port: `bt_game_core::actors::framework::kit::volume::surface_points` with the decoded hit volumes (`HitBox`, `HitCylinder`, `HitSphere`, `HitVolumes::decode`) and the trait `HitVolumeWorld` (the world hands out the decoded volumes of a section handle; the owner is `bt_game`'s model service). Specification `presentation_volume.toml` (overlay `subaddievolume`), adapter `port_tests/src/actors_framework_presentation.rs` (`SPEC_VOLUME` in `SPECS`), world `port_tests/src/actors_framework_k1c1b_world.rs`, test `tests/actors_framework_presentation.rs` (installs the sine tables; `PRES_ONLY` filters by original).

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `subaddievolume_entrypoint_0` | `surface_points` | 3 x 1936 + 592 | 0 | 0 | four entries: sections with spheres (any boxes and cylinders), with boxes and cylinders, with cylinders only, and a NULL cursor (the throwaway 0). Not drawn (-1); no matrix handle or no section (the points on the bounding sphere: counts `min(3 * per_volume, count)`); per_volume 1 to 4, count 0 to 12, cursor 0 to 7 (the wrap at the end of the list); counts of boxes, cylinders and spheres 0 to 2 each, the bones -1 to 3 (offsets of every possible bone byte are limited in the layouts); mirrored and not mirrored actors (the drawn rotation: the pitch negated; the original's scratch buffer is a state block the adapter writes), scale -4 to 4, rotations -720 to 720. The matrix stack (31 matrices and the pointer) and the random stream run for real on both sides; the stack ends one deeper when the count is reached inside a volume, as the original |

Mismatches found: none. The sphere's two angles are drawn pitch first and yaw second, as in the fallback (the oracle fixes the order the C leaves open).

### What the oracle runs for real, what it stubs

- Real: `func_80103D98` (the section of a marker) with `func_801039A4`, `func_800AE0E8`; `func_801040A8` with `func_800AE080`; `func_800ADE2C` (the bone's matrix inside the block the handle table hands out); `func_80103F38` (the bounding sphere; the actor's first radius is never 0, so `func_80103328` returns at once: the measuring is compared in model_draw.toml); `func_801027F4`; the matrix stack and the vector functions; the random numbers.
- Stubs: `func_8001B798` (the handle table's lookup; the block of bone matrices is an object of the case), `func_800D6B0C` (the model in the cache, nullable), `func_800D62E4` (end of the asset's use; the first argument is logged), `func_800B2824` (the hit-volume section, nullable).
- The port's `hit_volumes_of` and `bone_matrices_of` make no up-call for the second lookup of the block that `func_801040A8` makes, which is the last stub call of the original; the adapter's world makes it when the call is over (`K1World::finish`).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/presentation.md` F67 (bound `W: ResourceWorld`) | `W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + HitVolumeWorld` | the function needs the actor, the stack and random numbers, the model and bone-matrix services and the decoded volumes; `ResourceWorld` adds animations, mesh effects, physics and the bridge, which it never uses; a world that is a `ResourceWorld` and a `HitVolumeWorld` satisfies the bound | the compiler: the test world need not implement the four services |
| `g1/presentation.md` T12 to T15 (the volumes "decoded by `ModelWorld::hit_volumes`") | the trait `HitVolumeWorld::hit_volumes(section)` and `HitVolumes::decode(bytes)` in `kit/volume.rs`; the structs `HitBox`, `HitCylinder`, `HitSphere` next to it | no decoder exists in `ModelWorld`/`bt_assets`, and `world.rs` is shared; the catalogue gives the three types the module `bt_assets::model` (open question in the mapping fragment) | K1's report: no decoder found |
| `g1/presentation.md` F67 (the original's fourth parameter `count`) | the slice's length is the count | the plan's signature | the plan |
| `g1/presentation.md` C43 (no panics named) | three panics (glitch candidates): a section without a volume, a negative cursor, a `per_volume` of 0 or less with points to write | the original reads in front of the volume lists (the first two) or never ends (the last); a hang is not an answer; see the DEVIATIONS fragment | the C: `spheres[volume_count - volume_index - 1]` with no volume, `boxes[box_count - volume_index - 1]` with a negative index, the loop `for (i = 0; i < count;)` that only the inner loop advances |

Changes to K1's code: `metrics::hit_volumes_of` (`func_80103D98`) tests the bone-matrix count only for a marker with a block: the original's `func_800AE0E8` answers 1 for no block (handle 0), so `func_80103D98` goes on and returns the model's section, while the trait's doc says the count is 0 without a block and the port would have returned `None`. Found when the volume's oracle ran `func_80103D98` for real; the mutant of the old form is caught (k088). **Coordinator, at integration:** the trait's doc was the error (K1 had merged `func_800AE0D0`, 0 for no block, and `func_800AE0E8`, 1 for no block, into one method). `ModelRenderWorld::bone_matrix_count` now answers 1 for no block, as `func_800AE0E8`, and `hit_volumes_of` asks for every marker again, as the original does; the porter's `is_some()` guard went, since it skipped the up-call the model_draw oracle (K1-c2) logs as a stub. Same behaviour, both oracles green.

### C lookups (K1-c1b)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddievolume_entrypoint_0` | unverifiable (the matrix stack, the random order) | read in full: `func_80019CD4` resets the stack's top matrix (it does not push), the actor's matrix is built there and copied with `mlMtxGet`; per point `func_80019AA0` pushes the product of the copy and the bone's matrix and `mlMtxPop` pops it, except after the last point (the stack stays one deeper); the cursor is stored at the start of every volume (`volume_index + 1`) and wrapped at the end of the list; box draws: three ranges, the axis (`func_800DC128(0, 3)`), the side (`func_800DC298(0.5)`); cylinder: the angle, then the height; sphere and fallback: pitch, then yaw; the cylinder's rotation x gets 90 degrees; a box turns about its position (`func_80019994`), a cylinder is moved and turned (`func_800198D4`), a sphere is moved (`mlMtxTranslate`); a section with no volume, a negative cursor and `per_volume <= 0` (see the deviations) |
| `func_800AE0E8`, `func_80103D98` | mismatch hunt (plan unclear) | `func_800AE0E8(0)` is 1; `func_80103D98` continues for a marker without a block |

### Assumptions \[A\]

- The bones of the volumes lie in -1 to 3 (the block of the case holds the base matrix and four bones); a bone beside the block reads beside it in the original and is not compared.
- A model of the game has a hit-volume section with at least one volume, a non-negative cursor and a positive `per_volume` at every call (not checked; the panics are for the case it does not).
- The `NULL` actor of the original (result 0) is the caller's test: the port always has an actor. The `NULL` cursor is compared as the port's throwaway cursor.
- The matrix stack at index 29 or lower: a push at the full stack is the matrix stack's own finding (matrix_stack.toml).

### Findings

- **[E]** The matrix stack is used in place: the function resets the top matrix, so the caller's top matrix is lost; it is left one deeper after a return inside a volume.
- **[G]** See the three DEVIATIONS rows (glitch candidates), with the unit tests of their panics.
- **[D]** `func_800AE0E8` answers 1 for no handle (DECOMP_NOTES row).

### Runs

Oracle runs until green: 7 (the stubs' objects are not part of a case that the fuzz codec decodes, so the bones' limits became layout fields; the allowed callees of the matrix and vector code were found by the runner's "left allowed code" reports, three rounds).

### Mutation check (K1-c1b)

See the K1-c1b section of `actors_framework_expression.md`: one job file covers the five functions (the 76 mutants of `hit_volumes_of` (5) and `kit::volume` (71) were caught by the volume entries of the oracle or, for the three panics and the empty section, by unit tests (k118 to k121; k106 timed out in the walk's loop, which counts as caught); k088 survived the first round and is caught after the test world follows the trait's doc for a marker without a block; k096 is equivalent). Tickets `w3-0005`, `w3-0006` and `w3-0007` (the last result, not stale).
