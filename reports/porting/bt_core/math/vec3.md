## Findings: bt_core::math::vec3 (from core2/1EC8070.c)

Ported: all 66 functions of the TU (the mapping counts 66; the generated
skeleton and the dossier found 65, see the finding on `func_800EFA6C`), as free
functions in `crates/bt-core/src/math/vec3.rs` with the types `Vec3`,
`IntVec3` and `ShortVec3`. Every item carries its `#[doc(alias)]`. The
specification is `verification/specs/bt_core/math/vec3.toml`; the adapter and
the tests are `port_tests/src/vec3.rs` and `port_tests/tests/vec3.rs` in the
runner repository.

Status `verified`, compared in the MIPS runner (2026-11-05, decomp `dd255b2`
as pinned in the runner's build): every function against the original, driven
by the specification: 80,115 cases, 5,266 of them ending in the original's
float-to-int trap, without a mismatch; plus a grid of mixed vectors for the
comparisons (see "What the oracle test adds"). The mapping entry
`core2/1EC8070.c` becomes `verified`: all its functions are ported and
compared.

Dependencies: only ported code: `scalar::abs_f32` (`mlAbsF`),
`trig::sin_cos_degrees`, `trig::cos_degrees`, `trig::normalize_degrees` and
`float::truncate_to_i32`. `sqrtf` is `f32::sqrt`; the oracle runs the
libultra's `sqrtf` through `allow`. Nothing is deferred.

Verification kind `pure` confirmed (R-6.5), and `verification_source = "auto"`
removed. Reason: the TU defines no global, and none of the functions reads or
writes memory other than through its arguments. The sine functions it calls
leave a scratch pair of words (`D_8003CC90`, `D_8003CC94`); see [A] below.

### Types (R-5.4)

- `Vec3`: the existing catalogue entry (module `bt_core::math`, kind "union",
  size unknown). The port is a struct with the fields `x`, `y`, `z`.
- `IntVec3`: the existing entry (provisional name). Same fields as `i32`.
- `ShortVec3`: **new** entry (`types.toml` fragment): three `i16`. The
  catalogue had no `s16` vector. The name follows `IntVec3`; the mapping note
  of the TU said `I16Vec3`. **Decision to check.**
- The `f32[2]` of `func_800EE8E8` stays `&[f32; 2]`: no catalogue type for a
  pair.

All three live in `bt_core::math::vec3`. About 80 TUs use the vector types, so
later ports will import them from here; O-4 (shared types) may want them
elsewhere. The catalogue entries name the module `bt_core::math`.

### Functions

| Original | Rust | Cases | Traps | Mismatches | With the B-10 values on |
|---|---|---:|---:|---:|---:|
| `func_800EE780` | `add` | 564 | 0 | 0 | 87 of 1,500 |
| `func_800EE7B4` | `add_scaled` | 820 | 0 | 0 | 660 of 11,500 |
| `func_800EE7F8` | `copy` | 600 | 0 | 0 | 0 |
| `func_800EE814` | `copy_short` | 525 | 0 | 0 | 0 |
| `func_800EE830` | `copy_int` | 525 | 0 | 0 | 0 |
| `func_800EE84C` | `int_to_float` | 570 | 0 | 0 | 0 |
| `func_800EE88C` | `short_to_float` | 550 | 0 | 0 | 0 |
| `func_800EE8CC` | `short_to_int` | 525 | 0 | 0 | 0 |
| `func_800EE8E8` | `xz_to_vec3` | 600 | 0 | 0 | 0 |
| `func_800EE904` | `float_to_int` | 605 | 342 | 0 | 0 |
| `func_800EE940` | `float_to_short` | 605 | 347 | 0 | 0 |
| `func_800EE97C` | `cross` | 1,500 | 0 | 0 | 0 |
| `func_800EE9EC` | `cross_int` | 750 | 0 | 0 | 0 |
| `func_800EEAA4` | `dot` | 600 | 0 | 0 | 0 |
| `func_800EEAD4` | `distance` | 600 | 0 | 0 | 0 |
| `func_800EEB40` | `distance_squared` | 600 | 0 | 0 | 0 |
| `func_800EEB9C` | `set_xz_direction` | 740 | 56 | 0 | 862 of 2,480 |
| `func_800EEBF0` | `set_direction_from_angles` | 720 | 0 | 0 | 929 of 2,370 |
| `func_800EEC30` | `set_direction` | 3,140 | 459 | 0 | 19,858 of 34,160 |
| `func_800EEC70` | `set_horizontal_direction` | 3,140 | 460 | 0 | 19,512 of 34,160 |
| `func_800EECE0` | `equal` | 600 | 0 | 0 | 0 |
| `func_800EED58` | `equal_int` | 525 | 0 | 0 | 0 |
| `func_800EEDA0` | `equal_short` | 525 | 0 | 0 | 0 |
| `func_800EEDE8` | `is_near` | 1,200 | 0 | 0 | 0 |
| `func_800EEEA8` | `is_zero` | 510 | 0 | 0 | 0 |
| `func_800EEF24` | `is_nonzero` | 510 | 0 | 0 | 0 |
| `func_800EEF94` | `length` | 510 | 0 | 0 | 0 |
| `func_800EEFD4` | `length_squared` | 510 | 0 | 0 | 0 |
| `func_800EEFFC` | `length_xz` | 510 | 0 | 0 | 0 |
| `func_800EF030` | `length_squared_xz` | 510 | 0 | 0 | 0 |
| `func_800EF04C` | `add_assign` | 516 | 0 | 0 | 12 of 600 |
| `func_800EF080` | `add_assign_short` | 525 | 0 | 0 | 0 |
| `func_800EF0B4` | `add_assign_float_to_short` | 605 | 345 | 0 | 0 |
| `func_800EF11C` | `add_assign_short_to_float` | 550 | 0 | 0 | 0 |
| `func_800EF174` | `add_assign_scaled` | 580 | 0 | 0 | 67 of 1,600 |
| `func_800EF1B8` | `add_assign_xz_direction` | 740 | 69 | 0 | 882 of 2,480 |
| `func_800EF214` | `add_assign_direction` | 3,140 | 460 | 0 | 20,082 of 34,160 |
| `func_800EF2A0` | `normalize` | 504 | 0 | 0 | 204 of 510 |
| `func_800EF334` | `scale_assign` | 520 | 0 | 0 | 5 of 610 |
| `func_800EF368` | `set_length` | 520 | 0 | 0 | 231 of 610 |
| `func_800EF3DC` | `subtract_assign` | 516 | 0 | 0 | 15 of 600 |
| `func_800EF410` | `normalize_into` | 516 | 0 | 0 | 189 of 600 |
| `func_800EF49C` | `normalize_angles` | 511 | 58 | 0 | 106 of 517 |
| `func_800EF4E4` | `rotate_x_then_y` | 14,756 | 2,403 | 0 | 1,345,131 of 2,231,240 |
| `func_800EF5A0` | `rotate_xyz` | 1,688 | 0 | 0 | 50,690 of 124,430 |
| `func_800EF6A8` | `rotate_zxy` | 1,688 | 0 | 0 | 50,697 of 124,430 |
| `func_800EF7B0` | `rotate_yxz` | 1,688 | 0 | 0 | 50,674 of 124,430 |
| `func_800EF8BC` | `rotate_x` | 692 | 56 | 0 | 772 of 2,300 |
| `func_800EF934` | `rotate_y` | 692 | 51 | 0 | 771 of 2,300 |
| `func_800EF9A8` | `rotate_z` | 692 | 51 | 0 | 774 of 2,300 |
| `func_800EFA20` | `scale_into` | 580 | 0 | 0 | 44 of 1,600 |
| `func_800EFA4C` | `set` | 10,500 | 0 | 0 | 0 |
| `func_800EFA6C` | `set_short` | 4,145 | 0 | 0 | 0 |
| `func_800EFA88` | `set_int` | 1,125 | 0 | 0 | 0 |
| `func_800EFA98` | `set_length_into` | 580 | 0 | 0 | 310 of 1,600 |
| `func_800EFB24` | `subtract` | 564 | 0 | 0 | 85 of 1,500 |
| `func_800EFB58` | `subtract_int` | 625 | 0 | 0 | 0 |
| `func_800EFB8C` | `distance_xz` | 600 | 0 | 0 | 0 |
| `func_800EFBFC` | `distance_xz_octagon` | 516 | 0 | 0 | 42 of 600 |
| `func_800EFC7C` | `distance_squared_xz` | 600 | 0 | 0 | 0 |
| `func_800EFCD8` | `set_xz_direction_keep_y` | 740 | 60 | 0 | 875 of 2,480 |
| `func_800EFD24` | `clear` | 510 | 0 | 0 | 0 |
| `func_800EFD3C` | `clear_int` | 505 | 0 | 0 | 0 |
| `func_800EFD4C` | `clear_short` | 505 | 0 | 0 | 0 |
| `func_800EFD60` | `rotated_box_half_extents` | 692 | 49 | 0 | 777 of 2,300 |
| `func_800EFDE8` | `reflect` | 1,500 | 0 | 0 | 0 |

The last column is the number of cases that differ when the B-10 special
values are on (the default), out of the cases that run then (a different,
larger set: the values multiply the combinations). The shipped specification
switches them off for 29 functions (`b10 = "<reason>"` in the file) and keeps
them on for the other 37.

### Shape of the port

- **Destination and sources.** A destination is a `&mut` argument, the
  sources are `&` arguments, and the components are written in the original's
  order. The original allows the destination to be a source, and callers use
  it (a scan of the calls for two identical argument expressions: 11 calls of
  `func_800EF8BC`, 35 of `func_800EF934`, 2 of `func_800EF9A8`, 4 of
  `func_800EFDE8`, 2 of `func_800EFA98`, 2 of `func_800EE780`, a few of
  `func_800EFB24`). The caller of the port copies the source first
  (`let src = *v;`). The result is unchanged, because each of these C
  functions reads a source component before it writes the same component of the
  destination (the three rotations are written with a temporary for exactly
  that), or is element-wise. The cross product is not like that, and no call
  aliases it. Passing the sources by value (`Vec3` is `Copy`) was considered; it
  does not help the caller, because `&mut v` and `v` in one call do not borrow-check either.
- **Float order.** Every expression keeps the grouping and operand order of
  the C (R-4.5a): the sums of three products go left to right. `distance` is
  the root of `distance_squared` with the same expression. No `mul_add`, no
  `f64`.
- **Sine and cosine.** The C calls `func_800137F4` (sine) then
  `func_80013788` (cosine), or `func_800137AC` (**cosine**) then
  `func_800137C4` (sine); the port takes both values from one `SinCos` of
  `sin_cos_degrees`. In the five functions that start with `func_800137AC`
  the C's locals are named the other way round (a local called `sine` holds the
  cosine); the port names the values for what they are and keeps the order of
  the products. The oracle confirms the assignment in each of them.
