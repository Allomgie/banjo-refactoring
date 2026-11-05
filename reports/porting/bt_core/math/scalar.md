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
- **Deferred** (`mapping/deferred.toml`, 12 functions in three entries at
  the first port, 11 in two after the second section below):
  `func_800F0FC4`, `func_800F101C`,
  `func_800F1074`, `func_800F1274`, `func_800F12D4`, `func_800F130C`,
  `func_800F1434`, `func_800F1480`, `func_800F14AC` wait for the assembly
  trig helpers (`func_80013970`, `func_800138D0`, `func_8001395C`);
  `func_800F122C` waited for `func_800F2108` and is ported in the second
  section below; `func_800F16AC` and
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

---

## Findings: bt_core::math::scalar, part 2 (assembly unit core2/1ECB9F0, and func_800F122C of core2/1ECA640.c)

Ported: the seven functions of the hand-written assembly unit `core2/1ECB9F0`
(`non_c`, kind `hasm`, target `bt_core::math`), from the assembly, which was
read instruction by instruction (nothing of it is in the repository), and
`func_800F122C`, which waited for the first of them. They are in
`crates/bt-core/src/math/scalar.rs`; the module doc and the specification
`verification/specs/bt_core/math/scalar.toml` say so. Placed in `scalar` and not
in `float` because the unit is the scalar helper set of the same mapping target
(`bt_core::math`), its callers are the callers of this module, and `float` holds
only the float-to-int conversion.

| Original | Rust | What it does | Callers |
|---|---|---|---|
| `mlAbsF` | `abs_f32` | absolute value (one `abs.s`) | more than 250 |
| `func_800F2108` | `sign_or_zero` | `+1.0` or `-1.0` by the sign bit, `+0.0` for zero of either sign; bit work, no FPU arithmetic | `overlays/bs/firstp.c`, `func_800F122C` |
| `func_800F212C` | `smaller_magnitude` | `a` if `abs(a) < abs(b)`, else `b` (limits a step to the distance left) | `core2/yaw.c`, `1E75710.c`, `1EE9AB0.c`, `bs/firstp.c` |
| `func_800F214C` | `zero_if_small` | `0.0` if `abs(value) < threshold`, else `value` | `core2/1E9E480.c`, `ba/invisible.c` |
| `func_800F2168` | `zero_small_components` | zeroes the components of a three-float vector below a threshold | `core2/baphysics.c`, `ba/move/spline.c` |
| `func_800F219C` | `is_nan_f32` | NaN test on the bits | none |
| `func_800F21C4` | `classify_f32` | ten-way classification by the bits, returns `FloatClass` | `overlays/gz/reg.c` |
| `func_800F122C` (`1ECA640.c`) | `lerp_mirrored` | `sign(t) * ((max - min) * abs(t) + min)` | `overlays/bs/firstp.c` (four) |

Compared in the MIPS runner (decomp `dd255b2`): the specification now has 30
functions (the 22 of the first port, the 7 of the unit and `lerp_mirrored`),
19,285 cases in all, 105 of them traps (the old float-to-int ones; none of the
new functions traps in its ranges), 0 mismatches. `callees = "tu"`: the
assembly functions run in their own TU and call nothing; `func_800F122C` runs
`func_800F2108` for real (`allow`). The three bit helpers also run in two more
tests of the oracle test file: a 30,000-case random sweep each (the 500 random
cases meet only about two NaNs) and 14,848 boundary patterns (every exponent,
every single mantissa bit, empty and full mantissa, both signs) called directly
in the runner and compared bit for bit with the Rust functions.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `mlAbsF` | `abs_f32` | 514 | 0 | 0 |
| `func_800F2108` | `sign_or_zero` | 512 (+30,012 sweep, +14,848 patterns) | 0 | 0 |
| `func_800F212C` | `smaller_magnitude` | 696 | 0 | 0 |
| `func_800F214C` | `zero_if_small` | 692 | 0 | 0 |
| `func_800F2168` | `zero_small_components` | 591 | 0 | 0 |
| `func_800F219C` | `is_nan_f32` | 510 (+30,010 sweep, +14,848 patterns) | 0 | 0 |
| `func_800F21C4` | `classify_f32` | 512 (+30,012 sweep, +14,848 patterns) | 0 | 0 |
| `func_800F122C` | `lerp_mirrored` | 572 | 0 | 0 |

