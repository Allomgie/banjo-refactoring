## Findings: bt_core::math::wave (from overlays/ml/wave.c)

Ported: all 10 functions of the overlay TU (`wave`, the overlay `mlwave`) as
methods of the new struct `Wave` in `crates/bt-core/src/math/wave.rs`, in the
order of the original. Every item carries its `#[doc(alias)]`. The
specification is `verification/specs/bt_core/math/wave.toml`; the adapter and
the tests are `port_tests/src/wave.rs` and `port_tests/tests/wave.rs` in the
runner repository.

Status `verified`, compared in the MIPS runner (2026-11-08, decomp `dd255b2`
as pinned in the runner's build; the overlay `mlwave` loaded at its link
address, I4): every function against the original, driven by the
specification: 15,342 cases, 444 of them ending in the original's float-to-int
trap, without a mismatch; plus 2,916 explicit cases of the crossing test (see
"What the oracle test adds"). The mapping entry `overlays/ml/wave.c` becomes
`verified` (fragment `integration/mapping.toml`).

Dependencies: only ported code: `scalar::{approach, fmod, remap_clamped}`,
`trig::sin_radians` and `rng::Rng::next_float_in`. Nothing is deferred. Two
inputs of the original are globals of other units that are not ported or not
part of this module, and the port takes them as arguments:
- the frame time, `func_800D8FF8` (`D_8012C760`, `core2/1EB2840.c`,
  `bt_core::time`): `Wave::update(dt)`;
- the primary random stream, `func_800DC178`: `Wave::randomize_phase(&mut
  Rng, ...)`.

### Verification kind (R-6.5)

The mapping had `pure` (`verification_source = "auto"`). The fragment sets
**`snapshot`** and removes the source: the TU defines no global, but two
functions depend on state outside their arguments through their callees
(`mlwave_entrypoint_1` reads `D_8012C760`; `mlwave_entrypoint_2` reads and
writes the seed `D_8012C7F0`). The guide says a TU with global state is never
`pure`. Eight of the ten functions touch only their arguments; a per-function
override (`pure` for those eight) is possible if the author wants the finer
grain (Q below). The specification lists both globals as state words, so a
write to either is seen.

### Type (R-5.4)

`Wave` is **new**: the catalogue had no entry. It is the seven-float block that
the C source documents in a comment (phase, 2 pi / period, period, speed,
target speed, acceleration, normalised value); the decomp has no struct for it.
The fragment `integration/types.toml` adds it (module `bt_core::math`, size
0x1C, seven fields). The ten functions take it as `f32 *`, `Actor *`, `s32`,
`f32[3]` and `u8 *` (see the D findings). It lives in `bt_core::math::wave`
next to the methods.

### Names

| Original | Rust | What it does |
|---|---|---|
| `mlwave_entrypoint_0` | `Wave::new(period, speed)` | A wave at phase 0; target speed = speed, acceleration 100, rate 2 pi / period (0 for a period of 0), fraction 0 |
| `mlwave_entrypoint_1` | `Wave::update(dt)` | Stores the current fraction, eases the speed towards the target by `acceleration * dt`, moves the phase by `speed * dt` |
| `mlwave_entrypoint_2` | `Wave::randomize_phase(rng, lo, hi)` | Phase = random number in `lo..hi` times the period; stores the fraction |
| `mlwave_entrypoint_3` | `Wave::set_target(target_speed, acceleration)` | Sets the two fields at +0x10 and +0x14 |
| `mlwave_entrypoint_4` | `Wave::sample_at(time, lo, hi)` | `sin((time - phase) * rate)` remapped from -1..1 to `lo..hi` |
| `mlwave_entrypoint_5` | `Wave::sample(lo, hi)` | `sample_at` with the time 0.0 (the sine of the negated phase) |
| `mlwave_entrypoint_6` | `Wave::current_fraction()` | The position in the period, 0..1, wrapped by the period (the negative period for a negative phase) |
| `mlwave_entrypoint_7` | `Wave::set_fraction(f)` | Phase = period * f; stores f as the fraction |
| `mlwave_entrypoint_8` | `Wave::has_crossed(value)` | Whether the wave passed the fraction `value` since the last update, in the direction of the speed, with the wrap |
| `mlwave_entrypoint_9` | `Wave::has_crossed_any(&[f32])` | The same for a list that ends at -1.0 |