- **Float to int.** `float_to_int`, `float_to_short` and
  `add_assign_float_to_short` convert with `truncate_to_i32` and store the low
  16 bits for `i16`.

### Findings

- **[D]** `func_800EEFFC`: declared `int`, no `return`; a non-matching
  fragment that drops the square root. The root is left in `$f0`, and every
  caller checked declares it `f32` and uses it (the speed of a velocity, the
  length of an offset). Ported as `length_xz`, returning `f32`; the oracle
  compares `$f0`.
- **[D]** `func_800EED58`, `func_800EEDA0`: no `return` unless all three
  components are compared; the value left in `$v0` when the first or the
  second differs is 0 (compared by the oracle over a range of -2 to 2, where
  partial equalities are frequent). The port returns `false`.
- **[D]** `func_800EF080`, `func_800EF0B4`, `func_800EF11C`, `func_800EF174`,
  `func_800EFA20`, `func_800EFB24`, `func_800EFB58`, `func_800EFA88`: implicit
  `int` or `s32` return types without a `return`; no caller uses a value. The
  port returns nothing.
- **[D]** `func_800EFA6C` is a K&R definition that is not in the header
  `include/core2/1EC8070.h`, so the skeleton (65) and the dossier miss it. It
  stores three `s16` (the arguments arrive as promoted `int`); the callers are
  in `core2/1E93440.c`. The specification takes the three values as `i32`, and
  the oracle confirms that the low 16 bits are stored. The port takes `i16`.
