## Findings: bt_core::math::trig (from core1/1E2B200.s, hand-written assembly)

Ported: all 19 functions of the non-C unit `1E2B200` (module `bt_core::math`),
plus the four extra entry points that lie inside them, as free functions in
`crates/bt-core/src/math/trig.rs`. There is no C; the source is the assembly,
read instruction by instruction. Every item carries its `#[doc(alias)]`. The
specification is `verification/specs/bt_core/math/trig.toml`, the adapter and
the test are `port_tests/src/trig.rs` and `port_tests/tests/trig.rs` in the
runner repository.

Status `ported`, compared in the MIPS runner (2026-11-05, decomp `dd255b2` as
pinned in the runner's build): every function against the original, driven
by the specification: 21 comparisons (17 of the 19 functions, whose two shared routines run inside the others, and the four extra entry points), 32,435 cases, 1,124 of them ending in the original's float-to-int trap, without a mismatch.

The mapping entry is a `[[non_c]]` unit: it has no `status` and no
`verification` field, so the mapping is not changed (no `mapping.toml`
fragment). The verification kind is recorded in the specification:
`snapshot`. Reason (R-6.5): the unit writes two global words (the cosine and
the sine of the last call) and reads two ROM tables, so it is not `pure`.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|
| `func_800136D0` | `normalize_radians` | 1,525 | 75 | 0 |
| `func_800136E4` (entry inside `func_800136D0`) | `normalize_degrees` | 1,525 | 71 | 0 |
| `func_80013728` | `normalize_degrees_signed` | 1,524 | 85 | 0 |
| `func_80013788` | `SinCos::cos` (a field) | 1,500 | 0 | 0 |
| `func_80013798` | `sin_cos_radians` (cosine) | 1,522 | 73 | 0 |
| `func_800137AC` | `sin_cos_degrees` (cosine) | 1,527 | 62 | 0 |
| `func_800137C4` | `SinCos::sin` (a field) | 1,500 | 0 | 0 |
| `func_800137D4` | `sin_cos_radians` (sine) | 1,522 | 77 | 0 |
| `func_800137F4` | `sin_cos_degrees` (sine) | 1,527 | 47 | 0 |
| `func_80013818` | private `sin_cos` | through the five callers | | 0 |
| `func_800138BC` | `cos_radians` | 1,521 | 76 | 0 |
| `func_800138D0` (entry inside `func_800138BC`) | `cos_degrees` | 1,526 | 55 | 0 |
| `func_8001395C` | `sin_radians` | 1,521 | 62 | 0 |
| `func_80013970` (entry inside `func_8001395C`) | `sin_degrees` | 1,526 | 50 | 0 |
| `func_800139F8` | `tan_degrees` | 1,524 | 66 | 0 |
| `func_80013A5C` | `arccos_radians` | 1,537 | 36 | 0 |
| `func_80013A7C` | `arccos_degrees` | 1,538 | 37 | 0 |
| `func_80013AA0` | `arcsin_radians` | 1,538 | 30 | 0 |
| `func_80013AAC` | `arcsin_degrees` | 1,544 | 34 | 0 |
| `func_80013ABC` | private `arcsin_cells` | through the four callers and the angle functions | | 0 |
| `func_80013B70` | `atan2_degrees_with_hypot` | 1,780 | 179 | 0 |
| `func_80013B7C` (entry inside `func_80013B70`) | `atan2_degrees` | 1,644 | 7 | 0 |
| `func_80013C48` | `atan2_radians_times_ten` | 1,564 | 2 | 0 |

`func_80013818` and `func_80013ABC` have no caller outside the unit (decomp
`dd255b2`): the other functions call them. They are private helpers, compared
through their callers (`func_80013818` cannot be called alone: it takes a third
float argument in `$f16`, where the o32 convention puts it in `$a2`).
`func_80013ABC` could be called alone but is private in Rust, so it is
compared through the arcsine, arccosine and angle functions, which together
use it with both units (π/1024 and 360/2048).

### The tables (D-18) and the constants (R-1.10)

- **Sine table, `D_8003D3A0`.** `SineTable`, installed once
  (`SineTable::install`) and read through `SineTable::installed`, which panics
  when it is missing. The oracle test reads the words from the build through
  the machine and installs them before the first case; nothing of it is
  written to a file, and the values appear in no file of either repository.
- **Arcsine index, `D_8003CCA0`.** A second table the unit indexes at run time
  (see the decisions below). `ArcsineIndex`, parsed into typed parts and
  installed the same way.
- **Constants.** The scalar constants of `D_800416B0` to `D_8004170C`
  (1/(2π), 2π, 1/360, π/1024, π/2, π/18 and the value just below 1/4096) are
  code under R-1.10, as named constants with their bit patterns. The oracle
  test checks the 24 words of the build against the Rust constants before the
  first case. The immediates of the code (360, 180, 90, 270, 360/2048, 2^23,
  2^18, 2^127) cannot be read from the build; the functions that use them
  match, so they are checked there. No entry in `ROM_CONTENT_EXCEPTIONS.md`
  is needed.
- **`D_8003CC90`.** Only the first two words of the four-word block are
  accessed; the code writes them, so they are state (the cosine and the sine
  of the last call), not constants. The other two (360 and 1/360) are read
  by nothing: not by this unit, not by any other asm or C file (searched by
  name and by address in `asm/`, `src/` and `include/`). The task brief
  expected them as constants; they are not used.

### Findings

- **[Q] Second ROM table, `D_8003CCA0` (decision to check).** The arcsine
  routine (`func_80013ABC`, used by seven of the 19 functions) indexes a
  1,792-byte table at run time: a byte map from the argument's 1/64 step to a
  range, a finer map for the last two steps, seven ranges (start, first
  cell, shift) and 774 cells that index the sine table. By R-1.10 that is ROM
  content. Without a decision for it, seven functions could not be ported, so
  I applied the pattern of D-18 provisionally: a type that parses the table
  into typed parts (R-4.8), one documented global behind `install` and an
  accessor that panics, and an oracle test that installs it from the build.
  If the author wants another form, only `ArcsineIndex` and the adapter's
  `install_tables` change. Nothing of the table is in the repository.
- **[D / Q] The sine table has 2,048 values over a full period, not 1,024
  over half.** `D_8003D3A0` is 0x2000 bytes, the lookup keeps 11 bits of the
  index (mask 0x1FFC on a byte offset), the first cell after zero is
  sin(2π/2048) and the last is the mirror of it. D-18 and the task brief say
  1,024; the decision log needs the correction (a note for `DECOMP_NOTES.md`
  is in the fragments).
- **[A, checked by the oracle] The word after the table.** The lookup reads
  the cell after the one it uses, so for the last cell it reads the word at
  index 2048: padding of the data section. The port wraps to cell 0. The test
  asserts that the two words have the same bits in the build when it installs
  the table, and the specification's special values lie in the last cell
  (359.9 to 359.999 degrees, 6.2831845 radians) for sine and cosine.
- **[G, reachable] Tiny arcsine arguments get the wrong sign.**
  `func_80013ABC` takes the branch for negative arguments when the argument
  scaled by 2^18 is zero, not only when it is below zero. An argument of
  magnitude below 2^-18 therefore gives about minus its magnitude whatever its
  sign (-0.0 for zero). `func_80013B7C` and `func_80013B70` then return just
  under 360 for a tiny positive `y` instead of just over 0: the same
  direction, written with a wrap. Reproduced (the oracle compares it bit for
  bit, with the special values 1e-6 and 3e-6). Row in `DEVIATIONS.md` §1.
- **[G, unknown] No domain check on the arcsine argument.** The scaled
  argument indexes tables of fixed size: from 1.0000038 (scaled 262,145) the
  last cell of the cell table is a padding cell, which gives about 57
  degrees where 90 is right (reproduced inside the table, checked with the
  special values 1.0000038 and -1.0000038), and from about 1.0000076 the
  reads go past the table into the sine table. The callers pass matrix
  elements and dot products, which can exceed 1 by rounding, but 1.0000038 is
  32 ulps away; not traced. The port panics beyond scaled magnitude 262,145
  (with a message containing "outside", which the harness does not count as a
  float trap). Row in `DEVIATIONS.md` §1.
- **[Q, B-10] Subnormal values.** With the default values just above the
  smallest normal float, the oracle found mismatches in every function that
  truncates the angle's number of periods: the console flushes the subnormal
  product to zero and goes on, the port's `truncate_to_i32` panics on it. Without
  the `b10` switches the probe gives, of about 1,500 cases each: 72
  (`normalize_radians`), 6 (`normalize_degrees`), 68
  (`normalize_degrees_signed`), 98 and 101 (`sin_cos_radians`), 76 and 67
  (`sin_cos_degrees`), 89 (`cos_radians`), 6 (`cos_degrees`), 74
  (`sin_radians`), 6 (`sin_degrees`) and 79 (`tan_degrees`). A second kind:
  the arcsine result is subnormal for an argument near 1e-36 or smaller and
  the console flushes it to -0.0 (17 for `arcsin_radians`, 83 of 2,410 for
  `func_80013B70`, 12 of 1,824 for `func_80013B7C`, 92 of 1,696 for
  `func_80013C48`, which then differ by 360 against -0.0). `arcsin_degrees`, `arccos_radians` and
  `arccos_degrees` show none (the result stays normal, or is added to a
  quarter turn). Judged unreachable through the callers (rotations, phases,
  fields of view, stick values, direction components and a filter cutoff);
  the specification switches the values off with `b10 = ...` and the reason,
  for 16 functions, as the scalar module does. Rows in `DEVIATIONS.md` §5.
- **[A] The pair of words after a tangent.** `func_800139F8` calls the shared
  routine, so it writes the cosine and the sine words too. The port's
  `tan_degrees` returns the tangent only, and the adapter writes the words
  from `sin_cos_degrees` so that the oracle compares them. No caller reads the
  words after a tangent: I read the callers of `func_80013788` (39 mentions in
  12 files) and `func_800137C4` (19 mentions in 6 files) in the decomp; each
  follows a call of one of the four writers within a few statements, in the
  same function (`overlays/bs/firstp.c:3172` reads after `func_800137D4` with
  `func_8001395C`, which does not write, between). The four files that call
  the tangent (`core2/1EA3AA0.c`, `core2/1E9E480.c`, `overlays/ba/fpctrl.c`,
  `overlays/nc/pod/dialog.c`) read the words only in `core2/1EA3AA0.c`, in a
  function that calls the sine itself first. If a caller did,
  it would need `sin_cos_degrees` instead.
- **[A] Initial values of the pair.** The words start at 1.0 and 0.0 (the
  cosine and sine of zero) in the original's data. The port has no such
  state, so a call of `func_80013788` before any sine call (which returns 1.0
  in the original) has no counterpart. No call of that kind was found in the
  callers listed above.
- **[E] The extra entry points share code.** `func_800136E4`, `func_800138D0`,
  `func_80013970` and `func_80013B7C` are labels inside the bodies of
  `func_800136D0`, `func_800138BC`, `func_8001395C` and `func_80013B70` (in the
  build symbols of size 0, which the runner cannot call by name). They are
  ported as separate Rust functions that call the shared helpers (`wrap_to_period`,
  `phase`, `atan2_with_hypot`) with the degree constants; the oracle calls them by name (runner I13).
- **[E] One routine, four wrappers.** `func_80013798`, `func_800137D4`
  (radians) and `func_800137AC`, `func_800137F4` (degrees) are four wrappers
  of `func_80013818` that differ in the constants and in which of the two
  results they return. The port returns both (`SinCos`), as the briefing
  asked; the two callers' readers `func_80013788` and `func_800137C4` become
  the fields. The sine and cosine of `func_80013818` are computed from one
  phase, as in the original; the single-value functions (`func_800138BC` and
  the like) compute the same expression for one of them. The oracle compares
  both ways.
- **[E] Float to int.** The three conversions of the original (`trunc.w.s`
  for the number of periods and for the arcsine argument, `round.w.s` for the
  phase) use `truncate_to_i32` (the rounding is first `round_ties_even`, then
  the same check). Traps compared: 1,124 in the final run: the inputs on both sides of the
  limit of the first truncation (the largest angle that passes and the first
  ones that trap, for radians and degrees, both signs), arcsine arguments of
  8192 and more, and a vector length of zero or tiny in the angle of a vector. The helper for the rounding is private to
  the module; it could move to `bt_core::math::float` if another module needs
  it.
- **[E] Results can equal a full turn.** `normalize_radians`,
  `normalize_degrees` and `atan2_degrees` can return exactly 2π or 360: a
  remainder just below zero is moved up by a period and rounds to it. Kept
  and documented in the doc comments; the oracle compares it with the special
  values -1e-9 and -1e-5.
- **[D]** Names and wrong names: see `decomp_notes.md` in the fragments (the
  header names `func_80013728` `mlAbsNormalized` but it keeps the sign; the
  swapped `sine`/`cosine` locals in `core2/1EC8070.c`; calls of the two
  readers with an argument; `func_80013A7C` declared with two parameters in
  `core2/1ECBCC0.c`; the sine table size; the block `D_8003CC90`).
- **[Q] Names that are mine.** `normalize_degrees` for `mlNormalizeAngle`;
  `normalize_degrees_signed` for `mlAbsNormalized` (it keeps the sign);
  `atan2_degrees_with_hypot` for the `atan2?` with the amplitude;
  `atan2_radians_times_ten` for `func_80013C48`, which is the angle in degrees
  times π/18, that is the angle in radians times ten; its only caller makes a
  low-pass filter coefficient from it.

### The extra entry points

The four labels are size-0 symbols. The runner (step I13) calls them by name and runs
the code of the function that holds them, so they are ordinary entries of the
specification run by the same `check`. (The first version of this port patched a
jump over the host function in a machine of its own; that is gone.)

What the cases cover: the special values of every function are the points the
callers use and the edges of the implementation: the angles at 0, 90, 180,
270, 360 and their small neighbours, negative and large angles, the first
and last cell of the sine table (0.17578125 degrees is one cell, 359.9 to
359.999 lie in the last), both sides of the limit of the first truncation, and
for the arcsine the edges of the buckets and ranges of the index (multiples of
1/64, 63/64, 0.78125, 0.9375, 0.998046875, 4095/4096), the arguments just
beyond 1 that the table still holds, the arguments whose scaled magnitude is 0 and
the arguments that trap. They are mixed into the random cases as well (one
input in four).

### Mutation check

294 single-change mutants of the non-test code of `trig.rs`, run through the
oracle test (a mutant is caught when the test fails), the survivors then
through the unit tests of `bt_core`. The mutants are generated by a script
(`scripts/mutate.py` of the worker, not part of either repository): every
comparison (`<`, `<=`, `>`, `>=`, `==`, `!=`) changed, every `+ - * / %`
swapped, every shift direction and bit operator and `&&`/`||` flipped, every
unary minus removed, every numeric literal moved by one (the constants'
bit patterns by one bit), and the methods `wrapping_add`, `wrapping_sub`,
`wrapping_neg`, `abs`, `sqrt`, `round_ties_even` and `checked_sub`; plus 70
changes written by hand for the semantics: sine and cosine cells swapped, a
wrong constant per function, the operand order of every interpolation and of
the arcsine, the order of the early returns of the angle of a vector,
saturating casts instead of the traps, an unwrapped last cell, and the
parsing of the index table.

| | Mutants |
|---|---:|
| Compile errors (not counted) | 3 |
| Caught by the oracle | 260 |
| Not caught by the oracle, caught by the unit tests (parsing and `install` of the tables, which the oracle only meets with the real, valid ones) | 13 |
| Survived | 18 |

The first pass left 24 survivors; six were real gaps and are closed: the
size of the arcsine index (the adapter now checks that it ends where the sine
table starts and that the sine table is 0x2000 bytes plus at most 16 bytes of
padding), the limit of the first truncation (a plain `as i32` instead of the
trap went unseen, so the specification now has the angles on both sides of the
limit for radians and degrees), and four checks of the table parsing (the
lowest byte that asks for the finer map, the last cell that may be used, a
different index refused by `install`; unit tests).

The 18 survivors are equivalent or unobservable:
- the table parser's initial values (`[0; N]` of the finer map and the cells,
  the empty range), overwritten before use: 5 mutants;
