## Findings: bt_core::math::scalar (from core2/1ECA640.c)

Ported: 22 of the 35 functions of the TU, as free functions in
`crates/bt-core/src/math/scalar.rs` (`func_800F0D50` to `func_800F1660`
except the deferred ones). The names are in the module and in the
specification `verification/specs/bt_core/math/scalar.toml`; every function
carries its `#[doc(alias)]`.

Status `ported`, compared in the MIPS runner (2026-11-04, decomp `dd255b2`
as pinned in the runner's build): every function against the original,
driven by the specification. 14,686 cases, 105 of them ending in the
original's float-to-int trap, without a mismatch. The TU entry in the
mapping is `in_progress`, because the TU's other functions are not ported
yet (porting guide §1, O-8).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800F0D50` | `clamp_f32` | 1,831 | 0 | 0 |
| `func_800F0D90` | `clamp_i32` | 843 | 0 | 0 |
| `func_800F0DC0` | `clamp_symmetric` | 644 | 0 | 0 |
| `func_800F0E00` | `max_f32` | 621 | 0 | 0 |
| `func_800F0E28` | `max_i32` | 525 | 0 | 0 |
| `func_800F0E44` | `wrap_angle_degrees` | 511 | 0 | 0 |
| `func_800F0E7C` | `wrap_angle_near` | 669 | 0 | 0 |
| `func_800F0EF0` | `unwrap_keyframe_angles` | 577 | 0 | 0 |
| `func_800F0F9C` | `fraction_of_period` | 542 | 51 | 0 |
| `func_800F10B4` | `remap_clamped` | 743 | 0 | 0 |
| `func_800F1198` | `remap` | 743 | 0 | 0 |
| `func_800F11E4` | `remap_unchecked` | 572 | 0 | 0 |
| `func_800F1214` | `lerp` | 564 | 0 | 0 |
| `func_800F1344` | `remap_clamped_mirrored` | 580 | 0 | 0 |
| `func_800F13C4` | `fmod` | 542 | 54 | 0 |
| `func_800F13F0` | `min_f32` | 621 | 0 | 0 |
| `func_800F1418` | `min_i32` | 525 | 0 | 0 |
| `func_800F14D4` | `min_f32_first_on_tie` | 621 | 0 | 0 |
| `func_800F14FC` | `smoothstep` | 564 | 0 | 0 |
| `func_800F15C4` | `pow_u32` | 604 | 0 | 0 |
| `func_800F15F8` | `approach` | 600 | 0 | 0 |
| `func_800F1660` | `is_magnitude_greater` | 644 | 0 | 0 |

Not ported, not in the specification:
- **Deferred** (`mapping/deferred.toml`, 12 functions in three entries):
  `func_800F0FC4`, `func_800F101C`,
  `func_800F1074`, `func_800F1274`, `func_800F12D4`, `func_800F130C`,
  `func_800F1434`, `func_800F1480`, `func_800F14AC` wait for the assembly
  trig helpers (`func_80013970`, `func_800138D0`, `func_8001395C`);
  `func_800F122C` waits for `func_800F2108`; `func_800F16AC` and
  `func_800F1738` wait for the angle difference `func_800F1DCC`.
- `func_800F1574` (the countdown) belongs to `bt_core::time`.

- **[D]** `func_800F1344`: declared `void` in the C, but the code ends with
  the call of `func_800F10B4` and leaves its result in the float result
  register, and every caller (`core2/1E76880.c`, `1EEC090.c`, `1EEEF00.c`,
  `overlays/ba/egg/aim.c`, `overlays/bs/climb.c`, `overlays/bs/sub.c`)
  declares it `f32` and uses the value. The port returns it; the runner
  compares the float result register and agrees.
- **[D]** `func_800F0D90`, `func_800F0E28`, `func_800F0E44`: K&R definitions
  without types (every parameter and the result are `int`). Ported as
  `i32`. `func_800F0E28` is also declared with other argument lists in two
  overlays: `overlays/su/coaster/fly.c` with four arguments (the call passes
  four, the last two unused), `overlays/su/coaster/hit.c` as `()`, with one
  call that passes an extra third argument. The extra arguments are
  ignored by the function. `overlays/bs/trexsmall.c` passes a float
  expression to the `s32` parameter, so the compiler inserts a
  float-to-int conversion at that call (it stops the game for values
  outside the `i32` range, R-4.5b); that cast belongs to the caller's port.
- **[D]** `func_800F0E44`: the `angle | 0` of the C is a no-op kept for the
  match; the port omits it.
- **[G, latent]** `func_800F15C4` (`pow_u32`): the exponent is shifted with
  `(s32) power >>= 1`, which the build compiles to a sign-extending `sra`
  (checked in the machine code of the build). An exponent with the top bit
  set stays negative, never reaches zero, and the function loops for ever.
  No caller exists in the game (search of the decomp at the pinned commit),
  so it is latent. The port panics for `power >= 2^31` instead of hanging;
  the specification's range stops below 2^31, so the runner never meets
  the endless loop. Unreachable as long as there is no caller.
- **[G, latent]** `func_800F13C4` (`fmod`) and `func_800F0F9C`: a divisor of
  zero, or a quotient at or beyond 2^31 in magnitude, makes the
  float-to-int conversion stop the game (R-4.5b). The callers pass positive
  constants (1.0, 90.0, 360.0 and the like) and periods from game data
  (`core2/1E95650.c`: an emitter period; `overlays/ch/laundry.c`: a count
  from `func_800AF5A0`; `overlays/ml/wave.c`: a wave field;
  `overlays/su/egg.c`: an animation frame count). Whether game data can make
  one of these zero is **unknown**. The port panics where the original
  stops; the runner compares the 105 traps.
- **[G, latent]** `func_800F11E4` (`remap_unchecked`): no zero-range check.
  A zero-width input range divides by zero: the console stops on `0/0`
  (invalid operation) or returns an infinity, and the output then is
  infinite or stops on `inf * 0`. The callers pass `sp34 * 0.5f` against an
  unnamed `f2` (`overlays/ch/dodgemcontrol.c`) and the constants 0 and 87
  (`overlays/ch/stonedartgunhead.c`); the first could coincide. Reachability
  **unknown**.
- **[G, latent]** `func_800F0E7C` and `func_800F0EF0`: the loops add or
  subtract 360 once per turn, so an angle of very large magnitude takes very
  long, and beyond roughly 2^33 degrees (where adding 360 no longer changes
  the float) the loops never end. The callers pass expression angles and
  spline keyframes; none was seen to pass angles of such size.
  `func_800F0E44` likewise takes one step per 360 degrees; its only caller
  passes 16-bit values. Latent.
- **[G, unknown]** `func_800F0EF0`: the array length is not checked; a
  `count` larger than the array reads and writes past it. The callers pass
  the real keyframe count of their spline or a constant (4, 10) for a
  matching array. The port panics on an out-of-range index.
- **[Q] B-10, `func_800F0F9C`, `func_800F13C4`, `func_800F14FC`,
  `func_800F15F8`, `func_800F1214`:** with an operand just above the
  smallest normal float, an intermediate result is subnormal. The console
  flushes it to zero; the host keeps it (and in `fmod` the Rust truncation
  then traps on the subnormal quotient where the original continues). In
  `smoothstep` a flushed zero edge range divides by zero where the host
  does not. The default B-10 values found these in the first run (before
  switching them off: 68 of 656 cases for `func_800F0F9C`, 60 of 656 for
  `func_800F13C4`, 14 of 1,500 for `func_800F14FC`, 64 of 1,710 for
  `func_800F15F8`, 72 of 1,500 for `func_800F1214`). Judged **unreachable**
  through the callers, which pass timers, phases, angles, stick positions,
  speeds times the frame time and constants; none is a value that decays
  towards 1e-38. The specification switches the values off with `b10 = ...`
  and the reason. `func_800F14FC` has no caller at all.
- **[Q] B-10, `func_800F10B4`, `func_800F1198`, `func_800F11E4`,
  `func_800F1344`:** the same effect: a flushed difference, quotient or
  product, and a flushed range of width zero, where the console divides by
  zero (and stops on `0/0`) and the host does not. Without the switch the
  default values give 8,346 of 59,549 cases for `func_800F10B4`, 13,457 of
  59,549 for `func_800F1198`, 13,448 of 41,972 for `func_800F11E4` and 8,610
  of 45,556 for `func_800F1344`; with the values switched off all of them
  agree, which shows that the B-10 values alone cause every mismatch.
  **Reachability is open**: `func_800F10B4` has more than 200 callers, I did
  not trace them all, and a damped value that decays towards zero (for
  example a speed passed in with `in_min = 0`) could reach the range in
  principle. The reason in the specification says so. **Decided by the
  author (2026-11-04):** accepted as a deviation for now
  (`docs/DEVIATIONS.md` §5), with the tendency to emulate the console's flush
  in these functions, or to decide B-10 globally, as soon as a module shows
  a reachable case.
- **[Q] B-10, `func_800F15C4`:** the same effect without the B-10 values:
  base 0.5 with the exponent 127 (and any base below 1 with a large
  exponent) passes through the subnormal range, which the console flushes
  (first run: 2 of 682 cases). The specification therefore draws random
  bases of at least 1 in magnitude (zero, negative bases and bases above 1
  remain as special values, which do not underflow). No caller exists.
- **[E]** Verification kind `pure` confirmed (R-6.5), and
  `verification_source = "auto"` removed from the mapping entry. Reason: the
  TU has no globals
  and none of the 22 functions reads or writes memory other than through its
  arguments (the array of `func_800F0EF0` is an argument). The specification
  says `pure` and has no state words.
- **[Q]** `func_800F14D4` (second float minimum, `<=`), `func_800F14FC`
  (smoothstep) and `func_800F15C4` (power by squaring) have no caller
  anywhere in the decomp at the pinned commit. They are ported and
  compared, but the specification's ranges for them are guesses from the
  function bodies, not from callers. Kept, ported and verified like the
  others, with "No caller in the game" in their doc comments (porting guide
  §6.6).
- **[A]** NaN, infinities and subnormals are outside the blueprint. The
  Rust functions do not trap on an invalid operation (`0 * inf`, `0 / 0`,
  `inf - inf`) where the console does; this can only matter in
  `remap_unchecked` (see the [G] above), whose specification keeps the
  special values of the input and output bounds disjoint on purpose so
  that the runner never reaches an invalid operation there. Check: the
  runner reports a mismatch if a case does.
- **[A]** Nothing outside the TU reads memory the 22 functions touch, since
  they touch none besides their arguments; the specification has no state
  words and compares all return values and the one array bit for bit.
- **[E]** `clamp_f32`, `min_f32`, `max_f32` are written as the original
  compares. `f32::clamp` panics for a reversed range, which the original
  accepts (the lower bound wins); `f32::min` and `f32::max` return the other
  operand than the original for `-0.0` and `0.0`. The comparison order
  (`b < a` for the maximum, `a < b` for the minimum) is checked with
  signed zeros by the unit tests and by the runner.
- **[E]** `func_800F14D4` is not merged with `func_800F13F0`: the
  comparison is `<=` instead of `<`, so the two return different operands
  for `-0.0` and `0.0` (checked by the runner). `func_800F1198`,
  `func_800F10B4` and `func_800F11E4` are three functions: clamped, only
  checked, and neither. The two branches of `func_800F10B4` compute the same
  expression and are written once.
- **[E]** `func_800F0EF0` (`unwrap_keyframe_angles`) takes `count: i32` and a
  slice instead of a pointer. `count * 3 - 3` is computed with wrapping
  32-bit arithmetic like the original, and a non-positive result runs no
  iteration. The do-while loops after an `if` of the same condition are
  `while` loops.
- **[E]** `func_800F1660` returns `bool` (the original returns `s32` 0 or 1),
  as in the RNG port.
- **[E]** `func_800F15C4`: the shift is on `u32` in Rust (`>>= 1` is
  logical). It differs from the original's arithmetic shift only for
  `power >= 2^31`, which panics before the loop (see the [G] above).
- **[E]** The float-to-int cast in `fmod` is `truncate_to_i32` (`as i32` in
  range, panics where the console stops). The conversion back,
  `(f32)(s32)`, is `as f32`, which rounds to nearest like `cvt.s.w`.
- **Choices to check in the review:** the module is the file
  `math/scalar.rs` of the module `bt_core::math` (the mapping's target is
  `bt_core::math`, so no mapping change was needed); the names are mine
  (`clamp_f32` and `clamp_i32` rather than `mlClamp`, which the header
  comment gives for `func_800F0D50`); `fraction_of_period` and `fmod` keep
  the dependency on each other as in the original; the specification
  confirms `callees = "tu"` (`func_800F15F8` runs `func_800F13F0` and
  `func_800F0E00`, `func_800F0F9C` runs `func_800F13C4`, all for real).
- **Runner notes (not findings):** the default B-10 values multiply for the
  five-input functions (nine values per input, three of mine and six B-10
  values, gave about 60,000 cases per function and a first full run of
  more than 15 minutes), so the specification keeps the special-value lists
  of those short; with the B-10 values off for them the whole oracle test
  runs in about 18 seconds.
