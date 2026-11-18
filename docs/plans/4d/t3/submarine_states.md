# Plan: actors::transformations::submarine::states (from bs/sub.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions: `stony.md` §1, §11.
The block and its world functions: `submarine_component.md` (U5).

## 1. Summary

The Submarine of Jolly Roger's Lagoon (class 15, `StateClass::SUBMARINE`):
eight player states (death 0x12E, drone 0x130, cruise 0x12C, spin-out
0x12D, knocked 0x83, knockback 0x46, rest 0x12F, idle 0x131), the
session (the sub block's start and end, physics without gravity, the
collision mode, the size, the hit sphere, the first-person ride, the egg
option), and the per-frame steering shared by cruise and idle: the
throttle on A (state float 0 is the speed), roll and yaw from the stick's
x, the pitch target from its y, the propeller's spin, the engine's pitch
and the fins from the speed, a bubble trail in water and a wake on land,
and the buttons (Z queues a torpedo, L detonates them, B pings the sonar
or, in a map with option 0x40, boosts). The death has two forms: on a
map with option 0x40 a spin-out death (1.8 s, a framework sound at its
end), elsewhere a death on the spot with ten debris emitters and air
bubbles in water.

Shape: `submarine/states.rs` in the 4d §4.1 family form (hooks, getters,
`enter_/leave_submarine_session`, `SubmarineBounds`); the helpers are
private functions. The shared steering is four private world functions
(F5 to F8) called by the cruise and the idle updates in the original's
order.

## 2. Contract (ids C…)

"G4" as in `trex.md` §2. Every G4 claim of this unit was checked in the
C; the three that go through a wrapper (`func_80800AEC` calls
`_basub_entrypoint_14` and `func_80800B0C` calls `_baspin_entrypoint_1`
with no arguments; `func_80800E98` calls `_basudie_entrypoint_10` after
another call) were checked in the assembly of `oracle_build/us`: the
wrappers do not touch `$a0` before their only call, and `func_80800E98`
reloads `$a0` with the player from its stack slot before both of its
later calls.

