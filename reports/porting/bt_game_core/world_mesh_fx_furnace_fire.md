# Findings report: `bt_game_core::world::mesh_fx::{furnace_fire, gold_hoard}` (wave 4d, unit `l6/furnace_fire`)

Port of the boiler boss's furnace actor (`overlays/ch/boiler/id.c`, overlay `chboilerid`, actor id 0x321) and the gold hoard's sparkle actor (`overlays/ch/idgoldhorde.c`, overlay `chidgoldhorde`, actor id 0x1BD): 25 originals (21 + 4; 3784 bytes), 20 Rust items, none deferred. Both TUs are this unit's alone: no shared-TU mapping fragment.
Plan: `plans/4d/l6/furnace_fire.md`. Files: `crates/bt-game-core/src/world/mesh_fx/furnace_fire.rs` and `gold_hoard.rs` (the stubs 4d-0 declared) with `furnace_fire/tests.rs` and `gold_hoard/tests.rs` (34 unit tests: 27 and 7). Specifications (hand-written, generated from `scratch/gen_spec.py` once and then edited by hand where noted): `verification/specs/bt_game_core/world/mesh_fx_furnace_fire.toml` (the main one, 21 entries), `mesh_fx_furnace_fire_update_reply.toml` (the descriptor and the update), `mesh_fx_furnace_fire_first_boiler.toml`, `_first_inferno.toml`, `_first_other.toml` (one entry each, see below) and `mesh_fx_gold_hoard.toml` (4 entries): 30 entries in all (the tool counts 28 entry lines, one per original and name).
Adapter and test (`mips-runner/port_tests`): `src/world_mesh_fx_furnace_fire.rs`, `tests/world_mesh_fx_furnace_fire.rs` (six oracle tests, one per specification; the generic loop with `OracleStore`, the sine table installed from the build, D-18).

**Root edits: none.** The unit's two stubs were the only files it changed in the port (`furnace_fire.rs`, `gold_hoard.rs` and their tests).

## Functions (25 originals, 20 items)

Every entry: 1500 cases (400 for the four entries of the first update), 0 mismatches in the last oracle run (6 runs in all, see below).

