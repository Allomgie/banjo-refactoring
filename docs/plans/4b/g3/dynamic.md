# Plan 4b-3 / `dynamic`: the dynamic camera and its spring

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
is §0 of [`views.md`](views.md).

## 1. Summary

The dynamic camera (`1EE9AB0`, 74 of 76 functions; the other two belong
to other modules): the header (the owning camera, the player, the mode,
the active, first-person and frozen bytes, the pose and the velocity) and
the 25 components; the mode table's dispatch (R-hook); the frame's update;
the placements behind the player and from the view; the C-button turns;
the follows with and without collision; and component 13, the spring
(the limits, the approaches, the overshoot check and the integration).
74 functions, 839 lines of C.

**Tally.** 74 C functions: 70 planned into 70 declarations (0 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 4 dropped (`func_801101C0`, `func_80110280`, `func_80110FCC`, `func_80111340`).

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_801101C0` (1EE9AB0, 14 lines) | dropped (the size table; the adapter's layout) | world::manager 1 | globals D_80124950, D_80137340, D_80137372 | — | — | — | — | — | — | — |
| `func_80110280` (1EE9AB0, 14 lines) | dropped (the component pointers; the adapter's layout) | in: `create_dynamic_camera`, `func_80110FCC` | globals D_80137340 | — | — | — | — | — | — | — |
| `func_80110424` (1EE9AB0, 27 lines) | `create_dynamic_camera` (F1) | in: `set_mode`, `create_camera` | globals D_80137372 | `heap_alloc`, `bzero`, `func_80110280`, `set_active`, `camera_pose`, `_ncba1p_entrypoint_1`, `reset_target`, `_ncbaspline_entrypoint_1`, `set_up_collision`, `reset_spring`, `reset`, `reset`, `set_default_distances`, `func_800EFD24` | the set-ups in order (two leaves) | — | — | — | C4: the box is stored first; the adapter derives the 25 pointers and the owner | — |
| `func_801104F4` (1EE9AB0, 6 lines) | `free_dynamic_camera` (F2) | in: `free_camera` | — | `switch_mode`, `release_collision`, `heap_free` | the exit hook of the current mode | — | — | — | — | — |
| `func_80110528` (1EE9AB0, 11 lines) | `look_at_focus` (F3) | in: `set_profile` | — | `blocked_long`, `escape_behind`, `focus`, `rotation_from`, `set_rotation` | — | — | — | — | D: no return value | — |
| `func_80110588` (1EE9AB0, 36 lines) | `update_dynamic_camera` (F4) | actors::player::party::duo 1; in: `update_camera` | velocity, pose; globals D_801247A0 | `set_enabled`, `remember_position`, `update_target`, `update_pitch`, `update_yaw`, `update_distance`, `update_roll`, `update_c_button`, `update_probes`, `func_800EFD24`, `func_800EE7F8`, `_ncba1p_entrypoint_3`, `apply_sway`, `set_camera_pose`, `_ncbawaypoint_entrypoint_1` | the component updates and the mode's update hook; the leaves | — | — | — | — | — |
| `func_801106A0` (1EE9AB0, 8 lines) | `mode` (F27) | subsystems::camera::modes::spline 1; subsystems::camera::player_camera 1; in: `reset_from_camera` | — | — | — | — | — | — | — | — |
| `func_801106A8` (1EE9AB0, 27 lines) | `switch_mode` (F5) | subsystems::camera::modes::spline 1; subsystems::camera::player_camera 1; in: `set_dynamic_mode`, `free_dynamic_camera`, `reset_from_camera` | globals D_801247A0 | — | — | — | — | O5: any `i32` (leaves, `player_control` literals); outside 0..26 panics V6 | — | — |
| `func_80110720` (1EE9AB0, 13 lines) | `set_active` (F27) | subsystems::camera::player_camera 2; in: `create_dynamic_camera` | — | — | — | the caller's word as a byte (O1 kept) | — | — | — | — |
| `func_80110728` (1EE9AB0, 5 lines) | `set_first_person` (F27) | subsystems::camera::modes::first_person 1 | — | — | — | — | — | — | — | — |
| `func_80110730` (1EE9AB0, 11 lines) | `set_frozen` (F6) | actors::player::states::first_person::camera 2 | — | `release_collision`, `set_up_collision` | — | — | — | — | — | — |
| `func_80110770` (1EE9AB0, 4 lines) | `set_position` (F27) | subsystems::camera::modes::spline 1; subsystems::camera::player_camera 1; in: `copy_camera`, `reset_from_camera`, `follow`, `check_overshoot` … | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80110790` (1EE9AB0, 4 lines) | `set_rotation` (F27) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::dive 1; +17 modules; in: `copy_camera`, `look_at_focus`, `reset_from_camera` | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_801107B0` (1EE9AB0, 4 lines) | `player_position` (F7) | subsystems::camera::modes::spiral 1; subsystems::camera::modes::spline 1; in: `limit_by_slope`, `set_sway_reference` | — | `func_800F5A00` | the calls out (C3) | — | — | — | D: K&R out-pointer | — |
| `func_801107D0` (1EE9AB0, 4 lines) | `player_facing` (F7) | none (no caller in the game) | — | `func_800F5B38` | the calls out (C3) | — | — | — | D: K&R out-pointer | — |
| `func_801107F0` (1EE9AB0, 4 lines) | `position` (F27) | subsystems::camera::modes::pan 2; subsystems::camera::modes::spline 2; subsystems::camera::modes::string 2; subsystems::camera::modes::bee 1; +19 modules; in: `update_region_tracker`, `report_distance`, `turn_by`, `remember_start` … | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80110818` (1EE9AB0, 4 lines) | `rotation` (F27) | actors::player::movement::flight 1; subsystems::camera::modes::first_person 1; subsystems::camera::modes::submarine 1; subsystems::camera::modes::swim 1; +1 modules | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80110840` (1EE9AB0, 4 lines) | `player` (F27) | subsystems::camera::modes::first_person 2; subsystems::camera::modes::suck 2; bt_render::effects 1; subsystems::camera::modes::bee 1; +8 modules; in: `report_distance`, `notify_player_record`, `set_spring`, `set_profile` … | — | — | — | — | — | — | — | — |
| `func_80110848` (1EE9AB0, 6 lines) | `pose` (F27) | subsystems::camera::player_camera 1 | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80110888` (1EE9AB0, 4 lines) | `first_person` (F27) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_80110890` (1EE9AB0, 4 lines) | `frozen` (F27) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_80110898` (1EE9AB0, 5 lines) | `owner` (F27) | in: `follow`, `follow_with_collision`, `follow_flat_with_collision`, `update_target` … | — | — | — | — | — | — | — | — |
| `func_801108A0` (1EE9AB0, 15 lines) | `reset_from_camera` (F8) | subsystems::camera::player_camera 1; subsystems::camera::pod 1; in: `apply_camera_volume`, `start_camera`, `place_behind` | — | `camera_pose`, `set_position`, `set_rotation`, `reset_spring`, `mode`, `switch_mode`, `_ncba1p_entrypoint_1`, `reset_target` | the calls out (C3) | — | — | — | — | — |
| `func_80110928` (1EE9AB0, 9 lines) | `reset_from_player` (F9) | subsystems::camera::player_camera 1; subsystems::camera::pod 1; in: `start_camera` | — | `func_800F5B38`, `place_behind`, `func_800136E4` | the calls out (C3) | — | — | — | — | the C's `yaw` local is the facing's second word in the oracle build (not undefined) |
| `func_80110970` (1EE9AB0, 15 lines) | `place_behind` (F10) | in: `start_camera`, `reset_from_player` | — | `func_800F5A00`, `func_800EFA4C`, `set_camera_pose`, `func_800CA3A4`, `view`, `reset_from_camera` | the calls out (C3) | — | — | modes 2, 8, 17, 19 act; others nothing | — | — |
| `func_80110A24` (1EE9AB0, 8 lines) | `rotation_from_focus_to` (F28) | in: `start_camera` | — | `focus`, `func_800A516C` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_80110A68` (1EE9AB0, 8 lines) | `rotation_from` (F28) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::dive 1; +16 modules; in: `look_at_focus` | — | `func_800A516C` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_80110A9C` (1EE9AB0, 19 lines) | `distance_to_player` (F11) | none (no caller in the game) | — | `func_800F6BE4`, `func_800F6438`, `func_800F6640`, `func_800F6690`, `target_sphere`, `func_800EFB24` | the calls out (C3) | — | — | — | O6: written only on success → `Option` | — |
| `func_80110B68` (1EE9AB0, 20 lines) | `set_player_control` (F12) | in: `set_mode` | — | `func_800F6BE4`, `func_800F7B9C`, `func_80093700`, `func_800F53D0` | the calls out (C3) | — | — | — | — | — |
| `func_80110BF0` (1EE9AB0, 8 lines) | `enter_first_person` (F13) | actors::player::abilities::first_person 1; actors::player::states::rest 1; in: `enter_first_person` | — | `_ncba1p_entrypoint_5`, `_ncba1p_entrypoint_6`, `_ncba1p_entrypoint_7` | the calls out (C3) | — | — | — | — | — |
| `func_80110C2C` (1EE9AB0, 13 lines) | `leave_first_person` (F13) | actors::player::abilities::first_person 1; actors::player::states::rest 1; in: `leave_first_person` | — | `_ncba1p_entrypoint_10`, `_ncba1p_entrypoint_13`, `_ncba1p_entrypoint_5` | the calls out (C3) | — | — | — | — | — |
| `func_80110C88` (1EE9AB0, 4 lines) | `set_default_distances` (F14) | in: `create_dynamic_camera` | — | `set_distances` | — | — | — | — | — | — |
| `func_80110CC0` (1EE9AB0, 5 lines) | `set_distances` (F14) | in: `apply_zoom`, `set_default_distances` | — | `set`, `set_band_from` | — | — | — | — | — | — |
| `func_80110D08` (1EE9AB0, 4 lines) | `set_slope_suppressed` (F30) | in: `set_slope_suppressed` | — | `set_slope_suppressed` | — | — | — | — | D: K&R pass-through | — |
| `func_80110D28` (1EE9AB0, 5 lines) | `set_sway_amount` (F30) | in: `apply_camera_volume` | — | `set_amount` | — | — | — | — | — | — |
| `func_80110D58` (1EE9AB0, 6 lines) | `set_roll_factor` (F30) | in: `apply_camera_volume` | — | `set_factor` | — | — | — | — | — | — |
| `func_80110D80` (1EE9AB0, 4 lines) | `set_avoidance_disabled` (F30) | in: `apply_camera_volume` | — | `set_disabled` | — | — | — | — | D: K&R pass-through | — |
| `func_80110DA0` (1EE9AB0, 4 lines) | `distance_height` (F30) | none (no caller in the game) | — | `height` | — | — | — | — | D: K&R pass-through | — |
| `func_80110DC0` (1EE9AB0, 4 lines) | `distance_near` (F30) | none (no caller in the game) | — | `near` | — | — | — | — | D: K&R pass-through | — |
| `func_80110DE0` (1EE9AB0, 4 lines) | `distance_far` (F30) | none (no caller in the game) | — | `far` | — | — | — | — | D: K&R pass-through | — |
| `func_80110E00` (1EE9AB0, 26 lines) | `c_button_turn` (F15) | in: `c_button_turn_if_allowed` | globals D_801247A0 | `press`, `request_pitch`, `func_800F5AE0`, `high`, `request_yaw`, `player_back_yaw`, `turn_by` | the calls out (C3) | the flags halfword (ROM, Q-4b3-1) | — | — | D: the action passes through to the C-button's press | — |
| `func_80110EFC` (1EE9AB0, 11 lines) | `c_button_turn_if_allowed` (F16) | in: `c_button_input` | globals D_801247A0 | `c_button_turn` | — | — | — | — | D: K&R, both arguments pass through | — |
| `func_80110F44` (1EE9AB0, 17 lines) | `report_distance` (F17) | subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::jiggy_jig 1; subsystems::camera::modes::ledge 1; +7 modules; in: `apply_camera_volume` | — | `focus`, `position`, `func_800EFB24`, `func_800F53D0`, `player`, `set_zoom_from_distance`, `func_800EEFFC`, `_ncbastring_entrypoint_4` | the calls out (C3) | — | — | — | — | — |
| `func_80110FCC` (1EE9AB0, 14 lines) | dropped (D-20: the defrag; nothing to port) | in: `func_80110068` | — | `defrag`, `func_80110280` | the calls out (C3) | — | — | — | — | — |
| `func_80111018` (1EE9AB0, 7 lines) | `copy_components` (F18) | in: `copy_camera` | globals D_80137372 | `release_collision`, `rare_memcpy`, `set_up_collision`, `_ncba1p_entrypoint_1` | the calls out (C3) | — | — | — | the byte copy is the components' clone | — |
| `func_8011106C` (1EE9AB0, 4 lines) | `velocity` (F27) | in: `follow_with_collision`, `follow_flat_with_collision` | — | `func_800EE7F8` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_80111094` (1EE9AB0, 5 lines) | `next_position` (F27) | subsystems::camera::deflect 2 | — | `func_800EE780` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_801110C4` (1EE9AB0, 4 lines) | `set_velocity_towards` (F27) | subsystems::camera::deflect 2 | — | `func_800EFB24` | the calls out (C3) | — | — | — | — | — |
| `func_801110EC` (1EE9AB0, 10 lines) | `set_target_words` (F19) | subsystems::camera::player_camera 1 | — | `_ncbatarget_entrypoint_5`, `_ncbatarget_entrypoint_4` | the calls out (C3) | — | — | — | — | — |
| `func_8011113C` (1EE9AB0, 5 lines) | `zero_8011113c` (F31) | none (no caller in the game) | — | — | — | — | — | — | — | returns 0 |
| `func_80111144` (1EE9AB0, 6 lines) | `zero_80111144` (F31) | none (no caller in the game) | — | — | — | — | — | — | — | returns 0 |
| `func_8011114C` (1EE9AB0, 6 lines) | `zero_8011114c` (F31) | none (no caller in the game) | — | — | — | — | — | — | — | returns 0 |
| `func_80111154` (1EE9AB0, 5 lines) | `request_yaw` (F29) | in: `c_button_turn` | — | `request_yaw`, `func_800136E4` | the calls out (C3) | — | — | — | — | — |
| `func_80111198` (1EE9AB0, 5 lines) | `request_pitch` (F29) | in: `c_button_turn` | — | `request_pitch`, `func_800136E4` | the calls out (C3) | — | — | — | — | — |
| `func_801111D0` (1EE9AB0, 22 lines) | `turn_by` (F20) | in: `c_button_turn` | globals D_80126540 | `position`, `target_sphere`, `func_800EFB24`, `func_800F1EA4`, `func_800136E4`, `request_kind`, `func_800EF934`, `func_800EF04C`, `path_is_free`, `request_yaw` | the calls out (C3) | — | — | — | — | — |
| `func_801112B0` (1EE9AB0, 11 lines) | `player_back_yaw` (F21) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::fly 1; subsystems::camera::modes::glide 1; +1 modules; in: `c_button_turn` | — | `func_800F53D0`, `func_80092BC4`, `func_80092BD0`, `func_800F5F24` | the calls out (C3) | — | — | — | — | — |
| `func_80111310` (1EE9AB0, 4 lines) | `notify_player_record` (F22) | subsystems::camera::modes::pivot 1 | — | `block_input`, `func_800F53D0`, `player` | the calls out (C3) | — | — | — | D: K&R pass-through | — |
| `func_80111340` (1EE9AB0, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80111348` (1EE9AB0, 7 lines) | `reset_spring` (F23) | in: `create_dynamic_camera`, `reset_from_camera` | — | `clear_vectors`, `set_limits`, `set_spring`, `set_profile` | — | — | — | — | — | — |
| `func_801113B8` (1EE9AB0, 7 lines) | `clear_vectors` (F32) | in: `reset_spring`, `escape_sweep` | — | `func_800EFD24` | the calls out (C3) | — | — | — | — | — |
| `func_80111410` (1EE9AB0, 26 lines) | `approach_linearly` (F35) | subsystems::camera::modes::first_person 1 | — | `func_80013728`, `func_800D8FF8`, `func_800F212C` | the calls out (C3) | — | — | — | — | — |
| `func_80111590` (1EE9AB0, 7 lines) | `set_limits` (F33) | actors::player::states::first_person::camera 1; subsystems::camera::modes::first_person 1; subsystems::camera::modes::fly 1; subsystems::camera::modes::glide 1; in: `reset_spring` | — | — | — | — | — | — | — | — |
| `func_80111680` (1EE9AB0, 78 lines) | `spring_step` (F39) | in: `spring_towards` | — | `func_800EEAD4`, `func_800EE7F8`, `func_800EFD24`, `func_800EFB24`, `func_800EEEA8`, `func_800EFA4C`, `func_800EE97C`, `func_800EF2A0`, `func_800EEAA4`, `func_800D8FEC`, `func_800EF334`, `func_800EF174`, `func_800EE780`, `func_801115C8`, `func_800EEF94` | the calls out (C3) | front plane uses the side normal (G, existing DEVIATIONS row) | — | — | — | the two unused sums |
| `func_80111A38` (1EE9AB0, 10 lines) | `spring_towards` (F25) | in: `follow`, `follow_with_collision` | — | `target_sphere`, `spring_step` | — | — | — | — | — | — |
| `func_80111A98` (1EE9AB0, 4 lines) | `remember_start` (F34) | in: `follow`, `follow_with_collision`, `follow_flat_with_collision` | — | `position` | — | — | — | — | — | — |
| `func_80111ABC` (1EE9AB0, 4 lines) | `remember_target` (F34) | in: `follow`, `follow_with_collision`, `follow_flat_with_collision` | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80111AE0` (1EE9AB0, 18 lines) | `follow` (F26) | subsystems::camera::modes::dolly 1; subsystems::camera::modes::fixed_position 1 | — | `owner`, `position`, `updating_now`, `func_800EFD24`, `place_directly`, `set_position`, `remember_start`, `remember_target`, `spring_towards` | the calls out (C3) | — | — | — | — | — |
| `func_80111B8C` (1EE9AB0, 13 lines) | `set_spring` (F24) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::dolly 1; +13 modules; in: `reset_spring` | — | `func_800F53E4`, `player`, `func_800A3048` | the calls out (C3) | — | — | — | — | — |
| `func_80111C04` (1EE9AB0, 21 lines) | `check_overshoot` (F38) | in: `follow_with_collision`, `follow_flat_with_collision` | — | `position`, `func_800EFB24`, `func_800EF2A0`, `func_800EEAA4`, `set_position` | the calls out (C3) | — | — | — | — | — |
| `func_80111CC8` (1EE9AB0, 26 lines) | `follow_with_collision` (F26) | subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::fly 1; subsystems::camera::modes::glide 1; +7 modules | — | `owner`, `position`, `updating_now`, `func_800EFD24`, `place_directly`, `set_position`, `remember_start`, `remember_target`, `spring_towards`, `velocity`, `func_800EF04C`, `resolve_frame`, `check_overshoot` | the calls out (C3) | — | — | — | — | — |
| `func_80111DB0` (1EE9AB0, 22 lines) | `approach_by_profile` (F36) | in: `approach_flat_and_height` | — | `func_800EFB24`, `func_800EEF94`, `func_800FF060`, `func_800D8FF8`, `func_800EF174` | the calls out (C3) | — | — | — | — | — |
| `func_80111F70` (1EE9AB0, 11 lines) | `approach_flat_and_height` (F37) | in: `follow_flat_with_collision`, `update_target` | — | `approach_by_profile`, `func_80111E88` | the calls out (C3) | — | — | — | — | — |
| `func_80111FD4` (1EE9AB0, 30 lines) | `follow_flat_with_collision` (F26) | subsystems::camera::modes::bee 1; subsystems::camera::modes::dive 1; subsystems::camera::modes::pan 1; subsystems::camera::modes::pivot 1; +2 modules | — | `owner`, `position`, `updating_now`, `place_directly`, `set_position`, `remember_start`, `remember_target`, `approach_flat_and_height`, `velocity`, `func_800EF04C`, `resolve_frame`, `check_overshoot` | the calls out (C3) | — | — | — | — | — |
| `func_801120CC` (1EE9AB0, 15 lines) | `set_profile` (F24) | subsystems::camera::modes::dive 2; subsystems::camera::modes::bee 1; subsystems::camera::modes::pan 1; subsystems::camera::modes::pivot 1; +2 modules; in: `reset_spring` | — | `func_800F53E4`, `player`, `func_800A3048` | the calls out (C3) | — | — | — | — | — |

## 3. State

`DynamicCamera` (T4) is `Camera::dynamic: Option<Box<DynamicCamera>>`
(unit `controller`). Its components are typed fields (D-20, ARCHITECTURE
§4.4): the nine the core implements (seven in `components`, `collision`, and the
spring here) and the 16 of 4d's leaves (L1's types, P4-06: Q-4dL1-43; was `LeafComponent`, 4d's types when
its L1 plan is written). The mode table's flags are ROM content in
`Cameras::mode_flags` (T3, Q-4b3-1).

## 4. Types

- T1 `DynamicMode(i32)` [O2 newtype: 27 rows; written by leaves with their
  callers' words; `row()` panics outside 0 to 26, V6].
- T2 `ModeHook` (enter, update, leave: the table's three function columns).
- T3 `ModeFlags`, `ModeFlagRow`.
- T4 `DynamicCamera` (no `Default`: `PlayerSlot` has none; built by
  `create_dynamic_camera`).
- T5 `Spring` (0x8C bytes, every byte named; +0x10 and +0x44 `unknown_`,
  Q-4b3-10).

## 5. Functions

F1 to F39. The dispatch: `switch_mode` (F5) runs the old row's leave hook,
then the new row's enter hook, then stores the mode (the original's
order, O7: a hook that reads the mode sees the old one), each hook through
`CameraWorld::run_camera_mode(camera, mode, hook)`; `update_dynamic_camera`
(F4) runs the row's update hook after the component updates, in the
original's order.
Row 5's update is `look_at_focus` (F3), the root's own function.

**O6/O7 exceptions of the unit.**
- O6: `player_position`, `player_facing` (F7) and `distance_to_player`
  (F11, `None` when the out-pointer is not written) return values; no
  exception.
- O7: C4 (`create_dynamic_camera` stores the box in the camera before the
  set-ups run; the original stores the pointer after, and the set-ups get
  the block's pointer as their argument); C8 (`follow_flat_with_collision`
  reads the spring from a copy and writes its two speeds after
  `approach_flat_and_height`; the original passes pointers into the block,
  and nothing else is written between).

## 6. The cut

One TU part. The spring (component 13) has no TU of its own and stays
here. `func_801101C0` (the component sizes and offsets), `func_80110280`
(the layout) and `func_80110FCC` (defrag) are dropped (D-20: the layout is
the adapter's).

## 7. Idioms

- The forwards to the components (F30) are methods that take the
  component field; the original's K&R calls pass the dynamic camera
  through [D].
- `spring_step` (F39, 78 lines) gets helpers (C7): the snap, the two
  planes when the target rests, one sub-step of the integration with the
  plane crossing.
- F31: three functions that return 0, no caller in the game (decomp
  `dd255b2`); kept for the mapping.

## 8. Names

`DynamicCamera`, `DynamicMode`, `ModeHook`, `ModeFlags`, `Spring`;
`look_at_focus`, `switch_mode`, `place_behind`, `reset_from_camera`,
`reset_from_player`, `follow`, `follow_with_collision`,
`follow_flat_with_collision`, `spring_towards`, `spring_step`,
`check_overshoot`.

## 9. For the specification and the adapter

- The adapter maps the dynamic camera's pointer to the slot's `CameraRef`
  (C2) and the component pointers (+0x00 to +0x60) to the fields; the
  size table `D_80124950` is the adapter's layout.
- `spring_step`'s front plane: the existing DEVIATIONS row (category G,
  reproduced).
- Snapshot kind: `snapshot`.

## 10. Considered and rejected

- 27 `CameraWorld` methods per hook column: rejected for `run_camera_mode`
  (§0.4).
- `DynamicMode` as an enum: rejected, the leaves store their callers'
  words; an enum would narrow the domain (O5).
- Components as a `Vec` of trait objects: rejected (typed fields, D-20).

## 11. Open questions

Of §0.7: Q-4b3-1 (flags), Q-4b3-6 (the mode's domain), Q-4b3-10 (spring
bytes), Q-4b3-12 (`first_person_state`), Q-4b3-18 (R-hook).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Oracle build: `func_80110928`'s yaw is the facing's second word.
- Not checked: the leaves' hooks (4d's L1 plan is not written).

## Declarations (`src/dynamic.rs`)

```rust
//! `subsystems::camera`, unit `dynamic` (plan `dynamic.md`): the dynamic
//! camera (`core2/1EE9AB0.c`): its header, the table of its modes, its
//! update, and its spring (component 13). Port file:
//! `subsystems/camera/dynamic.rs` and `dynamic/spring.rs`.

use crate::camera::{CameraRef, CameraState, CameraWorld};
use crate::collision::CameraCollision;
use crate::components::{CButtonTurn, Distance, Pitch, Roll, Sway, Target, Yaw};
use crate::standins::*;
use bt_core::math::vec3::Vec3;

// =================================================================== types

/// T1 [fixed]. The dynamic camera's mode (`s32` at +0x6C), the row of the
/// mode table `D_801247A0` [O2: a newtype; the value is stored and handed
/// to the leaves, and code tests it against literals]. Rows without a hook
/// keep their number; the names are the leaves' (4d).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DynamicMode(pub i32);

impl DynamicMode {
    pub const NONE: Self = Self(0);
    pub const SWIM: Self = Self(2);
    pub const FLY: Self = Self(3);
    pub const DIVE: Self = Self(4);
    /// The root's own row: only an update (`look_at_focus`).
    pub const LOOK_AT_FOCUS: Self = Self(5);
    pub const FIXED_POSITION: Self = Self(6);
    pub const PAN: Self = Self(8);
    pub const DIE: Self = Self(10);
    pub const CLIMB: Self = Self(12);
    pub const DOLLY: Self = Self(13);
    pub const SPLINE: Self = Self(14);
    /// No hooks; the string leaf is run for it (`report_distance`).
    pub const STRING: Self = Self(17);
    pub const SPIRAL: Self = Self(18);
    pub const PIVOT: Self = Self(19);
    pub const TARGET: Self = Self(20);
    pub const LEDGE: Self = Self(21);
    pub const BEE: Self = Self(22);
    pub const GLIDE: Self = Self(23);
    pub const SUB: Self = Self(24);
    pub const SUCK: Self = Self(25);
    pub const KAZOOIE_TORPEDO: Self = Self(26);
    /// The table's rows.
    pub const COUNT: usize = 27;

    /// The row index. A mode outside 0 to 26 reads beside the table: panic
    /// "dynamic camera mode out of range" (DEVIATIONS row V6).
    pub fn row(self) -> usize { todo!() }
}

/// T2 [fixed]. Which of a row's three hooks runs [the table's columns 0, 1,
/// 2; R-hook: the hooks are code, `CameraWorld::run_camera_mode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeHook {
    Enter,
    Update,
    Exit,
}

/// T3 [fixed]. ROM content: the two halfwords of each row of `D_801247A0`
/// (+0xC: the C-button turn is allowed; +0xE: how the turn resets),
/// loaded by `bt_game` (R-1.10, Q-4b3-1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeFlags {
    pub rows: Vec<ModeFlagRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeFlagRow {
    /// +0xC [O1: only tested; kept as the halfword, ROM content].
    pub turnable: i16,
    /// +0xE: 1 resets the pitch to the player's, 2 to the pitch component's
    /// default; other values reset nothing [O2: the raw halfword].
    pub reset: i16,
}

/// T4 [fixed]. The dynamic camera (`heap_alloc` by `func_80110424`, size the
/// header plus the 25 components, padded) [D-20, ARCHITECTURE §4.4: typed
/// components; the component pointers of +0x00 to +0x60 and the size table
/// `D_80124950` are the adapter's layout].
#[derive(Debug)]
pub struct DynamicCamera {
    // -- the header
    /// +0x64: the camera that owns it [the adapter derives the pointer from
    /// the slot; `owner()` returns it].
    pub owner: CameraRef,
    /// +0x68.
    pub player: PlayerSlot,
    /// +0x6C.
    pub mode: DynamicMode,
    /// +0x70 [O1: written with the caller's word truncated to a byte by
    /// `set_active` (the player camera's entry point 3 passes its caller's
    /// value); kept, predicate `is_active`].
    pub active: u8,
    /// +0x71 [O1: returned as the byte by `first_person()`].
    pub first_person: u8,
    /// +0x72 [O1: returned as the byte by `frozen()`].
    pub frozen: u8,
    /// +0x74, +0x80, +0x8C.
    pub position: Vec3,
    pub rotation: Vec3,
    pub velocity: Vec3,
    // -- the 25 components, in the order of the size table; the sixteen
    // leaf components have L1's types (R-field, P4-06: Q-4dL1-43; the
    // size functions are dropped, D-20)
    /// 0 (`nc/ba/1p`, 4d).
    pub first_person_view: FirstPersonView,
    /// 1 (`1EEF790`).
    pub sway: Sway,
    /// 2 (`1EEE680`).
    pub c_button: CButtonTurn,
    /// 3, 4 (4d).
    pub climb: ReservedWord,
    pub die: DeathCamera,
    /// 5 (`1EEEC40`).
    pub distance: Distance,
    /// 6 to 9 (4d).
    pub dive: DiveCamera,
    pub dolly: DollyCamera,
    pub fixed_position: FixedPositionCamera,
    pub fly: ReservedWord,
    /// 10 (`1EEC780`).
    pub collision: CameraCollision,
    /// 11 (4d).
    pub jig: JigCamera,
    /// 12 (`1EEBA50`).
    pub target: Target,
    /// 13 (this unit).
    pub spring: Spring,
    /// 14 (4d).
    pub pan: PanCamera,
    /// 15 (`1EEEF00`).
    pub pitch: Pitch,
    /// 16 to 18 (4d).
    pub pivot: ReservedWord,
    pub spline: SplineCamera,
    pub spiral: SpiralCamera,
    /// 19 (`1EEBEA0`).
    pub roll: Roll,
    /// 20 to 23 (4d).
    pub string: StringCamera,
    pub swim: ReservedWord,
    pub target_mode: TargetModeCamera,
    pub waypoint: WaypointList,
    /// 24 (`1EEC090`).
    pub yaw: Yaw,
}

/// T5 [fixed]. Component 13, the spring (0x8C bytes, `func_80111340` its
/// size) [L1: every byte this unit touches is named].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    /// +0x00 to +0x0C: four limits (`set_limits`); +0x08 and +0x0C are the
    /// speeds of `approach_linearly`.
    pub limits: [f32; 4],
    /// +0x10: cleared by `clear_vectors` only (Q-4b3-10: no reader here).
    pub unknown_10: Vec3,
    /// +0x24: the velocity.
    pub velocity: Vec3,
    /// +0x30, +0x34.
    pub stiffness: f32,
    pub damping: f32,
    /// +0x38: the target of the last step.
    pub last_target: Vec3,
    /// +0x44: cleared by `clear_vectors` only (Q-4b3-10).
    pub unknown_44: Vec3,
    /// +0x50: the position after the move (`check_overshoot`).
    pub moved_position: Vec3,
    /// +0x5C: the position at the frame's start.
    pub start_position: Vec3,
    /// +0x68: the frame's target.
    pub target: Vec3,
    /// +0x74: the last direction product; negative or a reversal places the
    /// camera back.
    pub last_dot: f32,
    /// +0x78: the flat speed of the profile.
    pub speed: f32,
    /// +0x7C to +0x84: the profile (`set_profile`, scaled by the character).
    pub profile: [f32; 3],
    /// +0x88: the height's velocity.
    pub height_velocity: f32,
}

