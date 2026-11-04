## Findings: bt_core::math::rng (from core2/1EB5980.c)

Ported: all 13 functions, as `Rng` with two `Stream`s and two constants
(`crates/bt-core/src/math/rng.rs`), plus the helper
`bt_core::math::float::truncate_to_i32` for the original's float-to-int cast.

Status `verified` (2026-11-04, decomp `dd255b2`):
- Every function was compared against the original in the MIPS runner,
  driven by `verification/specs/bt_core/math/rng.toml`. That makes 6,771
  cases, 127 of them ending in the original's trap, without a mismatch.
- In a crossfuzz trial, `func_800DC128` ran 23,675 executions without a
  finding. For `func_800DC178` see the B-10 entry below.

- **[G, latent]** `func_800DC128`, `func_800DC214`: when `lo` or `hi` lie
  near the limits of `s32`, the sum `(f32)(hi - lo) * unit + (f32)lo` rounds
  to 2^31 or beyond. `trunc.w.s` then raises an unimplemented-operation
  exception, which cannot be masked, and the game stops. `hi - lo` also
  wraps when the difference overflows. Reachable only with such arguments;
  the callers pass small constants or 16-bit fields. The port reproduces the
  stop as a panic, and the runner compares the two.
- **[D]** `func_800DC128`: `include/core2/1EB5980.h` declares the return
  type `u8`, but the definition returns `s32`. The callers do not narrow the
  result (IDO leaves that to the callee), so they all see the full word. The
  mole's dialog (`overlays/su/mole.c`) draws message ids 0xD6F to 0xD7D
  through it, so the `u8` in the header misleads.
- **[D]** `func_800DC324`: declared `int` but returns nothing; its only
  caller (`core2/1EA9160.c`) declares it `void`. Ported without a return
  value; the harness does not compare the return register.
- **[Q] B-10** `func_800DC178`, `func_800DC264`: with `lo` just above the
  smallest normal float and `hi` = 0, the product `unit * (hi - lo)` is
  subnormal. The console flushes it to zero and returns `lo`; the host keeps
  it and returns a different value. Found by crossfuzz, not by the 500
  random cases. Unreachable through the current callers, but the same effect
  will reach physics and camera values that decay towards zero. With
  flush-to-zero on the host, 66,387 executions agreed. Open until B-10 is
  decided.
- **R-1.10a, approved by the author 2026-11-04:** `D_8011B9A0` and
  `D_8011B9A4` are initialised data in the C, but they hold values of the
  IEEE 754 single format (the bit pattern of 1.0 and the 23-bit mantissa
  mask), not game content. They are the constants `ONE_BITS` and
  `MANTISSA_MASK`, derived from the format (`docs/ROM_CONTENT_EXCEPTIONS.md`).
  The oracle test checks that they equal the build's words.
- **Verification kind** (R-6.5): changed from the automatic `pure` to
  `snapshot`, because the TU keeps four global seed words that every
  function reads or writes; the harness sets and compares them.
- **[A]** NaN, infinities and subnormals are outside the blueprint: the
  callers pass finite, normal values, and the specification's ranges
  exclude the rest. On the console (B-7, VERIFICATION §3) a subnormal or NaN
  input to `func_800DC178`, `func_800DC264` or the probability tests stops
  the game, and so does an ordered compare with NaN. The runner reproduces
  this (its test `special_float_inputs_trap_like_the_console`); the Rust side
  does not. Unreachable as long as the callers pass what the decomp shows
  them passing.
- **[A]** Nothing outside this TU reads or writes the four seed words or
  the two initialised words. A search of the decomp at `dd255b2` finds them
  only in this TU and in the bss definition, so gathering them in `Rng`
  drops no access.
- **[E]** The two streams run the same code in the original (one copy of
  each helper per stream); here `Stream` holds it once. The copies differ
  only in the seed and in the operand order of one multiplication, which
  gives the same result in IEEE 754 (no NaN is possible, because both
  operands are finite).
- **[E]** The probability tests return `int` 0 or 1 in the original and
  `bool` here.
- **[E]** The float-to-int cast is `truncate_to_i32`: `as i32` in range,
  and a panic where the console stops (out of range, infinite, NaN,
  subnormal).
