# Plan: bt_game_core::subsystems::paths::timed_spline (from overlays/su/splinet.c, decomp dd255b2)

Group L8, unit U2. The group's progress note and the group-wide questions
Q-4dL8-1 to Q-4dL8-6 are in `spline_follower.md`.

## 1. Summary

A timed spline is a record its holder keeps (the pod's node camera, L1;
the mine cart and the clockwork mouse, wave 5): `count` keys, each with a
time in frames, flags and a speed in percent, up to two vector and three
scalar channels of `count` points, a current time, and the samples at it.
Two keys at one time are a cut; a key with the branch flag and the next
key at the same time are a branch the time waits at until game flag 0x644
is set.

Shape: one plain struct (`TimedSpline`, T20 of the interface) with object
methods (R-object), the tables as owned `Vec`s (D-20); two world
functions for the steps that touch the game flags (the constructor's last
step and the advance). No state of its own in the root `Paths`.

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_19` (node camera; carts, wave 5), `_18`, `func_8080111C`, `func_808011B8` | w every field but `flags` | `clear_progress_flag(BRANCH_FLAG)` last (F25) | none | `count` and the channel counts stored low | `as i16`, `as u8` | node camera (2, 2), carts (1, 1): literals; `count` from the camera's node chain or the carts' course data (data-driven) | the table offsets and the count bytes from the `Vec`s | `flags` (no writer: Q-4dL8-4); `sampling` |
| C2 | `_0` (node camera: masks 1, 2, 4; carts: 2, 4), `func_80800048`, `func_80800068` | rw `key_flags[key]` | – | none | the halfword as stored; `on` comes as a float's bits from the node camera (−0.0 counts as set) | the add and the subtract in 16 bits (`wrapping_*`) | key 0 to `count`−1 (loop counters); mask one of the three flags (literals) | – | – |
| C3 | `_1` (node camera, bit 1), `func_808000FC` | rw `unwrapped_channels` | – | none | – | none | channel 0 to 7 | – | – |
| C4 | `_2`, `_3`, `_4`, `_5`, `_6`, `_8`, `_9`, `_11` | the one field each | `_4`: none (the frame time comes as an argument) | none | `_6` the byte as it is | none | `_8` channel 0 to 2 | – | – |
| C5 | `_7` (node camera twice, with the record as its array) | r `vector_samples` | – | none | – | none | channel 0, 1 | – | – |
| C6 | `_10` (node camera; carts) | w `time` | – | **none, but a looping spline of length 0 or less never returns (G4)** | – | none | – | – | – |
| C7 | `_12`, `_13`, `_14`, `_15` | the tables | – | none | – | none | channel below the channel count | the table's address | – |
| C8 | `func_80800384` (C9) | r the key times, `count`; rw `segment` | – | none | – | none | a time in 16 bits | – | the read of `key_times[count]` (the first flag halfword: compared, never decisive; the port bound-checks) |
| C9 | `func_80800620` (C11) | r `time`, tables, `flags`; w `segment` | C8; bt_core `remap_clamped` | **the conversion of the clamped time to an integer (NaN only)** | – | keys in 16 bits | – | – | – |
| C10 | `func_808007D0` (C11) | r the window, the key speeds | bt_core `catmull_rom_position`, `distance`, `parameter_after_arc_length` | none | – | none | – | – | – |
| C11 | `_17` (node camera; carts), `func_80800D3C` | w `sampling` (1 before, 0 after), every sample, `direction`, `cut_crossed` | C9, C10; bt_core `unwrap_keyframe_angles`, `catmull_rom_*` | **C9's, after `sampling` = 1** (O9) | – | none | `count` 4 or more for any sample (fewer: no sample, the fields stay) | – | – |
| C12 | `_16` (node camera; carts) through F27 | r `time`, the tables; w `time` | `replace_progress_flag(BRANCH_FLAG, false)` | **the conversion of `time` to 16 bits at entry** | – | none | – | through `PathWorld::advance_timed_spline` (interface F15) | – |

**Exceptions.** O6: C9 returns its window (the original writes two
locals through pointers); `vector_sample` returns a copy. O7: C11 keeps
"`sampling` = 1, then the window" (the store lies before the stop); C12
stops before any store. O9: C11's stopping input is a time of NaN; the
case compares `sampling` = 1 and the other fields unchanged. C12's is a
`time` outside the 16-bit range or NaN, with nothing stored.

**G rows** (panic with a unique message, a DEVIATIONS row each,
reachability unknown: glitch candidates, Q-4dL8-5): G1 an unwrap bit of
8 or more (`set_unwraps_channel`: the original writes the channel
counts); G2 `length` of a spline of 0 keys (reads the halfword before the
time table); G3 a channel index at or beyond the channel count (the
original follows an offset slot `new` never wrote); G4 `set_time` on a
looping spline of length 0 or less (the original loops for ever: the port
panics, as at a stop). Domain (the case checks, Q-4dL8-5, P1-22): not
reached as read (the C callers pass literals or the holder's own
record).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the block (0x5C bytes, tables behind) | a record its holder keeps (R-object) | `TimedSpline` (T2) |
| the offsets +0x30..+0x43, counts +0x51, +0x52 | layout | derived from the `Vec`s (D-20, O10) |
| game flag 0x644 | a literal of the code | `BRANCH_FLAG` (4b's `GameFlag`; §7 of the interface names it) |

No global; nothing in the root's `Paths`.

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/timed_spline.rs`:

