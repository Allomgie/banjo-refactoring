# Follow-up N3: the shared solo state tables (`SoloStateTables`)

Worker w3, session W4_P03. Status: **done, behaviour unchanged**. Introduces the plan's T3 (`actors/player/states/solo_tables.rs`:
`SoloStateTables` and the one-method trait `SoloStateTablesWorld`) and moves onto it every family that stood in for it. No function was
ported and no TU status changed.

## What moved

| Family | Before | Now |
|---|---|---|
| Kazooie idle (`bs/kaz/still.c`) | `KazooieTables`/`KazooieTablesWorld` (fidget order) | `SoloStateTables::kazooie_fidgets` |
| Snooze pack (`bs/ban/snooze.c`) | service `crawl_speed_scale` | `snooze_crawl_curve` (3 points), evaluated natively by `bt_core::math::curve_lookup::evaluate` |
| Taxi pack (`bs/taxi.c`) | `TaxiPackTables`/`TaxiPackTablesWorld` | `taxi_drop_sounds` (3 registry handles), `taxi_hover_particles` (36 halfwords) |
| Talon torpedo (`bs/kaz/torpedo.c`) | services took a table index (`run_boost_script(.., which)`) | `torpedo_rejoin_particles` (29 words), `torpedo_boost_particles` (3 x 12); the services take the script words |
| Kazooie die/moves (`bs/kaz/shock.c`, `wingwhack.c`) | `spawn_shock_sparks`, `run_wing_trail_script` named a table, service `wing_whack_speed` | `shock_sparks` (13), `wing_trail` (14), `wing_whack_curve` (44 points, native `evaluate`); the two script services take the words, `wing_whack_speed` is gone |

Each field is named by its symbol in the type's docs; **no table value is written anywhere in code, tests, specs or this report**
(specs declare each word as a ROM input; unit tests use made-up data). `fn Default` gives an all-zero set for test worlds.
The removed traits: `KazooieTablesWorld` (replaced in `KazooieBounds`), `TaxiPackTablesWorld`, `SnoozePackServices`.

In `kazooie.rs` only the tables block, the `KazooieBounds` lines and the imports changed (plus the module doc lines about the table).

## Spec changes (all listed)

| Spec | Change |
|---|---|
| `kazooie_still.toml` | none (already had the fidget `[[rom]]` words) |
| `banjo/snooze_pack_states.toml` | + 6 `[[rom]]` (curve); callee `func_800F3780` moved from `stubs` to `allow` in every function (with `func_800F10B4`, its own callee) |
| `kazooie_wing_whack.toml` | + 14 `[[rom]]` (trail) + 88 `[[rom]]` (curve); `func_800F3780` stub removed, now allowed |
| `kazooie_shock_jump.toml` | + 13 `[[rom]]` (sparks) |
| `kazooie_talon_torpedo_return.toml` | + 29 `[[rom]]` (rejoin) + 36 (boost, three rows) |
| `taxi_pack_drop_off.toml` | + 36 `[[rom]]` (hover, halfwords) |

The coordinator's list named "kazooie die"; the three die tables are exercised by `kazooie_shock_jump.toml` and
`kazooie_wing_whack.toml`, which is where the words went. `taxi_pack_*.toml` drop sounds need no words (registry handles).
`snooze_pack_core/sleep` and the other torpedo specs read no table.

## Adapters and helper (mips-runner/port_tests)

- New helper module `actors_player_states_solo_tables.rs` (no `pub const SPEC`, no `candidate`; helper, `lib_rs.txt`): `SoloRom` maps a
  spec's `[[rom]]` entries (by symbol and byte offset) to `SoloStateTables`; `SoloRom::words(rom, Script)` returns one script table's words in the file's
  order so adapters compare what the port passes with what the original reads.
- The script services (`spawn_shock_sparks`, `run_wing_trail_script`, `run_rejoin_script`, `run_boost_script`, taxi hover `run_particle_script`) assert
  the port's script equals the ROM words and then call the stub of the original callee with the symbol's address (the original reads the same
  words itself). The boost adapter finds the row by comparing the words, so a wrong-row mutant is caught.
