# Plan: `actors::player::vitals::air`, the air under water (from `core2/1EA78C0.c`, 22 functions `func_800CEF00` to `func_800CF840`, and `overlays/ba/airr.c` (1); decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

The main player's air while it is in water. The meter is the game timer
slot 1 (`subsystems::timers`, 4b-2): entering a water starts the timer
with that water's full air (pieces × air per piece, 6 or 10 pieces),
leaving refills it from the remaining fraction, the timer's expiry starts
the drowning (a hit every interval until the health is gone) and leaves
the waters. Out of water the air refills over time; a sound marks every
piece lost. The swim states call the trigger (`airr`), the level objects
of toxic gas and hot water call the enter and leave directly.

Shape: one record in the roster (`Players::air`, interface §3.3, T1),
free functions over the world; the timer through 4b-2's free functions
over its `TimerState`.

## 2. Contract (ids C…)

No stop point (C14's row read beyond the table is reproduced from the ROM,
P1-24). Wraps: none. No random
draw. "The timer" is slot 1 (`TimerSlot::AIR`).

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_800CEF00`, `func_800CEF48` (the unit) | the ROM rows | C17 (the argument ignored) | `row.air_per_piece × capacity as f32`; `row.coughs as f32` | water 0 to 8 |
| C2 | `func_800CEF6C` (`forget_air`; `gc/game`), `func_800CF2B0` (`save_air`; `gc/level`) | `saved_air` | `timer_time` | – | – |
| C3 | `func_800CEF7C` (`init_air`; `gc/level`) | the stack (all 9), `pending_leaves` 0, `last_display`, `drowning` 0 | C1(0), C17, `start_timer(full, capacity)`; a saved air not 0 → `set_timer_time(saved, skip_hud)`; then the stores; `timer_display` | **D** `s32` without `return` (no reader) | saved 0, -0.0, positive |
| C4 | `func_800CF01C` (C5) | `last_display` | `timer_running` + `pending_leaves` (the "draining" sum), `timer_time`, C1(0), C12; not applying → `hold_timer`, return; not draining and below the full air: the frame's time added, clamped, `set_timer_time`; the display changed → the current water's row sound (`play_sound_with_value` for a value ≥ 0, else the jingle `func_800FC63C`), the display stored | the full air of **water 0** is the refill's limit (the C's) | the air equal to the full; the display unchanged |
| C5 | `func_800CF264` (`update_air`; `1EC3810`) | – | the world plays (state 2): C4, then C7 while drowning | – | – |
| C6 | `func_800CF160`, `func_800CF184` | `drowning` 1, `drown_interval`, `drown_countdown` 0, `drown_interrupt`; `drowning` 0 | – | – | – |
| C7 | `func_800CF190` (C5) | `drown_countdown` | the fraction (C13) not 0 → C6 stop, return; applying: C15 with 1, api `func_8008FBE0(1)` (4c-1: the health display), the countdown decremented (`func_800D9078`); at or below 0: the interval, api `func_8008FBC0` (the main player loses one health), api `func_8008FC00` (its health) = 0 → `send_interrupt(main, drown_interrupt)`, C6 stop | – | countdown 0 exactly; health 1 and 0 after the loss |
| C8 | `func_800CF2D4` (`enter_water`; `airr`, `ch/fog` ×5, `ch/volcanobits`, `ch/boiler`) | the stack's place `timer_running as usize` | cheat 9 → nothing; the store; C13 (before the timer changes); C1(water); `start_timer(full, capacity)`; `set_timer_time(fraction × full)`; `set_timer_expiry(C14, 0)`; `enable_timer(true)`; the main player coughing (api `func_800F6604`) and the water not making it → interrupt 0x57; not coughing and the water making it → 0x56 | O7 | water 1 to 8; nested (running); coughing and not |
| C9 | `func_800CF40C` (no caller) | – | `timer_time`, C1(C12), C17 | `air + amount × full / capacity`, clamped | – |
| C10 | `func_800CF494` (`leave_water`; `airr`, `ch/fog` ×2, `ch/boiler` ×2, `ch/factory/toxiccloud`, `ch/volcanobits` (K&R, an extra argument)) | `pending_leaves`; the stack's place 1 | cheat 9 → nothing; pending not 0 → one less, return; running: place 1 := 9, C13, `enable_timer(false)`, C1(C12), `start_timer`, `set_timer_time(fraction × full)`, coughing → 0x57 | the store goes to place `1` (the running flag), above the entry place 0: G (§7) | pending 0, 1; running and not |
| C11 | `func_800CF580` (`air_applies`) | – | `in_special_sequence`, cheat 9, the main player in use, locked (api `func_800F6D24`), transformation in 0x1A000, party mode 3; false at the first | – | each |
| C12 | `func_800CF640` (`current_water`) | the stack | `timer_running` | running: place 0; else 0 | – |
| C13 | `func_800CF67C` (`air_fraction`; `bs/swim`) | – | `timer_time` / C1(C12) | the division as the original | the full air 0 (a NaN or ∞: not reachable with ROM rows) |
| C14 | `func_800CF734` (the timer's expiry hook) | `pending_leaves` | C12; the row's interval > 0 → C6 start with the row's interrupt; `timer_running` (0 or 1) times C10; pending := that count; `set_timer_expiry(C14, 0)` again | the row of water 8 reads its interval from beyond the table: reproduced, the ninth row is read from the ROM as the original reads it, DEVIATIONS G row (Q-4c2-7, P1-24) | interval 0 and positive |
| C15 | `func_800CF7F4` (`show_air_meter`; `1E7AB30`, `gc/newpause`) | – | (applying and the health display's state (`HudWorld::health_display_state`) is 0) or hiding → `show_timer(show)` | – | each |
| C16 | `func_800CF6B0` (`sc/custom_banjo`) | – | `timer_display` | **D**: `void`; the caller reads the display: returned | – |
| C17 | `func_800CF6D0` (`air_capacity`; `sc/custom_banjo`) | – | `progress_flag(0x1BF)` | 10 or 6 | – |
| C18 | `func_800CF700` (`learn_air_upgrade`; `ch/gold/fish`) | – | `set_progress_flag(0x1BF)`, C17, `set_timer_display` | **D** `int` without `return` (no reader) | – |
| C19 | `func_800CF840` (`pause_air`; party ×2) | – | `set_timer_paused(paused)` | the low byte; **D** as C18 | – |
| C20 | `baairbar_entrypoint_0` (`bs/ban/swim`, `bs/wim`, 2 each) | – | game flag 0xE9 and `level_flag(0x10)` → nothing; not controlled → nothing; party mode 3 → nothing; 1 → C10; 2 → C8(1) | other modes: nothing | modes 0 to 3 |

Exceptions: none to O6 or O7.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8012B160` (0x20 bytes) | game state | `AirMeter` (T1, `Players::air`) |
| timer slot 1 of `D_8012B030` | 4b-2's | used through 4b-2's functions |
| `D_8011AA80` (8 rows of 0x14 and 0x10 bytes more) | ROM content | `Vec<AirRow>` (T3), 9 rows read at run time |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/air.rs`.

- **T1 [fixed]** `AirMeter { water_stack: [WaterType; 4], pending_leaves:
  i16, last_display: i16, drowning: u8, saved_air: f32, drown_interval:
  f32, drown_countdown: f32, drown_interrupt: i32 }`; padding +0x0D to
  +0x0F: no field [O10]. `drowning` [O1: literals 1, 0; one test].
- **T2 [preferred]** `WaterType(i16)` with `NONE` 0, `PLAIN` 1,
  `EMPTY_SLOT` 9 [O2: a newtype; the callers pass the literals 1 to 8].
- **T3 [fixed]** `AirRow { air_per_piece, sound, sound_arg, sound_value,
  drown_interrupt, coughs, drown_interval }` (ROM content, R-1.10).
- **T4 [preferred]** `AirBounds`; the stand-in `TimerWorldG2` is 4b-2's
  `TimerState` + `TimersEnv` in the port.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800CEF00`, `func_800CEF48` | `full_air`, `cough_of` | ported | C1 | fixed |