The function names come from what they do (R-5.1); the original names are
position numbers (`entrypoint_N`) and stay as aliases. The open question in the
mapping ("ep8 is probably did the wave cross value x; confirm") is confirmed
by the C, the assembly note of the mapping and the oracle.

### Verification

The overlay is loaded by the specification (`overlay = "mlwave"`); the sine of
core1 (`func_8001395C`, table installed by the test as for `scalar`, D-18), the
scalar helpers (`func_800F10B4`, `func_800F13C4`, `func_800F15F8` with its two
callees), the frame time (`func_800D8FF8`) and the random number
(`func_800DC178` with `func_800DC0C0`) run for real on both sides, named per
function in `allow` (R-7.4). Nothing is stubbed. The wave is an object of the
case (layout `Wave`, 28 bytes); the whole image is compared after every call,
also after a trap, so a store before a trap counts. The adapter writes the
wave back also when the Rust method panics.

| Original | Rust | Cases | Traps | Mismatches | With the B-10 values on |
|---|---|---:|---:|---:|---:|
| `mlwave_entrypoint_0` | `Wave::new` | 1,599 | 0 | 0 | 0 of 1,599 |
| `mlwave_entrypoint_1` | `Wave::update` | 1,500 | 98 | 0 | 0 of 1,500 |
| `mlwave_entrypoint_2` | `Wave::randomize_phase` | 1,525 | 95 | 0 | 16 of 1,564 |
| `mlwave_entrypoint_3` | `Wave::set_target` | 1,572 | 0 | 0 | 0 of 1,572 |
| `mlwave_entrypoint_4` | `Wave::sample_at` | 1,532 | 0 | 0 | 372 of 2,300 |
| `mlwave_entrypoint_5` | `Wave::sample` | 1,600 | 0 | 0 | 44 of 1,756 |
| `mlwave_entrypoint_6` | `Wave::current_fraction` | 1,500 | 82 | 0 | 0 of 1,500 |
| `mlwave_entrypoint_7` | `Wave::set_fraction` | 1,507 | 0 | 0 | 0 of 1,507 |
| `mlwave_entrypoint_8` | `Wave::has_crossed` | 1,507 | 96 | 0 | 0 of 1,507 |
| `mlwave_entrypoint_9` | `Wave::has_crossed_any` | 1,500 | 73 | 0 | 0 of 1,500 |

**Cases per function: 1,500** (instead of the default 500) because the
crossing functions have eight branches that random wave states reach only with
that many cases. The ranges come from the callers (`floater`,
`cactusofstrength`, `weldarboss`, `cablecar`, `boiler/id`): periods 100 to 500,
speeds up to 300 in either direction, a phase of some periods in either sign,
the stored fraction in 0..1, the ranges of `lo`/`hi` of every call site, and
the values 0.25 and 0.75 for the crossing tests. The special values of the
layout put the phase, period, fraction and tested value on the exact fractions
the callers use.

**Traps.** The 444 traps are the float-to-int stop of the remainder
(`fmod`, `func_800F13C4`) for a period of 0. The layout takes 0 as a special
value of the period, although no caller passes it: the quotient is infinite
or 0 / 0, and the original ends the call there, where the Rust methods panic.
The stores done before the trap are the same on both sides (`randomize_phase`
stores the phase, then traps; the object is compared after the call).

**The B-10 values** (just above the smallest normal float) are on by default
and switched off, each with a reason in the specification, for the three
functions that diverge (`mlwave_entrypoint_2`, `_4`, `_5`). The test
`the_b10_values_alone_explain_the_differences` runs the specification without
the switches, counts the cases that differ (the last column), and checks that
every one holds such a value among its inputs, and that the other seven
functions agree with the values on. The cause is the `lo`/`hi` range: the clamped
remap multiplies by `hi - lo`, or the random number does, and a subnormal
product is flushed on the console and kept on the host. The reachability is
**unreachable**: the callers pass constants (0, 3, 5, 7, 10 for the random
phase; 0.6 to 1.0, -3 to 3, -7.5 to 7.5, -20 to 20, 0 to 255, -5 to 5 for the
samples) or, in `boiler/id.c`, an `s16` amplitude (a whole number).

