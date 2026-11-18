# Plan: actors::transformations::golden_goliath (from bs/statue.c, ch/gold/statue.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions: `stony.md` §1, §11.

## 1. Summary

The Golden Goliath of Mayahem Temple (class 7, `StateClass::GOLDEN_GOLIATH`):
eight player states (drone 0xFE, jump 0xFB, kick 0xFC, rest 0x70,
timeout 0xFD, return 0xF8, idle 0xF9, walk 0xFA), the session (hit
spheres, zones, size, shadow, lights, the egg option), the 75-second
countdown in timer slot 2 (kept across the drone and the rest, saved in
the handover between sessions) and the golden statue actor kind
(`ch/gold/statue.c`): wrapped in Mumbo's magic while the spell runs,
it hands control to the player (interrupt 0x3F at its position), then
stands in and tells the goliath, by interrupt 0x82, when he is back at
it (B there ends the form early: state 0xF8).

Shape: `golden_goliath/mod.rs` (the states in the 4d §4.1 family form:
hooks, getters, `enter_/leave_golden_goliath_session`, `GoliathBounds`)
and `golden_goliath/statue.rs` (the kind: its `ActorInfo<W>` entry and
five hooks and helpers, the `MagicEffect` in the kind's data block 1).
The countdown helpers are private functions of `mod.rs`; two are the
interface's entry points (`TransformationsWorld::start_goliath_timer`).

## 2. Contract (ids C…)

"G4" as in `trex.md` §2 (checked in the C; `func_80800790`'s call in the
assembly of `oracle_build/us`: the delay slot reloads `$a0` with the
player on both paths).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `func_80800000` (drone, rest, session leave) | – | `timer_running(GOLIATH)`; changes only when it differs from `enable`: `enable_timer(GOLIATH, enable)` | – | `enable` 0/1 literals [O1] | – |
| C2 | `func_80800050`, `_078`, `_09C` | – | `timer_display` as `f32`; `timer_expired`; `timer_running`. **[D] `_078` and `_09C` are `int` without `return`: the callee's `$v0` is the result the callers test** (DECOMP_NOTES) | – | – | – |
| C3 | `func_808000C0`, `bsstatue_entrypoint_1` (4c-2 `ba/duo` through `start_goliath_timer`), session enter | – | `start_timer(GOLIATH, time, display)` with the display the time **converted to an integer** and stored as the callee's halfword, then `enable_timer(true)`; ep1: time 75 | **stop: `truncate_to_i32` of the time** (O9: the stopping input is the handover's saved value; domain 0 to 75) | – | – |
| C4 | `func_80800104` (idle, walk) | word 3 (+0x168) | `frame_counter()`; equal to word 3 | – | word any | – |
| C5 | `func_80800130`, `func_808001FC` (session) | word 3, flags | leave (unless `next_is(GOLDEN_GOLIATH)`): egg option off, `HitSpheres::restore`, `pop_zones`, `reset_size`, probe top 0, `set_zoom_scales(1, 1)`, shadow 1, skip water off, `PlayerLightQuery::set_active(true)`, `FloorTint::set_mode(-1)`, `set_statue_value(C2's time)`, C1(false). Enter (unless `previous_is`): flag 0x40 cleared, `save`, sphere 0 radius 150 height 80, sphere 1 160 / -90, `set_zoom_scales(1.5, 1)`, `push_zones`, zone maxima 0.12 and 1.0 (G3), `set_size(200, 110)` (G3), probe top 200, shadow 3.5999908, not running → C3 with `statue_value()`, skip water on, lights inactive, floor tint mode 0, egg option on, word 3 := `frame_counter() - 1` (wrapping) | `- 1` wraps at 0 | – | – |
| C6 | `bsstatue_entrypoint_0` (jump, kick, idle, walk updates) | flag 0x3F | C2's time ≤ 1.0 → flag 0x3F set [`func_80800050` called without arguments, G4] | – | – | – |
| C7 | `func_808003B4` (the interrupt of six states), `func_80800D20` (timeout's) | word 3, word 2 | `interrupt()`: 0x20, 0x21, 0x23, 0x24, 0x2D, 0x2E, 0x51, 0x52 → `set_reply(IGNORED)`; `GOLIATH_AT_STATUE` (0x82) → word 3 := `frame_counter()` [an argument too many dropped, G4], `set_reply(ACCEPTED)`; else `answer_interrupt`. D20: `CODE_81` → `Interrupt::word(0)` = 0x11E8 → word 2 += 1 (wrapping); `ACCEPTED`; else C7 | word 2 + 1 wraps | interrupt any | – |
| C8 | drone: `func_80800474`, `_4B4`, `_4F4`, ep2 | – | exit: `Drone::is_walking` → C1(true); `drone_exit`; session leave. Enter: session enter, `drone_enter`, `is_walking` → C1(false). Update: `drone_update`; C2 expired → timeout; `set_state` | – | – | – |
| C9 | jump: `func_8080054C` (phase setter), `func_80800790`, `_7D4`, `_81C`, `_84C`, ep3 | byte 0, flag 0x2D | setter: byte 0 := phase first; 1: the controller (reset, index 0x1EF, duration 1.2, subrange 0 to 0.2833, once, start), modes (1,1,3,6), target speed 0, a stick distance → ideal yaw := stick angle; 2: `set_end_and_duration(0.4656, 0.8)`, target yaw := ideal, C12, velocity (ideal, target speed), vertical velocity 710, gravity -2400; 3: end 0.5456 over 8; 4: sphere 2 radius 250 height -180 bone 2, flag 0x2D set, end 1 over 1.2; 5: `settle_steps`, flag 0x2D cleared, sphere 2 radius 0, target speed 0; 0: `reset_gravity`, flag 0x2D cleared. `790` (air control): flag `FALL_HANDLED` (0x0F) → `Physics::stop_horizontal`, else C12 [G4, assembly checked]. Exit: session leave, setter 0, the next state idle → target speed 0. Enter: session enter [G4], byte 0 := 0, setter 1. Update: C6, `velocity()`, (A released and y > 0) or not `learned(AbilityId(0x0A))` → `reset_gravity`; 1 stopped → 2; 2: 790, stopped → 3; 3: 790, `about_to_land(0x5A)` → 4; 4: 790, stable → 5; 5: stopped → idle | – | phase byte any | the `||` short-circuits (the ability test only when the first part is false) |
| C10 | kick: `func_808009C0`, `_A24`, `_AA8`, ep4 | flag 0x2B | exit: sphere 2 height 0, bone 3, radius 0, flag 0x2B cleared, session leave. Enter: session enter [G4], sphere 2 radius 110 bone 3, `play_once_smooth(0x1F0, 1.3)`, modes (1,1,2,2), target speed 0. Update: C6 [G4]; `is_at(0.05)` → `play_sound_random_pitch(0x4A1, 0.88, 0.92, 7000)`; 0.4 → (0x632, 0.6, 0.65, 12000); 0.85 → (0x4A1, 0.94, 0.98, 6000) (G3); 0.5 → flag 0x2B cleared; 0.3597 → set; stopped → idle | – | – | – |
| C11 | rest: `func_80800C64`, `_C98`, `_CCC`, ep5 | – | exit: C1(true), `leave_rest`, session leave; enter: session enter, `enter_rest`, C1(false); update: `update_rest` [G4] → `state_after_rest` | – | – | – |
| C12 | `func_80800BEC` (stick speed) | – | `zone_position`, `zone`: 0 → 0; 1 → `lerp(position, 100, 650)`; others nothing | – | – | – |
| C13 | timeout: `func_80800D84` (end), `_DB8` (phase setter), `_EAC`, `_ED4`, `_F3C`, ep6 (interrupt C7's D20) | byte 0, word 2, flag 0x40 | end: `return_to_map` [G4], `TransitWorld::pop_return_point`, flag 0x40 set. Setter: byte 0 := phase; 1: `play_loop_smooth(0x1EE, 6.5)`, modes (1,1,2,2), target speed 0, `set_velocity(None)`, word 2 := 0; 2: H1 (farewell); 3: end. Enter: session enter, `disable_marker_collision`, the dialog 0x11E8 once (`_badialog_entrypoint_4`, 4b F112, with 4 and 0x51) started → setter 1, else 2. Update: C15 [G4]; 1: word 2 ≠ 0 → 2; 2: `is_at(0.9)` → 3. Exit: `enable_marker_collision` [G4], session leave | – | – | the dialog call's result |
| C14 | return: `func_80800FCC`, `_FEC`, `_1060`, ep7 | – | exit: session leave [G4]; enter: session enter, H1; update: C15, `is_at(0.9)` → C13's end. **No `set_state`** in this update or the timeout's (as the original) | – | – | – |
| C15 | `func_8080147C` (cues) | – | `is_at(0.16)` → `play_sound(0x632, 0.8, 12000)`; 0.39 → (0.7, 16000); 0.74 → (0.6, 20000) | – | – | – |
| C16 | idle: `func_808010B4`, `_10D4`, `_1144`, ep8 | – | exit: session leave [G4]. Enter: session enter, `play_loop_smooth(0x1EE, 6.5)`, modes (1,3,1,2), bounded yaw (300, 3.5), target speed 0. Update: C6; `wants(EnterFirstPerson)` → `drone_state(Look)`; zone 1 → walk; B → C4 ? return : kick; A → jump; C2 expired → timeout | – | – | – |
| C17 | walk: `func_80801218`, `_1238`, `_12E8`, ep9 | word 1 (+0x160) | enter: session enter, `play_loop_smooth(0x1E5, 1.38)`, modes (2,3,1,2), bounded (300, 3.5), duration range (0.3, 4), speed range (100, 650, 2, 0.9), duration scale 1, word 1 := 0. Update: C6 [G4]; `step_variant_at_frame(0.4917, 3)`, `(0.9917, 4)`; at either frame: word 1 = 0 **and** a draw < 0.55 → word 1 := 1, `play_sound(0x4A1, next_float_in(0.88, 0.96), 5000)`; else word 1 := 0; C12; zone 0 and `slower_than(3.0)` (G3) → idle; B, A, expired as C16 | draws: one or two per step frame | word 1 any | the draws' order |
| C18 | ch: `func_80800000`, `_094` (the magic), `_0B4` (draw) | block 1 | `000`: sprite := `spell_target(pad 2)` (wave 5 `mumbo_pad`); `create_magic_effect(actor, 1, 45, sprite)`; the block's effect: `reset_magic_effect`, `set_scale(0.65)` (G3), `progress_flag(0x57C)` clear → `begin_magic_fade_in(3.0)`, set → `(0.25)` (G3). `094`: `free_magic_effect(actor, 1)`. Draw: `set_standard_draw(actor, list)`; an effect: `alpha()`, `draw_magic_effect(effect, list)`, the env colour (`func_800DF5D8`, 4b manager NEW) with green `alpha × 0.5 + 128` **converted to an integer** | the conversion cannot stop (an `i32` alpha) | – | – |
| C19 | ch: `func_80800150` (state) | actor state, bits | `play_animation(actor, state)`; 2: kit `subaddieDll_entrypoint_4(true)`, `set_model_keeping_animation(0x673, …)`, `main_enter_pod_with_node_camera(marker, None, 2 or 8 by flag 0x57C, 0x20)`, the framework's send `func_80101180(0x2B0, 0xBB, 2)`, C18, `func_80090734(2, position)`; 3: global flag 0x57C := 1; 5: `main_release_pod(false)`, C18's free, `send_interrupt_at_with_value(main, SPLIT_OFF_GOLDEN_GOLIATH, position, yaw)`, progress flag 0x9DE cleared, `release_resources`, actor byte +0x65 bit 0 cleared; 6: +0x64 bit 0 → the same release and clear; 7: `set_model_keeping_animation` | – | state 2 to 7 (callers' literals) | – |
| C20 | ch: `func_808002C8` (first update) | – | `route_at_position` [G4, result unused]; player sense `transformation()` = 0xE → C19(6); else flag 0x9DE cleared, cutscene director `_glcutDll_entrypoint_20()` → C19(7) | – | – | – |
| C21 | ch: `func_8080032C` (magic frame) | block 1 | marker bit `unk7C_12`: bone 2's position (kit skeleton), `update_magic_sphere(175, 0, 20, …)`, `update_magic_column(150, 150, 21, 35, …)`, `(150, 100, 36, 45, …)` with the three ROM vectors and the bone, `update_magic_effect`; state 2, `time_left() == 0` and `fade_in_magic_effect(2.0)` → `begin_magic_steady(1.0)`, C19(3 or 4 by 0x57C) | **no effect in block 1: the original reads through null: panic, DEVIATIONS** | – | – |
| C22 | ch: `func_80800528` (update), `chgoldstatue_entrypoint_0` (the kind's entry) | – | actor not dying: 1: `keep_out_of_cylinder(position, 240, 0, 100, mask 14)`, flag 0x9DE → C19(2); 2: C21; 3: `has_passed(0.35)` → `chglowbo_entrypoint_6` (no arguments); timer < 0.38 → loop; passed 0.38 → quick sound (ROM record) else `first_passed(ROM times)` → quick sound, else the second list → another; passed 0.39 → progress flag 0x9DF set, `begin_magic_fade_out(3.0)`; C21; stopped → C19(5); 4: C21, timer < 0.38 → loop, quick sound at 0.38, passed 0.34 → fade out (0.25), flag 0x9DF; else passed 0.39 → C19(5); 5: not in territory → C19(6); 6: in territory → `send_interrupt(main, GOLIATH_AT_STATUE)`; loop: kit audio loop 4 and 7 (the actor's byte +0x6C) | – | state any (unnamed: no arm) | ROM records by symbol (O14) |

Exceptions: none to O6, O7, O8.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x15C byte | scratch | `phase` / `set_phase` (G2): the jump's and the timeout's |
| +0x160 word | scratch | `step_sound_mut -> &mut u32` (walk: a sound played at the last step) |
| +0x164 word | scratch | `dialog_ends_mut` (timeout: the dialog's end count) |
| +0x168 word | scratch | `statue_frame_mut` (the frame of the last 0x82) |
| timer slot 2 | 4b timers | `TimerSlot::GOLIATH` (P, a demand on 4b g2's constants) |
| the handover's statue value | 4c-2 `PlayerHandover` | the time left between sessions |
| the statue's block 1 | the kind's data | `MagicEffect` (L5 T21) in a `KindBlock` |
| `D_808015A0` … (8 tables) | code | the getters' `match` |
| `D_80800890` … `D_80800990` (ch) | ROM: the sound records, the time lists, the vectors, the animation table, the kind's descriptor | by symbol (O14); no value in the source |

## 4. Types (ids T…)

```rust
/// T1 [G1]. The jump's phases: crouch, rise, fall, stomp, landed; 0 the exit's call.
enum JumpPhase { Ended = 0, Crouch = 1, Rising = 2, Falling = 3, Stomp = 4, Landed = 5 }
/// T2 [G1]. The timeout's phases: waiting for the dialog, the farewell, the end.
enum TimeoutPhase { Dialog = 1, Farewell = 2, End = 3 }
/// T3 [O2]. The statue kind's states (`unk70_10`): 1 waiting, 2 awake, 3 and 4 the spell
/// (first time / again, flag 0x57C), 5 handing over, 6 standing in, 7 in a cutscene.
enum StatueState { Waiting = 1, Awake = 2, SpellFirst = 3, SpellAgain = 4, HandOver = 5, StandIn = 6, Cutscene = 7 }
/// T4. The family bounds.
pub trait GoliathBounds: PlayersState + StateMachineWorld + PlayerStatesWorld + PlayerInputWorld
    + PlayerCollisionWorld + PlayerEffectsWorld + MovementWorld + ProgressWorld(4b) + EngineWorld
    + TimerWorld(4b) + CameraWorld(4b, R-up) + TransitWorld + DialogWorld(4b) + MusicWorld(4a) {}
/// T5. The kind's bounds: `ActorWorld` + `EffectsWorld` (L5) + `PhysicsWorld` (L9) + the kit (4a g3)
/// + `CameraWorld` (L1's pod) + `ProgressWorld` + `StateMachineWorld` + wave 5's cutscene and
/// mumbo pad up-calls.
```

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80800000`, `_050`, `_078`, `_09C`, `_0C0`, `_104` | `set_timer_enabled`, `time_left`, `timer_expired`, `timer_running`, `start_countdown(time)`, `statue_signal_this_frame` (private) | ported | C1 to C4 |
| F2 | `bsstatue_entrypoint_1` | `start_goliath_timer` (forwarded by `TransformationsWorld`) | ported | C3 |
| F3 | `func_80800130`, `_1FC` | `leave_golden_goliath_session`, `enter_golden_goliath_session` | ported | C5 |
| F4 | `bsstatue_entrypoint_0` | `mark_time_running_out` (private; the name ep0 is an entry point only by its table name: no outside caller) | ported | C6 |
| F5 | `func_808003B4`, `_D20` | `answer_interrupt_hook`, `timeout_interrupt` | ported | C7 |
| F6 | `_474`, `_4B4`, `_4F4`; ep2 | `drone_exit`, `drone_enter`, `drone_update`; `drone_hook` | ported | C8 |
| F7 | `_54C`, `_790`, `_7D4`, `_81C`, `_84C`; ep3 | `set_jump_phase`, `steer_in_air`; `jump_*`; `jump_hook` | ported | C9 |
| F8 | `_9C0`, `_A24`, `_AA8`; ep4 | `kick_*`; `kick_hook` | ported | C10 |
| F9 | `_BEC` | `apply_stick_speed` | ported | C12 |
| F10 | `_C64`, `_C98`, `_CCC`; ep5 | `rest_*`; `rest_hook` | ported | C11 |
| F11 | `_D84`, `_DB8`, `_EAC`, `_ED4`, `_F3C`; ep6 | `end_goliath`, `set_timeout_phase`; `timeout_*`; `timeout_hook` | ported | C13 |
| F12 | `_FCC`, `_FEC`, `_1060`; ep7 | `return_*`; `return_hook` | ported | C14 |
| F13 | `_10B4`, `_10D4`, `_1144`; ep8 | `idle_*`; `idle_hook` | ported | C16 |
| F14 | `_1218`, `_1238`, `_12E8`; ep9 | `walk_*`; `walk_hook` | ported | C17 |
| F15 | `_147C` | `play_stomp_cues` | ported | C15 |
| H1 | – (the five calls `DB8` phase 2 and `FEC` share) | `play_farewell` (private, no alias) | helper (O7: one call each) | C13, C14 |
| H2 | – (`_bsdrone_entrypoint_3`) | `drone_interrupt_hook` (G6) | thin | – |
| K1 | ch `chgoldstatue_entrypoint_0` | `statue::golden_statue_entry<W>() -> ActorInfo<W>` (update K7, alternative update the framework's `func_80105834`, draw K3, first update K5, the framework's `func_80107C2C`; the rest of the ROM descriptor) | ported | C22 |
| K2 | ch `func_80800000`, `_094` | `wrap_in_magic`, `unwrap_magic` | ported | C18 |
| K3 | ch `func_808000B4` | `statue_draw` (a `DrawHook<W>`) | ported | C18 |
| K4 | ch `func_80800150` | `set_statue_state(world, actor, StatueState)` | ported | C19 |
| K5 | ch `func_808002C8` | `statue_first_update` | ported | C20 |
| K6 | ch `func_8080032C` | `update_statue_magic` | ported | C21 |
| K7 | ch `func_80800528` | `statue_update` | ported | C22 |

58 originals (50 + 8): 58 ported, none merged, split, deferred or
dropped; one helper (H1), one thin hook. Compiled in
`workers/p4d/t3/src/golden_goliath/{mod,statue}.rs`.

**Calls** (as stony's and trex's tables where the same; new here):

| Original | Rust | Level |
|---|---|---|
| `func_800CE88C`, `_CE8D8`, `_CEA84`, `_CEAA8`, `_CEAD0` | 4b g2 `timers.md`: `enable_timer`, `start_timer(slot, time, display: i16)`, `timer_display`, `timer_running`, `timer_expired` (via 4b's `TimerWorld`; R-up there if missing) | 4 |
| `func_8009EA7C`, `func_8009EB00` | `PlayerHandover::statue_value`, `set_statue_value` (4c-2 `handover.md` F1) | 3 |
| `func_8001211C` | `EngineWorld::frame_counter` | 4 |
| `func_800A25DC`, `func_800A2018` | `PlayerLightQuery::set_active`, `FloorTint::set_mode` (`bt_render::lighting::player`, the player's blocks; 4c's lighting glue, R-lower) | 1 |
| `baflag_*` | `PlayerFlags::set`, `clear`, `is_true` with `NO_TALK` 0x3F (P), `GOLIATH_EXPIRED` 0x40 (P), `STATUE_KICK` 0x2B, `STATUE_STOMP` 0x2D (P, this group), `FALL_HANDLED` 0x0F | 1 |
| `func_80099A58` | `Interrupt::word(0)` (4c-3 F4) | 1 |
| `func_8008D544` | `learned(world, AbilityId(0x0A))` (4c-2 conditions F2) | 4 |
| `func_8009B7C0`, `func_8009BA9C` | `Physics::stop_horizontal`, `set_velocity(None)` | 1 |
| `func_8008E944`, `_E95C` | `disable_marker_collision`, `enable_marker_collision` (4c-4 F8; R-up `PlayerCollisionWorld`) | 4 |
| `_badrone_entrypoint_31` | `Drone::is_walking` (4c-3 drone F16) | 1 |
| `_badialog_entrypoint_4` | 4b g4 `dialog.md` F112 (once per flag) | 4 |
| `func_800A05DC`, `func_8009EBD0` | `return_to_map`; `TransitWorld::pop_return_point` (4c-3 machine.md) | 4 |
| `func_800FC660` | 4a `MusicWorld`'s method for it (4c interface row 1219) | 4 |
| `func_8009DB04`, `func_800DC178` | `play_sound`; `Rng::next_float_in` | 4, – |
| ch `_sumumbofx_entrypoint_*` | L5 `mumbo_magic.md` F1, F2, F3, F7, F10, F11, F12, F14, F15, F21, F22 (`create_magic_effect`, `free_magic_effect`, `reset_magic_effect`, `fade_in_magic_effect`, `update_magic_column`, `update_magic_sphere`, `draw_magic_effect`, `update_magic_effect`, `begin_magic_steady`/`fade_in`/`fade_out`, `MagicEffect::alpha`, `time_left`, `set_scale`) | L5 |
| ch `_sudeflect_entrypoint_1` | L9 `deflect.md` `keep_out_of_cylinder` (`PhysicsWorld`) | L9 |
| ch `_capod_entrypoint_13`, `_14` | L1 `pod.md` `main_enter_pod_with_node_camera`, `main_release_pod(false)` | L1 |
| ch `func_80102424`, `_801032B0`, `_8010381C`, `_80101870`, `_80101DDC`, `_80101E14`, `_80101E4C`, `_80101F24`, `_80100094`, `_80101180` | 4a g1 `play_animation`, `set_model_keeping_animation`, `release_resources`, `set_standard_draw`, `is_stopped`, `has_passed`, `first_passed`, `timer`; the kind block; stage F's send | 4a |
| ch `func_8010C500`, `_8010D278`; `_subaddieDll_entrypoint_1`, `_4`; `_subaddieskeleton_entrypoint_2`; `_subaddieaudioquick_entrypoint_2`, `_3`; `_subaddieaudioloop_entrypoint_4`, `_7` | 4a g3 `player_in_territory`, `PlayerSense::transformation`; the kit (`route_at_position`, …; the 5-0 interface's kit rows) | 4a |
| ch `_chmumbopad_entrypoint_0`, `_glcutDll_entrypoint_20`, `_chglowbo_entrypoint_6` | wave 5 up-calls: `spell_target` (5-0 interface row 751), the cutscene director's, the glowbo's (4d interface row 1808) | 5 |
| ch `func_800F7D38`, `func_800F7B9C`, `func_800F54E4` | `send_interrupt_at_with_value`, `send_interrupt`, `main_player` | 4 |
| ch `func_800DA298`, `_DA3B8`, `_DA524`, `_DA544`, `func_800DF5D8`, `func_80090734` | progress flag, `set_global_flag`, clear, set (4b); 4b manager's NEW env colour; 4c `PlayerWorld` row 1974 | 4 |

## 6. The cut

`golden_goliath/mod.rs`: constants and views, the countdown helpers
(F1, F2, F4), the session (F3), the interrupts (F5), then the states in
getter order (ep2 to ep9), F9 and F15 beside their first user, H1, H2.
`golden_goliath/statue.rs`: K1 to K7. Longest function: the jump's
setter (C9, 45 lines of C), kept as one `match`.

## 7. Idioms

- The single `set_state` where the original has one; **none** in the
  timeout's and the return's updates (C14).
- The timer wrappers' missing `return` (C2) is a returned `bool` in Rust.
- `start_countdown`'s halfword display: `truncate_to_i32(time) as i16`
  (the callee's store).
- K4's `match` has no `_` arm effects (other states do nothing but the
  animation).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | states (G8, Q-4dS1-13) | `GOLDEN_GOLIATH_DRONE` 0xFE, `_JUMP` 0xFB, `_KICK` 0xFC, `_REST` 0x70, `_TIMEOUT` 0xFD, `_RETURN` 0xF8, `_IDLE` 0xF9, `_WALK` 0xFA |
| N2 | interrupt 0x82 (sent by the statue each frame the player is in its territory) | `InterruptId::GOLIATH_AT_STATUE` (P) |
| N3 | flags 0x2B, 0x2D (read by 4c-6's attack classifier as attacks 0xE and 0x10), 0x3F, 0x40 | `STATUE_KICK`, `STATUE_STOMP` (P), 4c-2's `NO_TALK`, `GOLIATH_EXPIRED` (P) |
| N4 | timer slot 2 | `TimerSlot::GOLIATH` (P) |
| N5 | game flags 0x57C (`FLAG_57C_MAGIC_SUMMON_GOLDEN_GOLIATH`), 0x9DE, 0x9DF | `GOLIATH_SUMMONED_BEFORE`, `GOLIATH_SPELL_CAST`, `GOLIATH_SPELL_DONE` (P, Q-4dT3-4) |

## 9. For the specification and the adapter

- `statue.toml` (states) and `chgoldstatue.toml` (the kind).
- Specials: phase bytes 0 to 5 and 0xFF; word 3 equal to the frame
  counter and one off; word 2 at `0xFFFFFFFF`; the time left 1.0 and
  1.0 ± 1 ulp (C6), 0 and 75 (C3).
- The walk's draw: the first draw at 0.55 and its neighbours.
- The kind: block 1 present and absent (C21's panic case
  `should_panic`); each state 1 to 7 and 8.

## 10. Considered and rejected

- **The kind in its own module outside `golden_goliath`:** the mapping
  puts both TUs in one module; a submodule keeps that.
- **A `bool` for the countdown's `enable`:** taken (O1: every caller
  passes 0 or 1); recorded.
- **Merging H1 with the timeout setter's phase 2:** the setter stores
  the phase byte first, the return's enter does not.

## 11. Open questions (ids Q-4dT3-…)

- **Q-4dT3-9 (to 4b g2).** `TimerSlot::GOLIATH` (2) and the timer
  functions through 4b's `TimerWorld` (methods `enable_timer`,
  `start_timer`, `timer_display`, `timer_running`, `timer_expired`).
  Recommended: 4b adds them if its trait lacks them.
  **Answered (2026-11-18, P4-05):** applied to 4b-2's plan: `TimerSlot::GOLIATH` and the `TimerWorld` methods.
- **Q-4dT3-10 (to L1, interface).** The interface's `CameraWorld::{start_node_camera,
  release_pod_camera}` became L1's `main_enter_pod_with_node_camera`
  and `main_release_pod`; this plan uses L1's names.
  **Settled (2026-11-18, P3-17):** L1's names (`main_enter_pod_with_node_camera`, `main_release_pod`).
- Names N2 to N5 join Q-4dT3-4; N1 joins Q-4dT3-3.

## 12. Checks

- [x] The C of all 58 functions read; each once in §5.
- [x] Stop points: C3 (float to int), C21 (null); C18's conversion
      cannot stop; wraps: C5, C7.
- [x] G4 claims: checked in the C; one in the assembly (C9's `790`).
- [x] Thresholds with bands: §9.
- [x] Closed sets: T1 to T3.
- [x] No `&mut` output.
- [x] No initialised data in the source (ROM by symbol).
- [x] Declarations compile.
