## Findings: bt_core::math::spatial (from core2/1E7E9A0.c, 1E7EC10.c, 1E83B90.c, 1EBCFC0.c, 1EE9AB0.c, 1EEF790.c)

Ported: eight functions of six TUs as free functions in
`crates/bt-core/src/math/spatial.rs`, each with its `#[doc(alias)]`. The
specification is `verification/specs/bt_core/math/spatial.toml` (the other
half of the skeleton `helpers.toml`, see `motion.md`); the adapter and tests are
`port_tests/src/spatial.rs` and `port_tests/tests/spatial.rs`.

Status `in_progress` for the TUs (each has functions of other modules); this
module is compared in the MIPS runner (decomp `dd255b2`) without a mismatch.
Verification kind `pure` confirmed for this part (no function reads or writes
a global; the sine helpers leave a scratch pair that nothing in the module
reads). The TU-level kinds in the mapping are not changed.

Dependencies: only ported code (`angle::pitch_and_yaw_between_points`,
`trig::normalize_degrees`, `float::truncate_to_i32`, the `vec3` functions).
Nothing is deferred. No new types (R-5.4).

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800A516C` | `look_rotation` | pitch (negated, wrapped), yaw and roll 0 of the direction between two points |
| `func_800A5430` | `point_behind` | `base + rotate_x_then_y(0, 0, -distance)`; no caller |
| `func_800AADEC` | `is_point_near_line` | the point is nearer than `sqrt(radius_sq)` to the infinite line (a short segment is a point) |
| `func_800AAEF4` | `sphere_may_touch_segment` | the line test plus a bound on the distance to the midpoint |
| `func_800E36D0` | `farthest_corner_distance` | largest projection of the vectors to the 8 corners of an integer box onto a direction, at least 0, as `i32` |
| `func_800E37E8` | `divide_bounds_down` | divides integer bounds by a cell size; negatives are reduced by one |
| `func_801115C8` | `segment_plane_crossing` | fraction where a segment crosses a plane, as `Option<f32>` |
| `func_80115F98` | `clear_vec3` | zero a vector; wrapper of `vec3::clear` |

### Verification

| Original | Rust | Cases | Traps | Mismatches | B-10 values on |
|---|---|---:|---:|---:|---|
| `func_800A516C` | `look_rotation` | 1,162 | 20 | 0 | switched off, 78 of 2,800 differ |
| `func_800A5430` | `point_behind` | 1,216 | 113 | 0 | off, 3,385 of 8,776 |
| `func_800AADEC` | `is_point_near_line` | 9,470 | 0 | 0 | on, 0 differ |
| `func_800AAEF4` | `sphere_may_touch_segment` | 9,470 | 0 | 0 | on, 0 differ |
| `func_800E36D0` | `farthest_corner_distance` | 4,025 | 0 | 0 | on, 0 differ |
| `func_800E37E8` | `divide_bounds_down` | 1,324 | 0 | 0 | integers only |
| `func_801115C8` | `segment_plane_crossing` | 1,240 | 0 | 0 | off, 339 of 40,600 |
| `func_80115F98` | `clear_vec3` | 1,010 | 0 | 0 | on, 0 differ |

Explicit cases (`explicit_cases_match_the_original`): 2,464 sphere cases (five
segments, points on the line around the bound the function computes, with
and without an offset), 120 short-segment cases for the line test, and the
division traps (below), 0 mismatches. The B-10 test does as in `motion.md`.

**Integer division.** The original stores the quotient of the unguarded
division (the console's -1 for a zero divisor, `INT_MAX` for `INT_MIN / -1`)
before it reaches the compiler's `break 7` or `break 6`; the port panics
before the store. The game stops at the break either way, and the harness
compares the ending as text (the exception against the panic message), so the
specification keeps the divisor from 1 and the oracle test compares the ending
of the divisor 0 and of `INT_MIN / -1` in seven cases separately (both must end
without returning; the arrays are not compared). This is category E.

### Mutation check

See `motion.md` for the procedure, the interruption and the baseline checks
(one run for both modules): 119 mutants in `spatial.rs`, 105 caught and 14
survived in run 1. The survivors were the fixed constant and comparison of
the short-segment test (closed by the short-segment cases with the lengths 0.0974
and 0.1025), and the midpoint bound (the components, the factor 0.5, the
constant 2: no random case lies near the bound; closed by the sphere grid
around the computed bound, with segments that have a nonzero sum in each
component, which a first version of the grid lacked for `y`). Left: `length_squared <
0.01` at exactly 0.01 (no float square equals it) and `best < projection`
(equal operands give equal results).

### Findings

- **[G, unknown]** `func_800AAEF4`: the second test compares the squared
  distance to the midpoint with `h + r² + 2r²h` (`h` the squared half length),
  where the exact bound is `(√h + r)² = h + 2r√h + r²`. The term has the wrong
  units and is smaller than the exact one when `r√h < 1`: a sphere of radius 0.5
  whose centre is on the line 0.45 beyond the end of a segment of half length
  1 touches the segment and is rejected (2.1 against 1.75; the unit test
  `the_midpoint_bound_rejects_a_touching_sphere`). The callers pass bounding
  radii of models and actors against movement segments. Reproduced. Row in
  `deviations.md`.
- **[G, unknown]** `func_80111680` (`core2/1EE9AB0.c`, the dynamic camera, not
  mine): after the crossing of the front plane the velocity is reduced by its
  component along `side` instead of `front`; row in `deviations.md` for whoever
  ports it.
- **[D]** `func_800A5430`: the angle pair is declared `s32 angles[2]` but is
  passed on as the two `f32` angles of `func_800EF4E4`; the base and the
  destination are declared `volatile s32` and `unsigned int`; the mapping
  calls it "rotate-about-Z" but it rotates `(0, 0, -distance)` about X then Y.
  The specification uses `f32[2]`, `f32[3]`, `f32[3]`.
- **[D]** `func_800AADEC` is described as a segment test but tests the distance
  to the infinite line; `core2/1EC3810.c` declares the segment ends of
  `func_800AAEF4` as `s32 *`.
- **[D]** `func_80115F98` and `func_800E37E8`: K&R / implicit-`int` functions
  without a `return`; nothing is returned or compared.
- **[E]** `func_80115F98` computes what `vec3::clear` (`func_800EFD24`) computes.
  It is kept as the wrapper `clear_vec3` because the verified `vec3` module is
  not edited in this wave.
- **[E]** `func_800E37E8` subtracts one for a negative component also when it
  is an exact multiple of the divisor (`-4 / 2 - 1 = -3`). Reproduced; whether
  it is intended padding of the bounds is open (open question of
  `core2/1EBCFC0.c`).
- **[E]** `func_801115C8` writes `*out_t` only on a crossing: `Option<f32>`;
  the adapter writes the array only for `Some`.
- **[A]** B-7: NaN and subnormal operands stop the console and are computed
  here; the ranges keep them out. `sqrtf` is `f32::sqrt`.
- **[Q]** Decision for the author: `clear_vec3` could be dropped and
  `#[doc(alias = "func_80115F98")]` added to `vec3::clear`. `farthest_corner_distance`
  and `divide_bounds_down` may belong to the world cube grid
  (`bt_game::world::spatial`) rather than to `bt_core::math`.
