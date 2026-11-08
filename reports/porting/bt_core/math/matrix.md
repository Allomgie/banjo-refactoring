## Findings: bt_core::math::matrix (from core2/1ECBCC0.c)

Ported: the 11 matrix functions of the TU (`ml_mtx_color`) as free functions in
`crates/bt-core/src/math/matrix.rs`, in the order of the original. The types
`Mat4` (catalogue entry `Matrix4F`) and `Mat3` come from the coordinator's
skeleton and are unchanged (field `rows`). The 20 colour functions of the TU
are in `bt_core::math::color` (report `color.md`). `func_800F2984` (the
look-at matrix with the reflection `LookAt` struct) is left alone: the mapping
gives it to `bt_render::camera`; `integration/deferred.toml` has an entry for
it. Every item carries its `#[doc(alias)]`. The specification is
`verification/specs/bt_core/math/matrix.toml`; adapter and tests are
`port_tests/src/matrix.rs` and `port_tests/tests/matrix.rs`.

Status: the 11 functions are compared in the MIPS runner (2026-11-08, decomp
`dd255b2`): 22,160 cases, 54 of them ending in the original's float-to-int
trap, without a mismatch; the 22,160 include 1,514 explicit cases of the Euler
angles. The TU stays `in_progress` (`func_800F2984` is left); the fragment
says so.

Dependencies: only ported code: `vec3::normalize` (`func_800EF2A0`),
`trig::sin_cos_degrees`, `cos_degrees`, `arcsin_degrees`, `arccos_degrees`,
`scalar::abs_f32` (`mlAbsF`). The vector copy `func_800EE7F8` is not needed
(the vectors are read directly).

Verification kind `pure` confirmed (R-6.5), `verification_source = "auto"`
removed: the TU defines no global and no function writes memory other than
through its arguments; the sine unit leaves a scratch pair that only
`func_800F254C` reads, straight after the call (see [A]).

### Types (R-5.4)

