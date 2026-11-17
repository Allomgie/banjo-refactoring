# Plan: `actors::player::appearance::invisibility` (from `overlays/ba/invisible.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

The fade of the player's two model parts (Banjo and Kazooie): visible,
fading in, starting (a delay), invisible (the alpha eases toward a target
that grows with how much the player moves and turns, within optional
limits, until state timer 9 ends), and forced (a timed fade to a given
alpha, for the first-person game). With it, the sort of players by their
distance to a point that group 1's "draw last" uses.

Shape: `Invisibility` with two `InvisiblePart`s; the readers and the
limits are block methods; the state changes and the update are world
functions (`InvisibilityBounds`: the frame time, the state timer, the
component switch, the sounds). The sort is a roster function over slots.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80800000_bainvisible`; C3–C7 | a part's state; on entry: VISIBLE turns the component switch 0xC off when both parts are visible; STARTING (if the switch is off): the switch on, the full activity, the last position and yaw, both parts' start values, the activity cleared, C2; INVISIBLE of the first part: a sound (`sounds` `play_sound_plain`); FORCED: the switch on (both alphas one) if off, the start and the timer; FADING_IN: the limits off, the target one | the state stored first, any value [O2] | each state; the switch on and off; the first and the second part |
| C2 | `func_808001BC_bainvisible`; C1, C6 | the activity block; the parts' targets | the frame's delta (its inverse), the player's position and yaw, the distance (`bt_core::math`), the angle's wrap | the activity is the larger of the speed's and the turn's fractions (each 1 above its full value); the invisible parts' targets from the activity; each limited part's target clamped into its limits. A delta of 0 gives an infinite inverse (no trap); the console then traps at 0·∞: with no movement before any store, with no turn after the stores of the last position (+0x00) and the yaw (+0x0C); Rust yields NaN there [category A, `PORTING_GUIDE` §6.1] | the speed and turn below, at, above their full values; the delta drawn positive (0 outside the domain) |
| C3 | `func_808003AC_bainvisible`; C6 | a part's alpha | the threshold test (`bt_core::math`) | the alpha moves a quarter toward the target; true when the rest is within 0.01 [threshold] | the rest at the bound |
| C4 | `_bainvisible_entrypoint_1`, `_2`, `_7`; C1, `model_draw` C5, 4d | the full speed and turn rate; a part's alpha; the limits by mask | – | `_2` reads beside the block for a part outside 0–1: panics [O5, Q-4c5-10; DEVIATIONS; the caller passes 0 or 1]; `_7`: the limits hold when the time is not 0 | masks 1, 2, 3, 0 |
| C5 | `_bainvisible_entrypoint_3` (init; 4d; the multiplayer first-person game), `_4` (free), `_5` (AW row 1123; group 3) | both parts; state timer 9 | C1 for each part (FADING_IN, VISIBLE, STARTING); the timer cleared or set to the time (group 3) | – | – |
| C6 | `_bainvisible_entrypoint_6` (update) | the block | C2 when the first part is invisible [D: called without its argument; the player stays in `$a0`]; per part: STARTING counts the delay down, then INVISIBLE; INVISIBLE eases (C3), at timer 9's end FADING_IN and a sound, the limits' time counts down; FORCED steps its timer and the alpha between the start and the forced alpha; FADING_IN eases, then VISIBLE | the frame's delta read per use (three getters); the forced progress is 1 at or past its duration | each state; the delay at 0; the limit time at 0; the forced timer at its duration |
| C7 | `func_808007CC_bainvisible`, `_bainvisible_entrypoint_8`; the multiplayer first-person game | parts by mask | C1 (FORCED), the forced alpha and duration | [D] both have no `return`; no caller reads one | masks 1, 2, 3 |
| C8 | `_bainvisible_entrypoint_9`; group 1's `draw_players_last` | the slots, in place | the players' positions, the XZ distance | farthest first, a stable insertion sort; more than eight slots writes beside the eight distances: panics [O5: at most eight, the count is the roster's drawn-last count (group 1, data); DEVIATIONS] | 0–8 slots; equal distances |

Exceptions: O6 none. O7: C1 is the original's own helper; C5's three
pairs of calls stay as written (two lines each).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the block +0xA8 (0x7C) | game state | `Invisibility` (T1) |
| the start values (full speed and turn, the delay, alphas) | code literals | C1's arms |

## 4. Types (ids T…)

- **T1 `Invisibility`**: `last_position: Vec3`, `last_yaw`, `activity`,
  `full_speed`, `full_turn_rate: f32`, `parts: [InvisiblePart; 2]`.
- **T2 `InvisiblePart`** (0x30): `state: FadeState`, `delay`,
  `target_alpha`, `alpha`, `min_alpha`, `max_alpha`, `limit_time: f32`,
  `limited: bool` [O1], `forced_alpha`, `forced_from`, `forced_timer`,
  `forced_duration: f32`.
- **T3 `FadeState(u8)`** [O2]: `VISIBLE` 0, `FADING_IN` 1, `STARTING` 2,
  `INVISIBLE` 3, `FORCED` 4.
- **T4 `PartMask(u32)`** [O2]: `FIRST` 1, `SECOND` 2, `BOTH` 3.
- **`InvisibilityBounds`** = `PlayersState + EngineWorldAdditions +
  SoundsBounds`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bainvisible` | private `set_part_state(world, player, part: usize, state)` | ported | C1 | fixed |
