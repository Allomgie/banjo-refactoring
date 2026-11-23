## Findings: bt_game_core::subsystems::camera::dynamic (from core2/1EE9AB0.c)

Step K0-camera, unit `k0_camera_a` (worker w2), wave 4b. Plan `g3/dynamic.md`. 13 of the plan's 17 level-0 functions are
ported (14 entries: `func_80110280` is dropped by the plan). Specification
`verification/specs/bt_game_core/subsystems/camera/dynamic.toml`, adapter `subsystems_camera_dynamic` (helper module
`subsystems_camera_dynamic_world`: no specification, no registry entry).

### Per function

| Original | Rust | Cases | Notes |
|---|---|---|---|
| `func_801106A0`, `20`, `70`, `90`, `F0`, `40`, `98` (`func_80110...`) | `DynamicCamera::mode`, `set_active`, `set_position`, `set_rotation`, `position`, `player`, `owner` | 300 to 306 | 0 mismatches |
| `func_801106A8` | `switch_mode` | 306 | hooks as callbacks of the table block, logged with the camera's mode (order of the store); V6 panic tested apart |
| `func_801107B0` | `player_position` | 300 | stub `func_800F5A00` writes through the caller's out-pointer |
| `func_80110BF0`, `func_80110C2C` | `enter_first_person`, `leave_first_person` | 300; 4 x 300 (leaf state 0, 3, 1, random) | stubs `_ncba1p_entrypoint_5/6/7/10/13` |
| `func_801113B8`, `func_80111590`, `func_80111DB0` | `Spring::clear_vectors`, `set_limits`, `approach_by_profile` | 300; 4396; 3 x 302 (wide, within 1, within 0.02) | B-10 differs for the last (below) |

No real mismatch was found.

### Not ported

