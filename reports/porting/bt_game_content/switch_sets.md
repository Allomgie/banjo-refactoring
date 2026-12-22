## Findings: bt_game_content::interactables::{drawbridge_switches, perspex_box, shock_pad_switch, flight_pad_switch, link_grills, wall_crusher, wall_crusher::switch} (from overlays/ch/{drawbridgeswites, perspexbox, perspexboxswit, castleshockpadswit, witchy/shockpadswitch, factory/flypad, factory/linkgrill, factory/crusher}.c)

5a-2 U2 of layer 5a: the 51 functions of eight switch-set TUs, each kind family on a narrow `<Family>Services` trait with `SwitchServices` as its supertrait (D-W5-41, rules 19/19a; the coordinator accepted the narrow traits). `rest_fns.py` shows 0 open for the plan `5a/g2/switch_sets.md`.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/drawbridgeswites.c` | `drawbridge_switches` | 11 | 6 (+ the two helpers, which are the library's linked-switch functions) | 800 each | 0 | 0 |
| `overlays/ch/perspexbox.c` | `perspex_box` | 2 | 1 | 800 | 0 | 0 |
| `overlays/ch/perspexboxswit.c` | `perspex_box` (switch) | 3 | 2 | 800 each | 0 | 0 |
| `overlays/ch/castleshockpadswit.c` | `shock_pad_switch` | 3 | 2 | 800 each | 0 | 0 |
| `overlays/ch/witchy/shockpadswitch.c` | `shock_pad_switch` | 3 | 2 | 800 each | 0 | 0 |
| `overlays/ch/factory/flypad.c` | `flight_pad_switch` | 7 | 4 | 800 each | 0 | 0 |
| `overlays/ch/factory/linkgrill.c` | `link_grills` | 8 | 5 | 800 each (the grate 1500) | 0 | 0 |
| `overlays/ch/factory/crusher.c` | `wall_crusher`, `wall_crusher::switch` | 14 | 6 (update, message and first update 1500 each) | 800 to 1500 | 0 | 0 |

The functions that are not compared are the descriptor getters (`*_entrypoint_N`: they hand out an address; `content_kind_registration` and the registration entries check the descriptors) and the crusher's helpers (`place`, `partner_of`, `push_player_out`, `player_in_corridor`, `crush_player`, `keep_player_between`), which run inside `update` and `on_message` with their original names in the specs' `allow` list. Oracle runs of this unit: 7 tickets (w2-o0001 to w2-o0006; the first runs found the adapter and specification gaps listed in NOTES, the last of the unit is green) plus w2-o0007 for the door-world re-runs; the last run of the adapter is green: 0 mismatches over 25 900 cases.

### The port

- One module per kind family in `interactables/`, registered through `interactable_kinds`; the crusher pair is `wall_crusher` (the halves) and `wall_crusher::switch` (the switch that stops them).
- The drawbridge switches and the relay are linked switches of the library (`bind_linked`, `on_message_linked`); the two shock-pad switches share `bind` and `on_message` with a `ShockPadSwitchParams` each; the grate (`link_grills`) is built with the door library.
- Typed kind state: `CrusherWalls` (local words), `CrusherBox` (data block 0), `ShockPadSwitch` (local block with the library's `Switch`). Services traits keep `SwitchServices` as supertrait; `PerspexBoxServices` and `PerspexBoxSwitchServices` are separate (box and switch have different bounds).
- **Direct calls (coordinator, 2026-12-22):** `tannoy::announce` is called directly by the crusher switch (`WallCrusherSwitchWorld` includes `TannoyWorld`); no services method.
- **Messages:** module constants `wall_crusher::messages::{CAUGHT, RELEASED}` (0xB9, 0xBA; sender and receiver are both content kinds) and `flight_pad_switch::messages::DEFER_QUERY` (0x0C).
- **F29 (no original):** `crusher_blend`, `set_crusher_blend`, `set_crusher_state` are small pub fns of `wall_crusher` for 5d-1's EMP controller; each has a unit test and says in its doc that it has no original and who uses it.
- **F12:** the flight pad's empty first update `func_80800080_chfactoryflypad` is the empty `pad_first_update` with its alias (not on the descriptor function).
- `fetch_data_block(actor, slot)` is a services method of the crusher (the original's `func_80100094`): the typed block is read from the actor; the oracle's stub hands the block out (precedent: cannon, bill_drill).

### The services methods (one line each: port item and bound, why it is a service)

Rule 19a: a callee is a services method when the bound of its port item is wider than `ActorWorld`; ActorWorld-bounded items and pure `bt_core` helpers are called directly (the specs list the originals in `allow`).

| Module | Method | Original | Port item and bound (from the trait's doc) |
|---|---|---|---|
| `perspex_box` (`PerspexBoxServices`) | `run_particle_script` | `func_800BABB8` | runs a particle script (`particles::script::run_script`). |
| `perspex_box` (`PerspexBoxServices`) | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | plays a one-shot sound of an actor at a position (`effects::audio::play_one_shot`). |
| `perspex_box` (`PerspexBoxServices`) | `start_track_if_free` | `func_800FC6B0` | starts a music track if it is free (`MusicState::start_track_if_free`; it takes the music environment, so it is a service). |
| `perspex_box` (`PerspexBoxSwitchServices`) | `probe_floor` | `func_80104E78` | puts the actor on the floor below it (`floor::probe_floor`; bound `ActorWorld + SpatialWorld`). |
| `shock_pad_switch` (`ShockPadSwitchServices`) | `props_of_id_and_selector` | `_subaddiemarker_entrypoint_1` | the node props of an id with a selector, among the first 40 of the id (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`). |
| `shock_pad_switch` (`ShockPadSwitchServices`) | `defer_message` | `func_80108B04` | queues the delivery of a message to an actor after the actor loop (`spawn::defer_message`; bound `DeferredWorld`). |
| `shock_pad_switch` (`ShockPadSwitchServices`) | `appear_effect` | `_chappearfx_entrypoint_1` | starts an appear effect at a target (`appear_fx::appear_effect`; bound `AppearBounds`). |
| `flight_pad_switch` (`FlightPadServices`) | `start_cutscene` | `_glcutDll_entrypoint_6` | starts a cutscene (`cutscene::director::start_cutscene`; bound `DirectorBounds`). |
| `flight_pad_switch` (`FlightPadServices`) | `cutscene_runs` | `_glcutDll_entrypoint_19` | whether the cutscene of an id runs (`cutscene::director::cutscene_runs`; bound `DirectorBounds`). |
| `flight_pad_switch` (`FlightPadServices`) | `defer_message` | `func_80108B04` | queues the delivery of a message to an actor after the actor loop (`spawn::defer_message`; bound `DeferredWorld`). |
| `flight_pad_switch` (`FlightPadServices`) | `appear_effect` | `_chappearfx_entrypoint_1` | starts an appear effect at a target (`appear_fx::appear_effect`; bound `AppearBounds`). |
| `link_grills` (`LinkGrillsServices`) | `count_props_with_id_below` | `_gccubesearch_entrypoint_10` | how many of the first `limit` props with an id below `id` have a placement before the actor's (`spatial::count_props_with_id_below`; bound `SpatialState + ActorWorld`). |
| `link_grills` (`LinkGrillsServices`) | `explode_skeleton_at` | `_chskeletonexplode_entrypoint_7` | starts the explosion of a skeleton at a point (`skeleton::explode_skeleton_at`; bound `ExploderBounds`). |
| `link_grills` (`LinkGrillsServices`) | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | plays a one-shot sound of an actor at a position (`effects::audio::play_one_shot`). |
| `link_grills` (`LinkGrillsServices`) | `create_from_script` | `func_800BBCB8` | bursts the particles of a script at a position (`particles::script::create_from_script`). |
| `wall_crusher` (`WallCrusherServices`) | `start_animation` | `func_80101FDC` | starts an animation of the actor, which is also its state (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `scaled_model_bounds` | `func_80104004` | the corners of the model's box at the actor's scale (`metrics::scaled_model_bounds`; bound `ResourceWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `is_noticeable` | `func_800F6478` | whether a player can be seen and caught (`queries::is_noticeable`; bound `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `player_position` | `func_800F5A00` | a player's position (`Player::position`, read through `PlayersState`). |
| `wall_crusher` (`WallCrusherServices`) | `health` | `func_800F5578` | a player's health (`vitals::health`; bound `PlayersState`). |
| `wall_crusher` (`WallCrusherServices`) | `push_out_of_box` | `func_800F4D18` | pushes a player out of a box (`actions::push_out_of_box`; bound `PlayersState + BySlotServices`). |
| `wall_crusher` (`WallCrusherServices`) | `fetch_data_block` | `func_80100094` | fetches the actor's data block `slot`; the typed block is then read from the actor (the original asks for it where it uses it). |
| `wall_crusher` (`WallCrusherServices`) | `move_player_to` | `func_800F8418` | makes a player's next move lead to a point (`Player::move_to`, read through `PlayersState`). |
| `wall_crusher` (`WallCrusherServices`) | `send_interrupt` | `func_800F7B9C` | sends a player an interrupt (`state_machine::send_interrupt`; bound `PlayersState + StateTableWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `start_shake_at` | `func_800E1610` | starts a camera shake whose source is at a point (`shakes::start_shake_at`; bound `CameraState + EngineWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `set_shake_range` | `func_800E148C` | sets the distances a camera shake reaches (`Shakes::set_range`, read through `CameraState`). |
| `wall_crusher` (`WallCrusherServices`) | `player_or_camera_position_in_play` | `func_8010D640` | the main player's position while it plays and no cutscene runs, else the camera's (`player_sense::player_or_camera_position_in_play`; bound `ActorWorld + PlayerWorld + CutsceneWorld + ViewWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `start_rumble` | `func_80018820` | starts a constant rumble of a controller (`Rumble::request_constant`, read through `EngineWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | plays a one-shot sound of an actor (`audio::play_one_shot`; bound `ActorWorld + SoundWorld`). |
| `wall_crusher` (`WallCrusherServices`) | `view_position` | `func_800E3980` | the current view's position (`View::position`). |
| `wall_crusher` (`WallCrusherServices`) | `standard_draw` | `func_80101870` | the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`). |
| `wall_crusher::switch` (`WallCrusherSwitchServices`) | `start_dialog` | `_subaddiedialog_entrypoint_11` | starts a dialog with the camera looking at a point; the dialog system's answer (`talk::start_dialog`; bound `DialogWorld`). |


### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `PerspexBoxData` (`Interactables::perspex_box`) | `D_80800090_chperspexbox` (glass particles), `D_80800124_chperspexbox` (smashing sound) |
| `LinkGrillsData` (`Interactables::link_grills`) | `D_80800200_chfactorylinkgrill` (burst particles), `D_80800244_chfactorylinkgrill` (breaking sound) |
| `WallCrusherData` (`Interactables::wall_crusher`) | `D_80800AE0_chfactorycrusher` (the walls' slam sound) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_interactables.rs`: the new services traits' generated stand-ins (one regeneration changed one file each time).

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`: the three `Interactables` fields `perspex_box`, `link_grills`, `wall_crusher`.
- `crates/bt-game-content/src/interactables.rs`: the `pub mod` lines, the `InteractablesWorld` bundle, `interactable_kinds`.
- `mips-runner/port_tests/src/content_interactables_door_world.rs` (**door-world hunk**, coordinator's OK 2026-12-22): `SoundWorld::play_sound_with_pitch_and_volume` and `CutsceneWorld::play_sound_later` of `DoorCase` log the stubs `func_800C3FC0` and `func_800C9BB4` instead of `unreachable!`, so that the tannoy's direct call runs in the oracle. The door, temple, wasp_statue, area51_gate and electric_fence adapters were re-run on the final tree: ticket w2-o0007 PASSED, 207 400 cases, 0 mismatches in all five (door, temple, wasp_statue, area51_gate, electric_fence).
- `mips-runner/port_tests/src/lib.rs`: `pub mod content_interactables_switch_sets;` and the ten extra `MODULES` entries below.

### Extra specifications and `MODULES` entries

The adapter's `SPEC` is the drawbridge spec (the integration's entry). The ten further entries, already in `lib.rs`: `content_interactables_switch_sets_perspex_box`, `_perspex_box_switch`, `_link_grills`, `_link_grills_switch`, `_link_grills_grate`, `_flight_pad_switch`, `_shock_pad_switch_castle`, `_shock_pad_switch_witchyworld`, `_wall_crusher`, `_wall_crusher_switch`.

### Coverage gaps (rule 20) and their unit tests

The oracle's door world cannot spawn an actor, search for a second actor or run the dialog camera, so these branches are left out of the specifications' message ranges and are pinned by unit tests (`wall_crusher/test_world.rs` is the recording world):

| Branch | Why the oracle cannot run it | Unit test |
|---|---|---|
| flight pad `AFTER_LOOP` (spawn of the real pad, appear effect, deletion) | `kind_of` of the spawn is unreachable in `DoorCase` | `flight_pad_switch::tests::the_placeholder_is_replaced_by_the_real_pad` |
| flight pad `MAP_LOADED` (the shot to the next pad) | the next pad is a second actor | `flight_pad_switch::tests::the_shot_pad_looks_at_the_next_pad` |
| shock-pad switches `AFTER_LOOP` (spawn of the shock-jump pad) | spawn | `shock_pad_switch::tests::the_shock_jump_pad_appears_after_the_loop` |
| crusher `ACTIVATED` (partner search) | the search for the second half | `wall_crusher::tests::the_activation_finds_the_partner` |
| crusher shot end with two different halves | the cases use the half as its own partner | `wall_crusher::tests::the_shots_end_frees_both_halves` |
| the corridor's edges and the rumble threshold | too rare among drawn positions | `the_corridor_has_open_edges`, `the_shot_comes_from_the_players_side`, `the_rumble_needs_more_than_the_threshold` |

### Verification

- Oracle: 7 tickets (w2-o0001 to w2-o0006; the first runs found the adapter and specification gaps listed in NOTES, the last of the unit is green) plus w2-o0007 for the door-world re-runs; 11 specifications, 28 compared functions, 0 traps, 0 mismatches.
- Mutation (`mut.sh`, frozen mutants of every ported body: operators, comparisons, literals, negations, deleted calls; targets: the adapter's oracle test, `content_kind_registration`, and the unit tests as the survivors' last stage): last round w2-0005: 279 mutants, 223 caught, 20 caught-panic, 36 caught-unit (the branches of the table above), 0 survived. Every mutant is caught; the registration constants by `content_kind_registration` (caught-panic), the spawn, search and boundary branches by the unit tests above (caught-unit); the result's source hash is that of the final tree. No equivalents, no survivors. Earlier rounds: w2-0002 (56 survived: registration constants and rule-20 branches), w2-0003 (14 survived: the unit tests used the constants themselves; now pinned to literals).
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos, `cargo doc` with `-D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`: green. Gate: see the final message.
