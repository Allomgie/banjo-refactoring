# Plan: the trot's other states and the wonderwing — `actors::player::states::{talon_trot, wonderwing}` (S2 unit 3; from `bs/btrot.c` `bsbtrot_entrypoint_28` to `_55`, `func_80802380`, `func_808025D8`, `func_808029D8`, `func_80802A4C`; `bs/bwhirl.c` in full; decomp dd255b2)

The group's progress note, cut and questions are in `crouch_cluster.md`
(U1); U2 (`talon_trot.md`) plans the trot's helpers and session, which
this unit calls by U2's names (U2 F1 to F22).

## 1. Summary

Seven more states of the talon trot: the rest (0x79, wrapping S1's
shared rest state), knocked back (0x7B), the drone (0x9A, wrapping the
shared drone state), the springy step shoes' jump (0x9C), the claw
clamber boots' jump (0x95), and the claw clamber boots' wall walk and
idle (0x17C, 0x17B) with their own session (trait `WALL_WALK`,
0x800) nested inside the trot's. Then the wonderwing (`bs/bwhirl.c`):
the golden-feather invulnerability, seven states (start 0x1A, idle 0x1B,
walk 0x1C, jump 0x1D, end 0x1E, drone 0xA4, rest 0xA5) that spend one
feather every two seconds, carry a light that follows the player and
throw sparkles. The wonderwing has an exit session (its six states
tested by id) but no enter session. No family memory.

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state`
at the end of each update (`NONE` for "stay"); no random draw in the
unit (the particle spawn's draws are the emitter's, inside the lower
crate); no wrap except C17's.

### The trot's states (`bs/btrot.c`)

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_28` to `_30` (row 0x79 `TALON_TROT_REST`) | enter: U2 C10 [D: without the player], `enter_rest_pose`, the trot's idle loop by shoes (U2 C20's chain: springy, claw, else), facing 2. Update: U2 C9 [D], `align_to_floor(true)`; word 2 (end requested) → `TALON_TROT_END`; else `update_rest` true → `state_after_rest`. Exit: `leave_rest` [D], U2 C11 | as listed | none | – | none | – | – | – |
| C2 | `_32` (row 0x7B `TALON_TROT_KNOCKED` enter) | r interrupt word 0, the hit origin, position; w the reaction, yaw, physics, collision, eyes | U2 C10 [D]; `HitReaction::select(table, word 0)`; `play_once(0x66, 1.1)`; `play_step_cycle(1.0)`; yaw := `yaw_towards_point(hit origin, position)`; yaw ideal := `normalize_degrees(yaw + 180)`, applied; target speed := `horizontal_speed`; target yaw := yaw; horizontal velocity (yaw, target); `set_modes(1, 1, 2, 3)`; class 2 → physics mode 6; vertical velocity := `vertical_speed`; gravity := `gravity`; `disable_marker_collision`; `close_eyes` | none | – | none | – | – | – |
| C3 | `_33`, `_34` (row 0x7B update, exit) | update: class 2 [D: `class` without the player] → U2 C8; animation at 0.3 → `open_eyes`; `will_take_fall_damage` → 0x3D; stable and stopped → `TALON_TROT_IDLE`; controller stopped and in water → SWIM (0x2D); last wins. Exit: `make_invulnerable_briefly` [D: without the player], `reset_gravity`, `enable_marker_collision`, `open_eyes`, U2 C11 | – | none | – | none | – | – | – |
| C4 | `_36` to `_38` (row 0x9A `TALON_TROT_DRONE`) | enter: U2 C9 [D], C10, `drone_enter`. Update: `drone_update` [D], U2 C9. Exit: `drone_exit` [D], U2 C11 | – | none | interrupt entry `_bsdrone_entrypoint_3` (thin hook → `drone_interrupt`) | none | – | – | – |
| C5 | `func_80802380` (C6) | w gravity, animation, physics, word 0 := phase | 0: `reset_gravity`. 1: `play_once_smooth(0x298, 1.9)`, `set_modes(1, 1, 3, 6)`, target 0, gravity −2700. 2: `spring_puff_large`, physics mode 6, vertical velocity 2383, `play_voice_random(0x4598, 0.95, 1.05, 0x7FFF, 0x7FFF)`. Other phases: only the word | none | – | none | phase 0 to 2 | – | – |
| C6 | `_40` to `_42` (row 0x9C `SPRINGY_STEP_JUMP`) | exit: C5(0), `set_shoes(AVAILABLE)` (the shoes are used up), `set_alarm_muted(false)`, U2 C11. Enter: U2 C10 [D], `set_alarm_muted(true)`, word 0 := 0, C5(1). Update: word 0 = 1: at 0.4744 → C5(2); = 2: timer < 0.87 → `spring_puff_small`, U2 C8, stopped → FALL (0x2F) | – | none | interrupt entry `func_80099B94` | none | word 0: 1, 2 (others: no arm) | – | – |
| C7 | `func_808025D8` (C8) | w the controller, physics, word 0 := phase | 1: reset, animation 0x11F, duration 0.9, transition 0.1, start 0.1734, subrange 0..0.4, playback 1, start; `set_modes(1, 1, 3, 6)`; stick distance not 0 → yaw ideal := `stick_angle_in_view`; target yaw; U2 C8; horizontal velocity; vertical 693.0; gravity −1200; `play_voice(0x4432, 1.0)`. 2: `set_end_and_duration(0.6, 4.0)`. 3: `(0.7734, 0.9)`. 4: `refresh_footsteps`, `set_end(1.0)` | none | – | none | phase 1 to 4 | – | – |
| C8 | `_44` to `_46` (row 0x95 `CLAW_CLAMBER_JUMP`) | exit: `reset_gravity` [D], U2 C11. Enter: U2 C10, word 0 := 0, C7(1). Update [D: `baanim_getAnimCtrlPtr` without the player]: U2 C9; flag 0x0F → `stop_horizontal`, else U2 C8; A released and velocity y > 0 → `reset_gravity`; word 0: 1 stopped → C7(2); 2 `about_to_land(0x82)` → C7(3); 3 `align_to_floor(true)`, stable → C7(4); 4 stopped → 0x15, then next := U2 C14(next); not stable: fall damage → 0x3D, water → 0x4C | – | none | interrupt entry U2 F9 | none | word 0: 1 to 4 | – | – |
| C9 | `func_808029D8` (the clamber enters) = `enter_claw_clamber_session`; `func_80802A4C` (the clamber exits) = `leave_claw_clamber_session` | r previous / next state's trait `WALL_WALK` (0x800, `previous_has` / `next_has` as U2 §7); w word 1 (U2's `trot_on_wall`), shadow, lighting mode, camera | enter, unless the previous state has the trait: `enter_wall_walk` (`bashoessuck_entrypoint_3`, Q-4dS2-8), word 1 := 1, `set_shadow_enabled(0)`, player lighting `set_mode(3)`, `force_camera(0x19)`. Leave, unless the next has it: `leave_wall_walk` (`_2`), word 1 := 0, shadow 1, lighting `restore_mode` (the original's −1), `clear_forced_camera` | none | – | none | – | – | `_29D8`'s `int` result: none (no reader) |
| C10 | `_48` to `_50` (row 0x17C `CLAW_CLAMBER_WALK`) | enter: U2 C10 [D], C9 enter, `play_loop_smooth(U2 walk animation, 0.53)`, `set_modes(2, 1, 9, 0x12)`, U2 C17. Update: `reset_fall_height`; U2 C3, U2 C17, U2 C9, U2 C5(walk animation); `update_wall_walk`; U2 C8, C15; zone 0 and `slower_than(1.0)` → 0x17B; U2 C12 or not the claw boots → 0x17; A pressed → U2 C13; water → 0x2D; `near_path_start(100)` → 0x71; `side_flag` → 0x16; `at_end`: `clamber_kind` 2 → `request_drone(JumpTo(clamber_exit_point))`, else 0x16; last wins. Exit: C9 leave [D], U2 C11 | – | none | – | none | – | – | – |
| C11 | `_52` to `_54` (row 0x17B `CLAW_CLAMBER_IDLE`) | enter: U2 C10, C9 enter, `play_loop_smooth(0x86, 1.3)`, `set_modes(1, 1, 9, 0x12)`, target 0. Update: U2 C3, U2 C9, `update_wall_walk`; not the claw boots → 0x17; `set_state(U2 C14(next))`. Exit: C9 leave [D], U2 C11 | – | none | – | none | – | – | – |
| C12 | getters `_31`, `_35`, `_39`, `_43`, `_47`, `_51`, `_55` | – | – | none | interrupt entries: 0x79 U2 F10; 0x7B, 0x9C `func_80099B94`; 0x9A `_bsdrone_entrypoint_3`; 0x95, 0x17C, 0x17B U2 F9 | none | script 0..3 | `Call::address_of` | – |

### The wonderwing (`bs/bwhirl.c`)

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C13 | `func_80800000` (the start's enter) | w word 1 := 0 (no light) | – | none | – | none | – | – | – |
| C14 | `func_80800008` (every update) | r the map's light state, word 1, the model's aim offset, position, drawn yaw; w the light | when `map_light_state` > 0 (4b-1): word 1 = none → `allocate` (light list), `set_radii_pair(80, 350)`, `set_flags(11)`, `set_color(WONDERWING_LIGHT_COLOR)`; then (offset, height) := `aim_offset`; point := position + offset; `add_assign_xz_direction(point, drawn_yaw, height)`; point.y += height; `set_position` | none | the colour: a ROM table (`[u32; 3]`, T1) | none | – | – | – |
| C15 | `func_808000D8` (C16) | r, w word 1 | light not none: word 1 := `EffectsWorld::fade_out_light(light, 0.25, flags 2)` (L5; always 0: none) | none | [D] the duration passed as float bits; a fourth argument (the light again) the callee does not read: dropped | none | – | – | – |
| C16 | `func_8080017C` (every exit) = `leave_wonderwing_session` | r next state | unless the next state is one of the six (0x1B to 0x1E, 0xA4, 0xA5; **0x1A is not among them**, as the original): `reset_zones`, `set_expression(0)`, `stop_track(0x0D)`, C15. Then always animation update mode 1 | none | – | none | – | – | – |
| C17 | `func_80800200` (the updates of 0x1B, 0x1C, 0x1D, 0xA4, 0xA5) | r position, yaw, velocity, float 1 (the sparkle angle); w float 1, an emitter | point := position + (`set_xz_direction_keep_y(yaw, 48)`, y 0); emitter := `slot_emitter(0x0E)`; `run_particle_script(emitter, point, None, 1.0, WONDERWING_SPARKLES)`; min := (`xz_direction(float 1, 250)`, y 0) + velocity, max := (`xz_direction(float 1 + 45, 250)`, y 0) + velocity; x and z each swapped when max < min; float 1 := `normalize_degrees(float 1 + 45)`; `set_velocity_box(emitter, (min.x, 250, min.z), (max.x, 250, max.z))`; `spawn(emitter, 2)` | **four**: the box's x and z, each `truncate_to_i32` [O8] | the script: a ROM table (T2) | `as i16` of each i32 (the halfword the emitter keeps) [O9] | – | the box's halfwords | the out-vectors' unset y before the explicit 0 (no read) |
| C18 | `func_808003A8` (C20, C21) | r zone, Z, A, stable, water | zone > 0 → `WONDERWING_WALK`; Z released → `WONDERWING_END`; A pressed and stable → `WONDERWING_JUMP`; water → SWIM 0x2D; last wins; `next` otherwise | none | – | none | `next`: any | – | – |
| C19 | `func_80800430` (C20 to C22) | r, w float 0 (the feather timer), `next` | float 0 += delta; > 2.0: float 0 := 0, `spend_item(&mut next, failure 0x1E, success −1 (unchanged), item 0x47, 1)`; next not 0x1E → `play_voice_with_volume(0x3E9, 0.8, 0x6D60)`, `use_feather(slot, 1)` (4c-5) | none | – | none | – | – | – |
| C20 | `_0` to `_2` (row 0x1A `WONDERWING_START`) | enter: `play_once(0x22, 0.5)`, `set_modes(1, 1, 1, 2)`, target 0, zones max 0.03 and 1.0, `set_expression(1)`, float 1 := 0, float 0 := 0, `start_track_at(0x0D)` (bt_audio's `func_800FC660` wrapper: no volume), C13, `play_squawk`, intent `ROTATE_CAMERA_RIGHT` disabled. Update: the intent enabled; stopped → 0x1B; C14. Exit: the intent enabled; C16 | – | none | – | none | – | – | – |
| C21 | `_4` to `_6` (row 0x1B `WONDERWING_IDLE`) | enter: `play_loop_smooth(0x23, 1.0)`, `set_modes(1, 1, 1, 2)`, target 0. Update: C17 [D: without the player]; next := C18(0); C19; C14; `slip_requested` → `request_drone(Slide)`; water → 0x4C. Exit: C16 [D] | – | none | – | none | – | – | C18's SWIM: always overwritten by 0x4C (dead, kept) |
| C22 | `_8` to `_10` (row 0x1C `WONDERWING_WALK`) | enter: `play_loop_smooth(0x11, 0.53)`, `set_speed_range(80, 425, 0.56, 0.4)`, `set_modes(2, 1, 1, 2)`. Update: C17; `step_at_frame(0.47, 4)`, `(0.97, 3)`; C23; zone 0 and `slower_than(1.0)` → 0x1B; Z released → 0x1E; A and stable → 0x1D; water → 0x4C; C19; C14; `slip_requested` → `request_drone(Slide)`. Exit: C16 [D] | – | none | – | none | – | – | – |
| C23 | `func_80800114` (C22, C24) | w target speed | zone 0: 0; else `lerp(zone_position, 80, 425)` | none | – | none | – | – | – |
| C24 | `_12` to `_14` (row 0x1D `WONDERWING_JUMP`) | enter: reset, animation 0x1B, 0.8, transition 0.134, start 0.14, subrange 0..0.4495, playback 1, start; `set_modes(1, 1, 3, 6)`; stick → yaw ideal; target yaw; C23; horizontal velocity; vertical 693.5; gravity −1200; `play_hop_cycle(0.91, 1.09)`; word 0 := 0. Update [D: the controller without the player]: C17, C23; velocity (three locals laid out as one vector: the porter confirms the stack order); A released and y > 0 → `reset_gravity`; word 0 = 0: `about_to_land(0x82)` → subrange 0..1.0, 0.8, playback 1, word 0 := 1; = 1: water → 0x2D, stable → word 0 := 2, `refresh_footsteps`; = 2: stopped → 0x1B, then C18(next); then C19; C14; `can_grip_grab` → 0xA8; water → 0x4C. Exit: `reset_gravity` [D], C16 | – | none | – | none | word 0: 0 to 2 | – | word 0 = 1's SWIM: overwritten by the 0x4C test (dead, kept) |
| C25 | `_16` to `_18` (row 0x1E `WONDERWING_END`) | enter: reset, smooth transition off, direction 0, animation 0x22, 0.5, playback 1, start; animation update mode 1; turn mode 2; target 0; `fade_track(0x0D, 0, 4000)`. Update: stopped → 1; C14. Exit: C16 [D] | – | none | – | none | – | – | – |
| C26 | `_20` to `_22` (row 0xA4 `WONDERWING_DRONE`) | enter: `drone_enter` [D]. Update: C17 [D], C14, `drone_update`. Exit: `drone_exit` [D], C16 | – | none | interrupt entry `_bsdrone_entrypoint_3` | none | – | – | – |
| C27 | `_24` to `_26` (row 0xA5 `WONDERWING_REST`) | exit: `leave_rest` [D], C16. Enter: `enter_rest` [D]. Update: C17, C14, `update_rest` → `state_after_rest` | – | none | the table has six words (two trailing zeros); the getter reads four | none | – | – | – |
| C28 | `_28` with `func_80800EA0` (the interrupt entry of the other six rows) | r interrupt id | 0x1F, 0x20, 0x21, 0x4E, 0x51, 0x52 (the damage codes): `set_reply(1)` (ignored: the wonderwing is invulnerable); else `answer_interrupt` (`func_80800EA0`'s handler argument, always `func_80099B94`) | none | – | none | any id | – | – |
| C29 | getters `_3`, `_7`, `_11`, `_15`, `_19`, `_23`, `_27` | – | – | none | – | none | script 0..3 | `Call::address_of` | – |

Bugs and quirks (category D unless noted; the porter confirms each from
the assembly): the K&R calls listed in the rows (C1, C3, C4, C6, C8, C10,
C11, C21, C24 to C27) pass the player; C15's float bits and fourth
argument; C2's `yaw_towards_point` gives `None` when the hit origin has
the player's x and z; the original stores a yaw of 0.0 then (bt_core's
documentation of `func_800F1E6C`), so the port takes `unwrap_or(0.0)`
(not a deviation); C19: when
`next` is already 0x1E and the feather is spent, no sound and no
`use_feather` (kept: the test reads `next`, not the spend's result);
C16's list lacks the start (0x1A): an exit into 0x1A undoes the
session's set-up; no wonderwing state goes to 0x1A (only the crouch
does), so it does not occur: kept as the list.

Exceptions: O6: none. O7: C14's light set-up order. O8: C17's four
conversions (`truncate_to_i32`, a stop point each: NaN or out of `i32`
range stops). O9: C17's narrowing to `i16` wraps as the original.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| trot +0x15C word 0 | scratch (the springy jump's and the claw jump's phase) | `springy_jump_phase(_mut)`, `clamber_jump_phase(_mut)` over `words[0]` |
| trot +0x160, +0x164 | U2's session words (`trot_on_wall`, `trot_end_requested`); C9 writes word 1 | U2's views |
| wonderwing +0x15C word 0 | scratch (the jump's phase) | `wonderwing_jump_phase(_mut)` |
| wonderwing +0x160 word 1 | scratch (the light) | `wonderwing_light(scratch) -> Option<LightId>`, `set_wonderwing_light(scratch, Option<LightId>)` (Q-4dS2-2 (a): the word holds the 1-based id, 0 none) |
| wonderwing +0x16C float 0 | scratch (the feather timer) | `wonderwing_feather_timer(_mut)` |
| wonderwing +0x170 float 1 | scratch (the sparkle angle, degrees) | `wonderwing_sparkle_angle(_mut)` |

The wonderwing's words pass between its six states (C13 clears the
light only at the start). No `StateMemory` variant; no other family
reads the words.

## 4. Types (ids T)

- **T1 `WONDERWING_LIGHT_COLOR`** [fixed]: `D_80800F50_bsbwhirl`, initialised
  data, 12 bytes read as three words by `set_color`: a typed ROM table
  `[u32; 3]` in the module's data (R-data: `bt_assets` reads it from the
  overlay; the values are not in the plan).
- **T2 `WONDERWING_SPARKLES`** [fixed]: `D_80800F5C_bsbwhirl`, 60 bytes,
  the sparkle's particle script (declared `f32[15]` by the decomp to
  match the object; the words are a script, not floats): `[i16; 30]`,
  the halfwords `bt_render::particles::script::run_script` reads
  (`Option<&[i16]>`), read from the overlay.
- The wonderwing's state list of C16: `const WONDERWING_STATES:
  [PlayerStateId; 6]` (code literals, not data) [preferred].

## 5. Functions (ids F)

### `bs/btrot.c` (32)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `bsbtrot_entrypoint_28`, `_29`, `_30` | `talon_trot_rest_exit`, `_enter`, `_update` | ported | C1 | fixed |
| F2 | `_31` | `talon_trot_rest_hook` | ported (getter) | C12 | fixed |
| F3 | `_32` | `talon_trot_knocked_enter` | ported | C2 | fixed |
| F4 | `_33`, `_34` | `talon_trot_knocked_update`, `_exit` | ported | C3 | fixed |
| F5 | `_35` | `talon_trot_knocked_hook` | ported (getter) | C12 | fixed |
| F6 | `_36`, `_37`, `_38` | `talon_trot_drone_enter`, `_update`, `_exit` | ported | C4 | fixed |
| F7 | `_39` | `talon_trot_drone_hook` | ported (getter) | C12 | fixed |
| F8 | `func_80802380_bsbtrot` | `fn set_springy_jump_phase<W>(world, player, phase: u32)` | ported | C5 | preferred |
| F9 | `_40`, `_41`, `_42` | `springy_step_jump_exit`, `_enter`, `_update` | ported | C6 | fixed |
| F10 | `_43` | `springy_step_jump_hook` | ported (getter) | C12 | fixed |
| F11 | `func_808025D8_bsbtrot` | `fn set_clamber_jump_phase<W>(world, player, phase: u32)` | ported | C7 | preferred |
| F12 | `_44`, `_45`, `_46` | `claw_clamber_jump_exit`, `_enter`, `_update` | ported | C8 | fixed |
| F13 | `_47` | `claw_clamber_jump_hook` | ported (getter) | C12 | fixed |
| F14 | `func_808029D8_bsbtrot` | `pub fn enter_claw_clamber_session<W>(world, player)` | ported (session, §5.3) | C9 | fixed |
| F15 | `func_80802A4C_bsbtrot` | `pub fn leave_claw_clamber_session<W>(world, player)` | ported (session) | C9 | fixed |
| F16 | `_48`, `_49`, `_50` | `claw_clamber_walk_enter`, `_update`, `_exit` | ported | C10 | fixed |
| F17 | `_51` | `claw_clamber_walk_hook` | ported (getter) | C12 | fixed |
| F18 | `_52`, `_53`, `_54` | `claw_clamber_idle_enter`, `_update`, `_exit` | ported | C11 | fixed |
| F19 | `_55` | `claw_clamber_idle_hook` | ported (getter) | C12 | fixed |

### `bs/bwhirl.c` (38)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F20 | `func_80800000_bsbwhirl` | `fn clear_wonderwing_light(scratch)` | ported | C13 | preferred |
| F21 | `func_80800008_bsbwhirl` | `fn update_wonderwing_light<W>(world, player)` | ported | C14 | preferred |
| F22 | `func_808000D8_bsbwhirl` | `fn fade_wonderwing_light<W>(world, player)` | ported [D] | C15 | preferred |
| F23 | `func_80800114_bsbwhirl` | `fn apply_wonderwing_speed<W>(world, player)` | ported | C23 | preferred |
| F24 | `func_8080017C_bsbwhirl` | `pub fn leave_wonderwing_session<W>(world, player)` | ported (session; K&R definition) | C16 | fixed |
| F25 | `func_80800200_bsbwhirl` | `fn throw_sparkles<W>(world, player)` | ported (stop points) | C17 | preferred |
| F26 | `func_808003A8_bsbwhirl` | `fn wonderwing_next_state<W>(world, player, next) -> PlayerStateId` | ported | C18 | preferred |
| F27 | `func_80800430_bsbwhirl` | `fn spend_wonderwing_feather<W>(world, player, next: &mut PlayerStateId)` (the original's out-parameter on the state, as 4c-6's `spend_item`) | ported | C19 | preferred |
| F28 | `bsbwhirl_entrypoint_0`, `_1`, `_2` | `wonderwing_start_enter`, `_update`, `_exit` | ported | C20 | fixed |
| F29 | `_3` | `wonderwing_start_hook` | ported (getter) | C29 | fixed |
| F30 | `_4`, `_5`, `_6` | `wonderwing_idle_enter`, `_update`, `_exit` | ported | C21 | fixed |
| F31 | `_7` | `wonderwing_idle_hook` | ported (getter) | C29 | fixed |
| F32 | `_8`, `_9`, `_10` | `wonderwing_walk_enter`, `_update`, `_exit` | ported | C22 | fixed |
| F33 | `_11` | `wonderwing_walk_hook` | ported (getter) | C29 | fixed |
| F34 | `_12`, `_13`, `_14` | `wonderwing_jump_enter`, `_update`, `_exit` | ported | C24 | fixed |
| F35 | `_15` | `wonderwing_jump_hook` | ported (getter) | C29 | fixed |
| F36 | `_16`, `_17`, `_18` | `wonderwing_end_enter`, `_update`, `_exit` | ported | C25 | fixed |
| F37 | `_19` | `wonderwing_end_hook` | ported (getter) | C29 | fixed |
| F38 | `_20`, `_21`, `_22` | `wonderwing_drone_enter`, `_update`, `_exit` | ported | C26 | fixed |
| F39 | `_23` | `wonderwing_drone_hook` | ported (getter) | C29 | fixed |
| F40 | `_24`, `_25`, `_26` | `wonderwing_rest_exit`, `_enter`, `_update` | ported | C27 | fixed |
| F41 | `_27` | `wonderwing_rest_hook` | ported (getter) | C29 | fixed |
| F42 | `bsbwhirl_entrypoint_28`, `func_80800EA0_bsbwhirl` | `pub fn wonderwing_interrupt<W>(world, player)` (both aliases) | merged: `_28` is `EA0` with a constant handler (`func_80099B94`, the only one passed): one hook | C28 | fixed |

70 functions: 68 ported (F1 to F41 one original each, the hooks three
per row), 2 merged into one (F42); none split, deferred or dropped.
Planned helper without an original: `play_trot_idle_loop` (U2's
standing enter and C1's rest enter run the same chain: U2 calls it too).
No caller in the game: none.

Thin hooks: `talon_trot_knocked_interrupt`, `springy_step_jump_interrupt`
(`func_80099B94`: `answer_interrupt`), `talon_trot_drone_interrupt`,
`wonderwing_drone_interrupt` (`_bsdrone_entrypoint_3`: `drone_interrupt`).

World: the trot's states use U2's `TalonTrotBounds` (+ `VitalsWorld`
`reset_fall_height`, `make_invulnerable_briefly`; 4b-3's camera
`force_camera`, `clear_forced_camera`; the shoes' wall walk;
`bamovespline`'s path tests; `HitReaction`). The wonderwing:
`WonderwingBounds` = `PlayersState` + `StateMachineWorld` +
`PlayerInputWorld` + `PlayerStatesWorld` (drone, rest) + `EffectsWorld`
(`fade_out_light`, L5) + `MusicWorld` (`start_track_at`, `stop_track`,
`fade_track`) + the engine's light list and emitters (R-lower form 1,
`EngineWorld`) + 4b-1's `map_light_state` + 4c-5's `use_feather` and
sounds + 4c-6's `spend_item`.

## 6. The cut

`states/talon_trot/situations.rs` (F1 to F7 and `play_trot_idle_loop`),
`states/talon_trot/shoes.rs` (F8 to F19), both private children of U2's
`mod.rs`, re-exported. `states/wonderwing.rs` (F20 to F42, the views,
T1, T2's references, `WonderwingBounds`). Longest: ep49 (about 35 lines
of C, the last-wins chain), `throw_sparkles` (35), the wonderwing jump's
update (50): none passes 80 lines; no split.

## 7. Idioms

- The last-wins chains as in U2 §7.
- C17's box: `let min_x = truncate_to_i32(min.x) as i16;` (the stop
  point, then the halfword); the swaps as `if max.x < min.x {
  mem::swap(..) }` on the floats before the conversion, as the C.
- `spend_item(world, &mut next.0, 0x1E, -1, 0x47, 1)` (4c-6's form).
- The light word through `wonderwing_light` / `set_wonderwing_light`
  (Q-4dS2-2 (a)); `fade_out_light`'s 0 becomes `None`.
- The two sessions of the clamber states nest: the trot's first on
  enter and last on exit, as the original's order.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/bwhirl` | `states::wonderwing` (the mapping's) | fixed |
| N2 the states | U1 §8's table (0x79, 0x7B, 0x9A, 0x9C, 0x95, 0x17B, 0x17C; 0x1A to 0x1E, 0xA4, 0xA5) | preferred |
| N3 the sessions | `enter_claw_clamber_session`, `leave_claw_clamber_session`, `leave_wonderwing_session` | fixed (§5.3) |
| N4 the trait 0x800 | 4c-3's `StateTraits::WALL_WALK` (4c-3 declares `DRONE`, `TALON_TROT`, `KAZOOIE_GLIDE`, `CARRYING`, `BEE_FLYING`: a demand) | preferred |
| N5 the damage codes of C28 | 4c-3's `InterruptId` constants (Q-4dS2-7) | preferred |
| N6 T1, T2 | `WONDERWING_LIGHT_COLOR`, `WONDERWING_SPARKLES` | preferred |

## 9. For the specification and the adapter

- Stubs: the drone and rest wrappers (`drone_*`, `enter_rest`,
  `enter_rest_pose`, `update_rest`, `leave_rest`, `state_after_rest`),
  `request_drone`, `spend_item`, `use_feather`, `fade_out_light`, the
  music calls, the light list (`allocate` returns an id the adapter
  maps), the emitter calls, `HitReaction`'s getters, the wall walk and
  path tests, `force_camera`, `clear_forced_camera`.
- Threshold bands: the feather timer at 2.0 (±1 ulp, after the add);
  C6's 0.4744 and 0.87; the knocked 0.3; `slower_than(1.0)`; velocity y
  0.0; the box's floats at integer boundaries and at ±32768 (the
  halfword wrap) and NaN (the stop point).
- Special values: the next state 0x1A and each of the six into C16;
  `map_light_state` 0 and 1; the light none and set; the damage codes
  and one other into C28; `HitReaction::class` 2 and not; `clamber_kind`
  1, 2; the six-word rest table (only four read).
- ROM tables: T1, T2 read through `bt_assets` from the overlay (the
  adapter compares the light's colour words and the script's address
  handed to the emitter).
- Getters: `Call::address_of` of the trampolines.

## 10. Considered and rejected

- **A wonderwing enter session:** the original has none; the light is
  cleared by the start alone (C13), and a drone or rest entry from
  outside the family keeps an old word: as the original.
- **`func_80800EA0` as its own function with a handler parameter:** one
  caller with one constant; a hook parameter would be an `fn` value
  without a second user.
- **The colour as three `u8` triples:** the callee reads three words;
  the type follows the reader.

## 11. Open questions

- **Q-4dS2-8. 4c-6's `enter_wall_walk` / `leave_wall_walk` pairing**:
  4c-6 `shoes.md` F17 lists `bashoessuck_entrypoint_2`, `_3` as
  `enter_wall_walk`, `leave_wall_walk` in that order; its C15 says `_3`
  sets the collision mode 0xA (the wall walk) and `_2` returns to mode 1,
  and the trot calls `_3` from the clamber's enter and `_2` from its
  exit. Options: (a) `_3` is `enter_wall_walk`, `_2` `leave_wall_walk`
  (4c-6 swaps the F17 row's order and the aliases); (b) keep 4c-6's
  order (the names then say the opposite). Recommendation (a). Assumed
  (a); a demand on 4c-6.
  **Answered (2026-11-18, P2-99):** 4c-6 swaps the names: `_3`
  (`bashoessuck_entrypoint_3`) is `enter_wall_walk`, `_2` is
  `leave_wall_walk`; the clamber's enter calls `enter_wall_walk`, its exit
  `leave_wall_walk` (C9).
- **Q-4dS2-9. The wonderwing's ROM tables as typed data (T1, T2)**: the
  colour as `[u32; 3]` and the script as `[i16; 30]`, read from
  the overlay through `bt_assets`. Options: (a) as written; (b) the
  colour as a `Rgb` of the light list. Recommendation (a): the light
  list's `set_color` takes `&[u32; 3]`. Assumed (a).
  **Answered (2026-11-18, P2-147):** (a), as written: the colour as
  `[u32; 3]` and the script as `[i16; 30]`, read from the overlay through
  `bt_assets`.

Demands of this unit: on 4c-3 the trait constant `StateTraits::WALL_WALK` (0x800, missing) and
the damage codes' names; on 4c-6 Q-4dS2-8; on L5 none (`fade_out_light`
as its F10 names it, through `EffectsWorld`); on 4b-1 none
(`map_light_state`, `func_800BF8E4`, as its scene map plan has it); on 4b-3 none
(`force_camera`, `clear_forced_camera`); on 4c-2 none
(`reset_fall_height` exists in `VitalsWorld`).

## 12. Checks

- [x] All 70 functions read in full; each in one §5 row (32 + 38).
- [x] Callee names from their owners' plans and the port's aliases
      (bt_audio music, bt_render light list and particles, bt_core
      vectors); L5 F10 and 4b-1's `map_light_state` re-checked against
      the written leaf plans.
- [x] Stop points listed (C17, four); K&R calls listed.
- [x] No quoted C, no values of initialised data (T1 and T2 are named,
      not given), no ROM bytes.
- [x] Declarations compile (`workers/p4d/s2/src/trot_shoes_wonderwing.rs`).
- [ ] Not checked: the stack order of the wonderwing jump's three
      velocity locals; nothing else.
