## Findings: bt_game_content::interactables::dumbwaiter_lift (wave 5, unit 5a-4 U4, lift part)

The dumbwaiter lift of Grunty Industries: all 17 functions of `overlays/ch/dumbwaiterlift.c`. It is one kind (actor 0x3E0, overlay 306). The unit's plan (`docs/plans/5a/g4/cable_car.md`) also covers the cable car (`overlays/ch/cablecar.c`, 18 functions). By D-W5-54 those are **deferred** until after 5c-6's sub game, are not ported here, and stay open in `rest_fns.py`.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/dumbwaiterlift.c` | `interactables::dumbwaiter_lift` | 17 (the descriptor getter `chdumbwaiterlift_entrypoint_0` as `dumbwaiter_lift_info`, compared by its hooks) | 17 entry lines | 34000 | 0 | 0 |
| `overlays/ch/cablecar.c` | (none) | 0 of 18: deferred (D-W5-54) | none | | | |

### The port

- **Files.**
  - New: `crates/bt-game-content/src/interactables/dumbwaiter_lift.rs`.
  - Hunks outside the module:
    - `interactables.rs` got the `pub mod`, `DumbwaiterWorld` in the `InteractablesWorld` bounds and `dumbwaiter_lift_kinds()` in `interactable_kinds`.
    - `state.rs` got the field `dumbwaiter_lift: DumbwaiterData` on `Interactables`.
- **Kind pattern.**
  - `ActorInfo` hooks: first_update, update, on_remove, on_message, draw. The rest is `..ActorInfo::default()`.
  - Typed local state `DumbwaiterState` holds the ride's end (+0x18) and start (+0x28).
  - One `KindEntry` with the real `KindDataRef`, the pub const `DUMBWAITER_LIFT_DATA` (overlay 306, offset 0xBE8).
  - The states are `AnimationIndex` values 1 to 7. The destination is the kind value (ids bits 8–0; no floor is 0x1FF). The dialog camera's hold is the lifecycle's kind latch (bit 20).
- **Direct calls** (their bound is `ActorWorld` or less, or a decision says so):
  - `set_target_classes`, `lerp`, `remap_clamped`, and the id and lifecycle flag views.
  - `tannoy::announce`, by D-W5-54 and D-W5-20. The bundle therefore carries `TannoyWorld`.
- **Menu.** It uses the warp pads' `OptionCall` (`warp_pad::shared`), and the method names follow `WarpsServices`, with `OptionMenuAt`.
- **Services** (rule 19a): narrow trait `DumbwaiterServices`, and bundle `DumbwaiterWorld: ActorWorld + ContentWorld + TannoyWorld + DumbwaiterServices` with a blanket impl. Each callee is a service because its port item's bound lies outside `ActorWorld`; the bound is named on each line.
  - `reset_activity_radius` stays a service by D-W5-52: with `false`, the original reads the kind's descriptor.
  - My step-1 message had proposed a direct call there, and four sub-game stand-ins. Both are void: the stand-ins were for the cable car, which is deferred.
  - Each line below gives the original callee, then the port item and its bound:

- `step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it ran out (`FrameTime::step_timer`; state of the engine, `EngineWorld`).
- `progress_flag`: `func_800DA298`: whether a progress flag is set (`Progress::get`; `ProgressWorld`).
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`Progress::set`; `ProgressWorld`).
- `clear_progress_flag`: `func_800DA524`: clears a progress flag (`Progress::clear`; `ProgressWorld`).
- `current_map`: `func_800EA05C`: the current map (`WorldManager::current_map`; `ManagerWorld`).
- `map_entrance`: `func_800EA090`: the entrance the map was entered by (`WorldManager::map_entrance`; `ManagerWorld`).
- `start_animation`: `func_80101FDC`: starts an animation of the actor, which is its state (`animation::playback::start_animation`; `AnimationWorld + EngineWorld`).
- `reset_activity_radius`: `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or to everywhere (`true`) (`kit::util::reset_activity_radius`; `ActorWorld`, a service by D-W5-52: with `false` it reads the kind's descriptor).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor (`kit::audio::play_one_shot`; `ActorWorld + SoundWorld`).
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound (`kit::audio::update_loop_sound`; `ActorWorld + SoundWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; `PartyWorld`).
- `force_state`: `func_800F608C`: forces a player's state (`state_machine::requests::force_state`; `SendBounds`).
- `place_player`: `func_800F8294`: places a player at a point (`lifecycle::place`; `PlayersState + LifecycleWorld + CameraWorld`).
- `set_player_rotation`: `func_800F832C`: sets a player's rotation (`PlayerLifecycle::set_rotation`; `PlayersState`).
- `move_player_to`: `func_800F8418`: makes a player's next move lead to a point (`PlayerLifecycle::move_to`; `PlayersState`).
- `set_ideal_rotation`: `func_800F8444`: sets the rotation a player turns to (`api::actions::set_ideal_rotation`; `PlayersState`).
- `main_player_has_transformation_in`: `func_80090178`: whether the main player is one of the forms of a mask (`main_player_has_transformation_in`; `PlayersState`).
- `talk_button`: `_subaddiedialog_entrypoint_4`: the talk button's word when the player may talk at a point (`kit::talk::talk_button`; `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera looking at a point (none: no target); the last argument is the voice; the dialog system's answer (`kit::talk::start_dialog`; `DialogWorld`).
- `main_enter_pod`: `_capod_entrypoint_2`: puts the main camera into a pod (`pod::main_enter_pod`; `PodWorld`).
- `main_leave_pod`: `_capod_entrypoint_3`: takes the main camera out of its pod (`pod::main_leave_pod`; `PodWorld`).
- `main_set_dialog_shot`: `_capod_entrypoint_7`: the pod's dialog shot (`pod::main_set_dialog_shot`; `PodWorld`).
- `main_set_pod_camera_kind`: `_capod_entrypoint_8`: the pod's camera kind (`pod::main_set_pod_camera_kind`; `PodWorld`).
- `main_set_dialog_participant_rotation`: `_capod_entrypoint_11`: the rotation of a dialog's participant (`pod::main_set_dialog_participant_rotation`; `PodWorld`).
- `main_enter_pod_with_fixed_camera`: `_capod_entrypoint_21`: the main camera's pod with a fixed camera at a node (`pod::main_enter_pod_with_fixed_camera`; `PodWorld`).
- `main_release_pod`: `_capod_entrypoint_22`: releases the main camera's pod (`pod::main_release_pod`; `PodWorld`; the original passes no argument, read as `false`).
- `place_at_player`: `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player (`dialog::camera::place_at_player`; `DialogCameraBounds`).
- `start_letterbox_closing`: `func_800C53EC`: starts the letterbox closing (`PodServices::start_letterbox_closing`; `PodWorld`).
- `warp_to`: `_gcgoto_entrypoint_1`: warps to a map through an entrance (`goto::warp_to`; `GotoServices`).
- `current_draw_layer`: `func_800EB854`: the draw layer being drawn (`DrawLists::current_draw_layer`; `SceneWorld`).
- `standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; `DrawWorld + ManagerWorld`).
- `create_option_menu`: `_gcnewoption_entrypoint_4`: makes the option menu in a block of an actor (`option_menu::create_option_menu`; `OptionMenuBounds`).
- `destroy_option_menu`: `_gcnewoption_entrypoint_6`: destroys the menu in a block of an actor (`option_menu::destroy_option_menu`; `OptionMenuBounds`).
- `option_menu_at`: `func_80100094`: the place of the menu in a block of an actor, `None` for no block (`OptionMenuServices::locate_option_menu`; `OptionMenuBounds`).
- `reply_menu`: `func_80101080`: the menu the message 0x20 replies with (`MessageReplies::pointer`; the reply register holds a marker or a table, never a menu: the place comes from the menu's own record).
- `update_option_menu`: `_gcnewoption_entrypoint_0`: a frame of an option menu (`option_menu::update_option_menu`; `OptionMenuBounds`).
- `draw_option_menu`: `_gcnewoption_entrypoint_1`: draws an option menu (`option_menu::draw_option_menu`; `OptionMenuBounds + ZoomboxDrawWorld`).
- `set_menu_visible_count`: `_gcnewoption_entrypoint_8`: the number of boxes the menu shows (`OptionMenu::set_visible_count`; the menu's record, reached through the world's menus).
- `set_menu_option_count`: `_gcnewoption_entrypoint_9`: the number of options (`OptionMenu::set_option_count`).
- `set_menu_mode`: `_gcnewoption_entrypoint_10`: the menu's mode (`OptionMenu::set_mode`).
- `start_menu`: `_gcnewoption_entrypoint_11`: starts the menu (`OptionMenu::start`).
- `set_menu_title_cycle`: `_gcnewoption_entrypoint_14`: the title's text cycle: the text, the first and last of the cycle and the seconds each stays (`OptionMenu::set_title_cycle`).
- `set_menu_box_layout`: `_gcnewoption_entrypoint_40`: the boxes' place, spacing, scale and open extent (`OptionMenu::set_box_layout`).
- `set_menu_title_portrait`: `_gcnewoption_entrypoint_32`: the title's portrait (`option_menu::set_title_portrait`; `OptionMenuBounds`).
- `set_menu_option_text`: `_gcnewoption_entrypoint_12`: an option's text (`OptionMenu::set_option_text`).
- `set_menu_option_off`: `_gcnewoption_entrypoint_21`: switches an option off (`OptionMenu::set_off`).
- `set_menu_option_portrait`: `_gcnewoption_entrypoint_31`: an option's portrait (`OptionMenu::set_option_portrait`).

### Rule 18: world forwarding

- `python3 tools/gen_world_forwarding.py` was run after the last body edit, and `--check` is clean.
- No override rows, no forward config edit, no load row.
- Regeneration changed 2 of 46 files:
  - `crates/bt-game/src/world/forward/content_interactables.rs`: the stand-in of `DumbwaiterServices`, 47 `not_ported!` methods.
  - `crates/bt-game/src/world/forward/mod.rs`: the bundle list (`DumbwaiterWorld`).

### For W2b (`<Module>Data` types with decomp symbols)

- `DumbwaiterData` contains:
  - The five floors `D_80800BC0_chdumbwaiterlift`, 8 bytes a row (`DumbwaiterFloor`: map, entrance, progress flag, fixed camera node, menu portrait).
  - The sounds `D_80800C30_chdumbwaiterlift` (the ride's loop) and `D_80800C40_chdumbwaiterlift` (the arrival).
- The kind's descriptor is `D_80800BE8_chdumbwaiterlift`.
- The menu's layout and text numbers are code constants in the original, so they are consts of the module.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_interactables_dumbwaiter_lift;`. The adapter has one `SPEC` constant, and the MODULES entry is `content_interactables_dumbwaiter_lift`.
- `integration/mapping.toml`: one `[[tu]]` block for `overlays/ch/dumbwaiterlift.c`, status `ported` (17 of 17 aliased). Nothing for `cablecar.c` (deferred).
- `integration/types.toml`: `DumbwaiterFloor`, `DumbwaiterData`, `DumbwaiterState`, all with `origin = []`.
- No mapping status was changed in the repository.
- Test code:
  - Adapter `port_tests/src/content_interactables_dumbwaiter_lift.rs`, with its own case world `DumbwaiterCase`. SoundWorld and CutsceneWorld are stubbed for the tannoy's chime; no shared world was changed.
  - Test `port_tests/tests/content_interactables_dumbwaiter_lift.rs`, which includes `the_kind_has_its_registration`.
  - Spec `verification/specs/bt_game_content/interactables/dumbwaiter_lift.toml`, generated by `scratch/lift/gen_spec.py`.
- `content_kind_registration`: the kind is registered in `interactable_kinds`; the test is part of the gate.

### Deviations and equivalence decisions

- **\[D\] Services**, as above (D-W5-52, D-W5-54).
- **\[O6\] A floor or none.** The floor searches return `Option<usize>` for the original's −1. In "is the destination below", `None` counts as below, as −1 does in the original's signed compare.
- **\[O5\] A map that is no floor panics** (`DumbwaiterData::floor`). The original indexes its table with −1, or with the kind value 0x1FF, and reads garbage.
  - The oracle keeps those cases on floor maps wherever the floor table is indexed.
  - The unit tests pin the panic.
  - The missing menu block also panics (`menu_of`), where the original passes null on.
- **\[D\] The dialog without a camera target.** `start_dialog` takes `Option<&Vec3>`, as the warp pads' does.
- **\[D\] The ride's guards.** The two rides (`ARRIVING`, `DEPARTING`) are match guards `if ride(..)`. A ride still under way ends in the catch-all arm, with the same calls in the same order as the original.

### Verification

- Unit tests: 4, covering `goes_down` with `None`, the floor rows, and the two panics.
- Oracle, 4 tickets:
  - w4-o0001: 8 entries mismatched, for these reasons:
    - Null against pointer-0 arguments of the dialog and pod stubs.
    - The departure's rotation is the actor's own.
    - The menu and list words were outside the heap's range.
    - `func_800EFA4C` was missing from the allow list.
  - w4-o0002: green (17 entry lines, 0 mismatches).
  - w4-o0003: after the match-guard rewrite and the timer stub's `out` value, `update` showed 1 subnormal case of 2000 (B-10). `update` got a `b10` and a row in `integration/deviations_sec5.md`.
  - **w4-o0004 on the final tree: PASSED.** 17 entry lines, 34000 cases, 0 mismatches. It also ran `content_kind_registration`, which is ok.
- Mutation:
  - 166 mutants, generated by `scratch/lift/gen_mutants.py` and frozen (`mutants.frozen.toml`): 101 line mutants and 65 hand mutants (the ride's math, signs, swaps, early exits, the menu's numbering, the camera's latch).
  - `mut.sh check` notes one duplicate: m159 gives the same text as m101. Both are kept.
  - Tickets:
    - w4-0001 (m001 to m100): 99 caught, 1 caught-panic.
    - w4-0002 (m101 to m166): 65 caught; m105 survived (the timer's write-back removed). The timer stub `func_800D9078` then got an `out = "f32"` value, the original's real effect on the actor's timer.
    - The **final round** w4-0003 (all 166 on the final tree): **165 caught, 1 caught-panic, 0 survived**. "source hash of the result = source hash of the final tree: yes".
  - No build-error mutants, so no appended copies were needed.
- `rest_fns.py --repo . docs/plans/5a/g4/cable_car.md`: `overlays/ch/dumbwaiterlift.c` has 17 ported, 0 open. The plan's 18 open functions are the cable car's (deferred, D-W5-54). The two `susubgame` entries named in §2 belong to the deferred cable car.
- Coverage gaps (rule 20):
  - The stubs of the pod, dialog and menu services have no side effects in the oracle; their effects are their own modules' business.
  - The panics are preconditions, pinned by unit tests: a map that is no floor where the table is indexed, and a missing menu block in update, draw and open_menu.
- Lints: all clean.
  - `cargo fmt --check` in both repos.
  - clippy `-D warnings`: `-p bt_game_content -p bt_game --all-targets`, and `-p port_tests --lib --test content_interactables_dumbwaiter_lift`.
  - rustdoc `-D warnings`.
  - `check_mapping.py tree`, `lint_port.py`, `gen_tu_map.py --check`, `types_classify.py --check`, `gen_world_forwarding.py --check`.
- Process: no git. Cargo waited for other workers' mutation jobs, as required.
- Gate: see the final message (run after this report).