- Changed: `actors_player_states_kazooie_world` (KzWorld: `SoloStateTables`, `solo_rom`), `..._kazooie`, `..._kazooie_moves`, `..._kazooie_talon_torpedo`,
  `..._snooze_pack` (no more `SnoozePackServices`), `..._taxi_pack`, `..._shack_pack` (its `Env` shares the snooze adapter: `solo`),
  `..._sack_pack`, `..._state_hook_world` (mechanical).
- Edits outside the listed files (mechanical, the coordinator had not yet answered when they were needed to compile): the crate test worlds that implemented
  the removed traits or changed services (`swim/world.rs`, `swim_underwater/world.rs`, `banjo/swim/world.rs`, `banjo/shack_pack/world.rs` (now holds a
  `SoloStateTables` for the snooze tests), `banjo/sack_pack/world.rs`, `crouch/world.rs`, `wading_boots/test_world.rs`, `kazooie/glide/tests.rs`, `kazooie/hook_tests.rs`),
  and `banjo/snooze_pack/tests.rs` (the crawl test sets a made-up curve instead of a stubbed scale).
- Every file outside the named list, with its edit (mechanical, inside the existing impl blocks; allowed by the coordinator's answer, which arrived queued after the edits):
  - `swim/world.rs`, `swim_underwater/world.rs`, `banjo/swim/world.rs`, `crouch/world.rs`, `wading_boots/test_world.rs`, `kazooie/glide/tests.rs`: `KazooieTablesWorld` impl replaced by `SoloStateTablesWorld` (zero table); the swim/underwater worlds also lose `wing_whack_speed` and take the script words in `spawn_shock_sparks` and `run_wing_trail_script`.
  - `banjo/sack_pack/world.rs`: the same impl swap, same service changes.
  - `banjo/shack_pack/world.rs`: impl swap, same service changes; `SnoozePackServices` impl removed; the world holds a `SoloStateTables` the snooze tests set.
  - `kazooie/hook_tests.rs`: impl swap (a static all-zero table), changed script services, removed `wing_whack_speed`.
  - `banjo/snooze_pack/tests.rs`: the crawl test sets a made-up curve instead of stubbing `crawl_speed_scale`.
  - port_tests: `actors_player_states_shack_pack.rs`, `..._sack_pack.rs` (zero tables instead of `KazooieTables { .. }`), `..._state_hook_world.rs` (impl swap, signatures, removed traits' stubs).
  - `mapping/overlays.toml` (the one `[[tu.target]]`), `mapping/types.toml` (entries `KazooieTables` and `TaxiPackTables` removed, as the coordinator directed), `docs/TU_MAP_OVERLAYS.md` and `docs/tu_map/tu_map_overlays_bs.md` (regenerated by `tools/gen_tu_map.py`).
- **Mapping**: `mapping/overlays.toml`, TU `overlays/bs/kaz/still.c`: a new `[[tu.target]]` for `bt_game::actors::player::states::solo_tables`
  (`functions = []`); because a TU may not mix `all` with other targets, the idle target's `functions = "all"` became the explicit list of the TU's 20 functions
  (`check_mapping.py tree|coverage|decomp` green). No status, verification or other field changed.

## ROM entries (symbol and size only)

`[[rom]]` words, none with a value: `D_808008A0_bskazstill` 4 x u8 (kazooie_still, already there); `D_80800A60_bsbansnooze` 6 x f32; `D_80802140_bstaxi` 36 x i16; `D_80801770_bskaztorpedo` 29 x i32;
`D_808017F4_bskaztorpedo`, `D_80801824_bskaztorpedo`, `D_80801854_bskaztorpedo` 12 x i32 each; `D_80800770_bskazshock` 13 x i32; `D_80800A80_bskazwingwhack` 14 x i32;
`D_80800920_bskazwingwhack` 88 x f32. **No table value is written in any code, spec, test or in this report.**

## Verification

- Oracle runs (`oracle.sh`): 22 runs, w3-o0001..o0022. o0001 (snooze_pack) failed on my typo in a spec array; its final green run is o0002. All others passed (o0003..o0019 one run per test, o0020..o0022 the re-runs of kazooie_moves, taxi_pack and talon_torpedo after the last adapter change). Tests re-run, all green:
  `actors_player_states_` + `snooze_pack`, `kazooie_moves`, `kazooie_talon_torpedo`, `taxi_pack`, `kazooie`, `shack_pack`, `sack_pack`, `swim`, `swim_underwater`,
  `banjo_swim`, `crouch_cluster`, `wading_boots`, `kazooie_wading_boots`, `kazooie_swim`, `kazooie_glide`, `state_hook`, `kazooie_fly`, `wonderwing`
  (the last six compile-checked users of `KzWorld`; kazooie_moves, torpedo and taxi_pack ran again after the final adapter change).
- Unit tests (`bt_game_core --lib actors::player::states`): 1163 passed. New unit test for `SoloStateTables::default`; the snooze crawl test now sets a curve.
- Gate runs: 3 (the first RED only on `gen_tu_map.py --check` because of the mapping edit; docs regenerated with `tools/gen_tu_map.py`; the second GREEN; then the two `KazooieTables`/`TaxiPackTables` entries were removed from `mapping/types.toml`, the final mutation round repeated and the third gate run).

## Mutants

Generated file `scripts/mutants.toml` (outside the repos): 39 mutants in round 1 (ticket w3-0001: 31 caught, 8 survived). Findings:

1. Five helper mutants ("table stored backwards") survived because the adapter compared the port's script with the helper's own table, both reversed the same way.
   Fix: compare with the words in the file's order (`SoloRom::words`); they are caught in the final round.
2. Three "script loses its last word" mutants (hover, rejoin, second boost) survive and are equivalent: each table ends with its end-marker word, so zeroing it changes nothing
   (`expect = "equivalent"` with reason). The shock and trail tables end in a non-zero word, and the same mutant is caught there.
3. Mutant n3-0038 (adapter matched the boost row by its first word) no longer applies after the adapter fix (its text left the adapter in a later edit). It stays in the job file as generated and ran alone on the final tree as ticket w3-0006: **not-applied**, as expected. Its replacement is the appended n3-0042. Appended n3-0039..0041
   (next-to-last word of hover, rejoin, boost row 1; caught).

Final round: **w3-0005** (42 mutants, all ids but n3-0038; earlier full rounds w3-0001, w3-0002, w3-0003 preceded the docs regeneration and the removal of the two types.toml entries, which changed the hashed tree), 42 mutants (changed bodies: `next_fidget`, `snooze_pack_crawl_update`, `taxi_pack_drop_off_update`, `taxi_pack_hover_update`,
`rejoin_banjo`, `boost_particles`, `shock_sparks`, `wing_trail`, `kazooie_wing_whack_update`, plus the helper and the boost adapter): **39 caught, 3 expected-equivalent**, 0 survived,
0 build errors, 0 not applied (apart from n3-0038 above). "source hash of the result = source hash of the final tree: yes" (reports/ excluded).

## Integration fragments

- `integration/types.toml`: new `SoloStateTables` entry (form of the former entries: no fields, `globals`, `size = "unknown"`). `KazooieTables` and `TaxiPackTables` are already removed from `mapping/types.toml` in this tree.
- `integration/lib_rs.txt`: `pub mod actors_player_states_solo_tables;` — a **helper module** (no `SPEC`, no `candidate`, not an adapter, no registry entry), like `actors_player_states_kazooie_world`.
- Mapping edit above is already in the tree (not a fragment).

## Findings

- Script tables are passed to the original by address; the adapter cannot see their words unless the spec lists them as ROM inputs and the adapter compares them. Without that comparison a table stored in the wrong order is invisible; keep the comparison in future script-table ports.
- The check tool requires a new module to be a TU target; a shared module without functions needs `functions = []` and every other target of its TU an explicit list.
