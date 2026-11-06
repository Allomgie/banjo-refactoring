## Findings: bt_core::math::angle (from core2/1ECB0F0.c), and func_800F16AC and func_800F1738 of core2/1ECA640.c

Ported: all 20 functions of `core2/1ECB0F0.c` (`ml_angles`) as free
functions in `crates/bt-core/src/math/angle.rs`, in the order of the original,
and the two functions of `core2/1ECA640.c` that waited for the angle
difference `func_800F1DCC`, in `crates/bt-core/src/math/scalar.rs`
(`blend_angles`, `clamp_angle_to_arc`). Every item carries its
`#[doc(alias)]`. The specifications are
`verification/specs/bt_core/math/angle.toml` and `scalar.toml`; the adapters
and the oracle tests are `port_tests/src/angle.rs` with `tests/angle.rs`, and
`src/scalar.rs` with `tests/scalar.rs`.

The port came in two parts. The first (wave 1b, 2026-11-05) ported 17 functions
and left three, which call the vector library `ml_vec3` (`core2/1EC8070.c`), in
`mapping/deferred.toml`. The second (2026-11-06) ports those three now that
`bt_core::math::vec3` exists: `func_800F1B78` (`slope_pitch_and_roll`),
`func_800F1C98` (`sine_between`) and `func_800F1E6C` (`yaw_towards_point`).
They call the Rust `vec3::clear` (`func_800EFD24`), `vec3::length`
(`func_800EEF94`), `vec3::cross` (`func_800EE97C`) and `vec3::subtract`
(`func_800EFB24`); in the specification the vector functions run for real on
both sides, named in `allow`, and the rest of the TU runs for real through
`callees = "tu"`. The text below is about both parts; the sections "Second
part" say what only the last three functions are about.