// `func_801101C0` (the component sizes into `D_80137340`, the block's size
// into `D_80137372`), `func_80110280` (the 25 component pointers) and
// `func_80110FCC` (the defrag) are dropped: typed components (ARCHITECTURE
// §4.4, D-20); the adapter derives the layout from the size functions.

// =================================================================== world functions

/// F1 [fixed]. Creates the dynamic camera of `camera` for `player`: a cleared
/// camera, active, the camera's pose, then the set-ups in the original's
/// order (the first-person leaf, the target, the spline leaf, the collision,
/// the spring, the sway, the target's range, the distances), mode `NONE`, not
/// frozen, not first person, no velocity. [C4: stored in the camera first.]
#[doc(alias = "func_80110424")]
pub fn create_dynamic_camera<W: CameraState + CameraWorld + PlayerWorld + ViewWorld + ClockWorld>(world: &mut W, camera: CameraRef, player: PlayerSlot) { todo!() }

/// F2 [fixed]. Frees it: `switch_mode(NONE)`, the collision's release, the
/// drop.
#[doc(alias = "func_801104F4")]
pub fn free_dynamic_camera<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F3 [fixed]. The update of mode 5: the target's pending end, then the
/// rotation from the focus. [D: no return value; `$v0` unused by the table's
/// caller.]
#[doc(alias = "func_80110528")]
pub fn look_at_focus<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F4 [fixed]. A frame (only when active): the sway's start; unless frozen
/// the eight component updates in the original's order and the mode's
/// update hook; the velocity cleared; the first-person leaf's override of
/// the pose; the roll; the pose into the view (`controller::set_camera_pose`);
/// the waypoint leaf when its component's first word is set.
#[doc(alias = "func_80110588")]
pub fn update_dynamic_camera<W: CameraState + CameraWorld + ViewWorld + PlayerWorld + CollisionWorld + ClockWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F5 [fixed]. Changes the mode: nothing if it is the current one; the old
/// row's exit hook, the new row's enter hook, the store. [Callers: the player
/// camera's entry point 2, the spline leaf, `player_control`, the free, the
/// reset; O5: any `i32`, Q-4b3-6.]
#[doc(alias = "func_801106A8")]
pub fn switch_mode<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef, mode: DynamicMode) { todo!() }