**B-10 in the wave's own fields.** The struct inputs have no B-10 values of
their own, so the test `the_b10_values_in_the_fields_alone_explain_the_differences`
builds a temporary copy of the specification with the three smallest normal
floats among the special values of every field of the layout (phase, rate,
period, speed, target speed, acceleration, stored fraction). Eight of the ten
functions then differ from the console in 25 to 135 of about 1,500 cases
(`update` 130, `randomize_phase` 135, `sample_at` 25, `sample` 113,
`current_fraction` 96, `set_fraction` 96, `has_crossed` 80,
`has_crossed_any` 94; `new` and `set_target` copy and do not differ), and every
differing case holds such a field value (the test asserts it). The specification
file itself does not carry these values, because it would be red. The row for
`DEVIATIONS.md` §5 is in `deviations_sec5.md`. Reachability **unreachable**,
for this reason: the phase starts at 0 and grows by `speed * dt` with `dt` of
at least 1/60 (`func_800D8FA0` clamps the VI frames to 1..15) and speeds that
are constants of 15 to 300 or whole numbers (`s16` table values of the
boiler); the speed eases to its target in a straight line (`approach`), so it
reaches the target and does not decay towards 0; the stored fraction is 0 or
at least about 6·10⁻⁸; the period and the rate are set once from constants
(100 to 500) or table values.

### What the oracle test adds to the specification

`tests/wave.rs` has a grid test, `crossings_match_the_original_on_a_grid_of_fractions`:
`mlwave_entrypoint_8` for every combination of the stored fraction (nine
values from 0 to 1 in eighths), the current fraction (the same nine, as the
phase of a wave with the period 100, in both signs of the phase), the sign of
the speed, and the tested value (the same nine): 2,916 cases that include
every tie between the three fractions. The random cases meet a tie between
the tested value and a fraction only through the special values (0.25 and
0.75 for the value and the fractions), and the ties decide the `<=` against
`<` in the comparisons, so the grid has them all. The test builds each grid
point by fixing the layout's ranges in an in-memory copy of the
specification.

### Mutation check

105 single changes in the two modules (`workers/w4/scripts/mutate.py`, not
part of the repository), each built and run against the oracle tests of both
modules (`wave`: four tests; `curve_lookup`: two). 75 of them are in
`wave.rs`: for `new` the zero test of the period, the 2 pi factor (inverted,
a wrong constant), the initial phase, fraction and acceleration (1.0, 101.0),
the target speed, the else value of the rate; for `update` the speed or the
target in the phase step, the sign, `*` for `+`, `=` for `+=`, the product of
acceleration and `dt` (a sum, missing), the order of the arguments of
`approach`, the field it writes, the fraction stored after the step or not at
all; for `randomize_phase` the argument order, the period replaced by the
rate, a sum, no fraction, the wrong field; for `set_target` the two stores
swapped, the wrong field, an offset; for `sample_at` the operand order and
sign of `time - phase`, `/` for `*`, the period for the rate, the swapped,
shifted and reversed ranges (-1..1 and `lo`..`hi`); for `sample` the time
(1.0) and the swapped range; for `current_fraction` the operands of the
remainder, `<=` and `>` for the sign test, the two limits, every argument of
the final remap; for `set_fraction` `+` for `*`, the wrong factor, a stored
fraction of 0 or none; for `has_crossed` every one of the seven comparisons
and connectives (`<` for `<=` and the reverse, `&&` for `||`), the direction
test, the stored value read from the wrong field; for `has_crossed_any` the
marker (0.0, -2.0, inverted test), `all` for `any`, `skip_while`, and only the
first element.

**Result for `wave.rs`: 72 caught, 1 survives, 2 did not build.** The
survivor is equivalent:
- `current_fraction` with `phase <= 0.0` for `phase < 0.0`: only a phase of
  +0 or -0 is affected; then the remainder is 0 and `0 / (±period) * 1 + 0`
  is +0.0 for either sign of the limit (the sum of the two zeros is +0).
  The oracle has the phase 0 and -0 among its special values and in the
  grid, and compares the bits.

