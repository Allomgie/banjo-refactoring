## Findings: bt_game_content::interactables::{warp_pad, warp_silo} (wave 5, unit 5a-2 U7)

The warp pads (Banjo-Tooie's pad network) and Jamjars's warp silos of the Isle o' Hags: 39 original functions in two TUs (21 + 18), with one shared module for what both kinds ask of the world.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/warppad.c` | `interactables::warp_pad` | 21 (19 compared as 26 entry lines incl. the near, edge and last-world variants and a menu-event entry; the map decoder `func_80800E10_chwarppad` as `world::transit::hidden_map`; the descriptor getter by unit test) | 26 entry lines | 20800 | 0 | 0 |
| `overlays/ch/silo.c` | `interactables::warp_silo` | 18 (30 entry lines incl. the near, edge, pinned-edge and menu-event variants; the decoder `func_80800000_chsilo` as `hidden_map`; the descriptor getter by unit test) | 30 entry lines | 24000 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/warp_pad.rs`, `warp_pad/shared.rs`, `warp_silo.rs`; `interactables.rs` got the `pub mod` lines, the two `*Bounds` in the union lists and the `*_kinds()` in `interactable_kinds`; `state.rs` got the two data fields `warp_pad: WarpPadData` and `warp_silo: WarpSiloData` on `Interactables` (a hunk outside the modules).
- The plan's `interactables/warps.rs` for the shared code does not exist: `check_mapping.py tree` requires shared code below a mapped kind, so the shared module is `warp_pad/shared.rs` (consts, `OptionCall`, the trait `WarpsServices`).
- Kind pattern: `ActorInfo` hooks with `..ActorInfo::default()`, typed local state by `local`/`local_mut` (`WarpPad`, `WarpSilo`); every `KindEntry` has a real `KindDataRef`: pad 0x1E5 overlay 199 @0x12FC, silo 0x19D overlay 462 @0x1384. Each module has a unit test `the_kind_has_its_hooks_in_their_slots`.
- Services (rule 19, erratum of the plan: one narrow trait per kind instead of the bundles): `WarpsServices: RomWords` (shared), `WarpPadServices`, `WarpSiloServices`; `*Bounds` bundles with blanket impls. Methods listed below with their bound (19a).
- ROM data as typed data on the content state (default/unloaded; the adapters fill it from the specs' `[[rom]]` words): `WarpPadData` and `WarpSiloData`.
- **W-14: the map decoder is shared.** `func_80800E10_chwarppad`, `func_80800000_chsilo` and Chuffy's `func_8080000C_chchuffy` are one function. It now lives in `bt_game_core::world::transit` as `hidden_map<W: RomWords>(world, code) -> i32` (aliases for the pad and the silo; the Chuffy alias moved with it), with the new narrow trait `RomWords` (`rom_word`) split out of `StationServices`. Hunks outside the unit: `world/transit.rs`, `world/transit/chuffy.rs` (`StationServices: TransitState + RomWords`, `station_map` calls `hidden_map`), `world/transit/chuffy/probe.rs` (the `Probe`'s impl split out) and the Chuffy adapter `port_tests/src/world_transit_chuffy.rs` (`impl RomWords for ChWorld` split out). `hidden_map` returns `i32` (the plan said `MapId`) so that Chuffy's station map keeps its exact sum; the warps narrow with `MapId(sum as u16)`.
- Plan corrections: the pad's flag is `0x379 + 5*world + variant` (the plan's `variant - 0x32` is wrong, the C is followed); the pad's menu reads rows `first_row + pad` of the table.


#### `WarpsServices`

- `flag_is_set`: `func_800DA298`: whether a game flag is set (`Progress::get`; state of the session, not the actors').
- `set_flag`: `func_800DA544`: sets a game flag (`Progress::set`; state of the session).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `set_main_player_control_lock`: `func_80090708`: locks the main player's control (`set_main_player_control_lock`; bound `PartyWorld + PlayerWorld`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera looking at a point (none: no target); the last argument is the voice; whether it started (`kit::talk::start_dialog`; bound `TalkWorld`).
- `create_option_menu`: `_gcnewoption_entrypoint_4`: makes the option menu in a block of an actor (`option_menu::create_option_menu`; bound `OptionMenuBounds`).
- `destroy_option_menu`: `_gcnewoption_entrypoint_6`: destroys the menu in a block of an actor (`option_menu::destroy_option_menu`; bound `OptionMenuBounds`).
- `option_menu_at`: `func_80100094`: the place of the menu in a block of an actor, `None` for no block (`OptionMenuServices::locate_option_menu`; bound `OptionMenuBounds`).
- `reply_menu`: `func_80101080`: the menu the message 0x20 replies with (`MessageReplies::pointer`; the reply register holds a marker or a table, never a menu: the place comes from the menu's own record).
- `update_option_menu`: `_gcnewoption_entrypoint_0`: a frame of an option menu (`option_menu::update_option_menu`; bound `OptionMenuBounds`).
- `draw_option_menu`: `_gcnewoption_entrypoint_1`: draws an option menu (`option_menu::draw_option_menu`; bound `OptionMenuBounds + ZoomboxDrawWorld`).
- `set_menu_visible_count`: `_gcnewoption_entrypoint_8`: the number of boxes the menu shows (`OptionMenu::set_visible_count`; a method of the menu's record, reached through the world's menus).
- `set_menu_option_count`: `_gcnewoption_entrypoint_9`: the number of options (`OptionMenu::set_option_count`).
- `set_menu_mode`: `_gcnewoption_entrypoint_10`: the menu's mode (`OptionMenu::set_mode`).
- `set_menu_title_portrait`: `_gcnewoption_entrypoint_32`: the title's portrait (`option_menu::set_title_portrait`; bound `OptionMenuBounds`).
- `set_menu_title_cycle`: `_gcnewoption_entrypoint_14`: the title's text cycle: the text, the first and last of the cycle and the seconds each stays (`OptionMenu::set_title_cycle`).
- `set_menu_box_layout`: `_gcnewoption_entrypoint_40`: the boxes' place, spacing, scale and open extent (`OptionMenu::set_box_layout`).
- `set_menu_open_delay`: `_gcnewoption_entrypoint_42`: the delay before the menu opens (`OptionMenu::set_open_delay`).
- `start_menu`: `_gcnewoption_entrypoint_11`: starts the menu (`OptionMenu::start`).
- `set_menu_option_text`: `_gcnewoption_entrypoint_12`: an option's text (`OptionMenu::set_option_text`).
- `set_menu_option_portrait`: `_gcnewoption_entrypoint_31`: an option's portrait (`OptionMenu::set_option_portrait`).
- `current_draw_layer`: `func_800EB854`: the draw layer being drawn (`DrawLists::current_draw_layer`; bound `SceneWorld`).
- `reset_activity_radius`: `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or to everywhere (`true`) (`kit::activity::reset_activity_radius`; a service by the plan's rule 19a).
- `warp_to`: `_gcgoto_entrypoint_1`: warps to a map through an entrance (`goto::warp_to`; bound `GotoServices`).

#### `WarpPadServices`

- `standard_draw`: `func_80101870`: the standard draw of an actor (`set_standard_draw`; bound `DrawWorld`).
- `clear_flag`: `func_800DA524`: clears a game flag (`Progress::clear`; state of the session).
- `main_transformation`: `func_8008FD48`: the main player's form (`main_player_transformation`; bound `PlayersState`).
- `main_has_transformation_in`: `func_80090178`: whether the main player's form is in a mask (`main_player_has_transformation_in`; bound `PlayersState`).
- `has_transformation_in`: `func_800F64A4`: whether the player's form is in a mask (`has_transformation_in`; bound `PlayersState`).
- `talk_button`: `_subaddiedialog_entrypoint_4`: the talk button's word when the player is in range of the point (`kit::talk::talk_button`; bound `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`).
- `hold_frames`: `func_80016B30`: the frames a button of a pad has been held (`Controller::hold_frames`; the controller is the host's).
- `input_frozen`: `func_800F8004`: whether the player's input is frozen (`input_frozen`; bound `PlayersState`).
- `can_talk_on_button`: `func_800F4BB8`: whether the player can talk now, for a talk with the button (`can_talk_on_button`; bound `PlayersState + PlayerWorld + PlayerStatesWorld + SessionWorld`).
- `appear_effect`: `_chappearfx_entrypoint_1`: starts an appear effect at a target (`appear_fx::appear_effect`; bound `AppearBounds`).
- `suspend_or_resume_zone_music`: `func_800C78CC`: suspends (a number that is not 0) or resumes the zone's music (`ZoneMusic::suspend_or_resume_zone_music`; the music's environment is the host's).
- `section_of`: `_subaddiesect_entrypoint_1`: the map section that holds the actor (`kit::section::section_of`; bound `ActorWorld + SpatialWorld`).
- `probe_section_floor`: `_subaddiesect_entrypoint_2`: casts to the floor of a section (`kit::section::probe_section_floor`; bound `ActorWorld + SpatialWorld`).
- `map_entrance`: `func_800EA090`: the entrance the world was entered by (`GameCore::map_entrance`; bound `ManagerWorld`).
- `current_level`: `D_8012762C`: the level the world is in (state of the world manager).
- `force_state`: `func_800F608C`: forces a player's state (`force_state`; bound `SendBounds`).
- `place_player`: `func_800F8294`: places a player at a point (`PlayerWorld::place`; bound `PlayerWorld`).
- `reset_drone_walk`: `func_800F497C`: lets the player's drone walk start again (`Drone::reset_walk`; bound `PartyWorld`).
- `enter_pod`: `_capod_entrypoint_2`: the pod takes the camera for a marker (`pod::main_enter_pod`; bound `PodWorld`).
- `set_pod_camera_kind`: `_capod_entrypoint_8`: sets the pod's camera kind (`pod::main_set_pod_camera_kind`; bound `PodWorld`).
- `set_dialog_participant_box`: `_capod_entrypoint_9`: a participant's screen box (`pod::main_set_dialog_participant_box`; bound `PodWorld`). The port item takes four floats where the original passes the three of its table.
- `set_dialog_participant_position`: `_capod_entrypoint_10`: a participant's position (`pod::main_set_dialog_participant_position`; bound `PodWorld`).
- `set_dialog_participant_rotation`: `_capod_entrypoint_11`: a participant's rotation (`pod::main_set_dialog_participant_rotation`; bound `PodWorld`).
- `place_dialog_camera_at_player`: `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
- `set_dialog_shot`: `_capod_entrypoint_7`: a new shot of the dialog camera (`pod::main_set_dialog_shot`; bound `PodWorld`).
- `leave_pod`: `_capod_entrypoint_3`: lets the pod go (`pod::main_leave_pod`; bound `PodWorld`).
- `set_menu_title`: `_gcnewoption_entrypoint_34`: replaces the title's text (`option_menu::set_title`; bound `OptionMenuBounds`).
- `set_menu_option_unselectable`: `_gcnewoption_entrypoint_23`: closes an option (`OptionMenu::set_unselectable`).
- `set_menu_option_colour`: `_gcnewoption_entrypoint_13`: an option's colour (`OptionMenu::set_option_colour`).
- `is_menu_option_unselectable`: `_gcnewoption_entrypoint_19`: whether an option is closed (`OptionMenu::is_unselectable`).

#### `WarpSiloServices`

- `replace_flag`: `func_800DA9E4`: stores a value into a game flag; whether it was set (`Progress::replace`; state of the session).
- `main_has_transformation_in`: `func_80090178`: whether the main player's form is in a mask (`main_player_has_transformation_in`; bound `PlayersState`).
- `main_player_can_talk`: `func_8008FA2C`: whether the main player may talk (`main_player_can_talk`; bound `PartyWorld + PlayerWorld`).
- `push_main_player_out_of_sphere`: `func_8008FB58`: pushes the main player out of a sphere (`push_main_player_out_of_sphere`; bound `PartyWorld + PlayerWorld`).
- `main_player_throw_default`: `func_800903D0`: throws the main player away from a point (`main_player_throw_default`; bound `PartyWorld + StateMachineWorld`).
- `main_player_move_to`: `func_800907C0`: moves the main player to a point (`main_player_move_to`; bound `PartyWorld + PlayerWorld`).
- `main_player_position`: `func_8008FE68`: where the main player is (`player_position`; bound `PlayersState`).
- `main_player_send_interrupt`: `func_800904C8`: sends the main player an interrupt (`main_player_send_interrupt`; bound `PartyWorld + StateMachineWorld`).
- `send_interrupt`: `func_800F7B9C`: sends a player an interrupt (`send_interrupt`; bound `PlayersState + StateTableWorld`).
- `push_control_mask`: `func_800F4CEC`: pushes a control mask of a player (`ControlMaskStack::push`; a method of the player's block, reached through the players).
- `pop_control_mask`: `func_800F4CC0`: pops a player's control mask (`ControlMaskStack::pop`).
- `set_control_lock`: `func_800F82D4`: locks a player's control (`Lifecycle::set_control_lock`; bound `PlayerWorld`).
- `set_player_dynamic_active`: `_plcamera_entrypoint_3`: lets the player's dynamic camera work (1) or not (0) (`player_camera::set_player_dynamic_active`; bound `PlayerCameraServices`).
- `frame_time`: `func_800D8FF8`: the frame's time (`FrameTime::delta`; state of the frame).
- `first_prop_with_id_near`: `_gccubesearch_entrypoint_1`: the first prop with an id near a point (`prop_search::first_prop_with_id_near`; bound `SpatialState + ActorWorld`).
- `prop_position`: `_gspropctrl_entrypoint_11`: a node prop's position (`NodeProps::position`; bound `SpatialState`).
- `play_animation`: `func_80102424`: plays an entry of the actor's animations and sets the actor's state to its number (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
- `animation_is_stopped`: `func_80101DDC`: whether the actor's animation has stopped (`animation::playback::is_stopped`; bound `AnimationWorld`).
- `has_passed`: `func_80101E14`: whether the actor's animation has passed a time (`animation::playback::has_passed`; bound `AnimationWorld`).
- `standard_pre_draw`: `func_801015D0`: the pre-draw of the actor's model (`standard_pre_draw`; bound `DrawWorld`).
- `set_part_selector`: `func_800DF744`: sets the shown state of a part of the model (`set_part_selector`; bound `ModelRenderWorld`).
- `draw_with_list`: `func_801018A4`: draws the actor's model with a list (no port item on main yet: `core2/1EDAEA0.c`; the exploder's `draw_with_message_list` is the same function).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2` with the silo's sound (ROM content): plays it at a position (`play_one_shot`; bound `SoundWorld`).
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4` with the silo's sound (ROM content): keeps the actor's loop sound going at a position; whether the actor has a sound afterwards (`update_loop_sound`; bound `SoundWorld`).
- `start_listed_transition`: `func_800C964C`: starts the main transition of the screen with a listed effect (`TransitionObjects::start_main_listed`; the transitions are the host's).
- `set_listed_warp_transition`: `func_800A7AD4`: sets the transition and the entry of the next warp (`warp_request::set_listed_warp_transition`; bound `WarpWorld`).


### Rule 18: world forwarding

`python3 tools/gen_world_forwarding.py` was run after the last body edit (`--check` is clean, 0 changed). No override rows, no forward config edit, no load row. Changed by regeneration: the stand-ins of `RomWords` (in `world.rs` and `world_transit.rs`: the `StationServices` stand-in lost `rom_word`), of `WarpsServices`, `WarpPadServices` and `WarpSiloServices` (`content_interactables.rs`) and the bounds lists.

For W2b (`<Module>Data` types with decomp symbols):
- `WarpPadData`: `D_808010B0_chwarppad` (49 rows of 3 words: code, the entrance/portrait bytes, the mask; header rows hold -1 and the level, the last row -2), `D_808010A0_chwarppad` (4 rows of `{u16 text, u8 level, u8 form}`), `D_80801080_chwarppad` (the pairs of a form and a text, 32 bytes, up to the pair that starts with 0), `D_8080134C_chwarppad` (the participant's box, 3 floats), `D_80801344_chwarppad` (the colour of a closed option, 2 words [255, 255, 0]); descriptor `D_808012FC_chwarppad` (overlay 199 @0x12FC); sounds none.
- `WarpSiloData`: `D_808012E8_chsilo` (rows of `{s16 exit, s16 portrait, u32 code}`; the destination of silo s is exit and portrait of row s and the code of row s-1; row 7 has only its first word 0x40022 at +56), the sounds `D_808012C0_chsilo` (open), `D_808012D0_chsilo` (way), `D_808012E0_chsilo` (landing; passed by symbol, `SiloSound`), descriptor `D_80801384_chsilo` (overlay 462 @0x1384).

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_interactables_warp_pad;`, `..._warp_silo;`, `..._warps_common;` (a plain `pub mod`: the macro `impl_warps_services!` and `RomReader` shared by both adapters). The two `Module` rows (`content_interactables_warp_pad`, `content_interactables_warp_silo`) are in `port_tests/src/lib.rs`.
- `integration/mapping.toml` has the two `[[tu]]` blocks, both `ported` (21 of 21 and 18 of 18 aliased; `rest_fns.py` shows 0 open); `integration/types.toml` has `WarpPadRow`, `NoPadText`, `WarpPadData`, `WarpPad`, `SiloDestination`, `WarpSiloData` and `WarpSilo`. No mapping status was changed in the repository.
- Standard-slots note: both kinds use the standard hook slots only (update, draw, on_remove, on_message; the pad also first_update); the descriptors' other slots hold the framework's functions.
- Test code: `port_tests/src/content_interactables_warp_{pad,silo,warps_common}.rs`, tests `port_tests/tests/content_interactables_warp_{pad,silo}.rs`, specs `verification/specs/bt_game_content/interactables/warp_{pad,silo}.toml` (generated by `scratch/gen_warp_{pad,silo}_spec.py`).

### Deviations and equivalence decisions

- **\[D\] The silo's destinations as rows** (`SiloDestination` per silo number instead of one table read through two views); the pad's table as `WarpPadRow`s.
- **\[D\] The chosen silo stays in the timer**, truncated where the warp reads it; a timer that holds no silo (a choice that matched no option leaves it at 0) is a glitch candidate: the original reads the table before its first row, the port takes the unused row 0 and panics for a number past the table.
- **\[D\] The participant's box** is passed as the original's three floats; the port item takes four (the fourth is not read).
- **\[O9\]** The scaled extents of the silo's cylinders and spheres are truncated to whole numbers where the original passes the floats to integer parameters.
- **hidden_map narrows to `u16`** where the warps hand the sum to `MapId`: the original passes the 32-bit sum to `_gcgoto_entrypoint_1`. Real map codes sum to far below 0x10000 (both halfwords are map numbers); the oracle's `rom_read_word` stub is limited to [0, 0x3FFF] (plus special words) for the warp entries; the decoder's own entry takes any word and compares the `i32` sum.
- **The pad's first update with a level that has no header row** reads past the table in the original (undefined) and panics in the port; the oracle draws the level from the table's headers (level 25, the last header, in its own entry whose variants stay inside the table).
- The menu calls panic (`expect "no menu in block 0"`) where the original passes a null menu to a stub; the populate of the tests hands out a menu except for the draw and the removal, which test for none.

### Verification

- Oracle: 7 runs (w4-o0001 to w4-o0007). o0001/o0002: build errors (stale world forwarding after the `RomWords` split: regenerated; a `u32` where `Rng::below` takes `u64`); o0003/o0004: mismatches that were adapter or spec slips (the draw list word is the harness' stack token when it lies in the stack range; `rom_read_word` stub missing in the functions that reach the decoder; the null camera target of a dialog is `StubArg::null()`; the sum above 0xFFFF; subnormal yaw differences: `b10` on the pad functions that read the yaw or the sense; the pad's level without a header row; a null menu in the silo); o0005: first PASSED on both; o0006 (pad and silo with the edge, last-world and menu-event entries) and o0007 (the silo's pinned-edge entries) PASSED, 0 mismatches, 0 traps. The last run of each module is PASSED. No rustc ICE.
- Mutation: 413 mutants (generated by `scratch/gen_mut.py`, frozen; every constant, comparison, sign, inverted test, dropped call and swapped argument of the three files). Tickets: w4-0001 (100: 89 caught, 4 caught-panic, 7 survived), w4-0002 (200: 183, 4, 13), w4-0003 (413: 392, 8, 13), and the **final round w4-0004 (413 mutants, 1111 s, source hash of the result = source hash of the final tree: yes)**: 396 caught, 8 caught-panic, 9 survived, 0 build-error, 0 not-applied. The spec changes between the rounds (edge entries: the silo and the pad placed half a unit across the edge of the cylinders and spheres they test, pinned per state for the silo's mouth heights and the leaving radius; menu-event entries; a last-world entry for the pad) closed silo-039 (`ALONE_TEXT`), silo-048 to 051 (mouth and leave ranges), silo-053 (`APPROACH_RADIUS`), silo-208/209 (the menu's opened and cancelled events), pad-228 (`END_ROW`), pad-236 to 238 (the standing cylinder) and pad-245 (`BLOCKED_TEXT`).
  - Survivors of the final round (all judged, none open):
    - silo-062 (`destination` takes the absolute value of the silo): equivalent, the chosen silo is always at least 1 in every reachable state (the timer is set by `choose` to 1 to 7).
    - silo-103 (`set_state` exit of the menu state without the idle classes): **coverage gap** (rule 20): the oracle's stub of `func_80102424` (`play_animation`) does not change the actor's state, so the entry of the new state is always the entry of the old one; for the menu state the entry (`open_menu`) sets the menu classes after the exit and hides the exit's classes. The kit function behind it has its own oracle.
    - silo-128, pad-230, pad-299, pad-300 (the menu's box count at its limit): equivalent. The silo's limit is `count > 5` vs `>= 5` (both 5); the pad has at most 5 pads per world, so the count of the others never reaches the branch at 5 (pad-230 changes the constant that only that branch uses, pad-300 the threshold 5 to 4 where the count 4 yields 4 either way).
    - pad-318 (`available_count == 0` as `<= 0`): equivalent, the count is never negative.
    - silo-171, silo-176 (`<` as `<=` in the lowering and rising boundaries): equivalent, equality of two floats that come from random draws (no draw makes the two heights equal).
- Coverage gaps (rule 20) beyond those: the direct kit calls (`player_sense` range tests, `yaw_to_player`, `set_target_classes`, the alpha accessors) run for real in both; their own oracles pin them. The pad's closed-choice colour reaches the stubs by its three halves. The glitch candidates (a timer that holds no silo, a level without a header row) are not compared.
- Process slips: one chained `clippy` ran `-p port_tests --lib --tests` (all tests, check mode only, 2026-12-21 00:2x); no git was used.
- Gate: see the coordinator's message (run after this report).
