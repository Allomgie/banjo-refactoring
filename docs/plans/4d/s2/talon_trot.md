# Plan: the talon trot's movement — `actors::player::states::talon_trot` (S2 unit 2; from `bs/btrot.c`, its helpers `func_80800000` to `func_808008D0`, `bsbtrot_entrypoint_0` to `_27`, `func_80800C20`, `func_80800DC4`, `func_80800DF4`, `func_8080163C`; decomp dd255b2)

The group's progress note, cut and questions (Q-4dS2-1 to -5) are in
`crouch_cluster.md` (U1). This unit's questions continue the numbering
(Q-4dS2-6 and on). U3 (`trot_shoes_wonderwing.md`) plans the TU's other
32 functions in the same module.

## 1. Summary

The talon trot: Banjo rides on Kazooie's legs. The TU's helpers (the
values picked by the shoes worn, the speeds, the trot's session, the
interrupt handlers, the decision helpers, the footsteps) and the seven
movement states: the start (0x14), standing (0x15), walking (0x16), the
jump (8), the end (0x17), the slide (0x45) and the fall (0x71). One
module (the mapping's `states::talon_trot`) for all of `bs/btrot.c`; U2
writes its `mod.rs` and a child file, U3 adds two child files. The
session (`enter_talon_trot_session`, `leave_talon_trot_session`) is the
interface's form (§5.3); its test is 4c-3's trait `StateTraits::TALON_TROT` (0x40) of the previous / next state. No family
memory; the session's two flags live in scratch words 1 and 2 and pass
from one trot state to the next (a change of state leaves the scratch,
§5.3's O3 note). The jump's and the fall's landing arms are one shared
helper (copies with the phase word offset by one).

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state`
at the end of each update (`NONE`, the original's 0, for "stay"); no stop
point (no float to integer conversion in this unit's 51 functions); no
random draw; no wrap.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000`, `func_80800070` (C4 to C7, C19, C20, the enters) | r shoes mode | `shoes_mode_is` claw (4), turbo (3), springy (5) **in this order**, first match wins; else `normal` | none | the four candidates are the callers' code literals | none | any | – | – |
| C2 | `func_808000DC` (C18) | – | `play_voice(0x4433, 0.96)` when the flag is set, else pitch 1.04 | none | – | none | flag: 0 / not 0 | – | – |
| C3 | `func_80800120` (the standing and walking updates) | r B pressed, shoes worn | `set_shoes(AVAILABLE)` when B is pressed and `wears_shoes` | none | – | none | – | – | – |
| C4 | `func_80800164`, `func_808001B8`, `func_808001EC`, `func_80800248` (C11, C21) | r floor material 0xE00, shoes | max speed: 300 on the material, else C1 (700, turbo 1000, 700, 700); min speed: C1 (30, turbo 80, 30, 30), no material test; the walk animation's durations at the fast end (0.7 on the material, else C1 0.34, 0.29, 0.7, 0.53) and the slow end (0.8, else 0.56, 0.51, 1.2, 1.4) | none | – | none | – | – | – |
| C5 | `func_808002A4` (the standing and walking updates) | r, w the controller | when the animation id differs: set it, start at the controller's current timer, start | none | – | none | animation id | – | – |
| C6 | `func_80800308` (interrupt entry of 0x15, 0x16 and U3's 0x95, 0x17B, 0x17C; C7) | r interrupt id, word 1, current state, the interrupt's position; w word 2, word 1, reply | 0x12: word 2 := 1. 0x8D: word 2 := 1, `set_reply(2)`. 0x58: when word 1 is 0 and the claw clamber boots are worn and the current state is 0x16 or 0x95: `attach_to_clamber(position)` true → word 1 := 1, `set_state(CLAW_CLAMBER_WALK)`; otherwise nothing (no answer). Other ids: `answer_interrupt` | none | the three ids are 4c-3 `InterruptId` codes (constants proposed, N4) | none | interrupt id: any | – | – |
| C7 | `func_808003F0` (interrupt entry of U3's 0x79) | as C6 | 0x8D: word 2 := 1, then C6 (which writes word 2 again and replies 2); else `answer_interrupt` | none | – | none | – | – | – |
| C8 | `func_80800438` (C9 to C17's updates and enters) | r stick zone, zone position, C4; w target speed | zone 0: target 0; else `lerp(zone_position, min, max)` | none | – | none | – | – | – |
| C9 | `func_808004B4` (the updates; C10) | r shoes, zone, zone position; w the collision tracker's wading floor | turbo and zone 1 and position > 0.8: `set_wading_floor(1)`, else `set_wading_floor(0)` | none | – | none | – | – | – |
| C10 | `func_80800538` (every enter of the TU) = `enter_talon_trot_session` | r previous state's traits; w shoes state, stick zones, face, pitch rate, roll rate, flag 3, traction override, facing, hit spheres, words 1 and 2 | unless the previous state has the trait `TALON_TROT` (0x40): `enter_shoes_state`; `set_zone_max(0, 0.03)`, `set_zone_max(1, 1.0)` [D: passed as float bits]; `set_expression(1)`, `set_leg_pose(1)`; pitch `set_rate(1000, 12)`; roll `set_rate(1000, 12)` [D: float bits]; `PlayerFlags::set(DAMAGE_FLOOR_SAFE)`; `TractionOverride::set(medium 4, 1, 0.24)`; `set_model_facing(2)`; `HitSpheres::save`; word 1 := 0; word 2 := 0 — in this order | none | – | none | – | – | – |
| C11 | `func_8080061C` (every exit of the TU) = `leave_talon_trot_session` | r next state | unless the next state has the trait `TALON_TROT`: `HitSpheres::restore`; facing 1; `reset_zones`; expression 0; leg pose 0; pitch `set_ideal(0)`; roll `set_ideal(0)`; flag 3 cleared; state timer 3 := 0 unless the next state is 0x5A; C9; `set_wading_floor(0)`; animation update mode 1; traction `set(4, 0, 0.0)`; `leave_shoes_state` — in this order (C9's write is overwritten at once: kept, O7) | none | – | none | – | – | – |
| C12 | `func_80800710` (C13, the walking update) | r word 2, shoes, Z | word 2 not 0 → true; `wears_shoes` → false; else Z released | none | – | none | – | – | – |
| C13 | `func_8080075C` (the jump decisions of every state) | r flag 0x0F, take-off, shoes | flag 0x0F set → `next`; `can_take_off` → 0x23; springy → `SPRINGY_STEP_JUMP` (0x9C); claw → `CLAW_CLAMBER_JUMP` (0x95); else `TALON_TROT_JUMP` (8). First that applies | none | – | none | `next`: any state id | – | – |
| C14 | `func_808007E0` (the start and standing updates) | r zone, word 1, intents, fall, word 2 / Z, A, slope, water | zone > 0 → 0x17C when word 1 else 0x16; `wants(EnterFirstPerson)` → `request_drone(Look)`; word 1 = 0 and `is_falling_far` → 0x71; C12 → 0x17; A pressed → C13(next); word 1 = 0 and `sliding_on_steep` → 0x45; in water → SWIM (0x2D). **The last that applies wins** | none | – | none | `next`: 0 | – | – |
| C15 | `func_808008D0` (the walking update) | r shoes mode, the controller | mode 3: `turbo_dust`; 4: the variant steps; 5: phases 0.6583 / 0.1783 and at those marks `right_foot_puff` / `left_foot_puff`; other: `puff_alternating` at 0.2115 or 0.7115. Then C2(flag 1) at `fmod(phase 2 + 0.2, 1.0)`, C2(flag 0) at `fmod(phase 1 + 0.2, 1.0)`; then `step_at_frame` (or `step_variant_at_frame` for the claw boots) at phase 2 kind 4 and phase 1 kind 3 | none | default phases 0.7781 and 0.2781 (code literals); the sums in `f32` | none | modes 0 to 5 | – | – |
| C16 | `func_80800C20`, `func_80800DC4` (the standing and walking hooks) | – | C1 with the idle animations (0x26, 0x26, springy 0x29B, claw 0x86) / the walk animations (0x15, turbo 0x44, 0x29C, 0xA1) | none | – | none | – | – | [D] both `int` without `return`: the value is C1's (v0) |
| C17 | `func_80800DF4` (the walking enter and update) | r C4, surface kind, speed ratio | `set_speed_range(min, max, slow duration, fast duration)`; on surface kind 0x18: `set_duration_scale(remap_clamped(speed_ratio, 0, 1, 0.6, 0.9))`, else 1.0 | none | – | none | – | – | – |
| C18 | `func_8080163C` (interrupt entry of 0x17) | r interrupt id | 0x1A, 0x1B, 0x29, 0x2B: nothing; else `answer_interrupt` | none | – | none | any | – | – |
| C19 | `bsbtrot_entrypoint_0` to `_2` (row 0x14 `TALON_TROT`) | enter: C10, C9, `play_once(C1(0x16, 0x16, 0x29F, 0xA0), 1.0)`, `set_modes(1, 1, 2, 2)`, target speed 0, `play_squawk`, intent `ROTATE_CAMERA_LEFT` disabled. Update: intent enabled again, `align_to_floor(true)`; stopped → 0x15; animation timer > 0.5 → C14(next). Exit: intent enabled, C11 | the order as listed | none | – | none | – | – | ep2's `int` result: none |
| C20 | `_4` to `_6` (row 0x15 `TALON_TROT_IDLE`) | enter: the idle loop by shoes (springy 0x29B 1.3, claw 0x86 1.3, else 0x26 1.2: springy tested first), `set_modes(1, 1, 1, 2)`, target 0, C10 **last**. Update: C5(C16 idle), C3, C9, turbo → `turbo_dust`, `align_to_floor(true)`, `set_state(state_from_flags(C14(0)))`. Exit: C11 | – | none | – | none | – | – | – |
| C21 | `_8` to `_10` (row 0x16 `TALON_TROT_WALK`) | enter: `play_loop_smooth(C16 walk, 0.53)`, `set_modes(2, 1, 1, 2)`, C10, C17. Update: C3, C17, C9, C5(C16 walk), `align_to_floor(true)`, C8, C15; zone 0 and `slower_than(1.0)` → 0x15; `is_falling_far` → 0x71; C12 → 0x17; A pressed → C13; `sliding_on_steep` → 0x45; water → 0x2D (last wins; no word 1 tests, no first-person test: not C14); `set_state(state_from_flags(next))`. Exit: C11 | – | none | – | none | – | – | – |
| C22 | `_12`, `_14` (row 8 `TALON_TROT_JUMP` enter, exit) | enter: controller reset, animation 0x27, duration 1.4, transition 0.1, start 0.2, subrange 0..0.4002, playback 1, start; C10; animation update mode 1; yaw update mode 1; turn mode 3; physics mode 6; stick distance not 0 → yaw ideal := `stick_angle_in_view`; target yaw := yaw ideal; C8; horizontal velocity (yaw ideal, target speed); vertical velocity 693.5; gravity −1200; `play_voice(0x4432, 1.0)`; word 0 := 0. Exit: `reset_gravity` [D], C11 | as listed | none | – | none | – | – | – |
| C23 | `_13` (row 8's update; §9 on the table's entry) | r flag 0x0F, velocity, A released, word 0, shoes mode, intents; w word 0, the controller, gravity | C9; turbo → `turbo_dust`; flag 0x0F → `stop_horizontal`, else C8; A released and velocity y > 0 → `reset_gravity`; word 0 = 0: stopped → subrange 0..0.4653, duration 10, playback 1, word 0 := 1; words 1 to 5: the landing arms (C25, offset 1); then shoes mode 1 or 2 (none, available): `wants(AirFlap)` → `FEATHERY_FLAP` (0x10), `wants(RatATatRap)` → 0x11; C26 | none | the subrange ends are the code's literals | none | word 0: 0 to 5, other: no arm | – | – |
| C24 | `_24`, `_26` (row 0x71 `TALON_TROT_FALL` enter, exit), `_25` (update) | enter: reset, 0x27, duration 1.4, start 0.4653, playback 3, start; C10; `set_modes(1, 1, 3, 6)`; target yaw; C8; horizontal velocity; word 0 := 0. Update: C9; turbo dust; flag 0x0F → `stop_horizontal` else C8; words 0 to 4: C25 (offset 0); C26. Exit: C11 | as listed | none | – | none | word 0: 0 to 4, other: no arm | – | ep25's velocity read (no reader): not ported (a pure getter) |
| C25 | the landing arms of `_13` (words 1 to 5) and `_25` (words 0 to 4), shared | r `about_to_land(0x8C)`, stable, target speed, the controller; w word 0, the controller, turn mode | step 0: `about_to_land(0x8C)` → subrange 0..0.7328, 1.4, playback 1, next step. Step 1: `align_to_floor(true)`; stable → `refresh_footsteps`, subrange 0..0.8798, 0.9, playback 1, turn mode 1, target speed > 220 → `play_slide_loop`, `puff_alternating`, next step. Steps 2, 3: speed > 220 → slide loop; align; stopped → the next subrange (0.8898 / 2.0, then 1.0 / 1.2), next step; `puff_alternating`. Step 4: speed > 220 → slide loop; align; stopped → `TALON_TROT_IDLE` | none | ep13 writes word 0 before the slide loop and the puff in step 1, ep25 after: no read between (unobservable) | none | step 0 to 4 | – | – |
| C26 | the airborne tails of `_13`, `_25` | – | water → 0x4C; stable: A pressed → C13(next), `sliding_on_steep` → 0x45; `will_take_fall_damage` → 0x3D. Last wins; then `set_state` | none | – | none | – | – | – |
| C27 | `_16` to `_18` (row 0x17 `TALON_TROT_END`) | enter: `play_once(7, 0.6)`, animation update mode 1, target 0, facing 1. Update: stopped → 1; timer > 0.3 and zone not 0 → 2; `is_falling_far` → FALL (0x2F); `is_locked` → `locked_rest_state(ControlLocks::top())`; last wins. Exit: next state with the trait `TALON_TROT` → facing 2; then C11 | – | none | – | none | – | – | – |
| C28 | `_20` to `_22` (row 0x45 `TALON_TROT_SLIDE`) | enter: reset, 0x27, start 0.069, playback 3, start; C10; `set_modes(1, 1, 3, 3)`; target yaw := yaw ideal; horizontal velocity; expression 1, leg pose 1, pitch and roll rates (1000, 12) again (duplicates of C10's: kept); target 0; `play_slide_loop`; float 0 := 1.0. Update: C9 [D]; turbo dust; slide loop; float 0 := `max(float 0 − delta, 0)`; `sliding_on_steep`: floor normal, `yaw_of_xz_vector` → yaw, `align_to_floor(true)`, target speed `remap_clamped(pitch ideal, 20, 60, 550, 700)`, target yaw := yaw, `puff_alternating`; else → 0x15; water → 0x2D; float 0 = 0.0 and A pressed and stable → C13(next). Exit: C11 [D] | – | none | – | none | – | – | – |
| C29 | getters `_3`, `_7`, `_11`, `_15`, `_19`, `_23`, `_27` | – | – | none | interrupt entries: 0x14, 8, 0x45, 0x71 `func_80099B94`; 0x15, 0x16 C6; 0x17 C18 | none | script 0..3 | `Call::address_of` of the TU's symbols | – |

Bugs and quirks (author's rules: K&R arguments explicit, category D, the
porter confirms each from the assembly):

- K&R calls without the player: `func_80800070` → `shoes_mode_is` (claw);
  `func_80800710` → `wears_shoes`; `_9` → C3; `_0` → C10; `_6`, `_10`,
  `_22`, `_26` → C11; `_21` → C9; `_5` → C16 idle; `_14` →
  `reset_gravity`. All pass the player (the register holds it).
- Missing `return`: `func_808001B8` (a `f32` function), `func_80800C20`,
  `func_80800DC4` (`int`): the callee's value is in the return register;
  the port returns it.
- Float bit patterns through K&R `int` parameters: `set_zone_max(0, …)`,
  `(1, …)`, the roll's `set_rate` in C10 and C28: the floats 0.03, 1.0,
  1000.0, 12.0 (the porter reads the code's literals; the port passes
  floats).
- C28: `yaw_of_xz_vector` gives `None` for a floor normal without a
  horizontal part; under `sliding_on_steep` that cannot occur; the
  original would read an unset local. The port panics on `None` (a
  DEVIATIONS row only if a test reaches it).
- C6's 0x58 arm answers nothing when its conditions fail (no default
  call): kept.

Exceptions: O6: none. O7: C11's double write of the wading floor; C10's
and C28's repeated face and rate writes. O8, O9: none (no stop point).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C word 0 | scratch (the jump's and the fall's landing phase) | `trot_landing_phase(_mut)` over `words[0]` [O3] |
| +0x160 word 1 | scratch, the session's (on the claw clamber boots' wall: set by C6, cleared by C10; read by C14, U3's states) | `trot_on_wall(_mut)` over `words[1]` |
| +0x164 word 2 | scratch, the session's (the trot is to end: C6, C7; read by C12, U3's rest) | `trot_end_requested(_mut)` over `words[2]` |
| +0x16C float 0 | scratch (the slide's jump lock) | `trot_slide_lock(_mut)` over `floats[0]` |
| per-state timer 3 | 4c-3 `StateTimers` | as it is |

Words 1 and 2 pass between the trot's states (C10 clears them only when
the trot starts): a change of state leaves the scratch (§5.3). Only the
TU reads them (Q-4d-7's condition: no `PlayerStatesWorld` method). No
`StateMemory` variant.

## 4. Types (ids T)

No new type of the unit. The shoes' modes are 4c-6's `ShoesMode`
constants (`TURBO_TRAINERS`, `CLAW_CLAMBER_BOOTS`, `SPRINGY_STEP_SHOES`,
`NONE`, `AVAILABLE`); C1 is generic over the value (`T: Copy`). The
landing phase stays a raw word read through its view (a step number;
an enum would add nothing: the arms are in one helper).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsbtrot`, `func_80800070_bsbtrot` | `fn by_shoes<W, T: Copy>(world, player, normal: T, turbo: T, springy: T, claw: T) -> T` | merged: copies by type (int, float) [D in `_70`]; both aliases | C1 | fixed |
| F2 | `func_808000DC_bsbtrot` | `fn play_trot_voice<W>(world, player, first: bool)` | ported | C2 | preferred |
| F3 | `func_80800120_bsbtrot` | `fn take_off_shoes_on_b<W>(world, player)` | ported (K&R definition; `s32` without return: unit) | C3 | preferred |
| F4 | `func_80800164_bsbtrot` | `fn trot_max_speed<W>(world, player) -> f32` | ported | C4 | preferred |
| F5 | `func_808001B8_bsbtrot` | `fn trot_min_speed<W>(world, player) -> f32` | ported [D: no `return`] | C4 | preferred |
| F6 | `func_808001EC_bsbtrot` | `fn walk_fast_duration<W>(world, player) -> f32` | ported | C4 | preferred |
| F7 | `func_80800248_bsbtrot` | `fn walk_slow_duration<W>(world, player) -> f32` | ported | C4 | preferred |
| F8 | `func_808002A4_bsbtrot` | `fn switch_trot_animation<W>(world, player, animation: i32)` | ported | C5 | preferred |
| F9 | `func_80800308_bsbtrot` | `pub fn talon_trot_interrupt<W>(world, player)` (hook signature; the getters of 0x15, 0x16 and U3's three name it) | ported | C6 | fixed |
| F10 | `func_808003F0_bsbtrot` | `pub fn talon_trot_rest_interrupt<W>(world, player)` (U3's 0x79 getter names it) | ported | C7 | fixed |
| F11 | `func_80800438_bsbtrot` | `fn apply_trot_speed<W>(world, player)` | ported | C8 | preferred |
| F12 | `func_808004B4_bsbtrot` | `fn update_turbo_floor<W>(world, player)` | ported | C9 | preferred |
| F13 | `func_80800538_bsbtrot` | `pub fn enter_talon_trot_session<W>(world, player)` | ported (session, §5.3) | C10 | fixed |
| F14 | `func_8080061C_bsbtrot` | `pub fn leave_talon_trot_session<W>(world, player)` | ported (session) | C11 | fixed |
| F15 | `func_80800710_bsbtrot` | `fn trot_end_wanted<W>(world, player) -> bool` | ported [D] | C12 | preferred |
| F16 | `func_8080075C_bsbtrot` | `fn trot_jump_state<W>(world, player, next: PlayerStateId) -> PlayerStateId` | ported | C13 | preferred |
| F17 | `func_808007E0_bsbtrot` | `fn trot_next_state<W>(world, player, next: PlayerStateId) -> PlayerStateId` | ported | C14 | preferred |
| F18 | `func_808008D0_bsbtrot` | `fn trot_footsteps<W>(world, player)` | ported | C15 | preferred |
| F19 | `func_80800C20_bsbtrot` | `fn idle_animation<W>(world, player) -> i32` | ported [D: no `return`] | C16 | preferred |
| F20 | `func_80800DC4_bsbtrot` | `fn walk_animation<W>(world, player) -> i32` | ported [D] | C16 | preferred |
| F21 | `func_80800DF4_bsbtrot` | `fn set_walk_animation_speed<W>(world, player)` | ported | C17 | preferred |
| F22 | `func_8080163C_bsbtrot` | `pub fn talon_trot_end_interrupt<W>(world, player)` | ported | C18 | fixed |
| F23 | `bsbtrot_entrypoint_0`, `_1`, `_2` | `talon_trot_enter`, `talon_trot_update`, `talon_trot_exit` | ported | C19 | fixed |
| F24 | `bsbtrot_entrypoint_3` | `talon_trot_hook` | ported (getter) | C29 | fixed |
| F25 | `_4`, `_5`, `_6` | `talon_trot_idle_enter`, `_update`, `_exit` | ported | C20 | fixed |
| F26 | `_7` | `talon_trot_idle_hook` | ported (getter) | C29 | fixed |
| F27 | `_8`, `_9`, `_10` | `talon_trot_walk_enter`, `_update`, `_exit` | ported | C21 | fixed |
| F28 | `_11` | `talon_trot_walk_hook` | ported (getter) | C29 | fixed |
| F29 | `_12`, `_14` | `talon_trot_jump_enter`, `talon_trot_jump_exit` | ported | C22 | fixed |
| F30 | `_13` | `talon_trot_jump_update` over `fn update_landing<W>(world, player, offset: u32)` and `fn airborne_next_state<W>(world, player, next) -> PlayerStateId` | ported | C23, C25, C26 | fixed |
| F31 | `_15` | `talon_trot_jump_hook` | ported (getter) | C29 | fixed |
| F32 | `_16`, `_17`, `_18` | `talon_trot_end_enter`, `_update`, `_exit` | ported | C27 | fixed |
| F33 | `_19` | `talon_trot_end_hook` | ported (getter) | C29 | fixed |
| F34 | `_20`, `_21`, `_22` | `talon_trot_slide_enter`, `_update`, `_exit` | ported | C28 | fixed |
| F35 | `_23` | `talon_trot_slide_hook` | ported (getter) | C29 | fixed |
| F36 | `_24`, `_26` | `talon_trot_fall_enter`, `talon_trot_fall_exit` | ported | C24 | fixed |
| F37 | `_25` | `talon_trot_fall_update` (over F30's two helpers) | ported | C24, C25, C26 | fixed |
| F38 | `_27` | `talon_trot_fall_hook` | ported (getter) | C29 | fixed |

51 functions: 49 ported (F2 to F38 each one original, the hooks three
per row), 2 merged into one (F1); none split, deferred or dropped.
Planned helpers without an original: `update_landing` (the five landing
arms ep13 and ep25 share: copies that differ only in the word's offset
and the order of one unobservable write) and `airborne_next_state` (the
two updates' common tail); F25's enter calls U3's `play_trot_idle_loop`
(the idle loop chain the rest's enter repeats). No caller in the game:
none.

Thin hooks for 4c's default answers: `talon_trot_start_interrupt`,
`talon_trot_jump_interrupt`, `talon_trot_slide_interrupt`,
`talon_trot_fall_interrupt` (each "the table's entry `func_80099B94`":
`answer_interrupt`).

World: one bundle `TalonTrotBounds` for the module (U3's states share
it): `PlayersState` + `StateMachineWorld` + `PlayerInputWorld` +
`PlayerStatesWorld` (`request_drone` through 4c-3's drone helper, U3's
rest and drone wrappers) + 4c's movement (`movement_physics`,
`movement_pose`, `collision`), appearance (animation, face, model),
effects (dust, sounds, footsteps), shoes (4c-6) and conditions (4c-2)
services named in §2.

## 6. The cut

`states/talon_trot/mod.rs`: F1 to F22 (the helpers, the session and the
interrupt handlers, `pub(super)` where U3's states call them), the
scratch views, `TalonTrotBounds`, and `pub use` of the child files'
hooks. `states/talon_trot/movement.rs` (private child): F23 to F38 and
the two planned helpers. U3 adds `situations.rs` and `shoes.rs`. The
public paths stay `states::talon_trot::<item>` (one module per mapping
module, §5.3). Longest functions: ep13 (about 100 lines of C) becomes
`talon_trot_jump_update` (about 25 lines) over `update_landing` (about
45) and `airborne_next_state` (about 15); C21's update (about 30); none
passes 80 lines.

## 7. Idioms

- The decision chains: `let mut next = …;` then one `if` per test in
  the original's order (the last that applies wins). C13 is a chain of
  early returns (the first wins): kept as written.
- C1: `if shoes_mode_is(CLAW) { return claw } …`: the order of the tests
  is the original's (claw before turbo before springy); the modes
  exclude each other, the order is kept anyway.
- `fmod(phase + 0.2, 1.0)`: bt_core's `fmod` on `f32` (the sum in `f32`).
- The session's tests: 4c-3's `StateMachine::previous_has(table,
  StateTraits::TALON_TROT)` and `next_has` (they exist: `func_8009E6C4`,
  `func_8009E69C`); the original calls `func_8009CA70` (`state_has`) on
  `bs_getPreviousState` / `bs_getNextState`, the same test. §5.3's
  `previous_is` / `next_is` take a class, not a trait (Q-4dS2-10).
- The views are the pattern's (§4.1); every scratch word is read through
  its view.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/btrot` | `states::talon_trot` (the mapping's) | fixed |
| N2 the states | `TALON_TROT`, `TALON_TROT_IDLE`, `TALON_TROT_WALK`, `TALON_TROT_JUMP`, `TALON_TROT_END`, `TALON_TROT_SLIDE`, `TALON_TROT_FALL` (U1 §8's table) | preferred |
| N3 the hooks | `talon_trot_<state word>_<script>` (`talon_trot_walk_update`); row 0x14's hooks `talon_trot_enter` etc. | fixed (§4.1) |
| N4 interrupt codes 0x12, 0x8D, 0x58, 0x1A, 0x1B, 0x29, 0x2B | 4c-3's `InterruptId` constants where it has them; the others proposed (P): 0x12 `END_TROT`, 0x8D `END_TROT_REPLY`, 0x58 `CLAMBER_WALL` | preferred |
| N5 the session | `enter_talon_trot_session`, `leave_talon_trot_session` | fixed (§5.3) |
| N6 flag 0x0F | 4c-2 `PlayerFlagId(0x0F)` (no constant yet; (P) `JUMP_BLOCKED`, the reading of C13) | preferred |

## 9. For the specification and the adapter

- Stubs: `request_drone`, `state_from_flags`, `locked_rest_state`,
  `attach_to_clamber` (its point in, a bool out), the shoes' state
  calls, the dust and sound calls, `step_at_frame`,
  `step_variant_at_frame`.
- Threshold bands (VERIFICATION §4): zone position 0.8; the animation
  timers 0.5 (start), 0.3 (end); the speeds 220 and `slower_than(1.0)`;
  the slide lock 0.0 and the smallest positive; every `is_at` mark of
  C15 (±1 ulp) and the sums' wrap at 1.0; velocity y 0.0 (C23).
- Special values: each shoes mode 0 to 5 into C1, C15, C23; the
  material 0xE00 on and off; interrupt ids 0x12, 0x8D, 0x58 (with word
  1 set and not, boots or not, states 0x16, 0x95 and another), one
  other id; C18's four ignored ids; word 0 out of range (no arm).
- Getters: `Call::address_of` of the TU's symbols (`check`,
  `run_candidate_with`). Every table entry is a core trampoline
  (`_bsbtrot_entrypoint_N`); row 8's update entry is written in the
  decomp as the overlay's local `bsbtrot_entrypoint_13` plus the
  trampoline's offset (a matching device): its value is the trampoline
  of `_13` like the others (the adapter compares addresses).
- The session over the trait: previous state with the trait 0x40 and not,
  next state 0x5A and another.

## 10. Considered and rejected

- **One module per state (seven files of three hooks):** the mapping
  gives the TU one module; the helpers are shared by all fourteen
  states.
- **Copying the landing arms into ep13 and ep25:** 50 lines twice; the
  arms differ only in the word's offset.
- **A `TrotSession` record in `StateMemory`:** two flags; the scratch
  holds them and §5.3 forbids a memory without need.
- **C1 as two functions (int, float):** copies by type; one generic.

## 11. Open questions

- **Q-4dS2-6. Ten actor descriptors name `_bsbtrot_entrypoint_8` and
  `_10`** (word 15 of the 18-word `ActorInfo` of `ch/` crate,
  pumproomgrill, jollyroger, linkgrill, liftdoor, the dino switches,
  caveofhorrorsdoors, billdrillboulder, LagoonInnBlockedWall and the
  mumbo skull in the decomp). The words hold the addresses of the core's
  trampolines of the trot walk's enter and exit (the symbol file's
  names for those core addresses). Whether the slot is a call that
  reaches the trot or a value that happens to equal those addresses is
  the descriptors' question (their slot's reader is not in S2). Options:
  (a) wave 5's descriptor owners decide; if it is a call, they call
  `states::talon_trot::talon_trot_walk_enter` / `_exit` (public) through
  a `PlayerStatesWorld` method they ask for; (b) S2 adds those methods
  now. Recommendation (a) (no S2 caller needs them). Assumed (a).
  **Answered (2026-11-18, P2-168):** (a); wave 5's descriptor owners decide
  whether the slot is a call, and ask for a `PlayerStatesWorld` method if it
  is; S2 adds nothing now.
- **Q-4dS2-7. Interrupt code names (N4)**: 4c-3 declares the
  `InterruptId` constants (answers.md §8 lists the codes); S2 proposes
  three. Not blocking (the port may use the raw codes in the constants'
  place until 4c-3 names them).
  **Answered (2026-11-18, P1-04):** accepted as provisional (P) names
  (`END_TROT`, `END_TROT_REPLY`, `CLAMBER_WALL`, N4); they go into 4c-3's
  `InterruptId` block with S2's first ported unit, so no raw code stands in.

- **Q-4dS2-10. Sessions over a trait** (against §5.3's form "the class
  test is 4c's `StateMachine::previous_is` / `next_is` with the class
  constant"). The trot's, the claw clamber's and the carry's sessions
  test a state **trait** (0x40, 0x800, 0x400), not a class. Options: (a)
  they use 4c-3's existing `previous_has` / `next_has` with
  `StateTraits` and keep §5.3's session names; (b) the interface widens
  the form's wording. Recommendation (a) with (b) as a one-line note in
  §5.3. Assumed (a).
  **Answered (2026-11-18, P2-119):** (a); the sessions use 4c-3's
  `previous_has` / `next_has` with `StateTraits`, and the 4d interface adds
  a one-line note to §5.3.

Demands of this unit (also in U1 §11's list): on 4c-3 the state names
(N2) and the three interrupt codes (N4); on 4c-2 a constant for flag
0x0F (N6). None on the interface, the leaves or wave 5.

## 12. Checks

- [x] All 51 functions read in full; each in one §5 row (counts add up).
- [x] Callee names from their owners' plans (4c-2 `input.md`,
      `conditions.md`; 4c-3 `machine.md`, `helpers.md`, `control.md`,
      `interrupt.md`; 4c-4 `movement_physics.md`, `movement_pose.md`,
      `collision.md`; 4c-5 `animation.md`, `model.md`, `face.rs`; 4c-6
      `shoes.md`; 4b-4 / 4c effects); none invented.
- [x] K&R calls, missing returns and float bits listed (category D).
- [x] No stop point, no wrap, no random draw.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s2/src/talon_trot.rs`).
- [ ] Not checked: that row 8's update entry equals `_13`'s trampoline
      in the original build (the adapter's address comparison shows
      it); what the descriptors' word 15 is (Q-4dS2-6).
