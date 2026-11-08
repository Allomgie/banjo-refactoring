## Findings: bt_core::util (from core2/1EC0300.c, core2/1EB45C0.c)

Ported: the 17 functions that the mapping gives to `bt_core::util` from
`core2/1EC0300.c` (Rare's string library) and the one from `core2/1EB45C0.c`
(`func_800DB8BC`, seconds as `h:mm:ss`), as free functions in
`crates/bt-core/src/util.rs` in the order of the original, with one new type,
`FormatArg`. Every item carries its `#[doc(alias)]`. The specification is
`verification/specs/bt_core/util.toml`; the adapter and the tests are
`port_tests/src/util.rs` and `port_tests/tests/util.rs` in the runner
repository.

Status `in_progress` for both TUs (fragment `integration/mapping.toml`): the
port is compared against the original and every function passes, but
`core2/1EC0300.c` also feeds `bt_assets::text` (`func_800E71B8`) and
`core2/1EB45C0.c` feeds `bt_game::subsystems::progress` and
`bt_game::subsystems::cutscene`, so a TU becomes `ported` with its last
module (porting guide O-8). Nothing is deferred: all 18 functions of the module
are ported. Verification kind `pure` is confirmed for `core2/1EC0300.c` (R-6.5),
and `verification_source = "auto"` is removed: the TU defines no global and no
function of this part reads or writes memory other than through its arguments.
For `core2/1EB45C0.c` the kind of the TU stays `snapshot` (its other parts read
the play-time array); `func_800DB8BC` itself is pure, and the specification says
`pure` for the module part. (The mapping has no per-function override in use;
the coordinator may add `verify_override` for `func_800DB8BC`.)

### What replaces what

The mapping gives eight functions of the TU to `none::replaced_by_std`:
`func_800E6A10` (concatenate), `func_800E6A58` (append one character),
`func_800E70DC` (compare), `func_800E715C` (copy), `func_800E7188` (length),
`func_800E72E0` and `func_800E7324` (case in place) and `func_800E73D4`
(clear). They are not ported (guide §6.6). The ported functions use the
standard-library form (`push`, `extend_from_slice`, `clear`), and the oracle
proves the equivalence on every case of every function that calls them: the
original runs the real `func_800E6A10` and `func_800E6A58` (`callees = "tu"`,
and `allow` for `func_800DB8BC`, which is in another TU), and the port's string
is compared byte for byte (see "Strings"). The one place where the two differ
is a character of zero (see [E]).

### Type (R-5.4)

`FormatArg` is **new** (`bt_core::util`, kind `enum`): the typed form of the
original's `va_list`. It is not a layout of the original; the fragment
`integration/types.toml` adds the entry with `source = "local-matches"`.

### Names

| Original | Rust | What it does |
|---|---|---|
| `func_800DB8BC` | `append_clock_time` | appends seconds as `h:mm:ss` |
| `func_800E6A90` | `append_hex_bytes` | appends `0xNN ` per byte of a string; no caller |
| `func_800E6AFC` | `append_hex_byte` | `0xNN`, lowercase |
| `func_800E6B7C` | `sign_of` | -1 for a negative value, else 1 |
| `func_800E6BAC` | `append_float_two_decimals` | integer part, `.`, two truncated decimals |
| `func_800E6CA8` | `append_float` | the same with a number of decimals; no caller |
| `func_800E6DB4` | `append_int` | decimal integer |
| `func_800E6DD8` | `append_int_styled` | decimal integer with prefix character and glyph digits |
| `func_800E6F7C` | `append_hex_word` | `0x` and 8 lowercase digits |
| `func_800E6FEC` | `append_dotted_hex_word_upper` | `0.` and 8 uppercase digits; no caller |
| `func_800E705C` | `append_hex_byte_upper` | `0xNN`, uppercase; no caller |
| `func_800E71EC` | `delimited_strings_equal` | equality up to a common end or delimiter; no caller |
| `func_800E7254` | `skip_past_delimiter` | the rest behind the next delimiter; no caller |
| `func_800E729C` | `token_before_delimiter` | the bytes before the next delimiter; no caller |
| `func_800E7368` | `append_binary` | 32 binary digits |
| `func_800E73DC` | `format_replace` | clear, then format; no caller |
| `func_800E7428`, `func_800E7480` | `format_append` | the mini sprintf (`%b %c %d %f %p %s %x`); two copies merged |

### Shape (the decision for the author)

The original writes into caller buffers of bytes. The port keeps the string,
not the buffer: a destination is a `&mut Vec<u8>` that holds the string so far,
and the functions append to it. The vector never holds a zero (the original
cannot tell one from the end). Source strings are `&[u8]`. The game's text is
bytes, not UTF-8 (the font digits at 0x10..0x19, bytes above 0x7F; the original's
`char` is unsigned, which the oracle confirms: literal bytes 0x80 and 0xFF of a
format are appended). Float formatting follows the original's `f32` arithmetic
and its truncation, not Rust's formatter (R-4.5a); the oracle shows that
this is not the same: 1.01 prints as `1.00`.

The alternative (writing into a `&mut [u8]` with the terminator) would put the
C buffer discipline into every caller. The oracle compares the original's
writes either way: the adapter builds the `Vec` from the bytes before the first
zero of the original's buffer, calls the port and writes the result back behind
them with a zero, then the harness compares the whole buffer, so a write before
the first zero or behind the terminator would show.

### Verification

The module has no state and no ROM words. The code outside the TU of
`func_800DB8BC` runs for real (`allow`: `func_800E6A10`, `func_800E6DB4`,
`func_800E6DD8`).

Compared in the MIPS runner (2026-11-08, decomp `dd255b2` as pinned in the
runner's build): every function against the original, driven by the
specification: 24,383 cases, 342 of them ending in the original's float-to-int
trap, without a mismatch; plus 145,404 explicit cases (see "What the oracle test
adds"). The module can become `verified`.

| Original | Rust | Spec entries | Cases | Traps | Mismatches |
|---|---|---:|---:|---:|---:|
| `func_800DB8BC` | `append_clock_time` | 1 | 1,024 | 0 | 0 |
| `func_800E6A90` | `append_hex_bytes` | 1 | 1,000 | 0 | 0 |
| `func_800E6AFC` | `append_hex_byte` | 1 | 1,010 | 0 | 0 |
| `func_800E705C` | `append_hex_byte_upper` | 1 | 1,010 | 0 | 0 |
| `func_800E6F7C` | `append_hex_word` | 1 | 1,015 | 0 | 0 |
| `func_800E6FEC` | `append_dotted_hex_word_upper` | 1 | 1,015 | 0 | 0 |
| `func_800E7368` | `append_binary` | 1 | 1,010 | 0 | 0 |
| `func_800E6DB4` | `append_int` | 1 | 1,028 | 0 | 0 |
| `func_800E6DD8` | `append_int_styled` | 1 | 1,980 | 0 | 0 |
| `func_800E6B7C` | `sign_of` | 1 | 1,036 | 0 | 0 |
| `func_800E6BAC` | `append_float_two_decimals` | 1 | 1,031 | 32 | 0 |
| `func_800E6CA8` | `append_float` | 1 | 1,120 | 27 | 0 |
| `func_800E71EC` | `delimited_strings_equal` | 1 | 1,002 | 0 | 0 |
| `func_800E7254` | `skip_past_delimiter` | 1 | 1,002 | 0 | 0 |
| `func_800E729C` | `token_before_delimiter` | 1 | 1,002 | 0 | 0 |
| `func_800E7480` | `format_append` | 4 (d, c, f, s) | 4,000 | 108 | 0 |
| `func_800E7428` | `format_append` | 2 (words, doubles) | 2,049 | 86 | 0 |
| `func_800E73DC` | `format_replace` | 2 (words, doubles) | 2,049 | 89 | 0 |


**Layouts.** A destination is a 96-byte `Buffer` (a short prefix string, a zero,
more bytes); sources are `Text16`, `Bytes8`, and the pair `EndA8`/`EndB8` for
`func_800E71EC`. A format is a layout of two directives and literals, per kind
of directive (`FmtInt`, `FmtChar`, `FmtFloat`, `FmtText`) with an argument layout
each (`ArgsInt`, `ArgsChar`, `ArgsFloat`, `ArgsText`): a random word is not at
the same time an integer, a valid pointer and half of a valid double. The
specification's header explains the layouts and the special values.

**Traps.** The traps are the float-to-int stop in `func_800E6BAC`,
`func_800E6CA8` and the `%f` directive (a value of 2^31 or more in magnitude, the
special values 2147483648, -2147483648, 3e9, and doubles 2^31 and -2^31). The
minus sign written before the stop stays in the buffer on both sides, and the
runner compares it.

**The B-10 values** (just above the smallest normal float) are on for every
function with a float range: no function of this module has a subnormal result
for them (a tiny value truncates to zero before anything is subtracted), so no
`b10` switch and no row for `DEVIATIONS.md` §5.

### What the oracle test adds to the specification

`tests/util.rs` has six more tests, each a grid of explicit cases through the same
adapter (145,404 cases in all):

- **integers and the clock:** the neighbours of every power of ten in both signs
  with three prefix strings and five prefix/glyph settings; every second of the
  first two hours and the hour boundaries up to 300 hours, and the extremes;
- **hex, binary and the dump:** every byte value, every word `b << k` and
  `(b << k) - 1`, and byte strings with early zeros;
- **floats:** 6,600 values (hundredths, eighths, thousandths and the limits of
  the `i32` conversion) with `func_800E6BAC`, `func_800E6CA8` with 0 to 9
  decimals, and `func_800E6B7C`;
- **delimiter helpers:** all pairs of 78 short strings built from `a`, `b`, `;`
  with a zero or a delimiter and a tail, with four delimiters (this also puts a
  delimiter of zero and the empty strings into `func_800E71EC`);
- **mixed formats:** all 343 formats of three directives from `bcdfpsx` between
  literals, plus special ones (`%%`, an unknown letter, control bytes, bytes above
  0x7F, an empty format), each with four sets of arguments built by walking
  the format with the `va_arg` alignment (a double after an odd number of words
  skips one), for `func_800E7480` (including strings through pointers) and, for
  the formats without strings, `func_800E7428` and `func_800E73DC` with the
  arguments as parameters;
- **a character of zero:** see [E] below.

### Mutation check

165 single changes of the port's code (`workers/w5/scripts/mutate.py`, not part of
the repository), each built and run against the oracle test file (all seven
tests): for the hex appender every constant, mask, shift, comparison, digit
base, letter offset, case flag and the order of marker and zero; for the clock
the divisors, moduli and padding comparisons (`<` to `<=` and `< 9`), each
colon, the padding, the order of the parts; for the dump the stop at zero, the
separator and the case; for the sign every comparison and result; for both
float formatters the sign test, the sign character, the missing negation, the
cast instead of the checked conversion, each constant of the product, the
comparison and the padding, the operand order of the subtraction, the number
of decimals (one too many, one too few), the multiplier, the digit offset; for
the integer appender the sign test, the prefix (missing, always, wrong
branch), the start value of the divisor and the comparison of the loop, the
division step, the zero digit, the glyph base and its flag, the digit by
remainder, the loop bound and the assertion; for the delimiter helpers every
comparison, the `&&`/`||` of both ends, each operand and zero or delimiter
check, the step, the result and the slice bounds; for the binary appender the
order, the length (31 and 33), the bit test, the digits; for the format
function the literal test, the control-byte bound (`>`, `>= 0x21`, `>= 0x1F`,
signed, none), the end of the format, each directive's callee, the character,
the sign of the double, the string cut, the default branch and the missing
clear of `func_800E73DC`.

**Result: 160 caught, 5 survive, 0 did not build.** Four survivors are
equivalent:
- `append_float` with `(value as i32) as f32` for the checked conversion in the
  decimal loop: the first conversion of the same value has passed, and every
  later value is below 10, so nothing can trap or saturate;
- `append_float` with the two statements of a step swapped (`append_int(... value * 10.0)`
  before `value *= 10.0`): the same product;
- `append_int_styled` with `wrapping_abs` for `wrapping_neg` (the mutant meant "no
  negation", but a negative value gives the same number);
- `format_append` with `out.push(other)` for `push_char(out, other)` in the default
  branch: the byte is never zero there (a zero directive ends the format first).

The fifth is a gap of the oracle, closed by a unit test: removing the check of a
directive byte of zero (a format that ends in `%`). The original goes on
scanning behind the terminator there, so the oracle never feeds it such a
format and cannot see the check; the port stops. The unit test
`a_format_that_ends_in_a_percent_sign_stops_there` catches it (checked by
running that mutant against the unit tests).

Hangs count as caught: a change that makes the Rust function loop forever
(`while value <= divisor`) fails the run by its time limit.


### Findings

- **[G, latent]** `func_800E6DD8` (`func_800E6DB4`, the `%d` directive): the
  smallest `i32` never terminates; the port panics. The callers print counters,
  scores and times. Row in `deviations.md`.
- **[G, latent]** `func_800E6CA8`: a negative `decimals` loops about 2^32 times;
  the port's parameter is a `u32`. No caller.
- **[G, latent]** `func_800E7480`, `func_800E7428`, `func_800E73DC`: a format that
  ends in `%` goes on scanning behind the terminator; the port stops at the end of
  the format. The three have no caller (`func_800E7480` is called only by the other
  two).
- **[G, latent]** The same three: the arguments are read without a check of their
  kind; the port is typed and panics on a mismatch.
- **[G, latent]** `func_800E71EC`, `func_800E7254`: read the bytes behind the
  terminator when the strings are empty or the delimiter is zero. Reproduced; the
  port panics at the end of the slice. No caller.
- **[G, latent]** `func_800E6FEC` writes `0.` where `func_800E6F7C` writes `0x`.
  Reproduced. No caller.
- **[D]** `func_800E6B7C`: the first parameter is never read and both callers pass
  an uninitialised pointer; the `case 0` of the callers' `switch` (it would append
  that pointer) is dead because the function returns -1 or 1.
- **[D]** `func_800E7368` and `func_800E73DC` are declared `int` and return nothing.
- **[D]** `func_800E73DC`: `short first_arg, s32 param_3` are the first words of an
  unprototyped variadic list (the saved a2 and a3).
- **[D]** `func_800E6A90`, `func_800E7368`, `func_800E73DC`, `func_800E7480`: some
  string pointers are typed `s32`.
- **[D]** `func_800E71EC`, `func_800E7254`, `func_800E729C`: the delimiter is passed
  as a string and only its first byte is used; `func_800E7254` has an implicit `int`
  return type and returns a pointer. The port takes the byte.
- **[A]** The strings the oracle generates are always terminated inside the object,
  and no format ends in `%`; unterminated input (which the original reads past) is
  outside what the oracle compares. The port is lenient where it can be
  (`take_while` stops at the end of a slice) and panics where it indexes
  (the delimiter helpers).
- **[A]** The register convention of the variadic functions: `func_800E7428` and
  `func_800E73DC` read their list from the home slots of a2 and a3 and the stack
  above them (the compiled prologue saves them there). The oracle passes the words
  as ordinary arguments (a2, a3, then the stack), and the port gets them typed; the
  match shows that the list starts at a2 and continues without a gap through a3 into
  the stack.
- **[A]** B-7: a NaN or subnormal operand stops the console and the port computes a
  value; the ranges keep both out (the B-10 values are normal floats).
- **[E]** Strings are `Vec<u8>` buffers (see "Shape").
- **[E]** `func_800E6A58` (append a character) is `push`, except for a character
  of zero: the original writes the zero and then a second terminator behind it, so
  the string is unchanged but the byte after the old terminator becomes zero. The
  port drops the zero. Only `%c` with a low byte of zero reaches it. No reader of a
  string sees the difference; the test
  `a_character_of_zero_differs_only_behind_the_terminator` runs nine such cases
  and checks that the string, the bytes before it and everything else agree, and
  that the one difference is that byte.
- **[E]** `func_800E7428` and `func_800E7480` are one function: the first walks to
  the end of its destination and calls the second, and every appender it calls
  walks there anyway. `func_800E73DC` is a clear and that function. Each original is
  in the specification and compared against its Rust function.
- **[E]** `func_800E6B7C` is called as `sign_of(value) == -1` instead of a `switch`
  with a dead `case 0`.
- **[E]** The conversions to `i32` are `truncate_to_i32` (R-4.5b).
- **[E]** `func_800E6CA8` takes `decimals` as `u32` (see [G] above).
- **No caller** in the game, searched in the decomp at `dd255b2` and as `jal` targets
  in the build: `func_800E6A90`, `func_800E6CA8`, `func_800E6FEC`, `func_800E705C`,
  `func_800E71EC`, `func_800E7254`, `func_800E729C`, `func_800E73DC`,
  `func_800E7428`. Reached only from uncalled functions: `func_800E6AFC` (from
  `func_800E6A90`), `func_800E6B7C` (from the float formatters), `func_800E6BAC`,
  `func_800E6F7C`, `func_800E7368` (from `func_800E7480`). Their doc comments say so.

### Decisions to check

1. **Shape:** `Vec<u8>` strings (see "Shape"). The slice form would be a mechanical
   change of the signatures.
2. **`FormatArg::Double(f64)`** needs a `// lint: allow(f64)`: the original's `%f`
   reads a double from the argument list. The alternative is the raw bits.
3. **Dead-code-like functions** are ported and compared as the guide asks, though
   nothing calls them. The three formatters with a `va_list` are probably the
   remains of a debug print.
4. **`func_800E6DD8` for the smallest `i32` panics** (a hang in the original); no
   caller reaches it.
5. **Per-function verification kind** for `func_800DB8BC` (see the status above).

### Open questions

None.
