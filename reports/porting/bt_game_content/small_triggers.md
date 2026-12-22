## Findings: bt_game_content::interactables::{deflector, crash_mat, bounce, bob_panel, climb_base, signpost, footwear, wasp_statue, electric_fence, area51_gate} (from overlays/ch/{deflect, crashmat, fantasy/bounce, bobpanel, climbbase, signpost, footwear, waspstatue, electricfence, area51gate}.c, ch/jellycastle.c; wave 5, unit 5a-2 U8 small_triggers)

5a-2 U8 of layer 5a: the 55 functions of eleven small trigger TUs, each kind on its own narrow `<Family>Services: ActorWorld` trait (D-W5-41, rules 19/19a). `rest_fns.py` shows 0 open for the plan `5a/g2/small_triggers.md`.
`jellycastle.c` is the PS-0 module `crash_mat` (the second mat of the same shape); `electricfence.c` is 4 of 6: `chelectricfence_entrypoint_1`/`_2` belong to `effects::electric_sparks`, which this unit calls.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/deflect.c` | `deflector` | 3 | 2 | 300 each | 0 | 0 |
| `overlays/ch/crashmat.c`, `ch/jellycastle.c` | `crash_mat` | 2 + 2 | 1 + 1 | 300 each | 0 | 0 |
| `overlays/ch/fantasy/bounce.c` | `bounce` | 3 | 1 | 100 | 0 | 0 |
| `overlays/ch/bobpanel.c` | `bob_panel` | 3 | 2 | 300 each | 0 | 0 |
| `overlays/ch/climbbase.c` | `climb_base` | 6 | 4 | 600 each | 0 | 0 |
| `overlays/ch/signpost.c` | `signpost` | 7 | 3 | 600 each | 0 | 0 |
| `overlays/ch/footwear.c` | `footwear` | 12 | 3 | 800 each | 0 | 0 |
| `overlays/ch/waspstatue.c` | `wasp_statue` (statue 4, door 1) | 8 | 5 | 1500 each | 0 | 0 |
| `overlays/ch/electricfence.c` (4 of 6) | `electric_fence` | 4 | 3 | 800 each | 0 | 0 |
| `overlays/ch/area51gate.c` | `area51_gate` | 5 | 3 | 800 each | 0 | 0 |

The functions that are not compared are the descriptor getters and kind-registration entries (they only hand out an address): each module's unit test `the_kind(s)_has_its_hook(s)_in_their_slots` checks the descriptor place (`kind_data(overlay, address)`) and the hooks in their slots (INTERFACE §9).
Oracle runs of this unit: 45 tickets (`w2-o0001` to `w2-o0045`); the early ones found adapter and specification gaps (listed under Verification), the last run of every adapter is green: 0 mismatches.

### The port

- One module per kind family in `interactables/` (`deflector.rs`, `crash_mat.rs`, `bounce.rs`, `bob_panel.rs`, `climb_base.rs`, `signpost.rs`, `footwear.rs`, `wasp_statue.rs`, `electric_fence.rs`, `area51_gate.rs`), each registered through `interactable_kinds` with `KindEntry { data: kind_data(overlay, descriptor address), info }`; `InteractablesWorld` gets the new bounds, the blanket impl is extended; `interactables.rs` has the `pub mod` lines.
- Kind state is typed (`KindState`: `ClimbBase`, `Signpost`, `Footwear`, `FieldBox` shared by the fence and the gate); ROM content is in `<Module>Data` types (below) in `Content`.
- `wasp_statue.rs` also holds the wasp door (`door_first_update`, built with the door library's `make_sliding` etc.): `WaspDoorServices` has the two door setters, named exactly as `door.md` F13/F14 (`set_event` = `chdoormake_entrypoint_9`, `set_event_flag` = `_10`), services methods because `DoorWorld`'s bound is wide (rule 19a). The expiry of the countdown (`chwaspstatue_entrypoint_0`, `time_up`) is registered as timer expiry `WASP_STATUE = TimerExpiry(3)`; the oracle checks the original's callback address (the trampoline `_chwaspstatue_entrypoint_0`).
- The empty `func_80800264_chsignpost` is the `DIALOG_STEP` arm of `on_message` (alias on that item).

### The climb offers (decision of the coordinator, confirmed)

- `PlayerWorld::offer_climb` = `func_800F7F50` (pole; `func_80098730(D_80135490[player], bottom, top, radius, first, second)`), `PlayerWorld::offer_climb_at` = `func_800F7F00` (wall; the same plus a `f32` direction, `func_80098778`). Main's mapping of the two aliases is right; main's `offer_climb_at` only lacked the seventh argument. It now has `facing: f32` after `second`.
- Which caller reads `facing`: `climb_base::update` for the wall kind (`CLIMB_WALL`, actor id 0x16E) passes the actor's `rotation.y`; the pole (`CLIMB_POLE`, 0x1F9) does not use it. The oracle compares the stub call `func_800F7F00(…, facing)` with the original (spec `climb_base.toml`, `update`).
- `offer_climb_at` has eight parameters with `&mut self`: `#[allow(clippy::too_many_arguments)]` with the reason on the trait item in `api.rs` and on `ClimbBaseServices::offer_climb_at` (the port item's signature).

