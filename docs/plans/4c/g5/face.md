# Plan: `actors::player::appearance::face` (from `core2/1E6A190.c`, `core2/1E6E870.c`, `core2/1E79FD0.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

The player's face and the model's part selectors: the blink sequences
(three ROM sequences of eyelid entries, stepped by the frame's time), the
four eyelid channels (closing, closed, opening; their values go to the
appearance parameters), and the appearance parameters (the two eyelids,
the expression and its delayed change, eleven part selectors the states
set: beak, legs, feet, hands, the pack, the torpedo pose, the first
person's part, Banjo alone). `apply_part_selectors` turns them into the
model's part selection before a draw.

Shape: three blocks (`FaceSequence`, `EyeBlink`, `Appearance`) with block
methods for the setters (level 1); the updates and the selector are world
functions (`FaceBounds`). 4d calls the setters through the player
(`world.player_mut(p).appearance.set_…`).

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_800908F0`; C2, C3, 4d | `FaceSequence::mode` | the component switch 4 (group 2's `ComponentSwitches`, level 1): off in mode 1, on otherwise | the mode stored as given [O2] | modes 1, 2, another |
| C2 | `func_80090938` (init) | the sequence block | C1 with mode 1 | – | – |
| C3 | `func_8009097C` with `func_800908A8`; `func_800909CC`, `909EC`, `90A0C` (IDLE, ONCE, DOUBLE; 4d), 4d | the sequence, timer, entry | the first entry's wait; C1 with mode 2 | a sequence outside 0–2 panics [O5, Q-4c5-10: the selector hands out NULL and the original reads through it, a stop of the console (`BadAddress`), no DEVIATIONS row; the callers pass literals] | the three ids |
| C4 | `func_80090A2C`; 4d | – | C1 with mode 1 | – | – |
| C5 | `func_80090A4C` (update) | the sequence block; the eyelid channels | the frame's delta (nothing for a delta of 0 or less); while time is left: the timer runs down; when spent, `EyeBlink::close` of the entry's channel with its time, and the next entry: an end entry (channel 4) stops the sequence (C1 mode 1) when its wait is 0, else the sequence starts over; the overshoot carries into the next entry | the overshoot is the absolute value of the spent timer; the loop ends when no time is left | the timer just above, at and below the delta (§9); a delta of 0 |
| C6 | `func_80094F88`, `func_80095004`, `func_800A0C2C`, `A0C38`, `A0D74`, `A0D84`; C7, the model draw | the two eyelid values | – | channels 2 and 3 (and any other) read 0 and are not stored | channels 0–3 and one beyond |
| C7 | `func_80095068` (init), `func_800950FC`, `95124`, `9518C`, `9514C`, `951B4`; 4d, group 4, C5 | the four channels | – | `func_8009518C` [D: returns nothing a caller reads]; a channel beyond 3 panics [O5, Q-4c5-10; the original writes beside the block: a DEVIATIONS §1 row (category G); callers pass literals] | each state |
| C8 | `func_800951F4` (update) | the channels; the eyelid values (C6) | the frame's delta | each channel's switch has no default: a state beyond 5 does nothing | each state; a duration of 0 (special) |
| C9 | `func_800A0C20`, `A0CF4`, `A0D14`, `A0D44`; 4d (84 calls of `A0CF4`), group 3 | `expression`, `pending_expression`, `expression_delay` | – | the low byte [wrap: `as u8`] | delay 0 (at once) and positive |
| C10 | `func_800A0DDC` (update) | the delay, the pending expression | the frame's delta, read only while a delay runs; `Appearance::count_down` | reading the delta when no delay runs is not observable (a getter) | the delay at its end, beyond |
| C11 | the eleven selector setters (§5 F9), `func_800A0C44` (init) | one byte each; the whole block | – | each stores its argument's low byte [O1; wrap]; `func_800A0DA0` and `func_800A0C44` [D: return nothing a caller reads] | 0x100 |
| C12 | `func_800A06E8`, `func_800A0714`; the model draw, `bt_render::effects` | all selectors, the eyelids, the transformation, the pane | `clear_part_selectors`, then one selector call per part in the C's order; in multiplayer the pane's parts (S1 `PaneParts`) | the pane index from `pane_of_player` [O5: 0–3, Q-4c5-10; DEVIATIONS: beside the table otherwise] | each transformation's model; multiplayer and not |

Exceptions: O6 none. O7: `Appearance::count_down` is C10's body after the
delta (a helper so the block method holds the logic); C3's three wrappers
are merged.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the sequence block (`BaUnknown20`, 0xC) | game state | `FaceSequence` (T1) |
| the eyelid block (0x20) | game state | `EyeBlink` (T5) |
| the appearance block (0x18) | game state | `Appearance` (T8) |
| `D_80117D80`, `D_80117CFC`, `D_80117CC0` (the sequences) | initialised data | `BlinkTables` in S1 (T4) |
| `D_80119250`, `D_80119254` (the panes' parts) | initialised data | `PaneParts` (T9), in S1 |

## 4. Types (ids T…)

`appearance/face.rs` declares them:

- **T1 `FaceSequence`**: `sequence: BlinkSequence`, `timer: f32`, `entry:
  u8`, `mode: u8` [O2].
- **T2 `BlinkSequence(i32)`** [O2]: `ONCE` 0, `IDLE` 1, `DOUBLE` 2.
- **T3 `BlinkEntry { wait: f32, channel: u8, close_time: f32 }`** (ROM).
- **T4 `BlinkTables { sequences: [Vec<BlinkEntry>; 3] }`**.
- **T5 `EyeBlink { channels: [EyelidChannel; 4] }`**; **T6
  `EyelidChannel { duration: f32, state: EyelidState }`** (+0x05–0x07
  padding [O10]).
- **T7 `EyelidState(u8)`** [O2]: `IDLE`, `CLOSING`, `CLOSED`, `OPENING`,
  `OPENING_NOW`, `CLOSING_TO_IDLE` (0–5).
- **T8 `Appearance`**: `eyelids: [f32; 2]`, `expression_delay`,
  `pending_expression`, `beak_pose`, `leg_pose`, `feet`, `expression`,
  `long_legs`, `pack_shown`, `idle_hands`, `casting_hands`,
  `torpedo_pose`, `first_person_part`, `banjo_alone` (bytes) [O1].
- **T9 `PaneParts { first, second: Vec<u8> }`**.
- **`FaceBounds`** = `PlayersState + EngineWorldAdditions +
  ModelRenderWorld + CameraWorldAdditions` (the component switch is
  reached on the player, level 1).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800908F0` | `set_sequence_mode(world, player, mode: i32)` | ported | C1 | fixed |
| F2 | `func_80090938` | `init_face_sequence(world, player)` (init); `FaceSequence::clear` (private) | ported | C2 | fixed |
| F3 | `func_8009097C`, `func_800908A8`, `func_800909CC`, `909EC`, `90A0C` | `start_sequence(world, player, sequence: BlinkSequence)` (AW, new) | ported; the helper and the three wrappers merged | C3 | fixed |
| F4 | `func_80090A2C` | `stop_sequence(world, player)` (AW) | ported | C4 | fixed |
| F5 | `func_80090A4C` | `update_face_sequence(world, player)` (update) | ported | C5 | fixed |
| F6 | `func_80094F88`, `func_80095004` | `Appearance::eyelid(channel: i32) -> f32`, `set_eyelid(channel, value)` | ported | C6 | fixed |
| F7 | `func_800A0C2C`, `A0C38`; `A0D74`, `A0D84` | `Appearance::eyelid_of(which)`, `set_eyelid_of(which, value)` | ported; two pairs merged | C6 | fixed |
| F8 | `func_80095068`; `950FC`, `95124`, `9518C`, `9514C`, `951B4` | `init_eyelids(world, player)` (init); `EyeBlink::close`, `close_to_idle`, `open(channel, duration)`, `close_eyes`, `open_eyes` | ported | C7 | fixed |
| F9 | `func_800951F4` | `update_eyelids(world, player)` (update) | ported | C8 | fixed |
| F10 | `func_800A0C20`, `A0CF4`, `A0D14`, `A0D44` | `Appearance::expression`, `set_expression(i32)` (AW row 1121 calls it), `set_expression_after(i32, delay)`, `set_expression_soon(i32)` | ported | C9 | fixed |
| F11 | `func_800A0DDC` | `update_appearance(world, player)` (update); `Appearance::count_down(delta)` | ported | C10 | fixed |
| F12 | `func_800A0CD0`, `A0CDC`, `A0CE8`, `A0D68`, `A0D94`, `A0DA0`, `A0DAC`, `A0DB8`, `A0DC4`, `A0DD0`; `A0C44` | `Appearance::set_pack_shown`, `set_beak_pose`, `set_leg_pose`, `set_banjo_alone`, `set_first_person_part`, `set_casting_hands`, `set_idle_hands`, `set_feet`, `set_torpedo_pose`, `set_long_legs(i32)`; `reset` (init) | ported | C11 | fixed (names: Q-4c5-3) |
| F13 | `func_800A06E8`, `func_800A0714` | `apply_appearance(world, player)`, `apply_part_selectors(world, player, model_id: i32)` | ported | C12 | fixed |
| F14 | `func_800908A0`, `func_80094F80`, `func_800A06E0` | – | dropped: sizes (D-20) | – | fixed |

43 originals: 40 ported in 34 items (the selector and three wrappers
merged into F3, two pairs into F7), 3 dropped. AW additions for 4d (R-up): `start_sequence`, `stop_sequence`.

## 6. The cut

One file, `appearance/face.rs`. The longest function, `func_800A0714`
(about 110 lines), is one switch per part over the transformation's model;
it stays one function (each arm is a selector call; no repeated block of
more than three lines: O7 checked).

## 7. Idioms

- The setters are block methods; the AW door for `set_expression` reads
  nothing else.
- C5's loop steps entries while the timer is spent; it reads the table
  through `world.players().appearance.blinks` into a local per entry.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `BaUnknown20` | `FaceSequence` |
| the bytes +0x0D … +0x17 of the appearance | `beak_pose` … `banjo_alone` (from the states that set them) |
| +0x0F, +0x17 | `feet`, `banjo_alone` (Q-4c5-3) |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the three blocks; S1's sequences and pane parts; the component
  switches (group 2's block).
- Run for real: the frame time (with its state), the component switch 4.
- Stubs: the model render world's selector calls (in order),
  `pane_of_player` (the camera).
- Thresholds: C5's timer against the entry's wait (the remaining time
  just below, at and above); C8's per-channel durations (the same bands);
  C10's delay at 0.
- Specials: C6 with channels 2, 3 and 4; C11 with 0x100.

## 10. Considered and rejected

- **`[f32; 4]` for the eyelids:** the block holds two; channels 2 and 3
  read 0 by code.
- **An enum per selector:** the values are the part indices of the
  model's selector; they stay bytes.

## 11. Open questions

Group questions: `animation.md` (Q-4c5-3, -10 concern this unit).

## 12. Checks

- [x] The C of all 43 functions read in full; each once in §5.
- [x] Stop points: none; wraps: the byte setters.
- [x] Thresholds: C5, C8, C10 (§9).
- [x] Pointers into tables: the sequences by `BlinkSequence` [O14], the
      pane parts by pane.
- [x] Flags and closed sets: O1, O2 per field.
- [x] No `&mut` output.
- [x] Grep: no face or eyelid type in the crates.
- [x] Declarations compile.
- [ ] Not checked: the order of the selector calls of C12 against the
      assembly (the C is matching; taken as written).
