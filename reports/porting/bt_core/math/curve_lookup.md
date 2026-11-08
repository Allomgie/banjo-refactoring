## Findings: bt_core::math::curve_lookup (from core2/1ECD070.c)

Ported: the one function of the TU (`ml_curve_lookup`), `func_800F3780`, as
`evaluate` in `crates/bt-core/src/math/curve_lookup.rs`, with the new type
`CurvePoint`. It carries `#[doc(alias)]` for the function and for the mapping's
name of the unit. The specification is
`verification/specs/bt_core/math/curve_lookup.toml`; the adapter and the test
are `port_tests/src/curve_lookup.rs` and `port_tests/tests/curve_lookup.rs` in
the runner repository.

Status `verified`, compared in the MIPS runner (2026-11-08, decomp `dd255b2` as
pinned in the runner's build): 3,570 cases (3,000 random and the combinations
of special values), no trap, without a mismatch; plus a grid of 96,000 cases
(see "What the oracle test adds"). The mapping entry
`core2/1ECD070.c` becomes `verified` (fragment `integration/mapping.toml`);
the TU has one function and one target module.

Dependencies: only ported code: `scalar::remap_clamped` (`func_800F10B4`).
Nothing is deferred.

### Where it goes (guide §6.7)

A module of its own, `bt_core::math::curve_lookup`, and not a part of
`bt_core::math::scalar`, although it calls `scalar::remap_clamped`. The
reasons: the operation is a concept of its own (a curve over a table of
points) with a type for the points, `CurvePoint`; `scalar` is a module of
arithmetic helpers on single numbers whose doc and provenance are already two
TUs long; and the callers (31 TUs) say "curve" when they use it. The spec keeps
its own file, `curve_lookup.toml`, whose `module` is `bt_core::math::curve_lookup`
as the skeleton had it. The mapping's target module of the TU is `bt_core::math`
(the whole math tree); `check_mapping.py tree` passes.

### Type (R-5.4)

`CurvePoint` is **new**: the local struct `LocalEntry` of the TU, two `f32`
(`x`, `y`), size 8. The fragment `integration/types.toml` adds the entry with
the origin `src/core2/1ECD070.c:LocalEntry`. (`Vec2` has the same shape, but a
point of a curve is not a vector; the two stay apart.)

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800F3780` | `evaluate(table, x)` | The value at `x` of the piecewise-linear curve through a sorted table of points; the end values outside the table |

### Verification

The only callee, `func_800F10B4` (the clamped remap, TU `core2/1ECA640.c`), runs
for real on both sides (`allow`). The table is an object of the case (layout
`CurveTable`: 48 points of 8 bytes). The x of point i lies in `[i, i + 0.9]`, so
the table is sorted as the callers' tables are, and the grid value `i` is a
special value of `x_i` and of the input `x`, so that an `x` that equals a
point, the first or the last occurs. The count takes every length from 1 to 48
(the callers pass 2 to 9 and, once, 44 in `bs/kaz/wingwhack.c`). The cases are
sorted tables only (the binary search presumes them); unsorted tables are not compared.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800F3780` | `evaluate` | 3,570 | 0 | 0 |

The B-10 values are on (the `x` input has bounds, so it gets them) and no case
differs. In principle the function has the deviation of `func_800F10B4`:
with an `x` just above the `x` of the point before it and a small `y` step
the product in the remap is subnormal. The oracle did not reach it (the
tiny `x` meets the point at `x = 0` with the `y` step 0 or large in 3,570
cases). The row for `DEVIATIONS.md` §5 is in `deviations_sec5.md`, reachability
**unknown** like its callee; by the standing rule it also goes into the TU's
open questions (fragment `mapping.toml`).

### What the oracle test adds to the specification

`tests/curve_lookup.rs` has a grid test, `curve_lookup_matches_the_original_on_a_grid_of_positions`:
the points on `x_i = i / d` (d = 1, 2, 3: runs of equal `x`), every count from 1 to 48 and, for each, an `x`
below the table, on every distinct `x`, between them and above (4,800 grid points, 20 random `y` sets each,
96,000 cases), without a mismatch. The reason is in the mutation check.

### Mutation check

30 single changes in `curve_lookup.rs` (the part of the same run of 105,
`workers/w4/scripts/mutate.py`, not part of the repository), each built and
run against the oracle tests of both modules: every comparison of the outside
test (`<` for `<=`, `>`, `&&` for `||`, the first point replaced by the
second, the last by the one before), the two assignments of the outside branch
(swapped, both `last`, both 0), the last index (`len - 2`), the initial
bracket (`last - 1`, a start at 1), the loop condition (`<=`, `+ 2 <`, `lo <
hi`), the middle (without the offset, rounded up, `(hi + lo) / 2`), the
comparison and the two assignments of the search (swapped, `mid + 1`,
`mid - 1`), and the arguments of the final remap (the `x` range reversed, the
`y` range reversed, `x` and `y` exchanged, the same `y` twice, the same `x`
twice, the first argument replaced).

**Result: 28 caught, 2 survive, 0 did not build.** Two of the 28 are caught
because the call never ends (`while lo + 1 <= hi` and `while lo < hi` loop
for ever once the bracket has width one; the runner has no time limit for the
Rust side, so the mutation run killed the test after 150 seconds and counts it
as caught). The survivors are equivalent:
- the middle `(hi + lo) / 2` for `(hi - lo) / 2 + lo`: the same integer;
- the middle rounded up, `(hi - lo + 1) / 2 + lo`: the bracket that the search
  ends with does not depend on the middle, because the test
  `table[mid].x <= x` is monotone along a sorted table (also with runs of equal
  `x`); only an unsorted table would tell the two apart, and none is compared.

**A gap, closed.** The first form of the test let two changes survive: `x <=
table[0].x` and `table[last].x <= x` in the outside test. For an `x` on the first
or the last point both give the same `y` up to the last bit of the remap, and
the random cases rarely have an `x` that equals a point (a special value for
both). The test `curve_lookup_matches_the_original_on_a_grid_of_positions` in
`tests/curve_lookup.rs` closes it: for every count from 1 to 48 and with runs
of 1, 2 and 3 equal `x` in the table, an `x` below, on, between and above the
points (4,800 grid points, 96,000 cases); both changes are caught since.

### Findings

- **[D]** `core2/1EC2350.c` declares `float func_800F3780(float, s32, s32)`,
  but the definition takes `(f32 x, LocalEntry *table, s16 count)`. The call
  passes the table address and the sign-extended count as words, which works.
  Row in `integration/decomp_notes.md`.
- **[E]** The table is a slice (`&[CurvePoint]`); the `s16` count is its
  length. A count of 0 or less would read before the table in the original; no
  caller passes fewer than 2 points. The port panics for an empty slice. The
  specification's count starts at 1.
- **[E]** The two branches of the original that set `lo = last, hi = 0` (the
  `x` below the first point and the `x` above the last) are one `||` condition
  in the port; the order of the two tests is kept (the first test uses the first
  point, the second the last).
- **[A]** The tables of the callers are overlay data (ROM content, not in the
  repository). The port's callers read them into `CurvePoint`s at run time; the
  oracle builds its own sorted tables, so a table that is unsorted or has equal
  `x` values is not compared. The callers' tables are assumed to be sorted (the
  binary search presumes it); this was not checked against the data.
- **[Q]** B-10 reachability of `evaluate` is "unknown" (as `func_800F10B4`); it
  is in the TU's `open_questions` in the fragment.
