# Plan: player::states::kazooie::fly (from bs/kaz/fly.c, decomp FORK)

## 1. Summary

Kazooie's flight when she is alone: the same ten states as Banjo and Kazooie's
(take-off, fly, beak bomb, recovery, crash, bonk, hit, bounce, locked, drone), ids
0x161 to 0x17A, in the same session class 9 with the same flight memory. The TU is a
copy of `bs/bfly.c` with other literals and five hooks that differ in structure. Shape
(Q-4d-6, option a): this module holds Kazooie's hooks and getters and the `KAZOOIE`
profile; everything the two TUs share is `states::fly`'s (plan [fly.md](fly.md),
which carries both aliases on the merged items).

## 2. Contract

Rows C1 to C12 of [fly.md](fly.md) §2 apply with the Kazooie literals; the
differences:

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | fly update (F3) | as fly.md C3 | as fly.md C3 without `flight_pitch_rate` first and without the beak-bust test | none | none | none | the climb word: fly.md T25 | – | – |
| C2 | recovery update (F5) | memory +0x00, +0x15C | `about_to_land(90)`, `wants(Glide)`, `refresh_footsteps` | none | none | none | – | – | the unused velocity read (a getter into a local) |
| C3 | crash enter (F6) | previous state | `StateMachine::previous`; S1 `land_hard` (previous 0xE0) or `change_health(-1)` | none | none | none | – | – | – |
| C4 | crash update phase 1 (F6) | – | `is_stopped` → 0xBB, `is_falling_far` → 0xDF | none | none | none | phase fly.md T26 | – | – |
| C5 | knocked, bounce (F7, F8) | +0x15C (bounce) | `crash_launch` without the expression; `leave_flight` | none | none | none | – | – | – |
| C6 | locked (F9) | – | `force_camera(3)` in enter; `Player::is_locked` in update | none | none | none | – | – | – |
| C7 | interrupt (F1) | reply, flag 7 | fly.md F29, `answer_interrupt` | none | none | none | the code | – | – |
| C8 | getters (F10) | – | – | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7). The bounce's `landing_next_state` as fly.md C8.

## 3. State

None of its own. The flight memory and the scratch views are fly.md T1 and T3.

## 4. Types

- **T1 [preferred]** `FlightProfile::KAZOOIE` (fly.md T21): Kazooie's take-off
  animation and launch point, FLY = 0x162, the fly animation, tuning (her faster speed,
  her terminal velocity, her stronger boost lift), the aiming states 0x173, 0x174,
  0x179, her dive animations and sound, the sparkle script T2, the dive's ends (0x175,
  0x160, 0x173, 0x177, 0x101, 0x176), her recovery animation, sound and exit states
  (0x15D, 0x162) and sound, her crash and get-up animations, the second thud.
- **T2 [fixed O14]** `KAZOOIE_FLIGHT_SPARKLE: ParticleScriptRef` (alias
  `D_80801C10_bskazfly`), ROM content.

## 5. Functions

Declarations: `workers/p4d/s3/src/states/kazooie/fly.rs`.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| – | `func_80800000`, `808000AC`, `80800128`, `80800188`, `808003E0`, `80800974`, `808009C8`, `80800BDC`, `80800D24`, `808013BC`, `80801550`, `808017B0`, `8080198C`, `80801ABC`, `80801B50`, `80801B94`, `80801BB4` (all `_bskazfly`) | fly.md F4, F1, F2, F3, F24, F12, F13, F14, F15, F19, F22, F25, F26, F27, F28 (three) | merged into `states::fly` | fly.md | fixed |
| F1 | `func_80801AF0_bskazfly` | `kazooie_flight_interrupt` | hook | C7 | fixed |
| F2 | `80800248`, `80800320` | `take_off_enter`, `take_off_update` | hooks (fly.md F5, F6) | fly.md C2 | fixed |
| F3 | `8080042C`, `80800540`, `808008A8` | `fly_enter`, `fly_update`, `fly_exit` | hooks (fly.md F7 to F11) | C1 | fixed |
| F4 | `80800CF4`, `80800EB4`, `808010DC` | `beak_bomb_enter`, `beak_bomb_update`, `beak_bomb_exit` | hooks (fly.md F13, F16) | fly.md C4 | fixed |
| F5 | `8080111C`, `80801248`, `80801320` | `recovery_enter`, `recovery_update`, `recovery_exit` | hooks (fly.md F17, F18) | C2 | fixed |
| F6 | `80801448`, `80801640` | `crash_enter`, `crash_update` | hooks (fly.md F20, F21, F23) | C3, C4 | fixed |
| F7 | `80801800`, `80801898`; `80801838` + `808018D0`; `8080185C` + `808018F4` | `bonk_enter`, `flight_hit_enter`; `knocked_update`; `knocked_exit` | hooks; two pairs merged (identical) | C5 | fixed |
| F8 | `80801930`, `80801964` | `flight_bounce_enter`, `flight_bounce_update` | hooks | C5 | fixed |
| F9 | `808019C8`, `80801A38` | `flight_locked_enter`, `flight_locked_update` | hooks | C6 | fixed |
| F10 | `bskazfly_entrypoint_0` to `_9` | `take_off_hook` … `flight_drone_hook` | getters | C8 | fixed |

