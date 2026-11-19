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
