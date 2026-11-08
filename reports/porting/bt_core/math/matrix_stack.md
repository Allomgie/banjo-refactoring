## Findings: bt_core::math::matrix_stack (from core1/mlmtx.c and core1/mtx_asm.s)

Ported: the 26 functions of `core1/mlmtx.c` that the mapping gives to
`bt_core::math`, and the two entries of the hand-written assembly unit
`core1/mtx_asm.s` that the mapping names (`mlMtxTranslate`,
`mlMtxScale_xyz`), as methods of `MatrixStack` in
`crates/bt-core/src/math/matrix_stack.rs`. `MatrixStack` owns the two globals
of the original (the 31 matrices `D_8007B4F0` and the pointer `s_mtx_stack`,
held as an index). The two functions of the C file that the mapping gives to
`bt_render::gfx` (`mlMtxApply`, `func_80018BC4`) are left alone;
`integration/deferred.toml` has an entry for them. Every public item carries
its `#[doc(alias)]`. The specification is
`verification/specs/bt_core/math/matrix_stack.toml`; adapter and tests are
`port_tests/src/matrix_stack.rs` and `port_tests/tests/matrix_stack.rs`.

Status: compared in the MIPS runner (2026-11-08, decomp `dd255b2`): 75,030
cases over the three states below, 5,075 of them ending in the original's
float-to-int trap, without a mismatch (details under Verification). The TU
stays `in_progress`: the two renderer functions are left (the four more assembly functions that were in Q are ported, see the last section).

Dependencies: only ported code: `matrix::multiply`, `matrix::copy`,
`matrix::set_translation`, `matrix::transform_point_row_vector`,
`matrix::transform_direction_column_vector`, `trig::sin_cos_degrees`
(`func_800137F4` and `func_80013788`), `float::truncate_to_i32`.

Verification kind `snapshot` confirmed (R-6.5), `verification_source = "auto"`
removed: the TU has global state (the stack and its pointer), which the
specification sets and compares, so `pure` was wrong.

### Types (R-5.4)