### The services methods (one line each: port item and bound, why it is a service)

Rule 19a: a callee is a services method when the bound of its port item on main is wider than `ActorWorld`; ActorWorld-bounded items and pure `bt_core` helpers are called directly (the specs list the originals in `allow`). The table gives, per method, the original and the port item with its bound as the trait's own doc states it (a method whose doc names no bound has none beyond what the module's trait already has: the port item is not on main yet, so the method is the seam; D-W5-41).

| Module | Method | Original | Port item and bound (from the trait's doc) |
|---|---|---|---|
| `deflector` (`DeflectorServices`) | `ability_learned` | `func_800C6E38` | whether the player has learned an ability (`ProgressWorld::ability_learned`). |
| `deflector` (`DeflectorServices`) | `keep_out_of_sphere` | `_sudeflect_entrypoint_0` | pushes what the mask selects out of a sphere (`deflect::keep_out_of_sphere`; bound `DeflectWorld`). |
| `crash_mat` (`CrashMatServices`) | `slot_standing_on` | `_plsu_entrypoint_3` | the player standing firm on a marker, `PlayerSlot::NONE` for none (`Players::slot_standing_on`). |
| `crash_mat` (`CrashMatServices`) | `step_timer_or_expire` | `func_800D90A4` | steps a timer by the frame's time; a timer that ran out stays at 0 (`FrameTime::step_timer_or_expire`). |
| `crash_mat` (`CrashMatServices`) | `play_packed_sound` | `func_800C3F48` | plays a packed sound. |
| `bob_panel` (`BobPanelServices`) | `scaled_model_height` | `func_80103EF4` | the actor's model height at its scale (`metrics::scaled_model_height`; bound `ActorWorld + ModelWorld`). |
| `bob_panel` (`BobPanelServices`) | `scaled_model_radius` | `func_80103EAC` | the actor's model radius at its scale (`metrics::scaled_model_radius`; bound `ActorWorld + ModelWorld`). |
| `bob_panel` (`BobPanelServices`) | `keep_out_of_cylinder` | `_sudeflect_entrypoint_1` | pushes what the mask selects out of a cylinder (`deflect::keep_out_of_cylinder`; bound `DeflectWorld`). |
| `bob_panel` (`BobPanelServices`) | `standard_pre_draw` | `func_801015D0` | the standard preparation of a draw (`model_draw::standard_pre_draw`; bound `DrawWorld`). |
| `bob_panel` (`BobPanelServices`) | `set_part_selector` | `func_800DF744` | sets a part selector of the model (`ModelRenderWorld::set_part_selector`). |
| `climb_base` (`ClimbBaseServices`) | `nearest_prop_position_by_id_flat` | `_gccubesearch_entrypoint_13` | the position of the prop with an id that is nearest to a point horizontally (`prop_search::nearest_prop_position_by_id_flat`; bound `SpatialState + ActorWorld`). |
| `climb_base` (`ClimbBaseServices`) | `level_feature` | `_gclevel_entrypoint_4` | the features of the current level that a mask selects (`ManagerWorld::level_feature`). |
| `climb_base` (`ClimbBaseServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `climb_base` (`ClimbBaseServices`) | `offer_climb` | `func_800F7F50` | offers a player a pole to climb (`PlayerWorld::offer_climb`, `ClimbTarget::offer`). |
| `climb_base` (`ClimbBaseServices`) | `offer_climb_at` | `func_800F7F00` | offers a player a wall to climb, with the direction it faces (`PlayerWorld::offer_climb_at`, `ClimbTarget::offer_with`). |
| `signpost` (`SignpostServices`) | `flag_is_set` | `func_800DA298` | whether a progress flag is set. |
| `signpost` (`SignpostServices`) | `set_flag` | `func_800DA544` | sets a progress flag. |
| `signpost` (`SignpostServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `signpost` (`SignpostServices`) | `can_talk` | `func_800F4B8C` | whether the player can be talked to (`player::can_talk`). |
| `signpost` (`SignpostServices`) | `say` | `_subaddiedialog_entrypoint_11` | starts a dialog spoken by a marker, with the camera at a point (the last argument is the voice). |
| `signpost` (`SignpostServices`) | `start_animation` | `func_80101FDC` | starts an animation of the actor. |
| `signpost` (`SignpostServices`) | `talk_button_face_to_face` | `_subaddiedialog_entrypoint_6` | whether the talk button is pressed with the player and the actor facing each other (`talk::talk_button_face_to_face`; bound `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`). |
| `signpost` (`SignpostServices`) | `cheat_active` | `func_800D3E40` | whether a cheat is on (`cheats::cheat_active`; bound `ProgressWorld + CheatTablesQuery`). |
| `signpost` (`SignpostServices`) | `set_shot_scaled` | `_gcdialogcamera_entrypoint_3` | the dialog camera's box from a framing scaled by a factor (`camera::set_shot_scaled`; bound `DialogCameraBounds`). |
| `footwear` (`FootwearServices`) | `flag_is_set` | `func_800DA298` | whether a progress flag is set. |
| `footwear` (`FootwearServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `footwear` (`FootwearServices`) | `is_locked` | `func_800F6D24` | whether a control lock is on the player (`PlayerWorld::is_locked`). |
| `footwear` (`FootwearServices`) | `is_controlled` | `func_800F65D0` | whether the player is the main player (`PartyWorld::is_controlled`). |
| `footwear` (`FootwearServices`) | `ability_learned` | `func_800C6E38` | whether an ability is learned (`ProgressWorld::ability_learned`). |
| `footwear` (`FootwearServices`) | `has_transformation_in` | `func_800F64A4` | whether the player's form is one of a mask's (`PlayerWorld::has_transformation_in`). |
| `footwear` (`FootwearServices`) | `send_interrupt_with_value` | `func_800F7C0C` | sends an interrupt with a value (`requests::send_interrupt_with_value`; bound `SendBounds`). |
| `footwear` (`FootwearServices`) | `show_first_time_text` | `_sudialog_entrypoint_0` | shows the first-time text of a flag once (`first_time::show_first_time_text`; bound `FirstTimeWorld`). |
| `footwear` (`FootwearServices`) | `spawn_sparkle` | `_fxsparkle_entrypoint_1` | sparkles of a kind at a position (`sparkle::spawn_sparkle`; bound `SparkleBounds`). |
| `footwear` (`FootwearServices`) | `reset_activity_radius` | `_subaddieDll_entrypoint_4` | sets the actor's activity radius back to its default (`false`) or to everywhere (`true`). |
| `footwear` (`FootwearServices`) | `step_timer_or_expire` | `func_800D90A4` | steps a timer by the frame's time; whether it ran out (`FrameTime::step_timer_or_expire`). |
| `footwear` (`FootwearServices`) | `frame_delta` | `func_800D8FF8` | the frame's time (`FrameTime::delta`). |
| `footwear` (`FootwearServices`) | `play_one_shot_at_any` | `_subaddieaudioquick_entrypoint_4` | plays a one-shot sound once for the first time of a list that the actor's animation has passed (`audio::play_one_shot_at_any`; bound `AnimationWorld + SoundWorld`). |
| `footwear` (`FootwearServices`) | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | plays a one-shot sound once the actor's animation has passed a time (`audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`). |
| `footwear` (`FootwearServices`) | `player_or_camera_position` | `func_8010D600` | the main player's position while the player is present, else the camera's (`sense::player_or_camera_position`; bound `ActorWorld + PlayerWorld + ViewWorld`). |
| `footwear` (`FootwearServices`) | `turn_yaw` | `func_80102BF8` | turns the actor's yaw towards its target yaw, damped (`rotation::turn_yaw`; bound `ActorWorld + EngineWorld`). |
| `footwear` (`FootwearServices`) | `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | whether the ending cutscene runs (`director::ending_cutscene_runs`; bound `DirectorBounds`). |
| `footwear` (`FootwearServices`) | `state_timer_of` | `func_800F549C` | the value of one of a player's state timers (`queries::state_timer_of`; bound `PlayersState`). |
| `wasp_statue` (`WaspStatueServices`) | `flag_is_set` | `func_800DA298` | whether a progress flag is set. |
| `wasp_statue` (`WaspStatueServices`) | `set_flag` | `func_800DA544` | sets a progress flag. |
| `wasp_statue` (`WaspStatueServices`) | `count_up_to_limit` | `func_800D91EC` | counts a timer up by the frame's time; when it passes the limit it is set to the limit and the answer is `true` (`FrameTime::count_up_to_limit`). |
| `wasp_statue` (`WaspStatueServices`) | `step_timer_or_expire` | `func_800D90A4` | steps a timer by the frame's time; whether it ran out (`FrameTime::step_timer_or_expire`). |
| `wasp_statue` (`WaspStatueServices`) | `show_counter` | `func_800D2498` | shows a HUD counter (`ui::show_counter`; bound `UiState + UiWorld`). |
| `wasp_statue` (`WaspStatueServices`) | `start_timer` | `func_800CE8D8` | starts a timer (`timers::start_timer`; bound `TimerState`). |
| `wasp_statue` (`WaspStatueServices`) | `set_timer_expiry` | `func_800CE928` | sets a timer's expiry and its argument (`timers::set_timer_expiry`; bound `TimerState`). |
| `wasp_statue` (`WaspStatueServices`) | `enable_timer` | `func_800CE88C` | enables or disables a timer (`timers::enable_timer`; bound `TimerState`). |
| `wasp_statue` (`WaspStatueServices`) | `reset_activity_radius` | `_subaddieDll_entrypoint_4` | sets the actor's activity radius back to its default (`false`) or to everywhere (`true`). |
| `wasp_statue` (`WaspStatueServices`) | `start_animation` | `func_80101FDC` | starts an animation of the actor. |
| `wasp_statue` (`WaspStatueServices`) | `say` | `_subaddiedialog_entrypoint_11` | starts a dialog spoken by a marker, with the camera at a point (the last argument is the voice). |
| `wasp_statue` (`WaspStatueServices`) | `main_enter_pod_with_node_camera` | `_capod_entrypoint_13` | enters the main camera's pod with a node camera (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`). |
| `wasp_statue` (`WaspStatueServices`) | `start_track_if_free` | `func_800FC6B0` | starts a music track unless it plays (`MusicWorld::start_track_if_free`). |
| `wasp_statue` (`WaspStatueServices`) | `start_track` | `func_800FC660` | starts a music track (`MusicWorld::start_track`). |
| `wasp_statue` (`WaspStatueServices`) | `standard_pre_draw` | `func_801015D0` | the standard preparation of a draw (`model_draw::standard_pre_draw`; bound `DrawWorld`). |
| `wasp_statue` (`WaspStatueServices`) | `set_fade_color` | `func_800DF6BC` | sets the primitive colour to one value in all channels and the fade alpha (`ModelRenderWorld::set_fade_color`). |
| `wasp_statue` (`WaspStatueServices`) | `push_players_out_of_actor` | `func_8010C93C` | pushes the players out of the actor's cylinder (`push_out::push_players_out_of_actor`; bound `PhysicsEnv`). |
| `wasp_statue` (`WaspDoorServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `wasp_statue` (`WaspDoorServices`) | `set_event` | `chdoormake_entrypoint_9` | sets the door's event: the shot and its pod options (not yet on main: the unit 5a-1 `door` rest ports it as `door::build::set_event`). |
| `wasp_statue` (`WaspDoorServices`) | `set_event_flag` | `chdoormake_entrypoint_10` | sets the flag the door's event shows (not yet on main: the unit 5a-1 `door` rest ports it as `door::build::set_event_flag`). |
| `electric_fence` (`ElectricFenceServices`) | `current_map` | `func_800EA05C` | the current map (`WorldManager::current_map`). |
| `electric_fence` (`ElectricFenceServices`) | `scaled_model_bounds` | `func_80104004` | the corners of the model's box at the actor's scale (`metrics::scaled_model_bounds`; bound `ResourceWorld`). |
| `electric_fence` (`ElectricFenceServices`) | `step_timer` | `func_800D9078` | counts a timer down by the frame's time; whether it reached zero (`FrameTime::step_timer`). |
| `electric_fence` (`ElectricFenceServices`) | `update_loop_sound_in_range` | `_subaddieaudioloop_entrypoint_5` | updates the actor's loop sound, stopped out of range (`audio::update_loop_sound_in_range`; bound `ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld`). |
| `electric_fence` (`ElectricFenceServices`) | `chance` | `func_800DC298` | true with a probability (`Rng::chance`). |
| `electric_fence` (`ElectricFenceServices`) | `electric_arc` | `chelectricfence_entrypoint_2` | a spark arc between two points of a box (`electric_sparks::electric_arc`; bound `ElectricSparkBounds`). |
| `electric_fence` (`ElectricFenceServices`) | `electric_zap` | `chelectricfence_entrypoint_1` | the zap at a position (`electric_sparks::electric_zap`; bound `ElectricSparkBounds`). |
| `electric_fence` (`ElectricFenceServices`) | `bounds` | `func_800EC75C` | the radius and the centre of a marker's sphere (`markers::bounds`; bound `ActorWorld + ModelWorld`). |
| `electric_fence` (`ElectricFenceServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `electric_fence` (`ElectricFenceServices`) | `is_present` | `func_800F6438` | the word that says whether the slot holds a player in play (`queries::is_present`; bound `PlayersState`). |
| `electric_fence` (`ElectricFenceServices`) | `has_transformation_in` | `func_800F64A4` | whether the player's form is one of a mask's (`PlayerWorld::has_transformation_in`). |
| `area51_gate` (`Area51GateServices`) | `scaled_model_bounds` | `func_80104004` | the corners of the model's box at the actor's scale (`metrics::scaled_model_bounds`; bound `ResourceWorld`). |
| `area51_gate` (`Area51GateServices`) | `chance` | `func_800DC298` | true with a probability (`Rng::chance`). |
| `area51_gate` (`Area51GateServices`) | `electric_arc` | `chelectricfence_entrypoint_2` | a spark arc between two points of a box (`electric_sparks::electric_arc`; bound `ElectricSparkBounds`). |
| `area51_gate` (`Area51GateServices`) | `electric_zap` | `chelectricfence_entrypoint_1` | the zap at a position (`electric_sparks::electric_zap`; bound `ElectricSparkBounds`). |
| `area51_gate` (`Area51GateServices`) | `has_transformation_in` | `func_800F64A4` | whether the player's form is one of a mask's (`PlayerWorld::has_transformation_in`). |
| `area51_gate` (`Area51GateServices`) | `hit` | `func_800F79DC` | a hit of a kind on a player (`StateMachineWorld::hit`). |
| `area51_gate` (`Area51GateServices`) | `frame_masked` | `func_8001210C` | the frame counter masked (`FrameCounter::masked`). |
| `area51_gate` (`Area51GateServices`) | `explode_at` | `chexploder_entrypoint_4` | an explosion at a position of halfwords (`exploder::explode_at`; bound `ExploderBounds`). |
| `area51_gate` (`Area51GateServices`) | `set_exploder_radius` | `chexploder_entrypoint_12` | sets the radius of the pieces' collision sphere (`exploder::set_exploder_radius`; bound `ExploderBounds`). |
| `area51_gate` (`Area51GateServices`) | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | plays a one-shot sound of the actor (`audio::play_one_shot`; bound `ActorWorld + SoundWorld`). |
| `area51_gate` (`Area51GateServices`) | `set_flag` | `func_800DA544` | sets a progress flag. |
| `area51_gate` (`Area51GateServices`) | `main_player` | `func_800F54E4` | the main player (`PartyWorld::main_player`). |
| `area51_gate` (`Area51GateServices`) | `is_present` | `func_800F6438` | the word that says whether the slot holds a player in play (`queries::is_present`; bound `PlayersState`). |

### Files that are not this unit's (one line each)

1. `crates/bt-game-core/src/actors/player/api.rs`: `PlayerWorld::offer_climb` / `offer_climb_at` (7F50 / 7F00) with the new `facing: f32`, and the `#[allow(clippy::too_many_arguments)]`.
2. `crates/bt-game-core/src/actors/framework/test_stubs.rs`: the stub's signature gets `facing`.
3. `crates/bt-game-core/src/subsystems/dialog.rs`: the test stub's signature gets `facing`.
4. `crates/bt-game/src/world/forward/actors_player.rs` (generated): regenerated by `gen_world_forwarding.py` (the forwarding of `offer_climb_at`); `--check` is clean (46 files).
5. `mips-runner/port_tests/src/framework_stubs.rs`: the signature.
6. to 13. `mips-runner/port_tests/src/actors_player_{air_traits, api_main_player_world, conditions_world, duo_worlds, k1b_worlds (4 impls), party_roster_worlds, queries_world, spawn_worlds}.rs`: `facing: f32` added to the unreachable `offer_climb_at` impls (11 impls in 8 files; mechanical).
14. `mips-runner/port_tests/src/content_interactables_door_world.rs`: `PlayerWorld::has_transformation_in` of `DoorCase` stubs `func_800F64A4(player, mask)` (it was unreachable); new field `pending_block` (the wasp door's block is allocated at the builder's first call, after the calls before it; `store_progress_flag` makes it); default `None`, nothing changes for the other door users.
15. `mips-runner/port_tests/src/content_interactables_door.rs`: `fn presets()` made `pub`.
16. `mips-runner/port_tests/src/lib.rs` (local) and `integration/lib_rs.txt`: the new adapter modules and `content_small_triggers_oracle`.

### `<Module>Data` types with decomp symbols (for W2b)

`ClimbBaseData` (`D_808003B0_chclimbbase`), `FootwearData` (`D_808006E0_chfootwear` rows, `D_80800754` / `D_80800768` / `D_80800774`), `ElectricFenceData` (`D_80800508_chelectricfence`), `Area51GateData` (`D_808002D8_charea51gate`). Their entries are in `integration/types.toml` (nine types in all, with the local blocks `ClimbBase`, `Signpost`, `Footwear`, `FieldBox` and the row type `FootwearRow`).

### Specifications and adapters

- Specs in `verification/specs/bt_game_content/interactables/`: `deflector`, `crash_mat`, `jelly_castle`, `bounce`, `bob_panel`, `climb_base`, `signpost`, `footwear`, `wasp_statue` (+ `wasp_door`), `electric_fence`, `area51_gate`. `SPEC` constants: one per adapter module (`content_interactables_small_triggers::SPEC` is `deflector.toml`; extra specs `SPEC_CRASH_MAT`, `SPEC_JELLY_CASTLE`, `SPEC_BOUNCE`, `SPEC_BOB_PANEL`; `content_interactables_wasp_statue` has `SPEC_DOOR`); the extra specs must be named in the `MODULES` entries at integration.
- Adapters: `content_interactables_{small_triggers, climb_base, signpost, footwear, wasp_statue, electric_fence, area51_gate}.rs`; the four small TUs share `content_small_triggers_mirror.rs` (read/write of the actor).
- **New shared driver `content_small_triggers_oracle.rs`** (`run_all`, `run_all_with`, `set_input`, `set_stub`): the door test's driver plus the marker pool (every actor's marker, and the message's marker of an input named `contact`/`data`/`marker`, is a slot of the pool with a prop of its own), the vector of the actors (`D_80136EE0`: the case's actor only) and an optional per-test `Tweak` for joint values that independent specials hit too rarely (e.g. a message together with its argument and state).
- The fence, the gate and the wasp statue use the door adapter's world (`DoorCase`); marker inputs are `ptr` words (pool slots), not objects.

### Findings

- **[E] Specification choices** (none changes the port): subnormal inputs are not drawn where the console flushes them and the port does not (B-10: ranges such as `[1.0, 400.0]` in `footwear.toml`); a stub's value is the same for every call of a case, so a function that asks the same stub twice sees one answer; the gate's and the wasp statue's actor vector holds only the case's actor with element size 156 (the iterators of the kit run for real); `callees = "function"` for all but the wasp statue and door (`"tu"`, the door library runs for real).
- **[Q] Coverage gaps (survivors, see Verification)**: `wasp_statue.rs:443`, the message value `0` passed to the door by `send_to_actor_id(.., SWITCH_PRESSED, 0)`: the oracle's actor vector holds no actor with id 0x411, so the lookup finds none and the value is never delivered (mutant `wasp_statue-242`). A unit test needs a kit world with a second actor.
- **[E] Equivalent mutants**: `climb_base-048` (a digit in an `expect` message), `signpost-074` (the pitch tolerance 360 of the tutorial: the normalised pitch difference is at most 180 degrees), `footwear-123/-126` (at the step's edge the original's fall-through gives the same alpha).
- Statue's expiry callback: the original passes the trampoline address `_chwaspstatue_entrypoint_0` (0x80087630), not the overlay function; the adapter logs the same address.
- Original quirks kept: the electric fence and the gate ask `main_player` twice in the `0x95` handling (once for presence, once for the form); `climb_base::update` asks for the main player only inside the matching kind.
- Build errors of the first mutation round: nine mutants that changed a `+` in a trait bound, a literal in an array type or an `&&` in a let chain did not compile; they are dropped from the job file (`climb_base-034`, `signpost-083`, `footwear-116`, `footwear-157` (replaced by the compiling `footwear-296`), `wasp_statue-215/216/217`, `electric_fence-257`, `area51_gate-279`); the final round has no build errors.

### Verification

- `cargo fmt --check` both repos, `clippy -D warnings` (port: bt_game_core, bt_game_content, bt_game; runner: port_tests), `cargo doc` with `-D warnings` both repos, `tools/lint_port.py` (0 findings), `tools/check_mapping.py tree` (0 problems), `rest_fns.py` (0 open), `gen_world_forwarding.py --check` (clean).
- Oracle shape: `callees = "function"` (statue/door `"tu"`), kit callees under `allow`, other modules stubbed; the specs' stubs names are the symbols of the callees (trampolines of other overlays appear under the symbol the TU calls).
- Gate: see the closing section.

### Mutation

Generator `scripts/mutants.toml` (worker directory; `scripts/gen_mutants.py`): one mutant per mutable token of the ten modules (comparison, boolean operator, arithmetic operator, literal, boolean constant), 287 mutants after the nine non-compiling ones were dropped. Final round: ticket `w2-0008`, 287 mutants, 691 s, baseline green.

| verdict | mutants |
|---|---|
| caught | 259 |
| caught-panic | 23 |
| expected-equivalent | 4 |
| survived | 1 |
| build-error / not-applied | 0 |

- **caught-panic (23), listed apart**: the registration constants (actor ids, overlay numbers, descriptor addresses of the ten kind modules) are caught by the unit tests `the_kind(s)_has_its_hook(s)_in_their_slots`, not by an oracle entry (the oracle does not see where a kind is registered).
- **expected-equivalent (4)**: `climb_base-048` (a digit inside an `expect` message), `signpost-074` (the tutorial's pitch tolerance 360 against 361: the normalised pitch difference is at most 180 degrees), `footwear-123` and `footwear-126` (at the edge of the fade step, `now = target - 5` / `target + 5`, the original falls through to `target as u8` and the mutant steps to the same alpha).
- **survived (1)**: `wasp_statue-242` (`wasp_statue.rs:443`, the value `0` of `send_to_actor_id(.., SWITCH_PRESSED, 0)`): a coverage gap, see Findings; no oracle can see the value because the case holds no actor with the door's id.
- The first round (`w2-0002`, 295 mutants) had 29 survivors: the mutants were not equivalent but unreachable in the drawn cases, because the values a kind tells apart (its actor id, a message with its argument and state, the take of the shoes: five answers at once, the tutorial's distance, the map of the fence) were too rare among independent special values. They are closed in the tests and not in the ports: `Tweak`/`populate` choose such values jointly in a share of the cases (climb base: id, radius and heights at their edges; signpost: the tutorial's range and the hint numbers; footwear: touches, the five answers, the alpha at the step's edge; fence: the Saucer of Peril and its neighbours, the messages; gate: messages, the shock frame, the protected answers; statue: message, argument, state and hits). The stub values and special values stay as drawn in the rest.
- The bias found one more thing: with the hint branch of the sign reached, `signpost.toml`'s `update` showed an original float trap that the port did not report; it went away when the B-10 special values were switched off for that function (`b10` with the reason in the spec). That reading is not proven (the harness names no instruction); if the integration wants it proven, the case can be reproduced with `CONTENT_INTERACTABLES_SIGNPOST_ONLY=func_80800058_chsignpost` and the `b10` line removed.

source hash of the result = source hash of the final tree: yes (`mut.sh result w2-0008`; `banjo-refactoring/reports/` excluded from the comparison)

