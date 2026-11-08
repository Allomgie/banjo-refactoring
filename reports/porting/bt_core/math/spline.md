## Findings: bt_core::math::spline (from overlays/ml/spline.c), with bt_core::math::spline_path (from core2/1EA1270.c)

Ported: all 16 functions of the overlay `mlspline` (`overlays/ml/spline.c`) as
free functions and the enum `SplineKind` in
`crates/bt-core/src/math/spline.rs`. The path API that uses them, the 14
functions of `core2/1EA1270.c` that the mapping gives to `bt_core::math`, is
the second module `crates/bt-core/src/math/spline_path.rs`; its report is
[`spline_path.md`](spline_path.md). The two came from one worker and share the
design decisions below. Every item carries its `#[doc(alias)]`. The
specification is `verification/specs/bt_core/math/spline.toml`; the adapter and
the oracle test are `port_tests/src/spline.rs` with `tests/spline.rs`.

Status `verified` for `overlays/ml/spline.c` (decomp `dd255b2` as pinned in the
runner's build): all 16 functions against the original, driven by the
specification, without a mismatch. The oracle test runs 57,836 cases (12,000
of them ending in the original's float-to-int trap, on both sides) in 31
entries of the specification, and 77,386 explicit cases of the integrator and
the stepper (see Verification). The kind `pure` is
confirmed (the TU defines no global, and no function reads or writes memory
other than through its arguments) and `verification_source` is removed in the
mapping fragment.

### Names

| Original | Rust | What it does |
|---|---|---|
| `mlspline_entrypoint_0` | `linear_position` | interpolation of two 3D points |
| `mlspline_entrypoint_1` | `linear_position_1d` | the same for two values |
| `mlspline_entrypoint_2` | `quadratic_position` | quadratic through three 3D points |
| `mlspline_entrypoint_3` | `quadratic_position_1d` | the same for three values |
| `mlspline_entrypoint_4` | `catmull_rom_position` | Catmull-Rom position along four or more points |
| `mlspline_entrypoint_5` | `b_spline_position` | clamped uniform cubic B-spline position |
| `mlspline_entrypoint_6` | `linear_derivative` | `points[1] - points[0]` |
| `mlspline_entrypoint_7` | `quadratic_derivative` | derivative of the quadratic |
| `mlspline_entrypoint_8` | `catmull_rom_derivative` | derivative of the Catmull-Rom position |
| `mlspline_entrypoint_9` | `catmull_rom_position_1d` | Catmull-Rom position of values |
| `mlspline_entrypoint_10` | `b_spline_derivative` | derivative of the B-spline position |
| `func_8080145C_mlspline` | `speed` | length of the derivative vector |
| `func_80801488_mlspline` | `integrate_speed` | Simpson integral of the speed, refined by halving |
| `mlspline_entrypoint_11` | `arc_length` | absolute integral over a parameter range, limit 2048 panels, tolerance 0.001 |
| `mlspline_entrypoint_12` | `arc_length_limited` | the same with the limit from the caller |
| `mlspline_entrypoint_13` | `parameter_after_arc_length` | Newton stepping to the parameter an arc length further |

The four kinds of spline are the enum `SplineKind` (`Linear`, `Quadratic`,
`CatmullRom`, `BSpline`) with `position` and `derivative`, which replaces the
function pointers that `core2/1EA1270.c` hands around. The type has a
catalogue entry in the fragment `types.toml`.

### Equivalence decisions [E]

- **The control points are a slice of `Vec3`**, the point count of the
  original is its length; the evaluators return the result instead of writing
  through an output pointer. The count is omitted from the six evaluators that
  ignore it.
- **One function per 3D and 1D pair.** `_1`, `_3` and `_9` compute for one
  value what `_0`, `_2` and `_4` compute per component, with the same
  operations in the same order (`_0` and `_1` write the product and the sum
  in the other operand order, which is the same float; `t + t` against
  `2.0 * t` likewise). The port has one function for the value of one
  component, shared by both, and the oracle compares each original against
  its own Rust function.
- **Segments.** The four cubic evaluators (`_4`, `_5`, `_8`, `_10`) split the
  parameter in the same way (clamp, scale to `count - 1`, truncate, subtract)
  and pick among the same four cases (the first segment, the end at `t = 1`,
  the last segment before the end with three points, an inner segment with
  four). The port has the split once (`locate`) and the four cases as the
  private enum `Segment`; each of the four evaluators has one function per
  component with the C's operations in the C's order.
- **Writing the output.** The C accumulates in the (volatile) output with
  `out[i] *= t; out[i] += ...`; a float stored and read back is the same, so
  the port computes each component in a local with the same operations.
- **Function pointers.** The integrator and the stepper take the derivative
  evaluator as a closure over the points; the adapter turns the `fn` input of
  the specification, the link address of an entry point, into the `SplineKind`
  and a closure.
- **`mlspline_entrypoint_6`** has no `return` and calls the vector difference
  with two arguments; see [D] below.
- **`func_80801488`** keeps the exact refinement loop, the constant
  `0.1666666567f` (written `0.166_666_66`, the same `f32`) and the tolerance
  as a parameter. The doubling of the panel count uses `wrapping_mul`, as the
  machine code wraps; the loop would take 2^30 rounds to get there.

### Verification

The specification has 31 entries: 11 evaluators, and for each of the five
functions that take a derivative evaluator (`speed`, `integrate_speed`,
`arc_length`, `arc_length_limited`, `parameter_after_arc_length`) four entries
with the same `original`, one per evaluator, because a specification cannot
name a function. The `fn` input of such an entry has the link address of the
evaluator's entry point as its only value (range and special value; the
address is in the build, not data of the game), and the count the callers use
with it: 2 for the linear evaluator, 3 for the quadratic, 4 to 10 for the two
cubic ones. The adapter reads the symbols of the overlay image to turn the
address into a `SplineKind`; another build fails with "unknown evaluator". The
overlay runs for real (`callees = "tu"`), and `allow` names what lies outside
it: the clamp `func_800F0D50`, the vector copy `func_800EE7F8`, the vector
difference `func_800EFB24`, the vector length `func_800EEF94` with `sqrtf`, and
`mlAbsF`. There are no state words and no ROM words.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `mlspline_entrypoint_0` | `linear_position` | 596 | 0 | 0 |
| `mlspline_entrypoint_1` | `linear_position_1d` | 596 | 0 | 0 |
| `mlspline_entrypoint_2` | `quadratic_position` | 596 | 0 | 0 |
| `mlspline_entrypoint_3` | `quadratic_position_1d` | 596 | 0 | 0 |
| `mlspline_entrypoint_4` | `catmull_rom_position` | 644 | 0 | 0 |
| `mlspline_entrypoint_5` | `b_spline_position` | 644 | 0 | 0 |
| `mlspline_entrypoint_6` | `linear_derivative` | 596 | 0 | 0 |
| `mlspline_entrypoint_7` | `quadratic_derivative` | 596 | 0 | 0 |
| `mlspline_entrypoint_8` | `catmull_rom_derivative` | 644 | 0 | 0 |
| `mlspline_entrypoint_9` | `catmull_rom_position_1d` | 644 | 0 | 0 |
| `mlspline_entrypoint_10` | `b_spline_derivative` | 644 | 0 | 0 |
| `func_8080145C_mlspline` | `speed` (4 entries) | 590 + 590 + 770 + 770 | 0 | 0 |
| `func_80801488_mlspline` | `integrate_speed` (4) | 1,004 + 1,004 + 2,012 + 2,012 | 0 | 0 |
| `mlspline_entrypoint_11` | `arc_length` (4) | 536 + 536 + 608 + 608 | 0 | 0 |
| `mlspline_entrypoint_12` | `arc_length_limited` (4) | 680 + 680 + 1,040 + 1,040 | 0 | 0 |
| `mlspline_entrypoint_13` | `parameter_after_arc_length` (4) | 4,820 + 4,820 + 13,460 + 13,460 | 1,500 + 1,500 + 4,500 + 4,500 | 0 |

**Ranges** (R-7.3). The evaluators get ten control points within +-2000 and a
count of 4 to 10 (3 and 2 for the others), which covers the callers: the path
API (two to ten points), `overlays/su/spline.c` and `splinet.c` (four points
for Catmull-Rom, up to the channel's count for the stepper), and
`overlays/nc/pod/dialog.c` (ten points). The parameter is -0.25 to 1.25 (the
evaluators clamp it), with the special values 0, 1, 0.5, 0.25, 0.75 and 0.999
to hit the segment boundaries. The integrator has limits of 1 to 1024 panels
(the callers pass 30, 1,024 and 2,048; the oracle's instruction budget keeps the
upper end down) and the tolerances 0.001 and 0.01 (the callers' values), the
stepper lengths of -500 to 500 with the special values 0.005 and 0.0125 (below
and above the 0.01 threshold), 0.01 and -0.01 (on it), 10 and -10, and loop
parameters of 0 to 1 with the special values 0, 0.5 and 1.

**The traps of the stepper.** A path whose points are all equal (the special
values 0, 1 and 100 for a whole array) has a speed of zero, so the first
step is an infinity; with a loop parameter below 1 the wrap truncates it and the
original stops with the float-to-int trap, which the port reproduces as the panic
of `truncate_to_i32`. That is 1,500 or 4,500 traps per evaluator; the rest of the
cases (3,320 and 8,960) run through the whole stepper.

**Explicit cases of the integrator and the stepper** (`tests/spline.rs`, run
through both sides with the harness's own functions). The first mutation pass
(see below) left comparisons alive that random cases do not reach, because they
need a value equal to another to the last bit or a stepper that starts where it
ends; these cases close them:
- `the_integrator_stops_at_a_tolerance_equal_to_the_change`: for 300 random
  paths of each cubic and quadratic evaluator, the tolerance is the relative change
  after the second refinement (computed with the port), the float above it and the
  float below it, so that the stop falls on either side of the comparison;
- `the_stepper_matches_the_original_at_its_boundaries`: lengths on both sides of
  0.01; first guesses that land exactly on 1.0, on 0.0 going back, or (going back)
  on the loop parameter, found by choosing the length as the distance times the
  speed times the number of segments for start parameters that are multiples of 1/8
  and keeping those whose first step is exact in `f32`; and a mass of 3,000 stress
  cases per evaluator with clustered control points (a speed that varies by a
  factor of 50 along the path), lengths from 0.3 percent of the path to twice the
  path, both directions, loop parameters of 1, 0 and random.
The stress cases make the integrator refine to its limit of 1,024 panels, which
needs more than the default instruction budget of the runner (1,000,000) in the
original; these two tests set `Machine::budget` to 50,000,000. With the default,
224 of the 89,736 cases of a first, larger run for the Catmull-Rom evaluator
ended in `BudgetExceeded` on the original side only (an assumption of the
oracle, category A below). Counts of the final run, all without a mismatch: the
integrator 900 cases for each of the quadratic, Catmull-Rom and B-spline
evaluators; the stepper 18,562 (linear), 18,775 (quadratic), 18,628
(Catmull-Rom) and 18,721 (B-spline), of which 1,795, 1,814, 1,804 and 1,809 are
exact landings; none ended in a trap.

**The combinations of special values** run for every entry (every input has a
non-empty list of special values, the output arrays included, see the header
of the specification).

**B-10.** The B-10 values are on by default and switched off, with a reason in
the specification, for the 11 evaluators, `integrate_speed`, `arc_length` and
`arc_length_limited` (23 of 31 entries). They stay on for `speed` and for the
stepper (no case differs). With the switches removed, the cases that differ are
counted by the test `the_b10_values_alone_explain_the_differences`, which also
checks that every differing case holds a B-10 value among its inputs:

| Function | Differ / cases with B-10 values on |
|---|---:|
| `mlspline_entrypoint_0` | 26 / 2,420 |
| `mlspline_entrypoint_1` | 10 / 2,420 |
| `mlspline_entrypoint_2` | 5 / 2,420 |
| `mlspline_entrypoint_3` | 4 / 2,420 |
| `mlspline_entrypoint_4` | 1 / 3,380 |
| `mlspline_entrypoint_5` | 534 / 3,380 |
| `mlspline_entrypoint_6` | 4 / 2,420 |
| `mlspline_entrypoint_7` | 7 / 2,420 |
| `mlspline_entrypoint_8` | 9 / 3,380 |
| `mlspline_entrypoint_9` | 1 / 3,380 |
| `mlspline_entrypoint_10` | 6 / 3,380 |
| `func_8080145C_mlspline` (4 entries) | 0 of 2,720 |
| `func_80801488_mlspline` (4) | 22 + 15 + 571 + 571 / 11,840 + 11,840 + 34,520 + 34,520 |
| `mlspline_entrypoint_11` (4) | 22 + 20 + 64 + 64 / 1,310 + 1,310 + 2,930 + 2,930 |
| `mlspline_entrypoint_12` (4) | 16 + 17 + 214 + 214 / 4,550 + 4,550 + 12,650 + 12,650 |
| `mlspline_entrypoint_13` (4) | 0 of 36,560 |

The mechanism: a product or difference of an operand just above the smallest
normal float is subnormal; the console flushes it (and the sum goes on from
there), the PC keeps it. The component of the result then differs by about
10^-38, or the length of a range of that width is 0 on the console and about
10^-35 on the PC, or the Rust float-to-int conversion of a subnormal scaled
parameter panics. Reachability: unreachable (control points are authored
positions, the parameter a progress from 0 to 1). The rows for `DEVIATIONS.md`
section 5 are in the fragment `deviations_sec5.md`.

### Findings

- **[D]** `mlspline_entrypoint_6`: declared `int` without a `return`, and it
  calls `func_800EFB24` with two arguments (the destination and the second
  point). The third argument, the first point, is what the function's own third
  parameter still holds in `$a2`. The port passes it explicitly; the result is
  `points[1] - points[0]` (the oracle agrees on 596 cases).
- **[D]** `mlspline_entrypoint_3`: the pointer is declared `u8 *` and read as
  three floats.
- **[G, latent]** The four cubic evaluators (`_4`, `_5`, `_8`, `_10`) read three
  control points for the first segment whatever the count; for a count below 3
  they read the bytes behind the array. The path API never selects them for
  fewer than four points. The port panics (slice index).
- **[G, reachable (harmless)]** `mlspline_entrypoint_13`: the accuracy test
  compares the integral with `|arc_len|`, which is positive, also when the
  length is negative (stepping backwards) and the integral is negative. The
  test then never passes, and the stepper runs until the correction is below
  0.000001 or for ten rounds instead of stopping within 0.01. The result is the
  parameter to which the Newton steps converge in both directions (more
  precise backwards). The port reproduces it; the oracle compares both
  directions (explicit cases and the specification's lengths of both signs).
- **[G, latent]** `mlspline_entrypoint_13` and the integrator divide by the speed
  at the first guess and at every round; a path whose derivative has length
  zero at the parameter (all control points equal) gives an infinite first step.
  With a loop parameter below 1 the wrap truncates it and the console stops
  with the float-to-int trap (the port panics); with 1.0 the stepper returns 1.0
  or 0.0. Paths of the game do not stand still (not checked against all assets).
- **[A]** The addresses of the entry points in `spline.toml` (the `fn` input)
  are those of the build of the pinned decomp commit. The adapter reads the
  symbols of the build and fails if an address is not one of them.
- **[A]** The control points and the output do not overlap in memory (the
  callers pass separate arrays); the port takes the output by return value.
- **[A]** The instruction budget of the runner (1,000,000) bounds the work of
  the original: the specification's ranges keep the integrator's limit to 1,024
  panels, and none of its cases ended in `BudgetExceeded`. Where the stepper
  meets clustered control points (the stress cases), the original needs more, and
  those tests raise the budget. A path of the game that makes the console refine
  to the limit is not compared beyond that.
- **[Q]** `mlspline_entrypoint_13` is called with a loop parameter of 1.0 by
  `overlays/su/spline.c` and `nc/pod/dialog.c`; with 0.0 by `func_800C7B7C`.
  Whether 0.0 (wrap round the whole path) is the intended value there is the
  question in `spline_path.md`.
- **[Q]** (answered) The mapping asked who calls the 1D Catmull-Rom evaluator
  `_9`: `overlays/su/spline.c` and `overlays/su/splinet.c` (both with four
  points). The fragment removes the open question.

### Functions without a caller

None: every function has a caller (`_0`, `_2`, `_4`, `_5`, `_6`, `_7`, `_8`,
`_10` through the path API, `_1`, `_3`, `_9`, `_13` from
`overlays/su/spline.c`, `_11` and `_12` from the path API).

### Mutation check

934 single changes (`workers/w3/scripts/mutate.py`, not part of the repository):
819 to `spline.rs` and 115 to `spline_path.rs`. Each is built in a copy of both
repositories and run against the oracle tests (for `spline.rs` the test of
`spline` and then the two of `spline_path`; for `spline_path.rs` the two of
`spline_path`); the first failing test catches it. The changes: every
arithmetic operator of the code (`+ - * /`, `+= -= *=`), every comparison and
`&&`, `||`, every float literal (times 1.5, and negated), every integer literal
(plus one, minus one), every `x`, `y`, `z` component access (to the next
component), the operand order of every difference, `true` and `false`, removing
`abs` and the clamp, deleting a statement, `break` for `continue`. Doc
comments, signatures and the test module are not changed.

**Result for `spline.rs`: 783 caught, 14 did not build, 22 survive** (of 819).
777 were caught by the first pass. Six survivors of the first pass were real
gaps of the tests and are closed (rerun against the extended tests):

| Change | Closed by |
|---|---|
| `tolerance <= ...` in the integrator's loop test | `the_integrator_stops_at_a_tolerance_equal_to_the_change` |
| `abs(arc_len) <= 0.01` and `< 0.015` (the stepper's threshold) | the lengths 0.01, -0.01 and 0.0125 as special values of the specification |
| `1.0 < t` instead of `1.0 <= t` (a first guess exactly at the end) | `the_stepper_matches_the_original_at_its_boundaries` (exact landings) |
| `t <= loop_t` (a first guess exactly on the loop parameter, going back) | the same (exact landings on the loop parameter) |
| `integral(start_t, 1.0)` for `integral(start_t, 0.0)` (the end of the backward walk) | the same (stress cases with clustered points) |

The first run of the stepper's stress cases also showed what the oracle's budget
allows (see above).

**The 22 survivors of `spline.rs`** are equivalent, or differ only where a
computed value equals a constant to the last bit:
- *Equivalent in the callers' ranges.* `2.0 * speed_sum` in the first Simpson
  sum (two changes): `speed_sum` is 0 there. `previous = simpson - simpson`: the
  start value only has to pass the first test, and any tolerance below 1 does
  that (the callers pass 0.001 and 0.01). `0.0 <= abs(simpson)`: for a
  Simpson sum of 0 the next test is a 0/0 (a trap on the console, a NaN here)
  and ends the loop in both. `(previous - simpson) / simpson` under `abs`: the
  same value. `i <= 2 * panels` with `i` odd. `0.0 <= step` (two changes): the
  step is never 0 (the length is at least 0.01, the speed finite).
- *Equivalent in the result.* `value <= arc_len` and `arc_len <= value` where
  the integral equals the length: the stepper then ends in the same parameter.
  The `done = true` of the three places that end the stepper once the path end
  is reached or the length is met (changed to `false`, or deleted: six
  changes): the parameter that the stepper returns is a fixed point of the next
  rounds (1.0, 0.0, or the same `t`), so only the number of rounds differs, which
  nothing observes but the instruction count. `t <= 0.0`: with `t` equal to 0 both
  branches compute the same integral and end in 0.0. `abs(target - value)`: the
  same value.
- *Equal to the constant to the last bit* (not closed; a hand-built case would need
  a computed difference to be exactly 0.01, 0.000001 or the start parameter): the
  accuracy test `>= 0.01`, the correction test `<= 0.000001`, and the two tests
  `current <= start_t` and `start_t <= current` (they matter only for a loop
  parameter other than 1).

**14 did not build**: a deleted line that is part of a larger expression or a
closing brace, and a swap that mixes `f32` and `i32`.

**Restructured in the author's review (2026-11-09).** The mutation check
above ran on the first form of `parameter_after_arc_length`: one loop with a
`done` flag, a round counter and the four cases (direction, open or looped
path) nested in it. The function now has a `for` loop of ten rounds that ends
with `break`, Newton's step as one closure, and the private `ArcPath` with
`reach` (the guess put on the path and the length to it) and
`unwrap_past_start`; `fraction` is the part after the decimal point. The
operations, their order and the traps are those of the first form; the
`done = true` places of the survivor list are now the `break`s, and
`current <= start_t` is the comparison in `unwrap_past_start`. The oracle test
was rerun on the new form without a mismatch; the mutation check was not.