/// F6 [fixed]. Freezes or thaws: the store, the collision's release, and its
/// set-up again when thawed.
#[doc(alias = "func_80110730")]
pub fn set_frozen<W: CameraState>(world: &mut W, camera: CameraRef, frozen: u8) { todo!() }

/// F7 [fixed]. The player's position, the player's facing [D: K&R, the
/// out-pointer passes through; O6: returned].
#[doc(alias = "func_801107B0")]
pub fn player_position<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }
#[doc(alias = "func_801107D0")]
pub fn player_facing<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }

/// F8 [fixed]. Re-seats it from the camera's view: the pose, the spring's
/// reset, the mode left (`switch_mode(NONE)`) and entered again, the
/// first-person leaf's and the target's set-up.
#[doc(alias = "func_801108A0")]
pub fn reset_from_camera<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F9 [fixed]. Places it behind the player: the player's facing's yaw plus
/// 180, normalised (`place_behind`). [The C's `yaw` is not an undefined
/// local: the oracle build reads the facing's second word.]
#[doc(alias = "func_80110928")]
pub fn reset_from_player<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F10 [fixed]. In the modes 2, 8, 17, 19 only: the view at the player's
/// position 100 up, turned to `yaw`, advanced 300 backwards, then
/// `reset_from_camera`.
#[doc(alias = "func_80110970")]
pub fn place_behind<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(world: &mut W, camera: CameraRef, yaw: f32) { todo!() }

