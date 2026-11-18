# ROM content exceptions

Register of the cases of [R-1.10a](RULES.md#1-legal-boundary-the-rom):
initialised data of the original that the port writes as code because its
value follows completely from a public standard and carries no game content;
and of [R-1.10b](RULES.md#1-legal-boundary-the-rom): the constant tables of a
published general data format (second table below).

Each case needs the author's approval. Until the date is filled in, the case
is only proposed, and the data stays ROM content: the port reads it from the
ROM ([R-1.10](RULES.md#1-legal-boundary-the-rom)).

The table names the symbol and how the value is derived from the standard.
It does not copy values from the decomp, and it never lists tables, arrays,
strings, coordinates, ids or tuning values: those are never eligible under
R-1.10a. The only tables are those of R-1.10b, in their own table below.

| Symbol | TU | Rust module | Derived as | Why it carries no game content | Approved |
|---|---|---|---|---|---|
| `D_8011B9A0` | `core2/1EB5980.c` | `bt_core::math::rng` | `1.0f32.to_bits()` | The bit pattern of 1.0 in IEEE 754 single precision; the RNG ORs random mantissa bits into it to get a float in [1, 2) | 2026-11-04 |
| `D_8011B9A4` | `core2/1EB5980.c` | `bt_core::math::rng` | `(1 << (f32::MANTISSA_DIGITS - 1)) - 1` | The mask of the 23 mantissa bits of IEEE 754 single precision | 2026-11-04 |
| `D_801259B0` | `core2/1EA78C0.c` | `bt_game_core::world::triggers` | `core::f32::consts::SQRT_2` (the unit's oracle test confirms the bit pattern) | The square root of two in IEEE 754 single precision, a float literal that the decompilation declares as a read-only object to match the literal pool (Q-4b1-18) | 2026-11-18 |
| `D_80125B00` | `core2/1EAC810.c` | `bt_game_core::world::scene` (culling) | `core::f32::consts::SQRT_2` (the unit's oracle test confirms the bit pattern) | As `D_801259B0`: the same literal in the scene's culling (Q-4b1-18) | 2026-11-18 |

## Tables of a published data format (R-1.10b)

The DEFLATE decoder (`bt_rom::compression`) has four copies of each table in
the original: the boot copy, core1, the C streamer of core2 and the
hand-written loader of core2. The port has one item per table, with every
symbol as an alias. The symbols of the boot and core1 copies are named in the
decomp (`boot_border`, `border`, …); the core2 ones were matched by their use
(the code-length order is read while a dynamic block header is parsed, the
length bases are passed to the table builder with 257 simple codes, the masks
are indexed by a bit count).

| Table | Symbols (boot, core1, core2 C, core2 hasm) | Rust item | Derived as | Why it carries no game content | Approved |
|---|---|---|---|---|---|
| Order of the code-length codes | `boot_border`, `border`, `D_801231F0`, `D_80126640` | `compression::CODE_LENGTH_ORDER` | The list of RFC 1951 §3.2.7, written from the RFC's text | Fixed by the format: a dynamic block header lists its code-length code lengths in this order | 2026-11-09 |
| Length codes 257–285: base lengths | `boot_cplens`, `cplens`, `D_80123204`, `D_80126654` | `compression::length_base` | RFC 1951 §3.2.5: base 3, each next base = base + 2^(extra bits); code 285 is length 258 | Fixed by the format | 2026-11-09 |
| Length codes: extra bits | `boot_cplext`, `cplext`, `D_80123244`, `D_80126692` | `compression::length_extra_bits` | RFC 1951 §3.2.5: 0 for codes 257–264, then one more every four codes up to 5; 0 for code 285 | Fixed by the format; the original's marker 99 for the codes 286 and 287, which never occur, is zlib's and not taken: the port rejects those codes itself | 2026-11-09 |
| Distance codes 0–29: base distances | `boot_cpdist`, `cpdist`, `D_80123264`, `D_801266B2` | `compression::distance_base` | RFC 1951 §3.2.5: base 1, each next base = base + 2^(extra bits) | Fixed by the format | 2026-11-09 |
| Distance codes: extra bits | `boot_cpdext`, `cpdext`, `D_801232A0`, `D_801266EE` | `compression::distance_extra_bits` | RFC 1951 §3.2.5: 0 for codes 0–3, then one more every two codes up to 13 | Fixed by the format | 2026-11-09 |
| Bit masks | `boot_mask_bits`, `mask_bits`, `D_801232C0`, `D_8012670C` | `compression::low_bits` | `(1 << n) - 1` for n = 0..16 | The mask of the low n bits; the declared array of `D_801232C0` runs on into unrelated data, which is not part of the table | 2026-11-09 |
