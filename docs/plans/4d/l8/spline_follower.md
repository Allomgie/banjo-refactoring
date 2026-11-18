# Plan: bt_game_core::subsystems::paths::spline_follower (from overlays/su/spline.c, decomp dd255b2)

> **PROGRESS NOTE of group L8 (keep current; a resumed run starts here)**
>
> - **Cut into units (provisional):** U1 `spline_follower` (su/spline.c),
>   U2 `timed_spline` (su/splinet.c), U3 `loader` (gl/spline/Dll.c,
>   find.c), U4 `script` (gl/spline/cs.c, funcs.c, node.c), U5 `chuffy`
>   (ch/uffy.c, uffycont.c, timetable.c), U6 `warps` (gc/goto.c,
>   ge/markersDll.c, su/restart.c), U7 `map_exits` (gc/sectionskip.c), U8
>   `player_control_zone` (ch/banjoctrl.c), U9 `floater` (ch/floater.c).
> - **Done:** read the briefs; INTERFACE 4d §1 to §3, §4.4, §4.5, §5.1,
>   §5.2.1 (traits F3 to F17 as compiled), §5.2.2 to §5.5, §6 to §9;
>   QUESTIONS_W4_W5 parts A to E (grep for E2); STAGE_F §2, §4, §8 to §11;
>   roots' plans 4b-2 `paths.md`, 4b-1 `transit.md`, `triggers.md`;
>   PORTING_GUIDE §3, §6, §7, §8; ARCHITECTURE §4.6, §4.12, §4.14, the
>   decision log; REVIEW_CRITERIA §4, §5; VERIFICATION §3 (State, Outcomes,
>   the stub steps by heading), §4 (start). C read in full: su/spline.c,
>   su/splinet.c, gl/spline/*.c (and their callers' uses in nc/pod/ucam.c, ch/flysaucer.c,
>   ch/handcart.c, ch/clockworkmouse.c).
> - **Written:** U1, U2, U3 (`loader.md`), U4 (`script.md`), U6
>   (`warps.md`), U7 (`map_exits.md`); declarations compiled:
>   `src/spline_follower.rs`, `timed_spline.rs`, `loader.rs`, `find.rs`,
>   `script.rs`, `node_events.rs`, `goto.rs`, `entrances.rs` (with
>   restart), `map_exits.rs`, stand-ins `iface4d.rs` (`TransitCalls`,
>   `MapExitCalls`). Questions so far: Q-4dL8-1 to Q-4dL8-20 (14 to 17 in
>   `warps.md`, 18 to 20 in `map_exits.md`; 15 and 16 also collect the
>   demands and up-calls of U5 and U7).
> - **Scratch crate:** `workers/p4d/l8`, stand-ins in `src/g2` (copy of
>   `workers/p4b/g2/src`, `crate::` rewritten); compiles.
> - **Also written:** U5 (`chuffy.md`, `src/chuffy.rs`, `ChuffyCalls`;
>   Q-4dL8-21, 22), U8 (`player_control_zone.md`, Q-4dL8-23), U9
>   (`floater.md`, Q-4dL8-24, 25); declarations of all nine units compile.
> - **State 2026-11-17:** all 167 functions planned (U1 25, U2 29, U3 10,
>   U4 10, U5 31, U6 22, U7 8, U8 29, U9 3).
> - **Second pass 2026-11-17 (the coordinator's follow-up: the brief's §3
>   reading as named).** Read now: the mapping entries of all 16 TU parts
>   in full (summary, evidence, rust_notes, open_questions, asm_review);
>   `STAGE_F_RECORD.md` in full (Q-F7 blocks, Q-F13 `CubePropRef`, I19
>   callbacks, K0 `kind.rs`); VERIFICATION §4 in full (`[[layout]]` fixed
>   size and independent fields, hand-built cases with `draw_specials` and
>   `stub_outputs`, `ptr` and `asset` inputs, callback stubs, `undefined`
>   cases); every RULES id PORTING_GUIDE §3 and §6 to §8 cite, each looked
>   up; `mapping/types.toml` and the crates grepped for every type and
>   constant the plans name. Changes: U1, U2 §9 hand-built cases (the
>   self-relative offsets do not fit a `[[layout]]`), U2 `TimedSplineState`
>   is the catalogue's name of `TimedSpline`; U3, U4 the scripts asset
>   decoded at load into `PathScripts` (`ScriptOp` an enum, `ScriptCommand`,
>   `ScriptProgram`, F15 `decode_scripts`, F17 `ScriptCommand::decode`;
>   R-4.8, ARCHITECTURE §4.6), `asset_data` instead of `asset_word`; U5 to
>   U8 flags, maps and masks as `GameFlag`, `MapId`, `TransformationMask`
>   with named constants; U7 F5 clears 0x6C9 only for dialog 0xDAA; U8
>   4c's by-slot names (`func_800F6720` is `in_first_person_family`, not
>   "in the air"; F22 `cube_throw` through `throw_from`; mode 3's steam
>   in Chilli Billi); U9 4b's `SpatialWorld::nearest_prop`, the
>   `CubeProp` views and flags, `TargetClass`, `Wave`, and the T-trap of a
>   floater without a prop. Each plan's §11 answers its mapping entry.
>   Questions: Q-4dL8-25 withdrawn; Q-4dL8-26 new; Q-4dL8-8 (d), Q-4dL8-9
>   and Q-4dL8-20 changed. Declarations compile. Next: only the report.
> - **Answers applied (2026-11-18):** Q-4dL8-1 to Q-4dL8-26 in every
>   plan's §11 (catalog `QUESTIONS_W4_OPUS.md`); body changes:
>   `PathWorld::new_timed_spline` and F26 dropped (U2), the flags word's
>   DEVIATIONS row (U2), the G rows' domains (U1 to U8), `find_path_at_point
>   -> PathId` (U3), `sequence_animation(a, false)` (U4), `(index,
>   OptionEvent)`, `set_box_layout`, `set_title_portrait` (U5), the
>   wave-5 up-calls per callee module (U6 to U8; `TransitUpcalls` to
>   `map_exits.md` §10), `world/props.rs` (U9). Round 2 (2026-11-18):
>   Q-4dL8-23's +0x50 settled by APPLY_DECISIONS #16 (`ZoneLocal::rule`
>   kept), #17 (`set_cut_key`), the gargoyle's audio loop as 4a's
>   `kit::audio::update_loop_sound` (`chuffy.md` C15, `iface4d.rs`).
>   Open: none.

## 1. Summary

A spline follower is a record its holder keeps (the pod's node camera,
L1; the saucer of peril, wave 5): up to four vector and four scalar
channels of `count` points each, a progress from 0 to 1 that advances by
arc length along one vector channel, at a speed sampled from one scalar
channel, and the samples of every channel at the progress. Keys can be
marked as cuts (the sample jumps over the segment after them), vector
channels as angles (unwrapped before sampling).

Shape: one plain struct (`SplineFollower`, T19 of the interface) with
object methods (R-object), the channels as owned `Vec`s (D-20); one world
function for the original's constructor in an actor's data block. No
state of its own in the root `Paths` (the TU has no globals).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_19` (node camera 2, F28), `_18` (node camera 2), `func_80800C8C` (`_19`) | w every field | – | none | `count`, both channels stored as low halfwords; the channel counts as low bytes | `as i16`, `as u8` | literals 2 to 4 per channel count (node camera: (3,4,2,2), (2,3,0,2); saucer (2,3,0,0) through F28); `count` from the camera's node chain or the saucer's course data (data-driven, at least 1) | the offsets +0x68..+0x77 and the bytes +0x88, +0x89 from the `Vec`s; the channel data behind +0x8C | the channel bytes the original leaves as they were (the block is not cleared: the holders fill every point) |
| C2 | `_0` (node camera, saucer: one call per key), `func_80800074`, `func_808000B4` (F20, F27) | rw `key_bits` | – | none | – | none | key 0 to `count`-1 (loop counters); channel 0 to 3 | the ten bytes +0x7E..+0x87 | – |
| C3 | `_1`, `_2`, `_4`, `_5`, `_6`, `_7`, `_8`, `_9`, `_12` (node camera, saucer; `_12` none) | the one field each | – | none | `_7` the byte as it is; `_12` stores the low byte | `_12`: `as u8` | `_4` channel 0 to 3 | – | – |
| C4 | `_3` (node camera 2, saucer 4: always with the record as its array) | r `vector_samples` | – | none | – | none | channel 0 to 2 | – | – |
| C5 | `_10`, `_11` (node camera, saucer) | the channels | – | none | – | none | channel below the channel count | the address of the channel's first point | – |
| C6 | `func_80800224` (C7, C10) | r `count`, `flags`, `key_bits`; returns the window | bt_core `remap_clamped` | **the conversion of `count` (or `count`-1) times the progress to an integer** | – | the keys in 16 bits (`wrapping_add`, `as i16`) | progress in [0, 1) | – | – |
| C7 | `_13` (node camera) | r `flags`, the speed channel, `progress`; w `progress`, `cut_jumped` (a jump), `speed`, `speed_scale`, `step` | C6; bt_core 1D evaluators | C6's, before any store | – | none | `frame_time` is the frame-time global's value | `frame_time` from `func_800D8FF8`'s global (it runs) | – |
| C8 | `_14` (node camera, saucer), `_15` (saucer) | r `progress`, `flags`, the path channel, `speed_scale`, `step`; w `progress` | bt_core `parameter_after_arc_length` with the evaluator's derivative by `count` | bt_core's (its own trap) | – | none | `path_channel` a vector channel | – | – |
| C9 | `_16` (node camera, saucer) | r `progress`, `step`, both positions; rw `speed_scale` | bt_core `equal`, `distance` | none (a division by a distance of 0.0 gives infinity) | – | none | – | – | – |
| C10 | `_17` (node camera, saucer 2) | w `previous_position`, every sample, `cut_jumped`, `progress` | C6; bt_core `unwrap_keyframe_angles`, the 3D and 1D evaluators | **C6's conversion, after the store of `previous_position`** (O9) | – | none | as C6 | – | – |
| C11 | `_20` (saucer only, wave 5) | w the actor's data block 1 | stage F's data-block access | none | – | as C1 | as C1 | data block 1 mapped as the record (C1's layout) | – |

**Exceptions.** O6: none needs one; C6 returns its window instead of
writing through the original's two pointers (the progress and the keys),
and the callers store it (C7 into the field, C10 into its local copy);
nothing can stop between those stores. O7: C10 keeps the order "previous
position, then the window" (the store lies before C6's conversion). O3:
scalar channel 3's sample is `position.x` (T1, C7, C10: the node camera's
kind 6 has four scalar channels, so this happens in play); keys 72 to 79
share the unwrap byte (C2). O9: C10's stopping input is a progress of
NaN or of 2^31 / `count` or more with `count` 4 or more; the case
compares `previous_position` (already the old position) and the other
fields (unchanged).

**G rows** (the original reads or writes beside its tables; the port
panics with a message unique to the case, a DEVIATIONS row each,
reachability unknown: glitch candidates, Q-4dL8-5): G1 a key bit from 80
on (`set_cut_key`: the original writes the channel counts and flags); G2
a window key outside the channel (a progress outside [0, 1), or a
non-looping progress of 1 or more, reads beside the points); G3 a
channel index at or beyond the channel count (`vector_channel`,
`scalar_channel`, the path or speed channel: the original follows an
offset slot `new` never wrote).
Domain (the case checks, Q-4dL8-5, P1-22): G1 not reached: the
coordinator's walk of the camera databases of 226 maps found no chain
longer than 61 nodes, and the carts' and the mouse's counts come from
overlay tables far below 80; G2 and G3 not reached as read (the C
callers pass literals or the holder's own record). Each stays a panic
with a DEVIATIONS row marked as a glitch candidate.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the block (header 0x8C bytes, channels behind) | a record its holder keeps (R-object) | `SplineFollower` (T1) |
| the offsets +0x68..+0x77, the counts +0x88, +0x89 | layout | derived from the `Vec`s (D-20, O10) |
| the literals 0.99, 0.9999, 0.05, 0.333, 0.666 | code | literals of the code (R-1.10) |

No global; nothing in the root's `Paths`.

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/spline_follower.rs`:

- **T1 `SplineFollower`** [fixed; T19]: `vector_samples: [Vec3; 4]`
  (+0x00), `scalar_samples: [f32; 3]` (+0x30), `position` (+0x3C),
  `previous_position` (+0x48), `speed_scale` (+0x54), `progress` (+0x58),
  `previous_progress` (+0x5C), `speed` (+0x60), `step` (+0x64),
  `vector_channels: Vec<Vec<Vec3>>`, `scalar_channels: Vec<Vec<f32>>`,
  `count: i16` (+0x78), `path_channel: i16` (+0x7A), `speed_channel: i16`
  (+0x7C), `key_bits: [u8; 10]` (+0x7E..+0x87, O3), `flags: u8` (+0x8A,
  O1), `cut_jumped: u8` (+0x8B, O1). All `pub` (O11). Invariant: every
  channel holds `count` points. Derives `Clone, Debug, Default, PartialEq`.
- **T2 `KeyWindow`** [preferred]: `keys: [i16; 4]`, `t: f32`,
  `jumped_to: Option<f32>` [O4: the one test "the first key is a cut"].
- **Constants** [fixed]: `MAX_VECTOR_CHANNELS = 4`, `MAX_SCALAR_CHANNELS
  = 4` (R-4.11: the offset table's slots; `new` panics beyond),
  `KEY_BITS = 80`.
- **Catalogue:** `SplineFollower` (origin `su/spline.c`, the block of
  `_suspline_entrypoint_19`; aliases the TU's views `SuSplineOffsetView`,
  `SplineAdvance32`, `SplineAdvanceState`), `KeyWindow` (no origin: the
  window's results).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_19`, `_18`, `func_80800C8C` | `SplineFollower::new` | merged (the size and the layout go with D-20; interface) | C1 | fixed |
| F2 | `_0` | `set_cut_key` | ported | C2 | fixed (name: Q-4dL8-3) |
| F3 | `func_80800074` | `is_cut_key` | ported | C2 | fixed |
| F4 | `func_808000B4` | `unwraps_channel` | ported | C2 | fixed |
| F5 | `_1` | `is_finished` | ported | C3 | fixed |
| F6 | `_2` | `passed` | ported | C3 | fixed (Q-4dL8-3) |
| F7 | `_3` | `vector_sample` | ported, O6 | C4 | fixed (Q-4dL8-2) |
| F8 | `_4` | `scalar` | ported | C3 | fixed |
| F9 | – | `store_scalar_sample` | helper (O3) | C10 | fixed |
| F10 | `_5` | `set_position` | ported | C3 | fixed |
| F11 | `_6` | `progress` | ported | C3 | fixed |
| F12 | `_7` | `cut_jumped` | ported | C3 | fixed (Q-4dL8-3) |
| F13 | `_8` | `set_progress` | ported (R-up, wave 5) | C3 | fixed |
| F14 | `_9` | `set_previous_progress` | ported | C3 | fixed |
| F15 | `_10` | `vector_channel`, `vector_channel_mut` | ported | C5 | fixed |
| F16 | `_11` | `scalar_channel`, `scalar_channel_mut` | ported | C5 | fixed |
| F17 | `_12` | `set_flags` | ported (no caller) | C3 | fixed |
| F18, F19 | – | `is_paused`, `loops` | views of `flags` (O1) | – | fixed |
| F20 | `func_80800224` | `key_window` (private) | ported, O6 | C6 | fixed |
| F21 | `_13` | `sample_speed` | ported | C7 | fixed |
| F22 | `_14` | `advance` | ported | C8 | fixed |
| F23 | `_15` | `advance_by` | ported (R-up, wave 5) | C8 | fixed |
| F24 | – | `advance_along` | helper of F22, F23 (copies that differ only in the step) | C8 | preferred |
| F25 | `_16` | `correct_speed` | ported | C9 | fixed |
| F26 | `_17` | `sample` | ported | C10 | fixed |
| F27 | – | `window_points` | helper of F26 (the four points, unwrapped) | C10 | preferred |
| F28 | `_20` | `new_spline_follower_block` (free, `W: ActorWorld`) | ported | C11 | fixed |

Counts: 25 originals; planned 25 (23 items with one each, F1 with three);
merged 2 (`_18`, `func_80800C8C` into F1); split 0; deferred 0; dropped 0
as functions (their code goes with the layout); 4 helpers or views.

Signatures: `workers/p4d/l8/src/spline_follower.rs` (compiled, each with
its `doc(alias)`). The interface's `SplineFollower::new(count,
vector_channels, scalar_channels, argument, current)` keeps its five
`i32` parameters (O5: the entry point keeps the original's types) with
the last two named `path_channel` and `speed_channel`.

F28's form: the original resizes data block 1 and initialises it. The
port sets the actor's data block 1 to `SplineFollower::new(...)` through
the accessors of Q-5-1 (`KindBlock::set`, 5-0 §3.2: R-block, R-zero);
`SplineFollower` implements K0's `KindState` once K0 exists. Until then
the declaration takes `W: ActorWorld` only.

## 6. The cut

One file `subsystems/paths/spline_follower.rs` (the record and its
methods: one component). No function is over 80 lines: `_17` (66 lines)
becomes F26 over F20 and F27 with one loop per channel kind; `_13` and
`_14` are under 30. The three branches by `count` (4 or more, 3, fewer)
in F21, F22 and F26 choose bt_core's evaluator: one private `fn` per
record choosing the evaluator by count is the porter's (preferred) where
it removes a repeat, keeping the original's calls.

## 7. Idioms

- **The window (F20):** the key at `count * progress` (looping) or
  `(count-1) * progress`, its two neighbours and the next, clamped at the
  ends or wrapped (looping); then the cut bits: a cut first key moves the
  progress to the next key's start and sets `cut_jumped` to 1 (else 0), a
  cut second key ends the window there, a cut previous key starts it at
  the first. The parameter is bt_core's `remap_clamped` onto 0.333 to
  0.666. Order of the stores in the original: the progress, then the cut
  byte; F20 returns both and its callers store them (no stop between).
- **Two progress copies:** `_13` lets the window write the field itself;
  `_17` works on a local copy and stores it after the clamp. F21 stores
  `jumped_to` into `progress` at once, F26 only at its end.
- **The evaluator by count:** 4 or more: Catmull-Rom on the window's four
  points (`catmull_rom_position`, `_1d`); 3: quadratic on the whole
  channel; fewer: linear on the whole channel (bt_core's `SplineKind`).
  F22's derivative for the arc-length step follows the same rule.
- **Scalar channel 3 (O3):** F26 writes its sample through F9 into
  `position.x` after `previous_position` was copied; F8 reads it back
  from there. Not a bug to fix: the node camera's kind 6 has four scalar
  channels and reads the position later.
- **The bit set (O3):** `key_bits` is one array; bit k is byte k/8, bit
  k%8. The original indexes the unwrap byte as +0x87 + channel/8; for
  channels 0 to 7 that is bit 72 + channel of the same array.
- **No `retain`, no iterator rewrite** changes an order here; the loops
  over channels are `for` over the channels in ascending order.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | `su/spline.c`, "spline" | **spline follower** (interface N13) |
| N2 | +0x7E's bits; `_0`, `func_80800074` | **cut key**; `set_cut_key`, `is_cut_key` |
| N3 | +0x87's bits; `func_808000B4` | **unwrap bit** of a vector channel; `unwraps_channel` |
| N4 | +0x8B, `_7` | `cut_jumped` |
| N5 | +0x7A, +0x7C | `path_channel`, `speed_channel` |
| N6 | +0x54, +0x60, +0x64 | `speed_scale`, `speed`, `step` |
| N7 | +0x58, +0x5C; `_2` | `progress`, `previous_progress`; `passed` |
| N8 | `func_80800224` | `key_window`, its result a **key window** |
| N9 | +0x8A bits 0x01, 0x02 | `is_paused`, `loops` |

"Track" and "rail" are not used (interface N13).

## 9. For the specification and the adapter

- **Layout:** the block as one object of the case: header 0x8C bytes,
  then the vector channels (12 bytes per point) and the scalar channels
  (4 bytes per point), at the offsets `new` lays out. The adapter maps the
  channels to the `Vec`s and derives +0x68..+0x77, +0x88, +0x89. The
  offsets are self-relative and depend on the counts, which a generated
  struct input cannot keep consistent (VERIFICATION §4: a `[[layout]]` has
  one size, its fields are drawn alone), so the test **builds its cases by
  hand**: an object of the largest block (header plus 6 points of 4 + 4
  channels), laid out by `new` for counts 1 to 6 and channel counts 1 to
  4, every other field drawn from the specification's ranges and specials
  (`harness::draw_specials`); `stub_outputs` as VERIFICATION §4 says for
  hand-built cases.
- **Raw fields:** `flags` 0 to 255 (not only 0 to 3), `cut_jumped` 0, 1
  and others, `key_bits` all ten bytes random (unwrap bits included).
- **Thresholds and specials:** `is_finished` at 0.99 and the float below;
  `advance` at 0.9999 and below; `sample`'s clamp at 0.9998999834 and
  the floats on either side; the speed scale at 0.05 and below; `passed`
  with the mark equal to `previous_progress` and to `progress`; `count`
  1, 2, 3, 4, 5; progress values where `count * progress` is a whole
  number (window edges), 0, and just below 1 (looping and not).
- **O9 case (C10):** progress NaN with `count` 4 (the stop after the
  store of `previous_position`).
- **Stubs and allowed callees:** bt_core's spline evaluators, `distance`,
  `equal`, `remap_clamped`, `unwrap_keyframe_angles` run (`allow`);
  `func_800D8FF8` runs, its global is state (C7).
- **F28:** the actor with data block 1 as the record's layout; stage F's
  data-block functions run.
- **Unit tests only:** G1 to G3 (the panics), the `count` < 4 branches
  with a channel of 0 points.

## 10. Considered and rejected

- **`scalar_samples: [f32; 4]` beside `position`:** the fourth sample
  and `position.x` are one float in the original, written in that order
  and read by the holder (O3).
- **Two bit sets (cut keys, unwrap bits):** keys 72 to 79 write the
  unwrap byte in the original (O3); one array keeps that.
- **`bool` for `cut_jumped`, an enum for `flags`:** a reader hands the
  byte out (O1); `set_flags` stores any byte (O1, O2).
- **The channels as `Vec<Vec3>` with a stride, or the original's block of
  bytes:** D-20 and the interface: owned `Vec`s per channel.
- **`count` derived from a channel's length:** the record may hold no
  channel of a kind; `count` is read by every sample (one field, the
  constructor keeps the invariant).
- **`key_window` writing through `&mut progress`:** O6; nothing stops
  between the stores.
- **A `SplineFollower::new_in(world, actor)` method:** F28 needs the
  world (the actor's block), so it is a free function (R-object).

## 11. Open questions (ids Q)

Group-wide questions are written here and referenced by the other plans.

- **Q-4dL8-1 (against the interface, T20 and F15).** `_susplinet_entrypoint_19`
  is split by the interface into `TimedSpline::new` and
  `PathWorld::reset_timed_spline_branch`. A holder's oracle test then
  logs a stub the original does not call (the original calls `_19`, which
  calls `func_800DA524`). Options: (a) as the interface; (b) one world
  function `PathWorld::new_timed_spline(count, vector_channels,
  scalar_channels) -> TimedSpline` (as `new_zoombox`), the library's F25,
  and `reset_timed_spline_branch` goes. Recommended (b).
  **Answered (2026-11-18, P2-114):** (b): `PathWorld::new_timed_spline(count, vector_channels, scalar_channels) -> TimedSpline` (U2's F25); `reset_timed_spline_branch` goes (U2 §5, §10).
- **Q-4dL8-2 (against the interface, T19 and T20).** `_suspline_entrypoint_3`
  and `_susplinet_entrypoint_7` are listed with `vector_channel`
  ("entry point 3 copies one point out"). Every caller passes the record
  itself as the array, so both read a **sample** (+0x00 + 12 *
  channel), not a channel's point. Planned: `vector_sample(channel) ->
  Vec3` on both records, `vector_channel` for `_10` and `_14` only. L1
  (the node camera calls `_3` five times and `_7` twice) plans against
  `vector_sample`. Recommended: accept.
  **Answered (2026-11-18, P2-114):** accepted: `vector_sample(channel) -> Vec3` on both records, `vector_channel` for `_10` and `_14` only.
- **Q-4dL8-3 (names, Q-4d-10; the interface's methods).** Renamed by the
  owner: `SplineFollower::byte_8b` → `cut_jumped`, `crossed` → `passed`,
  `set_bit` → `set_cut_key` (the bit set marks cut keys), `new`'s
  `argument`, `current` → `path_channel`, `speed_channel`;
  `TimedSpline::set_bit` → `set_unwraps_channel`, `set_key_flags`'s
  `mask: i32` → `mask: KeyFlags` (every caller passes one of the three
  named flags as a literal: the node camera 1, 2, 4; the carts 2, 4).
  Added by R-up for wave 5 and L1: `SplineFollower::set_progress`,
  `advance_by`, `vector_sample`; `TimedSpline::length`, `set_time`,
  `cut_crossed`, `vector_sample`. Recommended: accept.
  **Answered (2026-11-18, P2-114):** accepted: the owner's renames (`cut_jumped`, `passed`, `set_cut_key`, …), `mask: KeyFlags` and the R-up additions.
  **Answered (2026-11-18, APPLY_DECISIONS #17):** the name is `set_cut_key` (this question's list; the catalog's `set_cut` is its short form).
- **Q-4dL8-5 (glitch candidates of U1 and U2).** G1 to G3 here, G1 to G4
  in U2: panic with a unique message and a DEVIATIONS row each
  (recommended, as Q-4b1-13 and Q-g3-31), or reproduce the writes into
  the neighbouring fields (G1 here would need the channel counts as
  bytes beside the bit set). Reachability: G1 needs a spline of 81 keys
  or more (the node camera's chains and the saucer's courses are ROM
  data; not walked for this plan), the others a holder that passes a
  value no caller found passes.
  **Answered (2026-11-18, P1-22):** panic with a unique message and a DEVIATIONS row marked as a glitch candidate for every row; G1 is shown not reached by the coordinator's walk (the longest chain 61), the rest as the G rows' domain notes say.
- **Q-4dL8-6 (narrowed domains, O5).** U1: at most four vector and four
  scalar channels; `path_channel` a vector channel and `speed_channel` a
  scalar channel of the record; key 0 to 79. U2: at most two vector and
  three scalar channels; unwrap bit 0 to 7; scalar sample 0 to 2. Where
  the arguments come from: every call of `_19` and `_20` (node camera
  twice, saucer once) and of susplinet's `_19` (node camera, both carts)
  passes literals; no table, script or function pointer reaches them;
  the keys are loop counters below `count`. Beyond, the original's block
  overlaps itself (U2: a third vector sample is the direction, a fourth
  scalar offset slot is the time). Recommended: accept, the
  specification generates inside the domain.
  **Answered (2026-11-18, P2-140):** accepted, with the origins stated above.

- **The mapping entry (`su/spline.c`), answered here:** the +0x7E bit set
  are the cut keys (N2); the copy +0x3C to +0x48 is `previous_position`
  (N7's neighbour, F26); the +0x87 bits are the unwrap bits (N3, as the
  `asm_review` says); `SplineFollower::sample` is F26. The `rust_notes`'
  `progress, speed, flags` fields are T1's.
- **Q-4dL8-26 (corrections to the mapping and the catalogue, for the
  mapping's owner).** Found while answering the 16 TU parts' entries:
  (a) the catalogue's `TimedSplineState` is U2's record and is renamed
  `TimedSpline` with U2's fields (`timed_spline.md` §4); (b) `gc/sectionskip.c`:
  ep0 **clears** the flag 0x6C9, and only for dialog 0xDAA (the entry says
  "set"; `map_exits.md` C5); (c) `gl/spline/funcs.c`: the `asm_review`
  note that the C passes the slot as the actor id no longer holds in
  dd255b2 (the C passes the id; `script.md` §11); (d) `gl/spline/Dll.c`:
  the scripts asset is chosen per level, not per map (`loader.md` §11);
  (e) `ch/floater.c` / the catalogue's `FloaterNodeFlags`: these are 4a
  g2's `CubePropFlags` bits 5 (`replaced`) and 4 (`enabled`), no new
  type (`floater.md` §4). Recommended: correct the entries; no plan waits
  on it.
  **Answered (2026-11-18, P2-173):** accepted; the corrections go to the mapping and the catalogue (part C's extra work).

## 12. Checks

- [x] The C of all 25 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and wraps filled (C6, C10).
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: none (the record is the holder's).
- [x] Flags and closed sets: `flags`, `cut_jumped` (O1); channels O5.
- [x] No `&mut` output (F20 returns its window; F7 returns the sample).
- [x] O9 case named (C10).
- [x] No duplicate type: grepped `Spline`, `KeyWindow`, `Follower` in
      `mapping/types.toml`, the crates and the 4a/4b/4d scratch crates
      (`PathFollower` is 4b's pooled follower, another record).
- [x] One representation per concept (`Vec3` for points and samples).
- [x] No function over 80 lines; F28 has seven parameters with the world.
- [x] Repeated blocks: F24 (`_14`, `_15`), F27.
- [x] No placeholder name.
- [x] No initialised data (the TU has none).
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms; questions with recommendations.
- [x] Declarations compile (`cargo check`, scratch crate).
- [ ] Not checked: the saucer's and the node camera's real counts in the
      ROM data (G1's reachability).