| Original | Rust item | Entries |
|---|---|---|
| `chboilerid_entrypoint_0` | `furnace_fire::furnace_fire_entry` (descriptor: id and the four hooks; the rest is build data) | 2 (main and the reply variant) |
| `func_8080000C_chboilerid` (first update) | `furnace_first_update` | 4 (main and three variants) |
| `func_80800128_chboilerid` (update) | `furnace_update` | 2 (the second draws the burn interrupt's reply) |
| `func_808003AC_chboilerid` (message) | `furnace_on_message` | 1 |
| `func_808003EC_chboilerid` (remove) | `furnace_on_remove` | 1 |
| `func_80800418_chboilerid`, `func_80800440_chboilerid`, `func_80800468_chboilerid` | `advance_wave` (glow, ripple, height) | 3 |
| `chboilerid_entrypoint_1` to `_4` (kernels) | `furnace_run` over a `FurnaceKernel` | 4 |
| `func_80800700_chboilerid`, `func_8080079C_chboilerid`, `func_8080084C_chboilerid`, `func_80800918_chboilerid` | `glow_vertex`, `ripple_vertex`, `ripple_at`, `height_vertex` | 4 |
| `func_80800998_chboilerid` | `furnace_idle` (empty) | 1 |
| `chboilerid_entrypoint_5`, `_6` (the boss's calls) | `cool_furnace`, `heat_furnace` | 2 |
| `func_80800C48_chboilerid` | `link_boss` | 1 |
| `func_80800CB0_chboilerid` | `settings_row` | 1 |
| `chidgoldhorde_entrypoint_0` | `gold_hoard::gold_hoard_entry` | 1 |
| `func_8080000C_chidgoldhorde`, `chidgoldhorde_entrypoint_1`, `func_8080015C_chidgoldhorde` | `gold_hoard_first_update`, `gold_hoard_vertex`, `gold_hoard_update` | 3 |

Traps: the console's float-to-integer stops are compared (`traps = "float_to_int"` on every entry with a conversion): the kernels' colour scaling (the channels stored before the stop stay, `StoreColor` keeps them while the port panics), the ripple's texture coordinates (the first is stored before the second is converted) and the height's conversion.

## Design

- **Narrow traits, handle blocks.** The furnace's world is `FurnaceEnv: ActorWorld` and the hoard's `GoldHoardEnv: ActorWorld`: each method is one service the original calls (one stub call each), so the stub log of the port equals the original's call for call. The actor's block 0 is a handle (`FurnaceBlock`, `GoldHoardBlock`) that the world hands out where the original calls `func_80100094` and that `furnace_at`/`gold_hoard_at` read without a call.
- **Kernels and the vertex callback are world methods.** The registry has no mesh visitor on main, so `FurnaceEnv::run_furnace_kernel` (original `_glid_entrypoint_0`) and `GoldHoardEnv::visit_vertices` (`_glid_entrypoint_3`) log the callback's symbol and the marker, as the flash and the leaves do (the stub does not call back, I19); the kernels have entries of their own.
- **The tables are ROM content the world holds** (`FurnaceTables`: three rows of fifteen halfwords, the fire colour). They are declared as state blocks of the specification with a layout; the report names only the symbols and sizes (`D_80800D00_chboilerid`, 3 rows of 30 bytes; `D_80800DFC_chboilerid`, 3 bytes).
- **The first update's map rows** (0xD1, 0xE7, any other) are three variant specifications, since the one stub value of a case would reach one row only; likewise the update's burn reply (2 or other) is a variant.

## Helpers

None: the adapter has `SPEC`, `SPEC_*` and `candidate`. It uses `world_mesh_fx_vp_bytes` (`read_vertices`, `write_vertices`), an existing module, and `trig::install_tables` in the test.

## Deviations from the plan

- **The worlds are the narrow traits above** instead of the plan's larger world bounds; no new shared trait is needed.
- **`start_state` is a stub call only** in the adapter (the original's state change is the stub's business); the port's `FurnaceState` reads the actor's territory bits that the case provides.
- **The loop sound is asked only when the furnace is active or a loop sound exists**, as the original tests.

## C lookups

- `ch/boiler/id.c` and `ch/idgoldhorde.c` were read in full (the plan gives the behaviour in prose and the tables' layout, not the formulas): the waves' order of advance, the settings' columns, the burn test's chain (each test runs only when the ones before it held), the colour blend factor, the ripple's distance and direction, the hoard's chance (yaw over 360) and walk. No assembly was read.

## Glitch candidates and narrowed domains

- The hoard's update draws a vertex between 0 and the group's count: with a count of 0 the draw is the stream's own for that range and no vertex ever hits; the original does the same (documented in `gold_hoard.rs`).
- The vertex runs of the kernels are cut to 0 to 8 vertices in the adapter (the specification's buffers); both slices have the same length, as the original's.

## B-10 (subnormal results)

The first green oracle run had the `b10` switch on every float entry; the second run without it found two classes (w2-o0004): `advance_wave` of the height wave (a stored phase of 1.4e-42 against 0) and `ripple_at` (19 cases: a wave field near 1.8e-37 with an amplitude gives a subnormal product, the console flushes it). The switch is now set (with the reason) on the three `advance_wave` entries and `ripple_at` only; every other entry runs with the special values and is green. Judged unreachable (the waves start at the settings' whole-number speeds, their fields stay far from the smallest normal float), accepted as the rows of DEVIATIONS §5; `integration/deviations_sec5.md` has the row.

## Declarations added

`integration/types.toml`: `FurnaceFire` (0x68, origin `BoilerWave1472`, eight fields with offsets, alias `BoilerMotion1312`), `FurnaceSettings` (0x1E, origin `BoilerSettings29`), `FurnaceTables`, `FurnaceState`, `FurnaceKernel`, `FurnaceWave`, `FurnacePhase`, `FurnaceBlock`, `GoldHoard` (0xC, origin `GoldHordeState`, alias `GoldHordeSparkles`, five fields), `GoldHoardBlock`. `integration/mapping.toml`: `overlays/ch/boiler/id.c` and `overlays/ch/idgoldhorde.c` set to "ported" (every function has an alias: 21 and 4, checked against the mapping's counts). `integration/lib_rs.txt`: `pub mod world_mesh_fx_furnace_fire;`. `integration/deviations_sec5.md`: the B-10 row.

## Deferred

Nothing (no entry added or removed).

## Not needed (decision 2026-12-12)

No mutants for the two `tests.rs`, the oracle test's populate step or the adapter's plumbing (decoding, encoding, the dispatch, the write-back); of the adapter only the world stubs' argument routing, the kernels' symbols, the descriptors' addresses and the block's map offset were mutated.

## Tests and checks

- Oracle: 6 runs. w2-o0001: red (a TOML error, `-0x8000` in a special list); w2-o0002: red (the float stops of entries without the `traps` switch, and the sine table missing in the test); w2-o0003: green with `b10` on every float entry; w2-o0004: red without it (the two classes above); w2-o0005: `ripple_at` alone, verbose, to read a case; w2-o0006: green with the switch on four entries: 28 entry lines (30 entries), 0 mismatches.
- Unit tests: 34 (27 and 7): the descriptors' hooks (`fn_addr_eq`) and ids (literal 0x321 and 0x1BD), the first update, the message, the removal, heat and cool (the guards), each state of the update (heating to the maximum, the hot timer and the burn chain test by test, cooling to off), the kernels' choice of vertex functions, the vertex functions' arithmetic, the traps with the stored channels kept, the height's wrap in sixteen bits, the origin's ripple, two lengths refused; the hoard's first update, walk, hit, update's chance edges and draws.
- Checks: `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (six specs), `fn_coverage.py` (no aliased item without mutants), `cargo doc` with warnings as errors, clippy `-D warnings` on both repos (runner with `--release --all-targets`), `cargo fmt` on both.
- Gate: `gate_full.sh 2 --no-stamp`, see the final message (run after the last edit).
- Mutation: `scripts/mutants.toml`, 174 mutants (173 generated once, 127 of `furnace_fire.rs`, 25 of `gold_hoard.rs`, 21 of the adapter; one appended, `l173`). Round one (two chunks, 173): 162 caught by the oracle, 6 by unit tests only (`81` the marker handed to the kernel, which the adapter takes from the marker word; `123`, `124`, `125` and `131`, `132` the descriptors' pointer swaps, which the oracle sees only as addresses), 5 survived:
  - `0` and `127` (the ids 0x321 and 0x1BD): the oracle's getter returns the descriptor's address, not the id; the unit tests now assert the literal ids, so both are caught by them.
  - `68` (the cooling's `heat = 0.0`) and `105` (the origin's swapped coordinates): equivalent, `expect = "equivalent"` with the reasons in the job file (`countdown_step` has zeroed the heat when it returns true; a zero length means x = z = 0, so both stores are 0 times the ripple in either order).
  - `166` (the map's offset in the adapter): its target list had `first` only, and the first update overwrites the map before anything reads it, so that target cannot see it. The original stays in the file (never removed); `l173` (the link's word read as the map, target `boss`) is appended and caught.
- **The final tickets will show `166` as survived**, and `68` and `105` as expected-equivalent; everything else must be caught (or caught by unit tests: `0`, `81`, `123` to `125`, `127`, `131`, `132`).
- The tickets and their results (all mutants on the final tree) are quoted in the final message.
