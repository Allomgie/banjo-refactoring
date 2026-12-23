## Findings: bt_game_content::interactables::station_doors (from overlays/ch/{dino/traindoor, dino/traindoorswitch, lava/traindoor, lava/traindoorswitch, hagstraindoor, hagstraindoorswit, ghostdoor, factory/stationdoors}.c)

5a-1 of layer 5a, the unit's last: the 28 functions of eight TUs, the doors of the five train stations and four of their switches. The four two-leaf or sliding doors are built on the door library (`interactables/door`); the switches on the switch library (`SwitchWorld`, `bind_flag`, `deactivate_when_pressed`); Grunty Industries' door, which rises, has its own update and draw. `rest_fns.py` shows 0 open for the plan `5a/g1/station_doors.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/dino/traindoor.c` | `tdl_door_*` | 3 | 3 | 3000 each |
| `overlays/ch/dino/traindoorswitch.c` | `tdl_switch_*` | 3 | 3 | 3000 each |
| `overlays/ch/lava/traindoor.c` | `hfp_door_*` | 2 | 2 | 3000 each |
| `overlays/ch/lava/traindoorswitch.c` | `hfp_switch_*` | 3 | 3 | 3000 each |
| `overlays/ch/hagstraindoor.c` | `ioh_door_*` | 3 | 3 | 3000 each |
| `overlays/ch/hagstraindoorswit.c` | `ioh_switch_*` | 3 | 3 | 3000 each |
| `overlays/ch/ghostdoor.c` | `ww_door_*`, `ww_switch_*` | 6 | 6 | 3000 each |
| `overlays/ch/factory/stationdoors.c` | `gi_door_*` | 5 | 5 | 3000 each |

All 28 entries are compared, the nine descriptor getters (`*_entrypoint_N`) included: the adapter checks their hook slots and hands out the descriptor's address.

### The port