- byte offsets that integer division makes irrelevant (`RANGES_OFFSET`,
  `CELLS_OFFSET` moved by one byte; `word(at + 4)` and `word(at + 8)` moved by
  one byte): 4 mutants;
- `REFINED_COUNT` 66: reads one more byte of the build (a zero) and accepts
  one more step beyond the table's domain, which the port panics on
  otherwise: 1 mutant, outside the domain the oracle can compare;
- `<=` for `<` or a different bound in conditions that cannot see the
  difference: the tangent's pole test (a cosine of exactly zero happens only at
  a sine of plus or minus 1: 2 mutants), `0.0 < y` and `x < 0.0` in the angle
  of a vector (both are non-zero after the early returns: 2 mutants) and
  `angle < 0.0` (an angle of exactly zero comes out of the arcsine only as the
  flushed -0.0 of B-10, which the specification keeps out): 5 mutants;
- the rounding trap of the phase turned into a saturating cast: unreachable,
  because the first truncation passes only for an angle below 2^31 periods
  and the remainder it leaves is then at most about 91 periods (half an ulp of
  the angle over the period), which scaled by 2^23 stays below 2^31: 1 mutant;
- the arithmetic instead of the logical shift of the phase before the 11-bit
  mask, and the mask of the shift amount (the data's shifts are at most 9):
  2 mutants.

### Checks and assumptions for the review

- **Decisions to check:** the `ArcsineIndex` pattern (above); the correction
  of D-18 (2,048 values for a full period); `SinCos` returned instead of two
  global words, and the tangent's unmodelled write; the wrap to cell 0 instead
  of reading the padding word; the 16 `b10` switches; the panic beyond the
  arcsine's table; the private rounding
  helper; the names.
- **Not verified by the oracle:** the immediates of the code that no function
  reaches with a different value (all are reached); the reads past the index
  table (the port panics, the original returns garbage, not tested); NaN and
  infinity inputs (outside the blueprint; the port panics through
  `truncate_to_i32` where the console traps); the initial values of the pair
  of words.
- **Runner notes (not findings):** the runner cannot call a label of size 0
  (a feature that takes an address would make `check_entry` unnecessary), and
  cannot pass a third float argument in `$f16`.
