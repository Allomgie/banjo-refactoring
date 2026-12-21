# Wave 1: reconciliation of the review sheets with the author's decisions

Date: 2026-12-22. Commit reviewed: `7474954`. Criteria: CRITERIA §9a (edition of
`reviews_prep`). Sheets: the 15 `R1.md` of this directory.

Sources read: `wave1/REVIEW_LIST.md`; `wave2/REVIEW_LIST.md` (it has no section on
`bt_rom` or `bt_core`, so nothing came from it); `wave3/DECISIONS_CATALOG.md`;
`wave3/REVIEW_LIST.md` (status, 144, "Open decisions from earlier", "Before wave 4",
and every line that names `bt-core`, `bt-input` or `bt-rom`); `docs/ARCHITECTURE.md`,
decision log D-1 to D-27; `docs/DEVIATIONS.md` §1 rows of the wave-1 units (lines
40-124), §2, §3, §4 and the §5 rows on `bt_core`/`bt_input` (the file is 576 KB;
the rest of §1 is later waves' code, found by searching for the wave-1 module names
and translation units).

## Withdrawals

All seven are in `bt_core.math` and rest on one decision: **D1** of
`wave3/DECISIONS_CATALOG.md` (out-parameters for `Copy` values: module APIs above
`bt_core::math` return values, `bt_core::math` keeps its destination-pointer
shape). The catalogue row carries no "accepted" mark of its own; the status of
`wave3/REVIEW_LIST.md` records the author's OK to the catalogue before the merge of
2026-11-12, CRITERIA §2 names "`bt_core::math` keeps its out-parameters" as an
author decision, and the module doc of `vec3.rs` (lines 21-26) states the shape.

| Unit | File:line | Old tag | Decision (source) | File grade before | After |
|---|---|---|---|---:|---:|
| bt_core.math | `crates/bt-core/src/math/vec3.rs:354` | major | D1 (wave3/DECISIONS_CATALOG.md) | 3.0 | 1.5 |
| bt_core.math | `crates/bt-core/src/math/geometry.rs:189` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 2.0 | 2.0 |
| bt_core.math | `crates/bt-core/src/math/quaternion.rs:413` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 2.0 | 1.5 |
| bt_core.math | `crates/bt-core/src/math/color.rs:250` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 2.0 | 1.5 |
| bt_core.math | `crates/bt-core/src/math/matrix.rs:236` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 2.0 | 1.0 |
| bt_core.math | `crates/bt-core/src/math/vec2.rs:157` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 2.0 | 1.0 |
| bt_core.math | `crates/bt-core/src/math/spatial.rs:111` | minor | D1 (wave3/DECISIONS_CATALOG.md) | 1.5 | 1.5 |

Module grade of `bt_core.math`: 2.0 to 1.5 (line-weighted 1.79 before, 1.51
after; correctness 1.0 / naturalness 1.5). Counts: 1 major, 17 minor, 11 nit
before; 0 major, 11 minor, 11 nit after. The worst file grade of the unit moves
from 3.0 (`vec3.rs`) to 2.0 (`geometry.rs`, `motion.rs`, `spline_path.rs`).

Notes on the withdrawals:
- `matrix.rs:236` also names the missing `Mat4::IDENTITY`. Withdrawn whole, not
  narrowed: the constant is the value form of `set_identity` the finding asks for
  in the same direction, and no game code builds an identity by hand (the
  `default()` then overwrite at `matrix_stack.rs:272-273` is `set_translation`).
- D1's recommendation also proposed value-returning variants *beside* the existing
  entry points of `bt_core::math`; the code at `7474954` has none, and the sources
  do not record whether the author took that part or only the "unchanged" state of
  the merge. If the variants were wanted, the missing operator impls and
  value-returning forms would be one finding of their own; this pass does not add
  it.
- The "Across the module" and "Notes for the author" sections of the
  `bt_core.math` sheet still give the reviewer's view that the destination-pointer
  API is the first thing to fix; they are left as written (the brief changes only
  findings, grades and headers).

## Units with no change

Only the `Reconciled:` header line was added:

- `bt_input` (crate root): no decision applies.
- `bt_input.mapping`: DEVIATIONS §1 rows on `core2/1E965B0.c` (the 0xFF pad and the
  unchecked ring are recorded as port panics); they do not rule out the sentinel or
  layout findings.