/// F11 [fixed]. The distance from `point` to the player's target sphere
/// (`Target::sphere`), `None` (the original's 0) when the player is not in
/// use, present, visible and drawn [O6: the out-pointer is written only
/// with 1].
#[doc(alias = "func_80110A9C")]
pub fn distance_to_player<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera, point: &Vec3) -> Option<f32> { todo!() }

/// F12 [fixed]. Hands the player's control to the camera or back: when the
/// slot is in use, the interrupt (0x6C on, 0x6B off) and the appearance's
/// switch.
#[doc(alias = "func_80110B68")]
pub fn set_player_control<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera, enable: bool) { todo!() }

/// F13 [fixed]. The first-person view's start and end (the first-person
/// leaf's entry points 5, 6, 7, and 10, 13, 5).
#[doc(alias = "func_80110BF0")]
pub fn enter_first_person<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80110C2C")]
pub fn leave_first_person<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F14 [fixed]. The distances: the defaults (code literals), or four values
/// to the distance and the pitch component.
#[doc(alias = "func_80110C88")]
pub fn set_default_distances<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80110CC0")]
pub fn set_distances<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, near: f32, far: f32, height: f32, pitch: f32) { todo!() }

/// F15 [fixed]. The C-button turns: 0 left 45, 1 right 45 (`turn_by`), 2 back
/// behind the player with the row's pitch reset (`ModeFlagRow::reset`);
/// returns the turn's result, 0 for other actions. The C-button component's
/// start first.
#[doc(alias = "func_80110E00")]
pub fn c_button_turn<W: CameraState + PlayerWorld + CollisionWorld>(world: &mut W, camera: CameraRef, action: i32) -> i32 { todo!() }

