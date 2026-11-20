## Findings: bt_game_core::actors::framework::{rotation, body, kind, floor} (from core2/1EDC070.c, 1EDC7B0.c, 1EDDC40.c; wave 4a, step K0-g1)

Specification: `rotation_flags_floor.toml`, `rotation_flags_floor_sync.toml` (same directory). Adapter: `port_tests/src/actors_framework_rotation_flags_floor.rs`, oracle test `port_tests/tests/actors_framework_rotation_flags_floor.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80102780` | `Actor::rotation_angles` | 400 | 0 | 0 |  |
| `func_8010279C` | `Actor::set_rotation` | 409 | 75 | 0 | 1e12 and NaN stop (the stores before it are made) |
| `func_80102924` | `Actor::set_target_yaw` | 409 | 18 | 0 |  |
| `func_80102A04` | `Actor::stepped_angle` | 792 | 217 | 0 | angles 50 apart, equal, a turn apart; steps 0, 1, 5, 50, +-2^31 |
| `func_80102BF8` | `turn_yaw` | 427 | 37 | 0 |  |
| `func_80102CF4` | `Actor::facing_target` | 408 | 42 | 0 |  |
| `func_80102D78` | `yaw_towards` | 410 | 0 | 0 |  |
| `func_80102FA0` | `KindFlags::has` | 409 | 0 | 0 |  |
| `func_80102FDC` | `Actor::set_scale` | 405 | 0 | 0 |  |
| `func_80103110` | `Actor::set_active` | 400 | 0 | 0 |  |
| `func_801043D8` | `FloorRecords::of_actor` | 400 | 0 | 0 |  |
| `func_80104410` | `FloorRecords::of_actor_or_spare` | 400 | 0 | 0 |  |
| `func_80104460` | `acquire_floor` | 400 | 0 | 0 | free slots and a full pool (growth by ten slots) |
| `func_80104504` | `release_floor` | 400 | 0 | 0 |  |
| `func_8010486C` | `FloorRecord::set_normal` | 413 | 43 | 0 |  |
| `func_801048E4` | `FloorRecord::normal` | 400 | 0 | 0 |  |
| `func_80104958` | `FloorRecord::set_vertices` | 400 | 108 | 0 |  |
| `func_80104D80` | `brightened` | 430 | 0 | 0 |  |
| `func_80104E24` | `clamped` | 400 | 0 | 0 |  |
| `func_80105390` | `grey` | 400 | 0 | 0 |  |
| `func_80103014` | `sync_marker_rotation` | 400 | 36 | 0 | the marker is a slot of the pool; cube kept or moved |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/rotation_flags_floor.md` F57 (`turn_yaw(factor, max_step, dead_zone)`), F48 | `turn_yaw(factor, dead_zone, max_step)` in the original's argument order | the original passes its second argument as the fourth of `func_800F1FF0` (`turn_towards_damped(current, target, factor, dead_zone, max_step)`): that is the dead zone; the plan's names are in the other order | the C of `func_80102BF8` and `bt_core::math::angle::turn_towards_damped`; the oracle (a swap would differ) |
| `g1/rotation_flags_floor.md` F20, F21, F19 (`floor_tint` helper) | not added | its users (`func_801045AC`, `func_80104780`, `func_80105010`) are K1's | the K0 table |
| `g1/rotation_flags_floor.md` 6 (`rotation.rs`: "the four world functions below it") | `turn_yaw` and `yaw_towards` only | the others (`turn_towards_and_animate`, `turn_randomly`, `align_to_floor`) are K1's | the K0 table |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80102780`, `func_80102CF4`, `func_80102D78` | [D] site | no return / the callee's result / the second register passed on |
| `func_8010279C`, `func_80102924`, `func_80102A04`, `func_80102BF8`, `func_80102BAC` | plan unclear (argument order, the step's types) | the order of `func_800F1FF0`'s arguments (a deviation above); `func_80102A04`'s step is an int compared as a float, negated as an int |
| `func_80102FA0`, `func_80102FDC`, `func_80103014`, `func_80103110` | plan unclear | bit 31 selects the word; the scale is word 14; `func_800EC124(position, marker, rotation)`; the byte +0x7E bit 6 is activity bit 14 |
| `func_801043D8` to `func_80105390` (the floor records), `func_801049B4` (for context) | plan unclear (the formulas) | the pool functions; `func_8010486C` converts per component and truncates to a byte; `func_80104D80`: `scale = 1 - amount * 0.00390625`, `c * scale + amount`; `func_80105390`: the sum of the three ints divided by 3.0f |

### Findings

- **[D]** The plan's names of the damped turn's parameters are in the other order from the original's (a deviation above;
  DECOMP_NOTES).