Count: 51 originals: 17 merged into `states::fly` (fly.md), 2 merged inside the TU
(the knocked pairs), 32 planned here; none split, deferred or dropped. The interrupt
arms: crash answers later, bounce and locked the default (fly.md F39), drone S1's
(fly.md F28), the rest F1 (the fly state too: no separate interrupt).

## 6. The cut

One file, `actors/player/states/kazooie/fly.rs`. No function over 80 lines
(`fly_update` 77: its parts are fly.md F8 to F10). The hooks that share a body with
bfly's call the fly.md helpers with `KAZOOIE`.

## 7. Idioms

- `_bafly_entrypoint_15()` (knocked exit) and `_bafly_entrypoint_18()` (bounce exit,
  merged) are called without arguments as the hook's first call: the player is in
  `$a0` [D].
- The beak bomb's aim (`func_808009C8`) and steering (`func_80800BDC`) read two
  neighbouring stack floats that the decompiler shows as separate, partly unset
  locals; the asm reads one vector (as bfly's). Merged with bfly's (fly.md F13, F14);
  no undefined read.
- The crash enter reads the previous state before its first call (the value is the
  one at entry).

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x161 to 0x17A | `common.rs` `KAZOOIE_TAKE_OFF` … `KAZOOIE_FLIGHT_DRONE` (proposal to 4c-3) |
| N2 | foreign states 0xBB, 0xBC, 0xBE, 0xDF, 0xE0, 0x101, 0x15D, 0x160 | the owners' names: S4 (Kazooie alone), this group's glide (0xBE `KAZOOIE_GLIDE`) and swim (0x15D, 0x160) |

## 9. For the specification and the adapter

As fly.md §9 with the Kazooie literals. Differences: the take-off launches at the
animation point 0.39; the recovery's `about_to_land(90)` leads straight to 0xDF
(no landing animation); crash phase 1 has no animation-point exit; the knocked
states' `flight_next_state` takes (0x162, 0xBB). Stop points: none. Random draws:
fly.md F4. DEVIATIONS [D]: §7's K&R calls.

## 10. Considered and rejected

- **One module for both families** (Q-4d-6 option b): fly.md §10.
- **Merging the locked and interrupt hooks with bfly's**: they differ in structure
  (`is_locked` vs `ControlLocks::top`, the camera, the 0x18 case). Rejected.

## 11. Open questions

None of its own; Q-4dS3-1 (`flight_aim`, P2-89: `(Vec3, Vec3)`) and Q-4dS3-3 (state
names, P1-04: (P) into 4c-3's block) apply, both answered 2026-11-18. The flight memory's
readers of this TU are listed with `fly.md` §3's Q-4d-7 evidence.

## 12. Checks

- [x] The C of all 51 functions read in full; each appears once in §5 (17 via fly.md).
- [x] Contract complete (with fly.md's rows); stop points and wraps "none".
- [x] Thresholds §9; no random value at a threshold.
- [x] Table pointer: T2 (O14).
- [x] Closed sets: fly.md T24 to T27.
- [x] No `&mut` output of its own.
- [x] No duplicate type (the profile is fly.md's struct).
- [x] One representation of the memory.
- [x] No function over 80 lines without helpers; no signature over seven parameters.
- [x] Repeated blocks: the fly.md helpers; O7 checked there.
- [x] Glossary; no placeholder name.
- [x] Initialised data named, no values.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions: none new.
- [x] Declarations compile.
