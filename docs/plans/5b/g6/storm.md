# Plan: `actors::bosses::dragon_brothers::storm` (from `ch/fire/icestorm.c`, decomp `dd255b2`; the falling rocks)

> **Plan check 5b-6 (2026-12-22):** heading, the contract's callee names, §5's bound and §6.1's handlers aligned with main 7459abb; every change old → new in `wave5/coord/plancheck/PC_5b-6.md` §4. The talk's null camera target needs `kit::talk::start_dialog` with `Option<&Vec3>` (D-W5-67; PC_5b-6 M3).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Read with `dragon_brothers.md` §0.

## 1. Summary

Two kinds. The **controller** (0x4FC) sits in the brothers' outer maps
(ice when its variant is not 50: lifecycle bit 20). When the main player
stands on its floor it talks once, then drops **rocks** (0x4FD) on the
player every few seconds (5 in the special sequence, else 30 between
storms; 15 seconds of storm with a rock each 3 to 4 seconds). Flag
0xA24 starts the **special rock**: one big rock from marker point 0x32
to 0x33 under a pod shot (lifecycle bit 19 marks it done). A rock flies
with its velocity, spins, and explodes on the ground.

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chfireicestorm_entrypoint_0` | – | – | – | the controller's descriptor (§6.1) |
| C2 | `chfireicestorm_entrypoint_1` | – | – | – | the rock's descriptor |
| C3 | `func_80800018`; controller first update | bits 20, 19, timer, `StormLocal` | two flags cleared; special sequence (`SessionWorld::in_special_sequence`) → flag set; flag tests → delete (return); bit 20 by the variant; bit 19 by flag; C8; the two marker points (`kit::marker::props_of_id_and_selector`, id 0x320, points 0x32, 0x33) copied | – | each flag both ways; special sequence on and off |
| C4 | `func_808001CC`; controller update | S, timer, `spit_timer` | S 1: main player noticeable (`is_noticeable`) on the floor's flag (`floor_flags`) → the talk (`kit::talk::dialog_may_start`, `_16`), C10, C9, C8; S 3: countdown → C10, C8; flag (0x9FB, 0x43E/F) and the special sequence → S 4; S 4: countdown, `spit_timer` countdown → `defer_message(0)` and a new random `spit_timer`; end → C8; C11 tested first | – | S 1, 3, 4 and others (`_ => {}`) |
| C5 | `func_80800360`; on remove | – | flag 0x9FB cleared | – | – |
| C6 | `func_80800384`; controller message | – | `DIALOG_ENDED` 0x12CF / 0x12D0 → flag set, C8 (3); `AFTER_LOOP` 0 → C13, 1 → C14; `ACTIVATED` → C7 | – | each; reply as the C |
| C7 | `func_8080048C`; C6 | – | the entrance (`ManagerWorld::map_entrance`, `func_800EA090`): with bit 20, 6 → delete; 10 → the two map layers' meshes swapped (`map_layers::layer_mesh_groups`, `create_mesh_effect_as`) and delete | – | entrances 6, 10, other |
| C8 | `func_80800558`; many | S, timer, `spit_timer` | `start_animation`; S 3: timer 5 or 30 by the special sequence; S 4: timer 15, `spit_timer` random 3..4; then flag 0x9FB := S 4 (`ProgressWorld::store_progress_flag`) | – | S 3, 4, others |
| C9 | `func_80800940`; C4 | – | two unaffected sounds (`SoundWorld::play_sound_with_value`, `func_800C3FF0`) | – | [D] `int` without `return` (O6: none) |
| C10 | `func_80800980`; C4 | – | `kit::talk::start_dialog` with the speaker by bit 20 (0x75 ice, 0x76 fire), no camera target (`None`: D-W5-67, M3) | – | [D] as C9 |
| C11 | `func_808009C8`; C4 | bit 19, S | bit 19 → false; flag 0xA24 → S 5, `defer_message(1)`, bit 19, true | – | – |
| C12 | `func_80800A40`; rock first update | timer | timer 8 | – | – |
| C13 | `func_80800608`; C6 | – | the main player's aim point (`add_aim_offset`); 2500 above with random x, z (±100); the rock spawned (`spawn_at_point`; the C writes through the result unchecked: `None` panics "storm: rock spawn failed", a guard never hit, P1-11 as for Q-5b2-12, §9); bit 20 copied; random scale; velocity towards the player (random length 2750..3250); random spin; model by bit 20; the pooled sound by bit 20 | **Draws** six random numbers in this order | the C returns the controller (O6: dropped) |
| C14 | `func_808007EC`; C6 | – | the rock at point 0x32; partner the controller; bits 20 := 0, 19 := 1; scale 2; uncollidable; `kit::util::leave_cube_grid` (`_0`); velocity to point 0x33 at 2000; random spin; the fire model; the pod shot (`main_enter_pod_with_node_camera`, shot 0x27, flags 0x10) | **Draws** two | the sound's test of bit 19 is always false after the store (kept, O1); O6 as C13 |
| C15 | `func_80800A50`; rock update | position, `Motion`, timer | S 1: frame time; the segment test (`segment_hit`) → the position at the hit, the loop sound stop (`update_loop_sound_in_range`), `send_to_actor_id`, C17; else position += velocity × dt, rotation += spin, C19 / C18 by bit 19; timer → fade | – | hit, flight, timeout |
| C16 | `func_80800BA4`; rock message | – | `EXPLODED`: the reply pointer's exploder setting (`set_exploder_section`), fade, C17; `TOUCHED` by a player (marker kind 0; attacker slot) present and noticeable → `send_interrupt(KNOCK_BACK)`; `POD_NODE_REACHED`: the node camera passed (`_capod_entrypoint_17`) → the pooled sound, C8 of the partner; `SHOT_END`: the partner's marker → delete | – | each; replies 1 / 0 as the C, 3 / 4 for `SHOT_END` |
| C17 | `func_80800D0C`; C15, C16 | – | exploder at the position (`explode`) with 20 or 28 pieces by bit 19; shake (2, 150, 0.85) at the position (`start_shake_at`); rumble (`request_constant`); the pooled sound by bit 20; S 2 | – | – |
| C18 | `func_80800DC8`; C15 | – | the debris script (`create_from_script`) | – | – |
| C19 | `func_80800E08`; C15 | – | the two dust scripts | – | – |

Exceptions: O6 at C9, C10 (no result), C13, C14 (the returned
controller dropped). No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| controller local words 0..6 | game state | `StormLocal` (R-local) |
| rock local words | game state | `Motion` with the O3 view `spin` (5b-3); `impl KindState for Motion` from 5b-1's walker unit (D-W5-60) |
| the two descriptors, sound records, scripts, levels | initialised data | the descriptors; `StormData` |

## 4. Types

Declarations: `workers/p5/g5b6/src/dragon_brothers/storm.rs` (compiled):
`StormLocal { special_start, spit_timer, special_target }`, `StormData`.
Constants (p): `CONTROLLER_ID` 0x4FC, `ROCK_ID` 0x4FD, the flags 0x9FB,
0x43E, 0x43F, 0x49, 0x6CD, 0xA24, the texts 0x12CF, 0x12D0, the models
0x814, 0x815, the marker id 0x320 and its points.

## 5. Functions (ids F…)

`<W>` is `StormWorld` (`StormServices`, its own narrow trait; the storm
reads nothing of the dragon). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chfireicestorm_entrypoint_0` | `controller_info` | ported | C1 |
| F2 | `chfireicestorm_entrypoint_1` | `rock_info` | ported | C2 |
| F3 | `func_80800018` | `controller_first_update` | ported | C3 |
| F4 | `func_808001CC` | `controller_update` | ported | C4 |
| F5 | `func_80800360` | `controller_on_remove` | ported | C5 |
| F6 | `func_80800384` | `controller_on_message` | ported | C6 |
| F7 | `func_8080048C` | `leave_by_entrance` | ported | C7 |
| F8 | `func_80800558` | `set_state` | ported | C8 |
| F9 | `func_80800940` | `quiet_ambience` | ported (O6) | C9 |
| F10 | `func_80800980` | `say(world, actor, text, options)` | ported (O6) | C10 |
| F11 | `func_808009C8` | `start_special -> bool` | ported | C11 |
| F12 | `func_80800A40` | `rock_first_update` | ported | C12 |
| F13 | `func_80800608` | `drop_rock` | ported (O6) | C13 |
| F14 | `func_808007EC` | `drop_special_rock` | ported (O6) | C14 |
| F15 | `func_80800A50` | `rock_update` | ported | C15 |
| F16 | `func_80800BA4` | `rock_on_message` | ported | C16 |
| F17 | `func_80800D0C` | `rock_explode` | ported | C17 |
| F18 | `func_80800DC8` | `rock_debris` | ported | C18 |
| F19 | `func_80800E08` | `rock_dust` | ported | C19 |