- **[D]** Untyped destinations: `func_800EEC70` (`u8 *`, floats written at +0,
  +4 and +8), `func_800EF410` (`s32`, an address), `func_800EFA88` (`void *`,
  `s32` casts). `func_800EEBF0` takes `f32 *angles` and reads two elements.
  The specification passes arrays by pointer for all of them.
- **[D]** Swapped local names in `func_800EF7B0`, `func_800EF8BC`,
  `func_800EF934`, `func_800EF9A8`, `func_800EFD60` (see "Shape of the port").
- **[D]** The mapping evidence calls `D_80125EA0` a constant that
  `func_800EFBFC` reads. In the C it is the literal `0.41421357f` (sqrt 2 - 1);
  the compiler put it in the read-only data. The port has it as a literal with
  the alias (R-1.10: a literal of the C is code).
- **[G, unknown]** `func_800EE940`, `func_800EF0B4`: a float is truncated to
  `int` and stored in 16 bits, so a value beyond the `s16` range wraps instead
  of saturating. The callers store positions and offsets in 16-bit fields;
  whether any value exceeds 32,767 was not checked. Reproduced.
- **[G, latent]** Every function that takes an angle in degrees: an angle of
  7.7e11 degrees or more stops the game (the sine truncates the number of
  turns). The callers pass rotations. Reproduced (`truncate_to_i32` panics).