Status `verified`, compared in the MIPS runner (decomp `dd255b2` as pinned in
the runner's build): the 20 functions of the angle module and the two of
`scalar` each against the original, driven by the specification, without a
mismatch. After the second part the angle test runs 17,485 cases, 1,669 of them
ending in the original's float-to-int trap, and 570 explicit boundary cases
(41 of the first part, 21 for `func_800F1CF0` and 20 for `func_800F1988`, and 529
of the second: 450 for `func_800F1B78`, 66 for `func_800F1C98` and 13 for
`func_800F1E6C`); the scalar test runs 25,788 cases, 511 traps (the two entries
of the first part add 1,840 cases and 144 traps). The two TU entries:

- `core2/1ECB0F0.c` becomes `verified` (all 20 functions compared); the
  fragment `integration/mapping.toml` sets it and removes the deferred entry
  (`integration/deferred.toml`: exactly the three functions).
- `core2/1ECA640.c`: `func_800F1574` belongs to `bt_core::time`; its entry is
  not changed here.

The first part's fragment also removed the deferred entry of `func_800F16AC`
and `func_800F1738` (exactly these two functions of `core2/1ECA640.c`).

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
| `func_800F1B78` | `slope_pitch_and_roll` | pitch and roll that stand an actor on the ground, from the ground normal and the facing yaw; `false` for flat ground |
| `func_800F1C98` | `sine_between` | unsigned sine of the angle between two vectors in space |
| `func_800F1CF0` | `xz_sine_between` | signed sine of the angle between two vectors in the XZ plane |
| `func_800F1DCC` | `signed_angle_difference` | `to - from` wrapped into `[-180, 180)` |
| `func_800F1DF4` | `yaw_between_points` | yaw from one point to another |
| `func_800F1E28` | `yaw_between_points_i16` | the same for 16-bit points (no caller) |
| `func_800F1E6C` | `yaw_towards_point` | yaw from one point to another; `None` when they have the same x and z |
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
`func_80013AAC`, `func_80013ABC` (the shared arcsine), `func_800EFD24`, `func_800EEF94`, `func_800EE97C` and `func_800EFB24` (the vector library, for the three functions of the second part), `func_800F10B4` (the clamped remap of `scalar`, for `func_800F1B78`), `func_80013B70` (holds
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
| `func_800F1B78` | `slope_pitch_and_roll` | 1,256 (+450 explicit) | 266 | 0 |
| `func_800F1C98` | `sine_between` | 536 (+66 explicit) | 0 | 0 |
| `func_800F1CF0` | `xz_sine_between` | 600 (+21 explicit) | 0 | 0 |
| `func_800F1DCC` | `signed_angle_difference` | 789 | 96 | 0 |
| `func_800F1DF4` | `yaw_between_points` | 581 | 10 | 0 |
| `func_800F1E28` | `yaw_between_points_i16` | 549 | 0 | 0 |
| `func_800F1E6C` | `yaw_towards_point` | 662 (+13 explicit) | 20 | 0 |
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
and switched off, each with a reason in the specification, for 14 of the first 17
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
| `func_800F1B78` (second part) | 631 / 14,900 |
| `func_800F1C98` (second part) | 109 / 644, and 1 runner artefact (see below) |
| `func_800F1CF0` | 10 / 756 |
| `func_800F1DCC` | 56 / 1,029 |
| `func_800F1DF4` | 13 / 725 |
| `func_800F1E6C` (second part) | 67 / 2,300 |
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

### Second part: the three vector functions

**`func_800F1B78` checked against the code.** The first part's report said,
from reading the code, that it clears the output, splits the stick into a yaw
and the arcsine of its length, scales the latter, and fills `out_vel[0]` and
`out_vel[2]` from the angle difference. That is right, and the oracle agrees
(1,256 cases, 266 traps, 450 explicit cases, no mismatch). Two things were
wrong or missing. The mapping calls it a stick-to-velocity map: all seven
callers pass the normal of the ground under an actor and store `out_vel[0]` and
`out_vel[2]` as its pitch and roll, so it is `slope_pitch_and_roll` and
`out_vel` is a rotation. And the order matters for a trap: the output is
cleared before `func_800F1988` and the angle difference run, so a trap in
either leaves a cleared array. The stick specials 10000 and -10000 (an XZ
length beyond 8,192, where the second arcsine stops the game) test that order;
the first run of the mutation check kept a change that cleared after the split
alive, which is why they exist.

**Ranges.** `stick` is within 0.7 per component (XZ length at most 1.0000001,
inside the arcsine table) with the threshold specials of `func_800F1988`; the
scale is 0 to 1 (callers: 1.0 and 0.5); the facing yaw is a yaw with the
1e12 trap values. `func_800F1C98` has no zero in its specials (a zero vector
gives 0/0, a trap on the console and NaN in Rust); the oracle test holds the
axes and the uses of the caller. `func_800F1E6C` has the ranges of
`func_800F1DF4`.

**Explicit cases:** `func_800F1B78`: 10 normals (axes, diagonals, flat) x 15
facing yaws (differences of exactly 0, 90 and 180 on both sides) x 3 scales;
`func_800F1C98`: pairs of axes, parallel and antiparallel vectors, the up axis
against wall normals; `func_800F1E6C`: equal points, points above each other
(both signs of zero), single-axis differences.

**Runner artefact (not a finding about the port).** When the original ends in
the 0/0 trap of `div.s` (the vectors of tiny components of `func_800F1C98`), the
first call after it returns 0.0 for this function, also after `Machine::reset`;
the second call is right (reproduced with a hand-built sequence). It showed in
the B-10 count as one differing case without a B-10 value, and the count test
treats a mismatch with an original result of 0.0 for this function as that
artefact and counts it apart. The shipped specification keeps such vectors out
(its `b10` switch is on), so the main test never meets it. This belongs to the
runner (`runner/` is not changed here).

**B-10.** `func_800F1B78`: 631 of 14,900 cases differ with the values on, all
with one in the scale; `func_800F1C98`: 109 of 644 (plus the artefact);
`func_800F1E6C`: 67 of 2,300. Rows for `DEVIATIONS.md` §5 are in
`deviations_sec5.md`.

### Mutation check, second part

178 single changes (`workers/w1/scripts/mutate.py`, not part of the repository),
each built and run against the oracle tests of its module: 104 to the three new
functions of `angle.rs` and 74 to `vec2.rs` (see `vec2.md`). The changes for the
three functions cover the clear and its place (removed, after the split, partial),
every permutation or repeat of the normal's components, the scale (dropped, added,
divided, squared, yaw instead of tilt), the arguments of the angle difference,
the absolute value, every bound and the end values of the three remaps, the
branch at 90 (`<=`, `>`, 89, 91, always), the sign test of the roll (`<=`, `>`,
`>=`, on the magnitude, never, on the pitch), every store moved to another slot,
the direction test and the return value; in `sine_between` the lengths (swapped,
summed, divided, squared), the cross product (of the wrong pair, left out), the
numerator and the product; in `yaw_towards_point` the difference (reversed, of
the wrong pair, added, left out), every component permutation and the `Some`
branch.

**Result for `angle.rs`: 101 caught, 3 survive, 0 did not build.** The survivors
are equivalent:
- `slope_pitch_and_roll`, `remap` for `remap_clamped` in the pitch: the magnitude
  is in 0 to 180, so the clamp never acts;
- `slope_pitch_and_roll`, `<=` for `<` at 90: both remaps give the tilt at
  exactly 90;
- `sine_between`, the cross product of `b` and `a`: the length of the negated
  vector is the same value.

The first run of this check kept the change that clears the output after the
split alive (the trap in the split was out of the ranges); the two stick
specials of ±10000 closed it. Nothing else is left to close.
### Mutation check

First part: 254 single changes to the 17 functions of `angle` and the two of `scalar`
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
- every index of a vector and of a rotation triple (then `PITCH`, `YAW`, `ROLL`),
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
  `rotation_of_vector` write into the caller's rotation, a `Vec3` with the
  pitch in `x`, the yaw in `y` and the roll in `z`, because the original writes into an
  actor's rotation and leaves the third component alone in two of them;
  `blend_angles` returns its three results instead (see the aliasing above).
- **[E]** `xz_sine_between` writes the chain of assignments of the C as a
  maximum.
- **[E]** Vectors were `[f32; 3]` at first, because the shared `Vec3` did not
  exist as Rust yet (O-4). Since 2026-11-06 the module takes `Vec3` (and
  `ShortVec3` for the 16-bit points) throughout; the oracle test was rerun.
- **No caller:** `func_800F1AFC` (`rotation_of_vector`) and `func_800F1E28`
  (`yaw_between_points_i16`), searched in the decomp at `dd255b2`. Both are
  ported and compared like the others.

### Decisions to check

1. **Status of the TU.** All 20 functions are compared, so `core2/1ECB0F0.c` becomes `verified`
   (fragment `mapping.toml`); the deferred entry is removed
   (`deferred.toml`). `verification = "pure"` stays confirmed.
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
- **[Q]** `func_800F1B78`: the mapping's open question ("exact semantics not
  clear") is answered in "Second part": it is the pitch and roll of an actor on
  sloping ground. The mapping fragment drops the question.
- **[Q]** `func_800F1C98`: whether its one caller (`overlays/ba/shoessuck.c`)
  can pass a zero offset (0/0, a trap on the console, NaN in Rust). Row in the
  fragment `deviations.md`.

### Findings of the second part

- **[D]** `func_800F1B78`: described as a stick-to-velocity map; it is a
  pitch and roll from a ground normal (see "Second part"). The scale is written
  as a hex bit pattern in two calls of the decomp. Row in `decomp_notes.md`.
- **[D]** `func_800F1C98`: `(s32 a, s32 *b)` are pointers to `f32[3]`; the
  `s32 cross` with the padding is a vector. `func_800F1E6C`: no `return`, the
  caller tests the value left in `$v0`.
- **[G, unknown]** `func_800F1C98`: no check for a zero vector (0/0).
- **[G, latent]** `func_800F1B78`: inherits the unchecked arcsine of the XZ
  length of `func_800F1988` (wrong beyond 1.0000038, reads past the index beyond
  1.0000076, stops the game at 8,192). The callers pass floor normals.
- **[A]** The runner returns 0.0 for the first call after a `div.s` 0/0 trap
  (see "Second part"); the shipped test never meets it.
- **[A]** The lengths `func_800F1C98` compares are those of `vec3::length`,
  which the vec3 port verified.
- **[E]** The three new functions take `Vec3` (the vector library's type).
  The author decided that the whole module does; the other functions were
  changed in a commit of their own (2026-11-06).
- **[E]** `slope_pitch_and_roll` returns the truth value as `bool` and writes
  the rotation into a `Vec3` (x pitch, y yaw cleared, z roll).