Every other change to the `has_crossed` comparisons is caught, among them
`<` for `<=` on each of the four value tests, which need a tie between the
tested value and a fraction (the grid test has them; see above). The unit
tests also run (all green on the port). No gap was found in the tests of
`wave`, so none had to be closed. The mutation run does not tell which
mutants only the grid kills.

### Findings

- **[D]** `mlwave_entrypoint_3`: declared `(Actor *wave, f32 rate, f32 accel)`,
  but the first argument is the wave inside the actor's data (the only caller,
  `overlays/ch/boiler/id.c`, passes `data`, `data + 0x3C` and `data + 0x20`).
  It stores the **target speed** (+0x10) and the **acceleration** (+0x14), not
  the speed as the mapping's `rust_notes` say; the pointer round trip in the C
  (`field + 4`, `field + 5` on an `f32 *`) is needed for the match and hides
  the field numbers. The specification declares the layout `Wave`, not
  `Actor`.
- **[D]** The wave pointer is typed five ways: `s32` (`_5`, `_9`), no declared
  type (`_6`, K&R), `f32 wave[3]` (`_7`, which reads `wave[2]` and writes
  `wave[0]` and `wave[6]`), `u8 *` (`_8`, byte offsets +0x0C and +0x18),
  `Actor *` (`_3`). The specification uses the layout for all.
- **[D]** `mlwave_entrypoint_7` is declared `int` and has no `return`; its one
  caller (`weldarboss.c`) declares it `void`. The port returns nothing and the
  specification has no `returns`.
- **[D]** `mlwave_entrypoint_8`: redundant tests that the match needs
  (`crossed && crossed && crossed`, `crossed | 0`). They compute nothing.
- **[G, latent]** `mlwave_entrypoint_8` (`Wave::has_crossed`) answers "passed"
  for **every** value when the stored and the current fraction are equal
  (a wave that did not move since the last update, or that is asked twice
  without an update between): with a positive speed `prev <= value || value <
  cur`, otherwise `value <= prev || cur < value`, both true for `prev == cur`.
  `mlwave_entrypoint_9` inherits it. Latent: the callers ask once per frame
  after an update with constant speeds (80, 300, 15) and a frame time of at
  least 1/60. Ported as is; the grid test compares the ties. Row in
  `integration/deviations.md`.
- **[E]** The wave is one struct with methods (`new` for `_0`, which in the
  original initialises a block at a pointer); the callers' offsets are not
  modelled. `mlwave_entrypoint_5` is a method of its own that calls
  `sample_at` with 0.0 (guide §6.7: not merged, the callers use it); both are in
  the specification. The frame time and the random stream are arguments.
- **[E]** `mlwave_entrypoint_9`'s list ends at the first -1.0 or at the end of
  the slice; see [A].
- **[A]** The callers' lists for `has_crossed_any` end with -1.0 (the one
  caller passes the table `D_80800F40_chcablecar` of three floats); the
  oracle's lists always have the marker after at most four values, so the
  behaviour of the original for a list without the marker (a read past the
  table) is not compared, and the port stops at the end of the slice. The table
  is overlay data (ROM content): the port's caller reads it into a `Vec<f32>`
  at run time, and cannot check that it ends in -1.0 other than by looking.
- **[A]** `Wave::update` takes `dt` from the caller. The oracle gives the
  Rust side the same value as the global the original reads (state word
  `frame_delta`); whether a later caller passes `bt_core::time`'s value is
  outside this module.
- **[A]** The sine table is the build's, installed by the test (D-18); the
  unit tests use a synthetic table.
- **[Q]** Verification kind of the TU: `snapshot` for all ten (this port) or a
  `pure` override for the eight functions that touch only their arguments.
- **[Q]** B-10: both rows (the arguments and the fields) are "unreachable"
  with the arguments above; the second argument rests on the callers' constants
  and on the straight-line easing of the speed, not on a trace of the running
  game. If the author wants a trace, the boiler's table (`D_80800D00_chboilerid`)
  is the one unchecked input.
