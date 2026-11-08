## Findings: bt_core::math::quaternion (from core2/1EB2EF0.c and the assembly unit core2/1EB2C90)

Ported: all 9 functions of `core2/1EB2EF0.c` and the 3 functions of the
hand-written assembly unit `core2/1EB2C90` (`[[non_c]]` of the mapping, no
status field, so no fragment for it: it is ported and verified here), as free
functions in `crates/bt-core/src/math/quaternion.rs`. The names are in the
module and in the specification `verification/specs/bt_core/math/quaternion.toml`;
every function carries its `#[doc(alias)]`.

Status `verified` (compared in the MIPS runner, 2026-11-08, decomp `dd255b2` as
pinned in the runner's build): every function against the original, driven by
the specification and by explicit cases. 11,040 specification cases (452 of
them ending in the original's float-to-int trap) and 47,068 explicit cases,
without a mismatch. The matrix types are those of `bt_core::math::matrix`
(`Mat4`, `Mat3`), used as they are; `matrix.rs` is not touched.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800D9600` | `copy` | 716 | 0 | 0 |
| `func_800D9624` | `conjugate` | 780 | 0 | 0 |
| `func_800D965C` | `to_matrix4` | 705 | 0 | 0 |
| `func_800D97E8` | `equal` | 800 | 0 | 0 |
| `func_800D9888` | `slerp` | 1,883 | 154 | 0 |
| `func_800D9AD4` | `slerp_shortest` | 1,883 | 128 | 0 |
| `func_800D9C34` | `set_identity` | 700 | 0 | 0 |
| `func_800D9C4C` | `is_identity` | 710 | 0 | 0 |
| `func_800D9CE8` | `to_matrix3` | 705 | 0 | 0 |
| `func_800D93A0` (asm) | `from_euler_degrees_yxz` | 711 | 80 | 0 |
| `func_800D952C` (asm) | `from_euler_degrees_zyx` | 711 | 90 | 0 |
| `func_800D9470` (asm) | `multiply` | 736 | 0 | 0 |

### Explicit cases (the oracle test, `tests/quaternion.rs`)

The random draws of the specification do not form the identity, a pair that is
equal in all but one component, a dot product on a threshold, or a tie, so the
test adds cases and runs them through both sides:

| Original | Explicit cases | What they hold |
|---|---:|---|
| `func_800D97E8` | 43 | equal pairs; each component alone different by a float, by sign, by a signed zero |
| `func_800D9C4C` | 33 | the identity, signed zeros, each component a float (or the smallest normal and subnormal floats, for a zero) away |
| `func_800D9AD4` | 16,149 | ties of the shortest-path test (dot product 0 and a rounding step from it); the 80 floats around each interpolation threshold, 1 - 1e-5 and -1 + 1e-5; 3,000 unit pairs; 12,000 nearly equal and nearly opposite pairs; 300 near-orthogonal pairs whose decision depends on the grouping of the four squares |
| `func_800D9888` | 15,513 | the same without the near-orthogonal pairs |
| `func_800D965C`, `func_800D9CE8` | 3,006 each | 3,000 unit quaternions, the axis rotations and the identity |
| `func_800D9470` | 3,018 | 3,000 unit pairs, products with the identity and with the same quaternion |
| `func_800D93A0`, `func_800D952C` | 3,150 each | 3,000 random angle triples in +-360 degrees, whole degrees and table cells |

A second test counts, with the `b10` switches removed, the cases that differ
and checks that each holds a B-10 value (below), and a third checks that the
fuzz codec reads back every seed of the specification (2,641 seeds). The
threshold `D_80125D20` is checked against the build's word.

### Mutation check

353 deliberate changes (`workers/w2/scripts/mutate.py`, not part of the
repository), each built and run against the specification run and the explicit
cases of the oracle test: for every function, every store dropped or sent to
another component, every source component replaced, every sign of every
term, every operand order of a subtraction, every comparison (`==` for `!=`,
`<=` for `<`, `>`, `>=`, `&&` for `||`, a comparison dropped or bitwise), the
regrouping of every sum of four, the constants (threshold, 90 degrees, the
2 of the matrix scale, the 0.5 of the half angles, zero or one in the matrix
corner, the signed zeros of the identity), the argument of every sine and
arccosine (radians for degrees, the other angle, the other weight), the
fixed turn of the opposite case, the negation of the shortest path, and the
order of the Euler products.

**Result: 347 caught, 6 survive, 0 did not build.** The first run caught 343 and
showed two gaps and two script errors, all closed:
- Two changes of the 4×4/3×3 element `xz - wy` were not applied (my search text
  did not match); applied again, both are caught.
- The regrouping of the four squares of the shortest-path test (two pairs
  added, or the last three first) survived: the squares decide only near a tie.
  The oracle test now searches 40,000 near-orthogonal unit pairs for the ones
  whose decision another grouping flips, and adds 300 of them; both mutations
  are caught now.

Survivors, all equivalent or unreachable:
- `sl_opposite_ge` and `sl_equal_ge` (`>=` for `>` in the two thresholds of
  `slerp`): `1 + dot` and `1 - dot` are exact near the thresholds and multiples
  of 2^-24, and the threshold 1e-5 is not, so the two never compare equal.
  Changes of the threshold itself (1e-4, 1e-6, 2e-5, one ulp up or down) are
  caught: the large ones by the cases around the thresholds, the one-ulp ones
  by the check against the build's word.
- `sl_fallback_sin_w1`, `sl_fallback_sin_w2`, `sl_fallback_sin_swap` (the
  weights of the branch for a sine of exactly zero): with `|dot|` below
  1 - 1e-5 the angle lies between 0.256 and 179.74 degrees, where the
  table's sine is not zero, so the branch is not reached through the table.
  The port keeps it as the original has it.
- `ss_diff_swapped_y` (`q2.y - q1.y` for `q1.y - q2.y`): it is squared.

### Types (R-5.4)

New: `Quaternion` (`bt_core::math::quaternion::Quat`, size 0x10), fragment
`types.toml`. The TU-local `UnkStruct` of `func_800D9C34` (three `s32`, one
`f32`) is a view of it: the catalogue entry names it in `aliases`, so the
classification makes it an alias of `Quaternion` (coordinator's review).

### Shape of the port

- **`Quat`** has named components (x, y, z, w) like `Vec3`, `new`, the constant
  `IDENTITY` and no `Default` (a zero quaternion is not a rotation).
- **Destinations are `&mut`**, as in `vec3`. `slerp` cannot take a destination
  that is also a source (its last case reads `q1` after it has stored); the
  callers do not alias (`blended`, separate pose entries). `multiply` reads all
  eight sources before the first store in the assembly, and the callers use the
  destination as the first source, so a caller copies the first source.
- **One private helper** `rotation_elements` computes the nine rotation
  elements for `to_matrix4` and `to_matrix3` (the 3×3 is the upper left of the
  4×4 with the same formulas). They are not duplicates in the sense of guide
  §6.7, because the destinations differ, so both stay as entries of the
  specification.
- **The two Euler conversions** share the halving and the three sine-cosine
  pairs; the C order is kept (all three halves, then x, y, z).
- **Names of the Euler conversions:** `from_euler_degrees_yxz` is the product
  `qy * qx * qz` of the Hamilton product `multiply`, `from_euler_degrees_zyx`
  the product `qz * qy * qx` (found by composing axis rotations; a unit test
  checks it). The second differs from the first in one sign per term of the
  first two components.

### Findings

- **[D]** `func_800D9600`: no return type and no `return`; the callers declare
  it `void` (with `s32` arguments). The port returns nothing. Row in
  `decomp_notes.md`.
- **[D]** `func_800D9C34` and its local struct `UnkStruct`: a view of the
  quaternion with three `s32` and an `f32`; the function has no caller.
- **[D]** `core2/1EBA250.c`: `func_800D952C` is declared with an `f32[4]`
  second argument; it is the Euler triple (`f32[3]`). `func_800D952C` and
  `func_800D9470` are missing from `include/core2/1EB2C90.h`.
- **[D]** `func_800E0CB4` (`core2/1EBA250.c`): inside the `weight < 0` branch a
  test `weight == -1.0` chooses `func_800D9AD4`, but the same value returned
  above, so the shortest-path variant is dead from this caller. (The porter of
  that TU should know.)
- **[D]** The two matrix functions start with an `if` on the four components
  with an empty body, "needed for the match"; it has no effect and is left
  out. The mapping evidence calls the slerp fallback a 90-degree fallback;
  it is a fixed turn in a plane, see the next finding.
- **[G, unknown]** `func_800D9888` for about opposite quaternions (`1 + dot` not
  above 1e-5): the fourth component of the result is not blended (`dst.w =
  q1.z`), the first three are blended with a quaternion turned through 90
  degrees. Through `func_800E0CB4` it can be reached by a rotation entry whose
  weight is between -1 and 0 and whose quaternion is about 180 degrees from the
  bone's rotation. Not assessed; reproduced. Row in `deviations.md`.
- **No caller:** `func_800D9C34` (`set_identity`), searched in the decomp at
  `dd255b2`. It is ported and compared like the others.
- **[A]** The sine and cosine in the two Euler conversions come from
  `func_800137AC`, which also writes the pair of global words `D_8003CC90` and
  `D_8003CC94` (the cosine and sine of the last angle, the half z). The port
  has no such words, and the oracle does not compare them here. The trig
  report makes the same assumption: every reader of the pair follows a sine
  call in the same function. I did not check the callers of the two conversions
  for a later read of the pair.
- **[A]** `func_800D9470` moves `$f20`, `$f22` and `$f24` through integer
  registers to use them, and the Euler conversions save them on the stack: the
  port has no registers and nothing observes it.
- **[A]** A zero quaternion: the matrix functions get infinity and stop on the
  invalid product of zero and infinity; Rust gives NaN. The ranges keep it out
  (no 0 among the special values of those two). The callers pass unit
  quaternions. The same effect with an array of components of 1e-38 (the square
  underflows to zero) is in the B-10 counts below.
- **[A]** B-7: a NaN or subnormal operand stops the console in the arithmetic
  functions. `equal` and `is_identity` compare floats with `==`: a signaling NaN
  (the TOML NaN is the top mantissa bit set, signaling in the MIPS encoding)
  would stop the console, so NaN is kept out of their ranges; `copy` moves
  words and takes every bit pattern (NaNs, infinities and subnormals are among
  its special values).
- **[A]** Aliasing: the assembly of `func_800D9470` reads all sources before it
  stores, so a destination equal to a source is fine in the original, as the
  callers use it. The harness passes separate arrays, so the oracle did not run
  an aliased call; the port's callers copy the first source. For
  `func_800D9AD4`/`func_800D9888` whether a caller of `core2/1EB93C0.c` passes
  the same pose as destination and source was not checked (in the first two
  cases of `func_800D9888` each component reads only its own index, so the
  original would be fine; the last case is not).
- **[A]** The threshold `D_80125D20` is a label of the data file, not a symbol
  of the build, so the specification cannot name it as a `[[rom]]` word. The
  test reads the word at the address 0x80125D20 of the link map (the start of
  the TU's read-only data, size 0x10) and compares it with `SLERP_EPSILON`
  (0x3727C5AC). A runner that read ROM words by address would let the
  specification say so.
- **[A]** Stores before a trap: `slerp`'s last case stores four components
  before its two sines, as the original does, and the oracle test (built with
  `--release`) agrees on the trap cases (the special t = 1e13). The vec3 report
  observed an optimised build dropping such a store in another function; here
  it did not, but nothing guarantees it, and a stopped game does not read the
  quaternion.
- **[E]** Free functions with the destination as an argument, not methods of
  `Quat` (the mapping note says "replace with glam::Quat or own Quat type"); the
  other maths modules use the same shape, and the sources are read with the
  original's float order (R-4.5a).
- **[E]** `copy`, `equal` and `set_identity` are single statements that the
  derived `Copy`, `PartialEq` and the constant `Quat::IDENTITY` give as well.
  They stay as functions so that each original has a counterpart (guide §6.8);
  the derived `PartialEq` compares as floats, like the original.
- **[E]** The weights and sums of `slerp` keep the original's order; the
  negation of the shortest path is the component-wise negated copy.
- **[E]** `func_800D9C4C` and `func_800D97E8` return `bool`; the build leaves 0
  or 1 in `$v0`, and the specification compares it as `i32` (the adapter turns
  the `bool` into 0 or 1).

### B-10 (flushed subnormal results)

With the `b10` switches removed from the specification, the oracle test counts
the cases that differ; every differing case holds a value just above the
smallest normal float (checked by the test):

| Function | Cases | Differ |
|---|---:|---:|
| `to_matrix4` | 711 | 46 |
| `to_matrix3` | 711 | 44 |
| `slerp` | 33,551 | 14,774 |
| `slerp_shortest` | 33,551 | 13,433 |
| `from_euler_degrees_yxz` | 819 | 194 |
| `from_euler_degrees_zyx` | 819 | 184 |
| `multiply` | 1,708 | 128 |

`copy`, `conjugate`, `equal`, `set_identity` and `is_identity` do not differ.
The effect is the known one: a product or sum that is subnormal on the host is
zero on the console, and for the sine functions (the interpolation weights and
the half angles of the conversions) the port's truncation panics on a
subnormal quotient where the console goes on; for the matrices an array of such
components squares to zero, so the console stops on the invalid product of zero
and infinity where Rust gives NaN. The counts are large for the interpolations
because the B-10 values of `t` combine with every special pair of quaternions.

Reachability, from the callers:
- matrices: unreachable. The quaternions come from the Euler conversion (its
  components are table sines, at least 7e-7 in magnitude when not zero) or are
  stored rotations of a pose.
- Euler conversions and product: latent. The angles are rotations in degrees of
  actors, the camera or a bone; the operands are unit quaternions.
- interpolations: unknown for `t`, the negated weight of a rotation entry of
  the bone override list (`core2/1EBA250.c`: a constant or a script value times
  the list's weight, not all traced); latent for the quaternions. Goes into the
  TU's open questions. Rows in `deviations_sec5.md`.

### Decisions to check

1. **Status `verified`** for `core2/1EB2EF0.c` (all nine functions are ported
   and compared).
2. **`UnkStruct` of `core2/1EB2EF0.c`** is an alias of `Quaternion`
   (`aliases` of the catalogue entry, added in the coordinator's review).
3. **Names:** `Quat` in `quaternion.rs` (not in `vec3.rs`); the Euler
   conversions are named by their product order (`yxz`, `zyx`).
4. **The G row** for the unblended fourth component (reproduced, unknown
   reachability).
5. **B-10 rows** (unknown for `t`): accepted by the standing rule unless the
   author wants the flush emulated.
6. **A zero quaternion** stays NaN in Rust where the console stops (category
   A); no code was added.

### Open questions

- Is `func_800D9888`'s fixed turn for opposite quaternions reached in play
  (through `func_800E0CB4` with a weight in (-1, 0))? Whoever ports
  `core2/1EBA250.c` should trace the rotation entries of `bs/firstp.c`,
  `bs/kaz/torpedo.c` and the others.
- Does any caller of `func_800D93A0` or `func_800D952C` read `D_8003CC90` or
  `D_8003CC94` afterwards?
- Which callers pass the same pose as destination and source to
  `func_800D9AD4` in `core2/1EB93C0.c`?
