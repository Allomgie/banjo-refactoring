# Plan: `actors::bosses::hag1` — the machine's moves (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/moves.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

Three acts of Grunty's script that move the machine, run from Grunty's
block with the machine reached as her partner:

- the **spin**: after a delay the machine turns on the spot for a time
  (rate and time from `set_phase`), sparks flying at its sides, then all
  four lamps go out;
- the **charge**: twice "run at the target player, brake, turn a full
  circle", the drill spinning, kept inside the arena's ring;
- the **open hatch**: the lamps flicker while the hatch is open; the
  Clockwork Kazooie touching the hatch warps into the digger; when the
  time is up the charge follows.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. "The machine" is `machine_of`.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80805A00`; Grunty's update, `dialog_ended` | `spin_step`, `delay` | `end_camera`, `set_phase(phase, 1)`, `follow_with_camera`; step 1, delay 1.5 | – | – |
| C2 | `func_80805A64`; Grunty's update | the machine's yaw; `spin_step` | `aim_player_camera`; the main player's pause test (4c, `func_800F6D24`) → false; step 1: `step_timer(delay)` ran out → 2; step 2: `step_timer(spin_time)`, the machine's yaw += `turn_rate` × frame time, C9(not done), C3(`turn_rate`); done → the four lamps OFF, `release_player_camera` | C3's | steps 0 to 2 and one other; the frame the time runs out |
| C3 | `func_80805B8C`; C2, C6, C8 | – | by the turn's sign (> 0): C4 twice with the two points of that sign and the side angles -90, 90 | C4's | the sign 0 (the "else" points) |
| C4 | `func_80805C1C`; C3 | – | `chance(0.2)`; yes → the offset (`next_float_in` twice, the vector from length and angles), the point turned by the machine's yaw and moved to it; one emitter: place, velocity range (the offsets converted to `i16`, order as the original), start | **Draws:** one; three when it sparks | [D] C3 passes an integer in the unused second parameter (dropped) |
| C5 | `func_80805D64`; Grunty's update, `shot_ended`, C12 | moves; the machine's speed | pause 0, delay 1.5, the machine's `Motion::speed` 0, `charge_step` 1; `end_camera`, `follow_with_camera`, `set_phase(phase, 1)`, `engine::set_drill_mode(2)` | – | – |
| C6 | `func_80805DF4`; Grunty's update | moves; the machine's speed, yaw, position | §6.1 | C3's | **every step 0 to 7 and one other**; the arena's bound (§9) |
| C7 | `func_808062B8`; `engine::fling_players` | pause; the machine's speed | pause 2.0, speed 0 | – | – |
| C8 | `func_808063C8`; C6, `attacks::volley_step` | the machine's yaw | the yaw to the target player (4a `yaw_to_player_of`); the machine's yaw turned towards it by at most rate × frame time; the difference before the turn over 20 → C3(the turn's delta); reached := within 10; with sound → C9(not reached) | C3's | the 20 and the 10 on both sides |
| C9 | `func_808064CC`; C2, C6, C8 | `turn_sound` | `kit::audio`'s loop at her position | – | – |
| C10 | `func_80807698`; Grunty's activation | – | lit := forced or `flicker_step` ≠ 0; each lamp of the mask: `lamps::set_state(LIT or OFF)` | – | the mask's four bits |
| C11 | `func_80807754`; Grunty's update | `Hatch` | open time, flicker timer 2, step 1, the mask := the lamps not OFF (`lamps::state`); `end_camera`, `set_phase(phase, 1)`, `engine::set_mode(IDLING)` | – | – |
| C12 | `func_8080783C`; Grunty's update | `Hatch`, behaviour bit 17 | HUD item 0x10B (`interior_targets_left`); the main player is the Clockwork Kazooie and the machine's bone 7 (`kit::skeleton`) touches it (radius 50) → `entered`, bit 17 := `entered` (`set_in_snapshot`, §0.2; Q-5b4-8), music stop, warp to map 0x18A; the flicker (§6.2); the open time is over (`func_800D90A4`) and not entered → `say_once(10)` false → `say`; `engine::set_mode(RUNNING)`; C5(next); **true** | **Draws:** one per masked lamp in step 2 | the flicker's steps; inside and outside the touch |

Exceptions: none of O6, O7, O9.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| Grunty +0x14 .. +0x3F | game state | `Moves` (T1) |
| Grunty +0x98 .. +0xA3 | game state | `Hatch` (T2) |
| the machine's `Motion::speed` (+0x24), yaw (+0x48), position | game state | the machine's actor (R-other: Grunty's acts move her partner) |
| `D_8080A084` … `D_8080A0A8`, `D_8080A0B4`, `D_8080A0EC` | initialised data | `MovesData::{spark_points, spark_particles, turn_sound}` |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/moves.rs` (compiled).

- **T1 `Moves`**: `pause` +0x14, `delay` +0x18, `spin_time` +0x1C,
  `turn_rate` +0x20 (signed), `turn_sound: LoopSound` +0x24, `spin_step:
  u8` +0x25 (O2: 0 to 2), `charge_step: i16` +0x28 (O2: 0 to 7),
  `turn_left` +0x2C, `run_time` +0x30, `run_timer` +0x34, `run_speed`
  +0x38, `aim_rate` +0x3C. `set_phase` (hag1 C37) writes `spin_time`,
  `turn_rate`, `run_time`, `run_timer`, `run_speed`, `aim_rate` for its
  four move phases.