The TU entry `core2/1ECA640.c` stays `in_progress` (eleven functions are still
deferred). `check_mapping.py deferred` reports `func_800F122C` as "ported,
remove the entry" until the fragment `integration/deferred.toml` is applied.

**Mutation check** (73 single changes to the new code: every comparison
(`<`, `<=`, `>`, `==`, `!=`), every operand and sign, order of operands and
branches, `abs` removed or added, `signum` for the sign function, each constant
and mask, each loop bound of the vector, and each arm of the classification; the
script is `workers/w1/scripts/mutate.py`, not part of the repository). Each was
run against the whole oracle test file. 70 were caught, each by the entry of
the changed function itself (several also by `lerp_mirrored`, which calls the
sign function, and by the sweeps); 3 survived; none failed to build. The three
survivors are equivalent:
- `sign_or_zero`: `bits << 1 == 0` instead of `bits == sign` (a pattern equals
  its sign bit exactly when the other 31 bits are zero);
- `zero_small_components`: iterating the three components in reverse (they are
  independent);
- `is_nan_f32`: `bits & !SIGN_BIT > EXPONENT_MASK` instead of "exponent all
  ones and mantissa not zero" (the same set of bit patterns).

The first run had one more survivor that was a gap and is closed:
`lerp_mirrored` with `t.abs()` instead of `t * sign`. The two differ only for
`t = -0.0` with `min = -0.0` (the sign of a zero result), so `-0.0` is now a
special value of `min`. A second gap was seen before the run: the specification
cannot express a NaN with a given payload (a TOML NaN always has the top
mantissa bit set), and the random cases meet the NaN with only the lowest
mantissa bit set about once in 2^23 NaNs, so a mask that drops that bit would
survive; the boundary-pattern test closes it (those mutants are caught there).

### Findings

- **[D]** `func_800F122C`: the C calls `func_800F2108()` without an argument.
  It works because `$f12` still holds the first argument when the call is made
  (the assembly of the callee reads `$f12`; the callers in
  `overlays/bs/firstp.c` declare it with one `f32`). The local that takes the
  result is called `rnd`, and the mapping note says "assumed random 0..1"; the
  callee is the sign function (`+1.0`/`-1.0`, `0.0` for zero), not a random
  number. The port passes the argument explicitly (porting guide §6.5). The
  formula that the mapping called odd was checked against the machine code of
  `func_800F122C` in the build, and the C matches it: sign of `t`, `abs(t)` as
  `t * sign`, then `sign * ((max - min) * abs(t) + min)`, in that order of
  operations. It is the odd extension of `lerp`, used with `min = 0` to map a
  stick position in `-1..1` onto `-limit..limit`. Rows for `DECOMP_NOTES.md`
  and the mapping notes are in the fragments.
- **[D]** `include/core2/1ECB9F0.h` declares two of the seven functions; the
  callers declare the others with local `extern`s of differing shape
  (`func_800F2108` with an `f32` argument in `firstp.c`, none in
  `1ECA640.c`; `func_800F2168` as `void`). The mapping evidence put
  `func_800F2108` into core1 with the trig and random primitives; it is in
  `core2/1ECB9F0`.
- **[D]** `overlays/gz/reg.c` prints `func_800F21C4`'s code 0 as `S.NaN` and 1
  as `Q.NaN`. The codes follow the MIPS NaN encoding: a NaN with the top
  mantissa bit **set** is signaling (code 0) and one with it clear is quiet
  (code 1), the reverse of IEEE 754-2008. I first read it the other way round;
  the oracle caught it (1,328 of 30,012 cases in the first sweep). The
  `FloatClass` enum documents the MIPS meaning. The wording "quiet bit clear"
  for the VR4300's own NaN in `docs/VERIFICATION.md` §3 is the same fact seen
  from the IEEE side.
