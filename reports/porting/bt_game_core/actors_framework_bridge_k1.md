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