- One module, `interactables::station_doors`, registered through `interactable_kinds` (`station_doors_kinds`, nine kinds). Every `KindEntry` carries `kind_data(OVERLAY, symbol address)` (D-W5-42); a unit test checks that each descriptor lies in its overlay.
- The station flags (`STATION_UNLOCKED_TDL`, `_HFPL`, `_IOH`, `_WW`, `_GI`), the actor ids and the maps are module constants, as in `roof_doors`; there is no new `impl GameFlag` block.
- Two-leaf doors: `place_leaf` clears the actor's position, moves the marker to it (`body::sync_marker_rotation`, called directly: the door library calls it, so it lies inside `DoorWorld`) and turns the second leaf (placement value `SECOND_LEAF` = 0x32) by half a turn; `LeafModels::of` gives the second leaf the first model.
- Typed kind state: `GiStationDoor` (the height the door stood at when it began to rise, local word 7).
- ROM content in `Interactables`: `StationDoorsData` (Grunty Industries' rise loop and stop sound).
- Reused from `world_entry_doors` (its `pub(super)` items): `mark_for_deletion`, `step_actor_timer_or_expire`.
- The Witchyworld switch's shot is `SwitchServices::enter_pod_with_node_camera` (inside the switch's bound); Grunty Industries' is `CameraWorld::main_enter_pod_with_node_camera` (inside `DoorWorld`).
- \[D\] notes in the module docs: the Isle o' Hags switch has no `return` on the library's path (the port returns the library's reply); Grunty Industries' first update is declared with a result and returns none.

### The services methods (one line each: port item and bound, why it is a service)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound; the others are called directly.

| Trait | Method | Original | Port item and bound, why |
|---|---|---|---|
| `StationDoorServices: DoorWorld` | `set_model` | `func_80103140` | `model::set_model`; bound `ResourceWorld`, inside `DoorWorld`. Kept a service by the exception of DECISIONS_PROVISIONAL l.76 / D-W5-52: it releases the old model and loads and measures the new one from the asset cache, state a case cannot hold (as in `world_entry_doors` and `dino_switches`). |
| `StationDoorServices` | `scaled_model_height` | `func_80103EF4` | `metrics::scaled_model_height`; bound `ActorWorld + ModelWorld` (`ModelWorld` is outside `DoorWorld`). |
| `StationDoorServices` | `standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld` (outside `DoorWorld`). |
| `StationSwitchServices: SwitchServices` | `start_cutscene` | `_glcutDll_entrypoint_6` | `cutscene::director::start_cutscene`; bound `DirectorBounds` (outside the switch's bound). |
| `StationSwitchServices` | `probe_floor` | `func_80104E78` | `floor::probe_floor`; bound `ActorWorld + SpatialWorld` (`SpatialWorld` is outside the switch's bound). |

Called directly (inside the kind's bound): the door library, `cutscene_runs`, `progress_flag`, `sync_marker_rotation`, `ModelRenderWorld::set_extra_scale` (`func_800DF500`, inside `DoorWorld`; a services method of the same name would be ambiguous, E0034), `start_animation`, the audio kit, `Actor::set_active`, `CameraWorld::main_enter_pod_with_node_camera`, `SwitchServices::send_to_actor_id` and `enter_pod_with_node_camera`, `remap_clamped`, `vec3::clear`.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `StationDoorsData` (`Interactables::station_doors`) | `D_80800250_chfactorystationdoors` (`gi_rise_loop`), `D_8080025C_chfactorystationdoors` (`gi_stop`) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_interactables.rs`: the stand-ins of `StationDoorServices` and `StationSwitchServices` (`--check` green). No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`: the `Interactables` field `station_doors: StationDoorsData`.
- `crates/bt-game-content/src/interactables.rs`: `pub mod station_doors;`, the `use` line, `+ StationDoorServices + StationSwitchWorld` in both bound lists of `InteractablesWorld`, `kinds.extend(station_doors_kinds::<W>())`.
- `mips-runner/port_tests/src/lib.rs`: `pub mod content_interactables_station_doors;`, the unit's base `MODULES` entry and the 11 extra `MODULES` entries below.
- `mips-runner/port_tests/src/content_interactables_door_world.rs` (shared `DoorCase`):
  - `impl ModelRenderWorld for DoorCase`: the `unreached_draw_settings_methods!` call is written out as its six methods; five stay `unreachable!`, `set_extra_scale` logs the stub `func_800DF500` (x, y, z).
  - `arch_lazy_block`, its check in `logging()` and `arch_settle_block()`, copied from main (517 arch_grill), byte-identical (checked by script), because w17's runner did not have them yet; the station doors' builders use it, because three of them move the marker before the builder allocates the door's block.
  - The other users of `DoorCase` (`area51_gate`, `door`, `electric_fence`, `lobby_door`, `switch_sets`, `temple`, `wasp_statue`, `world_entry_doors`, `small_triggers`) are re-run by the full gate. The `set_extra_scale` change only replaces an `unreachable!` (no other user reaches it); the lazy-block lines are main's.
- The unit implements no trait a second time for `DoorCase`; its impls are for its own services traits.

### Extra specifications and `MODULES` entries

The adapter's `SPEC` is `station_doors_tdl`. Further entries in `lib.rs`: `content_interactables_station_doors_` + `tdl_run`, `tdl_switch`, `hfp`, `hfp_switch`, `ioh`, `ioh_run`, `ioh_switch`, `ww`, `ww_run`, `ww_switch`, `gi`.

The specs are generated by the worker's `scripts/gen_specs.py` from the committed roof-doors specs (doors: `roof_doors`, `roof_doors_run`; switches: `roof_doors_switch`; Grunty Industries: `main_entrance`), with the unit's overlays (rule 21), messages and specials (placement 0x32 values, Grunty Industries' quarter-turn yaw and timer bounds).

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** five functions carry the `b10` switch, found by a run without any switch (w17-o0004): the four door first updates (`tdl` 214, `hfp` 117, `ioh` 214, `ww` 223 of 3000 cases) and `ioh_door_on_message` (1). A subnormal product is flushed on the console and traps in the port's conversion to a whole number; latent, one row in `integration/deviations_sec5.md`. The other 14 hooks are compared with the tiny values on and show no difference.
- **Float-to-int traps:** the specs of the non-getter functions use `traps = "float_to_int"`.
- Not reached by a mutant (no original references them, only `station_doors_kinds`): the actor ids (`TDL_DOOR`, …) and the `*_DATA` constants. The `*_DATA` constants are checked by the unit test `the_descriptors_lie_in_their_overlays`, the ids by the kind registration.

### Verification

- Oracle: tickets w17-o0001 (build failure: the world's stand-ins were not regenerated yet), w17-o0002 (25 of 28: the marker's move before the builder was a stub, now the real call with the lazy block), w17-o0003 (green), w17-o0004 (no `b10` switch, to find the functions that need it), w17-o0005: green on the final tree, 12 specifications, 28 entries, 0 mismatches.
- Mutation (`mut.sh`, 144 frozen mutants of every ported body and its constants, plus two appended compiling copies m0144 and m0145 of the build errors m0109 and m0131): first round w17-0001 (100) and w17-0002 (44); final ticket w17-0003, all 146 on the final tree: 143 caught, 2 build errors (their copies are caught), 1 survived; source hash of the result = source hash of the final tree: yes.
- The survivor m0083 (`hfp_door_first_update`, yaw 0.0 -> 1.0) is judged equivalent: the door slides along pitch 90, where the horizontal part of the slide is the cosine of 90 degrees times the distance, so the yaw has no effect on the whole-number pose (as `grill_door_first_update` in the arch grill unit).
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos (own targets), `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green. Gate: see the final message.