- **[A]** NaN and subnormal operands (B-7): `abs_f32`, `smaller_magnitude`,
  `zero_if_small` and `zero_small_components` compute with the FPU (`abs.s`,
  `c.lt.s`), and the console stops the game for a NaN or a subnormal operand;
  the Rust functions return a value there. Checked in the runner by a
  temporary probe (not kept): with NaN and `1e-45` among the special values the
  runner ends the original with a floating-point trap and the Rust side returns
  a value, 8 of 516 cases for `mlAbsF`, 46 of 724 for `func_800F212C`, 20 of
  724 for `func_800F214C` and 31 of 617 for `func_800F2168`. The runner thus
  models the console's trap for these instructions, and the compared ranges
  stay clear of them. Unreachable in a running game: NaN and subnormals do not
  arise from arithmetic, and the inputs of the callers are arithmetic results
  and constants. Infinities, which do arise from an overflow without a trap,
  are among the special values and agree. `-0.0` agrees everywhere: `abs`
  clears the sign bit, and `smaller_magnitude` and `zero_if_small` return the
  operand as it is. `f32::abs` equals `abs.s` for every non-NaN operand.
- **[A]** The three bit helpers use no FPU instruction and agree for every bit
  pattern, NaNs and subnormals included (they are total). `func_800F2108` is
  not `f32::signum` (which gives `1.0` for `+0.0` and `-1.0` for `-0.0`): it
  gives `+0.0` for both zeros, and `+/-1.0` for a NaN, an infinity or a
  subnormal by the sign bit. Verified for all of those.
- **[E]** `func_800F219C` returns `bool` (the original returns `s32` 0 or 1) and
  `func_800F21C4` returns the enum `FloatClass`, whose discriminants are the
  original's codes; the adapter compares them as `i32`. `func_800F2168` takes
  `&mut [f32; 3]` (the original a pointer to three floats; there is no `Vec3`
  type in the Rust tree yet, and the callers pass the velocity vector of the
  player's physics). It returns nothing in the original too (the callers
  declare it `void`).
- **[E]** `sign_or_zero`, `is_nan_f32` (`f32::is_nan` would be equal) and
  `classify_f32` are written on the bits like the original, so that the
  mutation check and the boundary patterns can tell the masks apart.
- **[Q]** B-10, `func_800F122C`: with `min` or `max` just above the smallest
  normal float, `(max - min) * abs(t)` or the sum with `min` is subnormal and
  the console flushes it; 92 of 1,472 cases in the first run (all with such an
  operand: with the B-10 values off, 0 of 572). The callers pass `0.0`, `5.0`
  or a configured minimum as `min` and a configured limit as `max`; none
  decays, so judged unreachable. Switched off in the specification with the
  reason (`b10 = ...`); a proposed row for `DEVIATIONS.md` §5 is in the
  fragment `deviations.md`; the author decides, as for the other B-10 cases of
  the module. The other six functions have no divergence with the B-10 values
  on (an `abs`, a comparison or a bit operation produces no subnormal).
- **[Q]** `func_800F219C` (`is_nan_f32`) has no caller in the game (search of
  the decomp at `dd255b2`). Ported and verified like the others, with "No
  caller in the game" in its doc comment (porting guide §6.6). The other six
  have callers.
- **[Q]** The result of `func_800F122C` is zero for `t = 0` of either sign
  whatever `min` is (the sign function gives zero), a jump of `min` against
  the neighbouring values for `min != 0`. The callers use `min = 0` (stick
  mappings) or `5.0` (one call in `firstp.c`). Kept as in the original and
  said in the doc comment; whether the `5.0` caller means the jump is for its
  port to decide.
- **[Q]** `FloatClass` is a new type, but it models a return code and not
  original data, so I made no `types.toml` entry (R-5.4); the reviewer may want
  one. No `types.toml` fragment is written.

### Runner notes

- The oracle test file now has three tests. The two new ones use the runner's
  public API only (`check` with a larger `cases` for the sweep, `Machine::call`
  for the boundary patterns); `runner/` is unchanged.
- Specification special values are floats (a TOML NaN has the top mantissa bit
  set) and `cases` is per file, so a bit-level function needs a test of its
  own for the NaNs of the other kind.