- **T1 `KeyFlags(pub i16)`** [fixed]: `BRANCH` 0x1, `ENDS_SECTION` 0x2,
  `STARTS_SECTION` 0x4, `contains`. O2: a newtype with constants, because
  the setter adds and subtracts the mask arithmetically (raw halfwords
  other than the three are representable).
- **`BRANCH_FLAG: GameFlag = GameFlag(0x644)`** [fixed; the name may
  change with 4b's GameFlag owner, interface §7].
- **T2 `TimedSpline`** [fixed; T20]: `vector_samples: [Vec3; 2]`
  (+0x00, +0x0C), `direction: Vec3` (+0x18), `scalar_samples: [f32; 3]`
  (+0x24), `key_times: Vec<i16>`, `key_flags: Vec<KeyFlags>`,
  `key_speeds: Vec<i16>`, `vector_channels: Vec<Vec<Vec3>>`,
  `scalar_channels: Vec<Vec<f32>>`, `time` (+0x44), `previous_time`
  (+0x48), `segment: i16` (+0x4C), `count: i16` (+0x4E),
  `unwrapped_channels: u8` (+0x50), `cut_crossed: u8` (+0x53, O1), `flags:
  u32` (+0x54, Q-4dL8-4), `sampling: u8` (+0x58, O1). All `pub` (O11).
  Invariant: every table and channel holds `count` entries.
- **T3 `KeyWindow`** [preferred]: `keys: [i16; 4]`, `t: f32`.
- **Constants** [fixed]: `MAX_VECTOR_CHANNELS = 2`, `MAX_SCALAR_CHANNELS
  = 3` (O5 bounds, Q-4dL8-6), `UNWRAP_BITS = 8`.
- **Catalogue:** the record **exists** as `TimedSplineState` (naming
  `provisional`, module `subsystems::paths::timed_spline`, origin
  `include/su/splinet.h:SplineMemory`, three fields guessed from the carts'
  uses). It is this record, not a new type: the entry is renamed to the
  interface's `TimedSpline` (T20) and its fields replaced by T2's, the
  carts' `SplineMemory` views staying its origin (Q-4dL8-26 (a)). New
  entries: `KeyFlags`, `KeyWindow`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_18`, `func_8080111C`, `func_808011B8` (`_19`'s layout; F25 calls it) | `TimedSpline::new` | merged (the layout and the sizes go with D-20) | C1 | fixed |
| F2 | `_0` | `set_key_flags` | ported (Q-4dL8-3: `mask: KeyFlags`) | C2 | fixed |
| F3 | `func_80800048`, `func_80800068` | `key_has` | merged (two maskings of one halfword, each caller tests the result) | C2 | preferred |
| F4 | `_1` | `set_unwraps_channel` | ported | C3 | fixed |
| F5 | `func_808000FC` | `unwraps_channel` | ported | C3 | fixed |
| F6 | `_2` | `is_finished` | ported | C4 | fixed |
| F7 | `_3` | `length` | ported (R-up) | C4 | fixed |
| F8 | `_4` | `crosses_this_frame` | ported | C4 | fixed |
| F9 | `_5` | `crossed` | ported | C4 | fixed |
| F10 | `_6` | `cut_crossed` | ported (R-up) | C4 | fixed |
| F11 | `_7` | `vector_sample` | ported, O6 | C5 | fixed (Q-4dL8-2) |
| F12 | `_8` | `scalar` | ported | C4 | fixed |
| F13 | `_9` | `time` | ported | C4 | fixed |
| F14 | `_10` | `set_time` | ported (R-up) | C6 | fixed |
| F15 | `_11` | `set_previous_time` | ported | C4 | fixed |
| F16 | `_12`, `_13` | `key_times_mut`, `key_speeds_mut` | ported | C7 | fixed |
| F17 | `_14`, `_15` | `vector_channel(_mut)`, `scalar_channel(_mut)` | ported | C7 | fixed |
| F18 | `func_80800384` | `find_segment` (private) | ported | C8 | fixed |
| F19 | `func_80800620` | `key_window` (private) | ported, O6 | C9 | fixed |
| F20 | `func_808007D0` | `profiled_parameter` (private) | ported | C10 | fixed |
| F21 | – | `arc_lengths` (private) | helper of F20 (its 30-sample loop) | C10 | preferred |
| F22 | `func_80800D3C` | `sample_at` (private) | ported | C11 | fixed |
| F23 | `_17` | `sample` | ported | C11 | fixed |
| F24 | – | `loops` | view of `flags` | – | fixed |
| F25 | `_19` | `new_timed_spline` (free, `W: ProgressWorld`); `PathWorld::new_timed_spline` | ported | C1 | fixed (Q-4dL8-1, P2-114) |
| F27 | `_16` | `advance_timed_spline` (free, `W: ProgressWorld`) | ported | C12 | fixed |

Counts: 29 originals; planned 29; merged 5 (`_18`, `func_8080111C`,
`func_808011B8` into F1; `func_80800048`, `func_80800068` into F3);
split 0 (`_19` is F25 whole: F1 plus its flag step; Q-4dL8-1, P2-114);
deferred 0; dropped 0; 2 helpers or views (F21, F24). F26 is not used
(the interface's split step went with Q-4dL8-1 (b)).

F27's form: the interface's `PathWorld::advance_timed_spline(&mut
TimedSpline, time, new_time)` (F15) is the holders' entry; the root's
impl forwards to F27 (R-object). F25 likewise for
`PathWorld::new_timed_spline(count, vector_channels, scalar_channels)
-> TimedSpline` (Q-4dL8-1 (b), P2-114).

## 6. The cut

One file `subsystems/paths/timed_spline.rs`. Longest originals: `_16`
(about 60 lines) becomes F27 with F18 and a private branch test inside
the porter's discretion; `func_80800D3C` (about 70 lines) becomes F22
with one loop per channel kind and F20 for channel 0's parameter;
`func_808007D0` (about 60 lines) becomes F20 over F21.

## 7. Idioms

- **The segment search (F18):** from the cached segment forwards or
  backwards to the key whose time is the last at or below `time`; the
  cache is stored. The port reads `key_times` with a bound check where
  the original reads the halfword behind the table (the result does not
  depend on it: §2 C8).
- **The window (F19):** the time clamped to the first and the last key
  (or wrapped when looping), its segment, the neighbours; a key with
  `ENDS_SECTION` makes the next key equal the second, a key with
  `STARTS_SECTION` makes the previous one equal the first; the parameter
  by bt_core's `remap_clamped` from the segment's times onto 0.333 to
  0.666.
- **Cuts (F22):** two keys at one time; `cut_crossed` is 1 when the
  window's two keys share a time and the previous time lay before it,
  else 0.
- **Speed profile (F20):** only for vector channel 0 and only when the
  first key's speed is not −1; the segment's arc length from 30 Catmull-
  Rom samples (F21), a trapezoid of the two keys' speeds over the
  segment's duration, and bt_core's `parameter_after_arc_length` for the
  parameter. `direction` is channel 0's derivative at that parameter.
- **The branch (F27):** where `time`'s segment ends at a key with
  `BRANCH` and the next key has the same time, and `new_time` reaches it:
  `replace_progress_flag(BRANCH_FLAG, false)`; the old value false stores
  the first key's time, true stores the second's plus one. Otherwise the
  time is `new_time` through F14's clamp and wrap.
- **`sampling`:** set to 1 before F22, to 0 after; a stop in between
  leaves it 1 (O7, O9).

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | `su/splinet.c` | **timed spline** (interface N13) |
| N2 | the key tables | `key_times`, `key_flags`, `key_speeds` |
| N3 | flag bits 1, 2, 4 | `BRANCH`, `ENDS_SECTION`, `STARTS_SECTION` |
| N4 | game flag 0x644 | `BRANCH_FLAG` (provisional until 4b names it) |
| N5 | +0x50 | `unwrapped_channels`; `set_unwraps_channel`, `unwraps_channel` |
| N6 | +0x53 | `cut_crossed` |
| N7 | +0x58 | `sampling` |
| N8 | +0x18 | `direction` |
| N9 | `_4`, `_5` | `crosses_this_frame`, `crossed` |

## 9. For the specification and the adapter

- **Layout:** the block as one object: header 0x5C bytes, then the times,
  flags and speeds tables (a halfword per key each) and the channels at
  the offsets `new` lays out; the adapter maps them to the `Vec`s. As in
  U1 the offsets are self-relative, so the test **builds its cases by
  hand** (VERIFICATION §4: a layout has one size and its fields are drawn
  alone): an object of the largest block, laid out by `new` (counts 1 to
  8, channel counts 1 to the bounds), every field and table entry drawn
  from the ranges and specials (`harness::draw_specials`), key times
  ascending in most cases and equal pairs (cuts, branches) in some.
- **Raw fields:** `flags` the full word (looping and not), `key_flags`
  any halfword, speeds −1 and others, `cut_crossed`, `sampling` random.
- **Thresholds:** times at a key, one below, one above; time negative,
  at the length, beyond; F8 at the window's ends; F27 with `new_time`
  just before and at the branch key, the flag set and clear (the flag is
  state of the progress store: the case sets it).
- **O9 cases:** C11 with time NaN; C12 with `time` 2^15 and above, NaN.
- **Stubs and allowed callees:** bt_core's evaluators, `distance`,
  `remap_clamped`, `unwrap_keyframe_angles`, `parameter_after_arc_length`
  run; `func_800DA524` and `func_800DA9E4` run against the progress flags
  (state; 4b's).
- **Unit tests only:** G1 to G4.
- **DEVIATIONS row** (Q-4dL8-4, P1-25): `flags` starts at 0, "a timed
  spline never loops"; it differs from the original only for the node
  camera's spline, whose block is an uncleared heap block (the carts'
  and the clockwork mouse's blocks are cleared at allocation, so 0 is
  their original value).

## 10. Considered and rejected

- **A `MAX_VECTOR_CHANNELS` of 4 (the offset table's slots):** a third
  sample would be `direction`; no caller passes more than 2 (O5).
- **`key_flags: Vec<u16>` with three `bool` views:** the setter's
  arithmetic on the halfword is observable for masks with more bits; the
  newtype keeps it (O2).
- **`flags` dropped (no writer):** it is read (looping) and is block
  content; dropping it would fix the behaviour the original has with a
  non-zero word. Kept, initialised 0 (Q-4dL8-4).
- **The branch in a method on `TimedSpline` with a `bool` argument (the
  flag read by the holder):** the flag read and its clear are the
  original's, between the segment test and the store; the holder would
  read it in every frame. F27 takes the world.
- **The interface's split of `_19` (`TimedSpline::new` plus
  `PathWorld::reset_timed_spline_branch`, F26):** a holder's oracle test
  would log a stub the original does not call; replaced by
  `PathWorld::new_timed_spline` (Q-4dL8-1 (b), P2-114).
- **Two separate `KeyWindow` types shared with U1:** U1's has the jump;
  the TUs are not near copies (interface §6.3). Kept apart.

## 11. Open questions (ids Q)

- **Q-4dL8-4 (the flags word).** No function of the game writes +0x54
  (decomp dd255b2: grep for the writers of the block); `_19` does not set
  it, and the heap block's content is what the allocator leaves. The port
  initialises it to 0 (never looping). Options: (a) 0, a DEVIATIONS row
  "a timed spline never loops"; (b) a constructor parameter for tests
  only. Recommended (a).
  **Answered (2026-11-18, P1-25):** (a): 0 with the DEVIATIONS row "a timed spline never loops" (§9), which differs from the original only for the node camera's uncleared block.
- Shared with U1: Q-4dL8-1 (the split of `_19`), Q-4dL8-2 (`_7` a sample
  getter), Q-4dL8-3 (names, `mask: KeyFlags`), Q-4dL8-5 (G1 to G4),
  Q-4dL8-6 (narrowed domains), in `spline_follower.md` §11.
- **The mapping entry (`su/splinet.c`), answered here:** byte +0x58 is
  `sampling` (set only around `_17`'s evaluation, §7); a third vector
  channel is ruled out (O5, `MAX_VECTOR_CHANNELS = 2`: channel 0's
  tangent +0x18 is `direction`); `_mlspline_entrypoint_8` is the
  derivative (`direction`, F22); the `rust_notes`' "pair channels" are the
  scalar channels; the K&R float in an integer register is an `f32`; the
  30-sample table and the float order stay (F20, F21, R-4.5a).
- **Note for L1** (not a question): the node camera passes `_0`'s third
  argument as a float's bits; `on` is "any bit set", so −0.0 sets the
  flag. L1's adapter converts with `to_bits() != 0`.

## 12. Checks

- [x] The C of all 29 functions read in full; each appears once in §5.
- [x] Contract complete; stop points (C9, C11, C12) and wraps filled.
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: none (the record is the holder's).
- [x] Flags and closed sets: `KeyFlags` (O2), `cut_crossed`, `sampling` (O1).
- [x] No `&mut` output.
- [x] O9 cases named.
- [x] No duplicate type: `mapping/types.toml` has the record as
      `TimedSplineState` (provisional): renamed, not declared again
      (Q-4dL8-26 (a)); `KeyFlags`, `KeyWindow` new (grepped in the
      mapping and the crates; 4b's pooled path follower is another record).
- [x] No function over 80 lines.
- [x] No placeholder name.
- [x] No initialised data (none in the TU).
- [x] No body, formula or quoted C.
- [x] Declarations compile.
- [ ] Not checked: the counts in the carts' and the camera's ROM data.