- **[Q] B-10, 29 functions.** With an operand just above the smallest normal
  float the console flushes a subnormal sum, difference or product to zero,
  and the host keeps it. The default special values find differences in the
  sums and differences (`add`, `add_scaled`, `add_assign`, `add_assign_scaled`,
  `subtract`, `subtract_assign`), the scalings (`scale_into`, `scale_assign`),
  the normalising functions (`normalize`, `normalize_into`, `set_length`,
  `set_length_into`), `distance_xz_octagon`, and every function that takes an
  angle (`set_xz_direction`, `set_xz_direction_keep_y`,
  `add_assign_xz_direction`, `add_assign_direction`, `set_direction`,
  `set_direction_from_angles`, `set_horizontal_direction`, `rotate_x_then_y`,
  `rotate_xyz`, `rotate_zxy`, `rotate_yxz`, `rotate_x`, `rotate_y`, `rotate_z`,
  `rotated_box_half_extents`, `normalize_angles`). The other 37 are clean with
  the values on (dot and cross products, lengths and distances, the
  comparisons, copies and conversions: a product of two values near 1e-38
  underflows to zero on both sides, and no result lands in the subnormal
  range). Clean means clean for these special values, which hold no factor
  below 1 next to a value near 1e-38: a crossfuzz campaign (2026-11-08) found
  `dot` to differ with such a pair, now a row of DEVIATIONS.md §5. With the values off every function agrees, which shows that they alone
  cause the differences. Reachability: the angle functions are **latent**
  (callers pass rotations, headings and speeds; the argument of
  `bt_core::math::trig`). For the sums and scalings it is **unknown**: the
  camera spring (`core2/1EE9AB0.c`) damps a velocity every step with
  `func_800EF334` and `func_800EF174`, so a settling velocity passes through
  the range. A position added to it is not affected (the sum is far above the
  range); whether a caller then tests such a vector against zero or
  normalises it was not checked. Rows in `deviations_sec5.md`, for the author's
  decision as for the remaps of `scalar`.
- **[Q]** Store before a trap, in optimised builds. The original stores a
  component before it evaluates the next sine, so a trap in a later angle
  leaves the earlier components written. The port writes in the same order,
  but an optimised (release) build dropped the store of `dst.y` before the
  trap of a following angle (found by the oracle in `--release`; the debug
  build agreed with the original on all of these cases). The console stops at
  the trap, so the half-written vector is not game behaviour. The
  specification keeps the angle that a function evaluates after a store inside
  the table's domain (no values beyond the trap limit for the second angle of
  `set_direction`, `add_assign_direction`, `rotate_x_then_y`, nor for the
  elements of the `angles` arrays), and says so in its header. The trap of the
  first angle and of the single-angle functions is compared, and unit tests
  check that a huge second or third angle panics. The alternatives are to
  compute everything first and store after (the destination is then untouched
  at a trap, which differs from the original and from the oracle), or to force
  the stores (`black_box` in the adapter did not help; in the port it would be
  noise). **Decision to check.**
- **[A]** The pair of words `D_8003CC90`/`D_8003CC94`: the sine functions write
  them, the port does not model them. A scan of the whole decomp found 39 reads
  (`func_80013788`, `func_800137C4`); every one follows a call of a sine
  function within eight lines. The oracle does not see the words.
- **[A]** The aliasing scan compares argument expressions as text. A call whose
  destination and source are different expressions for the same memory
  (`&a->position` and `a->position`) is not found.
- **[A]** `sqrtf` is one `sqrt.s`: the oracle runs the libultra's `sqrtf` for
  real (`allow`), so the port's `f32::sqrt` is compared with it. The sums
  under the root are non-negative except for NaN, which the specification
  does not use.
