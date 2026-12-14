# Findings report: `bt_game_core::subsystems::dialog::first_time` (wave 4d, unit `l3/first_time`)

Port of the first-time texts (`overlays/su/dialog.c`, overlay `sudialog`): 2 functions, 224 bytes, both ported, none deferred.
Plan: `plans/4d/l3/first_time.md` (C1, C2; F1, F2). File: `crates/bt-game-core/src/subsystems/dialog/first_time.rs` (the stub 4d-0
declared), `first_time/tests.rs` (7 unit tests). Specification: `verification/specs/bt_game_core/subsystems/dialog_first_time.toml`
(7 entries, written by hand). Adapter and test (`mips-runner/port_tests`): `src/subsystems_dialog_first_time.rs`,
`tests/subsystems_dialog_first_time.rs`. Root edits: none.

## Functions (2 originals, 2 ported, 7 oracle entries of 300 cases)

| Original | Rust item | Entries | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_80800000_sudialog` | `FirstTimeTexts::find` | 1 | 300 | 0 | 0 |
| `sudialog_entrypoint_0` | `show_first_time_text` | 6 (flag set; start refused; started and set; started but read clear; refused but read set; every answer drawn) | 1800 | 0 | 0 |

The entry point asks `func_800DA298` twice on the path that starts a text, so its entries repeat with fixed per-call answers.

## Helpers

None: the adapter module has `SPEC`; the port's trait `FirstTimeWorld` is the unit's narrow world.

## Deviations from the plan

None. `DialogWorld::show_first_time_text` (the seam) is bound by the concrete world forwarding to the free function; no root edit.

## C lookups

- `sudialog_entrypoint_0`, kind unverifiable (the plan's open check, §12): the assembly (`.sudialog`, 0x80800048) shows the path that starts
  a text ends with the second `func_800DA298(flag)` and no write to `v0` after it, so the result is that flag read, as the plan assumed.
  The table is read by symbol only; no value of it is in any file of the unit.

## Glitch candidates and narrowed domains

None. The table's terminator is part of the data: the spec fixes the last row's flag at -1 so the original's walk ends inside the 80 bytes
the table has. A flag is 0 to 24 or 32767 in the cases \[A\] (the callers pass literals); `GameFlag` is a `u16`.

## Declarations added

`integration/types.toml`: `FirstTimeText` (origin `src/overlays/su/dialog.c:DialogEntry`, offsets 0x0 and 0x2), `FirstTimeTexts` (origin `[]`,
the table global). `integration/mapping.toml`: `overlays/su/dialog.c` status "ported". `integration/lib_rs.txt`:
`pub mod subsystems_dialog_first_time;`. No deferred, deviations or decomp-notes fragment.

## Deferred

Nothing closed, nothing added.

## Not needed (decision 2026-12-12)

No mutants for `first_time/tests.rs`, the oracle test's empty populate step, or the adapter's plumbing (the table read, the dispatch); of the adapter
only the stubs' argument routing was mutated. There is no descriptor or hook table in this TU, hence no `fn_addr_eq` test.

## Tests and checks

- Oracle: 2 runs (w2-o0001: the spec's special values overwrote the terminator row, 6 entries walked off the table; w2-o0002 passed).
- Unit tests: 7 (lookup of first and duplicate rows, none, set flag, no text, started, refused, signed dialog word).
- Gate: `gate_full.sh 2 --no-stamp`, see the final message (run after the last edit).
- Mutation: `scripts/mutants.toml`, 29 mutants generated once (21 of `first_time.rs`: the lookup's comparison, direction and operands, every
  branch, return, argument and the order of the calls; 8 of the adapter's stub routing). Both functions have mutants.
- **w2-0001**: 29 caught, 0 survivors, 0 build-errors. The last ticket on the final tree is quoted in the final message.
