## Findings: bt_core::math::angle (from core2/1ECB0F0.c), and func_800F16AC and func_800F1738 of core2/1ECA640.c

Ported: 17 of the 20 functions of `core2/1ECB0F0.c` (`ml_angles`) as free
functions in `crates/bt-core/src/math/angle.rs`, in the order of the original,
and the two functions of `core2/1ECA640.c` that waited for the angle
difference `func_800F1DCC`, in `crates/bt-core/src/math/scalar.rs`
(`blend_angles`, `clamp_angle_to_arc`). Every item carries its
`#[doc(alias)]`. The specifications are
`verification/specs/bt_core/math/angle.toml` (new) and `scalar.toml` (two
entries added); the adapters and the oracle tests are `port_tests/src/angle.rs`
with `tests/angle.rs`, and the extended `src/scalar.rs` with `tests/scalar.rs`.

Status `ported`, compared in the MIPS runner (2026-11-05, decomp `dd255b2` as
pinned in the runner's build): the 17 functions of the angle module and the two
of `scalar` each against the original, driven by the specification, without a
mismatch. The angle test runs 15,031 cases, 1,383 of them ending in the
original's float-to-int trap, and 41 explicit boundary cases; the scalar test
now runs 25,788 cases, 511 traps (the two new entries add 1,840 cases and 144
traps). Both TU entries stay `in_progress`:

- `core2/1ECB0F0.c`: three functions call the vector library `ml_vec3`
  (`core2/1EC8070.c`), which is not ported. They are in
  `mapping/deferred.toml` (fragment `integration/deferred.toml`):
  `func_800F1B78` (needs `func_800EFD24`, the clear), `func_800F1C98`
  (`func_800EEF94`, the length, and `func_800EE97C`, the cross product) and
  `func_800F1E6C` (`func_800EFB24`, the difference of two vectors). The brief
  asks for `verified` if all 20 functions are compared; 17 are, so the entry
  is `in_progress` (decision to check below).
- `core2/1ECA640.c`: `func_800F1574` belongs to `bt_core::time`.

The fragment also removes the deferred entry of `func_800F16AC` and
`func_800F1738` (exactly these two functions of `core2/1ECA640.c`).

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800F1800` | `abs_arcsin_degrees` | `abs(arcsin(value))` in degrees; only `func_800F1988` calls it |
| `func_800F1828` | `pitch_between_points` | pitch from one point to another |
| `func_800F1884` | `pitch_of_vector` | pitch of a vector; `None` for a zero XZ length |
| `func_800F18FC` | `pitch_and_yaw_between_points` | writes pitch and yaw into a rotation triple |
| `func_800F1988` | `yaw_and_tilt_of_vector` | yaw of a vector and the arcsine of its XZ length; `None` below 0.01 |
| `func_800F1A88` | `pitch_and_yaw_of_vector` | writes pitch and yaw of a vector into a rotation triple |
| `func_800F1AFC` | `rotation_of_vector` | the same, and the roll set to 0 (no caller) |
| `func_800F1CF0` | `xz_sine_between` | signed sine of the angle between two vectors in the XZ plane |
| `func_800F1DCC` | `signed_angle_difference` | `to - from` wrapped into `[-180, 180)` |
| `func_800F1DF4` | `yaw_between_points` | yaw from one point to another |
| `func_800F1E28` | `yaw_between_points_i16` | the same for 16-bit points (no caller) |
| `func_800F1EA4` | `yaw_of_xz_vector` | yaw of a vector; `None` for a zero XZ part |
| `func_800F1F0C` | `yaw_offset_to_point` | signed angle from a reference yaw to the yaw towards a point |
| `func_800F1F38` | `turn_towards` | turn an angle towards a target by at most a step |
| `func_800F1FF0` | `turn_towards_damped` | turn by a fraction of the difference, capped, with a dead zone |
| `func_800F2094` | `angle_difference_magnitude` | `abs(signed_angle_difference)` |
| `func_800F20BC` | `is_angle_within` | the magnitude is below a tolerance |
| `func_800F16AC` | `scalar::blend_angles` | three angles moved by a fraction towards three others |
| `func_800F1738` | `scalar::clamp_angle_to_arc` | clamp an angle to the arc between two angles |

### Verification

The unit has no state and no ROM words. The code outside the TU runs for real
on both sides (R-7.4), named per function in `allow`: the trig helpers
`func_80013AAC`, `func_80013ABC` (the shared arcsine), `func_80013B70` (holds
the label `func_80013B7C`), `func_80013728` and `func_800136D0` (holds the label
`func_800136E4`), `mlAbsF` and libultra's `sqrtf`. The sine table and the
arcsine index are ROM content (D-18): the oracle test installs them from the
build before the first case, as the tests of `trig` and `scalar` do. The kind
`pure` is confirmed (no global state; every function works through its
arguments) and `verification_source` is removed in the mapping fragment.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800F1800` | `abs_arcsin_degrees` | 544 | 15 | 0 |
| `func_800F1828` | `pitch_between_points` | 581 | 0 | 0 |
| `func_800F1884` | `pitch_of_vector` | 516 | 0 | 0 |
| `func_800F18FC` | `pitch_and_yaw_between_points` | 662 | 20 | 0 |
| `func_800F1988` | `yaw_and_tilt_of_vector` | 1,652 (+20 explicit) | 0 | 0 |
| `func_800F1A88` | `pitch_and_yaw_of_vector` | 516 | 6 | 0 |
| `func_800F1AFC` | `rotation_of_vector` | 516 | 4 | 0 |
| `func_800F1CF0` | `xz_sine_between` | 600 (+21 explicit) | 0 | 0 |
| `func_800F1DCC` | `signed_angle_difference` | 789 | 96 | 0 |
| `func_800F1DF4` | `yaw_between_points` | 581 | 10 | 0 |
| `func_800F1E28` | `yaw_between_points_i16` | 549 | 0 | 0 |
| `func_800F1EA4` | `yaw_of_xz_vector` | 516 | 4 | 0 |
| `func_800F1F0C` | `yaw_offset_to_point` | 1,067 | 70 | 0 |
| `func_800F1F38` | `turn_towards` | 948 | 146 | 0 |
| `func_800F1FF0` | `turn_towards_damped` | 3,636 | 859 | 0 |
| `func_800F2094` | `angle_difference_magnitude` | 564 | 39 | 0 |
| `func_800F20BC` | `is_angle_within` | 794 | 114 | 0 |
| `func_800F16AC` | `scalar::blend_angles` | 892 | 0 | 0 |
| `func_800F1738` | `scalar::clamp_angle_to_arc` | 948 | 144 | 0 |

**Traps.** The traps are the original's float-to-int stop in the trig helpers
(an angle whose number of turns leaves the `i32` range, from the special values
1e12 and -1e12) and in the arcsine (an argument of 8,192 or more, for
`func_800F1800`, and the infinite argument that two components of 1e-30 make by
underflowing the squared length). The Rust functions panic there and the runner
compares the kind and the address of the trap, and the arrays after it. The
functions that write a rotation triple (`func_800F18FC`, `func_800F1A88`,
`func_800F1AFC`) are compared after a trap too: the yaw is stored first, and a
mutation that stores the pitch first is caught only because a trap case exists
(see the mutation check).

**The combinations of special values** run only if every input has a non-empty
list of special values (a gap of the harness: with one empty list the whole
pass is skipped). The output arrays (`out_pitch`, `out_mag`, `out_yaw`,
`angles`, `out`) have the specials 0.0 and 45.0 for that reason. A first run
had left them empty, and the mutation check found the consequence: three
changes survived that the combinations catch (see the mutation check).

**Explicit boundary cases.** Random draws do not reach two kinds of case, so
`tests/angle.rs` holds explicit ones, run through both sides with the
harness's own functions (`run_original`, `run_candidate`):
- `func_800F1CF0`: the product of the lengths exactly at the threshold 1e-6
  (a length 1 against exactly 1e-6, and the neighbours), at 5e-7 and 5e-6 on
  both sides of it, and perpendicular vectors in both signs, built by a search
  over `f32` arithmetic so that the cross product comes out larger than the
  product of the lengths by rounding (the clamp of the quotient to -1..1);
- `func_800F1988`: an XZ length of exactly 0.01 and its neighbours (the
  threshold) in all four sign combinations, and the axes (x or z zero), where
  the quarter turns come from the arcsine of exactly 1.

**The B-10 values** (just above the smallest normal float) are on by default
and switched off, each with a reason in the specification, for 14 of the 17
functions: the three that do not need it are `func_800F1800`,
`func_800F1988` and `func_800F1E28` (0 of 544, 1,652 and 549 cases differ with
them on). With the switches removed the cases that differ are counted by the
test `the_b10_values_alone_explain_the_differences`, which also checks that
every differing case holds such a value among its inputs (so the B-10 values
alone cause every difference, not a hidden bug):

| Function | Differ / cases with B-10 values on |
|---|---:|
| `func_800F1828` | 14 / 725 |
| `func_800F1884` | 54 / 612 |
| `func_800F18FC` | 79 / 2,300 |
| `func_800F1A88` | 67 / 612 |
| `func_800F1AFC` | 60 / 612 |
| `func_800F1CF0` | 10 / 756 |
| `func_800F1DCC` | 56 / 1,029 |
| `func_800F1DF4` | 13 / 725 |
| `func_800F1EA4` | 20 / 612 |
| `func_800F1F0C` | 208 / 3,425 |
| `func_800F1F38` | 726 / 2,460 |
| `func_800F1FF0` | 22,033 / 58,467 |
| `func_800F2094` | 63 / 696 |
| `func_800F20BC` | 495 / 2,021 |
| `func_800F16AC` (`scalar`) | 3,242 / 9,964 |
| `func_800F1738` (`scalar`) | 1,052 / 3,048 |

The mechanisms are the ones already listed for `trig` in `DEVIATIONS.md` §5
(a product with 1/360 inside the angle wrap that is subnormal, where the
console flushes it and the port's truncation panics; the arcsine flushed to
-0.0 in the angle of a vector) plus the functions' own differences and
products of two near-minimum values. A typical case: `func_800F1DCC` with
`to` = 1.1754944e-38 and `from` = 0 returns 1.1754944e-38 on the console
(the product with 1/360 is flushed, the remainder is `to`), where the port
panics. `func_800F1828` with `from` = 1.47e-38 in all three components and `to`
= 1.18e-38 in all three gets flushed zero differences on the console, hence
the pitch 0, where the port sees the subnormal differences and returns another
angle. The
reachability and the rows for `DEVIATIONS.md` §5 are in the fragment
`deviations_sec5.md`; the author decides, as for the other B-10 cases.

### Mutation check

254 single changes to the 17 functions of `angle` and the two of `scalar`
(`workers/w1/scripts/mutate.py`, not part of the repository). Each change is
built and run against the oracle tests of its module; a change is caught if
one of them fails. The changes cover:
- every comparison, with its neighbours (`<` for `<=`, `>`, `>=`, `==` for
  `!=`) and every threshold with a smaller and a larger value (0.01, 1e-6);
- every constant (180, 360, 90, 270, the 0.01 and 1e-6 thresholds, the zero
  results `0.0` against `-0.0` and `1.0`);
- every sign and operand order: each difference of two points reversed, summed,
  taken from the wrong index (x, y, z), `atan2` and `atan2_with_hypot` with the
  arguments swapped or negated, `to - from` reversed, `current + step`
  against `current - step` and `target + step`;
- every index of a vector and of a rotation triple (`PITCH`, `YAW`, `ROLL`),
  each store moved to another slot, an extra store, a store left out, and the
  two stores of the three rotation functions in the other order;
- the length formulas (a component replaced by the height, a minus for the
  plus, the square root left out, the product of the lengths as a sum);
- the clamps and branches: the signed and the unsigned wrap, the absolute value
  left out, every branch of `turn_towards`, `turn_towards_damped`,
  `clamp_angle_to_arc` replaced by its neighbour or swapped, the cap with the
  wrong sign, the return of the unwrapped target against the wrapped one, the
  `None` branches against `Some(0.0)`, the fields of `YawAndTilt` swapped;
- in `blend_angles`: plus for minus, the factor left out, divided by,
  `1 - factor`, the two arrays swapped, a component skipped.

**Result: 241 caught, 13 survive, 0 did not build in the final run.**
235 are caught by the oracle test of the specification alone. 6 more are caught
by the explicit boundary cases (`xz_sine_between`: the thresholds `<=`, 1e-5,
1e-7, the absolute value of the cross product left out, the clamp left out, the
division by the product instead of the clamped maximum). The 13 that survive
are equivalent changes (the same value for every input of the range):

| Function | Change | Why it is equivalent |
|---|---|---|
| `pitch_between_points` (2) | `dx` or `dz` reversed | only used squared |
| `pitch_of_vector` | `<= 0.0` for `== 0.0` | a square root is never negative |
| `pitch_and_yaw_between_points` | `atan2_degrees(dx, dz)` for the version with `dist` | `atan2_degrees` forms the same length, `dz*dz + dx*dx` against `dx*dx + dz*dz` (addition commutes) |
| `yaw_and_tilt_of_vector` | `abs` by another route | the same function |
| `yaw_and_tilt_of_vector` | `z <= 0` for `z < 0` | at `z = 0` the yaw is `abs(arcsin(+-1)) = 90` and `180 - 90 = 90` (the arcsine table gives exactly 90: the explicit cases with `z = 0` pass either way) |
| `xz_sine_between` | `<=` in the maximum | equal values |
| `signed_angle_difference` | `1.0 * to - from` | the form of the C; exact |
| `turn_towards` | `delta <= max_step` | equal values; differs only for a `max_step` of -0.0, which the range excludes |
| `turn_towards_damped` | `step <= 0.0` in the cap | a step of 0 is below any dead zone or cap of 0 or more |
| `angle_difference_magnitude` (2) | arguments swapped; `+ 0.0` | the magnitude of the difference is symmetric (180 and -180 both give 180) |
| `blend_angles` | the initial value of the array | all three slots are overwritten |

A first run (before the repairs below) had 22 survivors and one change that did
not build (a label's missing import, a typo in my mutation list, corrected). 13
were equivalent, and **nine were real gaps in the tests**, now closed:
- the order of the two stores in `func_800F18FC` and `func_800F1A88`, and the
  `None` branch of `func_800F1EA4`: the specification's combinations of special
  values did not run, because the output arrays had no special values (see
  "Verification"); with specials for them they do, and the combinations include
  the trap cases (two components of 1e-30) that show the order of the stores
  and the zero vector;
- six changes in `xz_sine_between` (the thresholds, the absolute value and the
  clamp), closed by the explicit boundary cases.

Nothing is left to close.

### Findings

- **[D]** `func_800F1DCC`, `func_800F1E28`, `func_800F1F0C`: declared `f32`,
  `void` and `void`, but none has a `return`; each ends with a call
  (`func_80013728`, `func_80013B7C`, `func_800F1DCC`) whose float result stays
  in `$f0`, and the users take it from there. All callers of `func_800F1DCC`
  use it as the wrapped angle difference, both callers of `func_800F1F0C` as an
  `f32`; `func_800F1E28` has no caller. The runner compares the float result
  register and agrees. The mapping's note that `func_800F1E28` "discards its
  atan2" is therefore wrong; the fragment corrects it.
- **[D]** `func_800F1988`: the output called `out_mag` is not a magnitude. It
  is `abs(arcsin(XZ length))` in degrees, a function of the length; for a unit
  surface normal it is the angle between the normal and the Y axis (the caller
  `overlays/bs/drone/slide.c` names it `slope_angle`, the others store it as a
  rotation component). The port calls it `tilt`.
- **[D]** `func_800F1884`, `func_800F1E28`: `u8 *` parameters that are an `f32`
  vector (offsets 0, 4, 8) and an `s16` point (x at 0, z at 4). The
  specification uses the real types, `f32[3]` and `i16[3]`.
- **[D]** `func_800F1F0C`: the two points are declared `s32` and passed on as
  `f32 *` to `func_800F1DF4`; the callers pass actor and player positions.
- **[D]** `func_800F1CF0`: the chain `denom = (prod = abs_cross)` and the second
  assignment `denom = prod` exist for the match (the comment says so). The value
  is the larger of `prod` and `abs_cross`, so the quotient is clamped to -1..1
  against rounding; the port writes the maximum.
- **[G, unknown]** `func_800F1988`: the arcsine of the XZ length is taken
  without a check against 1 and goes into the arcsine table of
  `func_80013ABC`; a vector with an XZ length above 1.0000038 gets a wrong
  tilt, and above about 1.0000076 the original reads past the index table.
  Six of the seven callers pass surface normals (the length exceeds 1 by a few
  ulps at most); `overlays/ch/waspnestgame.c` passes the output of a collision
  query that it names `hit_pos`, which was not traced. The port panics beyond
  the table, as `arcsin_degrees` does. The row for `DEVIATIONS.md` §1 is in the
  fragment `deviations.md`.
- **[G, unknown]** `func_800F1F38`, `func_800F1FF0`, `func_800F1738`: not every
  result is wrapped into 0..360. `turn_towards` returns `target` as it is when it
  equals `current`, `turn_towards_damped` returns it inside the dead zone, and
  `clamp_angle_to_arc` returns an angle inside the arc as it is; the other paths
  wrap. A caller that stores the result as a normalised rotation keeps a value
  such as 400 or -30 then, if its target is outside the range. Reproduced (the
  specification compares it). Whether any caller passes such a target or relies
  on the range was not traced.
- **[G, latent]** `func_800F1F38`: a negative `max_step` is not rejected and
  turns the angle away from the target. The callers pass a speed times the frame
  time; a negative speed is not evident in the callers read. The specification's
  range stays at zero and above.
- **[A]** `sqrtf` is libultra's `sqrt.s` and `f32::sqrt` is the same
  correctly rounded square root: the oracle runs `sqrtf` for real on every case
  of the vector functions and agrees.
- **[A]** B-7: a NaN or subnormal operand stops the game on the console; the
  Rust functions compute a value. The ranges keep both out (the B-10 values
  are normal floats), and neither can arise from arithmetic in a running game.
- **[A]** The aliasing of `overlays/ch/gameselect.c` (`func_800F16AC` with the
  output array also the target) cannot be given to the harness, whose arrays
  never overlap. The original reads each component before it writes it, so the
  result is the same; the port returns the three angles and the caller stores
  them where it likes.
- **[A]** Traps after a partial store: `blend_angles` and
  `yaw_and_tilt_of_vector` store nothing when they panic, where the original has
  stored the earlier components (`func_800F16AC`: the first two angles;
  `func_800F1988`: the yaw, if the second arcsine traps). Their ranges keep the
  trap inputs out, so the oracle never meets the difference; a trap there needs
  an angle of 1e12 degrees or an XZ length of 8,192 and more, which no caller
  passes.
- **[E]** `signed_angle_difference` subtracts `to - from` where the C computes
  `1.0f * to - from`: multiplying a normal float by 1.0 is exact (a mutation
  that writes the product survives for that reason).
- **[E]** The functions that return a truth value and write results through
  pointers return `Option` (and `Option<YawAndTilt>`); `None` is the original's
  0, and the outputs of the original are zero then (`unwrap_or(0.0)` or
  `YawAndTilt::default()`). The adapter writes them back and the runner compares
  them.
- **[E]** `pitch_and_yaw_between_points`, `pitch_and_yaw_of_vector` and
  `rotation_of_vector` write into the caller's rotation triple (`PITCH`,
  `YAW`, `ROLL` name the indices), because the original writes into an
  actor's rotation and leaves the third component alone in two of them;
  `blend_angles` returns its three results instead (see the aliasing above).
- **[E]** `xz_sine_between` writes the chain of assignments of the C as a
  maximum.
- **[E]** Vectors are `[f32; 3]`: the shared `Vec3` of the catalogue does not
  exist as Rust yet (O-4).
- **No caller:** `func_800F1AFC` (`rotation_of_vector`) and `func_800F1E28`
  (`yaw_between_points_i16`), searched in the decomp at `dd255b2`. Both are
  ported and compared like the others.

### Decisions to check

1. **Status of the TU.** The brief says `core2/1ECB0F0.c` becomes `verified`
   if all 20 functions are compared. Three are deferred (they need `ml_vec3`),
   so the fragment sets `in_progress`, with `verification = "pure"` confirmed.
2. **Return types.** `Option<YawAndTilt>` for `func_800F1988` needs a catalogue
   entry (R-5.4), which the fragment `types.toml` adds (`YawAndTilt`, size
   unknown because the two outputs are separate pointers). The other functions
   use no new type. Alternatives: out-parameters as in the C, or a tuple.
3. **Rotation triples** are written in place for three functions but returned
   for `blend_angles`. The in-place form follows the original; the returned form
   avoids the aliasing the caller has.
4. **Module dependency.** `scalar` now uses `angle` (the angle difference) and
   `angle` uses `scalar` (`abs_f32`): a cycle between two modules of one crate,
   which Rust allows. The two functions of `scalar` could move into `angle`
   instead; the brief puts them in `scalar`, as their TU is.
5. **B-10.** 16 functions get a `b10` switch with a reason; the rows for
   `DEVIATIONS.md` §5 are proposed as "deviation, the author decides". The
   reachability is **latent** for the angle and turn functions, **unknown**
   for the three vector functions whose callers pass velocities.

### Open questions

- **[Q]** Whether the callers of `func_800F1988` always pass unit vectors, in
  particular `overlays/ch/waspnestgame.c` (the collision query that fills
  `hit_pos`). Recorded in the TU's `open_questions`.
- **[Q]** `func_800F1B78` (deferred): "the exact semantics ... is not fully
  clear" (mapping). From the code: it clears the output vector, splits the stick
  into a yaw and the arcsine of its length (`func_800F1988`), scales the latter
  by `scale`, and with the difference between the facing yaw and the stick yaw
  (`func_800F1DCC`, magnitude `d`) sets `out_vel[0]` to a clamped remap of `d`
  over 0..180 from the value to its negative, and `out_vel[2]` to a clamped
  remap over 0..90 from 0 to the value, or over 90..180 from the value back to
  0, negated for a negative difference. The "magnitude" it scales is the
  arcsine of the stick's length in degrees, not the length (see the [D] finding
  above).
