# Plan: the taxi pack — `actors::player::states::taxi_pack` (S4 unit 4; from `bs/taxi.c`, decomp dd255b2)

The group's progress note, cut, state names and questions are in
[kazooie.md](kazooie.md). Callee names and reach: [CALLEES.md](CALLEES.md).

## 1. Summary

Banjo alone with the taxi pack (state class 14, `TAXI_PACK`): opening
the pack (0x122), standing (0x125), walking (0x123) and jumping (0x126)
with it open, closing it (0x127), the pick-up (0x124: the mouth's catch
window, the passenger flying in on interrupt 0x48), the drop-off where a
passenger asks (0x128), letting the carried passenger out anywhere
(0x129) and the timed hover a passenger can request (0x6F, its time from
interrupt 0x6E). Against 4c-6's `abilities::taxi_pack` (`taxi_pack.md`:
the slot table `TaxiPack`, `drop_off`, `drop_off_carried`, `set_state`,
`enter_pack`, `fly_into_pack`) as the brief says. Its own family
(`TaxiPackBounds`). One stop point (the hover's counter). No random draw
of the unit's own. No family memory.

## 2. Contract (ids C)

Common rows as U1 §2.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bstaxi` (C9, C10, C13) | r stick | zone 0 → target speed 0, else `lerp(position, 30, 200)` | none | – | none | – | – | – |
| C2 | `func_80800064_bstaxi` (C10, C12) | r Z, B, A | Z released → 0x127; B pressed → 0x124; A pressed → 0x126; the last wins; `next` otherwise (the `| 0` is a matching artefact) | none | – | none | `next` any state | – | – |
| C3 | `bstaxi_entrypoint_0` (`leave_taxi_pack_session`), `_7`, `_19`, `_23` (wrappers without parameters: the player stays in a0, asm checked); `bstaxi_entrypoint_1` (`enter_taxi_pack_session`) | r next / previous state's class | leave (next state not of class 14): `set_pack_shown(1)`, backpack state 1, pitch and roll ideals 0, `pop_zones`, hit spheres reset. Enter (previous not of class 14): `push_zones`, zone maxima 0.12 and 1, hit spheres set | none | class 14 (4c-3 `StateClass::TAXI_PACK`) | none | – | the three wrappers and `_0` are one Rust hook (the adapter pairs all four) | – |
| C4 | `bstaxi_entrypoint_2` to `_5` (0x128, the drop-off where the passenger asked; from S2's crouch on answer 2) | r animation; w word 1 | exit: word 1 := none, C3 leave. Enter: C3 enter, the animation, modes, speed 0, input intent 0 off. Update: intent 0 on; `align_to_floor_scaled`; at 0.0161 backpack 3 and the pack hidden; three sound scripts on source 0 at three marks (`run_sound_script`, the records: ROM); at 0.5662: the backpack's anchor, the slot := `pack_passenger`, `set_pack_passenger(0)`, a sound, `drop_off(slot, anchor, yaw)`; at 0.8153 backpack 1, shown; stopped → 1; past 0.8153 with the stick out → 2 | none | – | none | – | records by symbol (O14) | – |
| C5 | `func_80800420_bstaxi` (C6, C7) | r position, yaw | the position 50 higher, slot := `pack_passenger`, `set_pack_passenger(0)`, a sound, `drop_off(slot, position, yaw)` | none | – | none | – | – | – |
| C6 | `func_808004A8_bstaxi` (the hover's interrupt hook; C11) | r interrupt (`func_8009E6EC` without arguments: the player in a0, asm checked) | the hit codes (0x1F, 0x20, 0x21, 0x24, 0x2D, 0x2E, 0x45, 0x4E, 0x51, 0x52, 0x59 to 0x5C) and the touch codes (0x15, 0x1C, 0x1D, 0x1E, 0x25, 0x43): C5 then `answer_interrupt` (the two arms are equal); others: `answer_interrupt` | none | – | none | – | – | – |
| C7 | `func_80800524`, `func_808005B8`, `func_808005F0`, `func_808006F4_bstaxi`, `bstaxi_entrypoint_6` (0x6F, the hover; interrupt C6) | r stick, float 0 (the hover's time), floor height, timer 0; w hover anchor and velocity | `524`: stick out → the hover velocity along the stick's angle with `remap_clamped(distance, 0, 1, 0, 400)`, else none. Exit (`5B8`, [D] `s32` without `return`: void): roll and pitch ideals 0, C3 leave. Enter: C3 enter; timer 0 := float 0; the hover animation; modes (yaw 3, physics 0x13); bounded speed 300, 3.5; the anchor at the floor + 200, or 200 above the position when that is higher. Update: timer 0 counted down; **the HUD counter `show_counter(HudItem(0x100), truncate_to_i32(timer 0) as u32, 0)`**; `524`; every other frame (`masked(1)`) a particle (slot 0x1C, the ROM record) spawned; timer 0 zero or B pressed → C5 and 0x2F | **`(s32)` of timer 0** (`truncate_to_i32`: the console's stop beyond `i32`; O9) | – | none | float 0: interrupt 0x6E's value (data-driven: the sender's float) | record by symbol | – |
| C8 | `bstaxi_entrypoint_8` to `_10` (0x122, opening the pack) | r animation, stick, Z, B | exit: C3 leave (merged). Enter: C3 enter, the animation, modes, speed 0, intent 0 off. Update: intent 0 on; a voice at 0.3; align; at 0.084 backpack 3, hidden; stopped → 0x125; past 0.6723: stick → 0x123, Z released → 0x127; past 0.2 and B → 0x124 | none | – | none | – | – | – |
| C9 | `func_80800A18_bstaxi`, `bstaxi_entrypoint_11` to `_14` (0x129, letting the passenger out anywhere) | r/w byte 0 (sub-state), byte 1 (B queued) of word 0 | `A18(s)`: 0: sub-state 3 → `set_backpack_pose(2)`; 1: byte 1 := 0, an animation, intent 0 off; 2, 3, 4: their animations; byte 0 := s. Exit: `A18(0)`, C3 leave. Enter: C3 enter (without arguments: the player in a0, asm checked), modes, speed 0, `A18(1)`. Update: align; 1: intent 0 on, at 0.084 backpack 3, hidden, B → byte 1; past 0.3883 with byte 1, or stopped → 2. 2: B or byte 1 → byte 1 := 0, the point 45 ahead along the yaw and 80 up, `sphere_hit(point, 40, 0x420020)` → the blocked jingle (`start_track_if_free(0xF)`, bt-audio `tracks.rs`), else → 3; Z released → 4. 3: at 0.16 the backpack's anchor, slot := `pack_passenger`, `set_pack_passenger(0)`, a voice, `drop_off_carried(slot, anchor, yaw)`; at 0.6511 backpack 1, shown; past 0.6511 → 0x20. 4: C13's close step | none | sub-state as a byte | none | sub-states 0 to 4 | – | – |
| C10 | `bstaxi_entrypoint_15` to `_18` (0x126, the jump) | r velocity, A, B, stable, water; w byte 0 | enter: C3 enter, the jump animation, modes, yaw from the stick, C1, horizontal velocity, vertical 500, gravity −1900, a hop sound, byte 0 := 0. Update: C1; A released while rising → reset gravity; 0: about to land (130) → phase 2, else stopped → phase 1; 1: about to land → 2; 2: align, stable → footsteps, phase 3; 3: speed × 0.25, turn mode 3, align, moving → 0x123, else stopped → 0x125, B → 0x124; falling into water → 0x4C; stable and A → 0x126; `slip_requested` → 1; fall damage ahead → 0x3D. Exit: reset gravity, pitch and roll ideals 0, C3 leave | none | phase as a byte | none | – | – | – |
| C11 | `func_80801600_bstaxi`, `bstaxi_entrypoint_27` to `_31` (0x124, the pick-up; its own interrupt `_29`) | r/w byte 0 (sub-state), word 1 (the passenger), byte 0 of word 2 (its slot), float 0 (hover time), timer 0, flag 0x33 | `1600(s)`: 0: backpack busy → pose 1; flag 0x33 cleared; sphere 2 radius 0; a passenger → `mark_marker_for_deletion`, word 1 := none. 1: word 1 := none, float 0 := 0, sphere 2 radius 50 anchored to the backpack (`HitSpheres::set_anchor(2, Some(backpack anchor))`). 2: `set_pack_passenger(slot)`, flag 0x33 cleared, timer 0 := 0.5, `enter_pack(passenger)`. 3: a sound. 4: `TaxiPack::set_state(slot, 2)` (carried), the passenger deleted, word 1 := none. 5: an animation. Byte 0 := s. Interrupt `_29`: hit codes: float 0 > 0 → C6 and return; else no passenger → `answer_interrupt`; touch codes: float 0 > 0 → C6; 0x48: a passenger already → reply 1; else word 1 := the interrupt's marker, slot := its word, `1600(2)`, reply 2; 0x6E: float 0 := the interrupt's value, reply 2; others: `answer_interrupt`. Update `_30`: align; 1: C1, flag 0x33 cleared then set at 0.2 (the catch window), at 0.35 → 3; 2: a sound at 0.44, speed 0 at 0.64, `fly_into_pack(passenger, anchor, t, progress, pack_passenger)` with the two `remap_clamped`s of timer 0, timer 0 out → 4; 3: speed 0 at 0.64, stopped → 0x125; 4: stopped → 5; 5: sounds at three marks, at 0.707 backpack 1, shown, pose 5, sphere 2 radius 0; stopped → float 0 ≠ 0 → 0x6F, else 1. Exit `_27`: `1600(0)`, C3 leave. Enter `_28`: C3 enter, animation, modes, byte 0 := 0, `1600(1)` | none | interrupt codes; the slot byte; flag 0x33 is 4c's | none | sub-states 0 to 5 | the passenger marker by the adapter's map | `1600(2)`'s position read into a word (its result is not used) |
| C12 | `bstaxi_entrypoint_19` to `_22` (0x123, walk), `_32` to `_35` (0x125, idle) | r stick, buttons | walk enter: C3, the walk loop, modes, ranges, scale 1. Walk update: align, two steps, C1; zone 0 → 0x125; C2; the tail. Idle exit: `stop_sequence` (without arguments: the player in a0, asm checked), C3 leave. Idle enter: C3 (with the two temporaries of the C: one call), the idle loop, modes, speed 0, `start_sequence(IDLE)`. Idle update: align; zone above 0 → 0x123; C2; the tail. **The tail** (equal in both): `slip_requested` → 1; fall damage ahead → 0x3D; water → 0x4C; `set_state(state_from_flags(next))` | none | – | none | – | – | – |
| C13 | `bstaxi_entrypoint_23` to `_26` (0x127, closing the pack) and C9's sub-state 4 | r animation | enter: C3, the animation, modes, speed 0. Update: align; at 0.5053 backpack 1, shown; a voice at 0.48; past 0.5053 → 0x20 | none | – | none | – | – | – |

Bugs and quirks: four calls without arguments (`_7`, `_19`, `_23` to `_0`;
`_12` to `_1`; `func_808004A8` to `func_8009E6EC`; `_32` to
`func_80090A2C`): each is its function's first call and a0 still holds
the player (asm checked): passed explicitly (category D). `_12`'s
masked zero is a matching artefact (0). The sound call of `1600(3)`
passes its two floats as bit patterns in integer registers (0.9 and
1.1). C2's `| 0` is a no-op.

Exceptions: O6: none. O7: C3's and `1600`'s orders. O8: none. **O9: the
stopping case of C7** — a hover time from interrupt 0x6E at or above
2³¹ (or a NaN) stops the console at the conversion: the port's
`truncate_to_i32` panics; the specification's case sends such a value.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C byte 0 | sub-state (unload, pick-up), jump phase | byte views `taxi_sub_state` / `set_taxi_sub_state` |
| +0x15C byte 1 | unload: B queued | `taxi_drop_queued` / `set_taxi_drop_queued` |
| +0x160 word 1 | the passenger (a marker, 0 none) | `taxi_passenger` / `set_taxi_passenger` (`Option<MarkerId>`, Q-4dS2-2 (a)) |
| +0x164 byte 0 | the passenger's slot in 4c-6's table | `taxi_passenger_slot` / `set_…` (`u8`) |
| +0x16C float 0 | the hover's time (interrupt 0x6E) | `taxi_hover_time` (+ `_mut`) |
| timer 0 | the pick-up's flight, the hover | 4c-3 `StepTimers` |
| the four sound and particle records | ROM content | `SoloStateTables::{taxi_drop_sounds: [_; 3], taxi_hover_particle}` (U1 T3) |

No memory; L1: none.

## 4. Types (ids T)

- **T1 `TaxiUnloadStep { Leave = 0, Open = 1, Aim = 2, Drop = 3, Close = 4 }`**,
  **`TaxiPickUpStep { Leave = 0, Open = 1, Caught = 2, Missed = 3, Swallow = 4, Close = 5 }`**
  [preferred]: the setters' parameters; the byte stays raw (`from_byte`).
- U1's `SoloStateTables` gains the records [fixed, Q-4dS4-3, P1-03: held in `StateTables::solo`].

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bstaxi` | `fn taxi_walk_speed<W>(world, player)` | ported | C1 | fixed |
| F2 | `func_80800064_bstaxi` | `fn taxi_button_state<W>(world, player, next) -> PlayerStateId` | ported | C2 | fixed |
| F3 | `bstaxi_entrypoint_0`, `_7`, `_19`, `_23` | `leave_taxi_pack_session<W>(world, player)` (a hook too) | merged: three wrappers whose whole body forwards the player (asm) and the function; all aliases | C3 | fixed |
| F4 | `bstaxi_entrypoint_1` | `enter_taxi_pack_session<W>(world, player)` | ported | C3 | fixed |
| F5 | `bstaxi_entrypoint_2` to `_5` | `taxi_pack_drop_off_exit`, `_enter`, `_update`, `taxi_pack_drop_off_hook` | ported | C4 | fixed |
| F6 | `func_80800420_bstaxi` | `fn drop_off_here<W>(world, player)` | ported | C5 | fixed |
| F7 | `func_808004A8_bstaxi` | `taxi_hover_interrupt` | ported | C6 | fixed |
| F8 | `func_80800524`, `5B8`, `5F0`, `6F4_bstaxi`, `bstaxi_entrypoint_6` | `fn steer_hover<W>`, `taxi_pack_hover_exit`, `_enter`, `_update`, `taxi_pack_hover_hook` | ported | C7 | fixed |
| F9 | `bstaxi_entrypoint_8`, `_9`, `_10` | `taxi_pack_open_enter`, `_update`, `taxi_pack_open_hook` | ported | C8 | fixed |
| F10 | `func_80800A18_bstaxi`, `bstaxi_entrypoint_11` to `_14` | `fn set_unload_step<W>`, `taxi_pack_unload_exit`, `_enter`, `_update`, `taxi_pack_unload_hook` | ported | C9 | fixed |
| F11 | `bstaxi_entrypoint_15` to `_18` | `taxi_pack_jump_enter`, `_update`, `_exit`, `taxi_pack_jump_hook` | ported | C10 | fixed |
| F12 | `bstaxi_entrypoint_20` to `_22` | `taxi_pack_walk_enter`, `_update`, `taxi_pack_walk_hook` | ported | C12 | fixed |
| F13 | `bstaxi_entrypoint_24` to `_26` | `taxi_pack_close_enter`, `_update`, `taxi_pack_close_hook` | ported | C13 | fixed |
| F14 | `func_80801600_bstaxi`, `bstaxi_entrypoint_27` to `_31` | `fn set_pick_up_step<W>`, `taxi_pack_pick_up_exit`, `_enter`, `taxi_pick_up_interrupt`, `taxi_pack_pick_up_update`, `taxi_pack_pick_up_hook` | ported | C11 | fixed |
| F15 | `bstaxi_entrypoint_32` to `_35` | `taxi_pack_idle_exit`, `_enter`, `_update`, `taxi_pack_idle_hook` | ported | C12 | fixed |

46 functions: 43 ported, 4 merged into 1 (F3); none split, deferred or
dropped. Helpers without an original: `fn taxi_ground_tail<W>(…, next)
-> PlayerStateId` (C12's tail: equal copies in `_21`, `_34`), `fn
close_pack_step<W>(…)` (C13's update and C9's sub-state 4: equal
copies). Every getter's interrupt but the hover's and the pick-up's:
thin `taxi_interrupt` over `answer_interrupt`.

## 6. The cut

One file `states/taxi_pack.rs` (998 lines of C). The longest functions
are the pick-up's update (75 lines of C: its sub-states 2 and 5 become
private `fn swallow_step`, `fn close_after_pick_up`) and the unload's
update (72: sub-state 2 becomes `fn aim_drop`); none passes 50.

## 7. Idioms

- The sub-state bytes through the views (big-endian byte 0 of word 0);
  the steps' enums as parameters only.
- C11's interrupt: a `match` on `InterruptId` with the C's arms;
  the early `return`s are the arms' ends.
- `truncate_to_i32(timer)` for C7's counter (bt_core), never `as i32`.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/taxi` | `states::taxi_pack` (the mapping's) | fixed |
| N2 states | 0x6F `TAXI_PACK_HOVER`, 0x122 `TAXI_PACK_OPEN`, 0x123 `TAXI_PACK_WALK`, 0x124 `TAXI_PACK_PICK_UP`, 0x125 `TAXI_PACK_IDLE`, 0x126 `TAXI_PACK_JUMP`, 0x127 `TAXI_PACK_CLOSE`, 0x128 `TAXI_PACK_DROP_OFF`, 0x129 `TAXI_PACK_UNLOAD` | preferred (Q-4dS4-4) |
| N3 4c-6's slot states 3 and 4 ((P) `DROPPED`, `PICKED` in `taxi_pack.md` §8) | 3 `DROPPED` (let out anywhere, `drop_off_carried`, 0x129), 4 `DELIVERED` (dropped where the passenger asked, `drop_off`, 0x128); 2 `CARRIED` confirmed (C11 sub-state 4) | preferred (Q-4dS4-11) |
| N4 4c flag | 0x33 `TAXI_MOUTH_OPEN` (the catch window) | preferred |

## 9. For the specification and the adapter

- Stubs: 4c-6's taxi functions (`drop_off`, `drop_off_carried`,
  `TaxiPack::set_state`, `enter_pack`, `fly_into_pack`), the backpack and
  pack calls (4c-5), `sphere_hit`, `start_track_if_free`, `show_counter`,
  `mark_marker_for_deletion`, the particle and sound calls,
  `slip_requested`, `will_take_fall_damage`, `state_from_flags`.
- **Stop point (O9):** C7 with a hover time of 2³¹ (from interrupt 0x6E)
  and with a NaN: the console stops (the oracle's stop) and the port
  panics; and the largest value below 2³¹.
- Thresholds: the marks (±1 ulp); 0.2, 0.3883, 0.6511, 0.6723, 0.8153
  as `>` tests; float 0 at 0 and the smallest positive (C11, C6); timer 0
  at 0.
- Special values: each interrupt group into C6 and C11 with float 0 = 0
  and > 0, word 1 empty and set; 0x48 with a passenger already; the
  wall probe hit and miss.
- The passenger marker: the adapter maps the word to a `MarkerId`.

## 10. Considered and rejected

- **Calling 4c-6's functions directly** (4c-6's text): Q-4dS4-1 (a).
- **A shared update for the walk and the idle:** only the tail is equal;
  one helper for the tail.

## 11. Open questions

The group's (kazooie.md §11): Q-4dS4-1, Q-4dS4-4, Q-4dS4-10 (C7's stop point), Q-4dS4-11 (4c-6's slot
state names 3 and 4: `DROPPED` and `DELIVERED` from S4's read, against
4c-6's (P) `DROPPED` and `PICKED`; a note to 4c-6). Answered 2026-11-18:
Q-4dS4-1 by P2-100 ((a)), Q-4dS4-4 by P1-04, Q-4dS4-10 by P2-149 (the
panic of `truncate_to_i32` with O9's stopping case in the
specification), Q-4dS4-11 by P2-101 (3 `DROPPED`, 4 `DELIVERED`; 4c-6
renames).

Demands: on 4c-6 (`AbilitiesWorld`): `drop_off(slot, at, yaw)`,
`drop_off_carried(slot, at, yaw)`, `enter_pack(passenger)`,
`fly_into_pack(passenger, target, t, progress, slot)` (Q-4dS4-1 (a));
on 4c-5: `set_pack_shown`, `set_backpack_state`, `backpack_anchor`,
`set_backpack_pose`, `pack_passenger`, `set_pack_passenger`,
`run_sound_script` (`func_8009D454`, 4c-5 C4), the sound names; on 4c-2:
the input enable of intent 0 (`bainput_enable`; 4c-2's name), `backpack_busy`;
on 4b: none new — `show_counter(item: HudItem, value: u32, extra: u32)`
(`func_800D2498`, 4b INTERFACE and 4b-4 `ui.md`: C7 passes
`truncate_to_i32(timer 0) as u32`, the C's `s32` in a `u32` slot, the
same bits), `sphere_hit` (`func_800C6C94`, 4b-2 `collision.md` F5,
`CollisionWorld`), `start_track_if_free` (`func_800FC6B0`: ported in
bt-audio, reached through 4b's audio service).

## 12. Checks

- [x] All 46 functions read in full (the two the compact listing missed,
      `bstaxi_entrypoint_1` and `func_80801600_bstaxi`, from the source).
- [x] The four argument-less calls checked in the assembly.
- [x] The stop point and its O9 case stated; no random draw.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/taxi_pack.rs`).
- [x] The owners of `func_800D2498` (4b-4) and `func_800C6C94` (4b-2)
      checked in their plans.
- [ ] Not checked: who sends interrupt 0x6E and the value range of its
      float (C7's stop point, Q-4dS4-10).