| F2 | `func_808001BC_bainvisible` | private `update_activity(world, player)` | ported | C2 | fixed |
| F3 | `func_808003AC_bainvisible` | `InvisiblePart::ease(&mut self) -> bool` | ported | C3 | fixed |
| F4 | `_bainvisible_entrypoint_1`, `_2`, `_7` | `Invisibility::set_full_activity(speed, turn_rate)`, `alpha(part: usize) -> f32`, `set_alpha_limits(parts, min, max, time)` | ported | C4 | fixed |
| F5 | `_bainvisible_entrypoint_3`, `_4`, `_5` | `fade_in` (init), `make_visible` (free), `make_invisible(world, player, time)` (AW) | ported | C5 | fixed |
| F6 | `_bainvisible_entrypoint_6` | `update_invisibility` (update) | ported | C6 | fixed |
| F7 | `func_808007CC_bainvisible`, `_bainvisible_entrypoint_8` | private `force_part_alpha(…, part, alpha, duration)`, `force_alpha(…, parts, alpha, duration)` (AW, new) | ported | C7 | fixed |
| F8 | `_bainvisible_entrypoint_9` | `sort_by_distance(world: &W, slots: &mut [PlayerSlot], from: &Vec3)` | ported | C8 | fixed |
| F9 | `_bainvisible_entrypoint_0` | – | dropped: size (D-20) | – | fixed |

14 originals: 13 ported, 1 dropped. AW additions (R-up): `force_alpha`,
`fade_in` (4d's two calls), `set_alpha_limits` is reached on the block.

## 6. The cut

One file, `appearance/invisibility.rs` (the mapping's module). The longest
function, C6 (about 45 lines), is one loop over the two parts with a
switch.

## 7. Idioms

- C1 takes the part by index (the original passes the part's address and
  compares it with the first part's): `part == 0` is that compare.
- C8 sorts the slice in place (`&mut [PlayerSlot]`); the original's array
  of player pointers is the slot list group 1 builds.
- C6 reads the delta at each use, as the original (three getter calls).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the two `InvisiblePart`s | `parts[0]` (Banjo, the one that sounds), `parts[1]` |
| +0x10 of the block | `activity` |
| the states 0–4 | `FadeState` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the block, state timer 9 (group 3's block), the component
  switch 0xC; the player's position and yaw; the frame time's state.
- Run for real: the frame time, timer 9's `is_done` (level 1), the
  component switch 0xC, `bt_core::math`.
- Stubs: the sounds (EW `play_sound_plain`).
- Thresholds: C2's fractions (the speed and turn at their full values,
  just below and above); C3's rest at 0.01; C6's delay and limit time at
  0, the forced timer at its duration.
- C2's delta of 0: outside the specification's domain (the frame time's
  state drawn positive); a unit test shows the NaN path (category A).
- Specials: C4 masks 0–3; C8 with 0, 1, 8 slots and ties.

## 10. Considered and rejected

- **The parts as two named fields:** the update loops over them and the
  callers index by number.
- **`sort_by_distance` returning a new vector:** the original sorts in
  place; group 1's caller keeps its array.

## 11. Open questions

Group questions: `animation.md` (Q-4c5-10 for C4 and C8).

## 12. Checks

- [x] The C of all 14 functions read in full; each once in §5.
- [x] Stop points: none in Rust; C2's 0·∞ trap of the console is category A; wraps: none.
- [x] Thresholds: C2, C3, C6 (§9).
- [x] No pointer into a table (the part by index [O8]).
- [x] Flags and closed sets: O1, O2.
- [x] No `&mut` output beyond C8's slice (the sort's own data).
- [x] Grep: no invisibility type in the crates.
- [x] Declarations compile.
- [ ] Not checked: group 1's plan for the caller of C8 (the slot list's
      type).