- **[A]** The specification's vector ranges are +-1e6 and contain no NaN or
  infinity (on the console an arithmetic operation on one stops the game, B-7).
  The three conversions (`float_to_int`, `float_to_short`,
  `add_assign_float_to_short`) take infinities and a NaN to compare the trap.
- **[E]** `distance` is `distance_squared` under a root; the C writes the
  differences into a local array first. Same operations, same order.
- **[E]** `func_800EEFFC` multiplies the squared z by 1.0, which the match
  needs; the port keeps the multiplication (`length_xz`), though it changes no
  value.
- **[E]** Functions without a caller: `func_800EF080` (`add_assign_short`),
  `func_800EF49C` (`normalize_angles`) and `func_800EFD60`
  (`rotated_box_half_extents`). Ported and compared like the rest; their docs
  end with "No caller in the game (decomp `dd255b2`)".

### What the oracle test adds to the specification

The specification's special values put one value in all three components of an
array, and the random draws take a special value per component only one time
in four, so two components that agree and a third that differs (the second
comparison of `equal`, a difference of exactly the tolerance in one axis of
`is_near`, a zero `dx` with a nonzero `dz`) are rare. The first mutation run
found 13 mutants of `equal`, `is_near`, `distance_xz` and
`distance_squared_xz` that survived. The oracle test now has a second test with
a grid: all vectors with components from {0, -0, 1, 2, -1} against each other
for `equal`, the XZ distances, the distance, the squared distance, the dot and
the cross product (15,625 pairs each), differences of 0, 1 and 2 against
tolerances of 0, 1 and 2 for `is_near`, and the zero tests with a component of
1e-30. It runs the original and the port through the harness's `run_original`
and `run_candidate` and compares the observations as printed.

The same run found that a function whose destination input has no special
values gets no combinations of special values at all (the harness combines only
when every input has some). The destination arrays now carry the specials of
the sources.

### Mutation check

No limit on the number of changes. A script (not part of either repository)
changes `vec3.rs` one token at a time and runs the oracle tests: every `+`,
`-`, `*`, `/` and compound assignment, every comparison and `&&`/`||`, every
float literal, every component access (`.x` to `.y` to `.z`, `.sin` to `.cos`,
`[0]` to `[1]`), the operand order of every subtraction, every `wrapping_*`,
`sqrt`, `abs_f32`, the trap conversion, the removal of every store, and the
constant of the octagon. To keep the time down, a round applies one change to
each of several functions that do not call one another, and a change counts as
caught if its own function (or a caller of it) reports a mismatch.

- **Generic changes:** 974 in 67 functions (the 66 and the private helper
  `truncate_to_i16`): 960 caught, 14 survived, none failed to compile.
- **Hand-written changes** to the thin wrappers that the generic rules reach
  poorly (`set_direction`, `set_direction_from_angles`, `reflect`,
  `normalize_into`, `set_length_into`, `set_length`, `set_horizontal_direction`,
  and a few more): 24, of which 21 caught and 3 survived.
- **Total:** 998 changes, 981 caught, 17 survived. All 17 are equivalent:
  - 7: the operands of a difference that is squared or compared with zero
    swapped (`distance_squared` x3, `distance_squared_xz` x2, `distance_xz`
    x2): `(a - b)^2 == (b - a)^2`, and `a - b == 0` iff `b - a == 0`;
  - 3: the same swap inside `abs_f32` in `is_near`;
  - 3 in `distance_xz_octagon`: the swap inside the two `abs_f32` and `<` to
    `<=` (on a tie both pick the same value);
  - 1: `z_squared * 1.0` to `z_squared / 1.0` in `length_xz` (this
    multiplication by 1.0 is the match artefact of the C; the port has since
    dropped it, `length_xz` is now `sqrt(x * x + z * z)`);
  - 2: `!= 0.0` to `> 0.0` on a sum of squares (`normalize`, `set_length`):
    they differ only for a NaN, which the console never produces;
  - 1: `sum += z * z` to `sum = z * z + sum * 1.0` in `length` (the same sum).

The first run (before the grid test and before the destinations had special
values) had 27 survivors; the 13 that were not equivalent are why the grid
test exists (see above), and the missing combinations were why the
destinations got special values. The second, full run is the one above. The
unit tests of the module (14 for `vec3`) are not part of this count: they
check orientation, wrapping, traps, and that the combined rotations are the
single-axis rotations in turn, bit for bit.