- **[E]** The record's first two bytes of the packed normal are the free list's link in the original while the slot is free; the
  port keeps the link beside the record (`floor.rs` module doc). The adapter overlays the link on the head and on the free slots.
- **[G, latent]** `func_801043D8`, `func_80104410`, `func_80104504` with an id beyond the pool: the port panics ("floor record N lies
  beyond the pool of M slots"), DEVIATIONS §1 (glitch candidate).
- **[A]** The original crashes (a NULL pool) where the port panics ("the floor pool exists", "the animation pool exists"): the
  oracle cannot compare a bad-address stop with a panic, so the cases keep the pools; unit tests cover the panics.
- **[Q, B-10]** Five functions diverge for angles just above the smallest normal float (DEVIATIONS §5): `b10` is off for them with the
  reason in the specification; `facing_target` and `yaw_towards` need no switch.
- **[A]** The step's `bool`/`i32` narrowings (O1/O5): `Actor::set_active(bool)` (the original tests an int), `stepped_angle`'s step is an `i32`.

### The bridge (stage F) and the shared files

- **PendingFramework** (`world.rs`): the methods `sync_marker` (`func_80103014`) and `release_floor`
  (`func_80104504`) are removed (two doc-and-signature blocks).
- **Stage F's call sites:** `manager.rs` `release_components` (`world.release_floor(actor)` is
  `release_floor(world.framework_mut(), actor)`) and `update_actor` (`world.sync_marker(index)` is
  `sync_marker_rotation(world, index)`); the bounds of `update` and `update_actor` gain `SpatialWorld +
  TriggerWorld + EngineWorld` (the bounds of `markers::place`). The unit-test worlds of `manager.rs` and
  `markers.rs` lose the two methods (`manager.rs` gains the grid, props and triggers `update` now needs).
- **Stage F's specifications:** `manager.toml` runs `func_80103014` (with `func_800EC124`, `func_800EC0EC`,
  `func_800EC058`, `func_800EC030`, `func_800EE904`) and `func_80104504` (with `freelist_erase`) under
  `allow` instead of as stubs; the cube grid and the triggers stay stubs (`func_800BD97C` answers the
  markers' cube 0, `func_800CDFD0`). The test gives the actors no floor record and the markers cube 0 in the
  grid; the moves between cubes and the release of a record are compared in `markers.toml` and
  `rotation_flags_floor*.toml`. The adapters of `markers` and `manager` lose the two methods; the manager's
  gains `TriggerWorld`, the props of the case and `cube_id_at`.
- **Stage F's four oracle tests** (array, messages, markers, manager): 0 mismatches in every function (4800,
  4400, 14000 and 9200 cases).
- **Other shared files touched (and why):** `kind.rs` (`KindFlags::has`, the step's), `state.rs` (the
  `doc(alias)` of the merged accessors), `animation.rs` (cut into `animation/{pool,playback,posing,shared}.rs`).
  In the runner: `render_animation.rs` (nine items made `pub(crate)` for the animation adapter), `lib.rs` (the
  `pub mod` lines). No other shared file.

### Narrowed domains and glitch candidates (this report's plan)

