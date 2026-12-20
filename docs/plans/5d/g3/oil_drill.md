# Plan 5d-3 U6: `world::environments::hailfire_peaks::oil_drill` with `oil_drill::switch` (from `ch/oildrill.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

The oil drill (kind 0x484) and its switch. Outside the drill's map the
kind is the rig: it turns at rest (its two rocking bones, twinkles while
drawn) and, once the switch (flag 0x351) sends `START`, spins up along
the ROM key table (speed, two clank sounds, an oil spray) and runs.
Mumbo's spell (the pod's `SHOT_END` with 0x54) spins it down, gives the
jiggy 0x42 and starts the stopping cutscene in map 0x111. There the same
kind is the bit: absent (removed) until the jiggy is out; in the
cutscene's step it bounces out (three hops) and lies still, splashing;
touching the jiggy defers its collection (`AFTER_LOOP`: `collect::start`,
Q-5a5-7). The switch hints twice to a player who cannot press it yet.

## 2. Contract (ids C…)

Random draws: C2 (running: the sound period, one draw per beat; the bit's
sparkles: per frame four `next_float < 0.015`, each hit two angle draws),
C3 (`next_float < 0.4`), C6 (one per splash), C7 (states 5, 7, 8: one
draw each), C11 (two angles per frame in `RUNNING`). Stop points: C10
converts the key's volume (`truncate_to_i32` of the scaled float) before
any store; the volume comes from the ROM keys (0..1, §9). Wraps: none
(the key field counts up to the table's end mark; the bounces count down
from 4 to 0).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (first update) | state; local words 0..2 | map 0x111: jiggy collected → delete; out → C7(JIGGY_OUT); else C7(BIT_ABSENT); other maps C7(RIG_IDLE); 0x351 set → inactive; else bone 0x2B, the point 5000 below, `line_hit` into words 0..2 | none | – | none | – | – | – |
| C2 | `func_80800104` (update, 117 lines) | state, timer, words 3, 5, 7, key, bounces, phase, angle | 1 → delete; 4: F2a; 5: sound beat, timer, C3(0.5, on); 6: F2b; 7, 8: C6; 9: speed down, out → C7(RIG_IDLE), inactive; then the rig model: F2c; else drawn: sparkles; the turn angle | none | key + 1 into 9 bits | none (key bounded by the end mark) | – | the `OilActor` fields beside the block | sounds |
| C3 | `func_808007DC` | the loop sound | on: loop with the pitch, spray by chance; off: loop stopped | none | – | none | – | – | – |
| C4 | `choildrill_entrypoint_0` | – | particles at the point | none | the point as an int argument (the emitter callback's form) | none | – | – | – |
| C5 | `func_808008AC` | the point's y (restored) | emitter 8; the floor height + 5; its run with C4 as callback; C4; y restored | none | – | none | – | – | – |
| C6 | `func_8080097C` | timer | timer out → C5 at the floor; new timer (2 × draw) | none | – | none | – | – | – |
| C7 | `func_808009F8` (K&R) | state, timer, words, bounces, +0x65 bit 0, behaviour bit 7 | 1: C8, not visible; 2: turn targets and speed 0; 4: timer 0, shot (0x54, 0x810), sound, the key := 1; 5: `start_track_if_free(0x18)`, speed 180, period, timer 5; 6: origin, C8, bounces 4, timer 0.75; 7: random timer; 8: C8, random timer; 9: speed 180, timer 4, C3 off; then `play_animation(state)` | none | – | none | 1, 2, 4..9 | – | – |
| C8 | `func_80800B90` | prop flags; model | solid off / on (4a), `set_model(0x610, the info's animation)` | none | – | none | – | – | – |
| C9 | `func_80800BCC` (message) | – | `SHOT_END` 0x54: C7(9), the jiggy at the position, cutscene (0x111, 0x85), reply 3; other `SHOT_END` falls into `MAP_LOADED`'s test: 0x85 → C7(6), shot (8, 0x900), 1; else 0; `AFTER_LOOP`: `collect::start(own, DRILL_JIGGY, false)`, delete; `TOUCHED`: `defer_message(0)`, the jiggy marked out; `START` → C7(4) | none | – | none | – | – | – |
| C10 | `func_80800CF0` | – | event 4, 8: clank with the volume at the position; event 2, speed > 135 and the odd frame: spray | `truncate_to_i32` of volume × 1023 (no store before) | – | none | volume 0..1 | – | sounds |
| C11 | `func_80800F08` (draw) | – | standard draw; `RUNNING`: the bit's model along the cutscene's path, hop, a twinkle | none | – | none | – | – | the draw |
| C12 | `choildrill_entrypoint_1` | – | – | none | – | none | – | – | – |
| C13 | `func_808010C0` (switch first update) | the switch block; +0x65 bit 4 | `bind_flag(0x351)`, `deactivate_when_pressed`, bit := flag | none | – | none | – | – | – |
| C14 | `func_80801110` (switch message) | behaviour bits 29, 30 | `SWITCH_PRESSED`: `send_to_actor_id(0x484, START)`, the switch's; `PLAYER_ON`: `may_press(main)` → hint 0x12BE once (bit 29) when 0x351 clear, the switch's; else hint 0x12BD once (bit 30), 0; else the switch's | none | – | none | – | – | – |
| C15 | `choildrill_entrypoint_2` | – | – | none | – | none | – | – | – |

## 3. State

Local block (T3); the actor's own floats the TU names beside the block
(+0x48 angle, +0x50 phase, +0x54 previous phase: the turn-target words
4a names, used here for the phase; +0x58 timer); behaviour bits 15..7
(the key reached), presentation +0x79 bits 7..4 (bounces), activity bit
12 (drawn). Switch: 5a-2's `Switch`, bits 29, 30. Flags 0x351; jiggy 0x42.

## 4. Types (ids T…)

- **T1** `OilDrillData { keys: Vec<SpinKey>, bounce_direction, jiggy_from,
  jiggy_to }`, `SpinKey { time, speed, events, volume }` (K6; the end
  mark is a key whose time is the end value, O5).
- **T2** `SpinEvents(u8)` with `SPLASH`, `CLANK_A`, `CLANK_B` [O2: three
  bits; others ignored].
- **T3** `OilDrillState { origin, sound_countdown, word_4 [O10],
  sound_period, word_6 [O10], speed }`.
- **T4** `states::{BIT_ABSENT 1, RIG_IDLE 2, SPINNING_UP 4, RUNNING 5, BOUNCING 6,
  STOPPED 7, JIGGY_OUT 8, SPINNING_DOWN 9}`; `literals`, `messages`.
- **T5** `DrillSwitchState { switch }`; `HINT_PRESS`, `HINT_CANNOT`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/oil_drill.rs`, `oil_drill/switch.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `first_update` | hook | C1 | fixed |
| F2 | `func_80800104` | `update` with `spin_up`, `bounce`, `turn_phase` | hook | C2 | fixed |
| F3 | `func_808007DC` | `running_sound(world, actor, pitch, on)` | fn | C3 | fixed |
| F4 | `choildrill_entrypoint_0` | `pub fn splash(world, point)` (the unused first argument dropped; the emitter's callback is this function) | pub fn | C4 | preferred |
| F5 | `func_808008AC` | `floor_splash` | fn | C5 | fixed |
| F6 | `func_8080097C` | `idle_splashes` | fn | C6 | fixed |
| F7 | `func_808009F8` | `enter_state` | fn | C7 | fixed |
| F8 | `func_80800B90` | `show_bit` | fn | C8 | fixed |
| F9 | `func_80800BCC` | `on_message` | hook | C9 | fixed |
| F10 | `func_80800CF0` | `key_events(world, actor, SpinEvents, volume)` | fn | C10 | fixed |
| F11 | `func_80800F08` | `draw` | hook | C11 | fixed |
| F12 | `choildrill_entrypoint_1` | `drill_info` | pub fn | C12 | fixed |
| F13 | `func_808010C0` | `switch::first_update` | hook | C13 | fixed |
| F14 | `func_80801110` | `switch::on_message` | hook | C14 | fixed |
| F15 | `choildrill_entrypoint_2` | `switch::info` | pub fn | C15 | fixed |

## 6. The cut

`oil_drill.rs` and `oil_drill/switch.rs`. F2 (117 lines) splits into
`spin_up` (state 4), `bounce` (state 6) and `turn_phase` (the rig's
phase, events at the two crossings, the rocking bones); the rest stays in
`update` (O7: state step, then rig or sparkles, then the angle).

## 7. Idioms

- **`SHOT_END` from another shot falls through** into `MAP_LOADED`'s
  test (the C's `case` without `break`): one helper both arms call, in
  that order.
- **The key reached is kept in the placement value's field** (behaviour
  bits 15..7), as the jukebox keeps its track.
- **`collect::start`** gets the drill itself as spawner and
  `territory_bit0 = false` (**Q-5a5-7 answered: agreed**; every C caller
  passes the address of its own actor).

## 8. Names (ids N…)

- **N9** `SpinKey`, `SpinEvents`, `spin_up`, `bounce`, `turn_phase`,
  `running_sound`, `splash`, `floor_splash`, `idle_splashes`, `show_bit`,
  `key_events`; states as T4.

## 9. For the specification and the adapter

- C1: map 0x111 with the jiggy collected / out / neither; other maps;
  0x351 set / clear.
- C2: the key band (timer at and past the key's time; the end mark);
  bounces 1 and more; the phase crossing 92 and 272 from below.
- C9: `SHOT_END` 0x54, another argument with `MAP_LOADED`'s 0x85 /
  not (the fallthrough).
- C10: volumes 0, 1; event bits combined.
- C14: may press / not; each hint heard / not; 0x351 set.

## 10. Considered and rejected

- A key-table interpreter type: the table is read in one place (F2a).
- The LinkedSwitch R-param for the switch (Q-5d3-10).

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-10 (U1): the switch's steps (answered in U1: as planned, P1-16).
- 0x49 is 4a g2's `MAP_LOADED` (P1-02; was `CUTSCENE_STEP`).
- **Q-5d3-15 (against 4a).** The drill uses the actor's turn-target
  floats (+0x50, +0x54) and +0x48 as its phase and angle (the TU's own
  struct). Planned as views on those fields with the drill's names;
  recommended: 4a's names stay, the drill's views document the reuse.
  **Answered (2026-12-12, P2-08):** as planned: the drill's phase and
  angle are views over 4a's turn-target fields; 4a's names stay.

## 12. Checks

- [x] All 15 functions read; each once.
- [x] Contract complete; C10's stop point; key and bounces bounded.
- [x] F2 has helpers.
- [x] Declarations compile.
- [ ] Not checked: `func_800BEF00`'s hit semantics (4b).
