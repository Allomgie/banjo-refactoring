# Plan: the shack pack and the snooze pack — `actors::player::states::banjo::{shack_pack, snooze_pack}` (S4 unit 6; from `bs/ban/shack.c`, `bs/ban/snooze.c`, decomp dd255b2)

The group's progress note, cut, state names and questions are in
[kazooie.md](kazooie.md). Callee names and reach: [CALLEES.md](CALLEES.md).

## 1. Summary

Banjo alone hidden in his backpack as a shack (class 19, `SHACK_PACK`:
getting in 0x16A, out 0x16B, standing 0x16C, walking 0x16D, the jump
0x16E, the drone 0x5E and the rest 0x5F) and asleep in it (class 20,
`SNOOZE_PACK`: getting in 0x171, out 0x172, the crawl 0x170, sleeping
0x16F with its healing, the drone 0x60 and the rest 0x61). Two families
(`ShackPackBounds`, `SnoozePackBounds`), one session each (the backpack
model, the stick's zones, the collision size; the snooze also forces
camera 8). One random draw (the shack's stride sound, O13). No stop
point. No family memory. The two TU parts are near copies in their
session and wrapper functions; they stay two modules (two classes).

## 2. Contract (ids C)

Common rows as U1 §2. Buttons and intents by 4c-2's names.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bsbanshack`, `func_80800074_bsbanshack` (C5 to C8) | r A, Z, stick | `074`: stick out → 0x16D, then as `000`. `000`: A pressed → 0x16E; `slip_requested` → 1; fall damage ahead → 0x3D; Z released → 0x16B; the last wins | none | – | none | `next` any state | – | – |
| C2 | `func_80800100_bsbanshack` | r stick | zone 0 → target speed 0, else `lerp(position, 30, 300)` | none | – | none | – | – | – |
| C3 | `func_80800164_bsbanshack` (`leave_shack_pack_session`; also `_430`, `_928`, `_BF0`, parameterless wrappers: the player passes through a0, asm), `func_8080021C_bsbanshack` (`enter_shack_pack_session`) | r next / previous / current state's class | leave ([D] `int` without `return`): next of class 19 → backpack not 5: backpack 5; else backpack not 1: backpack 1; pack shown; current state not 0x16B → `play_once(0x6F, 5.5)`, `evaluate_animation`; `reset_size`; `pop_zones`. Enter ([D]; `arg | 0` a matching artefact): previous not of class 19 → backpack 5, pack hidden, `push_zones`, zone maxima 0.12 and 1, `set_size(53, 25)`, `set_probe_top(53)` (the floats passed as bit patterns in integer registers: the O32 slots of floats) | none | class 19 | none | – | the three wrappers and `164` one Rust hook | – |
| C4 | `func_808002AC`, `_30C`, `_37C`, `bsbanshack_entrypoint_0` (0x16A, getting in) | r/w byte 1 (inside) | exit ([D]): byte 1 set → C3 leave (without arguments, asm); else backpack (`state` without arguments, asm) not 1 → shown, backpack 1. The empty `if` is a matching artefact. Enter: byte 1 := 0, the animation, modes, speed 0, intent 5 off. Update: intent 5 on; a sound at 0.31; **at 0.1976 byte 1 := 1, C3 enter**; stopped → 0x16C | none | – | none | – | – | – |
| C5 | `func_80800450`, `_4AC`, `bsbanshack_entrypoint_1` (0x16B, getting out; exit C3) | r animation | enter: C3 enter (without arguments, asm; previous of class 19: nothing), the animation, modes, speed 0. Update (`getAnimCtrlPtr` without arguments, asm): `play_voice_random` at 0.29 and 0.74; at 0.1351 vertical 600; at 0.6757 backpack 1, shown; stopped → 1 | none | – | none | – | – | – |
| C6 | `func_808005DC`, `_744`, `_770`, `_7A0`, `bsbanshack_entrypoint_2` (0x16E, the jump) | r/w byte 0 (phase), word 1 (landed once) | `5DC(p)`: 0: reset gravity. 1: word 1 := 0; the jump animation (index, duration 1, transition 0.134, start 0.14, subrange 0 to 0.7, once); modes; vertical 610; gravity −1000; `play_voice_with_volume`. 2: end 0.81 over 3.2. 3: end 1 over 0.8. Byte 0 := p. Exit: `5DC(0)`, C3 leave. Enter: C3 enter, byte 0 := 0, `5DC(1)`. Update: A released while rising → reset gravity; 1: C2; stopped → 2; `about_to_land(90)` → 3. 2: C2; `about_to_land(90)` → 3. 3: stable → word 1 zero → word 1 := 1, `refresh_footsteps`; stopped → 0x16C; C1 (`074`); still 0 → speed 0. Fall damage → 0x3D | none | phase as a byte | none | phases 0 to 3 | – | – |
| C7 | `func_80800948`, `_9E4`, `bsbanshack_entrypoint_3` (0x16D, walking; exit C3) | r stick, speed | enter: C3 enter, the walk loop, modes, duration range 0.1 to 5, `set_speed_range(30, 300, 0.8, 0.5)`, duration scale 1. Update: C2; `step_at_frame` 0.25 and 0.75; at 0.51 a voice chosen by **one random draw** (`Rng::next_unit` below 0.5: one of two sounds); stick in zone 0 and `slower_than(3)` → 0x16C; C1 (`000`) | none | – | none | the draw exactly 0.5 | – | – |
| C8 | `func_80800C10`, `_C6C`, `bsbanshack_entrypoint_6` (0x16C, standing; exit C3) | – | enter: C3 enter (without arguments, asm), the idle loop, modes, speed 0 (the casts are matching artefacts). Update: C1 (`074` from 0); `set_state` (the `| … & 0xFF` is a no-op) | none | – | none | – | – | – |
| C9 | `func_80800AD0`, `_AF8`, `_B20`, `bsbanshack_entrypoint_4` (0x5E); `func_80800B54`, `_B7C`, `_BA4`, `bsbanshack_entrypoint_5` (0x5F) | – | the drone and the rest as U5 C13 (C3 for the session; every call without arguments passes the player in a0, asm); the rest's update → 0x16C | none | – | none | – | – | – |
| C10 | `func_80800000_bsbansnooze` (`leave_snooze_pack_session`; also `_37C`, `_4C0`: parameterless, asm), `func_80800098_bsbansnooze` (`enter_snooze_pack_session`) | r next / previous class | leave ([D]; `arg | 0`): next of class 20 → backpack not 6: backpack 6; else backpack not 1: backpack 1; shown; `reset_size`; `pop_zones`; `clear_forced_camera`. Enter ([D]): previous not of class 20 → hidden, backpack 6, `push_zones`, zone maxima 0.12 and 1, `set_size(60, 30)`, `force_camera(8)` | none | class 20 | none | – | – | – |
| C11 | `func_80800128_bsbansnooze` (C14) | r stick | zone 0 → speed 0, else `lerp(position, 50, 100)` × scale | none | – | none | – | – | – |
| C12 | `func_8080019C`, `_1FC`, `_278`, `bsbansnooze_entrypoint_0` (0x171, getting in) | r/w byte 1 | as C4 with C10 (exit's calls without arguments, asm); enter: a voice, intent 1 off; update: intent 1 on, `play_effect` at 0.18, `play_sound` at 0.22, at 0.1184 hidden and backpack 2, **at 0.3703 byte 1 := 1, C10 enter**; stopped → 0x16F | none | – | none | – | – | – |
| C13 | `func_8080039C`, `_414`, `bsbansnooze_entrypoint_1` (0x172, getting out; exit C10) | – | enter ([D] `int` without `return`): C10 enter, the animation, modes, speed 0, `play_effect`. Update ([D]): a voice at 0.77; at 0.6556 backpack 1, shown; stopped → 1 | none | – | none | – | – | – |
| C14 | `func_808004E0`, `_588`, `bsbansnooze_entrypoint_2` (0x170, the crawl; exit C10) | r animation timer, stick | enter: C10, the crawl loop, modes, `set_bounded_speed(100, 3.5)`, duration range, `set_speed_range(50, 100, 0.7, 0.7)`, scale 1. Update: C11 with the scale `evaluate(timer, snooze curve, 3)` (the curve: ROM, `SoloStateTables::snooze_crawl_curve`, by symbol O14); zone 0 and `slower_than(3)` → 0x16F; Z released → 0x172; in water → 0x4C | none | – | none | – | the curve by symbol | – |
| C15 | `func_8080076C`, `_794`, `_8A4`, `bsbansnooze_entrypoint_5` (0x16F, sleeping) | r/w byte 0 (snore phase), timer 0, health | exit: `open_eyes` (without arguments, asm), C10 leave. Enter: C10 enter; the sleep animation (index, 2, transition 0.6, looped); modes; bounded yaw speed; speed 0; `close_eyes`; timer 0 := 1; health equal to the maximum → `change_health(0)`; byte 0 := 0 when the previous state is 0x170, else 1. Update: timer 0 run out → timer 0 := 1; below the maximum → the heal jingle (`func_800FC660(8)`, bt-audio `start_track_at`'s wrapper), `change_health(1)`; byte 0 set → `play_voice_random` at 0.1 (phase 1) or 0.01 (phase 2), `play_effect` (the random form) at 0.5; at 0.99 byte 0 := 2; Z released → 0x172; in water → 0x4C | none | phase as a byte | none | phases 0, 1, 2 | – | – |
| C16 | `func_8080064C`, `_674`, `_69C`, `bsbansnooze_entrypoint_3` (0x60); `func_808006D0`, `_6F8`, `_720`, `bsbansnooze_entrypoint_4` (0x61) | – | as C9 with C10 (asm checked); the rest's update ([D]) → 0x16F | none | – | none | – | – | – |

Bugs and quirks: twenty calls without arguments or from parameterless
wrappers (C3's three wrappers; C4's two; C5's two; C8; C9's four;
C10's two wrappers; C12's two; C15; C16's four): the player in a0 at
each (asm checked): passed explicitly (category D). Shack's leave plays
the get-out animation when the shack is left from any state but 0x16B
(C3). Sleeping at full health still calls `change_health(0)` (C15).

Exceptions: O6: none. O7: C3's and C10's orders. O8: none. O9: none.
O13: C7's draw, one per stride at 0.51.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| shack +0x15C byte 0 | the jump's phase | `shack_jump_phase` / `set_…` |
| shack +0x15D byte 1 | inside (C4) | `shack_inside` / `set_shack_inside` |
| shack +0x160 word 1 | landed once (C6) | `shack_landed` (`word_view`, 0 or 1) |
| snooze +0x15C byte 0 | the snore phase | `snooze_snore_phase` / `set_…` |
| snooze +0x15D byte 1 | inside (C12) | `snooze_inside` / `set_snooze_inside` |
| timer 0 | the heal tick | 4c-3 `StepTimers` |
| the crawl curve (three points) | ROM content | `SoloStateTables::snooze_crawl_curve` (U1 T3) |

No memory; L1: none.

## 4. Types (ids T)

- **T1 `ShackJumpPhase { Leave = 0, Rise = 1, Fall = 2, Land = 3 }`** and
  **`SnorePhase { Silent = 0, First = 1, Cycling = 2 }`** [preferred].
- U1's `SoloStateTables` gains `snooze_crawl_curve` [fixed, Q-4dS4-3, P1-03: held in `StateTables::solo`].

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000`, `func_80800074_bsbanshack` | `fn shack_button_state<W>(…, next) -> PlayerStateId`, `fn shack_move_state<W>(…, next)` | ported | C1 | fixed |
| F2 | `func_80800100_bsbanshack` | `fn shack_walk_speed<W>` | ported | C2 | fixed |
| F3 | `func_80800164`, `_430`, `_928`, `_BF0_bsbanshack` | `leave_shack_pack_session<W>` (a hook too) | `430`, `928`, `BF0` merged (parameterless wrappers) | C3 | fixed |
| F4 | `func_8080021C_bsbanshack` | `enter_shack_pack_session<W>` | ported | C3 | fixed |
| F5 | `func_808002AC`, `_30C`, `_37C`, `bsbanshack_entrypoint_0` | `shack_pack_enter_exit`, `_enter`, `_update`, `shack_pack_enter_hook` | ported | C4 | fixed |
| F6 | `func_80800450`, `_4AC`, `bsbanshack_entrypoint_1` | `shack_pack_leave_enter`, `_update`, `shack_pack_leave_hook` | ported | C5 | fixed |
| F7 | `func_808005DC`, `_744`, `_770`, `_7A0`, `bsbanshack_entrypoint_2` | `fn set_shack_jump_phase<W>`, `shack_pack_jump_exit`, `_enter`, `_update`, `shack_pack_jump_hook` | ported | C6 | fixed |
| F8 | `func_80800948`, `_9E4`, `bsbanshack_entrypoint_3` | `shack_pack_walk_enter`, `_update`, `shack_pack_walk_hook` | ported | C7 | fixed |
| F9 | `func_80800AD0`, `_AF8`, `_B20`, `bsbanshack_entrypoint_4`; `func_80800B54`, `_B7C`, `_BA4`, `bsbanshack_entrypoint_5` | `shack_pack_drone_*`, `shack_pack_drone_hook`; `shack_pack_rest_*`, `shack_pack_rest_hook` | ported | C9 | fixed |
| F10 | `func_80800C10`, `_C6C`, `bsbanshack_entrypoint_6` | `shack_pack_idle_enter`, `_update`, `shack_pack_idle_hook` | ported | C8 | fixed |
| F11 | `func_80800000`, `_37C`, `_4C0_bsbansnooze` | `leave_snooze_pack_session<W>` (a hook too) | `37C`, `4C0` merged | C10 | fixed |
| F12 | `func_80800098_bsbansnooze` | `enter_snooze_pack_session<W>` | ported | C10 | fixed |
| F13 | `func_80800128_bsbansnooze` | `fn snooze_walk_speed<W>(…, scale: f32)` | ported | C11 | fixed |
| F14 | `func_8080019C`, `_1FC`, `_278`, `bsbansnooze_entrypoint_0` | `snooze_pack_enter_exit`, `_enter`, `_update`, `snooze_pack_enter_hook` | ported | C12 | fixed |
| F15 | `func_8080039C`, `_414`, `bsbansnooze_entrypoint_1` | `snooze_pack_leave_enter`, `_update`, `snooze_pack_leave_hook` | ported | C13 | fixed |
| F16 | `func_808004E0`, `_588`, `bsbansnooze_entrypoint_2` | `snooze_pack_crawl_enter`, `_update`, `snooze_pack_crawl_hook` | ported | C14 | fixed |
| F17 | `func_8080064C`, `_674`, `_69C`, `bsbansnooze_entrypoint_3`; `func_808006D0`, `_6F8`, `_720`, `bsbansnooze_entrypoint_4` | `snooze_pack_drone_*`, `_hook`; `snooze_pack_rest_*`, `_hook` | ported | C16 | fixed |
| F18 | `func_8080076C`, `_794`, `_8A4`, `bsbansnooze_entrypoint_5` | `snooze_pack_sleep_exit`, `_enter`, `_update`, `snooze_pack_sleep_hook` | ported | C15 | fixed |

61 functions (shack 34, snooze 27): 56 ported, 5 merged (F3's three
wrappers, F11's two); none split, deferred or dropped. Every getter's
interrupt: thin `shack_interrupt` / `snooze_interrupt` over
`answer_interrupt`, the drones' `drone_interrupt` (S1).

## 6. The cut

Two files: `states/banjo/shack_pack.rs` (440 lines of C),
`states/banjo/snooze_pack.rs` (358). No function passes 40 lines of C.

## 7. Idioms

- The near copies across the two modules (C3/C10, C4/C12, C9/C16) stay
  apart: their classes, backpack models, sizes and camera differ; a
  shared generic would need five parameters.
- C7's choice: `if world.rng_mut().next_unit() < 0.5 { a } else { b }`
  (one draw, the C's comparison).

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/ban/shack`, `bs/ban/snooze` | `states::banjo::shack_pack`, `::snooze_pack` (the mapping's) | fixed |
| N2 shack states | 0x16A `SHACK_PACK_ENTER`, 0x16B `SHACK_PACK_LEAVE`, 0x16C `SHACK_PACK_IDLE`, 0x16D `SHACK_PACK_WALK`, 0x16E `SHACK_PACK_JUMP`, 0x5E `SHACK_PACK_DRONE`, 0x5F `SHACK_PACK_REST` | preferred (Q-4dS4-4) |
| N3 snooze states | 0x171 `SNOOZE_PACK_ENTER`, 0x172 `SNOOZE_PACK_LEAVE`, 0x170 `SNOOZE_PACK_CRAWL`, 0x16F `SNOOZE_PACK_SLEEP`, 0x60 `SNOOZE_PACK_DRONE`, 0x61 `SNOOZE_PACK_REST` | preferred (Q-4dS4-4) |

## 9. For the specification and the adapter

- Stubs: the backpack calls, zones, collision size and probe, the
  camera's force and clear, eyes, health (`health`, `max_health`,
  `change_health`), the jingle, the sounds, `drone_*`, `*_rest`,
  `slower_than`, `evaluate`, the random source.
- Thresholds: the marks; `slower_than(3)` at 3; the draw at 0.5;
  health at the maximum and one below; timer 0 run out exactly.
- C3's leave from 0x16B and from another shack state; C15's enter from
  0x170 and from another state; C4's and C12's exits before and after
  the inside mark.

## 10. Considered and rejected

- **One module for both packs:** rejected above (§7); two classes.

## 11. Open questions

The group's (kazooie.md §11): Q-4dS4-3 (the crawl curve's holder),
Q-4dS4-4 (the names; kazooie.md §8 corrected: 0x5E, 0x5F, 0x60, 0x61
are the drones and rests, not the enters and leaves). Answered
2026-11-18: Q-4dS4-3 by P1-03 (the curve in `StateTables::solo`),
Q-4dS4-4 by P1-04.

Demands: on 4c-4: `set_size`, `reset_size`, `set_probe_top`
(`PlayerCollision`, planned), `slower_than` (planned); on 4c-5:
`evaluate_animation`, `play_once`, the eye calls, `play_effect` (three
forms: `func_8009DF58`, `func_8009DF94`, `func_8009DFD4`, CALLEES rows
marked "check"); on 4b / L1: `force_camera(player, 8)`,
`clear_forced_camera(player)` (`CameraWorld`, as S4 U2 uses them); on
4c's vitals: `health`, `max_health`, `change_health`; on bt-audio:
`func_800FC660`'s wrapper of `start_track_at`.

## 12. Checks

- [x] All 61 functions read in full; each in one §5 row (56 + 5 = 61).
- [x] The twenty argument-less calls checked in the assembly.
- [x] One random draw stated; no stop point.
- [x] No quoted C, no values of initialised data (the crawl curve by
      symbol only), no ROM bytes.
- [x] Declarations compile (`workers/p4d/s4/src/shack_snooze_pack.rs`).
- [ ] Not checked: the three `play_effect` forms' owner names (CALLEES
      marks them "check the row").