/// F16 [fixed]. `c_button_turn` when the row allows it, else 0 [D: K&R, both
/// arguments pass through].
#[doc(alias = "func_80110EFC")]
pub fn c_button_turn_if_allowed<W: CameraState + PlayerWorld + CollisionWorld>(world: &mut W, camera: CameraRef, action: i32) -> i32 { todo!() }

/// F17 [fixed]. Hands the focus's distance to the player's record
/// (`player_control::set_camera_distance`), and runs the string leaf's entry
/// point 4 in mode 17.
#[doc(alias = "func_80110F44")]
pub fn report_distance<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F18 [fixed]. Copies the 25 components from another dynamic camera (the
/// collision's release before, its set-up and the first-person leaf's
/// set-up after) [the copy of the bytes after the header: the components'
/// `Clone`].
#[doc(alias = "func_80111018")]
pub fn copy_components<W: CameraState + CameraWorld>(world: &mut W, to: CameraRef, from: CameraRef) { todo!() }

/// F19 [fixed]. The target mode's point and blend in mode 20 (entry points
/// 5 and 4, L1's `target::set_point`, `set_blend`; typed, P4-06:
/// Q-4dL1-40); `false` in the other modes.
#[doc(alias = "func_801110EC")]
pub fn set_target_words<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef, point: &Vec3, blend: f32) -> bool { todo!() }