No new type. `Matrix4F` is `Mat4`; the fragment `integration/types.toml` has
a comment saying so. The vector arguments are `Vec3`; the 4-vector of
`func_800F2D34` is `[f32; 4]` (one function, no catalogue entry); the Euler
angles are a `Vec3` of degrees.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800F23D0` | `transform_point_row_vector` | point times matrix, with the translation row |
| `func_800F2454` | `transform_direction_row_vector` | direction times the 3x3 part (no caller) |
| `func_800F24D0` | `transform_direction_column_vector` | transposed 3x3 part times direction |
| `func_800F254C` | `set_rotation_axis_angle` | rotation matrix from an axis (normalised in place) and degrees |
| `func_800F26B0` | `set_scale` | scale matrix |
| `func_800F2704` | `set_translation` | translation matrix (no caller) |
| `func_800F274C` | `set_identity` | identity |
| `func_800F27D4` | `multiply` | `out = a * b` |
| `func_800F293C` | `copy` | matrix copy |
| `func_800F2C1C` | `euler_angles_degrees` | Euler angles of the rotation part, with the gimbal-lock branch |
| `func_800F2D34` | `transform_vec4` | 4-vector times matrix |

### Verification

Per function (cases of the specification, the traps among them, mismatches):

| Function | Cases | Traps | Mismatches |
|---|---|---|---|
| `func_800F23D0` | 1,100 | 0 | 0 |
| `func_800F2454` | 500 | 0 | 0 |
| `func_800F24D0` | 1,100 | 0 | 0 |
| `func_800F254C` | 708 | 54 | 0 |
| `func_800F26B0` | 8,486 | 0 | 0 |
| `func_800F2704` | 6,500 | 0 | 0 |
| `func_800F274C` | 506 | 0 | 0 |
| `func_800F27D4` | 1,100 | 0 | 0 |
| `func_800F293C` | 560 | 0 | 0 |
| `func_800F2C1C` | 500 (+1,514 grid) | 0 | 0 |
| `func_800F2D34` | 1,100 | 0 | 0 |

B-10: the specification keeps the special values just above the smallest
normal float on for four functions (`func_800F23D0`, `func_800F24D0`,
`func_800F27D4`, `func_800F2D34`: no difference), and switches them off, with
a reason, in `func_800F2454` (1 of 1,100 cases differs with them on),
`func_800F254C` (933 of 2,400) and `func_800F2C1C` (136 of 548); with them off
none differs. The row is in `integration/deviations_sec5.md` (reachability:
unreachable).

What the grid adds: `euler_angles_of_rotation_matrices_match_the_original`
runs matrices built from known angles (the first angle from -90 to 90 degrees,
including every step around the gimbal-lock margin, the other two within 45
degrees) and every step of `m[2][1] = +-(1 - k * 2^-24)` for k = 0 to 4000.
The uniform special values of the specification cannot reach these (they put
one value in all 16 elements). The random elements of `func_800F2C1C` range
over +-0.7 so that the quotients stay inside the arcsine's table (see [G]).

### Mutation check

651 valid mutants of the code part of `matrix.rs`, 3 more did not build:
every arithmetic operator, comparison, literal, array index, row/column swap,
field name, unary minus, operand order and statement, plus hand-written ones
(regroupings of the sums, reversed orders, sine and cosine swapped, negated or
halved angle, missing identity fills, transposed products and stores, `/`
instead of the reciprocal, `arcsin` for `arccos`). 644 were killed by the
oracle tests; 7 survived, all equivalent:
- `m[3][3] = 1.0` deleted in `set_scale` (the identity fill stored it);
- `<` to `<=` at the gimbal margin: `1 - |m[2][1]|` is a multiple of 2^-24
  and `1e-5f` is not, so they are never equal;
- `m[2][1] < 0.0` to `<= 0.0` in the lock branch (`m[2][1]` is +-1 there);
- the factors of `zx` swapped and the addends of `m[0][0]` swapped
  (commutative);
- `1 / |cos|` (the cosine of an arcsine result is not negative);
- the third angle pre-zeroed (overwritten in both branches).

No gap was left to close. The driver is `scripts/mutate.py` in the worker
directory.

### Qwen drafts (O-9)

An open-weight model wrote a first draft of each function; they had been
checked only for compiling and clippy. They were assembled (changes below),
put through the oracle before any fix, and then fixed one by one.

Assembly changes (the fewest to compile together): `Mat4` indexed through
`.rows` in all 11 drafts (`Mat4` has no `Index` impl); the imports and a
module doc; the `pub mod` lines. Nothing else was needed: no helper was
duplicated.

Raw result per function (spec as finally written):

| Function | Raw oracle result | Fixes (category) |
|---|---|---|
| `func_800F23D0` | 0 mismatches | docs: formula and aliasing added; style: locals dropped |
| `func_800F2454` | 0 mismatches | naming (`transform_direction` to `..._row_vector`); style: the copy of the vector dropped; docs: "no caller" added |
| `func_800F24D0` | 0 mismatches | naming (`..._as_column_vector` to `..._column_vector`); docs: the stated use (environment-map UVs) is only the decomp's "probably"; reworded |
| `func_800F254C` | 0 mismatches | naming (`m` to `matrix`); docs: the right-hand-rule claim is now backed by a unit test; style |
| `func_800F26B0` | 0 mismatches | style: the C's store of `m[3][3]` restored; naming of the parameters |
| `func_800F2704` | 0 mismatches | naming (`set_translation_matrix` to `set_translation`); docs: no caller, no return, the call without an argument |
| `func_800F274C` | 0 mismatches | style: the 16 stores became a loop; docs: no return value |
| `func_800F27D4` | 0 mismatches | naming (`multiply_matrices`, `left`/`right` to `multiply`, `a`/`b`); docs: "used by the player shadow object" to the shadow code of `core2/1E7F6A0.c`, and the aliased caller |
| `func_800F293C` | 0 mismatches | naming (`copy_mat4` to `copy`) |
| `func_800F2C1C` | 0 mismatches (my first spec: 374 of 690, all from the spec: random elements in +-1 put the arcsine out of its table, which the original reads past) | types: the output `[f32; 3]` to `Vec3`, destination first; docs: the sign of the lock angle added |
| `func_800F2D34` | 0 mismatches | style: the four lines became a loop in the same order; naming |

Summary: all 11 matrix drafts were right as drafted, the order of float
operations included (no regrouping or operand error in any). The fixes are
naming, docs, style and one type. The first runs showed mismatches only where
my specification was wrong or B-10 applies (with the special values on:
`func_800F2454` 1, `func_800F254C` 933, `func_800F2C1C` 136) and in the
arcsine domain of random matrices. What the drafts' docs got wrong: the use of
`func_800F24D0` (stated as fact) and "player shadow object" for
`func_800F27D4`.

### Findings

- **[G, unknown]** `func_800F2C1C`: the quotients with the cosine are not
  limited, so a rotation matrix near the pole in the first angle and near
  +-90 degrees in the second can reach the arcsine beyond its table (the
  original reads past it; the port panics). Row in
  `integration/deviations.md`.
- **[D]** `func_800F2704` calls `func_800F274C()` without an argument (`$a0`
  still holds the matrix); it and `func_800F274C` return nothing although
  declared `int`/`s32`; `func_800F2C1C` passes a second argument to the
  arccosine; the `s32 in` parameters are pointers; the matrices are `u8 *` in
  three functions; the mapping evidence lists too few callers. Rows in
  `integration/decomp_notes.md`.
- **[B-10]** row in `integration/deviations_sec5.md` (3 functions).
- **[A]** The oracle passes separate arrays, so the aliased calls
  (`func_800F23D0` with `out == in`, `func_800F27D4` with `out == b`) are not
  tested; the port argues from the C, which reads the whole input first. The
  callers copy (documented in the module).
- **[A]** The sine pair of words: only `func_800F254C` reads it, after the
  call that wrote it.
- **[E]** Aliasing, missing return values, the call without an argument: in
  the module doc.
- No caller in the game: `func_800F2454`, `func_800F2704`.

### Decisions to check

- B-10: the special values stay on for the four functions that showed no
  difference and are off for the three that did.
- `func_800F2984` has an entry in `integration/deferred.toml` (module
  `bt_render::camera`); without it the TU would keep a function that is
  neither ported nor deferred.
- The name `transform_direction_column_vector` for the transposed transform.

### Open questions

None beyond the [G, unknown] reachability above (also in the TU's
`open_questions`).
