## Findings: bt_game_core::actors::framework (wave 4a, step K1-B: the bridge switch of the ported core)

K1-B ports no function. It removes the six `PendingFramework` methods whose originals K0 and K1 ported and
calls the ports instead (decision D-4a-5).

### Methods

| Method | Original | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `update_animation` | `func_80104248`, `func_8008ADE4` | yes | `manager::update_actor` | `ResourceWorld + ControllerTiming` (update, update_actor) |
| `release_animation` | `func_80104328` | yes | `release_components` | `ResourceWorld` |
| `kind_has` | `func_80102F74` | yes | `run_first_update` | `ResourceWorld` |
| `release_resources` | `func_8010381C` | yes | `release_components`, `release_stale_resources`, `release_all_resources`, `run_first_update`, `spawn::set_lighting_options` | `ResourceWorld` (set/copy_lighting_options, manager functions up to `free`, `settle_actors`) |
| `release_floor_record` | `func_80103938` | yes (`release_floor`) | `release_components` | none |
| `actor_model` | `func_801039E4` | yes (`model_of`) | `markers::marker_model` | `ResourceWorld` |

Not switched (original not ported): `init/free_animations`, `init/free_floors`, `init/free_respawns`,
`init_respawn_delay`, the three shared-animation methods, `update_fade`, `update_respawn`, `update_floor_tint`,
`update_bounce`, `update_shadow`, `model_cached` (`func_80103AC0`), `stop_loop_sound`, `auto_spawn`, `new_cube_prop`,
`remove_cube_prop`, `cube_prop(_mut)`, `draw_actor`.

### Specifications and adapters
- `manager.toml`: `func_8010381C`, `func_80103938`, `func_80104328`, `func_80102F74`, `func_80104248`, `func_8008ADE4` moved from `stubs` to `allow` in the ten functions that reach them; kind-getter/message stubs and `func_80106138` added; descriptor layouts gained the flag words (+0x24, +0x3C); handles the release reaches (vertex instance, surface attachment, animation, floor, marker point buffer, bone matrices) are 0 in layouts and test actors. Adapter: `kind_info` reads the flags; `release_mesh_fx` is the stub `func_80106138`; every other resource-world call is unreachable.
- `markers.toml` (`func_800EC428`): `func_801039E4` real, `func_800D70F8` stub. Actors in the vector get territory bit 3 and behaviour bit 31 set and their marker pointer (layout fields added), so acquisition and custom hits stay out.
- `spawn_respawn.toml` (2 entries) and `spawn_respawn_fade.toml` (1): `func_8010381C` real; `LightActor` got marker and kind, new layouts `LightMarker`, `LightKindInfo`, stubs `kind_a.info`, `a.on_message`.
- Adapter helper `framework_resource_stubs.rs` (macros `unreached_*`); unit-test twin in `test_stubs.rs`. Touches forced by `PendingFramework` implementors: `damage_targets`, `k1c2_resources`, `rotation_flags_floor` (methods removed only).

### Oracle results (0 mismatches everywhere)
manager 9600 cases, markers 14000, spawn_respawn 24000, spawn_respawn_fade 2000; full suite 384/384 (gate_full).
Oracle/gate runs until green: manager 1, markers 4, spawn 2, fade 2, gate 1.

