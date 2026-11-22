## Findings: bt_game_core::world::manager, plan g1/manager (step rest_manager: core2/1EC3810.c, core2/1E80A70.c, core2/1EA0AA0.c)

The 32 functions of the plan (33 entries: `update_world` has one for the paused game), in `world/manager.rs` (the world's block, the lifecycle wrappers, the frame's update), `world/manager/map_change.rs` (the map's load, unload and change) and `world/manager/environment_markers.rs` (the five environment markers). Oracle test `world_manager`: green, 0 mismatches in every entry (600 to 1000 cases each). Verification kind `snapshot` confirmed (every function reads or writes the blocks of the specification and calls stubs; none is pure, none draws).

### Cases, traps and mismatches

| Original | Rust | Cases | Traps | Mismatches | Specials and notes |
|---|---|---|---|---|---|
| `func_800EA05C` | `WorldManager::current_map` | 600 | 0 | 0 | the halfword, unsigned |
| `func_800EA068` | `map_has` | 610 | 0 | 0 | options 0, single bits of the map table, 0xFFFFFFFF; the record NULL or an object; the callee's answer 0 or 1 |
| `func_800EA090` | `WorldManager::map_entrance` | 600 | 0 | 0 | the halfword, sign-extended |
| `func_800EA09C` | `WorldManager::world_state` | 600 | 0 | 0 | states 0 to 4 and -1 |
| `func_800EA0A8` | `free_world` | 600 | 0 | 0 | the block's address is the stub's argument |
| `func_800EA0CC` | `init_world` | 725 | 0 | 0 | K&R preload: the map as the stub's argument; map 0, 1, 0x7FFF, 0x8000, 0xFFFF; entrance and mode at the 32-bit ends |
| `func_800EA124` | `check_world` | 600 | 0 | 0 | the original's call is logged by the adapter (A) |
| `func_800EA148` | `set_world_state` | 607 | 0 | 0 | states 1, 2, 3, 0, -1 and the halfword's ends |
| `func_800EA170` | `update_world` | 600 | 0 | 0 | the game's mode not paused; update switch 0, 1, -1 and others; state 0 to 4; both "exists" words 0 and non-zero; the table's nodes found or not, the frame hooks on and off |
| `func_800EA170` | `update_world (paused)` | 600 | 0 | 0 | the game's mode 4: no weather |
| `func_800EA334` | `WorldManager::set_update_enabled` | 607 | 0 | 0 | 0x10000, 0x10001, -1, the 32-bit ends: the low halfword |
| `func_800EA340` | `WorldManager::update_enabled` | 600 | 0 | 0 | |
| `func_800EA34C` | `WorldManager::set_draw_enabled` | 607 | 0 | 0 | as the update switch |
| `func_800EA358` | `WorldManager::draw_enabled` | 600 | 0 | 0 | |
| `func_800EA364` | `WorldManager::previous_map` | 600 | 0 | 0 | the halfword, unsigned |
| `func_800A718C` | `reset_default_view` | 600 | 0 | 0 | the four calls and their literals |
| `func_800A72A4` | `load_map` | 1000 | 0 | 0 | the two flags 0, 1, -1, 256 in all combinations; the level word 0, 1, 2, 255 against the stub's 0 or 1 (equal, different); runs `func_800EA0CC` and `func_800A718C` for real |
| `func_800A7380` | `unload_map` | 604 | 0 | 0 | flush 0, 1, -1, 256; runs `func_800EA0A8` for real |
| `func_800A76F4` | `change_map` | 611 | 0 | 0 | mode 2, 3, 4, 5, 0, 1, -1, 255, 256 and the halfword's ends; the request's flags 0, 1, 255; the two progress flags' answers and the level answer drawn (all branches of H5); runs the unload and the load for real |
| `func_800C71B0` | `marker_scale` | 607 | 0 | 0 | the entry as an object of the case with a node; the node's value with the specials 49, 50, 51, 100 and the ends; the default scale 0, 0.2, 0.51, 1 and the B-10 values |
| `func_800C7230` | `set_music_volume_from_marker` | 600 | 0 | 0 | `func_800C71B0` and `func_800F10B4` for real |
| `func_800C725C` | `set_reverb_from_marker` | 600 | 0 | 0 | |
| `func_800C7290` | `set_track_volume_from_marker` | 600 | 0 | 0 | |
| `func_800C72C0` | `forget_marker_once` | 600 | 0 | 0 | armed 0, 1, 2, 255; the entry's node NULL or an object |
| `func_800C72EC` | `forget_marker_once (twin)` | 600 | 0 | 0 | the same code as `func_800C72C0` |
| `func_800C72E4` | `run_environment_hook (nothing)` | 600 | 0 | 0 | an empty function |
| `func_800C7310` | `soft_reset_from_marker` | 600 | 0 | 0 | |
| `func_800C7338` | `map_has_node` | 605 | 0 | 0 | |
| `func_800C7364` | `vote_frame_divisor` | 700 | 0 | 0 | the chosen divisor 0, 1, 2, 5 in the caller's variable |
| `func_800C73A4` | `load_environment_markers` | 600 | 0 | 0 | the five entries found or not (each of the five ids drawn), the hooks of the table run for real (`func_800C7230`, `func_800C725C`, `func_800C7290`, `func_800C72C0`, `func_800C72EC`, `func_800C71B0`, `func_800F10B4`), the node's value with the specials 49, 50, 51, 100 and the ends, the five votes, `func_80015178` for real |
| `func_800C7494` | `update_environment_markers` | 600 | 0 | 0 | the frame hooks on and off; `func_800C72E4` and `func_800C7310` for real |
| `func_800C7500` | `leave_environment_markers` | 600 | 0 | 0 | |
| `func_800C7574` | `EnvironmentMarkers::world_state_changed` | 628 | 0 | 0 | next 0 to 3, -1 and the halfword's ends |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §0.4 `EngineWorldAdditions` | `frame_throttle_mut`, `frame_pacing_mut`, `age_pose_buffers`, `release_pose_buffers` are methods of stage F's `EngineWorld` (the plan's stand-in trait does not exist on main; `frame_time`, `frame_counter` and `matrix_stack_mut` are there already) | R-up / D-4b-5: the trait where the state is | compiler: no `EngineWorldAdditions` on main |
| §0.4 `IntroSync`, `MapMeshEffects` | `start_intro_sync(MapId)`, `wait_for_intro_sync` are methods of `CutsceneWorld`; `has_map_mesh_effects`, `update_map_mesh_effects` of `MeshFxWorld` | the plan calls them "NEW in `CutsceneWorld`" and "NEW in `MeshFxWorld` (stand-in trait here)": its own words | plan §4 comments |
| §0.4 `PropsAccess` | `EnvironmentWorld` is bound by `ActorWorld` and reads `world.framework().props.node(..)` | `PropsAccess` is a stand-in; the props are a field of stage F's `Framework` | main's `Framework::props` |
| §0.4 `MusicWorld::preload_level_theme(map: i32)` | takes a `MapId` | the map's own type; the stub logs `i32::from(map.0)` | oracle: the argument is the map |
| F11 `WorldUpdate`, F18 `MapChange`, `EnvironmentWorld` | each has a blanket `impl<W: ...> X for W {}` and the supertraits are those the functions use (the plan's `WorldUpdate` also listed `ManagerWorld`, `GridWorld`, `TransitWorld`, `PropsAccess`, `ModelWorld`...: kept where used, dropped where not) | a bound trait without an impl would be implemented once per world; the unused supertraits would force every test world to implement them | compiler |
| F9 `check_world` | an empty function, as the plan says; the oracle entry compares nothing of the port's: the adapter logs the original's call to `_gsworldDll_entrypoint_4` | the callee is the lifecycle's stripped assertion, `none::matching_artifact` (P2-30) | [A] below |
| §9 hooks "compared against the build's table" | the table is one state block of the specification (`MarkerTable`): the hooks are `fn` fields that name the functions the build's table names, the ids are drawn, the node words point to objects | a generated case cannot keep the build's initialised data in a block whose other words are random; ids are ROM content (R-1.1) and must not be in the specification | the runner draws every undeclared byte of a block, and a block with an offset in its `global` is not supported (only scalar words are) |
| §9 "the three exists words" | two words: `D_80127EF0` and `D_80127EF8`; `D_80127EF4` (the screen flashes) is the draw pass's | `update_world` does not read it | C of `func_800EA170` |

No change of a fixed decision. `ManagerWorld`'s ten methods of 4b F20 and K0-D's other methods are unchanged.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800EA068`, `func_800EA0CC`, `func_800A72A4` | unverifiable ([D] rows C2, C6, C14) | as the plan: the K&R callees receive the map in the argument register; `func_800A72A4`'s level comparison is between `D_8012762C` and the callee's result, the two flags are the 3rd and 4th arguments (`reload_level`, `reset_game`) |
| `func_800A76F4` | [D] and plan unclear | a call of `func_80081724` (the overlay tidy) between `func_800A5C94` and `_glintrosyncDll_entrypoint_1` that the plan's C16 row does not list: the adapter logs it like the other dropped calls; the order of the reads of the five request bytes: all after `func_8001A2B0` |
| `func_800EA170` | plan unclear | the six dropped calls and where they lie (`func_800FFBE4` before the mesh bounce, `func_800BFCC4(1)` and `func_8001B50C` before the cache's collection, `func_800ABA9C` after it, `func_80100534` before the vertex instances, `func_800D154C` last); `func_800BFCC4` has an argument (1) |
| `func_800A7380` | plan unclear | `func_80081724` follows `func_8008B768`; `func_800A71E0` with `flush`, whose first call is `func_800D58CC` |
| `func_800C73A4`, `func_800C7494`, `func_800C7500`, `D_8011A8A0` | unverifiable | the table's data, read from the build's ELF for the symbol names only: five entries of 0x14 bytes (id, found, load, frame, leave); entries 0 and 1 load `func_800C72C0` / `func_800C72EC`, entry 0 has `func_800C72E4` and entry 1 `func_800C7310` as frame hooks, entries 2 to 4 load `func_800C7290`, `func_800C7230`, `func_800C725C`, nothing leaves; `D_8011A904` starts armed |

### Glitch candidates and narrowed domains

- Glitch candidates: none new. The plan's Q-4b1-13 (2) is a defined bug and is reproduced (`ManagerWorld::map_level(MapId::NONE)`), DEVIATIONS row in `deviations.md`.
- Panics with a message: `environment_hooks` for an entry beyond the table ("the table has 5 entries, there is no entry N", unit test); `marker_scale` without a found node ("the entry has no found node (the original reads a null pointer)"; unreached: the hooks run only for found entries and the case that forgets an entry runs no later hook of it). Neither is a narrowing of a value the original takes; no DEVIATIONS row (not reachable from the game).
- Narrowed domains (Q-4b1-6): `set_world_state` takes the halfword, `change_map` takes `i16`, `world_state_changed` takes the halfword; the specification's inputs are the halfword types, so the oracle covers exactly the domain.

### Declarations added (D-4b-5), by the function that needs each

| Trait (file) | Method | Original | Needed by |
|---|---|---|---|
| `FrameworkWorld` (`actors/framework/world.rs`) | `update_world_objects` | `func_800E97C0` | `update_world` |
| | `finish_frame` | `func_800FFBEC` | `update_world` |
| | `spawn_after_load`, `set_spawn_after_load(i32)` | `func_800A5C94`, `func_800A5CF0` | `change_map` |
| | `reset_world_objects` | `func_800E96E0` | `load_map` |
| `EngineWorld` (same) | `frame_throttle_mut`, `frame_pacing_mut`, `age_pose_buffers`, `release_pose_buffers` | `func_800C718C`, `func_80015178`, `func_8008B850`, `func_8008B768` | `update_world`, `load_environment_markers`, `unload_map` |
| `SoundWorld` (same) | `free_finished_channels`, `free_finished_sources`, `set_reverb_settings(f32, f32)` | `func_8010D7EC`, `func_800C2AB8`, `func_800C4308` | `update_world`, `unload_map`, the markers |
| `ParticleWorld` (same) | `update_weather`, `update_shared_emitters`, `update_emitters` | `func_800B7E38`, `func_800B592C`, `func_800B50F0` | `update_world` |
| `LightingWorld` (same) | `has_light_tweens`, `update_light_tweens`, `end_light_frame` | `D_80127EF0`, `_sulights_entrypoint_9`, `func_800C8A08` | `update_world` |
| `MusicWorld` (same) | `update_music`, `set_theme_volume_enabled`, `set_theme_volume`, `set_default_pair`, `preload_level_theme(MapId)` | `func_800FB968`, `func_800FF000`, `func_800FF01C`, `func_800FC9B4`, `_cothemedll_entrypoint_0` | `unload_map`, `change_map`, the markers, `init_world` |
| `ModelRenderWorld` (same) | `reset_animated_textures`, `advance_animated_textures`, `release_pending_vertex_instances` | `func_800DBB5C`, `func_800DBC68`, `func_80100C74` | `init_world`, `update_world` |
| `SpriteWorld` (same) | `advance_sprite_animations` | `func_800E8A68` | `update_world` |
| `ModelWorld` (same) | `collect_unused_assets(i32)`, `evict_assets`, `release_deferred_assets` | `func_800D6E54`, `func_800D6C64`, `func_800D58CC` | `update_world`, `unload_map` |
| `PlatformWorld` (new, same file) | `wait_for_graphics`, `note_map_loaded` | `func_8001A2B0`, `func_80015768` | `unload_map`, `change_map` |
| `SessionWorld` (`session.rs`) | `set_game_mode(i16, i32)`, `free_game`, `init_game(bool)` | `func_800A759C`, `_gcgame_entrypoint_1`, `_gcgame_entrypoint_0` | `change_map`, `load_map` |
| `CutsceneWorld` (`subsystems/cutscene.rs`) | `start_intro_sync(MapId)`, `wait_for_intro_sync` | `_glintrosyncDll_entrypoint_0`, `_1` | `change_map` |
| `MeshFxWorld` (`world/mesh_fx.rs`) | `has_map_mesh_effects`, `update_map_mesh_effects` | `D_80127EF8`, `_idworld_entrypoint_5` | `update_world` |
| `PartyWorld` (new, `actors/player/party.rs`) | `update_players` | `func_800F84FC` | `update_world` |
| `VitalsWorld` (new, `actors/player/vitals.rs`) | `update_air` | `func_800CF264` | `update_world` |

All required (no default body). One unreached stub per method went into every test world of the crate and of the runner that implements the trait: the generated macros `unreached_engine_world`, `k0d_mesh_fx_world_stubs` and `k0d_cutscene_world_stubs` (both `test_stubs.rs` and the runner's `framework_stubs.rs`), and an explicit stub in each other implementor (a script, about 110 impl blocks). `PartyWorld` is also declared by `rest_transit` (D-4b-9): the coordinator merges the two declarations of the trait (this unit adds the one method `update_players`); `VitalsWorld` is 4c's, with one method. `ScreenEffectWorld` is not touched.

### Changes to code on main

Only the stubs above and the new trait items. No function of another module changed; no fault found in a function of the plan's core (the plan has none on main).

### Findings

- **[A]** The original's calls that the port does not make (the defragmentation and the heap's ageing, D-20) are stubs of the specification and are logged by the adapter's world at the places where the original makes them: the comparison holds the order of what the port does make against them, it does not check that the port leaves them out. Likewise the flush's second `release_deferred_assets` is logged as `func_800A71E0`, and `check_world` logs the original's call to the stripped assertion.
- **[A]** `prepare_map` takes the map only (P2-31); the stub of `_gcsectionDll_entrypoint_0` logs its first argument only.
- **[A]** The maps of the request are sign-extended halfwords in the original and zero-extended in the port: the generated maps of `change_map` stay below 0x8000, as every map of the game does.
- **[A]** The cases draw the table's node ids at random; the build's ids (ROM content) are not in the specification. The assignment of hooks to entries is.
- **Runner / brief:** the brief says undeclared bytes of a layout are 0 in the generated cases. They are random: a state block whose function-pointer words were undeclared made the original call random addresses and the test process died with SIGSEGV (after bad instruction fetches). Every word the original reads must be declared (the specification's `MarkerTable` does, with fixed 0 words). A state word's `global` with an offset works for scalar words only, not for a block.
- **Runner:** `StubArg::null()` is for a pointee behind NULL; a plain `ptr` argument that is NULL is `StubArg::ptr(0)`.
- Glitch candidates: none. Deferred entries closed: none (none named). `types.toml`: no new entry (K0-D made every type's entry; the unit adds only private helpers and traits).

### The mutation check

311 mutants in `workers/w10/scripts/mutants.toml` (statement drops, swapped neighbours, inverted and shifted tests, wrong constants and arguments, the table's hooks, the flags of the request, the votes), all through the oracle test `world_manager` and the crate's unit tests for the survivors.

Round 1, ticket `w10-0001` (`workers/w10/mut/w10-0001/result.md`): 295 caught, 3 build-error, 10 survived, 3 caught-unit. Round 2, the final job, ticket `w10-0002` (`workers/w10/mut/w10-0002/result.md`, `--only` the 16 mutants below): 0 build-error, 0 not-applied, the verdicts in the last column. Every other mutant is `caught` in round 1 by the oracle (the sources of those mutants did not change afterwards but for what is listed here).

| Mutants | Round 1 | What it was | Round 2 |
|---|---|---|---|
| m113, m210, m215 | build-error | the three level tests (`LevelId` was not imported where the mutant used it) | the mutants rewritten with `Default::default()` and a byte test: caught |
| m164, m165, m166 | survived | the value of the low byte `change_map` stores in `mode_after_load` while it runs (+1, a flag, saturated) | **unobservable by the oracle**: nothing the oracle can see reads the byte before the function sets it back to 2 (the stubs read no memory). The store is now a helper with a unit test: caught-unit |
| m167 | survived | the store dropped (now: the call of the helper dropped) | **unobservable, assumption [A]**: as above; the unit test covers the helper, not its call: expected-equivalent |
| m171 | survived | `carried_over` not restored after the change | **unobservable, assumption [A]**: the stubs write no memory, so the saved halfword never changes in between; the real callees (the mode switch, the game's and the level's set-up) do change it: expected-equivalent. The line is the C's `field0 = unk_6` |
| m187, m188 | survived | two unobservable neighbours swapped (the byte's store and the loading mode / the spawn switch) | unobservable, [A]: expected-equivalent |
| m220, m232 | caught-unit | the table's assignment of an empty hook: entry 0 without its empty frame hook, a leave hook that is the empty function | **equivalent for the oracle**: the empty function changes nothing the log or the state shows; the unit test of the table's assignment sees it: caught-unit |
| m255 | caught-unit | `ForgetOnce` that clears every entry | a gap in the adapter, closed: the direct entries of the hooks restored the other entries after the call; they now keep the table of the case, so the oracle sees it: caught |
| m298, m299, m300 | survived | the walk of the frame hooks descending, without the first or the last entry | **equivalent for the build's table**: only entry 1's frame hook does anything (entry 0's is the empty function, entries 2 to 4 have none): expected-equivalent |

### Decisions a reviewer should check

1. **The dropped calls in the oracle.** Every call the original makes and the port does not (defragmentation and heap ageing, D-20) is a stub of the specification, and the adapter's world logs it where the original makes it. The alternative, running them for real (`allow`), would run the heap and overlay code of the original (`func_80081724` unloads overlays) in every case.
2. **`check_world` and the flush's second release** are modelled in the adapter the same way ([A] above).
3. **Hooks as `fn` fields of a state block.** The table is a block of the specification with the build's hook assignment as function names and drawn ids; the port's `environment_hooks` is compared with it through the three table walks. The assignment is also stated in the unit test `the_table_has_five_entries_with_the_hooks_of_the_build`.
4. **`PartyWorld` is declared here with one method, and by `rest_transit` with the rest** (D-4b-9 applies the same way: one trait, merged by the coordinator). `VitalsWorld` likewise (one method, 4c's trait).
5. **`mode_after_load`** (`GameCore`, +0x1C): `change_map` stores the low byte of its mode while it runs and sets 2 at the end. Nothing the oracle can see reads the first value (the stubs read no memory), so the store is a private helper with a unit test; the mutants that change it are `caught-unit`, the one that drops the call survives (below).
6. **The port's `WorldUpdate`, `MapChange` and `EnvironmentWorld` are blanket-implemented bound traits** (the plan's declarations had no impl).

### Open questions

- The author's decision on Q-4b1-13 (1), the uninitialised warp of `func_800A05DC`, is not this unit's (transit).
- `EnvironmentMarkers::node_ids` and `forget_armed` are ROM content that `bt_game` has to load (the table's five ids; the armed byte starts as 1): not this unit's, noted for the loader's owner (4d/bt_game).
- The two declarations of `PartyWorld` (here and `rest_transit`) need the coordinator's merge.

### Gate

| Command | Result |
|---|---|
| port repo: `cargo fmt --check` | pass |
| port repo: `cargo clippy --all-targets -- -D warnings` | pass |
| port repo: `cargo test` | pass (761 unit tests in `bt_game_core`, nine of them this unit's) |
| port repo: `cargo doc --no-deps -p bt_game_core` with warnings as errors | pass |
| port repo: `check_mapping.py tree`, `coverage`, `lint_port.py`, `spec_skeleton.py --check` (`manager.toml`) | pass |
| runner repo: `cargo fmt` | done |
| runner repo: `cargo clippy --release --all-targets -- -D warnings` | pass |
| runner repo: `cargo test --release -p port_tests --test world_manager` | pass, 0 mismatches in all 33 entries |
| `gate_full.sh 10 --no-stamp` | GREEN: the suite 430 of 430 in 234 s (291 s with the port repository's checks), first run; run once more after the last edit, its result is in the final answer |

Runs until green: the oracle test needed four full runs and about thirty single-function runs (`WORLD_MANAGER_ONLY`): the first died with SIGSEGV in the first entry that calls a hook (the table block's undeclared words are random, see the findings), the second showed two adapter faults (a NULL `ptr` argument logged with `StubArg::null()`, and the dropped call `func_80081724` of `change_map` that the plan does not list), the third was green. The entries of the hooks were added afterwards and were green at their first run. The whole suite: two full gate runs (the first green at its first run).

Files changed (port repository): `crates/bt-game-core/src/world/manager.rs`, `world/manager/map_change.rs`, `world/manager/environment_markers.rs`, the trait declarations and stubs in `actors/framework/world.rs`, `actors/framework/test_stubs.rs`, `session.rs`, `subsystems/cutscene.rs`, `world/mesh_fx.rs`, `actors/player/party.rs`, `actors/player/vitals.rs`, the stubs in the test worlds of `world/transit.rs`, `subsystems/progress.rs` and `actors/framework/{population,expression,markers,manager,animation/playback,snapshot,auto_spawn}.rs`, the specification `verification/specs/bt_game_core/world/manager.toml` and this report. Runner repository (`port_tests` only): `src/world_manager.rs`, `src/world_manager/{world,traits}.rs` (private submodules, no helper line for `lib.rs`), `tests/world_manager.rs`, the one line `pub mod world_manager;` in `src/lib.rs` (also in `integration/lib_rs.txt`), and the stubs of the new trait methods in the adapters and macros that implement the extended traits (`src/framework_stubs.rs` and about forty adapters). Fragments in `integration/`: `mapping.toml`, `deviations.md`, `decomp_notes.md`, `lib_rs.txt` (no `types.toml`, `deferred.toml` or `cargo_deps.txt`: nothing to add).