- `func_80110280`: dropped by the plan (component pointers; the adapter's layout). Nothing to port.
- `func_80110B68` (`set_player_control`, F12): needs `PlayerWorld::set_appearance_camera_switch(slot, on: bool)`
  (`func_80093700` of the player's record `func_800F53D0`). `slot_in_use` and `interrupt_player` are on main.
- `func_801112B0` (`player_back_yaw`, F21): needs `PlayerWorld::appearance_heading(slot) -> Option<f32>`
  (`func_80092BC4` non-zero test, `func_80092BD0` heading, through `func_800F53D0`); `yaw_of` (`func_800F5F24`) is on main.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| T1 `DynamicMode::row` | added to `dynamic.rs` (K0-D had not declared it) | `switch_mode` needs it (V6) | plan T1 |

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_801106A8`, `func_80110C2C`, `func_80110BF0` | plan unclear | `switch_mode` reads the exit row before the enter row (the second row check is after the exit hook); `leave_first_person` tests the byte +0x72 (`frozen`) and the leaf writes the pose through pointers into the header |
| `func_80111DB0` | plan unclear | profile order: accel +0x80, decel +0x84, maximum +0x7C |

### Findings

- **[G, latent]** `switch_mode` with a mode outside 0 to 26 reads beside the table `D_801247A0`: the port panics "dynamic camera mode out of range" (V6, glitch candidate; the old mode's row before the exit hook, the new one's after it). Row in the DEVIATIONS fragment. Tested by `a_mode_outside_the_table_panics` (the oracle cannot compare it).
- **[D]** `func_801107B0` is K&R: its caller's out-pointer reaches `func_800F5A00` in `$a1`; `func_80110C2C` calls `_ncba1p_entrypoint_10` without argument, `$a0` (the dynamic camera) passes through (plan Q-4b3-12, confirmed by the log of the stub).
- **[E]** `func_80110720` takes an `unsigned int` and keeps a byte; the port takes the byte (plan O1); the spec passes a byte.
- **[Q, B-10]** `Spring::approach_by_profile`: with the values on 67 of 1,635 cases of its three entries differ (56 with a B-10 value in the target, 59 in the position, 18 in the speed), all explained by them; unreachable (world coordinates; the approach stops at 0.01). DEVIATIONS section 5 row in the fragment.
- **[A]** The mode table is a state block of callbacks in the oracle; the port never reads the table (R-hook).

### Glitch candidates and narrowed domains

V6 above, message "dynamic camera mode out of range". No narrowing.

### Deferred entries closed

None.

### Mutation check

See the components report and the final answer.

### Decisions a reviewer should check

- The adapter's world macro `camera_world_stubs_but_the_ones_the_dynamic_adapter_answers` is a generated copy of K0-D's `k0d_camera_world_stubs` minus six methods; it must follow that macro when `CameraWorld` grows.
- Camera lookup helpers `dynamic_of`/`dynamic_of_mut` are private to `dynamic.rs`.


## Step K0-D-b (unit `k0d_b`, worker w3, wave 4b): `set_player_control`, `player_back_yaw`, and the declarations

Unit `k0d_b` is the coordinator's D-4b-4: declarations first, then the five level-0 functions they unblock. The five: `func_80113410` (collision report), `func_800A9420` (views report), `func_801125F4` (components report), and here `func_80110B68` and `func_801112B0`. The two above under "Not ported" are ported now, in `subsystems/camera/dynamic.rs`.

| Original | Rust | Cases | Traps | Mismatches / notes |
|---|---|---|---|---|
| `func_80110B68` | `set_player_control` | 302 | 0 | none; stubs in order: `func_800F6BE4` (random bool), `func_800F7B9C` (player, 0x6C or 0x6B), `func_800F53D0` (a word), `func_80093700` (the word, 1 or 0) |
| `func_801112B0` | `player_back_yaw` | 300 | 0 | none; stubs: `func_800F53D0`, `func_80092BC4` (random bool), then `func_80092BD0` or `func_800F5F24` (floats up to a million) |

Their adapter world is `PlayerQueryWorld` (`subsystems_camera_dynamic_world.rs`, a helper module without specification or registry entry): `slot_in_use`, `interrupt_player`, `set_appearance_camera_switch`, `appearance_heading`, `yaw_of` and `player_roll_kinds` are the stubs of the original's calls; the 56 other `PlayerWorld` methods are unreached (the list is generated from the trait; regenerate it when `PlayerWorld` grows).

### Step K0-D-b: declarations

By file, with the function that needs each (all methods required, no default body, no `doc(alias)`; the doc names the original callee and the owner). Each has one unreached stub in the generated macros of `actors/framework/test_stubs.rs` and in the runner's copy `port_tests/src/framework_stubs.rs`; each test world that implements the trait without the macros got an explicit body.

`crates/bt-game-core/src/actors/framework/world.rs`:

| Trait | Method | Original | Needed by |
|---|---|---|---|
| `GfxWorld` | `pane_view(pane) -> Option<ViewHandle>` | `func_800A8984` | `view_is_shown` |
| `OcclusionWorld` (new) | `register_probe(mode: ProbeMode) -> u8` | `func_800E8714` | `set_up_collision` (K1a) |
| | `set_probe_tolerance(handle, tolerance)` | `func_800E8870` | `set_up_collision` (K1a) |
| | `unregister_probe(handle)` | `func_800E87E0` | `release_collision`, `free_dynamic_camera`, `copy_components` (via the release) |
| | `set_probe_position(handle, &Vec3)` | `func_800E8830` | `update_probes` (K1b) |
| | `probe_visibility(handle, pane) -> ProbeResult` | `func_800E8918` | `update_probes` (K1b) |
| `UnderwaterWorld` (new) | `draw_underwater_tint(list, &UnderwaterView)` | `func_80114FA4` | `draw_camera_effect` (K1a) |
| | `wobble_underwater(&mut UnderwaterView)` | `func_80114EEC` | `update_underwater` (K1a) |
| `ScreenEffectWorld` (new; INTERFACE 5.2.2's name) | `mirror_is_reflecting() -> bool` | `func_800BCC58` | `update_planes` (K1b) |
| | `mirror_reflect(&Vec3) -> Vec3` | `func_800BCC28` | `update_planes` (K1b) |
| | `main_transition_active() -> bool` | `func_800C954C` | `near_from_surroundings` (K1b) |
| `PlayerWorld` | `player_roll_kinds(slot) -> (i32, i32)` | `func_800F53D0`, `func_8009D2E4`, `func_8009BAF4` | `player_rolls` |
| | `set_appearance_camera_switch(slot, on)` | `func_800F53D0`, `func_80093700` | `set_player_control` |
| | `appearance_heading(slot) -> Option<f32>` | `func_800F53D0`, `func_80092BC4`, `func_80092BD0` | `player_back_yaw` |
| | `aim_offset(slot) -> (Vec3, f32)` | `func_800F5BC4` (4c's name) | `target_sphere` (K1a) |
| | `pitch_of(slot) -> f32` | `func_800F5AE0` (4c) | `target_raised`, `c_button_turn` (K1b) |
| | `stick_angle_of`, `stick_distance_of(slot) -> f32` | `func_800F5CC0`, `func_800F5CEC` (4c) | `update_roll` (K1a) |
| | `control_lock_of(slot) -> i32` | `func_800F5B0C` (4c) | `update_roll` (K1a) |
| | `player_velocity(slot) -> Vec3` | `func_800F5D70` (the plan's name; 4c names only the callee) | `update_roll` (K1a) |
| | `ideal_yaw_of(slot) -> f32` | `func_800F5F50` (4c) | `apply_sway` (K1a) |
| | `size_factor(slot) -> f32` | `func_800A3048` (4c), asked only for a slot in use (`slot_in_use`) | `set_spring`, `set_profile` (K1a) |
| | `climb_bottom_of(slot) -> Vec3` | `func_800F5470` (4c) | `target_shared` (K1b) |
| | `model_to_world(slot, &Vec3) -> Vec3` | `func_800F51F0` (4c; the vector argument is the \[D\] of DECOMP_NOTES) | `target_raised` (K1b) |
| | `player_facing_of(slot) -> Vec3` | `func_800F5B38` (the plan's name) | `reset_from_player` (K1b) |
| | `is_drawn(slot) -> bool`, `model_shown_in_own_view(slot) -> i32` | `func_800F6640`, `func_800F6690` (4c) | `lower_to_players` (K1b) |

`crates/bt-game-core/src/subsystems/camera.rs`: `ViewWorld::view_camera_to_world(view) -> Mat4` (`func_800CA7A4`, `View::camera_to_world`), needed by `update_probes` (K1b).

**Not declared, with the reason (the plans' stand-ins name them):** `ClockWorld` and `RngWorld`: `EngineWorld` on main already gives `frame_time()` (`func_800D8FF8`, `func_800D8FEC`), `frame_counter()` (`func_8001211C`) and `rng_mut()` (`func_800DC128`), as INTERFACE 5.2.2 says ("`EngineWorld` for the frame time, the frame counter, the random numbers"); the plans' `ClockWorld` and `RngWorld` bounds become `EngineWorld`. `MarkerAccess`: the markers, the actor array and the cubes' prop entries are 4a's state, reached directly through `ActorWorld` (INTERFACE 5.1; `func_80106790`, `func_801072A8`, `func_800EC75C`, `func_800E9E88`, `func_800E9EB4` are ported on main). `func_800C9588` (the transition's distance) is a `const fn` of `bt_render` and is called directly. The collision queries `func_800FAB50`, `func_800FB3C0`, `func_800C6A7C`, `func_800AAD28` (`CollisionWorld`, `SpatialWorld`), `func_800BED18`, `func_800BEAAC` (`SceneWorld`), `func_800BE444`, `func_800BEF00` (`SpatialWorld`), `func_800DA298` (`ProgressWorld`), `func_800EA05C` (`ManagerWorld`), `func_800F5410`, `func_800F5A00`, `func_800F5898`, `func_800F6438`, `func_800F6BE4`, `func_800F5EF8`, `func_800F5F24`, `func_800F7B9C` (`PlayerWorld`, on main), and the leaf calls `_ncba1p_*`, `_ncbaspline_*`, `_ncbastring_*`, `_ncbawaypoint_*`, `_ncfixposrot_*`, `_ncpod_*`, `_ncstart_*` (`CameraWorld`, declared by K0-D) are on main.

**Missing, for the coordinator (not declared):** K1b's `report_distance` (`func_80110F44`) hands the focus distance to `set_zoom_from_distance`, which takes the player's `PlayerCameraControl` and `RegionTracker` (plan `player_control.md`: "4c copies the blocks out and back"). No method of any trait on main gives the camera core those two blocks of a player's record (`func_800F53D0`); the plans' stand-ins have none. It needs one decision: an accessor on `PlayerWorld` that lends the two blocks (its owner is 4c-1's `Players::get`). I stopped there, as the brief says.

### Deviations from the plan (unit `k0d_b`)

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| unit list: `func_801125F4` under `g3/dynamic.md` | ported with `g3/components.md` F8 (`components.rs`, `components.toml`, adapter `subsystems_camera_components`) | the function is in `1EEBEA0`, the roll's TU part, and only `components.md` has it | the plans' tables |
| stand-in `OcclusionWorld::register_probe(mode: i32)`, `probe_visibility(handle, pane, &mut Vec3, flag) -> i8` | `register_probe(ProbeMode)`, `probe_visibility(handle, pane) -> ProbeResult` | the lower crate's own types (`bt_render::occlusion`); the C passes 0 for the unused out-pointer and the port returns both out values | `OcclusionProbes::register`, `::visibility` |
| stand-ins `player_sphere`, `player_airborne`, `player_lean`, `player_speed_factor`, `player_sway_yaw`, `character_camera_scale`, `player_is_visible`, `player_is_drawn`, `shared_position`, `turn_by_player`, `player_pitch` | 4c's names (`aim_offset`, `control_lock_of`, `stick_angle_of`, `stick_distance_of`, `ideal_yaw_of`, `size_factor`, `is_drawn`, `model_shown_in_own_view`, `climb_bottom_of`, `model_to_world`, `pitch_of`) | the brief: 4c's names where its plans name the method. `aim_offset`'s pair is (vector, reach), the stand-in's was the other way round. `func_800F5B0C` is the control lock's kind, not "airborne"; `func_800F53E4` gives the record or NULL (the camera tests the slot, `slot_in_use`, then `size_factor`) | 4c INTERFACE 5.2.1; `func_800F53E4`, `func_800F5B0C` in `1ECE0B0.c` |
| stand-in `ClockWorld`, `RngWorld`, `RenderEffectsWorld`, `MarkerAccess` | `EngineWorld` (on main), `ScreenEffectWorld` (3 methods), `ActorWorld` (on main) | INTERFACE 5.1 and 5.2.2; `func_800C9588` is a `const fn` | see "Not declared" |
| `set_player_control(enable: bool)` | as the plan | both callers pass the literal 0 or 1 (`func_8010F9C0`); the spec's domain is 0 and 1 (O5, no data reaches it) | `1EE92B0.c` |

### Glitch candidates, narrowed domains, deferred entries, fragments

None new. `integration/mapping.toml` updates the `rust_notes` of the four TU entries; `integration/decomp_notes.md` has two D rows (`func_801125F4` K&R, `func_800F51F0` passes a vector); no `types.toml`, `deviations.md`, `deferred.toml`, `lib_rs.txt` (no adapter was created; the helper `subsystems_camera_dynamic_world` already has its line) or `cargo_deps.txt`.

### Findings (unit `k0d_b`)

- **[D]** `func_801125F4` is K&R without a parameter; the caller's player passes through `$a0` (see the DECOMP_NOTES row).
- **[D]** `func_800F51F0` passes its second and third arguments through to `func_80093504` (the point and the result); 4c's table lists the player only.
- **[A]** `OcclusionProbes::unregister` panics for a list that was never created; the release calls it for handles the setup registered, so only a camera whose probes were registered and released twice would reach it (the second release finds the handles cleared, so it calls nothing). Not seen by the oracle (the lower crate is a stub there).
- **[Q]** The plans' `ClockWorld`, `RngWorld`, `MarkerAccess` and `RenderEffectsWorld` bounds on K1a/K1b functions need `EngineWorld`, `ActorWorld` and `ScreenEffectWorld` instead; the plan texts are not corrected here (the coordinator's plan check).
- **[Q]** The accessor for the player's camera-control blocks (above).

### Runs and checks (unit `k0d_b`)

Oracle runs until green: 1 per adapter (collision, views, dynamic, components), after the declarations compiled: the first `cargo check` of the declarations showed the test worlds that implement `PlayerWorld`, `ViewWorld` or `GfxWorld` without the macros (3 in the crate, 17 in the runner: one explicit body each). The mutation job's ticket, counts and survivors are in the final answer (this report is part of the hashed tree and is written before the last submit).


## Step K1a (unit `k1a_camera`, worker w3): nine functions of level 1

| Original | Rust | Cases | Traps | Mismatches / notes |
|---|---|---|---|---|
| `func_801104F4` | `free_dynamic_camera` | 300 | 0 | none; the mode word and cleared probe handles are dead stores (adapter writes them), `heap_free` logged by the adapter |
| `func_80110A24` | `DynamicCamera::rotation_from_focus_to` | 356 | 0 | none |
| `func_80110D08`, `D28`, `D58`, `D80` | `set_slope_suppressed`, `set_sway_amount`, `set_roll_factor`, `set_avoidance_disabled` | about 308 each | 0 | none |
| `func_80111B8C`, `func_801120CC` | `set_spring`, `set_profile` | 309, 308 | 0 | none |
| `func_80111F70` | `approach_flat_and_height` | 302 | 0 | none; B-10: 901 of 2,015 differ |

- **Deviations from the plan:** `set_sway_amount` takes `i32` and converts (`cvt.s.w` in the oracle build, row in the DECOMP_NOTES fragment); `free_dynamic_camera` needs `OcclusionWorld` (it releases the probes). `func_80110FCC` (defragmentation) is dropped by the plan, D-20, and not ported.

- **C lookups:** the constants, masks and call orders of every function (plan gives only the shape); `func_80110D28` (plan unclear: the parameter type), `func_80116218` (plan unclear: sine and cosine), `func_8011458C` (the bit tests of the entry and the actor).
- **Glitch candidates and narrowed domains:** none new (slot, node and ring indices outside their tables panic with the messages of the earlier steps, "view slot out of range", "camera node out of range"; `probe`: "clip planes ring position out of range", [A], not reachable).
- **Deferred entries closed:** none. Oracle runs until green: see the table of the unit in `subsystems_camera_dynamic.md`.

### Mutation check of unit `k1a_camera` (worker w3)

One job of 233 mutants (`scripts/mutants.toml`, generated by `scripts/gen_mutants.py`); the ticket, counts and survivors are in the final answer (this report is part of the hashed tree). First round: 196 caught, 13 caught-unit (all `lower_to_markers`, which the oracle does not compare), 24 survived. Closed after round 1 with new spec entries (fixed stub values at the boundaries: `escape_sweep`, `resolve_move`, `update_roll`, `update_c_button`, `probe`) and unit tests (`lower_to_markers`). Equivalent: the lean's boundaries `>`/`>=` and `<`/`<=` at 90 (180 - 90 = 90), `Pitch::set_band_from` at a range of 0 (the two branches agree), the zero store before the floor of 25 in `lower_to_markers` and the floor's boundary at 25 (both end at 25), the sweep-free `take_while` of the excluded maps (the adapter strips the list's terminator). Open: the facing boundary of `probe` (a dot product of exactly 0.1).


## Step K1b (unit `k1b_camera_a`, worker w3): `set_distances`, `set_default_distances`, `reset_spring`, `copy_components`

| Original | Rust | Cases | Traps | Mismatches / notes |
|---|---|---|---|---|
| `func_80110CC0` | `set_distances` | 780 | 0 | none; B-10: 1,162 of 6,768 differ (the squares, the arc tangent's quotient and the wraps of the band) |
| `func_80110C88` | `set_default_distances` | 300 | 0 | none |
| `func_80111348` | `reset_spring` | 300 | 0 | none; the character's scale is asked twice (`func_800F53E4` and `func_800A3048` per call) |
| `func_80111018` | `copy_components` | 300 | 0 | none; see below |

`copy_components`: the oracle's block is the 0x474 bytes `func_801101C0` computes (the sizes of the 25 components from the getters: first-person 0x54, sway 0x5C, C-button 8, climb 4, death 4, distance 0x1C, dive 0x10, dolly 0x2C, fixed position 0x1C, fly 4, collision 0x80, jig 0xC, target 0x34, spring 0x8C, pan 4, pitch 0x38, pivot 4, spline 0x30, spiral 0x10, roll 0x10, string 0xC, swim 4, target mode 0x10, waypoint 0x84, yaw 0x24, each padded to four bytes; `D_80137372` is the state word 1140). The spec declares the eight typed components field by field at their offsets. **[A]** The oracle's header has no pointers into the block (a pointer field refers to an object of its own): the collision component the pointer at +0x28 refers to is an object outside the block, so the original's copy does not reach it; the adapter gives the port the target's collision (probes released) as the source's, and the copy of the collision's own fields is checked by the port's unit test `the_copy_takes_the_components_of_the_source_and_keeps_the_header`. The leaves' bytes (16 components, 4d's provisional empty records) and the block's collision bytes are copied by the adapter as the original's `rare_memcpy` does ([A]: nothing of the port to compare). The stubs: the unregistration of each registered probe, four registrations and tolerances, `_ncba1p_entrypoint_1` with the target camera.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F14 `set_distances`, `set_default_distances` bound `PlayerWorld` | `CameraState` only | nothing in them asks the player | the functions' bodies |
| F18 `copy_components<W: CameraState + CameraWorld>` | adds `OcclusionWorld` | the release and the set-up of the collision register and unregister probes | `release_collision`, `set_up_collision` |
| F23 `reset_spring<W: CameraState + PlayerWorld>` | as the plan | | |

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_80110CC0`, `func_80110C88` | plan unclear | the literals 550, 620, 150 and 10; the second argument of `func_80115D08` is the near distance, unread |
| `func_80111348` | plan unclear | the limits 10, 10, 120, 120, the stiffness 1.4 and damping 14 and the profile 2000, 4000, -4000 and the order of the four calls |
| `func_80111018` | plan unclear | the order (release, copy, set-up, first-person leaf), the copy's size `D_80137372 - 0x98` and that the release is called without its argument ([D]) |

### Findings

- **[Q, B-10]** `set_distances`: DEVIATIONS section 5 row in the fragment; unreachable (a preset's whole numbers).
- **[A]** The copy's oracle geometry and the collision's copy as above.
- **[E]** `copy_components` assigns the typed components (all `Copy`) instead of copying bytes; the leaves' empty records have nothing to assign.
- `copy_components` onto the same camera does nothing (no caller does it); the original's `rare_memcpy` of a block onto itself is the same.

- **Deviations from the plan:** the table above (the narrower bounds of F14 and the added `OcclusionWorld`).
- **C lookups:** the table above.
- **Glitch candidates and narrowed domains:** none new.
- **Deferred entries closed:** none.
- **Oracle runs until green:** 2 for the first three functions (the B-10 switch of `set_distances`); `copy_components` 1 (green at the first run). The mutation check of the unit (one job over the six files, then survivors only) is in the final answer (this report is part of the hashed tree and is written before the last submit); the gate runs are there too.


## Step K1b-b (unit `k1b_camera_b`, worker w3): eleven functions

| Original | Rust | Cases | Traps | Notes |
|---|---|---|---|---|
| `func_80111154`, `func_80111198` | `request_yaw`, `request_pitch` | 305 each | 0 | none; B-10 45 and 48 of 311 differ |
| `func_801111D0` | `turn_by` | 303 | 0 | none; B-10 41 of 309 |
| `func_80110E00`, `func_80110EFC` | `c_button_turn`, `c_button_turn_if_allowed` | 305 each | 0 | none; the table's halfwords are in the mode table's layout |
| `func_801108A0`, `func_80110970`, `func_80110928` | `reset_from_camera`, `place_behind`, `reset_from_player` | 300, 304, 300 | 0 | none (the facing's second word is the C's `yaw`, as the plan says) |
| `func_80110F44` | `report_distance` | 300 | 0 | none; the views' block has no camera, so `func_800A4EFC` changes the control block only |
| `func_80110588` | `update_dynamic_camera` | 300 | 0 | none; every component frame runs for real, the hooks of the table (update column) are callbacks |
| `func_80110424` | `create_dynamic_camera` | 303 | 0 | none; the block is the served heap's (layout of 25 pointers), written from the port's camera; `D_80137340` (the sizes) is a state of the specification |

### Declarations added (D-4b-5, D-4b-8)

`PlayerWorld::player_camera_blocks(slot) -> (RegionTracker, PlayerCameraControl)` and `store_player_camera_control(slot, control)` in `actors/framework/world.rs` (original `func_800F53D0`'s record, fields +0x2C and +0x38; owner 4c-1), with the unreached stub in `test_stubs.rs`, in the runner's `framework_stubs.rs`, `kit/util.rs`, `player_sense.rs` and the ten test worlds that implement the trait by hand. No other method was added (`ScreenEffectWorld`, `ProgressWorld` and the others were on main).

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F29 `request_yaw`, `request_pitch` as `DynamicCamera` methods | free functions of the camera | the request's start asks the player's sphere (the world) | the signatures cannot reach the world |
| T12 `WaypointList` (K0-D: empty record) | added the field `count: i32` | `update_dynamic_camera` runs the waypoint leaf when the first word is not 0 | C: `**(dyn+0x5C) != 0`; **change to code on main**, the coordinator may replace it with 4d's record |
| F4 bounds (`ClockWorld`, `MarkerAccess`) | `EngineWorld`, `OcclusionWorld` (update_probes) | K0-D-b | as earlier steps |
| `D_80126540` | code literal 0.2 | rodata literal pool (the TU-NOTE), R-1.10 first rule | decision to check |

### C lookups
`func_80110424`, `func_80110588`, `func_801108A0`, `func_80110970`, `func_80110928`, `func_80110E00`, `func_80110EFC`, `func_80110F44`, `func_801111D0`, `func_80111154`, `func_80111198` (plan unclear: orders, literals, K&R pass-through; `D_80126540`'s role; `func_800EF934` is `rotate_y`, not a scale; `func_800EEFFC` is the flat length).

### Findings
- **[Q]** `D_80126540` (0.2f) as a literal: see the table above.
- **[A]** `update_dynamic_camera`'s first-person branch (`_ncba1p_entrypoint_3`, in-out vectors) is exercised with the byte 0 and 1; the leaf's own effect is a stub.
- **[A]** `report_distance` runs with a views block without cameras: the zoom's effect on the distance and pitch components is `apply_zoom`'s own entry (K1b-a).
- **[G]** none new. V6 (mode outside the table) holds for `update_dynamic_camera`, `c_button_turn`, `c_button_turn_if_allowed` (the row is read); the oracle draws rows 0 to 26.
- Oracle runs until green: 12 (specification gaps: allow lists, the table's callbacks must be declared as stubs, the views block's undeclared pointers are random).


## Step rest_camera_dynamic (unit `rest_camera_dynamic_w2`, worker w2, wave 4b): the rest of the plan, 30 functions

Plan `g3/dynamic.md`. With this step every function of the plan is ported or dropped: the 30 ported here are below; `func_801101C0` (the component sizes) and `func_80111340` (the spring's size) are dropped by the plan (the adapter's layout, D-20) like `func_80110280` and `func_80110FCC`, and have no entry. Helper module of the adapter: `subsystems_camera_dynamic_rest` (arms; no specification, no registry entry). The test worlds are the K1a/K1b ones (`K1aWorld`).

### Per function

| Original | Rust | Cases | Traps | Mismatches / notes |
|---|---|---|---|---|
| `func_80110728`, `80110888`, `80110890` | `DynamicCamera::set_first_person`, `first_person`, `frozen` | 303, 300, 300 | 0 | none |
| `func_80110818`, `80110848`, `8011106C`, `80111094`, `801110C4` | `rotation`, `pose`, `velocity`, `next_position`, `set_velocity_towards` | 307, 349, 307, 301, 301 | 0 | none; B-10 values on, no difference |
| `func_80110A68` | `DynamicCamera::rotation_from` | 302 | 0 | none (`func_800A516C` runs for real) |
| `func_80110DA0`, `DC0`, `DE0` | `distance_height`, `distance_near`, `distance_far` | 300 each | 0 | none; K&R forwards, the result is `$f0` of the getter |
| `func_8011113C`, `80111144`, `8011114C` | `zero_8011113c`, `zero_80111144`, `zero_8011114c` | 300 each | 0 | none (no inputs) |
| `func_80110528` | `look_at_focus` | 300 | 0 | none; the escape sweep's three angle lists are state words |
| `func_80110730` | `set_frozen` | 302 | 0 | none; the probe stubs are asked in order |
| `func_801107D0` | `player_facing` | 300 | 0 | none; K&R out-pointer (as `player_position`) |
| `func_80110A9C` | `distance_to_player` | 321 | 0 | none; the four gate stubs stop at the first that says no |
| `func_80111310` | `notify_player_record` | 300 | 0 | none; the input-blocked byte of the record's control block |
| `func_801110EC` | `set_target_words` | 306 | 0 | none; mode 20 only, blend as the float's bits |
| `func_80111A98`, `80111ABC`, `80111C04` | `Spring::remember_start`, `remember_target`, `check_overshoot` | 300, 307, 300 | 0 | none |
| `func_80111410` | `Spring::approach_linearly` | 2 entries: 302, 303 (the second with offsets within 1, so that the steps are cut) | 0 | none; B-10: 257 of 545 differ with the values on, all hold one (DEVIATIONS section 5 row) |
| `func_80111680` | `spring_step` | 3 entries: 309, 304, 304 | 0 | none; B-10: 6 and 1 of about 330 differ (wide and tiny entries), all hold one |
| `func_80111A38` | `spring_towards` | 304 | 0 | none; B-10: 5 of 364 |
| `func_80111AE0`, `80111CC8`, `80111FD4` | `follow`, `follow_with_collision`, `follow_flat_with_collision` | 300 each | 0 | none |

The spring's integration has three entries (wide, near, tiny): the vectors are objects of the case, because an array input gets the six B-10 values per array and seven vectors would multiply into millions of combinations (the B-10 run of the first version never ended). The near entry makes the position cross the side and front planes, the tiny one draws the snap and the rest.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F3 `look_at_focus<W: CameraState + CameraWorld>` | `CameraState + CollisionWorld + PlayerWorld` | it runs the avoidance's escape (collision queries, the player's sphere); no `CameraWorld` method | the body |
| F6 `set_frozen<W: CameraState>` | adds `OcclusionWorld` | the release and the set-up register and unregister probes | `release_collision`, `set_up_collision` |
| F25, F26 `ClockWorld`, `MarkerAccess` bounds | `EngineWorld` (frame time), `PlayerWorld` (sphere), `GeometryWorld` (`resolve_frame`) | K0-D-b's replacements | as the earlier steps |
| F26 `follow*` stop `target` in place (the original) | the port stops a copy and stores it | the signatures take `&Vec3` (plan, fixed); every caller of the original reads its vector no more afterwards (checked in all 15 callers of `overlays/nc/ba`); the adapter writes the stored position into the case's vector | `func_80113640` is called with the caller's pointer |
| F27 `is_active` | added, no original (the byte test) | plan | unit test only |

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_80111680` | unverifiable-adjacent (plan unclear: orders) | the order of the snap, the rest test (distance, not squared), the planes' set-up (front zero test, cross, normalise, dots), the substeps; the two unused sums; the front plane multiplies by the side normal (G, reproduced) |
| `func_80111AE0`, `CC8`, `FD4` | plan unclear | the owner-updates-now branch (spring velocity or flat speed cleared, placement of the caller's own vector in place, stored); the order of start, target and spring; the copy of the spring (C8) |
| `func_80110528`, `80110730`, `80110A9C`, `80111310`, `801110EC`, `80111410`, `80111C04` | plan unclear | gate order of `func_80110A9C`; the whole word tested by `func_80110730`; K&R of `func_80111310`; the wrap `func_80013728` of `func_80111410`; the overshoot's order |

### Findings

- **[G, reproduced]** `spring_step`: after the front plane's crossing the velocity loses its component along the side normal (the existing DEVIATIONS row for `func_80111680`, "not yet ported" there: its status column should now say reproduced in `bt_game_core::subsystems::camera::dynamic::spring_step`). The oracle compares it (the near entry crosses both planes).
- **[Q, B-10]** `Spring::approach_linearly`, `spring_step`, `spring_towards`: DEVIATIONS section 5 rows in the fragment; unreachable (positions and angles). The other new entries have no difference with the values on.
- **[D]** six rows in the DECOMP_NOTES fragment (K&R forwards, the blend word of `func_801110EC`, the unused sums, the in-place target).
- **[A]** The follows' in-place target (above); `distance_height`/`near`/`far` are compared through the distance component's own getters (allowed).
- **[E]** `func_80110730` tests the caller's whole word, the port the byte; both callers pass 0 or 1 (O5).

### Glitch candidates and narrowed domains

None new. `spring_step`'s `frames` is the clock's retraces (0 to 15 in the oracle; `frames * 5` wraps as an `i32`).

### Changes to code on main and declarations

- Runner helper worlds (shared, minimal): `subsystems_camera_k1a_world.rs` `player_facing_of` logs its out-pointer at `out_at` (default the stack, so earlier arms are unchanged); `subsystems_camera_k1b_world.rs` answers `CameraWorld::set_target_mode_words` (the two stubs of the target leaf) and the macro no longer lists it as unreached.
- No service method was added (D-4b-5): everything needed (`player_facing_of`, `is_present`, `is_drawn`, `model_shown_in_own_view`, `player_camera_blocks`, `store_player_camera_control`, `set_target_mode_words`) was on main.
- No missing declaration.

### Runs and checks

Oracle runs until green: 10 (the `cases` key does not exist per entry; allow lists missed `sqrtf` and `func_800EE7F8`; an array input of the spring step made the B-10 run endless, so the vectors became objects). The mutation check (one job of 160 mutants, then survivors) and the gate runs are in the final answer (this report is part of the hashed tree and is written before the last submit).


### Mutation check (this step)

One job of 160 mutants (`scripts/mutants.toml`, generated by `scripts/gen_mutants.py`, then edited by hand for the flag below), round 1: 150 caught, 2 caught-unit, 5 survived, 3 build-error (two builds over the tool's 600 s under memory pressure, one that did not compile). Round 2 re-runs the 10 mutants with `--only`:

- `m022` (focus read before the escape) did not compile (a second mutable borrow); rewritten. `m018` and `m021` hit the build limit; `m021` is rewritten (zero vector in place of the camera's position).
- `m053`, `m054` (no cut of the y and z steps in `approach_linearly`) were caught by a unit test only: a spec gap. Closed with the second entry of `func_80111410` (target and position within 1, speeds up to 1000), whose steps are longer than the offsets.
- `m061`, `m064` (the snap's and the rest's `<` as `<=`) and `m119` (the overshoot's `dot < 0` as `<=`) differ only for a value exactly on the boundary (a distance of exactly 0.01, a dot product of exactly 0): the random and special cases do not draw it (vectors are floats of several fields). Closed with unit tests (`a_target_at_exactly_a_hundredth_does_not_snap_the_position`, `a_target_exactly_a_hundredth_from_the_last_one_does_not_rest`, `the_overshoot_check_puts_the_camera_back_only_for_a_negative_product`), which assert the exact boundary values; the oracle cannot see them [A].
- `m073` (the default front (0, 0, 1) in place of (1, 0, 0)) differs only when the anchor is exactly the target and the position then crosses a plane: closed by the unit test `a_resting_spring_with_the_anchor_on_the_target_faces_along_x`.
- `m075` (the front direction reversed) is equivalent: the plane is the same set of points with both normals negated, and the crossing test, the plane distance and the velocity cut are symmetric in the sign of the normal (`expect = "equivalent"`).

The ticket, counts and the final result are in the final answer.