- **T2 `Hatch`**: `open_time` +0x98, `flicker_timer` +0x9C, `entered:
  bool` +0xA0 (`i16`, 0/1), `lamps: u8` +0xA2 (a bit per lamp),
  `flicker_step: u8` +0xA3 (O2: 0 to 2).
- **T3 `MovesData`**. Constants (p): the delays (1.5), the reach and
  spark angles (10, 20), the speed step (300), the full turn (360), the
  arena's radius and its two shrink factors, the touch radius (50), the
  flicker times (2, 0.8), `MAP_INSIDE`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80805A00` | `moves::start_spin(world, actor, Phase)` | ported | C1 |
| F2 | `func_80805A64` | `moves::spin(world, actor) -> bool` | ported | C2 |
| F3 | `func_80805B8C` | `moves::spark_sides(world, actor, turn)` | ported | C3 |
| F4 | `func_80805C1C` | `moves::spark(world, actor, &point, side_angle)` | ported | C4 |
| F5 | `func_80805D64` | `moves::start_charge(world, actor, Phase)` | ported | C5 |
| F6 | `func_80805DF4` | `moves::charge(world, actor) -> bool` with helpers (§6.1) | split | C6 |
| F7 | `func_808062B8` | `moves::pause_charge` | ported | C7 |
| F8 | `func_808063C8` | `moves::turn_machine_to_player(world, actor, with_sound, rate) -> bool` | ported | C8 |
| F9 | `func_808064CC` | `moves::turn_sound(world, actor, on)` | ported | C9 |
| F10 | `func_80807698` | `moves::relight_lamps(world, actor, force)` | ported | C10 |
| F11 | `func_80807754` | `moves::open_hatch(world, actor, Phase, open_time)` | ported | C11 |
| F12 | `func_8080783C` | `moves::hatch_open(world, actor, next: Phase) -> bool` | ported | C12 |

12 originals: 11 ported, 1 split (F6).

## 6. The cut

### 6.1 The charge (F6, 186 lines)

`charge` keeps the prologue (`aim_player_camera`, the pause test, the
"ready" test: the pause has run out and the engine RUNS), the `match`
on `charge_step` and the epilogue (C9 with "turning", then
`keep_in_arena`). Helpers (p): `run(world, actor, ready) -> bool` for
steps 2 and 5 (`step_timer(run_timer)`; ready → the speed towards
`run_speed`, C8 without sound at `aim_rate`, the move steps of the
machine; the run's end), `brake(world, actor) -> bool` for 3 and 6 (the
speed towards 0, C8, the move steps; stopped), `full_turn(world,
actor) -> bool` for 4 and 7 (the step, `turn_left` down by its size,
the machine's yaw, C3; under 0 → over). The arms set the next step and
the timers as the C does; step 7's end also releases the player camera,
zeroes the speed and sets the drill's mode 1, and returns true.
`keep_in_arena(world, machine)`: the arena's centre at the machine's
height, the dot product of the machine's heading with the direction
from the centre, the allowed distance by its sign, and the machine put
back on that circle (its height kept) when beyond (order as the
original).

### 6.2 The flicker (C12)

Step 0: the flicker timer ran out → the masked lamps LIT, step 1,
timer 2. Step 1: ran out → OFF, timer 0.8, step 2. Step 2: each masked
lamp LIT or OFF by `chance(0.5)`; ran out → OFF, step 0, timer 2.

## 7. Idioms

- The spin's `turn_rate` and duration come from `set_phase` (hag1 C37),
  not from the start function.
- C4's velocity range converts the offsets to `i16` (truncation in the
  C; the values are in range).

## 8. Names

| Original | Name |
|---|---|
| the act of phases 6 and 14 | the **spin** |
| the act of phases 39 and 49 | the **charge** (run, brake, full turn) |
| the act with the flickering lamps | the **open hatch** (`MAP_INSIDE`: into the digger) |

## 9. For the specification and the adapter

- **State:** `Moves`, `Hatch`; the machine's speed, yaw, position,
  engine mode, lamps.
- **Thresholds:** the arena bound (distance² against the allowed
  distance², with the dot product's sign both ways: specials at the
  bound); the reach (10) and spark (20) angles; `turn_left` crossing 0;
  the touch radius 50; the timers at their ends.
- **Random:** C4 (one, or three draws), C12 step 2 (one per masked
  lamp). Fix `chance` results to reach both sides.

## 10. Considered and rejected

- **The spin and the charge as one state machine:** different steps,
  timers and ends; they share only C3 and C9.
- **Keeping the machine's movement in the machine's update:** the C
  moves it from Grunty's act; R-other, documented in §3.

## 11. Open questions

None of its own (uses Q-5b4-8 for behaviour bit 17; answered in
`hag1.md` §0.5: P1-17's neutral accessor; on main `BehaviourFlags::in_snapshot`, §0.2).

## 12. Checks

- [x] All 12 functions read in full; each once in §5.
- [x] Draws C4, C12; no stop; no wrap.
- [x] F6 split (§6.1).
- [x] Declarations compile.
- [ ] Not checked: 4c's name of `func_800F6D24` (the pause test) and of
      `func_800D90A4`'s timer test.