/// F20 [fixed]. Turns by `angle` around the target: unless the collision is
/// in its free state, a probe from the position to the turned point; `false`
/// if blocked; else the yaw's request (45, kinds 1 and 2).
#[doc(alias = "func_801111D0")]
pub fn turn_by<W: CameraState + CollisionWorld>(world: &mut W, camera: CameraRef, angle: f32) -> bool { todo!() }

/// F21 [fixed]. The yaw behind the player: the appearance's heading minus
/// 180 when it has one, else the player's yaw.
#[doc(alias = "func_801112B0")]
pub fn player_back_yaw<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> f32 { todo!() }

/// F22 [fixed]. `player_control::func_800A509C` for the player's record [D:
/// K&R, the dynamic camera passes through to `player()`].
#[doc(alias = "func_80111310")]
pub fn notify_player_record<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F23 [fixed]. The spring's reset: the vectors, the limits, the stiffness
/// and damping, the profile (code literals; scaled by the character).
#[doc(alias = "func_80111348")]
pub fn reset_spring<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F24 [fixed]. The stiffness and damping times the character's camera scale
/// (1 without a character); the profile likewise.
#[doc(alias = "func_80111B8C")]
pub fn set_spring<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, stiffness: f32, damping: f32) { todo!() }
#[doc(alias = "func_801120CC")]
pub fn set_profile<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, first: f32, second: f32, third: f32) { todo!() }