- Narrowed to `bool` (O1/O5, no panic: the type holds the callers' values): `Actor::set_active(set)`.
- Glitch candidate with a panic message and a DEVIATIONS row: the floor pool's out-of-range id (above).


## Step K1 (wave 4a)

15 functions: `func_801027F4` (`Actor::drawn_rotation`), `func_8010297C` (`Actor::set_target_yaw_randomly`), `func_80102B2C` (`Actor::turn_yaw_by`), `func_80102D98` (`turn_randomly`), `func_80102844` (`turn_towards_and_animate`), `func_80102F74` (`kind::kind_has`), `func_80104544` (`FloorRecords::has_valid`), `func_80104580` (`invalidate_floor`), `func_801049B4` (`FloorRecord::colour_at`), `func_801045AC` (`store_floor_hit`), `func_80104668` (`floor_placement`), `func_8010518C` (`floor_collision_flags`), `func_80104E78`, `func_80104F2C`, `func_80105010` (`probe_floor`, `probe_floor_if`, `probe_floor_ahead`).

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `func_801027F4` | `Actor::drawn_rotation` | 400 | 0 | the scratch buffer `D_80135AA0` is a state block; the reference is compared |
| `func_8010297C` | `Actor::set_target_yaw_randomly` | 454 | 0 | the rng's four words are state; `b10` is switched off with the reason of `func_80102924` (the wrap's subnormal flush; with the specials on 499 of 1372 cases differ) |
| `func_80102B2C` | `Actor::turn_yaw_by` | 413 | 0 | the step 3e9 and NaN stop before the store (53 traps) |
| `func_80104544` | `FloorRecords::has_valid` | 400 | 0 | |
| `func_80104580` | `invalidate_floor` | 400 | 0 | |
| `func_8010518C` | `floor_collision_flags` | 400 | 0 | |

**Ported, not verified by the oracle (no specification entry yet; unit tests only):** `func_80102D98`, `func_80102844`, `func_80102F74`, `func_801049B4` (unit tests: the white flag, equal colours, the interpolation at two vertices), `func_801045AC`, `func_80104668` (unit test), `func_80104E78`, `func_80104F2C`, `func_80105010`. These need the cast stubs (`func_800BEF00`, `func_800AAD28`, `func_800AAAE0`) and the wired `SpatialWorld`; the port is written from the plan and the C and reviewed against the machine code of `func_80104E78` to `func_80105010` only for the order of the calls.

Deviations from the plan: `func_801049B4`'s equal-colour early return skips the grey flag (as the C does); `JointPose` names (see expression). C lookups: `func_801027F4` (the pitch is the negated component), `func_80102844`, `func_8010297C`, `func_80102B2C`, `func_80102D98` (the order of the draws: the chance, then the offset's number), `func_801045AC`, `func_80104668`, `func_80104E78`, `func_80104F2C`, `func_80105010`, `func_801049B4` (kind: unverifiable/plan unclear; nothing contradicted the plan). **\[A\]** `func_80104668`'s first output pair is taken as (yaw, tilt) of `yaw_and_tilt_of_vector` (the order of the two outputs of `func_800F1988`): unverified until its entry exists.


## Step K1-c2 (wave 4a): oracle entries for K1's rotation, flags and floor functions

