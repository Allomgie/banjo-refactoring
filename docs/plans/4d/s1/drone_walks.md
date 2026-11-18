# Plan: `player::states::drone::{goto, bitten, slide, bubbled}` (from `bs/drone/{goto,bitten,slide,bubbled}.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0 (T1 `DroneScratch`, T3 `DroneModesBounds`, T7
the bubble fields, T9 timers). Callees: `CALLEES.md`.

## 1. Summary

Five drone modes that move the player for someone else. **Goto** (row 0): wait to land, then
walk to the drone's target by time or speed, rest on arrival if asked and make the arrival
call. **Bitten** (row 6): held up and shaken, steering a little, until landing or a grip.
**Dragged** (row 7): carried to a destination at speed, in a timed line or along an arc, then
a hard landing and either death or a get-up. **Slide** (row 8): down a slope, facing up or
down it, steering within 60 degrees, A jumps off after a one-second lock. **Bubbled** (rows 11
and 12): trapped in a bubble, struggling speeds the animation; the captor is told on release.
All are one family with the drone's root (R-states: direct calls inside).

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | goto `func_80800000` (`_0`, `_2`, `func_808000E0`) | scratch word 0 | leave the old stage (1: nothing; 2: C5), store, start the new one (1: C3; 2: C4) | none | the stage word as it is | none | stages 0 to 2 (literals) | – | – |
| C2 | goto `func_8080009C` (C3) | – | `transformation()` [D: called without arguments] ≠ `TREX_SMALL` | none | – | none | – | – | – |
| C3 | goto `func_808000C0`, `func_808000E0` (C1; `_1` [D: called without arguments, the player passes]) | – | `stop_horizontal` [D: without arguments]; `_E0` also: (C2 and in water) or stable → C1(2) | none | – | none | – | – | – |
| C4 | goto `func_80800150` (C1) | word 2; goto block | `state_animation(Walk)` → `play_loop_smooth`; `Drone::walk_request` (target, duration, speed); `GotoMove::reset`, `set_destination`; duration ≠ 0 → `set_timed(1)`, `set_duration` else `set_timed(2)`, `set_speed`; `set_modes(1,1,3,0)`; word 2 ← `keep_position()`; `Drone::pass_through` → `set_keep_position(0)`, goto `set_gravity(1)`, else `set_keep_position(1)`; `start_goto` | none | word 2 the value as it is | none | – | – | the animation's duration from `state_animation` (overwritten before use) |
| C5 | goto `func_8080026C` (`_1` [D]), `func_8080032C` (C1), `func_80800148` | words 1, 2 | `_26C`: velocity → `yaw_of_xz_vector` → ideal yaw if `Some`; `update_speed_animation`; `arrived()` and word 1 = 0: word 1 ← 1, `Drone::rest_on_arrival` = 1 → `set_state(locked ? locked rest : resting_state)`; `call_on_arrival`; `_32C`: `set_keep_position(word 2)`; `_148` empty | none | `rest_on_arrival` compared with 1 | none | – | – | – |
| C6 | goto `_0` enter, `_1` update, `_2` exit, `_3` interrupt | words 0, 1 | `_0`: words 0, 1 ← 0, `set_warp_lock(1)`, `ControlMaskStack::push(0x3F)`, not stable and `walks_on_ground` → C1(1) else C1(2); `_1`: stage 1 → C3, 2 → C5; `_2`: C1(0), `pop`, `set_warp_lock(0)` [D: `s32` without `return`]; `_3`: word 1 set → `answer_interrupt` [D]; else by `interrupt()`: `COUGH_ON`, `CODE_5D`, `FIRST_PERSON_EVENT`, `CODE_62`, `CODE_63`, `SET_RETURN_POINT`, `DROP_RETURN_POINT` → `answer_interrupt`; `END_WALK` → `Player::arrive`, `set_reply(2)`; other → `answer_interrupt_later` | none | – | none | – | – | – |
| C7 | bitten `func_80800000`, `_1` enter, `_3` update, `_0` exit (row 6) | stick zones | `_1`: `state_animation(Bitten)` → loop; `set_modes(1,1,3,6)`; vertical velocity 900, gravity −1200; `push_zones`, zone max 0 → 0.12, 1 → 1.0; marker collision off; `play_step_sound`; `_3`: C7's speed (zone 0 → 0, else `lerp(zone position, 30, 500)`); pair or Banjo (`has_transformation_in`) and grip → 0xA8; `about_to_land(0x96)` or (falling and in water) → `falling_state`; `set_state`; `_0`: marker collision on [D: without arguments], `pop_zones` | none | – | none | – | – | – |
| C8 | bitten `_4`, `_5` (4c-4's goto hooks, set by C9) | byte 1 | `_4`: kind 2 → `1 − (1 − p)²`, else `p`; `_5`: kind 2 → position y += `distance_left()` × `sin_degrees(p × 180)` × 0.5 | none | kind as the byte | none | `p` 0 to 1 from 4c-4 | the hooks are addresses (R-hook) | – |
| C9 | bitten `_7` enter (row 7) | bytes 0, 1 | `state_animation(Bitten)` → loop; `set_modes(1,1,3,2)`; position, `distance` to `Drone::destination`; byte 1 ← `Drone::drag_kind`; `reset`; kind 1 → `set_speed(2400)` else `set_duration(remap_clamped(distance, 100, 5000, 0.4, 4.5))`; `set_destination`; `set_hooks(Some(C8 _4), Some(C8 _5))`; `start_goto`; `set_keep_position(1)`; marker collision off; step sound; byte 0 ← 0 | none | – | none | – | – | – |
| C10 | bitten `_9` update, `_6` exit, `func_80800478`, `func_808004C4` | byte 0 | `_9`: stage 0: `arrived()` → step sound, `play_sound`, `impact_shake(3,1)`, `puff_burst`, health 0 → `death_state`, else transformation 1 or 10 → C10 get-up (0xD2, 2.25 s), 11 → (0x11E, 1.6 s), other → rest state; stage 1: stopped → rest state; `set_state`; rest state: locked → locked rest, else `resting_state` [D: called without arguments]; get-up: controller reset, index, duration, once, smooth start off, start, byte 0 ← 1 [D: `int` without `return`]; `_6`: `set_keep_position(0)`, marker collision on, `first_person_off_if_active` [D: `s32` without `return`] | none | `func_80800478`'s second argument unread (dropped) | none | – | – | – |
| C11 | slide `func_80800000`, `func_80800080`, `func_80800110` | byte 0; timer 10 | `_000`: `play_loop_smooth`, `set_modes(1,1,3,3)`, pitch `set_rate(800, 8)` [D: as integer bits], target speed 0, `play_slide_loop`, timer 10 ← 1 s [D: bits]; `_080`: facing 1 → `slide_animations().0`, 2 → `.1`, then C11 `_000`; byte 0 ← facing; `_110`: `floor_normal` → `yaw_and_tilt_of_vector` [D: `int` without `return`, the callee's result in v0; `None` leaves both outputs 0.0] | none | – | none | facing 1 or 2 (callers) | – | – |
| C12 | slide `_0` enter (row 8) | byte 0 | byte 0 ← 0; facing ← 1; slide requested (`slip_requested`, Q-4dS1-6): slope (C11 `_110`, `None` as 0.0), `normalize_degrees(yaw − slope yaw)` below 90 or above 270 → facing 2; target yaw ← slope yaw; C11 `_080`(facing) | after byte 0's store: a NaN or huge yaw stops in `normalize_degrees` [O9] | – | none | – | – | – |
| C13 | slide `_1` update, `func_808001F4`, `_2` exit | timer 10 | `_1`: `play_slide_loop`; `count_down(10)`; requested: slope `Some` → (facing 1: ideal yaw slope + 180, pitch ideal −tilt; else slope yaw, +tilt), target speed `remap_clamped(tilt, 20, 60, 550, 700)`, steer; `None` → target speed 500; `skid_puff`; not requested → `falling_state`; in water → `falling_state`; timer 10 zero and A pressed → `jumping_state`; `set_state`; steer: stick off centre → slope yaw += `clamp_symmetric(signed_angle_difference(stick angle, slope yaw), 60)`; target yaw ← its own + difference × `delta()`; `set_target_yaw`; `force_camera(8)`; `_2`: pitch ideal 0, `clear_forced_camera` [D: `s32` without `return`] | none | – | none | – | – | – |
| C14 | bubbled `func_80800000`, `_0` exit (rows 11) | `Drone::captor` | `_0`: captor set → C14 [D: called without arguments]; C14: `send_to_marker(captor, Message(0x2C), slot)` [D: a fourth argument, the player, which the callee does not take], captor ← `None` | none | – | none | – | – | – |
| C15 | bubbled `_1` enter, `_2` interrupt, `_3` update; `_5` enter (row 12) | `Drone::bubble_duration`, `bubble_struggle` | `_1`: `state_animation(Bubbled)` → loop; duration and struggle stored; `set_modes(1,1,3,7)`; step sound; `_2`: `BUBBLED` → `set_reply(1)`; `BUBBLE_POPPED` → `set_state(resting_state)`; `BUBBLE_STRUGGLE` → struggle ← `min(1, struggle + 0.2)`; `HIT_FROM_MARKER` and others → `answer_interrupt`; `_3`: `countdown_step(struggle, delta × 0.8333333)` (result unused), duration ← `lerp(struggle, d, d × 0.33333334)`; `_5`: the animation at twice the duration, `set_modes(1,1,3,7)` | none | – | none | struggle 0 to 1 | – | – |

## 3. State

No globals. The scratch (drone.md T1): goto words 0 to 2; dragged bytes 0, 1; slide byte 0 —
each mode's views in its module. The drone block's `bubble_struggle`, `bubble_duration` (T7),
`captor`, `drag_kind`, `destination`, `pass_through`, `rest_on_arrival` (4c-3). Timer 10 of the
slide: `SLIDE_JUMP_LOCK` (T9).

## 4. Types

```rust
/// T1. Goto scratch word 0 [O2: literals 0, 1, 2]. (4c-4's `GotoPhase` is the movement's own.)
#[repr(u32)] pub enum DroneGotoStage { None = 0, Landing = 1, Walking = 2 }
/// T2. Dragged scratch byte 0 [O2: literals 0, 1].
#[repr(u8)] pub enum DragStage { Flying = 0, GettingUp = 1 }
/// T3. Slide scratch byte 0 [O2: literals 0, 1, 2].
#[repr(u8)] pub enum SlideFacing { Unset = 0, Uphill = 1, Downhill = 2 }
```

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | goto `_0`, `_1`, `_2`, `_3` | `drone_goto_enter`, `_update`, `_exit`, `_interrupt` | ported | C6 | fixed |
| F2 | goto `func_80800000` | `set_goto_stage(world, player, DroneGotoStage)` | ported | C1 | preferred |
| F3 | goto `func_8080009C` | `lands_in_water -> bool` | ported | C2 | preferred |
| F4 | goto `func_808000C0`, `func_808000E0`, `func_80800148` | `start_landing`, `update_landing`, `leave_landing` | ported | C3, C5 | preferred |
| F5 | goto `func_80800150`, `func_8080026C`, `func_8080032C` | `start_walking`, `update_walking`, `leave_walking` | ported | C4, C5 | preferred |
| F6 | bitten `func_80800000`, `_1`, `_3`, `_0` | `steer_while_bitten`, `drone_bitten_enter`, `_update`, `_exit` | ported | C7 | fixed (hooks) |
| F7 | bitten `_4`, `_5` | `drag_easing(world, player, f32) -> f32`, `drag_arc(world, player, &mut Vec3, f32)` | ported (4c-4's hook signatures; `drag_arc`'s `&mut Vec3` is an O6 exception: 4c-4's goto passes its own position to the hook, D7) | C8 | fixed |
| F8 | bitten `_7`, `_9`, `_6` | `drone_dragged_enter`, `_update`, `_exit` | ported | C9, C10 | fixed |
| F9 | bitten `func_80800478`, `func_808004C4` | `rest_after_drag -> PlayerStateId`, `start_get_up(world, player, animation: i32, duration: f32)` | ported | C10 | preferred |
| F10 | slide `func_80800000`, `func_80800080`, `func_80800110`, `func_808001F4` | `start_slide_animation`, `start_slide(world, player, SlideFacing)`, `slope_under -> Option<YawAndTilt>`, `steer_slide(world, player, slope_yaw)` | ported | C11, C13 | preferred |
| F11 | slide `_0`, `_1`, `_2` | `drone_slide_enter`, `_update`, `_exit` | ported | C12, C13 | fixed |
| F12 | bubbled `func_80800000`, `_0`, `_1`, `_2`, `_3`, `_5` | `release_captor`, `drone_bubbled_exit`, `_enter`, `_interrupt`, `_update`, `drone_bubbled_again_enter` | ported | C14, C15 | fixed |
| – | bitten `_2`, `_8`; bubbled `_4`, `_6`, `_7` | `drone_answer_interrupt_later`, `drone_do_nothing`, `drone_answer_interrupt` | merged in `drone.md` F4, F5, F7 | – | – |

41 functions: 36 here (36 items), 5 merged in `drone.md`; none deferred or dropped. Row 7's
interrupt (`_8`) and row 6's (`func_80099AA8` itself) are the same thin hook.

## 6. The cut

`states/drone/goto.rs` (12 functions, each under 30 lines), `states/drone/bitten.rs` (bitten
and dragged: one C file, 11 functions), `states/drone/slide.rs`, `states/drone/bubbled.rs`.

## 7. Idioms

- C6 `_3`: one `match` arm with the seven codes, the default arm `answer_interrupt_later`; the
  arrived test first, as the original.
- C10 `_9`: `match transformation() { BANJO_KAZOOIE | BANJO => …, KAZOOIE => …, _ => … }`.
- C11 `_110` and C12: `slope_under(..).unwrap_or(YawAndTilt { yaw: 0.0, tilt: 0.0 })` where the
  original reads the outputs without testing (the callee stored 0.0).
- C15 `_2`: `HIT_FROM_MARKER` merged into the default arm (same call; O7 kept: one call).

## 8. Names (N …)

N1 **goto**, **bitten**, **dragged**, **slide**, **bubbled**, **bubbled again** (drone.md T2);
N2 **landing** / **walking** stages; **drag kind**; **get-up**; N3 **uphill** / **downhill**
(the floor normal's XZ direction is downhill: facing 2 follows it, P); N4 **captor**, the
message 0x2C proposed as `Message::LEFT_BUBBLE` (P) to the framework's owner (Q-4dS1-11).

## 9. For the specification and the adapter

- Hooks reached through the drone's root (`drone.md` F3) and `Call::address_of` for C8's hooks
  (they are passed as addresses to 4c-4: R-hook).
- Specials: goto stages 0 to 2 with each leave/start; walk request with duration 0 and not;
  pass-through both; arrival twice (word 1 guards); rest-on-arrival 0, 1, 2; locked both; each
  interrupt code listed and one other, arrived set; bitten zones 0 and 1 with zone positions;
  transformation masks; vy 0 and next to it; drag kinds 0, 1, 2, 3; distance 100, 5000 and
  outside; health 0; transformations 1, 10, 11, another; slide facing 1, 2; slope `None`
  (level floor) and tilt 20, 60 and outside; yaw differences 90, 270 and next to them, NaN
  (O9); timer 10 zero and not with A; bubble codes; struggle 0, 1, above.
- Stubs: `set_state`, the form data's states, `death_state`, `call_on_arrival`, `send_to_marker`,
  `set_warp_lock`, `first_person_off_if_active`; levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- Adapter: the twelve scratch bytes as they are (drone.md T1).
- C14's captor is a `MarkerId` without a generation (stage F A1): a captor whose actor is
  gone is still sent to, and the stub sees the stale marker, as in the original; no check
  is added. The reply is dropped, so the mailbox (stage F A6) is not read here.

## 10. Considered and rejected

- One module per row for bitten and dragged: one C file, shared helpers (`state_animation`
  table, the get-up); two modules would split them.
- `slope_under` returning the tuple with zeros: the port's `yaw_and_tilt_of_vector` already
  returns `Option`; the zeros are taken at the two call sites (§7).
- Passing the player to `send_to_marker` as the original's fourth argument: the callee takes
  three (Q-4dS1-11 notes it only).

## 11. Open questions

- **Q-4dS1-11 (framework owner, naming only):** message 0x2C, sent by `release_captor` to the
  bubble's captor, has no name in the port's `Message`; proposed `LEFT_BUBBLE` (P). The C passes
  the player as a fourth argument the callee does not take [D]; the port drops it.
  **Answered (2026-11-18, P2-18):** `LEFT_BUBBLE` goes into stage F's `Message` as (P) and the
  wave-5 receivers use it; the unused fourth argument is dropped (the porter confirms it in
  `oracle_build/us`, [D]).

## 12. Checks

Brief §10 ticked; 41 functions once (36 + 5 in `drone.md`); stop point: slide enter (O9, after
byte 0); wraps: none (struggle and timers are floats); O1, O2, O3, O7, O9, O14 cited; R-hook
for C8; declarations compile (`src/drone_walks.rs`).