| F2 | `func_800CEF6C`, `func_800CF2B0` | `forget_air`, `save_air` | ported | C2 | fixed |
| F3 | `func_800CEF7C` | `init_air` | ported | C3 | fixed |
| F4 | `func_800CF01C` | `refill_air` (private) | ported | C4 | fixed |
| F5 | `func_800CF264` | `update_air` | ported | C5 | fixed |
| F6 | `func_800CF160`, `func_800CF184` | `start_drowning`, `stop_drowning` (private) | ported | C6 | fixed |
| F7 | `func_800CF190` | `drown` (private) | ported | C7 | fixed |
| F8 | `func_800CF2D4` | `enter_water` | ported | C8 | fixed |
| F9 | `func_800CF40C` | `add_air` | ported | C9 | fixed |
| F10 | `func_800CF494` | `leave_water` | ported | C10 | fixed |
| F11 | `func_800CF580` | `air_applies` | ported | C11 | fixed |
| F12 | `func_800CF640`, `func_800CF67C` | `current_water`, `air_fraction` | ported | C12, C13 | fixed |
| F13 | `func_800CF734` | `air_ran_out(world, slot, argument)` (the expiry; stored as the `TimerExpiry` id `AIR_RAN_OUT` = 1 this unit declares, the number from 4b-2's `timers.md` list of the ids (APPLY_DECISIONS #15), which 4b-2's `TimerExpiryWorld::run_timer_expiry` maps to this function; C8 and C14 store the id, P3-21) | ported | C14 | fixed |
| F14 | `func_800CF7F4` | `show_air_meter` | ported | C15 | fixed |
| F15 | `func_800CF6B0`, `func_800CF6D0` | `air_pieces`, `air_capacity` | ported | C16, C17 | fixed |
| F16 | `func_800CF700` | `learn_air_upgrade` | ported | C18 | fixed |
| F17 | `func_800CF840` | `pause_air` | ported | C19 | fixed |
| F18 | `baairbar_entrypoint_0` | `swim_air(world, player, change)` | ported | C20 | fixed |