Adapter: `port_tests/src/actors_framework_rotation_flags_floor.rs` plus the helper module `actors_framework_k1c2_floor.rs` (the floor probes' world and the arms of the new functions). Specifications: `rotation_flags_floor.toml` (gains `kind_has`, `turn_randomly`, `turn_towards_and_animate` and the `func_80103938` alias entry, the frame counter state `D_800459C8`) and the new `rotation_flags_floor_probe.toml` (the floor probes; overlay `subaddiefade` so that the tint setters run for real).

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80102F74` | `kind_has` | 409 | 0 | 0 | the getter is the callback `kind_a.info`; flag words and bit 31 |
| `func_80102D98` | `turn_randomly` | 1345 | 4 | 0 | marker numbers 0, 1, 2, 0x7FFF, 0x8000, 0xFFFF; masks and values; chance 0, 0.5, 1; frame counter 0..0x7FF; `b10` off as `func_8010297C` |
| `func_80102844` | `turn_towards_and_animate` | 400 | 64 | 0 | **only the case without an animation (-1)**; max_step 0.5, 3e9, NaN |
| `func_80103938` | `release_floor` | 400 | 0 | 0 | actor with and without a record |
| `func_801049B4` | `FloorRecord::colour_at` | 1200 | 4 | 0 | three entries (random triangles; triangles of units; vertices and colours 0 and 1 with the position at the origin: first vertex at the position, two equal colours); white and grey flags, three equal colours, all vertices equal (denominator 0); traps leave the components stored before them |
| `func_801045AC` | `store_floor_hit` | 1060 | 556 | 0 | after the fixes below; record in the pool and the spare; normal 1e10, NaN; hit y 1e10, 32768; flags white, grey, both |
| `func_80104668` | `floor_placement` | 400 | 0 | 0 | after the fix below; no valid record, no-placement flag |
| `func_80104E78` | `probe_floor` | 400 | 127 | 0 | hit and miss |
| `func_80104F2C` | `probe_floor_if` | 400 | 58 | 0 | the four flag combinations; unit normals only (see the narrowed domain) |
| `func_80105010` | `probe_floor_ahead` | 400 | 159 | 0 | after the fixes below |

### Mismatches found and the changes to K1's code (all in `floor.rs`)

1. `store_floor_hit` (`func_801045AC`) called the two queries for the last hit's triangle and colours before the first store; the original asks for the triangle, converts and stores its vertices (which can stop), and only then asks for the colours. The port now asks in that order.
2. The same function stored the valid byte after the height's conversion; the machine code stores it before (the conversion can stop between): the port now stores normal, valid, height, flags (read from the machine code of `func_801045AC` and `func_80105010`; the plan's C34 row says "then valid, flags").
3. `probe_floor_ahead` (`func_80105010`) fetched the record (and so reset the spare) only on a hit; the original fetches it before the cast, so a miss leaves the spare reset. Now fetched first. Same two fixes as 1 and 2 for its stores.
4. `floor_placement` (`func_80104668`) put the yaw into the first and the tilt into the second output; the first output of `func_800F1988` is the tilt and the second the yaw (its machine code; the shadow's use, `func_800F1988(normal, shadow+0x44, shadow+0x48)`, agrees: pitch first). Fixed: `rotation.x` is the tilt and `rotation.y` the yaw. The plan's \[A\] (order unverified) is now verified. Its user `shadow.rs` stores the pair as the actor's rotation and needs no change.

`FloorRecord::colour_at` gained a sibling `colour_at_into(position, &mut IntRgb)` that writes the components one at a time (the original stores each interpolated component before converting the next; with a conversion that stops, the first ones are stored: `colour_at` returns by value and cannot show them; the oracle's second and third `colour_at` entries, with tiny triangles, found it: 1 mismatch in 400). `colour_at` is `colour_at_into` on a fresh value.

A private helper `stored_record` (the actor's record after the record's fetch, without a second reset) was added to `floor.rs`.

### Narrowed domains and assumptions

- **Narrowed (stubbed query):** the hit normal of `probe_floor_if` is a unit normal with a horizontal length below 1 (components in -0.7..0.7): a longer one is outside the arcsine table (`slope_pitch_and_roll`), where the original reads past the table (it ends in a float stop where the port panics with the table's message). Real normals come from map triangles and are unit vectors. The other probes keep normals up to 1e10 (the stop is in `set_normal`).
- **Narrowed (pool bytes):** the third byte of a pool slot (the packed normal's z) is drawn in -127..127 for `floor_placement`: -128 gives an XZ length above the table's limit (a record's normals come from `set_normal`, which cannot produce it).
- **\[A\]** `turn_towards_and_animate` is compared without an animation only: the animation start (`func_80102424`, `play_animation`) needs the animation pool and the animation evaluator world; it is compared in `animation.toml`. The call itself (`play_animation(world, actor, animation)` after the facing test) is not seen by this oracle.
- **\[A\]** the packed normal of a pool slot shares its first two bytes with the free-list link in the original; the adapter writes the record's normal over the link for the actor's slot.

### C lookups

| Function | Kind | What the C or the machine code showed that the plan did not say |
|---|---|---|
| `func_801045AC`, `func_80105010` | mismatch | the valid byte's store precedes the height's `trunc.w.s`; the flags are stored after the height (machine code) |
| `func_80104668` | mismatch | `func_800F1988`'s outputs: tilt first, yaw second (machine code) |
| `func_80105010` | mismatch | `func_80104410` is called first (before the cast) |
| `func_801045AC` | mismatch | `func_80104958` (and its query) runs before `func_800AAAE0`'s |

### Mutation check

See the section of the same name in `actors_framework_model_draw.md` (one job over both plans' functions): the floor, rotation and kind mutants (`m31` to `m69`) are all caught, among them the order of the valid byte and the height, the placement's output order, the probes' distances and tints, the colour's guards and flags, the frame test, the chance and the facing tolerance of the random and animated turns, and the kind test.


## Step R-g1 (wave 4a, the rest of `rotation_flags_floor`, worker w10)

22 functions ported, 1 dropped. Specifications: `rotation_flags_floor.toml` (gains the rotation and flag entries and the layouts `ActorFlags`, `Point`), the new `rotation_flags_floor_rest.toml` (tu `core2/1EDDC40.c`, overlay `subaddiefade`: the pool, the floor height and normal, the tint, `floor_height_near`, `align_to_floor`) and the new `rotation_flags_floor_shadow.toml` (the shadow's request). Adapter: `port_tests/src/actors_framework_rotation_flags_floor.rs` (arms, the shadow world) and the helper `actors_framework_k1c2_floor.rs` (the floor world gains `territory_volume_at` and `CollisionWorld`); the oracle test builds the actor array of the shadow spec. No new `pub mod` line (no new adapter module).

| Original | Rust | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `func_801028C4` | `Actor::face_point_damped` | 544 | 25 | 0 | `b10` off (95 of 4000 differ with the values on, all with a value just above the smallest normal float) |
| `func_80102950` | `Actor::set_target_pitch` | 409 | 14 | 0 | `b10` off (38 of 415) |
| `func_80102B6C` | `Actor::turn_pitch_by` | 413 | 62 | 0 | step 3e9, NaN stop before the store |
| `func_80102BAC` | `Actor::turn_yaw_damped` | 436 | 36 | 0 | `b10` off (7 of 760) |
| `func_80102C58` | `Actor::turn_pitch_damped` | 436 | 37 | 0 | `b10` off (15 of 760) |
| `func_80102CA4` | `Actor::pitch_reached` | 400 | 47 | 0 | |
| `func_80102CCC` | `Actor::yaw_reached` | 400 | 38 | 0 | |
| `func_80102D20` | `Actor::facing` | 450 | 49 | 0 | `b10` off (4 of 528) |
| `func_80102D4C` | `Actor::pitch_within` | 408 | 46 | 0 | |
| `func_80102E08` | `align_to_floor` | 400 | 33 | 0 | hit and miss, slope with and without a direction; `b10` off (1 of 400) |
| `func_80102EC0` | `do_nothing` | 400 | 0 | 0 | |
| `func_80102EC8` | `in_territory` | 3 x 400 | 0 | 0 | the query answers -1, 0, any number; group 0 |
| `func_80102F14`, `func_80102F44` | `Actor::take_behaviour_latch`, `take_presentation_latch` | 400 each | 0 | 0 | bit 18 set and clear |
| `func_80102FE8` | `Actor::set_marker_fixed` | 400 | 0 | 0 | |
| `func_80103040` | `shadow_request` (with `update_shadow`) | 400 | 0 | 0 | see C lookups and deviations |
| `func_80104350`, `func_80104378` | `FloorRecords::init`, `free` | 400 each | 0 | 0 | the new block's header and chain; the cell cleared |
| `func_8010473C` | `floor_height` | 2 x 400 | 0 | 0 | with and without the output pointer |
| `func_80104780` | `update_floor_tint` | 2 x 400 | 0 | 0 | with a record (conditions, grey tint, flags drawn); without one and not tinted |
| `func_80105138` | `floor_height_near` | 404 + 400 | 0 | 0 | with and without a position; `b10` off for the first (817 of 3536) |
| `func_801051C8` | `floor_normal` | 400 | 0 | 0 | |
| `func_801043A0` | none | | | | dropped (D-20) |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F41, F48, F49 (`factor, max_step, dead_zone`) | `(factor, dead_zone, max_step)`, as K0 decided for `turn_yaw` | the original passes them as `func_800F1FF0`'s fourth and fifth argument | K0's table; the oracle |
| F25 (`floor_height_near` returns nothing) | returns `Option<f32>`: the height on a hit, `None` on a miss (the coordinator's review turned the output pointer into the result) | the machine code returns the collision query's result (`ch/factory/robot.c` tests it); the C declares `void` | `func_80105138`'s machine code; the oracle |
| F25 (`height: &mut f32` passed to the stub) | the trait method of R-D answers `Option<f32>`, which the port passes on | R-D's declaration (4b's form) | `CollisionWorld::floor_height_between` |
| F32 (`update_shadow` compared as one function) | `update_shadow` = `shadow_request` + `place_shadow`; the oracle compares `shadow_request`, with the shadow kind's entry point (`_chbadshad_entrypoint_1`) as a stub | `place_shadow` is ported but has no oracle entry; its world needs the whole shadow kind (VERIFICATION 6.8: a common entry point) | `rotation_flags_floor_shadow.toml` |
| F6, F7 (adapter) | the original's `freelist_new`/`freelist_free` run for real, the heap is served (I11) | | |

The bridge methods the port replaces (all stay in `PendingFramework`, D-4a-5): `init_floors` (`FloorRecords::init`), `free_floors` (`FloorRecords::free`), `update_floor_tint` (`update_floor_tint`), `update_shadow` (`body::update_shadow`).

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80102CA4`, `func_80102CCC`, `func_80102D4C`, `func_80102EC8`, `func_80105138` | [D] site | no `return`; the callee's result stays in `$v0` (`func_80102EC8`: 1 without a territory, from the machine code; `func_80105138`: the query's result) |
| `func_801028C4` | plan unclear | `func_800F2094` is called after the turn and its result dropped; the target yaw is stored unwrapped |
| `func_80102F14`, `func_80102F44` | plan unclear | the bit is 18 of the word (+0x74 resp. +0x78); a set bit returns 1 and changes nothing |
| `func_80103040` | plan unclear | the descriptor is asked once, inside each of the two placing paths; the link path reads `+0x7C bit 12` or not `+0x64 bit 16` of the linked actor |
| `func_80104780` | plan unclear | the record is fetched before the conditions are tested; the tint's byte store is `(old * 3 + new) >> 2` per component |