19 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message |
|---|---|---|---|---|---|---|---|---|
| controller 0x4FC | F4 | `do_nothing` | `draw_nothing` (`func_8010A730`) | F5 | – | F3 | std | F6 |
| rock 0x4FD | F15 | `do_nothing` | `set_standard_draw` | – | `Some(HandlersRef::CONTACT_ONLY)` | F12 | std | F16 |

## 7. Idioms

- The rocks are spawned through `AFTER_LOOP` (the deferred message), as
  the C does; not called directly from the update.
- Random draws in the original's order (`rng_mut`).

## 8. Names

- N5 **storm**: the controller's S 4; **special rock**: C14's.

## 9. For the specification and the adapter

- The special sequence (`in_special_sequence`) and the replay both ways;
  the entrances 6 and 10 for C7.
- C13's six draws are observable in the rock's scale, velocity and spin.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C13's rock spawn
  (`fire/icestorm.c`:290) panics on `None` where the console writes
  through null; unreachable while 0x4FD's descriptor has the standard
  constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **The storm in its own module**: the mapping puts `icestorm.c` in
  `dragon_brothers::storm`; kept (its kinds are the brothers' maps').

## 11. Open questions

- **Q-5b6-8 (against 5b-2's `POD_NODE_REACHED`).** The rock reads 0x0E
  with the node camera's passed test, as 5b-2's caveman does; the name
  fits. No change; recorded for 5b-2's Q-5b2-1.
  **Answered (2026-12-12, P1-03):** the name fits: 0x0E is the global
  `POD_NODE_REACHED` (P); no change here.

## 12. Checks

- [x] 19 functions declared (`cover.sh`); `cargo check` passes.
- [ ] Not checked: the assembly of C9, C10 ([D] K&R).
