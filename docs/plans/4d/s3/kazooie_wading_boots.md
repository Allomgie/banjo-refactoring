# Plan: states::kazooie::wading_boots (from bs/kaz/stilt.c, decomp FORK)

## 1. Summary

Kazooie alone in the wading boots: the put-on (0x47, 4c-3's
`KAZOOIE_WADING_BOOTS`), the idle (0x48), the walk (0x49), the jump (0x4A), the
take-off (0x4B), the slide (0x4D), the rest (0x4E) and the drone (0x5C). Kazooie's
session (class 8) wraps S4's per-state entry and exit and saves and restores the
collision's shape and the stick's zones; the rest is as Banjo's boots. The frames
of the idle, walk, jump, slide and drone, the rest update and four small functions
are `wading_boots`' helpers with `BootsProfile::KAZOOIE` (wading_boots.md §1 gives
the reasons). Shape: two session functions, Kazooie's hooks, eight getters.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | session F1, F2 (every hook of the class) | the state machine (class 8) | `previous_is`/`next_is`; S4 `enter_kazooie_state` (first) / `leave_kazooie_state` (last); flag 0xE cleared; collision `save`, `set_bone`, `set_radius`, `set_height` / `restore`; `Stick::push_zones`, `set_zone_max` / `pop_zones`; expression, leg pose, long legs; rates and ideals; alarm new/free; state timer 2 cleared; music zone; step timer 4; W4 | none | none | none | class a literal | – | – |
| C2 | put-on F3, take-off F7 | `wading_boots` T1 (the sound source byte), its T2 is not used | `play_once`, `set_modes`, target speed, `StateTimers::set` from `boots_time`, music zone, W5, the source played and finished, `align_to_floor`/`_scaled`, `is_stopped`, controller (reset, smooth transition off, direction, index, duration, playback, start, `has_passed`), W1 | none | none | none | – | T1 | – |
| C3 | idle F5, walk F6, jump F8, slide F9, rest F10, drone F11 | `wading_boots` T3, T4 (through W8, W9) | `play_loop_smooth`, `set_modes`, target speed, speed scale; W6 to W13; F1, F2; `reset_gravity`; S1 rest and drone hooks | none | none | none | – | – | – |
| C4 | getters F12 | – | – | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7).

## 3. State

None of its own: `wading_boots` T1 (the sound source byte), T3 and T4 (the jump).

## 4. Types