Stop points: none that can stop (C6's angle conversion takes a draw in
0 to 359). Wraps: none. Draws: C6 (one in water without a boost, one on
land when moving and stable). Panics: none of its own.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `func_80800000` (spin death, idle enter) | – | `set_modes(1, 3, 3, 15)` | – | – | – |
| C2 | `func_80800030`, `_048` (C6) | – | the throttle step: up `frame_time × 300`, down `-frame_time × 428.57144` (G3: the literal as written is the nearest float); the first argument (the speed) is not read | – | – | – |
| C3 | `func_80800064` (interrupt of cruise, spin-out, knocked, knockback, rest, idle) | – | `interrupt()`: `FAST_TORPEDOES` (0x85, P) → U5 `set_torpedo_mode(Interrupt::word(0) != 0)` and **no reply set**; `THROWN` (0x2D) → `set_hit_origin(HitOrigin::Position)` (mode 3), `set_reply(ACCEPTED)`, `set_state(SUBMARINE_KNOCKBACK)`; else `answer_interrupt` | – | word 0 tested `!= 0` only | the reply left as the machine had it (0x85) |
| C4 | `func_808000F0` (C6 last, session enter) | – | `speed_t := remap_clamped(Physics::speed(), 0, 225, 0, 1)`; in water (`Player::in_water() != 0`): rate `lerp(speed_t, 50, 150)`, acceleration `lerp(speed_t, 0.5, 2)`, roll rate `lerp(speed_t, 40, 150)` and roll acceleration `lerp(speed_t, 0.6, 3)` → `Roll::set_rate`, `Yaw::set_bounded_speed(250, 20)`; else rate 250, acceleration 2.8, `Roll::set_rate(250, 2.8)`, `set_bounded_speed(300, 3)`; then `rate *= remap_clamped(look_scale, 0.1, 1, look_scale², 1)` with `FirstPerson::look_scale()`; `Pitch::set_rate(rate, acceleration)` | – | the look scale 0.1 to 1 (4c-6 C9) | – |
| C5 | – (the C4 order) | – | the in-water test is `in_water() != 0`, the byte as it is | – | – | – |
| C6 | `func_80800254` (cruise, idle, drone updates) | float 0 (+0x16C: the speed) | `max := size_factor() × 90`; `dt := frame_time()`; in water: gravity 0, terminal −4000, `ThrustMove::set_drag(0.9)`, `set_speed(speed)`; else gravity −1800, terminal −4000, drag 0.95, `set_speed(speed × 0.25)`; A held or U5 `boost_speed() != 0` → C2 up, else down; boost: speed := `clamp_f32(speed + step, 0, boost_speed())`, else `clamp_f32(…, 0, max)`; U5 `set_propeller_speed(remap_clamped(speed, 0, max, 200, 1350))`; pitch := `remap_clamped(speed, 0, max, 0.8, 1.1)` + `remap_clamped(|signed_angle_difference(yaw ideal, yaw)| / dt, 0, 128, 0, −0.12)`, + 0.7 out of water → U5 `set_engine_pitch`; `a := Pitch::ideal()`, > 180 → −360 → U5 `set_fin_target(remap_clamped_mirrored(a, 0, 85, 0, 60))`; in water: boost → `bubble_trail_default(60, wide)` else `bubble_trail_default(remap_clamped(speed, 0, max, next_float_in(1, 3), 40), narrow)`; out of water, speed > 0 and `is_stable`: the position, `move_slot_emitter(8)`, `run_script(emitter, position, None, 1, WAKE_SCRIPT)`, `set_initial_rotation(0, 0, next_float_in(0, 359) as i16)`, `spawn(1)`; then C4 | the angle's conversion (cannot stop: a draw in 0 to 359) | the boost speed a float; the speed any | the draws' order; `D_808016E0` by symbol (O14) |
| C7 | `func_80800634` (cruise, idle) | – | `x := Stick::x()`, `dt`; max roll `remap_clamped(speed(), 0, 225, 11.25, 45)`; `Roll::set_ideal(remap_clamped(x, −1, 1, −max, max))`; turn rate in water `remap_clamped(speed(), 0, 225, 42.666668, 128)` (G3: `f32::from_bits` of the literal's pattern if 42.666668 does not round to it), else 300; `delta := remap_clamped(x, −1, 1, rate, −rate) × dt × look_scale`; `Yaw::set_ideal(ideal + delta)` | – | – | – |
| C8 | `func_80800768` (cruise, idle) | – | in water: down 275, up 85; else 325, 30; `y := Stick::y()`; `y < 0` → `Pitch::set_ideal(remap_clamped(y, −1, 0, down, 360))`, else `(remap_clamped(y, 0, 1, 0, up))` | – | – | – |
| C9 | `func_80800834` (cruise, idle) | – | L pressed → U5 `detonate_torpedoes`; Z pressed → U5 `SubmarineForm::queue_torpedo()` (the original passes `Physics::speed()`, which the callee does not read; the level-1 read is dropped); B pressed → `map_has(DEATHMATCH)` (0x40, P; T2's name, P1-05) ? U5 `start_boost(160, 1)` : U5 `ping` | – | – | – |
| C10 | `func_808008D8` (every exit) | – | unless `next_is(SUBMARINE)`: `EggSelection::set_option(NO_CYCLE, false)`, `set_collision_mode(1)`, `reset_fall_limits`, `Pitch::set_ideal(0)`, `Roll::set_ideal(0)`, `Pitch::reset_rate`, `Roll::reset_rate`, `Stick::reset_zones`, `reset_size`, `skip_water_surfaces(false)`, `set_offset_height(0)`, U5 `leave_submarine_form`, `BreathBubbles::set_mode(1)`, `set_first_person_ride(false)`, `HitSpheres::restore`, `set_shadow_scale(1)` (this order) | – | – | – |
| C11 | `func_808009B0` (every enter) | floats 0, 1 | unless `previous_is(SUBMARINE)`: U5 `enter_submarine_form`, floats 0 and 1 := 0, gravity 0, terminal −399.99 (G3), `set_collision_mode(9)`, `skip_water_surfaces(true)`, `set_approach_rate(2)`, zone maxima 0 := 0.12, 1 := 1.0, `set_size(90, 70)`, `HitSpheres::save`, sphere 0 radius 70, spheres 1 and 2 radius 0, `set_offset_height(55)`, `BreathBubbles::set_mode(4)`, C4, `set_first_person_ride(true)`, `set_option(NO_CYCLE, true)`, `set_shadow_scale(2)` | – | – | – |
| C12 | `func_80800AEC` (first of every update but rest's and death's spin), `func_80800B0C` (C14) | – | U5 `update_submarine_form` [G4]; `end_spin_out` [G4] | – | – | – |
| C13 | death: `func_80800C1C` (exit), `_E34` (enter), `_E98` (update), `_EE0` (interrupt), ep0; `func_80800B2C`, `_BD8` (the spin form), `_C60` (the debris) | word 0 (+0x15C) | enter: C11 [the player as K&R `s32`]; word 0 := `map_has(DEATHMATCH)` as 0/1; set → `B2C`; else `first_person_off_if_active`, `start_death_in_place(30)` (G3), `C60`. `B2C`: `play_loop_smooth(0x12E, 6)`, C1, `set_speed(0)`, `set_drag(0.9)`, U5 `set_engine_pitch(0.6)`, `set_propeller_speed(1)`, `start_spin_out(0x130, 1.8, 3, 1)`, `StepTimers::set(9, 1.8)`, `start_track(0x19)` (4a music). `C60`: `play_sound(0x413, 1.0, 0x7FFF)`, `play_step_sound(false)`, the position, `create_from_script(position, None, 1, 1, SMOKE)`, ten emitters: `add(type)`, `set_asset_type_from(sprite)`, `run_script(…, DEBRIS)`; in water `spawn_air_bubbles(position, 100, water_height(), 1)` run with `BUBBLES` and the ten again with `DEBRIS_WATER`; else with `DEBRIS_AIR`; `spawn(type)` each (`D_80801840` and the four scripts by symbol, O14). Update: C12 [G4], word 0 → `BD8`, else `update_death_in_place` [G4, assembly checked]. `BD8`: `spin_out_step` [G4, result dropped], `StepTimers::count_down(9, frame_time)` expired → stage F `func_80101180(0x2C4, 0x71, slot)`. Exit: word 0 → B0C else `leave_death_in_place`; C10. Interrupt: `RESPAWN` (0x83, P) → `make_invulnerable(Interrupt::value(0))`, `PlayerModel::set_shown(1)`, `set_state(SUBMARINE_IDLE)`, `set_reply(ACCEPTED)` (this order); else `answer_death_interrupt` | – | word 0 only tested | the music, the sound and the framework call by their stubs |
| C14 | drone: `func_80800F70`, `_F98`, `_FC0`, ep1 | – | exit: `drone_exit` [G4], C10. Enter: C11 [G4], `drone_enter`. Update: C12, C6, `drone_update`. Interrupt: `drone_interrupt` (G6) | – | – | – |
| C15 | cruise: `func_80801004` (exit), `_102C` (animation), `_1130` (enter), `_1188` (update), ep2 | float 0 | `102C`: the controller's animation index; `set_update_mode(2)`; `speed() < 300` → index ≠ 0x12E: `play_loop_smooth(0x12E, 6)`, `set_transition_duration(0.4)`; `set_speed_range(0, 900, 6, 6)`; else index ≠ 0x12F: `(0x12F, 0.45)`, 0.4; `(0, 900, 1.5, 0.45)`. Enter: C11, `102C`, `set_duration_range(0.3, 10)` (G3), `set_duration_scale(1)` (G3), `start_sequence(IDLE)`. Update: C12, `102C`, C7, C8, C6, C9; float 0 == 0 → idle; one `set_state`. Exit: `stop_sequence` [G4], C10 | – | – | – |
| C16 | spin-out and knocked: `func_8080121C` = `_12F0` (exit), `_1244` = `_1318` (enter), `_1284` = `_1358` (update), ep3, ep4 | – | exit: `end_spin_out` [G4], C10. Enter: C11 [G4], `start_spin_out(0x130, 1.8, 3, 1)`. Update: C12, `bubble_trail_default(40, narrow)`, `spin_out_step() == 2` → idle; one `set_state` | – | – | – |
| C17 | knockback: `func_808013C4`, `_13EC`, `_1428`, ep5 | – | exit: `end_knockback` [G4], C10. Enter: C11 [G4], `start_knockback(2)`, `play_knockback_animation(0x12E, 6)` (G3). Update: C12, `bubble_trail_default(40, narrow)`, `knockback_done()` → idle | – | – | – |
| C18 | rest: `func_80801490`, `_14B8`, `_1518`, ep6 | float 0 | exit: `leave_rest` [G4], C10. Enter: C11 [G4], `Pitch::set_ideal(0)`, `enter_rest`, `set_target_velocity(None)`, `set_velocity(None)`, float 0 := 0. Update: C12, `update_rest()` → `form_data::resting_state` (`_badata_entrypoint_34`) | – | – | – |
| C19 | idle: `func_80801578` (= C15's exit), `_15A0`, `_1618`, ep7 | float 0 | enter: C11, index 0x12E → `AnimationController::set_duration(6)`, else `play_loop_smooth(0x12E, 6)`; `start_sequence(IDLE)`, C1. Update: C12, C7, C8, C6, C9; float 0 ≠ 0 → cruise | – | – | – |
| C20 | getters ep0 to ep7 | – | as 4d §4.1 | – | – | – |

**[D] forms.** `_BD8`, `_E98`, `_EE0`, `_1130`, `_13EC`, `_1518` are
`int` without `return`; no caller reads the register (G5): they return
nothing. `_1130`'s `player | 0` is no operation. `_E34` declares the
player `s32` and indexes it as words: word `0x57` is +0x15C, the state's
word 0.

**Exceptions.** O6: none (C2's step is the result). O7: none. O8: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x15C word | scratch word 0 | `spin_death_mut -> &mut u32` (death: the spin form, 0 or 1) |
| +0x16C float | scratch float 0 | `speed_mut -> &mut f32` (every state of the class: the throttle's speed; cleared by the session and the rest) |
| +0x170 float | scratch float 1 | `float_1_mut` (cleared by the session; no reader in the family, kept for the stores) |
| +0x130 `SubmarineForm` | the player's block | U5 |
| step timer 9 | 4c-3 | the spin death's 1.8 s |
| `D_808016E0`, `D_8080172C` … `D_808017CC`, `D_80801840` | ROM: the wake, smoke, debris and bubble scripts, the ten debris parts | by symbol (O14) |
| `D_80801890` … `D_80801900` (8 tables) | code | the getters' `match` |

## 4. Types (ids T…)

```rust
/// T1. The family bounds (4b's music and the framework's send through stand-ins).
pub trait SubmarineBounds: PlayersState + StateMachineWorld + PlayerStatesWorld
    + PlayerInputWorld + PlayerCollisionWorld + AppearanceWorld + PlayerEffectsWorld
    + MovementWorld + ManagerWorld + EngineWorld + SoundWorld + EffectsWorld
    + SubmarineFormBounds(U5) {}
```

No phase enums: no state has a phase byte. The death's word 0 is a
0/1 flag stored from `map_has` (O1 holds for this writer; the word stays
`u32` as the scratch's type, read `!= 0`).

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80800000` | `set_submarine_modes` | ported | C1 |
| F2 | `func_80800030`, `_048` | `throttle_up(frame_time) -> f32`, `throttle_down(frame_time) -> f32` (pure; the unread first argument dropped) | ported | C2 |
| F3 | `func_80800064` | `answer_interrupt_hook` | ported | C3 |
| F4 | `func_808000F0` | `set_turn_rates` | ported | C4 |
| F5 | `func_80800254` | `update_propulsion` | ported | C6 |
| F6 | `func_80800634` | `steer_roll_and_yaw` | ported | C7 |
| F7 | `func_80800768` | `steer_pitch` | ported | C8 |
| F8 | `func_80800834` | `handle_weapons` | ported | C9 |
| F9 | `func_808008D8`, `_9B0` | `leave_submarine_session`, `enter_submarine_session` | ported | C10, C11 |
| F10 | `func_80800AEC`, `_B0C` | `update_form`, `end_spin` (private, one call each) | ported | C12 |
| F11 | `func_80800B2C`, `_BD8`, `_C60` | `start_spin_death`, `update_spin_death`, `burst_into_debris` | ported | C13 |
| F12 | `func_80800C1C`, `_E34`, `_E98`, `_EE0`; ep0 | `death_exit`, `death_enter`, `death_update`, `death_interrupt`; `death_hook` | ported | C13 |
| F13 | `func_80800F70`, `_F98`, `_FC0`; ep1 | `drone_exit`, `drone_enter`, `drone_update`; `drone_hook` | ported | C14 |
| F14 | `func_8080102C`, `_1130`, `_1188`; ep2 | `play_cruise_animation`, `cruise_enter`, `cruise_update`; `cruise_hook` | ported | C15 |
| F15 | `func_80801004` + `func_80801578` | `stop_blinking_exit` (cruise's and idle's exit) | **merged: duplicates** (one item, both aliases) | C15, C19 |
| F16 | `func_8080121C` + `_12F0`, `_1244` + `_1318`, `_1284` + `_1358`; ep3, ep4 | `spin_exit`, `spin_enter`, `spin_update`; `spin_out_hook`, `knocked_hook` | **merged: duplicates** (three items with two aliases each; two getters) | C16 |
| F17 | `func_808013C4`, `_13EC`, `_1428`; ep5 | `knockback_exit`, `knockback_enter`, `knockback_update`; `knockback_hook` | ported | C17 |
| F18 | `func_80801490`, `_14B8`, `_1518`; ep6 | `rest_exit`, `rest_enter`, `rest_update`; `rest_hook` | ported | C18 |
| F19 | `func_808015A0`, `_1618`; ep7 | `idle_enter`, `idle_update`; `idle_hook` | ported | C19 |
| H1 | – (`_bsdrone_entrypoint_3`) | `drone_interrupt_hook` (G6) | thin | – |

50 originals: 42 own items; 8 originals merged into 4 items
(duplicates: F15, F16); none split, deferred or dropped; one thin hook.

**Calls** (as stony's and trex's tables where the same; new here):

| Original | Rust | Level |
|---|---|---|
| `_basub_entrypoint_1`, `_2`, `_3`, `_5`, `_8`, `_9`, `_10`, `_11`, `_12`, `_13`, `_14`, `_15` | U5: `detonate_torpedoes`, `SubmarineForm::boost_speed`, `start_boost`, `ping`, `SubmarineForm::queue_torpedo`, `leave_submarine_form`, `enter_submarine_form`, `set_engine_pitch`, `set_fin_target`, `set_propeller_speed`, `update_submarine_form`, `set_torpedo_mode` | 1 (block methods) / own world fns |
| `_bamovethrust_entrypoint_3`, `_4` | `ThrustMove::set_speed`, `set_drag` (4c-4 F19) | 1 |
| `func_8009BB94`, `func_8009BC34`, `func_8009BC5C`, `func_8009B94C`, `func_8009BA9C`, `baphysics_set_gravity`, `_set_terminal_velocity` | `Physics::speed`, `reset_fall_limits` (R-up `MovementWorld`), `set_approach_rate`, `set_target_velocity(None)`, `set_velocity(None)`, `set_gravity`, `set_terminal_velocity` (4c-4 F5 to F8) | 1 / 4 |
| `func_8009BF5C`, `func_8009BFD8`, `func_8009BFE4`, `func_8009C000`; `baroll_setIdeal`, `_setAngularVelocity`, `_resetAngularVelocity`; `yaw_get`, `yaw_getIdeal`, `yaw_setIdeal`, `yaw_setVelocityBounded` | `Pitch::set_ideal`, `ideal`, `set_rate`, `reset_rate`; `Roll::set_ideal`, `set_rate`, `reset_rate`; `Yaw::get`, `ideal`, `set_ideal`, `set_bounded_speed` (4c-4 `movement_pose.md`) | 1 |
| `bastick_getX`, `_getY`, `_setZoneMax`, `_resetZones` | `Stick::x`, `y`, `set_zone_max`, `reset_zones` | 1 |
| `bakey_held`, `bakey_pressed` with 8, 2, 1, 9 | `Buttons::held(A)`, `pressed(L)`, `pressed(Z)`, `pressed(B)` (`bt_input`'s `ControllerButton`, the same order as the game's) | 1 |
| `player_inWater`, `player_isStable`, `func_800A3048` | `Player::in_water`, `is_stable`; `size_factor` (4c-2 common F3; R-up) | 2 / 4 |
| `_bafpctrl_entrypoint_3`, `_18`, `_19` | `FirstPerson::look_scale`; `set_first_person_ride(on)`, `first_person_off_if_active` (4c-6 F9, F20, F19; R-up) | 1 / 4 |
| `func_800947EC`, `func_800961AC`, `func_800959C8`, `func_80095A40`, `func_80095964`, `func_800964DC` | `EggSelection::set_option(NO_CYCLE, on)`; `set_collision_mode` (R-up); `set_size`, `reset_size`, `skip_water_surfaces`, `water_height` (4c-4) | 1 / 4 |
| `func_8009E474`, `func_8009E4AC`, `func_8009E55C` | `HitSpheres::restore`, `save`, `set_radius` | 1 |
| `func_80092864`, `func_80093360`, `func_80093370` | `PlayerModel::set_shadow_scale`, `set_offset_height`, `set_shown` (4c-5 `model.md` F2) | 1 |
| `func_800910BC`, `func_800914FC` | `BreathBubbles::set_mode`, `bubble_trail_default(speed, wide)` (4c-5 `breath_and_dust.md` F4, F5; R-up `PlayerEffectsWorld`) | 1 / 4 |
| `func_800909CC`, `func_80090A2C` | `start_sequence(BlinkSequence::IDLE)`, `stop_sequence` (4c-5 `face.md`) | 4 |
| `func_8009DB04`, `func_8009D9D4` | `play_sound`, `play_step_sound(false)` (4c-5 `sounds.md` F7, F15) | 4 |
| `func_8009C128` | `PlayerPosition::get` (4c-4 F22) | 1 |
| `func_8009BDAC`, `func_80099A34`, `func_80099A58`, `func_800995B8` | `Player::make_invulnerable` (4c-2 vitals F25); `Interrupt::value(0)`, `word(0)`; `set_hit_origin` (4c-3) | 2 / 1 / 4 |
| `func_8009E6EC`, `func_8009E830`, `func_8009E74C`, `func_8009E77C`, `func_80099B94`, `bs_setState`, `func_8009FFD8` | `StateMachine::interrupt`, `set_reply`, `next_is`, `previous_is`; `answer_interrupt`, `set_state`, `set_modes` | 1 / 4 |
| `_batimer_set`, `_batimer_decrement` | `StepTimers::set(9, 1.8)`, `count_down(9, frame_time)` | 1 |
| `_baspin_entrypoint_1`, `_2`, `_3`; `_babounce_entrypoint_3`, `_4`, `_5`, `_9` | `end_spin_out`, `start_spin_out`, `spin_out_step`; `end_knockback`, `start_knockback`, `play_knockback_animation`, `knockback_done` (4c-4 `collision_knockback.md` F4 to F7; R-up `PlayerCollisionWorld`) | 4 |
| `_basudie_entrypoint_8`, `_9`, `_10`, `_11`; `_bsdrone_entrypoint_0` to `_3`; `_bsrest_entrypoint_14`, `_16`, `_20`; `_badata_entrypoint_34` | `leave_death_in_place`, `start_death_in_place`, `update_death_in_place`, `answer_death_interrupt`; `drone_*`; `leave_rest`, `enter_rest`, `update_rest`; `form_data::resting_state` (4c-3) | 4 |
| `baanim_getAnimCtrlPtr`, `anctrl_getIndex`, `anctrl_setDuration`, `func_8008B1C8`, `baanim_playForDuration_loopSmooth`, `baanim_setDurationRange`, `func_8008C9F0`, `func_8008CA30`, `func_8008CA4C` | `PlayerAnimation::controller_mut` → `AnimationController::animation_id`, `set_duration`, `set_transition_duration` (`bt_render`); `play_loop_smooth`, `set_duration_range`, `set_speed_range`, `set_duration_scale`, `set_update_mode` (4c-5 `animation.md`) | 1 |
| `func_800EA068` | `ManagerWorld::map_has(MapOptions::DEATHMATCH)` (P, 4b-1; T2's name for bit 6, P1-05) | 4 |
| `func_800FC660` | `MusicWorld::start_track` (4a) | 4 |
| `func_80101180` | stage F's call by its stub (as U3's C19) | 4 |
| `func_800B5BE4`, `func_800B53A4`, `func_800BA670`, `func_800BA77C`, `func_800BA22C`, `func_800BABB8`, `func_800BBCB8` | `bt_render::particles`: `move_slot_emitter`, `ParticleManager::add`, `Emitter::set_asset_type_from`, `set_initial_rotation`, `spawn`, `run_script`, `create_from_script` (through 4a's `ParticleWorld`) | 4 |
| `_fxairbub_entrypoint_1` | L5 `spawn_air_bubbles -> EmitterId` (L5 `water_presets.md` F2) | 4 |
| `func_800D8FF8`, `func_800DC178` | `EngineWorld::frame_time`, `rng_mut().next_float_in` | 4 |
| `func_800F10B4`, `func_800F1214`, `func_800F1344`, `func_800F0D50`, `func_800F1DCC`, `mlAbsF` | `bt_core`: `remap_clamped`, `lerp`, `remap_clamped_mirrored`, `clamp_f32`, `signed_angle_difference`, `f32::abs` | – |

## 6. The cut

One file `submarine/states.rs`: views, bounds, F1 to F8, the session
(F9, F10), then the states in getter order (ep0 to ep7) with each
state's helpers beside it (F11 with the death, F14's animation with the
cruise), the merged exits beside their first user, H1 last. Longest
function: C6 (`update_propulsion`, 70 lines of C), one function with
the original's two branches; no split.

## 7. Idioms

- The updates of cruise, spin-out, knockback, rest and idle: `let mut
  next = PlayerStateId::NONE`, one `set_state` at the end (as the
  original); the death's and the drone's updates have none.
- C6 reads `boost_speed()` up to three times, as the original (the
  block does not change between).
- The propeller, pitch and fin setters of U5 are block methods; C6 gets
  the player's block once per call and keeps it only between world
  calls (R-local).
- The death's spin flag: `*spin_death_mut(scratch) = world.map_has(…) as u32`.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | states (G8, Q-4dS1-13) | `SUBMARINE_DEATH` 0x12E, `_DRONE` 0x130, `_CRUISE` 0x12C, `_SPIN_OUT` 0x12D, `_KNOCKED` 0x83 (the class's knocked state in `form_data`), `_KNOCKBACK` 0x46, `_REST` 0x12F, `_IDLE` 0x131 |
| N2 | interrupt 0x85 (sent by the minisub challenge, `ch/minisubgame.c`, with word 0 = 1 at its start, 0 at its end) | `InterruptId::FAST_TORPEDOES` (P) |
| N3 | interrupt 0x83 (sent by the shooting games' controller, `ch/fpsgame.c`, with a float: the invulnerability's time) | `InterruptId::RESPAWN` (P) |
| N4 | map option 0x40 (in the submarine's multiplayer arena: spin death, B boosts) | `MapOptions::DEATHMATCH` (P, 4b-1; T2's name for the same bit, P1-05) |
| N5 | the module's vocabulary | **throttle** (A held: the speed in float 0), **boost** (B in the arena: a speed cap and a time, U5), **ping** (the sonar, U7), **fins** (the bones 0x41, 0x43 the pitch turns, U5) |

## 9. For the specification and the adapter

- `bssub.toml`: one spec for the 50 functions; the getters' tables.
- Specials: float 0 at 0, ±ε, the cap and above; `boost_speed` 0 and
  160; stick x and y at −1, 0, 1 and between; the pitch ideal at 180 and
  ±ε; the frame time 0 (C6 divides by it: the original's division by
  zero gives an infinity that `remap_clamped` clamps, a case for the
  spec); the look scale 0.1 and 1.
- C6's draws: one per frame on each path; the order is the call order.
- The death's two forms: option 0x40 set and clear; step timer 9 at 1.8
  and at its expiry frame.

## 10. Considered and rejected

- **One state module per state** (as `bs/` splits elsewhere): the TU is
  one family; one file follows the mapping.
- **Dropping F10's wrappers (calling U5 and 4c-4 directly):** they are
  originals with their own symbols; kept as one-line private functions
  so that the alias check and the logs see them.
- **A bool for the death's word 0:** the scratch is the machine's words;
  the reader tests `!= 0`.
- **`MapOptions::SUBMARINE_ARENA` (P)** (the plan's first name for bit
  6): 4b-1 declares the bit once as T2's `DEATHMATCH` (P1-05; part A's
  round 2).

## 11. Open questions (ids Q-4dT3-…)

- **Q-4dT3-11 (to 4c-3, 4b).** Names N2, N3 (`InterruptId`) and N4
  (`MapOptions`). Recommended: accept as (P); they join Q-4dT3-4.
  **Answered (2026-11-18, P1-04):** N2 and N3 (`InterruptId`) accepted as (P) into 4c-3's block; N4 declared by 4b-1 in `MapOptions` as (P) (P1-05).
  4b-1's name for bit 6 is T2's `DEATHMATCH` (part A, round 2); N4 and C9, C13 read it so.
- N1 joins Q-4dT3-3.

## 12. Checks

- [x] The C of all 50 functions read; each once in §5.
- [x] G4 claims: in the C; three in the assembly (C12, C13).
- [x] Merges stated as duplicates (F15, F16).
- [x] Draws: C6; conversions: C6 (cannot stop).
- [x] No initialised data in the source (ROM by symbol).
- [x] Declarations compile (`src/submarine/states.rs`).
