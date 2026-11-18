# Plan: `player::states::die`, `::choke_die`, `::crash_out` (from `ba/sudie.c`, `bs/die.c`, `bs/chokedie.c`, `bs/crashout.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Callees: `CALLEES.md`.

## 1. Summary

`ba/sudie.c` holds the death helpers twenty families call (trigger the death, announce it to
the party, the knock-away start with the death camera and timer 9, the frame, the end, the
variant on the spot, the deferring interrupt answer, the death's terminal velocity in water).
`bs/die.c` is the pair's three deaths (0x41, 0x102, 0x103): knocked away, two bounces with
dust, then waiting for the timer; deep water hands over to drowning. Choke-die (0x120) and
crash-out (0x11F) are their own families that call the helpers through `PlayerStatesWorld`.
`ba/sudie.c` and `bs/die.c` share the mapping module `states::die`: one family, direct calls.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | sudie `_0` (11 TUs; `_5`, `_10`) | – | `signal_death` [D: called without arguments, a0 is the player] | none | – | none | – | – | – |
| C2 | sudie `_1` (12 TUs; `_4`, `_9`) | party | `party_byte_f9` = 0: `broadcast(0x9F, slot)`, the party byte set 1, `current_dialog`'s end | none | the slot word | none | – | – | – |
| C3 | sudie `_2`, `_3` (6 TUs), `_4` (`_2`, `_3`, `bs/die`) | modes, yaw, physics, collision, camera, timer 9 | `_4`: C2, `set_modes(1,1,2,3)`, own position, `hit_origin`, `yaw_towards_point` (None → 0), `Yaw::set_ideal(normalize_degrees(yaw + 180))`, `apply_ideal`, the speed, target yaw, horizontal velocity, vertical velocity, gravity, marker collision off, eyes closed, `set_state_camera(10)`, the letterbox opening, `set_death_camera_height` (L1), `play_death_music`, timer 9 | `normalize_degrees` and `yaw_towards_point` (NaN or huge positions) **after** C2 and the modes' stores | `_3`'s gravity arrives as an `s32` holding the float's bits [D: o32 passes it in a3 either way; `f32` in Rust] | none | speeds and times are callers' literals | – | – |
| C4 | sudie `_5` (7 TUs), `_10` (3) | timer 9 | `_5`: `align_to_floor(0)`, `count_down(9)` → C1; `_10`: the same without the align | none | `_5`, `_10` are `int` without `return` [D; no caller reads] | none | timer any `f32` | – | – |
| C5 | sudie `_6` (7), `_8` (3) | – | `_6`: `reset_gravity` [D: no arguments], `clear_forced_camera`, the letterbox closing, eyes open; `_8`: the control mask's pop [D: no arguments], `clear_forced_camera`, the letterbox closing | none | – | none | – | – | – |
| C6 | sudie `_7` (`bs/die` ×3) → bool | – | water height, floor height, timer 9 ≠ 0, water found, in water, y < water − 150, water − floor > 100 (short-circuit order) | none | the short-circuit "and" as a result 0/1 [O13] | none | – | – | – |
| C7 | sudie `_9` (3 TUs) | as C3 without the knock | control mask push 0x20, C2, marker collision off, camera 10, letterbox, death camera height, music, timer 9 3.6 s, `impact_shake(3, 2)` | none | – | none | – | – | – |
| C8 | sudie `_11` (`bs/die`, choke-die, `beemain`, `sub`) | – | `StateMachine::interrupt` (result unused) [D: no arguments], `answer_interrupt_later` | none | – | none | – | – | – |
| C9 | sudie `_12` (`kaz/die`) | terminal velocity | `in_water` [D: no arguments]; the death's terminal velocity (a literal passed as bits [D]) or `reset_terminal_velocity` [D] | none | – | none | – | – | – |
| C10 | die enters `_0`, `_4`, `_8` | controller, scratch float 0 (speed), word 0 (phase) | the death animation (reset, smooth off, index, subrange, duration, once, start), speed 250, C3 with the variant's literals, expression, cry, rate; phase 0 | as C3 | – | none | – | – | – |
| C11 | die updates `_1`, `_5`, `_9` | phase, speed | C4; target speed; phase 0→1→2→3 on landing tests (variant 1 by `is_stable` twice with the bounce, 2 and 3 by `about_to_land`), phase 2 slows by 12 (7) clamped at 0, dust above 140, ends when the animation stops; then C6 → `DROWN` (0x54); one `set_state` | none | phase word [O2: `DeathPhase(u32)`, switch with no default] | none (`max_f32`) | phases 0 to 3 | scratch words | – |
| C12 | die exits `_2`, `_6`, `_10`; getters `_3`, `_7`, `_11` | – | C5 [D: called without arguments], expression off (`_2`, `_6`, at different places), pitch and roll ideals 0 | none | getter index any `int` | none | scripts 0 to 3 (4d §4.1) | – | – |
| C13 | `func_80800000_bsdie` (3 updates) | – | `puff_low(angle, 230)` for the angles 0 to 315 by 45 | none | – | none (the float sum is exact) | – | – | – |
| C14 | choke-die `_0` enter, `_1` update, `_2` exit, `_3` getter | timer 0 | `_0`: the cough animation, modes, velocity cleared, stop, camera 10, death camera 30, music, timer 0 3.8 s, marker collision off, face sequence, `announce_death`; `_1`: nine animation marks in order (face sequence stop, eyes, four coughs, three thuds), `count_down(0)` → `trigger_death`; `_2`: eyes, pitch, roll, `clear_forced_camera` | none | the marks and pitches passed as integer bits [D: K&R, the same bits] | none | – | – | – |
| C15 | crash-out `_1` enter, `_2` update, `_0` exit, `_3` getter, `func_808000B0` phase, `func_80800000` sounds | scratch word 0 (phase), float 0 (speed), timer 0 | `_1`: yaw ← `Interrupt::value`, step cycle, rumble, marker collision off, eyes closed, speed 600, phase 1; `_2`: `countdown_step(speed, delta × 300)`, target speed, by phase: sounds, at 0.2 with no health → phase 3, stopped → phase 2; 2: stopped → stand (1); 3: sounds, `count_down(0)` → `trigger_death`; `func_808000B0` stores the phase **then** sets it up (1 crash animation, 2 get up, 3 death camera, `announce_death`, timer 0 set); `_0`: `make_invulnerable_briefly` [D: no arguments], marker collision on, eyes open | none | phase word [O2: `CrashPhase(u32)`]; `_808000B0` passes the speed's bits as an `s32` [D] | none | phases 1 to 3 | scratch | – |

C3: the stores before the stop stay before it (O7 holds: no helper reorders; the stopping input
is a player or hit origin with a NaN coordinate, O9 case for `_4`).

## 3. State

No globals. Tables `D_80800960`/`970`/`980_bsdie`, `D_808002B0_bschokedie`, `D_808003D0_bscrashout`:
the getters' `match` (R-4.3). Scratch views (O3, 4d §4.1): die `death_phase` (word 0),
`death_speed` (float 0); crash-out `crash_phase` (word 0), `crash_speed` (float 0). Timer 9:
`StepTimerId::DEATH` (T4); timer 0 is local to choke-die and crash-out: `DEATH_DELAY` (T9).

## 4. Types

```rust
pub struct DeathPhase(pub u32);  // KNOCKED 0, BOUNCED 1, SLIDING 2, LYING 3 [O2]
pub struct CrashPhase(pub u32);  // CRASHING 1, GETTING_UP 2, DYING 3 [O2]
/// The literals that tell the two landing deaths apart (code, not data).
struct LandingDeath { land_height: i32, first_end: f32, first_duration: Option<f32>, second_end: f32, slowdown: f32 }
```

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `basudie_entrypoint_0` | `trigger_death(world, player)` | ported; PSW forwards | C1 | fixed |
| F2 | `_1` | `announce_death` | ported; PSW | C2 | fixed |
| F3 | `_2`, `_3` | `start_death(…, speed, vertical_velocity, gravity)`, `start_death_with_camera(…, camera_height)` | ported; PSW | C3 | fixed |
| F4 | `_4` | `start_death_timed(world, player, speed, vertical_velocity, gravity, camera_height, death_time)` | ported (seven parameters with the world) | C3 | fixed |
| F5 | `_5`, `_10` | `update_death`, `update_death_in_place` | ported; PSW | C4 | fixed |
| F6 | `_6`, `_8` | `leave_death`, `leave_death_in_place` | ported; PSW | C5 | fixed |
| F7 | `_7` | `in_deep_water_while_dying(world, player) -> bool` | ported | C6 | fixed |
| F8 | `_9` | `start_death_in_place(…, camera_height)` | ported; PSW | C7 | fixed |
| F9 | `_11` | `answer_death_interrupt` | ported; PSW; the die getters name it directly | C8 | fixed |
| F10 | `_12` | `set_death_terminal_velocity` | ported; PSW | C9 | fixed |
| F11 | die `_0`, `_4`, `_8` | `die_knocked_enter`, `die_landing_enter`, `die_falling_enter` | ported; shared private `play_death_animation(world, player, animation, end, duration)` (the controller's seven calls in one order, O7) | C10 | preferred (helper) |
| F12 | die `_1` | `die_knocked_update` | ported | C11 | fixed |
| F13 | die `_5`, `_9` | `die_landing_update`, `die_falling_update` | ported; both call `update_landing_death(world, player, &LandingDeath)` (near copies: the landing height, `set_end` vs `set_end_and_duration`, the two ends and the slow-down differ) | C11 | preferred |
| F14 | die `_2`, `_6`, `_10` | `die_knocked_exit`, `die_landing_exit`, `die_falling_exit` | ported (three orders of the same calls: kept apart) | C12 | fixed |
| F15 | die `_3`, `_7`, `_11` | `die_knocked_hook`, `die_landing_hook`, `die_falling_hook` | getters | C12 | fixed |
| F16 | `func_80800000_bsdie` | `puff_dust_ring` | ported | C13 | preferred |
| F17 | choke-die `_0`, `_1`, `_2`, `_3` | `choke_die_enter`, `_update`, `_exit`, `choke_die_hook` | ported; interrupt entry: thin hook calling PSW `answer_death_interrupt` | C14 | fixed |
| F18 | crash-out `_1`, `_2`, `_0`, `_3` | `crash_out_enter`, `_update`, `_exit`, `crash_out_hook` | ported; interrupt entry: thin hook to 4c's `answer_interrupt_later` | C15 | fixed |
| F19 | `func_808000B0_bscrashout` | `set_crash_phase(world, player, CrashPhase)` | ported | C15 | fixed |
| F20 | `func_80800000_bscrashout` | `crash_sounds` | ported | C15 | preferred |

36 functions, all ported; no merge (the near copies share F13's helper), none deferred.
Bounds: `DieBounds = PlayersState + StateMachineWorld + PlayerWorld + PartyWorld + AppearanceWorld +
PlayerEffectsWorld + CameraWorld + PlayerCollisionWorld` (+ 4a's `MessageReplies` for
`broadcast`); `ChokeDieBounds`, `CrashOutBounds` add `PlayerStatesWorld` (they call the
helpers across families).

## 6. The cut

`states/die.rs` (F1 to F16; 26 functions, the helpers first), `states/choke_die.rs`,
`states/crash_out.rs`. No function over 50 lines; F12 and F13 by `match` on the phase.
Repeated: the controller sequence ×3 (F11's helper), the update's tail (C6 → drowning, one
`set_state`) ×3 (`death_next_state`, private). O7: both helpers only move calls that are
consecutive at every site.

## 7. Idioms

- The phase `switch`es have no default: `match` on the phase constants with `_ => {}` named
  "LYING and any other: nothing", as the original's fall-through (variant 1: SLIDING falls
  into LYING's `break`).
- Choke-die's marks: in order, the two face/eye toggles, then the coughs and the thuds as two
  private `const` slices of (mark, sound, pitch, volume) iterated in order (the mark 0.4 is
  tested twice, as the original).
- `puff_dust_ring` keeps the float angle stepped by 45 (exact).

## 8. Names (N …)

N1 the three deaths **knocked** (0x41), **landing** (0x102), **falling** (0x103); proposed to
4c-3 as `DIE`, `DIE_LANDING`, `DIE_FALLING` (P). N2 0x11F `CRASH_OUT`, 0x120 `CHOKE_DIE` (4c-3's).
N3 **death camera** (L1's), **death time** (timer 9), **announce** (C2), **trigger** (C1).

## 9. For the specification and the adapter

- Getters by `Call::address_of`, overlays `bsdie`, `bschokedie`, `bscrashout`; the die and
  choke-die tables' interrupt entry is the loader stub `_basudie_entrypoint_11` (resident
  symbol), crash-out's the resident `func_80099AA8`.
- Specials: C2 `party_byte_f9` 0 and 1; C3 the hit origin equal to the position in x and z
  (yaw `None`), a NaN coordinate (O9: stops after C2's broadcast and the modes); C4 timer 9 at
  0, at one delta, above; C6 each conjunct false alone, y exactly water − 150, water − floor
  exactly 100; C11 each phase with each test both ways, speed at 140 and 152, 12 and 0; C14
  each mark hit and missed, timer 0; C15 phase 1 at 0.2 with health 0 and 1, phases 2 and 3,
  the speed at 0 (the countdown stops).
- Stubs: `set_state`, `signal_death`, `broadcast`, the party's, `current_dialog`, the
  camera's (4b-3, L1), the letterbox, `answer_interrupt_later`; PSW methods for choke-die and
  crash-out. Levels 1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).

## 10. Considered and rejected

- One death state with a variant parameter: three rows, three getters; exits differ in order.
- `start_death_timed` with a parameter struct (mapping's `rust_notes`): seven values that each
  caller passes as literals once; a struct adds a type and no meaning. Preferred.
- A shared exit for the three deaths: the calls' order differs (C12).

## 11. Open questions

- **Q-4dS1-5:** the names N1 for 0x41, 0x102, 0x103 (proposed to 4c-3). Assumed as written.
  **Answered (2026-11-18, P1-04):** accepted as provisional (P); `DIE`, `DIE_LANDING`,
  `DIE_FALLING` go into 4c-3's `StateId` block with S1's first ported unit.

## 12. Checks

Brief §10 ticked; 36 functions once; stop points and wraps filled; O9 case named for C3; no
table values; declarations compile (`src/die.rs`). Not checked: nothing (Q-4dS1-1 answered by
P1-01).
