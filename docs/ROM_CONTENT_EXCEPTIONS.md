# ROM content exceptions

Register of the cases of [R-1.10a](RULES.md#1-legal-boundary-the-rom):
initialised data of the original that the port writes as code because its
value follows completely from a public standard and carries no game content.

Each case needs the author's approval. Until the date is filled in, the case
is only proposed, and the data stays ROM content: the port reads it from the
ROM ([R-1.10](RULES.md#1-legal-boundary-the-rom)).

The table names the symbol and how the value is derived from the standard.
It does not copy values from the decomp, and it never lists tables, arrays,
strings, coordinates, ids or tuning values: those are never eligible.

| Symbol | TU | Rust module | Derived as | Why it carries no game content | Approved |
|---|---|---|---|---|---|
| `D_8011B9A0` | `core2/1EB5980.c` | `bt_core::math::rng` | `1.0f32.to_bits()` | The bit pattern of 1.0 in IEEE 754 single precision; the RNG ORs random mantissa bits into it to get a float in [1, 2) | 2026-11-04 |
| `D_8011B9A4` | `core2/1EB5980.c` | `bt_core::math::rng` | `(1 << (f32::MANTISSA_DIGITS - 1)) - 1` | The mask of the 23 mantissa bits of IEEE 754 single precision | 2026-11-04 |
