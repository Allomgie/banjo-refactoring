## Findings: bt_core::math::color (from core2/1ECBCC0.c)

Ported: the 20 colour functions of the TU (`ml_mtx_color`) as free functions in
`crates/bt-core/src/math/color.rs`, in the order of the original, with four new
colour types. The 11 matrix functions are in `bt_core::math::matrix` (report
`matrix.md`); `func_800F2984` is not ported (mapping: `bt_render::camera`).
Every item carries its `#[doc(alias)]`. The specification is
`verification/specs/bt_core/math/color.toml`; adapter and tests are
`port_tests/src/color.rs` and `port_tests/tests/color.rs`.

Status: the 20 functions are compared in the MIPS runner (2026-11-08, decomp
`dd255b2`): 10,379 cases, 273 of them ending in the original's float-to-int
trap, without a mismatch (this includes 8,867 explicit cases of mixed colours,
see below). The TU stays `in_progress` (see `matrix.md`).

Dependencies: only `float::truncate_to_i32`. Nothing outside the TU is called.

Verification kind `pure` confirmed (R-6.5), `verification_source = "auto"`
removed: no global, and no function touches memory other than through its
arguments.

### Types (R-5.4)

Four **new** types, in `bt_core::math::color`: `Rgb8` and `Rgba8` (bytes),
`IntRgb` and `IntRgba` (`i32` channels). The original has none: the functions
take `u8 *` and `s32[3]`, `s32[4]` (one caller declares `u32[4]`; one function
declares `s32` for pointers). They are colours, not vectors (no arithmetic,
named channels), so `IntVec3` is not reused. The fragment
`integration/types.toml` adds the four entries.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800F2E60`, `func_800F2E7C` | `copy_int_rgb`, `copy_int_rgba` | copy of an int colour |
| `func_800F2EA0`, `func_800F2EBC` | `copy_rgb8`, `copy_rgba8` | copy of a byte colour |
| `func_800F2EE0`, `func_800F2EFC` | `rgb8_to_int_rgb`, `rgba8_to_int_rgba` | widening |
| `func_800F2F20`, `func_800F2F3C` | `int_rgb_to_rgb8`, `int_rgba_to_rgba8` | narrowing to the low eight bits |
| `func_800F2F60` | `scale_int_rgb` | int colour times a float, truncated |
| `func_800F2FD0` | `scale_rgb8` | byte colour times a float, stored as bytes |
| `func_800F31DC`, `func_800F31EC`, `func_800F31FC` | `set_int_rgb`, `set_rgb8`, `set_rgba8` | set the channels |
| `func_800F3214` | `lerp_int_rgb` | blend, returns whether `t == 1` |
| `func_800F32D4` | `lerp_int_rgb_over_time` | `t = elapsed / duration` capped at 1 (no caller) |
| `func_800F3320` | `lerp_rgb8` | byte blend, `t` capped at 1, returns whether it is 1 |
| `func_800F35AC`, `func_800F362C` | `clamp_int_rgb_to_rgb8`, `clamp_int_rgba_to_rgba8` | clamp to 0..255 (no caller) |
| `func_800F36D4`, `func_800F371C` | `int_rgb_equal`, `int_rgba_equal` | equality |

### Verification

| Function | Cases | Traps | Mismatches |
|---|---|---|---|
| `func_800F2E60` | 549 | 0 | 0 |
| `func_800F2E7C` | 549 | 0 | 0 |
| `func_800F2EA0` | 525 | 0 | 0 |
| `func_800F2EBC` | 525 | 0 | 0 |
| `func_800F2EE0` | 535 | 0 | 0 |
| `func_800F2EFC` | 535 | 0 | 0 |
| `func_800F2F20` | 550 | 0 | 0 |
| `func_800F2F3C` | 550 | 0 | 0 |
| `func_800F2F60` | 500 | 63 | 0 |
| `func_800F2FD0` | 500 | 16 | 0 |
| `func_800F31DC` | 500 | 0 | 0 |
| `func_800F31EC` | 500 | 0 | 0 |
| `func_800F31FC` | 500 | 0 | 0 |
| `func_800F3214` | 500 (+250 grid) | 122 | 0 |
| `func_800F32D4` | 500 (+175 grid) | 63 | 0 |
| `func_800F3320` | 500 (+250 grid) | 9 | 0 |
| `func_800F35AC` | 500 | 0 | 0 |
| `func_800F362C` | 500 | 0 | 0 |
| `func_800F36D4` | 536 (+4,096 grid) | 0 | 0 |
| `func_800F371C` | 525 (+4,096 grid) | 0 | 0 |

B-10: the special values just above the smallest normal float are on for all
functions and show no difference (the products are of integers or bytes with
a factor, never subnormal), so no row is needed.

The float-to-byte store (`func_800F2FD0`, `func_800F3320`) is compared up to
the traps: scales and blend factors up to 1e10 are among the special values.
Past 2^31 the original stops (the unsigned conversion of IDO traps there on the
console model of the runner), as the port's `truncate_to_i32` does.

What the grid adds: every combination of channel values for the two
comparisons (the uniform special values cannot make two channels equal and the
third not), and mixed colours against the values of `t` that decide the cap and
the done flag, and the quotient of the timed blend on both sides of 1.

### Mutation check

292 valid mutants of the code part of `color.rs` (2 more did not build): every
operator, comparison, literal, index, field, unary minus, statement, plus
hand-written ones (wrapping instead of saturating store, other clamp bounds,
comparisons that ignore a channel, no cap, the cap below 0 too, inverted
quotient, plain casts without the trap). 281 killed; 11 survived, all
equivalent:
- `t > 1` to `t >= 1` in the timed blend and in the byte blend (a `t` of 1
  stays 1), and the done flag `>=` after the cap;
- the integer difference `to - from` without `wrapping_sub` (identical in
  release; a debug build would panic on overflow, which is why the port writes
  `wrapping_sub`);
- the addend order of a sum (3, commutative), a factor order, `+ 0.0`,
  `min` instead of the comparison, `max`/`min` instead of `clamp`.

No gap was left to close.

### Qwen drafts (O-9)

Assembly changes (the fewest to compile together): private and `pub(crate)`
drafts made `pub` (`func_800F2E7C`, `func_800F2F3C`, `func_800F2F60`,
`func_800F3320`, `func_800F35AC`, `func_800F362C`, `func_800F36D4`; otherwise
dead code under `-D warnings`); the imports (`truncate_to_i32`, `IntVec3`);
`pub mod color`. The drafts model the colours as `[u8; 3]`, `[u8; 4]`,
`[i32; 4]` and `IntVec3`; the oracle adapter of the raw run used those.

Raw result per function:

| Function | Raw oracle result | Fixes (category) |
|---|---|---|
| `func_800F2E60` | 0 mismatches | types (`IntVec3` to `IntRgb`); naming |
| `func_800F2E7C` | 0 mismatches | types (`[i32; 4]` to `IntRgba`); naming |
| `func_800F2EA0` | 0 mismatches | types (`[u8; 3]` to `Rgb8`); naming |
| `func_800F2EBC` | 0 mismatches | types (`Rgba8`); naming |
| `func_800F2EE0` | 0 mismatches | types; docs: no-return note moved to the module |
| `func_800F2EFC` | 0 mismatches | types; naming (`copy_u8_rgba_to_i32_rgba` to `rgba8_to_int_rgba`) |
| `func_800F2F20` | 0 mismatches | types; naming |
| `func_800F2F3C` | 0 mismatches | types; docs: "used by the colour helpers" was empty, now the caller |
| `func_800F2F60` | 0 mismatches | semantics: the draft **returned the third component**; the C has no `return` and no caller reads a value (the spec compares no `$v0`, so the oracle could not see it; found in review); docs: "the result is the scaled third component" removed; types |
| `func_800F2FD0` | **186 of 500 mismatches** | semantics: a negative product stores **255** (IDO converts through the unsigned cast), the draft wrapped; a helper `float_to_byte` models it; docs: the draft's "wraps modulo 256" and its callers ("Witchyworld power-hut, furnace-fire, star-spinner", fire belongs to `func_800F2F60`) were wrong; types |
| `func_800F31DC` | 0 mismatches | types; docs checked against the caller |
| `func_800F31EC` | 0 mismatches | types |
| `func_800F31FC` | 0 mismatches | types |
| `func_800F3214` | 0 mismatches | types; style: constant kept |
| `func_800F32D4` | 0 mismatches | types; docs: references to private constants removed |
| `func_800F3320` | **57 of 500 mismatches** | semantics: the same byte store as `func_800F2FD0`; the draft computed the done flag before the cap (equivalent) and was restructured to follow the C; docs: "wrapping modulo 256" wrong |
| `func_800F35AC` | 0 mismatches | types; style: clamp helper shared |
| `func_800F362C` | 0 mismatches | types; style |
| `func_800F36D4` | 0 mismatches | types (`IntRgb`); docs: the 0 in `$v0` stated |
| `func_800F371C` | 0 mismatches | types (`IntRgba` for `[u32; 4]`; equality of the words is the same) |

Summary: 29 of 31 drafts of the whole TU were right against the oracle as
drafted (18 of the 20 colour drafts). The two errors have one cause: the
conversion of a float to `u8` (the unsigned cast of IDO saturates a negative
value to 255, the draft assumed the wrap of the plain cast). Review found one
more, invisible to the oracle: an invented return value in `func_800F2F60`.
No error in the order of float operations. The remaining fixes are types (all
20: arrays and `IntVec3` to colour structs), naming and docs. The docs were
the weakest part: wrong callers (`func_800F2FD0`), wrong wrap claim
(`func_800F2FD0`, `func_800F3320`), an invented result (`func_800F2F60`), and
statements that no source supports.

### Findings

- **[D]** Missing returns and `s32` types of ten functions, `s32` for the
  pointers of `func_800F32D4`, `func_800F36D4` without return on unequal
  paths, `u32[4]` against `s32[3]`, wrong caller list in the mapping. Rows in
  `integration/decomp_notes.md`.
- **[E]** The float-to-byte store: the unsigned conversion, in the module doc
  and the oracle test.
- **[Q]** `float_to_byte` could move to `bt_core::math::float` as
  `truncate_to_u32` if other modules need it; the copy and equality functions
  duplicate `vec3::copy_int` and `vec3::equal_int` for another meaning (kept as
  colour functions, not merged, guide 6.7). Both in the TU's `open_questions`.
- **[A]** The spec keeps the duration of `func_800F32D4` above zero: a zero
  duration gives 0/0, which traps on the console; the port computes the NaN
  and panics in the conversion (no stores before it). The function has no
  caller.
- No caller in the game: `func_800F32D4`, `func_800F35AC`, `func_800F362C`.

### Decisions to check

- Colour types instead of `IntVec3` and arrays (author's instruction), and the
  decision not to merge the copies and the equality with the vector library.
- The private helper `float_to_byte` instead of a change to `float.rs`.

### Open questions

The two [Q] above.
