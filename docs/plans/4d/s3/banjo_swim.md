# Plan: player::states::banjo::swim (from bs/ban/swim.c, decomp FORK)

## 1. Summary

Banjo under water when the pair is split up: the dive from the surface
(`BANJO_DIVE` 0x6D) and three paddles of rising speed (0x81, 0x82, 0x90). The
states are in the dive session (class 11) of `swim_underwater`; the TU's copies of
that session, of its modes helper and of its exit wrapper are byte for byte the
same and are merged there (both aliases). The three paddles also share an inner
session (the backpack's pose while Banjo paddles alone). Shape: hooks, two session
functions, two literal profiles, four getters.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | dive F1 | +0x164 (swim_underwater T2 `dive_phase`) | 4b `use_ability`, `play_once_smooth_from`, `set_swim_modes`, rates, the dive session, `raise_speed`, `set_decay`; F25 of swim_underwater | none | K&R float words (§7) | none | the phase: swim_underwater T4 | T2 | the `long long` zero temporary |
| C2 | paddle session F2 to F4 | previous/next state | `StateMachine::previous`/`next`, `apart_and_backpack_free`, `set_backpack_pose(4 or 3)`, the dive session, animation, decay, approach | none | K&R float words | none | the state set {0x81, 0x82, 0x90} (O5: the machine's states) | – | the masked zeros |
| C3 | paddle hooks F6, F7 | – | `steer_swim`, `pitch_swim`, `swim_push`, `raise_speed`, sounds, `paddle` (swim_underwater T1), `swimming_high`, `in_water` | none | K&R float words | none | stroke T1 | – | – |
| C4 | getters F8 | – | – | none | none | none | `StateScript` | address | – |

Exceptions: none (O6, O7).

## 3. State

None of its own: the scratch byte +0x164 is swim_underwater's T2.

## 4. Types

- **T1 [preferred]** `SurfaceDive::BANJO` (swim_underwater T6).
- **T2 [preferred]** `BanjoPaddle { stroke, boost_speed, cruise_speed, duration }`,
  consts `SLOW`, `FASTER`, `FASTEST`: the three states' literals (code).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/banjo/swim.rs`.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| – | `func_80800000`, `80800030`, `80800104`, `808001A8` (`_bsbanswim`) | swim_underwater F1, F2, F3, F4 | merged there (identical) | C1 | fixed |
| F1 | `808001C8`, `8080025C` | `dive_enter`, `dive_update` (F25 with `BANJO`) | hooks | C1 | fixed |
| F2 | `func_80800390_bsbanswim` | `is_paddle_state(state) -> bool` | helper | C2 | fixed |
| F3 | `func_808003BC_bsbanswim` | `leave_paddle_session` | session | C2 | fixed |
| F4 | `func_8080040C_bsbanswim` | `enter_paddle_session` | session | C2 | fixed |
| F5 | `8080049C`, `80800670`, `80800848` | `paddle_exit` | merged (identical K&R wrappers of F3) | C2 | fixed |
| F6 | (bodies of the enter and update hooks) | `begin_paddle(paddle)`, `paddle_step(paddle)` | helpers | C3 | preferred |
| F7 | `808004BC`, `808004F4`, `80800690`, `808006CC`, `80800868`, `808008A4` | `paddle_enter`, `paddle_update`, `paddle_faster_…`, `paddle_fastest_…` | hooks | C3 | fixed |
| F8 | `bsbanswim_entrypoint_0` to `_3` | `dive_hook`, `paddle_hook`, `paddle_faster_hook`, `paddle_fastest_hook` | getters | C4 | fixed |

Count: 22 originals: 4 merged into swim_underwater, 2 merged inside the TU (F5),
16 planned here; none split, deferred or dropped. Interrupt arms: the default answer
(swim_underwater's thin hook).

One-line contracts:
- F6 `paddle_step`: steer, pitch, push; the raise speed boosted on the frame the
  animation passes its point, else the cruise speed; two strokes' sounds; the
  stroke picks another paddle's state, none for the own stroke, the idle (0x2B) at
  the animation's end when no stroke; then swimming high (SWIM), out of water (1).
- F7 enters: F4 (which only acts outside the paddles), then the paddle's duration.

## 6. The cut

One file, `actors/player/states/banjo/swim.rs`. The three update copies (45 lines
each) are one helper with the profile (O7: the order is the same in all three).

## 7. Idioms

- K&R: `bs_getPreviousState()`, `bs_getNextState()`, `baanim_getAnimCtrlPtr()`,
  F3 from its wrappers, F3 of swim_underwater from `808001A8`: first calls, the
  player in `$a0` [D].
- Float bit patterns as words (durations, start, speeds, points, volumes): floats.
- The paddle enter passes a zero through a chain of 64-bit masks: zero.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | 0x6D, 0x81, 0x82, 0x90 | `BANJO_DIVE`, `BANJO_DIVE_PADDLE`, `_FASTER`, `_FASTEST` (`common.rs`) |
| N2 | foreign 1, 0x2B, 0x2D | S1's walk, 4c-3 `DIVE_IDLE`, `SWIM` |

## 9. For the specification and the adapter

- **Thresholds:** animation points of the paddles (the boost point, the two sound
  points, the end point near 1) and the dive's three points (T1); stroke switch.
- **Random draws:** none. **Stop points:** none.
- **Adapter:** the byte +0x164 (swim_underwater T2).
- **DEVIATIONS [D]:** §7.

## 10. Considered and rejected

- **Keeping the TU's own copy of the dive session**: identical code; two copies
  would drift. Rejected (merged into swim_underwater).
- **Three separate update hooks with their own bodies**: they differ only in
  literals. Rejected.

## 11. Open questions

None of its own (Q-4dS3-8 applies to the stroke; answered by P2-90: 4c-4's `paddle`
returns `SwimStroke`).

## 12. Checks

- [x] The C of all 22 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds §9; no draws.
- [x] No table pointer of its own.
- [x] Closed sets: the stroke (O2), the paddle set (O5).
- [x] No `&mut` output.
- [x] No duplicate type (swim_underwater's reused).
- [x] One representation per concept.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: F5, F6; O7 checked.
- [x] Glossary; no placeholder name.
- [x] No initialised data of its own besides the getters' tables.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions: none new.
- [x] Declarations compile.