### Limits and decisions to check
1. **Narrowed inputs.** The manager and lighting cases hold no animation, vertex instance, surface attachment, floor record, point buffer or bone matrices (formerly random bytes, hidden by stubs). The oracle thus cannot see `update_animation` or `release_animation` being called with a real controller; their call sites are covered by unit tests in `manager.rs` (the world's animation pool is asked). Follow-up: give the manager world a real animation pool as in `k1c2_resources`.
2. `marker_model` is compared with the acquisition and custom hits switched off by the case.
3. The first `release_floor` in `release_components` (`func_80103938`) is redundant with the later one; its removal is equivalent.

### Deviations from the plan
None. C lookups: `func_8010381C`, `func_80103938`, `func_801039E4`, `func_80102FA0` (mismatch/plan unclear: which fields the real release reads; showed it reads handles at +0x60/+0x80/+0x8C/+0x8E and marker +4/+0x10, which the layouts leave random).

Glitch candidates, narrowed domains, deferred entries closed: none.

### Mutation check
Ticket w3-0001, `workers/w3/mut/w3-0001/result.md`: 15 mutants; caught 9, caught-unit 3, survived 3, build-error 0, not-applied 0.
- caught-unit (gap in the oracle, closed by unit tests in `manager.rs`; the oracle holds no animation, limit 1): `rc-animation-removed`, `update-animation-removed`, `update-animation-condition`.
- survived: `rc-floor-record-removed` (equivalent: the later `release_floor` does the same), `rc-resources-floor-swapped` (equivalent: the two touch disjoint state, the floor handle is 0 in the cases), `rc-animation-sound-swapped` (gap: needs a real controller, see limit 1; the order is unobservable with handle 0).

## K1-Bb: the manager's oracle with real animation controllers, floor records and handles

K1-Bb ports no function. It closes the gap K1-B left (limit 1 above): the manager's and the lighting's cases held the
component handles at 0, so the oracle never ran a real controller or pool under the switched call sites.

### Widened cases
- `manager.toml`: the animation pool `D_80136E70` (9 controllers), the pose cache `D_80126CC0`, the floor pool `D_80136E80` and
  the frame step `D_8012C760` are state words with layouts copied from `model_draw_resources.toml`. The controllers' subranges
  are narrowed (start up to 0.45, end from 0.55): a zero-length subrange traps in the controller step, which
  `bt_render` `controller.toml` compares. The 10 functions that reach the release or the update (`release_components`, `free`,
  `update` twice, `remove_marked`, `release_stale_resources`, `release_all_resources`, `run_first_update(s)`, `settle_actors`)
  list the anctrl, pose-cache and floor functions under `allow` and the stubs `func_800DFCC0`, `func_80100E18`,
  `func_800DBFD8`, `func_800ADFE0`, `func_800D8954` and `_glintrosyncDll_entrypoint_5`.
- Cases: array actors get a vertex instance and a surface attachment in half of the cases, an animation controller and a floor
  record (slots 1 to 8, **never one slot to two actors**) in half; markers get a point buffer and bone matrices in a third each;
  the input actors get the same handles plus the territory bit 3 and the behaviour bits 23, 27 and 28. The pools are decoded from a
  64 KiB stream of their own (the case's 512 bytes are used up by the marker pool, so pool objects were all zeros before; found
  while checking that `func_800DFCC0` was never called) and copied in.
- Adapter: new helper `actors_framework_k1bb_pools.rs` (`Pools`, `load`, `store`, macro `components_world!`) reuses K1-c2's
  `PoolShadow`, `load_anim_pool`/`store_anim_pool` (made generic, behaviour unchanged), `finish_grown_pool` and the floor pool.
  The world answers the release stubs. `framework_resource_stubs.rs` macros were split so a world can implement the release
  methods itself.
- Lighting entries (`spawn_respawn.toml`, `spawn_respawn_fade.toml`): vertex instance, surface attachment, mesh effect, point
  buffer and bone matrices are random, with their stubs; the adapter loads the marker and writes the cleared handles back.
  **Animation and floor stay 0 there**: those worlds hold no pools, and the same `release_resources` runs on real pools in the
  manager's entries.
- Oracle results: manager 9600 cases, spawn_respawn 24000, spawn_respawn_fade 2000, all 0 mismatches. The release stubs are
  called hundreds of times per function (counts printed by the test).

### Mismatches and fixes
- One run mismatched in `update` (the original left allowed code in `func_8008AB84`/`func_8008AC4C`): the anctrl functions were
  missing from `allow` (the TU is not `anctrl.c`). A specification fix, no finding in the port.
- No divergence found in the port.

### Assumptions
- \[A\] A controller or floor slot is held by one actor only. The original frees a slot twice for two actors that share a handle;
  the port's `release_controller` finds the slot empty. The callers never share handles (they come from the pool).
- \[A\] The controllers' subranges never have zero length (see above).

### Mutation check
Ticket w3-0002, `workers/w3/mut/w3-0002/result.md`: 20 mutants; caught 17, survived 3, build-error 0, not-applied 0.
The four mutants that were only caught by unit tests or survived (`rc-animation-removed`, `update-animation-removed`,
`update-animation-condition`, `rc-animation-sound-swapped`) are now caught by the oracle (`manager`). New mutants
(`update-animation-animates-removed`, `-negated`, `rc-animation-first`, `rc-animation-after-floor`) are caught.
Survivors, all equivalent: `rc-floor-record-removed`, `rc-second-floor-removed` (the floor release makes no up-call, and the
other release of the same record still runs before the function ends) and `rc-resources-floor-swapped` (the release of the
resources skips an already released floor; same pool effect, no up-call in between).
source hash of the result = source hash of the final tree: yes.

### Deviations from the plan
None. C lookups: `func_8008A990` (mismatch: the intro-sync step is a stub call, the timing mode is the two bits 4..3), showed
nothing the plan lacks.

## bridge-B2 (wave 4a): the bridge switch of rotation_flags_floor, presentation sound_shadow and damage_targets

bridge-B2 ports no function (decision D-4a-10). It removes the `PendingFramework` methods whose originals three rests
ported and compared, and calls the ports instead; the originals run for real in the manager's and the markers' oracles.
Each original is ported on main (`grep 'doc(alias = ...)'`): `func_80104350` (`FloorRecords::init`) and `func_80104378`
(`FloorRecords::free`) in `floor.rs`, `func_80104780` (`update_floor_tint`) in `floor.rs`,
`subaddieaudioloop_entrypoint_2` (`stop_loop_sound`) in `kit/audio.rs`, `func_8010A79C` (`draw::draw_actor`),
`func_80103040` (`body::update_shadow`) in `body.rs`.

### Methods

| Method | Original, port | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `init_floors` | `func_80104350`, `FloorRecords::init` | yes | `manager::init` (`world.framework_mut().floors.init()`) | none |
| `free_floors` | `func_80104378`, `FloorRecords::free` | yes | `manager::free` | none |
| `update_floor_tint` | `func_80104780`, `floor::update_floor_tint` | yes | `manager::update_actor` (takes the framework) | none |
| `stop_loop_sound` | `subaddieaudioloop_entrypoint_2`, `kit::audio::stop_loop_sound` | yes | `manager::release_components` | `SoundWorld` added to `release_components`, `free`, `remove_actor`, `remove_marked`, `run_first_updates`, `settle_actors` |
| `draw_actor` | `func_8010A79C`, `draw::draw_actor` | yes | `markers::draw_actor` (the only call site) | `ActorWorld` (narrower: `PendingFramework` dropped) |
| `update_shadow` | `func_80103040`, `body::update_shadow` | **no** | `manager::update_actor` stays `world.update_shadow(index)` | |

**Why `update_shadow` stays.** The port is `shadow_request` followed by `place_shadow`, and `place_shadow` needs a
`ShadowWorld` (collision casts, cutscene, path followers, the deferred queue, the floor) plus the overlay `chbadshad`
with about sixty allowed functions, the queue's state words and the floor-cast stubs: the world of
`presentation_sound_shadow_chain`. The manager's cases hold none of it, and its actors have random blob-shadow bits, so
the original would call the placement for real. A narrowing of the cases (no blob shadow) would leave the call
unobservable. The method, its doc and the call site stay; the `PendingFramework` doc names it. A follow-up can switch it
once the manager's adapter has the chain's world (reuse `actors_framework_presentation_sound_shadow_chain.rs`), widening
`update`/`update_actor` by `ShadowWorld`.

`PendingFramework` implementors changed (methods removed only, plus `update_shadow` kept where it was): the unit-test
worlds of `manager.rs` (`TestWorld`, which also gained `SoundWorld`) and `markers.rs` (`GridWorld`), and in `port_tests`
the adapters `actors_framework_damage_targets`, `damage_targets_rest`, `rotation_flags_floor`, `markers`,
`spawn_respawn`, `search_links_world`, `search_links_kit`, `search_links_find`, `k1c2_resources`,
`animation_world`, `navigation_world`, `presentation_sound_shadow_chain`. Nothing else of the other plans' adapters,
specifications or Rust files was touched (spawn_respawn, autospawn_snapshot, item_joy, model_draw and fade rests: only
their `PendingFramework` lists; `spawn_respawn` and `navigation_world` also lost an unused `DisplayList` import).

### Specifications and adapters
- `manager.toml`:
  - `func_800FF390`: `func_80104350` from `stubs` to `allow`.
  - `func_800FF564`: `func_80104378` to `allow`.
  - `func_800FF62C` and `func_800A5CFC`: `func_80104780` to `allow`, with its callees (the colour helpers, `freelist_at`,
    the sqrt and the fade overlay's `func_80800450_subaddiefade`).
  - `func_800FF4A4`, `func_800FF564`, `func_800FFB74`, `func_801001D8`, `func_801002C0`: the loop sound's stop moves to
    `allow` (`subaddieaudioloop_entrypoint_2` and `_3`); its one callee `func_800C2FDC` is a stub.
  - `overlays` gained `subaddieaudioloop` and `subaddiefade`.
  - A loaded overlay turns the loader stub of its entry points into the real function, so the stub of the fade's update
    (`_subaddiefade_entrypoint_7`) is now declared qualified-free as `subaddiefade_entrypoint_7` (a stub of the overlay's
    function, as I20 allows): the first run with `subaddiefade:*` allowed ran the fade for real and the candidate's stub
    disagreed.
- `markers.toml` (`func_800EC7D4`): `func_8010A79C` real, with `func_80100368` and `func_80081D34`; stubs `kind_a.info`,
  `kind_b.info`, `a.draw`, `b.draw`; layouts `ActorInfoA`/`ActorInfoB`; the vector's actors gained their kind (+0x10, a
  callback), the lifecycle (+0x64) and the activity (+0x7C) words.
- Adapter `actors_framework_manager.rs`:
  - `SoundWorld` (`finish_source` is the stub `func_800C2FDC`, the rest unreachable).
  - The world looks at the framework in `framework_mut` for two things the original leaves behind: the last actor before an
    erase (the bytes behind the new end, taken at the marker free's first up-call; formerly captured at the stop of the
    loop sound, which is no up-call any more), and the floor pool before `FloorRecords::free` drops it.
  - `init` stores the floor pool's new block after the animation pool's; `free` frees the pool's block with the bytes of the
    last look (`store` of `actors_framework_k1bb_pools.rs` takes the pre-free pool; new `store_new_floor_pool`).
  - Unit-test twins in `manager.rs`: the loop sound stop, the tint call.
- Adapter `actors_framework_markers.rs`: `kind_info` (the getter's stub), the draw hook (the callback's stub), the actor's
  kind, lifecycle and activity read; test `actors_framework_markers.rs` sets the kind words and draws the lifecycle and
  activity words (special values in half of the cases for `draw_actor`).

### Oracle results (0 mismatches everywhere)
manager 9600 cases (`func_800FF390` 1600 stub-and-heap calls, `func_800FF564` 14315 calls, `func_800FF62C` 9067,
`func_800A5CFC` 9199), markers 14000 cases. Full suite `gate_full.sh 12 --no-stamp`: green (394 passed, 261 s).
Oracle runs until green: manager 4 (first: the loop sound's overlay entry `_3` not allowed; second: `subaddiefade:*` allowed ran
the fade for real; third: green), markers 1, gate_full 1.

### Assumptions \[A\] and limits
1. \[A\] The oracle compares `update_shadow` through its stub only (it was not switched).
2. \[A\] The floor tint's traps (float to int) are not reached in the manager's cases (positions and colours in range);
   `rotation_flags_floor_rest` compares them.
3. The draw is compared in 400 cases with the lifecycle and activity words at their special values in half of them;
   `mut` shows the draw is reached (`marker-draw-removed` is caught with 55 mismatches).

### Deviations from the plan
- **INTERFACE §17, bridge row `update_shadow`:** not switched. Evidence: the port's `update_shadow` takes `ShadowWorld`
  (collision, cutscene, deferred queue, path followers, the floor) and the original reaches the overlay `chbadshad`; see
  above. Permitted by the brief (keep one method when its world cannot be built in reasonable size).

### C lookups
None.

### Glitch candidates, narrowed domains, deferred entries closed
None. Fragments: none needed (no new module, no type, no new finding for DEVIATIONS or DECOMP_NOTES, no deferred change, no
new adapter module for `lib.rs`).

### Mutation check
Job `w12-0001` (`workers/w12/mut/w12-0001/result.md`): 17 mutants of the call sites (each switched call removed, moved against
its neighbours, made conditional, and the draw's call removed): caught 10, survived 6, build-error 1, not-applied 0. Round 2,
job `w12-0002` (`workers/w12/mut/w12-0002/result.md`, only the six survivors and the rewritten build-error mutant, all with
`expect = "equivalent"` and a reason): 7 expected-equivalent. The source hash of the last result equals the final tree's.

| id | mutant | verdict | why |
|---|---|---|---|
| init-floors-before-animations | `init`: the two pools made in the other order | survived | equivalent: owned values, no up-call between; the blocks' order in the heap is the adapter's (as the original allocates) |
| init-floors-after-paths | `init`: the floor pool after the path followers | survived | equivalent: the floor pool's make has no up-call, the path stub's log does not depend on it |
| free-floors-before-animations | `free`: the two pools freed in the other order | survived | equivalent: as above for the frees |
| free-floors-after-paths | `free`: the floor pool after the path followers | survived | equivalent: as above |
| rc-loop-sound-after-floor | `release_components`: the stop behind the second floor release | survived | equivalent: the floor release makes no up-call and touches state the stop does not |
| update-tint-before-respawn | `update_actor`: tint and respawn update swapped | survived | equivalent: the respawn update is a stub that reads nothing of the tint |
| update-tint-before-shadow (was `update-tint-after-bounce`, a borrow error) | `update_actor`: the tint behind the marker block | survived | equivalent: the marker block's calls read neither the tint nor the floor pool |

Caught: floors init/free removed (400 mismatches each), the stop removed, moved before the animation release and doubled
(`free` and `release_components` entries), the tint removed, negated, unconditional and doubled after the fade, and the
draw removed (55 mismatches in `markers`).

## bridge-B3 (wave 4a): the bridge switch of model_draw, props_core_a, presentation fade, autospawn_snapshot and presentation draw

bridge-B3 ports no function (decision D-4a-10). It removes the `PendingFramework` methods whose originals the rests
ported and compared, and calls the ports instead. Each original is ported on main (`grep 'doc(alias = ...)'`):
`func_80103AC0` (`model::model_cached`), `suautobaddies_entrypoint_1` (`auto_spawn::broadcast_cutscene`),
`func_800E99E0` (`props::storage::new_marker_prop`), `func_800E9AC0` (`props::storage::remove_prop`),
`subaddiefade_entrypoint_7` (`kit::fade::update_fade`), `subaddieskeleton_entrypoint_0` (`kit::skeleton::bone_position`)
and `subaddieskeleton_entrypoint_2` (`kit::skeleton::drawn_point`).

**Result in one line.** Switched: `model_cached`, `auto_spawn`, `cube_prop`, `cube_prop_mut`. Kept, each with its reason
below: `update_fade`, `new_cube_prop`, `remove_cube_prop`, and the two local traits `shadow::BonePositions` and
`kit::stun_fx::DrawnPoints`. The brief allows keeping a method whose oracle world cannot be built in reasonable size
(item 3 of "Per switched method"); what a follow-up needs is stated for each.

### Methods

| Method | Original, port | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `model_cached` | `func_80103AC0`, `model::model_cached` | yes | `manager::release_stale_resources` | none (`ResourceWorld` has `ModelWorld`) |
| `auto_spawn` | `suautobaddies_entrypoint_1`, `auto_spawn::broadcast_cutscene` | yes | `manager::settle_actors` | `CutsceneWorld` added to `settle_actors` |
| `cube_prop`, `cube_prop_mut` | none (reads and writes of the cube prop array) | yes | `markers.rs` (`add_to_cube`, `move_between_cubes`, `set_prop_position`, `prop_position`, `cached_radius`, `radius`, `set_prop_flag`, `clear_prop_flag`, `replace_prop_flag`, `prop_flag`), `model.rs` (`model_of`, `set_model_keeping_animation`), `kit/find.rs`, `kit/route.rs`, `kit/custom_hits.rs`, `kit/draw_2_5d.rs` | `PendingFramework` dropped where nothing else needed it, see "Bounds" |
| `update_fade` | `subaddiefade_entrypoint_7`, `kit::fade::update_fade` | **no** | `manager::update_actor` stays `world.update_fade(index)` | |
| `new_cube_prop` | `func_800E99E0`, `props::storage::new_marker_prop` | **no** | `markers::add_to_cube` stays `world.new_cube_prop(cube)` | |
| `remove_cube_prop` | `func_800E9AC0`, `props::storage::remove_prop` | **no** | `markers::move_between_cubes` and `markers::free` stay `world.remove_cube_prop(..)` | |
| `BonePositions::bone_position_of` | `subaddieskeleton_entrypoint_0`, `kit::skeleton::bone_position` | **no** | `shadow::place_shadow_at_bone`, `place_shadow_by_state` | |
| `DrawnPoints::drawn_point` | `subaddieskeleton_entrypoint_2`, `kit::skeleton::drawn_point` | **no** | `kit::stun_fx::update_stun_fx` | |

A `&CubeProp` call site became a value read (`world.framework().props.prop(prop)`), a `&mut CubeProp` call site an
`update_prop` closure (`world.framework_mut().props.update_prop(prop, |entry| ..)`); the closure runs once, so the
order of the reads and writes is the original's. `add_to_cube` keeps the random number between the two stores.

**Why `update_fade` stays.** The fixed-step fade ends a fade out with deletion by asking the actor's respawn record
(`set_respawn_state(.., WAITING)`, the original's `func_80107070`). The manager's cases give every actor random
presentation and alpha words, so the update reaches that call; the original's `func_80107070` would have to run for real
(an `allow`), and its callees are the record's state machine: `begin_wait` calls the marker's sync (`restore_home`), the
floor, the prop flag, the map's level and the respawn delay, so the manager's world would need the cube grid, the props
and the map table (`ManagerWorld`) answered like the original. The rest `presentation_fade` solved the question for one
actor with two dry runs of the port (a record in the waiting state, or none) and the stub's answer; that does not carry
to the manager's whole update loop. The method, its doc and the call site stay. A follow-up needs the respawn chain's
world of `spawn_respawn_state` in the manager's adapter (the brief's own example for a method to keep).

**Why `new_cube_prop` and `remove_cube_prop` stay.** The ports push onto and take from the pool of cube props
(`RunPool`, in the served heap: it grows and shrinks by new heap blocks) and the cube's range (the cube is a pointer to
four halfwords in the original). The callers of the two methods are the marker functions of `markers.toml` and the
spawns of `spawn_respawn_*`, `rotation_flags_floor_sync` and the manager's marker free: five specifications whose cubes
are plain words of stubs (`func_800BDBC4`, `func_800BDB9C`, `func_800BDC44`, `func_800BD948`) and whose props are
objects the stub of `func_800E99E0` hands out. Running `func_800E99E0` and `func_800E9AC0` for real needs, in each of the
five: a state word for the pool (`PropPoolRef`, as `props_core_a.toml`), the cubes as objects (`Cube`, four halfwords)
instead of words, the pool's heap functions and `func_800BE4C4` (the re-pointing of the markers) in `allow`, a test that
shapes the pool, the cube's range and the marker's prop so that the original's removal is valid (the pool's free runs,
the range containing the prop), and the adapters' `props` maps replaced by the pool's bytes with the heads swapped as
`actors_framework_props_core_a.rs` does (`swap_head`, `load_pool`, `finish_pool`). I judged that not to be of reasonable
size for this unit and kept the two methods; **a follow-up unit can switch them**. This step is the first half of it:
since now the adapters install their props as elements of `framework.props.props` (`actors_framework_bridge_b3`), only
the pushes and the removal are left. The accessors were switched without them: a prop that `new_cube_prop` hands out is
element `k` of the array (the adapter holds all of the case's props, the stub's objects included, in the array from the
start), and the caller fills it in through `update_prop`.