- `bt_input.playback`: DEVIATIONS §1 rows on `overlays/gl/record.c`.
- `bt_input.controller`: D-19, DEVIATIONS §1, §3, §5. The w10 points of
  `wave1/REVIEW_LIST.md` (`DemoSession`, envelope signatures with `RumblePoint`,
  `impl RequestQueue`, `MotorCommand` contract) are listed there as open for the
  review; no answer was found in the named sources, so the `RequestQueue` and
  `schedule_envelope` minors stay.
- `bt_core` (crate root): no decision applies.
- `bt_core.collections`: D-20, DEVIATIONS §1 (`1E8D2C0.c`, `freelist.c`,
  `1EB3750.c`, `vector.c` replaced by `Vec<T>`), wave-3 D2. D2 (the adapter, not
  the domain type, carries oracle-only bytes) supports rather than rules out the
  `Vec<u8>` return-value minor at `collections.rs:943`.
- `bt_core.time`: DEVIATIONS §1 (`1EA0690.c`, `1EA1DA0.c`), §5 (`countdown_step`).
- `bt_core.util`: DEVIATIONS §1 (`1EC0300.c`).
- `bt_rom` (crate root): no decision applies.
- `bt_rom.compression`: D-24 (own inflate, ported from the original, RFC tables
  derived in code) and DEVIATIONS §1 (`1E33E20`, `1EBE020.c`, `1EF0820`). D-24 fixes
  the algorithm, its checksums, corrupt-stream quirks and streaming steps; the
  major's direction keeps all of these and asks only for the entry representation
  and the split of `build_table`, so it stays.
- `bt_rom.crypt`: D-11, DEVIATIONS §1 (`gl/dbDll`).
- `bt_rom.read`: D-26, wave-3 144 (blanket `impl RomSource for &R`), DEVIATIONS §1
  (`1E2A0E0.c`).
- `bt_rom.tables`: D-21.
- `bt_rom.verify`: D-11, D-21, DEVIATIONS §1 (`core1/crc.c`, `gl/dbDll`), §3.

## Decisions that touch wave 1 but no finding

- D1 (wave3/DECISIONS_CATALOG.md), "module APIs return values": supports the
  out-parameter findings outside `bt_core::math` (`collections.rs:719`,
  `playback.rs:203`).
- D2 (wave3/DECISIONS_CATALOG.md): oracle-only bytes belong to the adapter; meets
  `collections.rs:943` in its favour.
- D-11 (ARCHITECTURE): ROM-dependent tamper values computed or kept as `TODO(Q-10)`
  constants; covers `TamperInputs::SUPPORTED_ROM` of `verify.rs`, a sheet notice,
  not a finding.
- D-18 (ARCHITECTURE): the sine table and arcsine index as one global each, set at
  start-up; `trig.rs`, praised by its sheet.
- D-19 (ARCHITECTURE): the `bt_input`/platform interface and per-channel motor
  commands; `controller.rs`, praised by its sheet.
- D-20 (ARCHITECTURE): the heap replaced by ownership; `bt_core::memory` has no
  sheet in this wave, and the `vector.c` replacement in `collections.rs` is praised.
- D-21 (ARCHITECTURE): anti-tamper checks dropped from play, checksummed regions as
  layout constants; `CODE_REGIONS` of `verify.rs` and the ROM layout constants of
  `tables.rs`, sheet notices, not findings.
- D-22 (ARCHITECTURE): fuzzing as a polish phase; no finding asks for it.
- D-24 (ARCHITECTURE): one ported inflate; `compression.rs`, see above.
- D-26 (ARCHITECTURE) and wave-3 144: `RomSource` re-exported through `bt_assets`,
  blanket impl for `&R` in `bt_rom::read`; praised by its sheet.
- Wave-3 144, author's decision 1: `truncate_to_u32` lives in
  `bt_core::math::float`; supports the `color.rs:205` minor (duplicate of that
  helper).
- DEVIATIONS §5 standing rule (author 2026-11-06): subnormal results accepted per
  row; no finding concerns them.
- Open, not decisions (`wave1/REVIEW_LIST.md`): w8 (motion, spatial), w9
  (`rotation_from_pitch_yaw_roll` associated vs free; `reset_to_identity` kept
  apart), w10 (controller), w12 (memory). None meets a finding except w10, see
  `bt_input.controller` above.