One new type: `MatrixStack` (`integration/types.toml`, `naming =
"provisional"`: the name is the port's, from the mapping note), which gathers
the globals `D_8007B4F0` and `s_mtx_stack`. The element is the existing
`Matrix4F` (`Mat4`); the vectors are `Vec3` and `IntVec3`. Helpers that are not
original functions: `MatrixStack::new`, `from_parts`, `entries` and `top_index`
(for the adapter and for restoring a state).

### Names

| Original | Rust (`MatrixStack::`) | What it does |
|---|---|---|
| `mlMtxGet` | `get` | copies the top matrix out |
| `mlMtx_get_stack_pointer` | `current` | the top matrix (a reference) |
| `func_80018BB4` | `previous` | the matrix below the top |
| `func_80018C50` | `premultiply` | `top = mtx * top` (via `matrix::multiply`) |
| `mlMtxPop` | `pop` | |
| `mlMtx_push_duplicate` | `push_duplicate` | no caller |
| `mlMtx_push_translation` | `push_translation` | pushes the identity with a translation |
| `mlMtx_set_translation` | `reset_to_translation` | empties the stack, one translation matrix |
| `mlMtxSet` | `reset_to` | empties the stack, one copy of a matrix |
| `mlMtxRotPitch`, `mlMtxRotYaw`, `mlMtxRotRoll` | `rotate_pitch`, `rotate_yaw`, `rotate_roll` | one private routine, `rotate_rows`, on rows (1,2), (2,0), (0,1) |
| `mlMtxRotatePYR` | `rotate_yaw_pitch_roll` | yaw, then pitch, then roll |
| `mlMtxScale` | `scale_uniform` | thin wrapper of `scale_xyz` |
| `mlMtxScale_xyz` (asm) | `scale_xyz` | |
| `mlMtxTranslate` (asm) | `translate` | translation in the local frame |
| `func_800191F8` | `set_translation` | writes the translation row |
| `func_80019224`, `func_800193C4`, `func_80019480` | `transform_point` | one function for three copies |
| `func_800192FC` | `transform_direction_column_vector` | transposed 3x3 part, no translation |
| `func_8001953C` | `transform_box_bounds` | bounds of the 8 transformed corners; no caller |
| `func_80019750` | `apply_transform` | position, yaw/pitch/roll, scale, -pivot |
| `func_8001980C` | `apply_inverse_transform` | pivot, 1/scale, roll/pitch/yaw negated, -position |
| `func_800198D4` | `translate_then_rotate` | position, then roll, pitch, yaw |
| `func_80019924` | `inverse_translate_then_rotate` | |
| `func_80019994` | `rotate_about_point` | |
| `func_80019A10` | `inverse_rotate_about_point` | |

### Verification

The state of the specification is the block of 31 matrices (`D_8007B4F0`, each
element in +-1000 with 0, -0, 1, -1 drawn per element) and the pointer
`s_mtx_stack`. A random `u32` is no valid pointer and the harness cannot draw
one in steps of 64, so the range of the word is the single address of index 1
(three quarters of the cases) and its special values are the addresses of
indices 1 to 29 (a quarter of them). The ends are out of that state on purpose:
the original does not stop there and the port panics (G below). The oracle test
therefore runs three times, with the same specification:

1. the pointer on indices 1 to 29: the 28 functions, 26,010 cases, 1,704 traps;
2. the pointer on index 0 (bottom), without `mlMtxPop` and `func_80018BB4`
   (25,010 cases, 1,686 traps);
3. the pointer on index 30 (last), without the two pushes (24,010 cases, 1,685
   traps).

Per function, the run with the pointer on indices 1 to 29 (the two ends have
the same size and the same result: 0 mismatches):

| Function | Cases | Traps | Mismatches |
|---|---|---|---|
| `mlMtxGet` | 500 | 0 | 0 |
| `mlMtx_get_stack_pointer` | 500 | 0 | 0 |
| `func_80018BB4` | 500 | 0 | 0 |
| `func_80018C50` | 500 | 0 | 0 |
| `mlMtxPop` | 500 | 0 | 0 |
| `mlMtx_push_duplicate` | 500 | 0 | 0 |
| `mlMtx_push_translation` | 1,500 | 0 | 0 |
| `mlMtx_set_translation` | 1,500 | 0 | 0 |
| `mlMtxSet` | 500 | 0 | 0 |
| `mlMtxRotPitch` / `Yaw` / `Roll` | 513 each | 24 / 15 / 23 | 0 |
| `mlMtxRotatePYR` | 716 | 223 | 0 |
| `mlMtxScale` | 506 | 0 | 0 |
| `func_800191F8` | 1,500 | 0 | 0 |
| `func_80019224` / `func_800193C4` | 570 each | 0 | 0 |
| `func_800192FC` | 504 | 0 | 0 |
| `func_80019480` | 564 | 0 | 0 |
| `func_8001953C` | 525 | 249 | 0 |
| `func_80019750` (8 entries) | 4,640 | 586 | 0 |
| `func_8001980C` (8 entries) | 4,512 | 266 | 0 |
| `func_800198D4` | 521 | 104 | 0 |
| `func_80019924` | 521 | 58 | 0 |
| `func_80019994` | 521 | 104 | 0 |
| `func_80019A10` | 521 | 52 | 0 |
| `mlMtxTranslate` (asm) | 564 | 0 | 0 |
| `mlMtxScale_xyz` (asm) | 716 | 0 | 0 |

What the specification adds to the usual shape:

- The compared state is all 31 matrices and the pointer, so a write above the
  top, a missing pointer move or a partial write before a trap shows up.
- `func_80019750` and `func_8001980C` skip a part for a `NULL` pointer
  (position, rotation, pivot). The format cannot give an array input a `NULL`,
  so each has eight entries, one per choice, and a `NULL` is a `u32` input
  fixed at 0. All eight call one Rust function (`Option<&Vec3>`).
- The rotation specials put the number of turns on both sides of the `i32`
  limit, so the traps of the composite functions leave the earlier parts
  applied on both sides.
- `func_8001953C` has integer specials up to the `s32` limits (230 to 249 of
  its 525 cases trap) and 275 or so that do not.
- `in_place_calls_match_the_port` (a test next to the main one) calls
  `func_80019224` and `func_800192FC` of the original with one array as input
  and output, as 11 TUs do, and compares with the port on a copy: 2 x 500
  cases, no mismatch.

B-10: the special values just above the smallest normal float stay on in the
functions that showed no difference: the pointer and copy functions, the
pushes, pops and resets, `func_800191F8`, `func_80019224`, `func_800193C4` and
`func_8001953C` (0 of about 500 to 1,500 cases per function). They are off,
with a reason in each entry, in 15 functions, where a case with such a value
differs. With the values on, for the pointer in the middle of the stack:
`mlMtxRotPitch` 55 of 519 cases, `mlMtxRotYaw` 43, `mlMtxRotRoll` 50,
`mlMtxRotatePYR` 1,248 of 1,952, `mlMtxScale` 1 of 512, `mlMtxScale_xyz` 2 of
2,228, `func_80019480` 8 of 7,500, `func_800198D4` 254 of 599, `func_80019924`
228, `func_80019994` 244, `func_80019A10` 243, the eight entries of
`func_80019750` 7,367 of 17,200 and of `func_8001980C` 6,777 of 16,000; at the
two ends `mlMtxTranslate` differs in 2 of 3,000 and `func_800192FC` in 1 of
1,140. With the values off none of the cases differs (checked on a copy of the
specification with `b10` on every function: 0 mismatches), so every difference
holds such a value. Three kinds:

- an angle just above the smallest normal float: the angle times 1/360 inside
  the sine is subnormal, the console flushes it and goes on, the port's
  `truncate_to_i32` panics (the effect of the trig helpers);
- a product of a tiny scale, position or direction component with a factor
  below 1;
- the reciprocal of a tiny scale (about 8.5e37) in `func_8001980C`: its
  products with the matrix overflow or multiply a zero by infinity, an invalid
  operation, which stops the console.

The matrices of `get`, `premultiply` and `reset_to` are struct inputs, whose
elements come from the layout (+-1000 with four specials) and are never
tiny, so the B-10 values are not among their inputs: the same exposure as in
`matrix::multiply`, not exercised ([A]).

Rows are in `integration/deviations_sec5.md` (reachability: latent for the
angles, unreachable for positions and directions, unknown for the scale).

### Mutation check

261 mutants of the code part of `matrix_stack.rs` (the driver is
`scripts/mutate.py` in the worker directory, run on a copy of both
repositories): every arithmetic operator, comparison, assignment operator,
literal, unary minus and statement, plus about 90 hand-written changes (rotation
rows and signs, sine and cosine swapped, order of the rotations in each
composite function, negations of positions, pivots and angles, the scale
check, capacity and assertions, the corner bits and the min/max logic of the
box, wrong matrices and wrong destinations). 5 did not build; of the other
256, the oracle tests killed 237. 19 survived the oracle:

- 6 are killed by the unit tests of the module: the ends of the stack, which
  the oracle cannot reach by design (`new` starting at index 1, the push
  capacity checked at `+ 0` and `+ 2`, the assertions of `pop` and `previous`,
  the one of `from_parts`). Two unit tests were added for the ones that no
  test had (`from_parts_rejects_a_top_outside_the_stack`,
  `previous_of_the_bottom_panics`).
- 13 are equivalent:
  - `[Vec3::ZERO; 9]` for the corners: the ninth element is corner 0 again
    (`8 & 7 == 0`);
  - `<` to `<=` in the two box comparisons: at equality the stored value is
    the truncation of a float that is the integer already stored;
  - the box loop including the first corner twice, and the maximum test not
    being an `else` (after a new minimum the corner is not above the
    maximum);
  - `scale != 1.0` to `!= 0.0` in the inverse placement: the spec has no
    scale of 0 there (the original traps on the products with infinity);
    and `scale_uniform(scale)` without the skip in `apply_transform`: a
    multiplication by 1.0;
  - the translation row scaled by 1.0 in `scale_xyz`;
  - `push_translation` starting from a copy of the top instead of zeros (the
    identity fill overwrites it), and the two reset functions writing
    `entries[self.top]` right after setting the top to 0;
  - two hand-written mutants whose search text matched a comment or a no-op
    (`sin`/`cos` swapped in the doc of the rotation, "pivot first").

No gap was left to close.


### Findings

- **[G, unknown]** The stack has no bounds check (`mlMtx_push_duplicate`,
  `mlMtx_push_translation`, `mlMtxPop`, `func_80018BB4`, and the pushes of the
  assembly unit): the pointer `s_mtx_stack` lies directly behind the last of
  the 31 matrices (`0x8007BCB0 = 0x8007B4F0 + 31 * 0x40`), so a 32nd push
  overwrites the pointer itself and the words behind it, and a pop of the
  bottom matrix moves the pointer in front of the array. The port panics. The
  render code nests a few levels per model; the depth of the deepest model
  tree was not traced. Rows in `integration/deviations.md`.
- **[G, unknown]** `s_mtx_stack` is `NULL` until the first reset, and every
  function stops on the null pointer before that. The callers call a reset
  (`func_80019CD4`, `mlMtxSet`) before they use the stack, as far as read; the
  port starts at the bottom of a stack of zero matrices. Row in
  `integration/deviations.md`.
- **[G, unknown]** `func_8001980C` with a scale of exactly 0: the reciprocal is
  infinite and the products with the matrix are invalid operations, which stop
  the console; the port yields NaN (B-7). Row in `integration/deviations.md`.
- **[D]** The header `core1/mlmtx.h` declares nine functions that no file
  defines (names of Banjo-Kazooie's library), while four hand-written
  functions of the unit have no name; `func_80019224` and `func_800192FC` read the
  input into a local, their siblings `func_800193C4` and `func_80019480` do
  not (the same computation otherwise). Rows in
  `integration/decomp_notes.md`.
- **[B-10]** rows in `integration/deviations_sec5.md` (three rows, 15
  functions).
- **[Q]** `core1/mtx_asm.s` has four more hand-written functions that no mapping
  entry names (the non_c entry says "mlMtxTranslate, mlMtxScale_xyz"):
  `func_80019AA0` (pushes the product of two matrices; it sets Status.FR with
  `mtc0`, which the runner may not model), `func_80019BB8` (the same product in
  place), `func_80019CD4` (resets the stack to the identity matrix; 36 call
  sites) and `func_80019D78` (builds a rotation matrix from three angles with
  the sine unit). They work on this stack and belong in this module; they are
  not ported, and the mapping has no entry to defer them under. The author
  decides whether to extend the non_c entry and port them (the first two use
  coprocessor-0 instructions, so the runner needs a look first). In the TU's
  `open_questions`.
- **[Q]** The render code passes `mlMtx_get_stack_pointer` and `func_80018BB4`
  to callbacks (`func_8010F070`, `D_8012CEC4`), which may write through them.
  The port returns shared references; a mutable accessor follows with the
  callbacks, if one writes. In `open_questions`.
- **[A]** The oracle cannot reach the ends of the stack with the functions that
  panic there (see Verification); the ends are checked for the other
  functions, and the panics by unit tests.
- **[A]** The sine pair of words `D_8003CC90` and `D_8003CC94` is written by
  the original's rotations and is not compared (the port has no such words);
  the only reader (`func_80013788`) reads it straight after the call that wrote
  it.
- **[A]** B-10 values are not among the inputs of the matrices that arrive as
  struct inputs (see above).
- **[E]** The decisions are in the module doc: the stack as a struct with an
  index, the capacity and the initial state, pointers as references, the
  merged point transforms, the thin wrapper for `mlMtxScale`, `Option` for the
  `NULL` parts, the reciprocal computed once, the shared rotation routine.
- No caller in the game: `mlMtx_push_duplicate`, `func_8001953C`.

### Decisions to check

- The panics at the ends of the stack and the start state (zero matrices
  instead of a null pointer): the port's choice, listed as deviations.
- `MatrixStack` as the owner of the stack, with `current` and `previous` as
  references, and the helper methods `from_parts`, `entries` and `top_index`.
- Merging `func_80019224`, `func_800193C4` and `func_80019480` into one
  function, and `func_800192FC` into `transform_direction_column_vector`
  (guide 6.7); callers that transform in place copy first.
- B-10: off for 15 functions with the reasons given; the scale rows are
  "unknown".
- Whether the four other functions of the assembly unit belong in this module.

### Open questions

The four assembly functions, the mutable accessor, and the reachability of the
ends of the stack and of a tiny scale (all in the TU's `open_questions`).

## The four other functions of core1/mtx_asm.s (added 2026-11-08, worker w9)

The author decided (2026-11-08) that the four hand-written functions that no
mapping entry named belong to `MatrixStack`; they are ported now, so all six
functions of the unit are in this module. The Q finding above is resolved.

| Original | Rust | What it does |
|---|---|---|
| `func_80019AA0` | `MatrixStack::push_product(outer, inner)` | pushes `inner * outer` (inner applied first): three-term sums `(a*x + b*y) + c*z`, the translation row with `outer`'s translation added last, fourth column `(0, 0, 0, 1)`; the fourth columns of the inputs are not read |
| `func_80019BB8` | `MatrixStack::premultiply_rotation(&Mat3)` | `top[0..3][0..3] = rotation * top[0..3][0..3]` in place; the translation row and fourth column stay |
| `func_80019CD4` | `MatrixStack::reset_to_identity` | pointer to the bottom, identity there (36 call sites) |
| `func_80019D78` | `MatrixStack::rotation_from_pitch_yaw_roll(dst, pitch, yaw, roll)` | associated function: rotation matrix of three angles in degrees into `dst`; does not touch the stack; no caller |

Why not `matrix::multiply`: the two products sum three terms without a 0.0
start (a start of 0.0 changes the sign of a zero result) and never read the
fourth column or `inner[3][3]`; `multiply` sums four terms from 0.0. They have
loops of their own in the original's order. `reset_to_identity` is the same
state as `reset_to_translation(0, 0, 0)` and is a separate method for clarity.

### Check of the runner for the Status.FR write (done first)

`func_80019AA0` and `func_80019BB8` do `mfc0 Status`, set bit 26 (FR), `mtc0`,
run the loop and clear the bit again. The runner runs both: no
`Unimplemented`, no reserved-instruction or coprocessor exception, the run
returns, and the results equal the port bit for bit. A test of its own
(`the_fpu_mode_switch_of_the_asm_products_runs`, fixed matrices, direct calls)
fails with a clear message if that ever stops being true. **What the oracle
cannot see [A]:** the tests cannot read Status, so they do not prove that the
runner models the FR bit (QEMU/Unicorn may accept the write and ignore it). It
does not matter for these functions: they use single-precision loads, `mul.s`,
`add.s` and `swc1` on separate registers only, no double or paired access, so
the results are the same with FR = 0 or 1. A run that stops inside the FR
window is covered by the runner's CPU restore (`reset` and the call after a
run that stopped midway restore the clean context, Status included); nothing
in these functions can stop midway for the matrices the specification draws.
Nothing in `runner/` needed a change.

### Specification and verification

Four entries appended to `matrix_stack.toml`. The state is the stack and its
pointer as before. `func_80019AA0` takes two `Matrix4F*`, whose fourth columns
are random so that "not read" is compared; `func_80019BB8` takes `f32[9]` in
+-1 (a quaternion's matrix, the two callers in `core2/1E875C0.c`);
`func_80019D78` takes a `Matrix4F*` destination that starts random (so the
unwritten `m[3][3]` is compared) and three angles as the rotations do
(+-720 with the trap specials), `allow = ["func_800137AC", "func_80013818"]`,
`traps = "float_to_int"`.

| Function | Cases (1-29 / bottom / last) | Traps | Mismatches |
|---|---|---|---|
| `func_80019AA0` | 500 / 500 / not run (a push at index 30 overwrites `s_mtx_stack`; the port panics) | 0 | 0 |
| `func_80019BB8` | 510 / 510 / 510 | 0 | 0 |
| `func_80019CD4` | 500 / 500 / 500 | 0 | 0 |
| `func_80019D78` | 843 / 843 / 843 | 315 / 321 / 321 | 0 |

The oracle test of the ends of the stack skips `func_80019AA0` in the "last"
run. Unit tests (12) cover the products against `matrix::multiply`, the
summation order with values where the order shows, the sign of a zero sum, the
unread fourth columns, the full stack, the identity reset, the rotation against
the three single rotations, the 90-degree case, the unwritten corner and a
trap leaving `dst` alone.

B-10: the four stay on, except `func_80019D78`, which has the angle effect of
every rotation (the angle times 1/360 is subnormal for an angle just above
1.2e-38; the console flushes it, the port's `truncate_to_i32` panics). On a
copy of the specification with the values on: 1,331 of 2,697 cases differ
(921 trap in the original) against 0 of 843 with them off. The matrices of
`func_80019AA0` are struct inputs, whose elements are never tiny (as for
`premultiply`); the `f32[9]` of `func_80019BB8` gets the tiny values in all
elements at once and showed no difference (a tiny factor times a stack element
is still normal). Row in `deviations_sec5.md`, reachability unreachable (no
caller of `func_80019D78`).

### Mutation check (the four functions)

183 mutants of the code of the four functions (every `+ - *`, comparison,
literal, assignment operator, deleted statement, plus 24 hand-written ones:
sum orders, 0.0 start, transposed reads, sine/cosine and angle swaps, the
corner and fourth column, the capacity check). 6 did not build (an index of 4
in a `[f32; 4]`). Of the other 177: 170 killed by the oracle, 5 by the unit
tests (the capacity check of `push_product`, which the oracle cannot reach by
design), 2 survived:

- "identity at the old top": `reset_to_identity` writing to `entries[self.top]`
  after `self.top = 0` is the same thing (equivalent);
- "no-op translation" (`+= x * 1.0 + 0.0`): not equivalent for a negative
  zero. The oracle's random matrices never made the sum `-0.0` with
  `outer[3][j]` = `-0.0`; this was a real gap and is closed by the unit test
  `push_product_keeps_the_sign_of_a_negative_zero_sum`.

### Findings (new)

- **[D]** `func_80019D78` never writes `m[3][3]` (zeroes `m[3][2]` twice and
  loads a 1.0 it does not store). Reproduced; no caller. Rows in
  `integration/deviations.md` and `decomp_notes.md`.
- **[D]** `func_80019AA0` / `func_80019BB8` clear Status.FR unconditionally;
  `func_80019BB8` takes a packed `f32[3][3]`. `decomp_notes.md`.
- **[A]** The oracle does not prove that the runner models Status.FR; the
  results do not depend on it (see above).
- **[A]** `func_80019AA0` with `outer` or `inner` lying on the new top slot
  (aliasing) is not covered: the harness passes separate objects, and the
  callers pass a global copy and a bone matrix.
- **[B-10]** `func_80019D78`, unreachable (row in `deviations_sec5.md`).

### Notes for the mapping (cannot be a fragment: non_c entry)

`[[non_c]] unit = "mtx_asm"`, new `note`: "The matrix stack of mlmtx.c
(bt_core::math::matrix_stack), all six functions ported and compared in the
runner without a mismatch: mlMtxTranslate (translate), mlMtxScale_xyz
(scale_xyz), func_80019AA0 (push_product), func_80019BB8
(premultiply_rotation), func_80019CD4 (reset_to_identity), func_80019D78
(MatrixStack::rotation_from_pitch_yaw_roll; no caller; never writes m[3][3])."
For `core1/mlmtx.c` the fragment `integration/mapping.toml` has the new
`rust_notes` and `open_questions` (the question about the four functions is
removed); the TU stays `in_progress` (the renderer's two functions).