**Why the two local traits stay.** `BonePositions` is called by the shadow's placement chain
(`presentation_sound_shadow_chain.toml`: `place_shadow_at_bone`, `place_shadow_by_state`). `kit::skeleton::bone_position`
needs a `ResourceWorld` (`model_of`, the bone matrices, the skeleton section, the model's joint positions), so the
chain's world (`LoopWorld`) would need `AnimationWorld`, `ModelRenderWorld`, `MeshFxWorld`, `PhysicsWorld` and a real
`ModelWorld` answered like the original's `model_of` chain: the world of `actors_framework_presentation_draw.rs`
(`DrawWorld`, several hundred lines). I tried the switch first: the first compile error is exactly that bound.
`DrawnPoints` is called by `update_stun_fx` (`presentation_sound_shadow_fx.toml`, `_fx_tie.toml`);
`kit::skeleton::drawn_point` needs the actor array, the marker pool with its point buffers and `EngineWorld::model_points`
over the original's memory (`skeleton_world` of the draw adapter), none of which the fx oracles' single actor has. Both
traits keep their doc and the module \[E\] notes; the switch is the follow-up's.

### Bounds

- `ResourceWorld` and `FadeWorld` keep `PendingFramework`.
- Dropped, because the function needed `PendingFramework` only for `cube_prop`: `SpriteDrawWorld` (the brief),
  `ShadowWorld`, `kit::chase` (three functions), `kit::section` (one), `kit::store` (one), `kit::route` (`SteerWorld`,
  `markers_in_cube`), `kit::find` (`markers_in_cube`, `actors_near`), `kit::custom_hits::target_sphere`,
  `spawn::assign_target_class`, `snapshot` (two functions), `respawn::begin_vanish`, and in `markers.rs` the functions
  that neither push nor remove (`set_prop_position`, `prop_position`, `prop_position_f32`, `cached_radius`, `radius`,
  `bounds`, `set_prop_flag`, `clear_prop_flag`, `replace_prop_flag`, `prop_flag`).
- Widened: `CutsceneWorld` for `manager::settle_actors`; `PendingFramework` stays for the other marker functions.

### Specifications and adapters

- `manager.toml`:
  - `func_800FFD10` (`release_stale_resources`): `func_80103AC0` from `stubs` to `allow`; the stub of its callee
    `func_800D6C34` (the asset cache's test, `i32` to `i32`, `random_bool`) takes its place.
  - `func_801002C0` (`settle_actors`): `_suautobaddies_entrypoint_1` from `stubs` to `allow` as
    `suautobaddies_entrypoint_1`, with `func_80101080`, `func_800DC298` and `func_800DC0C0` (the callees the rest's
    specification allows); `_glcutDll_entrypoint_18` (the cutscene's id, `random`) is a new stub; `func_8010108C` and the
    array walkers were already allowed. `overlays` gained `suautobaddies`.
- No other specification lists a switched original under `stubs` (`grep` over `verification/specs`): the specifications
  of `markers`, `spawn_respawn_*` and `rotation_flags_floor_sync` list `func_800E99E0` and `func_800E9AC0`, which stay.
- Adapter `actors_framework_manager.rs`: `ModelWorld::asset_cached` is the stub `func_800D6C34`; `CutsceneWorld::cutscene_id`
  is the stub `_glcutDll_entrypoint_18`; the case's props are installed as elements of `framework.props.props` and read
  back. The `update_fade` and `remove_cube_prop` stubs are as before.
- New helper `actors_framework_bridge_b3.rs` (`install`, `add`, `collect`): the case's props by object as the array's
  elements. It needs a `pub mod` line in `lib.rs` (a helper, no registry entry: `integration/lib_rs.txt`).
- Adapters that lost methods or moved their props into the array (every implementor of `PendingFramework`):
  `markers`, `damage_targets`, `damage_targets_rest`, `rotation_flags_floor`, `spawn_respawn` (and its `_state` and
  `_construct` parts), `search_links_world`, `search_links_kit`, `search_links_find` (its own pool: the props' heads are
  now set through `update_prop`), `k1c2_resources`, `animation_world`, `navigation_world`, `presentation_draw`,
  `presentation_fade_world`, `presentation_sound_shadow_chain`, `autospawn_snapshot_world`, `props_core_a`. Where an
  adapter kept a map or a pair `(CubePropRef, CubeProp)` for the bridge's accessors, the map is installed into the
  framework's array before the call and read back after it; the `prop` fields of the worlds of `spawn_respawn`,
  `search_links_world` and `damage_targets` and the `props` fields of `presentation_draw` and `search_links_find` are gone.
  These are the other plans' adapters and the touches are forced by the removed accessors.
- `framework_stubs.rs` (shared): two macros split without a change of behaviour, `unreached_model_world_but_extras!` and
  `unreached_model_extras_but_asset_cached!` (`unreached_model_world!` and `unreached_model_extras!` expand to them), so
  that the manager's world answers `asset_cached` alone.
- Port repository, beyond the call sites: `test_stubs.rs` (`unreached_spatial_world!` no longer defines `prop_range` and
  `prop_range_mut`; the two unit-test worlds of `manager.rs` and `markers.rs` keep real cube props and answer the ranges
  themselves; no other test world used the macro), and the unit tests of `manager.rs` and `markers.rs`.
- Unit tests: `manager.rs`'s `TestWorld` keeps a real array of cube props and the range of cube 0 (the marker free runs
  `remove_prop` behind its logged `remove_cube_prop`); its settling test now sends the map-loaded message through the
  port's broadcast (the last actor accepts messages and marks itself) instead of a bridge stub. `markers.rs`'s `GridWorld`
  uses the real array and `new_marker_prop` / `remove_prop` behind its logged `new_cube_prop` / `remove_cube_prop`. 424
  library tests of the framework pass.

### Oracle results (0 mismatches everywhere)
Every oracle of an adapter that implements `PendingFramework` is green with 0 mismatches (cases per test binary, as the
binaries print their totals): manager 9600 (`func_800FFD10` 1499 calls, `func_801002C0` 7745 calls), markers 14000,
damage_targets 5500 + 5000 + 3000 + 4000, rotation_flags_floor 28929, spawn_respawn 34000, spawn_respawn_state 5000,
spawn_respawn_construct 4000, search_links 2500 + 1000 + 500 + 20 + 6800 + 500 + 1500 + 1000 + 1000 + 1500 + 2500,
presentation_draw 4000, navigation 1000 + 7000 + 2000 + 3500, animation 800 + 23091 + 1500, autospawn_snapshot 4400 +
18400, model_draw 10000 + 3200 + 800 + 2800 + 2800, props_core_a 4800, presentation_sound_shadow 13272, presentation_fade
6878. Full suite `gate_full.sh 10 --no-stamp`: green (403 passed, 194 s). Runs until green: gate_full 2 (the first was
red in `actors_framework_model_draw`: `k1c2_resources` had not installed its props into the array); oracle runs until
green per adapter: manager 1 (first run green), markers 2, damage_targets 2, rotation_flags_floor 1, spawn_respawn
(three binaries) 1 each, search_links 2, presentation_draw 2, navigation 2, animation 2, autospawn_snapshot 2,
model_draw 2 (the first failures were all "the cube prop array exists": the adapter had not installed the case's props).
The manager's calls of the real `func_80103AC0` and `suautobaddies_entrypoint_1` are in the totals above; a trial in which
the message hook of kind a marked its actor for deletion (to make the removal behind the broadcast visible) was dropped:
it reached the narrowed domain of the module's \[A\] (the link of an actor the settling has removed), 4 cases.

### Assumptions \[A\] and limits
1. \[A\] The oracle compares the cube props through the objects the adapters write back (flags, position, marker), as
   before; the array's bytes themselves are the port's, and the heads of the props are swapped to the port's marker
   slots by the adapters, as before.
2. \[A\] `suautobaddies_entrypoint_1` sends the message to every actor, accepting or not; the port's `send_message` answers
   -1 without a hook call for an actor that does not accept messages, as the original's `func_8010108C` does: the hooks'
   replies are not used (the specification's note).
3. The asset-cache answer of `model_cached` is the stub `func_800D6C34` (`random_bool`): both outcomes are reached in the
   `release_stale_resources` cases (`model-cached-negated` and `model-cached-dropped` are caught).
4. The bridge-B2 limit for `update_shadow` still holds.

### Deviations from the plan
- **INTERFACE §17, bridge rows `update_fade`, `new_cube_prop`, `remove_cube_prop`:** not switched. Evidence: the port's
  `update_fade` ends in `set_respawn_state`, whose record state machine reaches the marker's sync, the floor, the prop
  flags and the map table (`respawn.rs`, `begin_wait` and `begin_return`); the ports of the pool functions need the
  served heap, the cubes as objects and the pool's state in five specifications (above). Permitted by the brief (keep a
  method whose world cannot be built in reasonable size, and say why).
- **`BonePositions` and `DrawnPoints` (brief: "in the same way switch two local stand-in traits"):** not switched.
  Evidence: the compile error of `place_shadow_at_bone` once the bound is `ResourceWorld` (`LoopWorld` lacks
  `AnimationWorld`, `ModelRenderWorld`, `MeshFxWorld`, `PhysicsWorld`); the fx oracle lacks the actor array, the markers
  and the point buffers (above).

### C lookups
None.

### Glitch candidates, narrowed domains, deferred entries closed
None. Fragments: `lib_rs.txt` (the helper's `pub mod` line); no mapping, deferred, types, deviations or decomp-note
fragment is needed (no new module, no type, no deferred entry closed, no new finding).

### Mutation check
Round 1, job `w10-0001` (`workers/w10/mut/w10-0001/result.md`): 33 mutants of the switched call sites and their stores:
the cache test of the stale release negated and dropped, the broadcast removed, moved before the first updates, after
the removal and doubled, `add_to_cube`'s stores (position, marker, model bit, flags, random phase), `move_between_cubes`'s
kept flags, `set_prop_position`, `prop_position`, `cached_radius`, `radius`, the four prop-flag functions, the reads in
`find`, `route`, `custom_hits`, `draw_2_5d` and `model_of`, and `set_model`'s model bit. Result: caught 28, caught-unit 2,
survived 2, build-error 1, not-applied 0.

| id | mutant | verdict | why |
|---|---|---|---|
| model-cached-only | the acquired test dropped | build-error | my mutant did not compile; rewritten in round 2 |
| model-set-is-model, model-set-is-model-dropped | `set_model_keeping_animation`: the model bit negated, not stored | survived | my targets were wrong: the entry is compared by `actors_framework_model_draw`, not by the animation test; round 2 adds that target |
| broadcast-last | `settle_actors`: the broadcast behind the last removal | caught-unit | the broadcast's hooks do not mark actors in the oracle (a hook that goes on in `func_800FFAB0` reaches the narrowed domain of the module's \[A\]), so the removal behind it has nothing to remove; only the unit test (whose hook marks its actor) sees the order |
| move-kept-after | `move_between_cubes`: the old flags read behind the removal | caught-unit | the oracle stubs the removal (`func_800E9AC0` leaves the prop as it is), so before or after gives the same bits; the unit test of `markers.rs`, whose world removes the prop for real, sees the order. This goes with the kept method, not with this unit |

Round 2, job `w10-0002` (`workers/w10/mut/w10-0002/result.md`, `--only` the five mutants above, the rewritten one, and
two new ones on `broadcast_cutscene`: the cutscene's id replaced by 0, and another message): `model-cached-only` caught
by the manager, `model-set-is-model` and `-dropped` caught by `actors_framework_model_draw`, `cutscene-id-zero` and
`cutscene-message-activated` caught by the manager, `broadcast-last` and `move-kept-after` caught-unit (the reasons
above). No `survived` remains. The source hash of the last result equals the final tree's.

Caught in round 1 by the oracle: the cache test negated and dropped (258 mismatches in `func_800FFD10`), the broadcast
removed, moved first and doubled (400 mismatches in `func_801002C0`), all stores of `add_to_cube`, `move_between_cubes`'s
kept flags, `set_prop_position`, `prop_position`, `cached_radius`, `radius` (two mutants), the four prop-flag functions,
and the reads of `find` (228 mismatches), `route` (318), `custom_hits` (500), `draw_2_5d` (233 and 347) and `model_of` (47).

## bridge-B3-b (wave 4a, worker w12): the three red tests of bridge-B3 on the current main

bridge-B3-b changes no Rust code outside tests. bridge-B3 switched `auto_spawn`, `cube_prop` and `cube_prop_mut` on a base
before the rests spawn_b, props_core_b and navigation_util; on the current main three tests treated as stand-ins what now
runs for real. The coordinator had carried the result over and dropped the removed methods; the work here is the tests,
two specification edits and two adapter edits.

### Red test 1: `population::tests::the_actors_settle_only_when_the_flag_is_not_zero` (unit test)
- **Cause.** `spawn_after_load` calls `settle_actors`, which calls the port `auto_spawn::broadcast_cutscene` (it asks
  `CutsceneWorld::cutscene_id` once, then sends to the actors) and no longer logs the bridge method `auto_spawn`. The
  test world's `cutscene_id` was `unreachable!`, so the test panicked.
- **Change (`population.rs`, test module only).** The test world's `cutscene_id` logs `cutscene_id` and returns 0; the
  test expects `cutscene_id` where it expected `auto_spawn`. The point is kept: the log has the sense calls and the
  broadcast's one world call only for a flag whose low byte is not zero (flags 0 and 0x100 log nothing). The world has no
  actor, so the broadcast ends after the id; the order and the sending are covered by the manager's oracle and tests.
- **Result.** 472 library tests of `bt_game_core` pass.

### Red test 2: `actors_framework_spawn_respawn_lifecycle`, case `func_800A5C94 (spawn_after_load)`
- **Cause.** `spawn_respawn_lifecycle_end.toml` listed `_suautobaddies_entrypoint_1` (the settling's cutscene broadcast)
  under `stubs`; the port now runs `broadcast_cutscene`, so the original had 8 stub calls against the port's 5 and the
  adapter's `cutscene_id` was `unreachable!` (563 of 600 cases).
- **Specification change.** `func_800A5C94`: `suautobaddies_entrypoint_1`, `func_80101080`, `func_800DC298` and
  `func_800DC0C0` added to `allow` (bridge-B3's list in `manager.toml`), the stub `_suautobaddies_entrypoint_1` replaced
  by the stub `_glcutDll_entrypoint_18` (`returns = "i32"`, `random`: the cutscene's id); `overlays` gained
  `suautobaddies` (the file's own header said it was not loaded in the end entries; a comment states why it is now).
  `func_8010108C` and the array walkers were allowed already. The other specifications of spawn_respawn were checked:
  no other `stubs` list names `suautobaddies_entrypoint_1` (`grep` over `verification/specs`); `spawn_respawn_lifecycle.toml`
  (the map's start) lists the overlay but does not call the settling.
- **Adapter change.** `actors_framework_spawn_respawn.rs`: `CutsceneWorld::cutscene_id` calls the stub
  `_glcutDll_entrypoint_18`, as the manager's adapter does. The doc of `actors_framework_spawn_respawn_lifecycle_end.rs`
  was updated.
- **Result.** `actors_framework_spawn_respawn_lifecycle`: 0 mismatches (`spawn_after_load` 600 cases, 4504 calls; the other
  four entries unchanged).

### Red test 3: `actors_framework_navigation_util`, case `subaddieDll_entrypoint_0 (leave_cube_grid)`
- **Cause.** The port reads and writes the actor's prop flag through `framework().props` (props_core_a's `CubeProps`) since
  bridge-B3; the adapter's `leave` kept the case's props only in the sync world's map, so the port stopped with "the cube
  prop array exists" (193 mismatches, 22 traps expected).
- **Adapter change.** `actors_framework_navigation_util.rs`, `leave`: the case's props are installed into the framework's
  array with `actors_framework_bridge_b3::install` before the call and read back with `collect` after it, exactly as
  `rotation_flags_floor`'s `sync` does. No specification change.
- **Result.** 400 cases, 22 traps, 0 mismatches; the other eleven entries 500 cases each, 0 mismatches.

### Shared files
`lib.rs` of `port_tests` did not carry the helper `actors_framework_bridge_b3` after the carry-over (23 build errors); the
line `pub mod actors_framework_bridge_b3;` is in my copy and in `integration/lib_rs.txt` (a helper, no registry entry). No
other fragment is needed.

### Gate
Port: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `check_mapping.py tree` and `coverage`,
`lint_port.py`, `spec_skeleton.py --check` of the three edited or relevant specifications, `cargo doc` with warnings as
errors: pass. Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`: pass.
`gate_full.sh 12 --no-stamp`: GREEN, 408 passed (146 executables), 236 s. Runs until green: oracle runs 1 per red
test after the fix (lifecycle once red before the fix, to read the mismatch), `gate_full` 1. The first oracle run of
lifecycle failed to build only because of the missing `pub mod` line (above). No internal compiler error occurred.

### Assumptions, deviations, C lookups
- Deviations from the plan: none. C lookups: none. Glitch candidates, narrowed domains, deferred entries closed: none.
- \[A\] The hooks of the actors in `spawn_after_load`'s cases do not mark actors for deletion (as in the manager's
  adapter); the broadcast's hooks' replies are unused.

### Mutation check
No Rust code outside tests changed, so there are no new mutants. bridge-B3's `mutants.toml` (35 mutants of the switched
call sites) was run once on the final tree to show that its verdicts still hold with the green oracles; the ticket, its counts
and its source-hash line are in the worker's final answer (the report is part of the hashed tree, so it cannot name
its own ticket). Verdicts expected as in bridge-B3's round 2: `broadcast-last` and `move-kept-after` caught-unit, the
rest caught.

## bridge-B4 (wave 4a): the bridge switch of the respawn rest and the fade

bridge-B4 ports no function (decision D-4a-10). It removes the `PendingFramework` methods whose originals the rest
respawn (`049e809`, `respawn.rs`) and the rest presentation fade (`4b803cb`) ported and compared, and calls the ports
instead. Ports on main: `func_80106DF0` (`RespawnRecords::init`), `func_80106E18` (`RespawnRecords::free`),
`func_80107BB0` (`respawn::init_respawn_delay_factor`), `func_80106F70` (`respawn::update_respawn`) and
`subaddiefade_entrypoint_7` (`kit::fade::update_fade`).

**Result in one line.** Switched: `init_respawns`, `free_respawns`, `init_respawn_delay`. Kept, with the reason below:
`update_respawn` and `update_fade`. The brief allows keeping a method whose oracle world cannot be built in reasonable
size (the last paragraph of "Order"); my context also ran short for the second half. A follow-up unit can switch the two.

### Methods

| Method | Original, port | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `init_respawns` | `func_80106DF0`, `RespawnRecords::init` | yes | `manager::init` (`world.framework_mut().respawns.init()`) | none |
| `free_respawns` | `func_80106E18`, `RespawnRecords::free` | yes | `manager::free` (`world.framework_mut().respawns.free()`) | none |
| `init_respawn_delay` | `func_80107BB0`, `respawn::init_respawn_delay_factor` | yes | `manager::init` | `SpatialWorld` added to `init` (the node search), `PendingFramework` dropped |
| `update_respawn` | `func_80106F70`, `respawn::update_respawn` | **no** | `manager::update_actor` stays `world.update_respawn(index)` | |
| `update_fade` | `subaddiefade_entrypoint_7`, `kit::fade::update_fade` | **no** | `manager::update_actor` stays `world.update_fade(index)` | |

The order of the calls in `manager::init` is the original's (the pool, then the delay, behind the mesh effects' set-up);
in `manager::free` the pool's free is the original's `func_80106E18`: behind the light collector's release, before
`free_shared`.

### Bounds

- `manager::init`: `AnimationWorld + PathWorld + MeshFxWorld + SpatialWorld` (was `.. + PendingFramework`).
- `population::start_population` and `start_map`: `PendingFramework` dropped from the written bound (`start_map` still has it
  through `ResourceWorld`, as before).
- `manager::free`: `PendingFramework` dropped from the written bound (`ResourceWorld` has it as a supertrait; nothing in
  `free` needs more).
- Unchanged: `manager::update` and `update_actor` (they still call the two kept methods).

### Why `update_respawn` and `update_fade` stay

I tried the switch for `update_respawn` first, on the port: `manager::update_actor` calls `update_respawn(world, index)`
once `update`, `update_actor` and `props::update_world_objects` gain `ManagerWorld`, `SoundWorld`, `HitVolumeWorld` and
`ParticleWorld` (the compile error names exactly these four); it builds, and the unit tests of the crate can be given
those traits. The part that does not fit into this unit is the manager's oracle world (`actors_framework_manager.rs`),
which would have to answer the record's whole state machine (states 1 to 4 and the early return of
`set_respawn_state`) as the original's real callees do:

- the kinds' descriptors (`ActorInfoA`, `B`, `C` of `manager.toml`) carry no respawn table (+ the table's entries, five
  per kind: options, animation index) and no animation table: the state machine reads both (`respawn_entry`,
  `announce_state` with `play_animation`), and a kind without a table panics in the port and reads NULL in the original.
  The cases would need the tables as objects (`RespawnEntries`, `actors_framework_spawn_respawn_state.rs`'s `Tables`) and
  actors with a record that have no animation controller (the state specification's own limit);
- a record pool with declared record fields (`StatePool` of `spawn_respawn_state.toml`: states -1 to 5, homes, territory,
  yaw, cursor) instead of the random pool bytes, the free list's links kept valid, and the floor pool's valid bytes;
- the map table (`ManagerWorld`: `current_level`, the level of `begin_wait`), the sound library (the one-shot of
  `begin_vanish` and `begin_return`, the overlay `subaddieaudioquick`), the burst's particle stubs, the model section and
  the hit volumes (`update_relocation`, the overlay `subaddievolume`), the cube grid and the prop flags of
  `restore_home`/`begin_vanish` for props that the manager's cases already install, and the frame time step as an
  `EngineWorld` that the manager's adapter marks `unreachable!` today;
- `manager.toml`'s `allow` lists of `func_800FF62C` and `func_800A5CFC` would take the state machine's whole callee chain
  (`spawn_respawn_respawn.toml` has it, about 150 names per entry) and the stubs of its terminals.

That is the world of `spawn_respawn_state.rs` plus `spawn_respawn_respawn.rs` (about 1000 lines of adapter) on top of a
manager world of 1200 lines with a different `Loaded`/`TestWorld` shape (the spawn_respawn adapter holds one actor and
one marker object; the manager holds up to six actors, each with its marker and prop). Building it in this unit would
have left no room for the mutation check and the report. `update_fade` ends in the same `set_respawn_state`
(`OutAndDelete` at alpha 0: record present means the waiting state, absent means `mark_for_deletion`), so it needs the
same world, as bridge-B3 found. **A follow-up unit** (bridge-B4-b) should: (1) give the three descriptor layouts of
`manager.toml` a respawn table and an animation table, (2) declare the record fields of the pool in the manager's layout,
(3) copy `Tables`, `new_world`'s pieces and the `ParticleWorld`/`HitVolumeWorld`/`ModelRenderWorld` stand-ins of the
respawn adapter into the manager's `TestWorld` (or give both adapters one shared world), (4) widen
`update`/`update_actor`/`props::update_world_objects` by `ManagerWorld + SoundWorld + HitVolumeWorld + ParticleWorld`, and
`PropsWorld` of `actors_framework_props_core_a.rs` with unreachable impls of the three that it lacks, (5) switch
`update_respawn` first, then `update_fade`. The call sites and the other implementors need no more than removing the
two methods from the `never_actor!` lists, which are the same one-line edits as in bridge-B3.

### Specifications and adapters

- `manager.toml`:
  - `func_800FF390` (`init`): `func_80106DF0` and `func_80107BB0` from `stubs` to `allow` (with the overlay function
    `gspropmarker:gspropmarker_entrypoint_3`, which reads the node's scale); the search `_gccubesearch_entrypoint_9`
    (`i32`, out `NodeProp*`, `i32` to `i32`, `random`) is the new stub. `overlays` gained `gspropmarker`; new layout
    `NodeProp` (0x14 bytes, as `spawn_respawn_respawn.toml`), new state word `delay_factor` (`D_80136F10`, last in the
    list so that the indices of the others do not move).
  - `func_800FF564` (`free`): `func_80106E18` from `stubs` to `allow` (`freelist_free` was already allowed).
  - `func_800FF62C`/`func_800A5CFC` (`update`): unchanged; the two stubs of the kept methods stay.
- `spawn_respawn_lifecycle.toml` (`start_map`, `start_population`): the same for `func_80106DF0`/`func_80107BB0`;
  new layouts `RespawnPool`, `RespawnPoolRef` and `NodeProp`, states `respawn_pool` and
  `delay_factor`, overlay `gspropmarker`.
- `spawn_respawn_lifecycle_end.toml` (`end_map`, `free_population`): `func_80106E18` from `stubs` to `allow`; layouts
  `RespawnPool`, `RespawnPoolRef`, states `respawn_pool`, `delay_factor`.
- No other specification lists a switched original under `stubs` (`grep` over `verification/specs`:
  `presentation_fade.toml` and `spawn_respawn_respawn.toml` have the originals as their entries, not as stubs).
- Adapter `actors_framework_manager.rs`: `SpatialWorld::props_with_id` is the stub `_gccubesearch_entrypoint_9` (the
  first result only, \[A\] below); the node props of the case are the port's node array (element `k` is object `k`)
  for `init`; `TestWorld::respawns_seen` keeps the pool as the last access to the framework left it (the port drops it
  in `free`); `init` allocates the new pool's block (`pool_block`, now `pub(crate)` in
  `actors_framework_spawn_respawn_respawn.rs`) and points the cell at it, `free` writes the pool as it was into its block,
  frees the block behind the array's and clears the cell; a set-up that made no pool, or a freeing that dropped none,
  leaves the cell alone, so that the original's allocation or free is a mismatch. The delay factor is read from and
  written to the state word.
- Adapter `actors_framework_spawn_respawn_lifecycle.rs` (also serves `_lifecycle_end`): the same for the entries
  `start_map`, `start_population` (new pool block after the floor pool's, the allocation order of the original),
  `end_map` and `free_population` (block freed behind the array's). `TestWorld` of `actors_framework_spawn_respawn.rs`
  gained `respawns_seen`. Test `actors_framework_spawn_respawn_lifecycle.rs` clears the pool's cell in a quarter of the
  cases of the freeing entries (the original's `func_80106E18` tests the pointer).
- `framework_stubs.rs` (shared): `unreached_spatial_world!` split into `unreached_props_with_id!` and
  `unreached_spatial_world_but_props_with_id!` without a change of behaviour; the manager's world answers
  `props_with_id` alone.
- Adapters that lost methods (every implementor of `PendingFramework`; forced touches of other plans' files, one line each,
  `never!(init_respawns, free_respawns, init_respawn_delay)` or the three `fn`s): `markers`, `damage_targets`,
  `damage_targets_rest`, `rotation_flags_floor`, `spawn_respawn`, `search_links_world`, `search_links_kit`,
  `search_links_find`, `k1c2_resources`, `animation_world`, `navigation_world`, `presentation_draw`,
  `presentation_fade_world` (two worlds), `presentation_sound_shadow_chain`, `autospawn_snapshot_world`, `props_core_a`,
  `props_core_b`, `props_overlays_b_world`. Eight of them lost a now unused local `never!` macro.
- Port repository, beyond the call sites: `test_stubs.rs` (the same macro split for the unit-test worlds of `manager.rs` and
  `population.rs`, which now answer `props_with_id` themselves and log it), the unit tests of `manager.rs` (new:
  `the_set_up_makes_the_respawn_pool_and_asks_the_map_for_the_delay`) and `population.rs` (the set-up's log entry is the
  search; the `free_respawns` entry is gone), `markers.rs`/`population.rs`/`manager.rs` test worlds (`never!`/`logged!`
  lists). `world.rs`: the three methods removed, the trait's documentation says what bridge-B4 did.

### Oracle results (0 mismatches everywhere)
`actors_framework_manager`: 9600 cases, `func_800FF390` (init) 400 cases and 1200 calls, `func_800FF564` (free) 400 cases and
13915 calls. `actors_framework_spawn_respawn_lifecycle`: `start_map` 600 (13802 calls), `start_population` 600 (10343),
`end_map` 600 (9600), `free_population` 600 (9000), `spawn_after_load` 600, `end_frame` 600. Full suite
`gate_full.sh 5 --no-stamp`: 412 tests passed in 204 s (its one red item was `cargo fmt --check` of a late edit to the
lifecycle adapter, fixed and re-checked). Runs until green: gate_full 1 (suite green at the first run); oracle runs until
green: manager 2 (the first was red for all 20 entries: the new state word `delay_factor` had been inserted before
`player_sense` and shifted its index; moved to the end of the list), lifecycle 1.

### Assumptions \[A\] and limits
1. \[A\] The delay's search finds at most one node and the oracle models the first only (the original passes the address of
   a one-word local; as in `spawn_respawn_respawn.toml`).
2. \[A\] The heap's block order is the adapters': the port owns its pools (D-20), so the order in which `manager::init` and
   `free` make and drop the respawn pool among the other pools is invisible to the oracle (the adapters allocate the
   blocks in the original's order: array, animation controllers, floors, respawn records; free in the same order). The
   mutants that move the pool's calls among calls without an up-call survive for that reason (below).
3. The bridge-B2 limit for `update_shadow` and bridge-B3's for `new_cube_prop`/`remove_cube_prop` still hold.

### Deviations from the plan
- **INTERFACE §17, bridge rows `update_respawn` and `update_fade`:** not switched. Evidence: "Why `update_respawn` and
  `update_fade` stay" (the world of the state machine in the manager's adapter). Permitted by the brief (keep a method whose
  world cannot be built in reasonable size, and say why).

### C lookups
None.

### Glitch candidates, narrowed domains, deferred entries closed
None. Fragments: none needed (no new module, no type, no deferred entry closed or added, no new finding, no new
`pub mod`: the helper `actors_framework_bridge_b3` is on main).

### Mutation check
Round 1 (13 mutants of the call sites of `manager::init` and `manager::free`, `scripts/mutants.toml`): caught 7 (the
pool not made or cleared instead, the delay not read or searched before the mesh effects' or the paths' set-up, the
pool not freed, the pool freed before the actors' components are released), survived 6. The six survivors are
equivalent: `init` with the pool made after or before the delay (no up-call in the pool's make) and before the floors'
pool, `free` with the pool dropped before the light collector's release, behind `free_shared`, in front of the array's free
(no up-call in the drop, and the heap's block order is the adapter's, \[A\] 2), and the pool forgotten instead of freed
(`FreeListPool::free` only drops, D-20). Round 2 marks them `expect = "equivalent"` and adds three mutants of
`init_respawn_delay_factor` that the manager's and the lifecycle's oracles must see too (the default factor, the search's
id, the search's limit); its ticket, counts and source-hash line are in the worker's final answer (the report is part of
the hashed tree, so it cannot name its own ticket).

## bridge-B4-b (wave 4a, worker w9): the switch of `update_respawn` and `update_fade`

bridge-B4-b ports no function. It removes the last two `PendingFramework` methods of the respawn rest and the fade that
bridge-B4 kept, and calls the ports instead: `respawn::update_respawn` (`func_80106F70`, port commit `049e809`) and
`kit::fade::update_fade` (`subaddiefade_entrypoint_7`, `4b803cb`). `PendingFramework` keeps `update_bounce`,
`update_shadow`, `new_cube_prop` and `remove_cube_prop`.

**Result in one line.** Both methods switched. The manager's oracle compares the call sites with the originals running
`func_80106F70`, `func_801078AC`, `subaddiefade_entrypoint_7` and `func_80107070` for real, in a domain that stops
short of the state machine's transitions (limit \[A\]1 below); the transitions are compared in
`spawn_respawn_state.toml` and `spawn_respawn_respawn.toml`, as before.

### Methods

| Method | Original, port | Switched | Call site | Bounds |
|---|---|---|---|---|
| `update_respawn` | `func_80106F70`, `respawn::update_respawn` | yes | `manager::update_actor`: `update_respawn(world, index)` behind the record test | `update`, `update_actor` and `props::update_world_objects`: `ManagerWorld + SoundWorld + HitVolumeWorld + ParticleWorld` added (the compile error names exactly these four) |
| `update_fade` | `subaddiefade_entrypoint_7`, `kit::fade::update_fade` | yes | `manager::update_actor`: `update_fade(world, index)` behind `presentation.fading()` | none beyond the four (`FadeWorld` is covered by `ResourceWorld`, `ManagerWorld`, `SoundWorld`, `SpatialWorld`, `TriggerWorld`) |

The order is the original's and the port's before: animation, mesh effect, fade, respawn record, floor tint. Removed from
`PendingFramework` (`world.rs`) and from every implementor: the two methods, in 17 adapters of the runner (the same
one-line edits as in bridge-B3 and bridge-B4: `never_actor!(update_bounce, update_shadow)` or the two `fn`s), in the unit-test
worlds of `manager.rs` and `markers.rs` and in `population.rs`'s `logged_actor!` list. Forced touches of other plans' files
(each only that line): adapters `search_links_kit`, `search_links_world`, `search_links_find`, `rotation_flags_floor`,
`damage_targets`, `damage_targets_rest`, `markers`, `props_core_a`, `props_core_b`, `props_overlays_b_world`,
`k1c2_resources`, `presentation_sound_shadow_chain`, `presentation_draw`, `presentation_fade_world` (two worlds),
`spawn_respawn`, `animation_world`, `navigation_world`, `autospawn_snapshot_world`. `props_core_a` (the adapter whose
world calls `update_world_objects`) also got the three unreachable impls (`SoundWorld`, `HitVolumeWorld`,
`ParticleWorld`: new macros `unreached_sound_world!`, `unreached_hit_volume_world!`, `unreached_particle_world!` in
the shared `framework_stubs.rs`).

### The way chosen: (a), in a smaller form, and why

Two ways were open: (a) give the manager's adapter the respawn chain's world, or (b) a specification of its own on the
respawn adapters' world. (b) saves nothing: `update` needs every trait of the manager's world (the array in the served
heap, the marker pool, the props, the player's sense, the pools of the components), which only the manager's adapter has,
so the new specification would have needed the manager's world with the respawn chain added: the same work with a second
specification file. So (a): the manager's own specification and adapter, with the update entries
(`func_800FF62C`, `func_800A5CFC`) widened:

- **What the original runs for real now** (`manager.toml`, `allow`): `func_80106F70`, `func_80107070`, `func_801078AC`,
  `func_800D90A4`, `func_800F1574` (the frame time's timer), `func_80106F30`, `func_80106E88` (the record lookup), and the
  whole overlay `subaddiefade` (`subaddiefade:*`, which holds `subaddiefade_entrypoint_7`). The two stubs
  `func_80106F70` and `subaddiefade_entrypoint_7` are gone from both entries.
- **Domain of the cases** (`tests/actors_framework_manager.rs`, `give_fades_and_records`, for `update` only): the fade
  alpha takes the values around the steps of seven in half of the actors; the timed fade's duration and elapsed time (the
  actor's first two local words) are drawn from a small set whose ratio an `i32` holds (the trap
  `presentation_fade.toml` compares); the records of the pool (slots 1 to 12) hold a timer of at least 0.5 (the frame's
  step is at most 0.25), a home, and the waiting state (3, three quarters) or a state `update_respawn` leaves alone (0,
  5, -1, 6, 1000). A record whose actor fades out with deletion (the stepped fade, state 2 of the fade bits) is always
  waiting.
- **What this reaches:** the fade (stepped and timed, all four states, the end of the fade out with deletion: the early
  return of `set_respawn_state` for a record that waits, and `mark_for_deletion` for an actor without one), the record's
  waiting arm (`wait_elapsed`: the timer counts down by the frame time), the arms that do nothing, the record test, the
  order of the calls, and the frame time.
- **What it does not reach (the limit \[A\]1):** the state machine's transitions (`set_respawn_state` to a state that is
  not the current one, the relocating, vanishing and returning arms with their burst, sound, animations and cube grid, a
  waiting record whose timer runs out). They need the kinds' respawn and animation tables, the map table, the sound
  library's one-shot, the burst's particle and volume stand-ins, the cube grid and the state machine's whole callee chain
  (about 150 names) in the manager's world: bridge-B4's five steps, about 1000 lines of adapter on top of the manager's
  1300. They are compared where they are ported, with the same port functions and the original running for real:
  `spawn_respawn_state.toml` (`set_respawn_state`, `announce_state`, `restore_home`, `begin_wait`, `begin_return`) and
  `spawn_respawn_respawn.toml` (`update_respawn` with all five states, `update_relocation`, `update_return`,
  `wait_elapsed`, the burst), and the fade's own `presentation_fade.toml`. What the manager's oracle adds is the
  composition: the call, its condition, its place in the order, the frame time and the actor it is handed. The widening is
  a follow-up whose cost is the world's (the five steps of bridge-B4); it needs no change to the port.

### Bounds

- `manager::update`, `manager::update_actor` and `props::update_world_objects`: `+ ManagerWorld + SoundWorld +
  HitVolumeWorld + ParticleWorld` (`update_world_objects` had `ManagerWorld` already).
- Nothing else changes: `update_fade` is `FadeWorld` (animation, engine, manager, pending framework, sound, spatial, trigger),
  `update_respawn` adds the model, model-render, hit-volume and particle worlds; all are in the bound above or in
  `ResourceWorld`.

### Specifications and adapters

- `manager.toml`: `func_800FF62C` and `func_800A5CFC`, see above (`allow` grew by seven names and the overlay's wildcard
  replaced the single colour helper `subaddiefade:func_80800450_subaddiefade`, which the wildcard covers; the two stubs
  are gone). No other specification lists a switched original under `stubs` (`grep` over `verification/specs`).
- Adapter `actors_framework_manager.rs`: `EngineWorld::frame_time` answers the frame time (the state word
  `frame_delta`, which the controllers' step read already), `ManagerWorld`, `HitVolumeWorld` and `ParticleWorld` are
  unreachable impls (the cases reach none of their methods), the two `PendingFramework` methods are gone, and the pool
  of the respawn records is written back with `store_pool_keeping_used` for the update entries (a record in use keeps the
  bytes of its timer, which lie over the first two bytes where a free slot has its link).
- Test `tests/actors_framework_manager.rs`: `give_fades_and_records` (above).
- Unit tests of `manager.rs` (new): `the_update_fades_an_actor_out_by_seven_a_frame`,
  `a_vanishing_record_waits_while_the_alpha_is_above_zero` and
  `the_respawn_record_sees_the_alpha_the_fade_left` (a vanishing record whose actor the fade brings to alpha 0 takes its
  next state in the same frame: the world has no respawn table, so the state machine's lookup panics; the oracle cannot see
  this order, see the mutation check).
- `framework_stubs.rs` (shared): the three macros above.

### Oracle results (0 mismatches everywhere)
`actors_framework_manager`: 9600 cases (400 per entry, 24 entries), `func_800FF62C` (update) 400 cases and 8061 calls,
`func_800A5CFC` 400 cases and 7565 calls; all other entries as before, 0 mismatches. Runs until green: the manager's
oracle 1 (green at the first run after the generator's change).

### Assumptions \[A\] and limits
1. \[A\] The manager's update cases stop short of the state machine's transitions (see "What it does not reach").
   Consequently the callees of `set_respawn_state` that the port's `update_respawn` reaches (`ModelWorld`,
   `ModelRenderWorld`, `AnimationWorld::animation_table`, the cube grid, `SoundWorld::run_sound_script`,
   `ParticleWorld`, `HitVolumeWorld`) are `unreachable!` in this adapter; a case that reached one would fail with that
   message, not pass.
2. \[A\] A waiting record's timer is at least 0.5 and the frame step at most 0.25 (`frame_delta` of `manager.toml`), so
   the wait never runs out within the frame; a timer that runs out is compared in `spawn_respawn_respawn.toml`.
3. The limits of bridge-B2 (`update_shadow`) and bridge-B3 (`new_cube_prop`, `remove_cube_prop`) still hold; `update_bounce`
   is also still a bridge method.

### Deviations from the plan
- **INTERFACE §17, bridge rows `update_respawn` and `update_fade`:** switched, as planned. The oracle's world is the
  smaller form described above, not bridge-B4's five steps in full: the brief asks to choose the smaller way and to say
  why. No deviation in the port.

### C lookups
None.

### Glitch candidates, narrowed domains, deferred entries closed
None in the port. The adapter's domain narrowing is \[A\]1 and \[A\]2; no panic message and no DEVIATIONS row (the port
is unchanged). Fragments: none needed (no new module, no type, no deferred entry closed or added, no new finding, no
new `pub mod`).

### Mutation check
Round 1 (13 mutants of the two call sites in `manager::update_actor`, `scripts/mutants.toml`, target: the manager's
oracle restricted to the update's two entries `func_800FF62C` and `func_800A5CFC`): caught 8 (the fade's call removed, run
for every actor, negated, or tested on the mesh effect; the respawn call removed, run for every actor, negated or
restricted to actors with a floor record), survived 5, all order mutants:

- **fade and respawn swapped** (`fade-after-respawn`) and **the fade moved behind the floor tint** (`fade-after-marker`,
  which also puts it behind the respawn record): the oracle cannot see them, because its domain stops short of the
  transitions (\[A\]1: the only arm of the record that reads what the fade writes, the vanishing arm's test of the alpha,
  ends in a transition). Closed by a unit test (`the_respawn_record_sees_the_alpha_the_fade_left`); round 2: both
  `caught-unit` (`fade-after-marker` was first marked equivalent, which was wrong: the flag is removed).
- **the respawn record moved behind the floor tint** and **the fade moved before the mesh effect's update or before the
  animation**: equivalent in this oracle (round 2: `expected-equivalent`, the reason is in the job file): the neighbours
  write and read disjoint state (the mesh effect's update is a stub that logs the actor; the animation's update reads
  neither the alpha nor the fade state; the respawn arms the cases reach touch the record only, the floor tint the actor's
  tint). The order of the fade against the unported mesh effect's update is therefore not compared (the original's own
  function is a stub in every oracle that reaches it).

Round 2 (the five survivors with the unit test and the `expect` flags) and its ticket, counts and source-hash line are in the
worker's final answer (the report is part of the hashed tree, so it cannot name its own ticket).

## bridge-B5 (wave 4a, worker w7): the switch of `new_cube_prop` and `remove_cube_prop`

bridge-B5 ports no function. It removes the two `PendingFramework` methods that bridge-B3 kept for size, and calls the
ports instead: `props::storage::new_marker_prop` (`func_800E99E0`, port commit `ac3d34b`) in `markers::add_to_cube` and
`props::storage::remove_prop` (`func_800E9AC0`) in `markers::move_between_cubes` and `markers::free`. `PendingFramework`
keeps `update_bounce` and `update_shadow` (bridge-B6's and the unported bounce).

**Result in one line.** Both methods switched; every oracle is green with 0 mismatches. In the five specifications whose
cubes are plain words of stubs the two originals stay stubs (D-4a-11, the reason is below); the adapters compare the call
site (the stub's call, its arguments, its place among the other stub calls, and what the caller does with the prop) and
answer the port's pool calls from the stubs' answers. To do that the port got one seam: a defaulted method on
`SpatialWorld` (decision for the reviewer, "Deviations from the plan").

### Methods

| Method | Original, port | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `new_cube_prop` | `func_800E99E0`, `props::storage::new_marker_prop` | yes | `markers::add_to_cube` (and through it `enter_grid`, `create*`, `move_between_cubes`, `move_to*`, `place`) | `PendingFramework` dropped from the eleven marker functions that had it (`add_to_cube` to `place`): `ActorWorld + SpatialWorld (+ EngineWorld, TriggerWorld)` |
| `remove_cube_prop` | `func_800E9AC0`, `props::storage::remove_prop` | yes | `markers::move_between_cubes`, `markers::free` (and through them the manager's marker free, `rotation::sync_marker_rotation`, the respawn records' sync and the spawns) | as above |

`ResourceWorld` and `FadeWorld` keep `PendingFramework` as a supertrait (`update_bounce` and `update_shadow` still
need it, and their implementors are many adapters): narrowing them is not this unit's. `add_to_cube` keeps the random
number between the two writes; `move_between_cubes` keeps the copy of the old prop's bits (`entry.flags = kept`) behind
the new prop: it overwrites the answer of the removal, so the removal's answer reaches nothing the oracle sees (mutant
`move-remove-result-ignored`, equivalent).

### Why the stubs stay, and the seam

Running the two originals for real in `markers.toml` (and in the four other specifications that list them: `manager`,
`spawn_respawn_state`/`_construct`/`_respawn`, `rotation_flags_floor_sync`, and `props_lighter` and `navigation_util_grid`
through the overlays' and the navigation adapters) needs, in each: the pool as a state word (`PropPoolRef`), every cube as
an object of four halfwords instead of a stub's word, the pool's heap and run functions and `func_800BE4C4` in `allow`, and
cases that shape the pool, the cube's range and the marker's prop so that the original's removal is valid. That is the
whole of `props_core_a.toml` and its 800-line adapter, five times over, and the specifications' stubs of the cube grid
(`func_800BDBC4`, `func_800BDB9C`, `func_800BDC44`, `func_800BD948`) would have to become real objects. I judged it not
to be of reasonable size and took D-4a-11: the call site is compared here, the pools' deep paths are compared in
`props_core_a.toml` (`new_marker_prop` and `remove_prop` there, 4800 cases, unchanged).

To compare the call site with the stub kept, the adapter has to log the stub at the port's call, with the cube and, for
the removal, the prop the port passes. Nothing in the port's world calls named the prop: `remove_prop` read
`prop_range(cube)`, ran the pool function on the framework's array and wrote `prop_range_mut(cube)`. So the pair of calls
is now preceded by a third, with a default body (**the seam**):

```rust
// world.rs
pub enum PropChange { Push, Take(CubePropRef) }
trait SpatialWorld { fn prop_range_change(&mut self, _cube: CubeRef, _change: PropChange) {} /* ... */ }
// props/storage.rs: first line of new_marker_prop / remove_prop
world.prop_range_change(cube, PropChange::Push);        // resp. PropChange::Take(prop)
```

A real world ignores it. The adapters' worlds implement it with the new helper `actors_framework_bridge_b5.rs`
(`PoolSeam`): on `Push` the world calls the stub of `func_800E99E0` with the cube and takes its object `k`; on `Take(prop)`
it calls the stub of `func_800E9AC0` with the cube and the prop's object reference and takes its answer. Then the seam puts
a **scratch pool** into the framework's array that is valid for exactly that call: for a push the first free element is
`k` (so the port's push hands out the stub's prop), for a removal the range ends at the prop and the scratch copy of the
prop has its model bit set to the stub's answer (so the port returns the stub's answer). The port's own `prop_range`
reads the scratch range; when it writes the range back (`prop_range_mut`) the seam puts the case's array back and hands
out a sink: what the original's stub did to the pool and the cube is nothing, so the array and the markers are as the
stub left them, and everything the caller then does to the prop goes into the case's array as before.

What this compares: the stub's call at its place among the other stub calls (`cube_id`, `cube_by_id`, ...), its cube and
prop arguments (mutants `add-cube-outside`, `move-remove-from-to`, `free-outside-cube`, `move-remove-other-prop`, ...),
the result the port hands the caller (the prop is the stub's object: `add-result-ignored`), and each write the caller
makes to the new prop. What it does not compare is the pool's work, the markers' re-pointing and the cube's range (\[A\]1).

### Specifications and adapters

- Specifications: the stubs `func_800E99E0` and `func_800E9AC0` stay in `markers.toml`, `manager.toml`,
  `spawn_respawn_state.toml`, `spawn_respawn_construct.toml`, `spawn_respawn_respawn.toml`,
  `rotation_flags_floor_sync.toml`, `navigation_util_grid.toml` and `props_lighter.toml` (the eight specifications that list
  them under `stubs`; `grep` over `verification/specs`); each got one comment line block saying so. `props_core_a.toml`
  runs the two for real, as before. `tools/spec_skeleton.py --check`: 0 TODO markers in all eight.
- New helper `actors_framework_bridge_b5.rs` (`PoolSeam`: `push`, `take`, `range`, `finish`, `restore`). It needs a
  `pub mod` line in `lib.rs` (a helper, no registry entry: `integration/lib_rs.txt`).
- Adapters whose world answers the seam (the other plans' adapters; each touch is forced by the removed methods and the
  call sites): `markers` (`TestWorld`), `manager` (`TestWorld`: `Take` only, `Push` is `unreachable!`),
  `rotation_flags_floor` (`SyncWorld`, which `navigation_util` builds too: one field), `spawn_respawn` (`TestWorld`, also
  used by `_construct`, `_state`, `_respawn`, `_lifecycle`; `Push` flushes the timed calls first, as the old method did),
  `props_overlays_b_world` (`OverlayWorld`: its own ranges stay the answers outside a seam call). Each adapter that
  collects its props after the run puts the case's array back first (`seam.restore`), so a port that stops inside a pool
  call fails the case instead of the collection.
- Adapters that only lost the two methods (`unreachable!` bodies): `animation_world`, `autospawn_snapshot_world`,
  `damage_targets`, `damage_targets_rest`, `k1c2_resources`, `navigation_world`, `presentation_draw`,
  `presentation_fade_world` (two worlds), `presentation_sound_shadow_chain`, `props_core_a`, `props_core_b`,
  `search_links_find`, `search_links_kit`, `search_links_world`. A case that reaches a pool call there now fails at the
  world's `unreachable!` range accessor, as it failed at the method before.
- `framework_stubs.rs` (shared): `unreached_spatial_world_but_props_with_id!` split into
  `unreached_spatial_world_but_props_with_id_or_prop_ranges!` and the new `unreached_prop_ranges!`, so that an adapter that
  answers the ranges can use the first alone; no change of behaviour for the others.
- Port repository beyond the call sites: `world.rs` (the two methods out of `PendingFramework`, `PropChange` and
  `prop_range_change` on `SpatialWorld`), `props/storage.rs` (the hook call, the two functions' doc), `markers.rs` (calls,
  bounds, module doc; the unit-test `GridWorld` logs the hook instead of implementing the two methods), `manager.rs` and
  `population.rs` (their unit-test worlds log `free_marker` in the hook; `population.rs`'s `add_actor` now makes a real
  prop, so its tests expect element 1, the first of the pool). New unit test in `markers.rs`:
  `a_move_keeps_the_old_bits_although_the_removal_shifts_the_cubes_props` (two props in one cube; the removal moves the
  second into the first one's element). 496 library tests of the framework pass.

### Oracle results (0 mismatches everywhere)
`actors_framework_markers` 14000 cases (`add_to_cube`, `move_between_cubes`, `move_to_cube_id`, `enter_grid`, `create`,
`create_at`, `create_in_grid`, `free`, `move_to`, `move_to_float`, `place` 400 each, the rest as before), `manager` 9600,
`rotation_flags_floor` 28929, `spawn_respawn` 41000, `_construct` 4000, `_state` 5000, `_respawn` 19000, `_lifecycle`
2400 + 1200, `props_overlays_b` 5000 (`prop_lighter::first_update` 600 cases, 218 traps, as before), `navigation_util`
5500 + 400. The adapters that lost methods only are in the whole suite (`gate_full.sh 7 --no-stamp`, below). Oracle runs
until green: markers 1, manager 1, rotation 1, spawn (five binaries) 1 each, navigation_util 1, props_overlays_b 2 (the
first run had no seam in `OverlayWorld`: `prop_lighter::first_update` 127 mismatches, "stub calls: 9 vs 4, first
difference at call 4: func_800E9AC0 vs no call"; the lighter's sync reaches the marker functions). Full suite `gate_full.sh 7 --no-stamp`: green (412 passed, 199 s), 1 run.

### Assumptions \[A\] and limits
1. \[A\] The array, the markers' prop pointers and the cube's range are as the original's stub leaves them: untouched. The
   pool's own work (the push into a free element, the removal's shift of the later elements, the free run, the markers'
   re-pointing, the range's change) is therefore compared only in `props_core_a.toml`, with the pool for real. What the
   call sites' oracles cannot see is the caller's use of that work: a call site that read the old prop after the removal
   (the removal moved the second prop into its element) is equivalent here. Mutant `move-kept-after-remove` is caught by
   a unit test only, the one above, which runs the port with the real array.
2. \[A\] The stub's prop of a push is object `k` with `k` > 0 (element 0 of the pool is its head; `PoolSeam::push` panics
   with "the stub's prop is the pool's head element" otherwise). No case of the eight specifications has it.
3. In `rotation_flags_floor`, `spawn_respawn*` and `props_overlays_b` the cube stubs hand out one word per stub (a stub's
   value is the same in every call of a case), so a swap of the removal's cube with the target cube is invisible there; the
   markers oracle sees it, whose entries take the two cubes as separate inputs (`move-remove-from-to`: caught there,
   `caught-unit` in the three others alone).
4. \[A\] The removal's answer (was the prop a model) is the stub's: the seam sets the model bit of the scratch copy. In
   `move_between_cubes` it reaches `add_to_cube`'s `set_for_marker` and is overwritten by the copy of the old bits; in `free` it
   is dropped. The oracle cannot see a difference, and neither can the game.

### Deviations from the plan
- **INTERFACE §17, bridge rows `new_cube_prop`, `remove_cube_prop`, and `g2/props.md` F83, F86 (fixed):** switched as planned,
  the signatures `new_marker_prop<W>(world, cube) -> CubePropRef` and `remove_prop<W>(world, cube, prop) -> bool` unchanged.
  **One addition the plan does not have:** `SpatialWorld::prop_range_change` (defaulted) and `PropChange`, called as the
  first line of the two ports. Evidence: without it the world cannot name the prop of a removal, so the stub of
  `func_800E9AC0` cannot be logged at its place with its argument (the port's other world calls are `prop_range`,
  `prop_range_mut`, `framework_mut`, none of which receives it), which D-4a-11 needs; the alternative, running the two
  originals for real in five specifications, is the size described above. Production worlds ignore the method. **The
  reviewer should decide** whether the seam stays (a defaulted test seam in a world trait) or whether the stub path is
  replaced by the real run, which needs no port change but the work of `props_core_a`'s adapter in each adapter.

### C lookups
None.

### Glitch candidates, narrowed domains, deferred entries closed
None. No panic message and no DEVIATIONS row (the ports are unchanged but for the hook's first line). Fragments:
`integration/lib_rs.txt` (the helper `pub mod actors_framework_bridge_b5;`, no registry entry); no mapping, deferred, types,
deviations or decomp-notes fragment (no new function, type, deferred entry or finding).

### Mutation check
Round 1 (ticket `w7-0001`, `workers/w7/mut/w7-0001/result.md`; 29 mutants of the three call sites, of the seam's hook
calls in `storage.rs`, and of the same call sites seen by one adapter alone): caught 22, `caught-unit` 4, survived 3,
`build-error` 0, `not-applied` 0.

- **Caught (22):** the push in the outside cube (the argument), its result ignored, the cube's id asked before the push
  (the order of two stub calls), the marker's prop, the prop's marker, the position and the cube's id not written after the
  push; the removal in the target cube, dropped, after the push, the push in the old cube, the old bits not kept; the free's
  removal dropped and in the outside cube, in the markers' oracle and, for the free, in the manager's alone (303
  mismatches); the push in the outside cube in the rotation's sync, the spawn's construct and the overlays' oracle alone;
  the two hook calls dropped and the removal announced as a push.
- **Survived, equivalent (3; round 2 marks them `expect = "equivalent"`):** `add-flags-before-marker` (the bits written
  right behind the push, before the position and the marker: two updates of disjoint fields), `move-remove-result-ignored`
  (the removal's answer, overwritten by the copy of the old bits, \[A\]4), `free-release-first` (the marker released before
  its prop is removed: the removal reads and changes only the range's props, and the released marker is named by none).
- **`caught-unit` (4):** `move-kept-after-remove`: only a unit test sees it (\[A\]1). The three `move-remove-from-to-in-*`
  copies (removal in the target cube, seen by one adapter alone): not a gap of the port; the cube stubs of those
  adapters hand out one word (\[A\]3), and the same mutant is `caught (markers)`.

Round 2 (`--only` the seven non-caught mutants above, the three `move-remove-dropped-in-*` copies that show the removal is
reached in each adapter, `move-remove-other-prop`, `free-remove-other-prop` and `add-random-before-push`, which is
equivalent for the reason in the job file) and its ticket, counts and source-hash line are in the worker's final answer (the
report is part of the hashed tree, so it cannot name its own ticket).

## bridge-B6 (wave 4a, worker w9): the switch of `update_shadow` and the two local traits `BonePositions` and `DrawnPoints`

bridge-B6 ports no function. It switches the last bridge method of 4a that a port answers, `update_shadow`
(`func_80103040`, `body::update_shadow`: `shadow_request`, then `place_shadow`), and replaces the two local stand-in
traits of bridge-B3 by the ports they stood for: `shadow::BonePositions` (`bone_position_of`) by
`kit::skeleton::bone_position` (`subaddieskeleton_entrypoint_0`) and `kit::stun_fx::DrawnPoints` (`drawn_point`) by
`kit::skeleton::drawn_point` (`subaddieskeleton_entrypoint_2`).

**Result in one line.** All three switched, no new hook (D-4a-12): the originals run for real and the worlds answer the
existing world methods. `PendingFramework` is left with `update_bounce` alone (its original is not ported in 4a).

### Methods

| Item | Original, port | Switched | Call sites | Bounds |
|---|---|---|---|---|
| `update_shadow` | `func_80103040`, `body::update_shadow` | yes | `manager::update_actor` (the step's last call) | `update`, `update_actor` and `props::update_world_objects`: `ShadowWorld` added (that is `CollisionWorld` and `DeferredWorld`; the rest was there) |
| `BonePositions::bone_position_of` | `subaddieskeleton_entrypoint_0`, `kit::skeleton::bone_position` | yes | `shadow::place_shadow_at_bone`, reached by `place_shadow_by_state` | both functions: `ResourceWorld` added (the trait is removed) |
| `DrawnPoints::drawn_point` | `subaddieskeleton_entrypoint_2`, `kit::skeleton::drawn_point` | yes | `kit::stun_fx::update_stun_fx` | none: `drawn_point` needs `ActorWorld + EngineWorld`, which the function has; the trait is removed |

Removed: `update_shadow` from `PendingFramework` (`world.rs`) and from every implementor (the unit-test worlds of
`manager.rs`, `markers.rs`, `population.rs`; in `port_tests` the adapters `damage_targets`, `damage_targets_rest`,
`rotation_flags_floor`, `props_core_a`, `props_core_b`, `props_overlays_b_world`, `search_links_kit`, `search_links_world`,
`search_links_find`, `k1c2_resources`, `animation_world`, `navigation_world`, `presentation_draw`, `presentation_fade_world`
(two worlds), `autospawn_snapshot_world`, `spawn_respawn`, `markers`, `presentation_sound_shadow_chain`): one line each, forced
by the removed method. `props_core_a` (whose world calls `update_world_objects`) also got unreachable `CollisionWorld` and
`DeferredWorld` impls: its update has no actor. The manager's unit-test world got a deferred queue and an unreachable
`CollisionWorld`.

### Specifications and adapters

- `manager.toml` (`func_800FF62C`, `func_800A5CFC`): `func_80103040` from `stubs` to `allow`, with the shadow kind's chain
  (`chbadshad:*`, new in `overlays`) and the callees the chain's specification allows (14 names); stubs for the map's ray
  (`func_800C6A7C`), the last hit's triangle and colours (`func_800AAD28`, `func_800AAAE0`) and the queue's push
  (`_chbaddiesetup_entrypoint_5`); `traps = "float_to_int"` and `b10` (reason in the file: the cast's hit point and normal are the
  map's coordinates; DEVIATIONS 5, as in the chain's entries); new layouts `Hit`, `PathPool`, `PathCell`, the descriptors'
  `shadow_scale`; new state words `frame_counter` (`D_800459C8`) and `path_pool` (`D_80136EC0`, read by the real
  `func_80105494`). The `special = [0.0]` of the ray's inout was dropped: it made all casts of a case hit the same point.
- `presentation_sound_shadow_chain.toml` (`place_shadow_at_bone`, `place_shadow_by_state`): `_subaddieskeleton_entrypoint_0`
  from `stubs` to the real overlay function (`subaddieskeleton:*`), with the skeleton specification's callees and stubs
  (handle table, asset cache, skeleton section, pose bone, bind-pose joint) and its domain: the owner's resources acquired
  (territory bit 3) and hits set up (behaviour bit 31), a model id 2 to 500 and a handle of bone matrices 0 to 8.
- `presentation_sound_shadow_fx.toml` (`update_stun_fx`): `_subaddieskeleton_entrypoint_2` from `stubs` to real; the actor array
  holds a copy of the input actor, the marker has a point buffer or not, the shared buffer is a state block, the kind
  `kind_a.info` has the shared-points flag in half of the cases. `presentation_sound_shadow_fx_tie.toml`: its bone is -1, so the
  call is never made; the unreached stub was removed.
- Adapter `actors_framework_manager.rs`: `frame_counter`, `DeferredWorld` (the port's queue; its pushes are logged as the
  original's calls of the stub, before the next up-call: the world's `logging()` flushes them, also in the macro
  `components_world!`), `CollisionWorld::segment_hit` (the stub), `last_hit_vertices` and `last_hit_colours` (the stubs; the colours
  go to the owner's floor record), the descriptor's `shadow_scale`. The adapter finds two actors it is not told: the owner of a
  cast (by its position, its blob-shadow bit and the shadow's collision filter, which is the cast's mask) and the actor of an
  environment-zone query (by position, zone and the backward walk); see \[A\]3. The update writes its state back also after a stop.
  The packed normal of a floor record lies over its free-list link in the original: the bytes of every actor's record are patched
  behind the pool's store.
- Test `actors_framework_manager.rs`: `give_shadows`; the update entries run five times the cases (2000; the placement has many
  paths); the sine table and the arcsine index are installed (the shadow's tilt).
- Adapter `presentation_sound_shadow` (`LoopWorld`): `ResourceWorld` for the bone placements (`ModelWorld`, `ModelRenderWorld`,
  `AnimationWorld`, `MeshFxWorld`, `PhysicsWorld`: the stubs as the adapter of `presentation_draw` answers them; the draw adapter's
  macros are reused) and the point buffers for the stun effect (`EngineWorld::model_points`). The stun effect's case is a manual
  one (`populate_fx`). `BonePositions` and `DrawnPoints` impls and the chain's bone stub out-values are gone: the real function
  writes its out-parameter only for a bone it found.
- `framework_stubs.rs` (shared): the macro `unreached_last_hit_methods!` split off `unreached_spatial_world_but_props_with_id_or_prop_ranges!`
  (no change of behaviour). `k1bb_pools.rs`: `components_world!` goes through `logging()`.

### Oracle results (0 mismatches everywhere)
manager (update entries 2000 cases each, the other entries 400; a one-off run of 12000 cases per update entry also had 0 mismatches), where the
shadow's stubs are called: queue push 680 and 716, ray 139 and 156, store of the floor record 48 and 39 per 2000 cases;
`presentation_sound_shadow`: `place_shadow_at_bone` 400, `place_shadow_by_state` 400, `update_stun_fx` 400 + 400 (tie), all
0 mismatches. The three oracles with the other entries of their files and the whole suite are green (`gate_full.sh 9 --no-stamp`).
Runs until green: manager about 12 (the stub's order, the arcsine table, the floor pool's link bytes, the float trap, two
ambiguities of the adapter, below), `place_shadow_at_bone` 1, stun effect 4 (the layout's pointer fields).

### Assumptions \[A\] and limits
1. \[A\] The manager's update cases leave out what no game actor has, as the report of bridge-B4-b: a scale outside 0 to 4, a
   path-follower index beyond the pool of nine, an actor that links to itself, the stay-put territory bit, an actor with a fade that
   an owner links to (the shadow's first two local words are integers that the timed fade would read as floats: subnormal, flushed
   by the console and kept by the port, DEVIATIONS 5), and the B-10 values (the cast's inputs). The deep paths of the placement are
   compared in `presentation_sound_shadow_chain.toml`.
2. \[A\] The cast's check that the owner's prop is not solid is the adapter's (the ray is a stub), as in the chain's adapter.
3. \[A\] The adapter's identification of the owner of a cast and of the actor of a zone query could be wrong for actors that share a
   position and every other property it uses; 12000 cases per entry show no such case.
4. The bone placements' and the stun effect's deep paths (the pose, the joints, the point buffers' contents) are compared in
   `presentation_draw_skeleton.toml`; here the call site: the call, its arguments, its order and its use.
5. The fx tie specification never asks for a bone's point (its bone is -1).
6. \[A\] The chain's test draws the floor records' packed normals with components of at most 73/127 (it drew any byte): a normal longer
   than 1 makes the shadow's tilt read past the arcsine table in the original (the port stops), which the random stream of the
   changed test reached once in `spawn_deferred`; no game's floor has such a normal.

### Deviations from the plan
- **INTERFACE §17, bridge rows `update_shadow`, `BonePositions`, `DrawnPoints`:** switched, as planned. None in the port.

### C lookups
`func_8080028C_chbadshad` (plan unclear): the owner's follower test calls `func_80105494`, a pool lookup (the port reads the
activity word's index); the manager's old stub for it would have answered an object for any owner, so the update entries run it
for real with the pool of the followers. `subaddieskeleton_entrypoint_2` and `fx.c`'s call (survivor): the call is made only
for a bone other than -1.

### Glitch candidates, narrowed domains, deferred entries closed
None in the port. Fragments: none needed (no new module, type, deferred entry or finding, no new `pub mod`).

### Mutation check
Round 1, job `w9-0001` (`workers/w9/mut/w9-0001/result.md`): 19 mutants of the three call sites (the shadow's call removed,
doubled, made conditional on the blob bit, on the zones and on the activity, moved before the marker's sync, the floor tint,
the animation and the kind's update; the bone's call removed and its bone, its result and its place changed; the stun effect's
point removed, its bone changed, replaced by 0, and asked for the bone -1): caught 18, survived 1. The survivor `fx-point-for-no-bone`
(`real_bone` replaced by the plain `Option`) is equivalent in the oracle: the adapter turns the original's -1 into `None` before the call;
`Some(-1)` is the unit test's (`the_original_s_minus_one_is_no_bone`). Round 2 reruns all 19 with that mutant marked
`expect = "equivalent"`; its ticket and the source-hash line are in the worker's final answer.