/// F25 [fixed]. The spring towards `target` from `position`, around the
/// target sphere's centre.
#[doc(alias = "func_80111A38")]
pub fn spring_towards<W: CameraState + ClockWorld>(world: &mut W, camera: CameraRef, target: &Vec3, position: &mut Vec3) { todo!() }

/// F26 [fixed]. The follows of a frame: while the camera updates now, a
/// direct placement (`CameraCollision::place_directly`); else the spring
/// (AE0), the spring and the velocity with the collision's probe (CC8,
/// `true` when the collision moved it), the flat profile and the height's
/// spring with the probe (FD4).
#[doc(alias = "func_80111AE0")]
pub fn follow<W: CameraState + ClockWorld + CollisionWorld>(world: &mut W, camera: CameraRef, target: &Vec3) { todo!() }
#[doc(alias = "func_80111CC8")]
pub fn follow_with_collision<W: CameraState + ClockWorld + CollisionWorld>(world: &mut W, camera: CameraRef, target: &Vec3) -> bool { todo!() }
#[doc(alias = "func_80111FD4")]
pub fn follow_flat_with_collision<W: CameraState + ClockWorld + CollisionWorld>(world: &mut W, camera: CameraRef, target: &Vec3) -> bool { todo!() }

// =================================================================== state methods

