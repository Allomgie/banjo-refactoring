## Findings: bt_core::math::vec2 (from core2/1ECBB80.c)

Ported: all 6 functions of the TU (`ml_vec2`) as free functions in
`crates/bt-core/src/math/vec2.rs`, in the order of the original, with the new
type `Vec2`. Every item carries its `#[doc(alias)]`. The specification is
`verification/specs/bt_core/math/vec2.toml`; the adapter and the tests are
`port_tests/src/vec2.rs` and `port_tests/tests/vec2.rs` in the runner
repository.

Status `verified`, compared in the MIPS runner (2026-11-06, decomp `dd255b2`
as pinned in the runner's build): every function against the original, driven
by the specification: 3,417 cases, 30 of them ending in the original's
float-to-int trap, without a mismatch; plus 20,312 explicit cases (grids of
mixed vectors and angles on the axes, see "What the oracle test adds"). The
mapping entry `core2/1ECBB80.c` becomes `verified` (fragment
`integration/mapping.toml`): all its functions are ported and compared.

Dependencies: only ported code: `scalar::abs_f32` (`mlAbsF`) and
`trig::sin_cos_degrees`. `sqrtf` is `f32::sqrt`; the oracle runs libultra's
`sqrtf` through `allow`. Nothing is deferred.

Verification kind `pure` confirmed (R-6.5), and `verification_source = "auto"`
removed. Reason: the TU defines no global, and none of the functions reads or
writes memory other than through its arguments. The sine function it calls
leaves a scratch pair of words (`D_8003CC90`, `D_8003CC94`); see [A] below.

### Type (R-5.4)

`Vec2` is **new**: the catalogue had no two-component vector (the only
`f32[2]` in it is a field of the pad data in `bt_input::controller`). The
fragment `integration/types.toml` adds the entry (module `bt_core::math`,
struct of two `f32`, size 8). The original has no type for it: the pointers
are `u8 *`, `f32 *` and `f32[3]`. It lives in `bt_core::math::vec2`, next to
the functions, as `Vec3` lives in `vec3`.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800F2290` | `cross` | 2D cross product `a.x * b.y - a.y * b.x` |
| `func_800F22B4` | `set_direction_from_angle` | `out = (sin angle, cos angle)`, the angle in degrees |
| `func_800F22EC` | `length` | `sqrt(y * y + x * x)`; returns the value |
| `func_800F2320` | `octagon_length` | `|x| + |y| - min(|x|, |y|) * 0.41421357`; no caller |
| `func_800F2388` | `subtract` | `out = a - b` |
| `func_800F23AC` | `set_perpendicular` | `out = (y, -x)` |

### Verification

The unit has no state and no ROM words. The code outside the TU runs for real
on both sides (R-7.4), named per function in `allow`: `sqrtf`, `mlAbsF` and, for
`func_800F22B4`, the sine unit of core1 (`func_800137AC`, `func_800137F4`,
`func_80013788`, `func_800137C4`, `func_80013818`, as in `vec3.toml`). The sine
table is ROM content (D-18): the oracle test installs it from the build before
the first case.

| Original | Rust | Cases | Traps | Mismatches | With the B-10 values on |
|---|---|---:|---:|---:|---:|
| `func_800F2290` | `cross` | 669 | 0 | 0 | 0 of 669 |
| `func_800F22B4` | `set_direction_from_angle` | 524 | 30 | 0 | 89 of 644 |
| `func_800F22EC` | `length` | 514 | 0 | 0 | 0 of 514 |
| `func_800F2320` | `octagon_length` | 508 | 0 | 0 | 8 of 514 |
| `func_800F2388` | `subtract` | 598 | 0 | 0 | 66 of 1,852 |
| `func_800F23AC` | `set_perpendicular` | 604 | 0 | 0 | 0 of 604 |

**Traps.** The 30 traps are the float-to-int stop in the sine of
`func_800F22B4` (an angle of 2^31 turns or more, the special values 773094113280
and -773094178816 and their combinations). The Rust function panics there and
the runner compares the kind and the address of the trap and the output array
after it: the call of the sine comes before the two stores, so nothing is
written, and a mutation that stores earlier is caught (see the mutation check).

**The B-10 values** (just above the smallest normal float) are on by default
and switched off, each with a reason in the specification, for the three
functions that diverge (`func_800F22B4`, `func_800F2320`, `func_800F2388`). The
test `the_b10_values_alone_explain_the_differences` runs the specification
without the switches, counts the cases that differ (the last column) and checks
that every one of them holds such a value among its inputs. `func_800F22B4`:
the angle times 1/360 in the sine is subnormal, the console flushes it and goes
on, the port's truncation panics (the effect listed for the trig helpers).
`func_800F2388`: a difference of two operands just above the minimum, such as
1.25 times it minus it, is subnormal and flushed. `func_800F2320`: the smaller
magnitude times 0.4142 is subnormal and flushed. The reachability and the rows
for `DEVIATIONS.md` §5 are in the fragment `deviations_sec5.md`; the author
decides, as for the other B-10 cases.

### What the oracle test adds to the specification

`tests/vec2.rs` has a third test, `explicit_cases_match_the_original`: every
combination of ten values {0, -0, 1, -1, 2, -2, 3, 4, 0.5, 10000} over the
components of the vector inputs (10,000 pairs for `cross` and for `subtract`,
100 vectors for `length`, `octagon_length` and `set_perpendicular`), and twelve
angles on the axes and between them for `func_800F22B4`. The specification's
special values put one value in both components of an array and the random
draws take a special value per component only one time in four, so the two
magnitudes of the octagon on both sides of their comparison, and every sign of a
zero (the perpendicular's negation gives the other zero), are rare there. The
observations are compared as printed, so `-0.0` and `0.0` differ.

### Mutation check

74 single changes (`workers/w1/scripts/mutate.py`, not part of the repository),
each built and run against the three oracle tests: for `cross` the sign, the
product pairs and the operand order; for `set_direction_from_angle` the two
stores swapped, doubled, negated or missing, the angle negated or shifted,
radians for degrees, and a store before the sine (the trap must write nothing);
for `length` the sign, repeated components, the missing root, the components
read from the wrong place; for `octagon_length` the comparison (`>`, `<=`,
`>=`), the larger for the smaller, every operator, the regrouping, the factor
(missing, 0.4142, 0.5, one ulp up and down), and the two absolute values; for
`subtract` and `set_perpendicular` every operand order, sign, component and
store.

**Result: 71 caught, 3 survive, 0 did not build.** The survivors are equivalent:
- `cross` with the operands of both products swapped (`b.y * a.x`): a product
  commutes;
- `length` with `x * x + y * y` for `y * y + x * x`: a sum commutes;
- `octagon_length` with `<=` for `<`: on equal magnitudes both pick the same
  value.

The factor one ulp up and down are caught, so the constant is exact. No gap
was found in the tests, so none had to be closed.

### Findings

- **[D]** `func_800F22EC`: declared `void` and drops the result of `sqrtf`, but
  its one caller (`core2/1EEF790.c`, the 2D spring approach) declares it `f32` and
  uses `$f0`, where the root is left. The mapping note already says it should
  return the length; the port does, and the runner compares the float result
  register. The parameter is `u8 *` and holds two floats.
- **[D]** `func_800F2290` (`u8 *`) and `func_800F2320`, `func_800F2388`,
  `func_800F23AC` (`f32[3]`, two floats read and written; the callers pass
  `f32[2]`). `func_800F2388` and `func_800F23AC` have no declared type (K&R
  `int`) and return nothing. The specification uses `f32[2]`.
- **[D]** The mapping evidence calls `D_80125EE0` a constant that `func_800F2320`
  reads. In the C it is the literal `0.41421357f` (`sqrt(2) - 1`); the port has
  it as a constant with the alias (R-1.10: a literal of the C is code), as
  `vec3` does for `D_80125EA0`. The evidence also lists `core2/1EEF790.c` as the
  only caller; `overlays/db/shift.c` and `overlays/ch/waterfall/fx.c` call
  four of the six functions, and `func_800F2320` has no caller.
- **[A]** The sine of `func_800F22B4` leaves its pair in two global words
  (`D_8003CC90`, `D_8003CC94`), which `func_80013788` reads for the cosine. The
  port has no such words and takes both values from one `SinCos`; nothing in the
  TU reads the pair afterwards, and the one caller (`overlays/ch/waterfall/fx.c`)
  passes the output on only. The pair is what `trig.toml` compares.
- **[A]** B-7: a NaN or subnormal operand stops the game on the console; the
  Rust functions compute a value. The ranges keep both out (the B-10 values are
  normal floats), and neither can arise from arithmetic in a running game.
- **[A]** `sqrtf` is libultra's `sqrt.s` and `f32::sqrt` is the same correctly
  rounded square root: the oracle runs `sqrtf` for real on every case of
  `length` and agrees.
- **[E]** Free functions with the destination as an argument, not `Vec2`
  methods (the mapping note says "becomes `Vec2` methods"): the unit merges with
  `core2/1EC8070.c` in the mapping, and `vec3` uses free functions with the same
  shape, so the two libraries read alike. A method would call the same code.
- **[E]** `length` returns the root that the C drops (see the [D] finding).
- **No caller:** `func_800F2320` (`octagon_length`), searched in the decomp at
  `dd255b2`. It is ported and compared like the others.

### Decisions to check

1. **Type location and shape.** `Vec2` is a struct in `bt_core::math::vec2`
   with free functions (see [E]). `vec3::xz_to_vec3` (`func_800EE8E8`) still
   takes its `f32[2]` as `&[f32; 2]`; it could take `&Vec2` now. Not changed
   here, because that port is verified and its report says why.
2. **Catalogue entry `Vec2`** (R-5.4): new, `source = "local-matches"`, no `origin`
   (the decomp has no such type).
3. **B-10.** Three functions get a `b10` switch with a reason; the rows for
   `DEVIATIONS.md` §5 are proposed as "deviation, the author decides".
   Reachability is **latent** for `func_800F22B4` and **unreachable** for the
   other two.

### Open questions

None.
