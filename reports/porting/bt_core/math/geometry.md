## Findings: bt_core::math::geometry (from core2/1EC9740.c)

Ported: all 19 functions of `core2/1EC9740.c` (`ml_geometry`) as free functions
in `crates/bt-core/src/math/geometry.rs`, in the order of the original, plus a
twentieth Rust function, `segment_cylinder_intersection_shared_output`, for the
way three callers use `func_800F0734` (see below). Every item carries its
`#[doc(alias)]`. The specification is `verification/specs/bt_core/math/geometry.toml`
(19 entries plus the second entry of `func_800F0734`); the adapter and the
oracle test are `port_tests/src/geometry.rs` and `tests/geometry.rs`.

Status `verified` for the TU entry: each of the 19 functions was compared with
the original in the MIPS runner (decomp `dd255b2`) without a mismatch, with the
random cases of the specification (37,585 cases, 0 traps; the cases per
function are in the table), explicit boundary cases (about 1,260 cases) and 30,000
cases of the aliased call of `func_800F0734`.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800EFE50` | `lerp` | `dst = start + t * (end - start)` per component |
| `func_800EFED0` | `is_point_in_box` | point strictly inside an axis-aligned box |
| `func_800EFFB4` | `is_point_in_sphere` | squared distance `<=` radius squared |
| `func_800F0008` | `spheres_overlap` | squared distance `<=` (ra + rb) squared |
| `func_800F0064` | `is_point_in_circle_xz` | squared XZ distance `<` radius squared |
| `func_800F00A4` | `is_point_in_cylinder` | height between two offsets, and inside the circle |
| `func_800F0130` | `is_point_in_circle_xz_int` | the integer version (no caller) |
| `func_800F018C` | `closest_point_on_line` | closest point on the infinite line |
| `func_800F0274` | `closest_point_on_segment` | closest point on the segment |
| `func_800F03AC` | `project_onto_plane` | point projected onto a plane |
| `func_800F0410` | `closest_point_on_triangle_edges` | closest point on the three edges |
| `func_800F0524` | `project_onto_triangle_plane` | point projected onto a triangle's plane |
| `func_800F059C` | `vec3::reflect` | reflection (a copy of `func_800EFDE8`, merged into it) |
| `func_800F05F8` | `ray_circle_intersection_xz` | roots of a ray against a circle, `Option<RayCircleHits>` |
| `func_800F0734` | `segment_cylinder_intersection`, `..._shared_output` | segment against a vertical cylinder |
| `func_800F0AA4` | `segments_intersect_xz` | segments crossing in the XZ plane |
| `func_800F0BD0` | `is_in_cone` | target inside a cone |
| `func_800F0C68` | `normalize_axis_and_cone_cosine` | normalises the axis, returns the cone's half-angle cosine |
| `func_800F0CB4` | `ray_plane_intersection` | moves the ray origin to the plane |

### Verification

No state, no ROM words, no tables. The vector library (`core2/1EC8070.c`) and
`sqrtf` run for real on both sides (R-7.4), named per function in `allow`
including what the TU functions call in turn. Kind `pure` confirmed (no global;
every function works through its arguments); `verification_source` is removed in
the mapping fragment.

| Original | Rust | Random cases | Explicit | Mismatches | B-10 on: differ |
|---|---|---:|---:|---:|---:|
| `func_800EFE50` | `lerp` | 1,512 | - | 0 | 114 / 2,076 |
| `func_800EFED0` | `is_point_in_box` | 2,229 | 24 | 0 | 0 |
| `func_800EFFB4` | `is_point_in_sphere` | 1,820 | 6 | 0 | 0 |
| `func_800F0008` | `spheres_overlap` | 3,100 | 8 | 0 | 0 |
| `func_800F0064` | `is_point_in_circle_xz` | 1,820 | 9 | 0 | 0 |
| `func_800F00A4` | `is_point_in_cylinder` | 1,501 | 21 | 0 | 1 / 11,104 |
| `func_800F0130` | `is_point_in_circle_xz_int` | 1,843 | 7 | 0 | - |
| `func_800F018C` | `closest_point_on_line` | 1,508 | 144 | 0 | 196 / 2,012 |
| `func_800F0274` | `closest_point_on_segment` | 1,508 | 179 | 0 | 98 / 2,012 |
| `func_800F03AC` | `project_onto_plane` | 1,508 | - | 0 | 15 / 2,012 |
| `func_800F0410` | `closest_point_on_triangle_edges` | 1,504 | 300 | 0 | 137 / 1,564 |
| `func_800F0524` | `project_onto_triangle_plane` | 1,504 | 300 | 0 | 22 / 1,564 |
| `func_800F059C` | `vec3::reflect` | 1,504 | - | 0 | 67 / 1,564 |
| `func_800F05F8` | `ray_circle_intersection_xz` | 1,516 | 15 | 0 | 32 / 4,060 |
| `func_800F0734` | `segment_cylinder_intersection` | 1,532 | 129+21 | 0 | 343 / 14,300 |
| `func_800F0734` | `..._shared_output` (one array) | 1,532 | 30,000 | 0 | 343 / 14,300 |
| `func_800F0AA4` | `segments_intersect_xz` | 5,596 | 40 | 0 | 0 |
| `func_800F0BD0` | `is_in_cone` | 1,516 | 36 | 0 | 1,691 / 4,060 |
| `func_800F0C68` | `normalize_axis_and_cone_cosine` | 1,524 | - | 0 | 656 / 1,692 |
| `func_800F0CB4` | `ray_plane_intersection` | 1,508 | 21 | 0 | 126 / 5,084 |

(The random-case counts are those with the `b10` switches in place; the last
column is the count with the switches removed, from the test
`the_b10_values_alone_explain_the_differences`, which also checks that every
differing case holds a B-10 value.)

**Explicit cases** (`tests/geometry.rs`, `boundary_cases_match_the_original`):
points on each face of the box and one float either side; a point at exactly
the radius (3-4-12-13 and 3-4-5 triples) and one float either side for the
sphere, overlap, circle, cylinder and integer circle tests, with heights at the
cylinder's top and bottom; the epsilon 0.01 of the degenerate line and segment
(directions whose squared length is exactly 0.01 or its neighbours, found by a
search) and projections exactly onto the endpoints with signed zeros; exact ties
between the closest points of two triangle edges (found by a search over a
small grid: 60 of each kind); the tangent of a ray and a circle; the heights of
the cylinder test at the base (inclusive) and top (exclusive), the tangent, the
closest point at the segment's ends, vertical segments (also around a base with
x != z); touching and collinear segments; the cone length and cosine exactly;
exactly parallel and perpendicular ray-plane cases.

**The aliased call of `func_800F0734`** (`shared_output_matches_the_original`):
the harness never overlaps arrays, but its objects can be shared: the second
entry of `func_800F0734` takes the outputs as `HitPoint*` objects, and the test
builds cases in which both pointers are the same object. 30,000 segments around
random cylinders (a fifth vertical) agree with `segment_cylinder_intersection_shared_output`;
in 1,698 of them one array changes the hit result against two arrays, so the
test separates the two variants.

**Traps.** There are no float-to-int conversions. The only way the original
stops is the invalid operation on 0/0 (`func_800F0BD0` and `func_800F0C68`);
the ranges keep it out except for the B-10 values (1,688 traps in
`func_800F0BD0` with the switch removed).

**B-10.** Switched off, each with a reason in the specification, for 13
functions (14 entries); on for the six that do not differ: box, sphere, sphere
overlap, circle, integer circle, segment crossing. Rows for `DEVIATIONS.md` §5
are in `integration/deviations_sec5.md`. Reachability: unknown for `lerp` (44
callers, not all traced), latent for reflect, ray-circle and the cone axis,
unreachable (positions, map triangles) for the rest.

### Mutation check

596 single changes to the non-test code of `geometry.rs`
(`scripts/mutate.py`, not part of the repository; the generator lists them by
rule): every comparison with its neighbours, every arithmetic operator
reversed, each unary minus removed, each `!`, `&&`/`||`, `true`/`false`, every
float literal (to 0, 1, 2 or 3), the epsilon (0.1, 0.001, 0, 1), every field
`.x/.y/.z` rotated, every triangle index, the wrapping operations, each square
root removed, each `return None`, every adjacent argument pair of a call
swapped, and each statement (a call or a write) deleted. Each was built and run
against the three oracle tests (`geometry_matches_the_original`,
`boundary_cases_match_the_original`, `shared_output_matches_the_original`).

**Result: 517 caught, 56 did not build (type mismatches of swapped arguments),
23 survived.** 21 survivors are equivalent changes:

| Change | Why it is equivalent |
|---|---|
| `subtract` arguments swapped in `is_point_in_sphere`, `spheres_overlap` (2) | only the squared length of the difference is used |
| `distance_squared_xz` / `distance_squared` arguments swapped (5) | the squared differences are symmetric |
| `dot` arguments swapped (7) | a product of two floats commutes |
| edge vectors reversed or `cross` arguments swapped in `project_onto_triangle_plane` (3) | the normal is used twice (`n * (n . offset)`), so its sign cancels exactly |
| `t_closest < 0.0`, `< 1.0` to `<=` in the segment-cylinder test (2) | at the boundary the branches compute the same point up to a signed zero or a rounding of the squared distance; no input found separates them |
| `> 0.0` to `>= 0.0`, `< 1.0` to `<= 1.0` for the clamps of `t_enter`, `t_exit` (2) | equal values on the boundary |

Two survivors were **real gaps** (the z coordinate of the points written for a
vertical segment hit, `base.z` replaced by `base.x`, in the enter and the exit
point): every explicit case had a base with x = z. Closed by explicit vertical
cases around a base (3, 4, -2) and by random bases in the aliased test; both
changes are now caught. The mutation run was done in parallel in copies of the
workspace and `scripts/mutation_results.tsv` of each copy is the record.

### Findings

- **[G, reachable]** `func_800F0734`: three of four callers (`core2/1EE5DF0.c`,
  `overlays/ch/stinger.c`, `overlays/su/egg.c`) pass one array for the entry and
  exit points. The exit point overwrites the entry point before the height test,
  so only the exit point decides, and the array holds the exit point. Reproduced
  and compared with the original (`segment_cylinder_intersection_shared_output`).
  Row in `integration/deviations.md`.
- **[G, latent]** `func_800F0734`: a vertical segment (exactly equal x and z at
  both ends) is a hit only when going up through the base or down through the top.
  Unit-tested.
- **[G, unknown]** `func_800F0AA4`: collinear segments give zero products and
  count as crossing even when apart. Unit-tested and compared. The caller
  (`overlays/ch/door.c`) was not traced.
- **[D]** `func_800F0BD0`: calls `func_800EEEA8()` without an argument; `$a0`
  holds the offset (checked in the machine code). `dir` is the offset, `vec` the
  cone's axis.
- **[D]** `func_800F0C68`: the mapping's question is answered: it is complete,
  normalising its second parameter in place and returning `x / sqrt(x*x + y*y)`;
  the first parameter is never read (machine code and oracle agree).
- **[D]** `func_800EFED0` (no `return`, flag left in `$v0`), `func_800F0524`
  (`int`, no `return`, ignored), `func_800EFE50` (implicit `int`); pointer
  parameters declared `s32`; `func_800F03AC`'s offset kept in an `s32` local;
  `V_F0130` is the integer triple. Rows in `integration/decomp_notes.md`.
- **[A]** The aliased call of `func_800F059C` (output equal to the vector, both
  callers) cannot be given to the harness; the original reads each component
  before writing it and `normal` is a separate array, so the separate-array
  result is the aliased one. Callers copy first (module doc).
- **[A]** B-7: NaN and subnormal operands stop the console and are computed by
  the port; the ranges keep NaN out and the B-10 values are analysed above.
- **[A]** `sqrtf` is `sqrt.s` = `f32::sqrt`; the oracle runs it for real.
- **[E]** `func_800F059C` is a copy of `func_800EFDE8` and is merged into `vec3::reflect` (author 2026-11-06: duplicates are merged); `func_800F0C68`
  drops the unread first parameter; truth results are `bool`, `func_800F05F8`
  returns `Option<RayCircleHits>`; `func_800F0524` returns nothing;
  `-dot / len_sq` is computed once in `func_800F0734`.
- **No caller:** `func_800F0130` (searched in the decomp at `dd255b2`).

### Decisions to check

1. Two Rust functions for `func_800F0734` (shared output) versus one: the
   caller ports can then pick the variant that keeps the game's result.
2. `RayCircleHits` as a catalogue entry (struct of two floats, a Rust enum); an
   alternative is `Option<[f32; 2]>` plus a count.
3. (decided 2026-11-06: merged) `func_800F059C` is `vec3::reflect` (R-6.7 equivalence argument,
   checked by the oracle) instead of repeating the computation.
4. B-10: 13 functions with switches; the author decides as for the other modules.

### Open questions

- **[Q]** Does `overlays/ch/door.c` ever pass exactly collinear segments?
- **[Q]** Are the `lerp` fractions (44 callers) ever near zero in the B-10
  sense?