impl DynamicCamera {
    /// F27 [fixed]. Accessors and stores of the header.
    #[doc(alias = "func_801106A0")]
    pub fn mode(&self) -> DynamicMode { todo!() }
    #[doc(alias = "func_80110720")]
    pub fn set_active(&mut self, active: u8) { todo!() }
    pub fn is_active(&self) -> bool { todo!() }
    #[doc(alias = "func_80110728")]
    pub fn set_first_person(&mut self, on: u8) { todo!() }
    #[doc(alias = "func_80110770")]
    pub fn set_position(&mut self, position: &Vec3) { todo!() }
    #[doc(alias = "func_80110790")]
    pub fn set_rotation(&mut self, rotation: &Vec3) { todo!() }
    #[doc(alias = "func_801107F0")]
    pub fn position(&self) -> Vec3 { todo!() }
    #[doc(alias = "func_80110818")]
    pub fn rotation(&self) -> Vec3 { todo!() }
    #[doc(alias = "func_80110840")]
    pub fn player(&self) -> PlayerSlot { todo!() }
    #[doc(alias = "func_80110848")]
    pub fn pose(&self) -> (Vec3, Vec3) { todo!() }
    #[doc(alias = "func_80110888")]
    pub fn first_person(&self) -> u8 { todo!() }
    #[doc(alias = "func_80110890")]
    pub fn frozen(&self) -> u8 { todo!() }
    #[doc(alias = "func_80110898")]
    pub fn owner(&self) -> CameraRef { todo!() }
    #[doc(alias = "func_8011106C")]
    pub fn velocity(&self) -> Vec3 { todo!() }
    /// The position plus the velocity.
    #[doc(alias = "func_80111094")]
    pub fn next_position(&self) -> Vec3 { todo!() }
    /// The velocity that moves the position to `target`.
    #[doc(alias = "func_801110C4")]
    pub fn set_velocity_towards(&mut self, target: &Vec3) { todo!() }

    /// F28 [fixed]. The rotation from the target's focus to `from` (yaw and
    /// pitch, roll 0); the rotation from `focus` to the position.
    #[doc(alias = "func_80110A24")]
    pub fn rotation_from_focus_to(&self, from: &Vec3) -> Vec3 { todo!() }
    #[doc(alias = "func_80110A68")]
    pub fn rotation_from(&self, focus: &Vec3) -> Vec3 { todo!() }

    /// F29 [fixed]. The yaw's and the pitch's requests (normalised, speed 75;
    /// the yaw with kinds 2 and 2); return 1.
    #[doc(alias = "func_80111154")]
    pub fn request_yaw(&mut self, yaw: f32) -> i32 { todo!() }
    #[doc(alias = "func_80111198")]
    pub fn request_pitch(&mut self, pitch: f32) -> i32 { todo!() }

    /// F30 [fixed]. One-line forwards to the components [D: K&R, the
    /// arguments pass through].
    #[doc(alias = "func_80110D08")]
    pub fn set_slope_suppressed(&mut self, value: i32) { todo!() }
    #[doc(alias = "func_80110D28")]
    pub fn set_sway_amount(&mut self, amount: f32) { todo!() }
    #[doc(alias = "func_80110D58")]
    pub fn set_roll_factor(&mut self, factor: f32) { todo!() }
    #[doc(alias = "func_80110D80")]
    pub fn set_avoidance_disabled(&mut self, value: i32) { todo!() }
    #[doc(alias = "func_80110DA0")]
    pub fn distance_height(&self) -> f32 { todo!() }
    #[doc(alias = "func_80110DC0")]
    pub fn distance_near(&self) -> f32 { todo!() }
    #[doc(alias = "func_80110DE0")]
    pub fn distance_far(&self) -> f32 { todo!() }
}

/// F31 [fixed]. Three functions that return 0. No caller in the game for
/// the ones the plan lists (decomp `dd255b2`).
#[doc(alias = "func_8011113C")]
pub fn zero_8011113c() -> i32 { todo!() }
#[doc(alias = "func_80111144")]
pub fn zero_80111144() -> i32 { todo!() }
#[doc(alias = "func_8011114C")]
pub fn zero_8011114c() -> i32 { todo!() }

impl Spring {
    /// F32 [fixed]. The four vectors cleared (+0x10, +0x24, +0x38, +0x44).
    #[doc(alias = "func_801113B8")]
    pub fn clear_vectors(&mut self) { todo!() }
    /// F33 [fixed]. The four limits.
    #[doc(alias = "func_80111590")]
    pub fn set_limits(&mut self, limits: [f32; 4]) { todo!() }
    /// F34 [fixed]. The frame's start position and target.
    #[doc(alias = "func_80111A98")]
    pub fn remember_start(&mut self, position: &Vec3) { todo!() }
    #[doc(alias = "func_80111ABC")]
    pub fn remember_target(&mut self, target: &Vec3) { todo!() }
    /// F35 [fixed]. Moves `position` towards `target` at the limits' speeds
    /// (x and y from the limits, z from `speed_z`), each axis no further
    /// than the difference, with the frame's time.
    #[doc(alias = "func_80111410")]
    pub fn approach_linearly(&self, target: &Vec3, position: &mut Vec3, speed_z: f32, delta: f32) { todo!() }
    /// F36 [fixed]. The flat approach by the profile (`motion_profile_step`),
    /// stopping at the target; `speed` cleared when it arrives.
    #[doc(alias = "func_80111DB0")]
    pub fn approach_by_profile(&self, target: &Vec3, position: &mut Vec3, speed: &mut f32, delta: f32) { todo!() }
}

/// F37 [fixed]. The flat approach (the height kept), then the height by the
/// damped spring (`damped_spring_step`) with the spring's stiffness and
/// damping. `speed` and `height_velocity` are the target component's
/// (`components::update_target`) or the spring's own (`follow_flat_with_collision`;
/// C8: the spring is read from a copy, its two fields written after).
#[doc(alias = "func_80111F70")]
pub fn approach_flat_and_height(spring: &Spring, target: &Vec3, position: &mut Vec3, speed: &mut f32, height_velocity: &mut f32, delta: f32) { todo!() }

/// F38 [fixed]. The overshoot check after the move: when the move reversed
/// the direction to the target (or the stored product is negative) the
/// position goes back to the frame's start; the product is stored.
#[doc(alias = "func_80111C04")]
pub fn check_overshoot(dynamic: &mut DynamicCamera) { todo!() }

/// F39 [fixed]. The spring's integration (78 lines; helpers C7): the
/// snap when close, the two planes when the target rests, `5 × frames`
/// steps of 1/300 with the crossing of a plane cutting the step and
/// removing the velocity's component; the front plane removes the component
/// along the side normal (category G, existing DEVIATIONS row); the target
/// remembered. [The two unused sums of the original are not ported.]
#[doc(alias = "func_80111680")]
pub fn spring_step(target: &Vec3, position: &mut Vec3, anchor: &Vec3, velocity: &mut Vec3, stiffness: f32, damping: f32, last_target: &mut Vec3, frames: u32) { todo!() }
```