22 + 1 = 23. `VitalsWorld::{update_air, pause_air, show_air_meter,
enter_water, leave_water, init_air, save_air, forget_air,
learn_air_upgrade}` are these items (`CF7F4` is the answer to 4b-4's
Q-4b4-14: `show_air_meter`, the one name of the call, the owner's; no
`PlayerWorld::set_low_health_timer`: P4-10, APPLY_DECISIONS #13).

## 6. The cut

One file `vitals/air.rs`. Nothing long.

## 7. Idioms

- The "stack" (category G, reproduced; DEVIATIONS row, Q-4c2-10): the
  original indexes it with "the timer runs" (0 or 1), not a depth. An
  entry while no water runs writes place 0, a nested entry writes place 1
  (never read), a leave writes 9 into place 1, and the current water is
  always place 0. A nested water's full air is used while it is entered,
  but the refill, the sound and the expiry use the first water's row.
- C4 refills up to the full air of water 0, whatever water runs.
- C8 computes the fraction before the timer is restarted.

## 8. Names (ids N…)

- **N1** `AirMeter` fields (`pending_leaves`: leaves still to ignore after
  the expiry left the waters itself), `WaterType`, `AirRow` fields
  (`coughs`: the water makes the player cough; the interrupts 0x56 and
  0x57 start and stop it).
- **N2** `air_ran_out`, `swim_air`, `air_applies` (P).

## 9. For the specification and the adapter

- The timer stubs (4b-2's functions are stubs here, logged with the slot):
  `timer_running` 0 and 1, `timer_time` at 0, at the full air and between.
- C8/C10 sequences: enter, enter (nested), leave, leave; enter, expiry,
  leave (pending).
- C7: the countdown at 0 exactly and above; the health stub 0 and 1.
- C14: water 8 (the interval from beyond the table). DEVIATIONS G row:
  "the fog water (8) takes its drown interval from the first word after the
  air table (`D_8011AA80`), as the original reads it; the port loads that
  word from the ROM as a ninth row" (P1-24).
- §7's stack: DEVIATIONS G row (P1-23): "a nested water writes the
  stack's place 1, which nothing reads; the current water is always place
  0; reproduced".
- Adapter: `AirMeter` maps to `D_8012B160` one to one; the rows are read
  from the ROM (9 rows; the last one's interval is the next object's
  first word, Q-4c2-7).

## 10. Considered and rejected

- A real stack (`Vec<WaterType>`): the behaviour of §7 is observable
  (which row's sound and expiry apply).
- Keeping the air inside 4b-2's timer record: the record is 4b-2's;
  `D_8012B160` is the player's.

## 11. Open questions (ids Q…)

Q-4c2-7, Q-4c2-8, Q-4c2-10 (§0.4); Q-4c2-12 (N2). All answered
(2026-11-18): Q-4c2-7 by P1-24 (nine rows from the ROM, G row), Q-4c2-8 by
P3-21 (a `TimerExpiry` id), Q-4c2-10 by P1-23 (reproduced, G row),
Q-4c2-12 by P2-82 (the names stay (P)).

## 12. Checks

- [x] C read in full; the 23 functions appear once.
- [x] Stop points, wraps filled.
- [x] Specials in §9.
- [x] O1, O2, O10 cited.
- [x] No duplicate type (`TimerSlot`, `TimerExpiry` are 4b-2's).
- [x] Declarations compile.
- [ ] Not checked: the ROM bytes after `D_8011AA80` (the next object).