None new: `wading_boots` T1 to T7 (`BootsProfile::KAZOOIE`, `BootsSound`).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/kazooie/wading_boots.rs`. Hooks as fly.md §5.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| – | `func_80800000`, `80800020`, `80800064`, `808000C8` (`_bskazstilt`) | `wading_boots` W1 to W4 | merged there (the same code) | – | fixed |
| – | `bskazstilt_entrypoint_26` | `wading_boots` W12 `rest_update` | merged there (the same code) | – | fixed |
| F1 | `func_8080013C_bskazstilt` | `enter_session` | session | C1 | fixed |
| F2 | `func_80800234_bskazstilt` | `leave_session` | session | C1 | fixed |
| F3 | `_0`, `_1`, `_2` | `put_on_enter`, `put_on_update`, `put_on_exit` | hooks | C2 | fixed |
| F4 | `_6`, `_10`, `_22` | `boots_exit` | hook; merged (each only F2) | C1 | fixed |
| F5 | `_4`, `_5` | `idle_enter`, `idle_update` (W6) | hooks | C3 | fixed |
| F6 | `_8`, `_9` | `walk_enter`, `walk_update` (W7) | hooks | C3 | fixed |
| F7 | `_12`, `_13`, `_14` | `take_off_enter`, `take_off_update`, `take_off_exit` | hooks | C2 | fixed |
| F8 | `_16`, `_17`, `_18` | `jump_enter` (W8), `jump_update` (W9), `jump_exit` | hooks | C3 | fixed |
| F9 | `_20`, `_21` | `slide_enter` (F1, then W10), `slide_update` (W11) | hooks | C3 | fixed |
| F10 | `_24`, `_25` | `rest_exit`, `rest_enter` | hooks | C3 | fixed |
| F11 | `_28`, `_29`, `_30` | `drone_enter`, `drone_update` (W13), `drone_exit` | hooks | C3 | fixed |
| F12 | `_3`, `_7`, `_11`, `_15`, `_19`, `_23`, `_27`, `_31` | `put_on_hook` … `drone_hook` | getters | C4 | fixed |

(`_N` is `bskazstilt_entrypoint_N`.)

Count: 38 originals: 5 merged into `wading_boots` (W1 to W4, W12), 2 merged inside
the TU (F4), 31 planned here; none split, deferred or dropped. Interrupt arms: 4c-3's
default answer for all but the drone, S1's for the drone (`wading_boots` F15's thin
hooks).

One-line contracts:
- F3 enter, in order: F1, the put-on animation once, the modes, target speed 0,
  state timer 2 from the boots' time, the music zone 2, W5 (`PUT_ON`), the source
  played. Update: W4, the alignment, the idle at the animation's end. Exit: F2, then
  the source finished.
- F7 enter: the take-off animation (its direction set to 0), the modes, target speed 0, W5
  (`TAKE_OFF`). Update: the alignment, the source played at its point, Kazooie's
  walk (0xBB) at the end, the swim's entry (0x160) in water. Exit: the source
  finished, then F2.
- F5 enter: the idle loop, the modes, target speed 0, then F1. F6 enter: the walk
  loop, the modes, the speed scale (no session call).
- F8 exit: gravity reset, then F2.

## 6. The cut

One file, `actors/player/states/kazooie/wading_boots.rs`, using
`actors/player/states/wading_boots.rs`. No function over 30 lines.

## 7. Idioms

- The jump update's velocity is read into two named floats in the C (`vel_x`,
  `vel_y`): the callee writes three floats from the first, and the code reads the
  second as the vertical speed (checked in the assembly: one vector). W9 reads the
  vector.
- The float literals written as doubles (the footstep pitches, the sweep values,
  the step timer's half) pass through prototypes: floats, the same values as
  Banjo's.
- No K&R call.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x48, 0x49, 0x4A, 0x4B, 0x4D, 0x4E, 0x5C | `KAZOOIE_WADING_BOOTS_IDLE`, `_WALK`, `_JUMP`, `_TAKE_OFF`, `_SLIDE`, `_REST`, `_DRONE` (`common.rs`); 0x47 is 4c-3's `KAZOOIE_WADING_BOOTS` |
| N2 | foreign 0xBB, 0x160 | S4's Kazooie walk, `KAZOOIE_SWIM_ENTRY` (kazooie_swim) |
| N3 | flag 0xE | `TOUCHING_WADING_BOOTS` (wading_boots N3) |

## 9. For the specification and the adapter

- **Thresholds:** as wading_boots §9 (the shared helpers); the put-on's end
  (`is_stopped`); the take-off's sound point 0.68.
- **Random draws:** none. **Stop points:** none.
- **Adapter:** `wading_boots` T1, T3, T4.
- **DEVIATIONS:** none.

## 10. Considered and rejected

- **Kazooie's session through Banjo's with a flag**: the two differ in seven of
  their calls and in where S4's entry and exit go. Rejected.
- **Two vectors for the jump's velocity (as the C's names suggest)**: the assembly
  reads one. Rejected.

## 11. Open questions

None of its own (Q-4dS3-2, Q-4dS3-5 and Q-4dS3-11 apply through the shared
helpers; answered 2026-11-18 by P1-05, P1-02 and P1-07).

## 12. Checks

- [x] The C of all 38 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds §9; no draws.
- [x] No table pointer of its own.
- [x] Closed sets: `wading_boots`' T2, T3, T5.
- [x] No `&mut` output.
- [x] No duplicate type.
- [x] One representation per concept.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: the shared helpers, F4; O7 checked.
- [x] Glossary; no placeholder name.
- [x] No initialised data of its own besides the getters' tables.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions: none new.
- [x] Declarations compile.