### Findings

- **[G, latent]** `func_8010473C` (an actor without a record) and `func_80104780` (a tinted actor without a record) read through the NULL pointer; the port panics with unique messages (DEVIATIONS fragment, glitch candidates).
- **[D]** see the DECOMP_NOTES fragment (no `return` in five functions, the argument order of `func_801028C4`, `func_80105138`'s result).
- **[A]** `FloorRecords::free` without a pool: the original passes NULL to `heap_free`; the port does nothing (the oracle always has a pool).
- **[A]** `func_80105138` runs `func_800C696C` for real with `func_800C6A7C` (the collision query) as the stub; the adapter's `floor_height_between` makes the same cast (start `above`, end `below`, the hit's end height). `func_80102F14` and `func_80102F44` are unconfirmed in meaning (the kind's latch, Q-g1-7).
- **[A]** `face_point_damped`'s dropped call of `func_800F2094` cannot stop after the turn did not (both angles are in `[0, 360]`); the oracle cannot see it (an equivalent mutant).
- **[A]** the oracle compares `shadow_request` only; `place_shadow` is not compared (open since K1).
- **[Q, B-10]** the entries marked `b10` in the specifications diverge only for values just above the smallest normal float (DEVIATIONS 5, latent); reasons in the specs.
- **Domain narrowing:** none. `floor_height`/`update_floor_tint` oracle cases keep a record for the actor (the original reads NULL otherwise: unit tests cover the panics).

### Mutation check

See the final answer of this unit (ticket, verdicts and survivors).

### Runs

Oracle runs until green: 4 (the first with layouts that left pointer words random, then the B-10 reasons, the stub argument of `in_territory` as a `Point*` object, the `b10` of two rest entries). Gate runs: see the final answer.

## rotation_flags_floor-b (worker w10: the mutation check, the unit tests and the gate)

**Rebuild check.** On the new base (`49ed54f`) the port builds, the oracle test of the adapter is green (28893 cases, 0 mismatches) and the port gate is green; nothing had to be fixed. The animation adapter stays in `port_tests/src/lib.rs` (the predecessor's workaround is gone).

**Mutation check** (`scripts/mutants.toml`, 88 mutants). Round 1 (w10-0003): 82 caught, 2 caught by unit tests only (m17, m73), 4 survived (m11, m13, m74, m81). Verdicts after judging each:

| Mutant | Verdict | Why |
|---|---|---|
| m11 (`face_point_damped`: the target yaw wrapped again) | **not equivalent; gap closed** | the predecessor expected it to be equivalent. The yaw from `atan2_degrees` can be exactly 360 (a tiny negative angle added to 360 rounds to 360), and `normalize_degrees(360.0)` is 0 (360 times 1/360 is exactly 1.0 in `f32`). Reachable in play: a difference of one float step in x against a long one in z. The spec now draws it (actor x special 1.0 and z special -500.0, the target special 0.99999994); caught with 7 mismatches. |
| m13 (the dropped `angle_difference_magnitude` call removed) | equivalent (`expect`) | the call repeats the difference the damped turn has just taken: the target yaw is in [0, 360], the turned yaw is its target or wrapped into [0, 360], and the turn itself stops first for a yaw it cannot wrap; the result is dropped and nothing is stored. |
| m17 (yaw tolerance 2) | gap closed | only a unit test saw it. Special value 12.5 added to the angles of the `Actor` layout (a difference of 2.5 from 10), and the new layout `ActorReach` for `func_80102CA4`/`func_80102CCC` draws angles around the tolerance (10, 12.5, 13, 13.5). |
| m14 (pitch tolerance 4) | gap closed | the same (it moved to unit-test-only after the draw shifted). |
| m73 (only the white flag keeps the colour) | gap, left to the unit test | the oracle's colour array draws one special value for all twelve bytes or independent bytes: never three equal vertex colours with different channels, the only input on which the grey flag's keeping of the colour shows. `a_grey_actor_greys_the_floor_unless_the_floor_keeps_its_colour` kills it. The colours also got `range = [0, 255]` besides the specials. |
| m74 (only the grey flag keeps the colour) | equivalent (`expect`) | with the white flag `colour_at` answers white (255, 255, 255), three equal components, and `grey` of three equal components is the same value. |
| m81 (`as u8 + 0`) | equivalent (`expect`) | adding 0 changes nothing. |

`update_shadow`'s call of `place_shadow` has no oracle entry (open since K1) and no mutant: a known gap.

**Unit tests added.** `in_territory` (no territory: true without asking; the group and the volume asked, only -1 is outside), `align_to_floor` (the ray's ends and filter, a miss, a flat floor). Not reachable by a unit test: the slope of `align_to_floor` (`slope_pitch_and_roll` reads the ROM's arcsine index; the oracle compares it, 400 cases) and `update_shadow` (its world needs eight service traits; `shadow_request` is tested, `place_shadow` has no oracle entry).

**Spec changes** (`rotation_flags_floor.toml`, `rotation_flags_floor_rest.toml`): the angles of the `Actor` layout gain the special 12.5, its x and z gain specials, the target of `face_point_damped` gains 0.99999994, the layout `ActorReach` is new, the floor colours gain a range. All entries stay green.

**Finding.** [A, new] `face_point_damped` can store a target yaw of exactly 360 (the wrap would give 0): reproduced, as the original stores it unwrapped.

**Gate.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check`, `cargo doc --no-deps -p bt_game_core` with warnings as errors, runner `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, the oracle test: all pass. `gate_full.sh 10 --no-stamp`: 389 of 390 passed; the one failure is `actors_framework_player_sense` ("no adapter for PlayerSense::noticeable": the runner's `port_tests/src/actors_framework_player_sense.rs` is older than the port's `player_sense.toml`, which holds entries for the "noticeable" functions). Neither file is part of this unit; the coordinator's base needs its adapter updated.

Runs: oracle runs about 12 (the spec changes above, one with a debug print that is removed), gate_full 1, mutation jobs 3 (w10-0003 whole, w10-0004 and the final one `--only`).

