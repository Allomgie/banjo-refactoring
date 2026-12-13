## Findings: bt_game_core::subsystems::paths::loader and ::find (from overlays/gl/spline/Dll.c and find.c; wave 4d, unit l8/loader)

Specifications `verification/specs/bt_game_core/subsystems/paths_loader.toml` (4 entries, 400 cases each) and `paths_find.toml` (5 entries, 600 cases each). The unit ports the two leaves of 4b's `paths` root: the loader (`build_paths`, `free_path_data`, `load_path_programs`, `script_asset_for_level`) and the finders. The loader's callees outside the paths (the node props of the cube search, the asset cache, the intro flag) are the narrow trait `PathLoaderServices`; the finders' one callee is `PathFindServices`.

### Functions ported and compared

Final oracle run (`w4-o0013` and `w4-o0012`): loader 4 entry lines (1 600 cases) and finders 5 entry lines (3 000 cases), 0 mismatches, 0 undefined.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `glsplineDll_entrypoint_0` | `build_paths` | 400 | 0 | the whole build: the intro flag, the node table, the chains, the paths and their handles, the event sort, the removal of lone events, the focus slots, the scripts (then `load_path_programs`), the B-spline marks; the registry's list handle, count, paths, focus and script fields and the blocks the original writes are compared |
| `glsplineDll_entrypoint_1` | `free_path_data` | 400 | 0 | frees the paths' handles, the focus slots and the script table |
| `glsplineDll_entrypoint_2` | `load_path_programs` | 400 | 0 | the scripts asset: the scan of the programs (offsets, barriers), the variable tables; the original's own `func_800D87B0` (the script loader) calls it for real |
| `func_80800C70_glsplineDll` | `script_asset_for_level` | 400 | 0 | the table scan for the level, the default row last |
| `func_80800000_glsplineDll` | (dropped) | | | see Deviations |
| `glsplinefind_entrypoint_0`, `_1` | `find_path_at_node_prop` | 600 each | 0 | `_1` is `_0` without the position out parameter (one body) |
| `glsplinefind_entrypoint_2` | `find_path_at` | 600 | 0 | integer position |
| `glsplinefind_entrypoint_3` | `find_path_at_point` | 600 | 0 | float position |
| `glsplinefind_entrypoint_4` | `find_path_through` | 600 | 0 | two integer positions in a row |

### Helpers

None. Both adapters (`subsystems_paths_loader.rs`, `subsystems_paths_find.rs`) have a `pub const SPEC: `. The loader's private helpers (`read_chain_nodes`, `link_chain_nodes`, `walked`, `count_chain`, `build_path`, `collect_events`, `sort_events`, `path_node_from_prop`, `mark_b_spline_paths`, `count_programs`, `program_starts`, `decode_scripts`, `set_script_variables`) stay private to `loader.rs`; the mutation generator is `scratch/gen_mutants.py` in `workers/w4`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `paths.rs` root | `PathLoader` is declared in `loader.rs` and the root has `pub use loader::PathLoader;` in place of its provisional struct | the plan names the loader's state as the leaf's own type (4b's step K0-D left it provisional) | `paths.rs`, `types.toml` fragment |
| root `load_path_scripts` | `build_paths` calls `load_path_programs` directly | the root's `load_path_scripts` is only a forwarder; the original's `entrypoint_0` calls its own `entrypoint_2` | `loader.rs` |
| F-asset (one cache ask) | the cache is asked twice for a level with scripts | the original asks `func_800D674C` in `entrypoint_2` and again before the B-spline marks (the stub's call sequence is compared) | `mark_b_spline_paths`, `the_build_asks_the_cache_for_the_scripts_twice` |
| `func_80800000_glsplineDll` | dropped (D-21 style) | its results fill fields of the temporary node table that no code reads; its callee `_gspropctrl_entrypoint_6` only computes | module doc |
| handles and heap | Rust ownership (D-20) | the paths' and nodes' handles and the node table are `Vec`s of the registry or locals; the adapter writes the blocks the original writes and logs its `func_8001B668`/`func_8001B710` stubs lazily | adapter doc |
| the intro flag | `bool` | the original stores an `int` into a byte, every reader tests it against 0 | module doc |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `glsplineDll_entrypoint_0` | [D] site | the cache is asked a second time before the B-spline marks; the event table of a node prop is read through `_gccubesearch_entrypoint_17` with a second argument of 0 (an `int`, not a pointer) |
| `glsplineDll_entrypoint_0` | [D] site | an event is removed only when no node leads to it and it leads nowhere; removal goes through `func_800E9EE8` with the placement number |
| `glsplineDll_entrypoint_0` | [D] site | event times are compared as floats (a NaN stops the original in a float trap) and the sort is stable for equal times |
| `glsplinefind_entrypoint_4` | [D] site | when `from` matches the last point of a path the original compares `to` with the 12 bytes behind the block (G5) |
| `glsplineDll_entrypoint_2` | [D] site | the programs' starts are recorded in a table sized by a first scan |

### Glitch candidates

The port panics with a message starting `paths: ` where the original reads or writes beside its tables; the adapter reports them as undefined. None is drawn by the oracle tests (the mutation tool counts an undefined case as a failing entry); each has a unit test.

- **G1** a chain reaches a node id that no prop has. **G2** a point walk goes through an event node and past the chain's end. **G3** an event names a script beyond the recorded programs. **G4** the scripts asset ends before its end marker. **G5** (finders) `from` is the last point of a path. **G6** the table of script assets has no default row. **G7** a path of more than 255 points. **G8** more program starts than counted. **G9** no asset from the cache; a node prop beyond the table; an event node without a prop. **G10** a chain walk goes round through event nodes only (the original does not end).

### Declarations

Added to the catalogue (fragment `types.toml`): the `PathLoader` entry completed (module `bt_game::subsystems::paths::loader`, two fields) and `ScriptAssetRow` (size 4, origin `SplineMapRecord`). Missing: none. The two `lib.rs` lines are in `lib_rs.txt`; the mapping entries of the two TUs are in `mapping.toml`.

### Deferred entries

None added, none closed.

### Unit tests

65 unit tests (51 in `loader::tests`, 14 in `find::tests`; fmt and clippy clean, `-D warnings`): the table scan and its default row, the cache by the level's id and its second ask, the programs' starts, barriers and variable tables, the chains (ends at 0, -1, beyond the table, back into the chain), the removal of lone events and its exceptions, the event sort (equal times keep their order, a negative zero), the controls, animations and actions of the events, the B-spline marks and what they need (the timed bit, the action bit and a script), the freeing, and each glitch candidate (G1 to G4, G6 to G10; G5 in `find`), plus the finders' orders and the equality of positions.

### Runs

Oracle tickets `w4-o0001` to `w4-o0013`. Find: `o0001` the spec's `allow` was a table key (it belongs to each function); `o0002` green (3 000 cases). Loader: `o0003` cancelled (the original did not end: a chain of event nodes only goes round for ever, the port now stops with G10 and the generator avoids it); `o0004` `rare_memcpy` (the event sort's swap, into `allow`); `o0005` the same; `o0006` the original's float trap on a NaN event time (the generator no longer draws one); `o0007` green after `_gccubesearch_entrypoint_17`'s second argument was declared `i32` (the original passes 0, an int); `o0008` to `o0011` glitch counts (a tally of the messages by `LOADER_SHOW_GLITCHES`: 105 of 400 cases in `build_paths` were G2 and G3; the generator now draws none); `o0012` and `o0013` final, 0 undefined. The gate: see Mutation testing.

### Findings

- **[A]** The mutation tool counts an entry line with undefined cases as failing, so an oracle test with glitch cases is `baseline-red` there (`w4-0001`, no mutant ran). The generators draw no glitch case; the unit tests cover them.
- **[A]** Both leaves stub the same callees the root's tests do; the loader's adapter replays the original's `func_8001B668` triple and `func_8001B710` pair lazily because the port owns the handles; the heap records of the original and the port agree.
- **[A]** The scripts are synthetic (programs of generated words, the B-spline command words read from the ROM table by symbol); no ROM value is written anywhere.

### Decisions

None of its own.

### Open questions

None.

### Notes

The mutation set is `scripts/mutants.toml`: 343 entries, generated once by `scratch/gen_mutants.py` (hand-written `h001`..., generated `m...`, the adapters' `a...`, the test files' `t...`/`f...`, the unit tests' `u...`), frozen after the first submit. Five generated entries (`m063`, `m072`, `m090`, `m134`, `m169`) give the same text as another and are not run.

### Mutation testing

Job file `scripts/mutants.toml`: 344 entries (343 generated once by `scratch/gen_mutants.py`, frozen after the first submit; `n001` appended for `find_path_at`, which had no mutant). Tickets: `w4-0001` baseline-red (an entry line with undefined cases counts as failing: the generators now draw no glitch case), `w4-0002` (45 hand mutants), `w4-0003` (91), `w4-0004` cancelled before it ran, `w4-0005` (205, in one round), `w4-0006` (rerun of ten survivors and of the 86 test-file mutants), and the last ticket (below).

Results of the rounds: `w4-0002` 34 caught by the oracle, 2 by a unit test, 6 loops (timeout, caught), 3 survivors; `w4-0003` 64 caught, 9 by a unit test, 4 build errors, 14 survivors; `w4-0005` 88 caught, 4 by a unit test, 6 loops, 7 build errors, 14 survivors; `w4-0006` 4 survivors caught by the new unit tests, 6 survivors left. Survivors were closed by unit tests added for them (`a_build_drops_the_scripts_of_the_map_before` for `h008`, the 256-point test for `h067`, `the_first_scan_*` and `the_second_scan_*` for the scan's literals `m111`, `m115`, `m126`, `m128`, `m151`, `m153`, `m160`, `the_end_of_a_chain_beyond_the_table_is_normalised_for_node_one_too` and `two_chains_through_one_node_both_count_it` for `m059`, `a_prop_of_id_zero_is_no_node` for `m028`) or flagged as expected equivalents on the original entries with a site reason: `h021`, `h029`, `h048`, `h054`, `m035`, `m044`, `m053`, `m054` (the reasons are in the file) and `m014`, `m016`, `m030`, `m036`, `m042`, `m048`, `m052`, `m081`, `m110`, `m136`, `m147` (the mutated occurrence is in a doc comment or an attribute string).

Build errors (the mutated text does not compile; the generic operator hit a generic bound or a constant): `m001` to `m004`, `m057`, `m084`, `m096`, `m097`, `m106`, `f001`, `f002`. They have no verdict and are not retried.

Not needed: the 86 mutants of `loader/tests.rs` and `find/tests.rs` (ids `t001` to `t329`, `u001` to `u216`): cfg(test) test code, decision 2026-12-12. The tool gave them `stale-build` and they are not run again.

Duplicates (the tool skips the later entry; one ran, one did not): `h035` ran, `m063` skipped; `h047` ran, `m072` skipped; `m088` ran, `m090` skipped; `h071` ran, `m134` skipped; `h078` ran, `m169` skipped.

Function coverage: every aliased function has mutants: `free_path_data` 7, `load_path_programs` 13, `build_paths` 19, `script_asset_for_level` 6, `find_path_at_node_prop` 1, `find_path_at_point` 1, `find_path_through` 3 and `find_path_at` 1 (`n001`).

Adapter mutants (stub names of the two adapters): in the job file `a001` to `a006`, all caught.

Last tickets: `w4-0007` (25 ids: `m028`, `m059`, `m151`, `m153`, `m160`, `n001` and the equivalents flagged since their last run, `h021`, `h029`, `h048`, `h054`, `m014`, `m016`, `m030`, `m035`, `m036`, `m042`, `m044`, `m048`, `m052`, `m053`, `m054`, `m081`, `m110`, `m136`, `m147`): 19 expected-equivalent, 4 caught by a unit test, 1 caught, 1 survived (`m059`). `m059` is `skip(1)` to `skip(2)` in `count_chain`'s reset of the visited marks: node 1 would keep its mark from an earlier chain. A node is marked only when it leads on (`next != 0`), so the earlier test (a node 1 that ends its chains) never saw it. The unit test `two_chains_through_one_node_both_count_it` now has node 1 leading on (heads 2 and 4 both pass 1, which leads to 3) and expects 3 points on both paths. `w4-0008` is the last round: `--only m059`; its result is in the ticket's `result.md` (nothing in the repository changes after its submit). The non-test sources are those of the gate below.

Final gate: `gate_full.sh 4 --no-stamp` GREEN in 639 s, 899 tests of the suite passed (a first run was red: the relocation sweep of `i20_further_overlays` could not load `gspropctrl`, fixed in the runner by the author's go; a second run was red on a broken intra-doc link in `loader.rs`, four needless borrows in the two adapters and their formatting, all fixed). The gate ran once more after those fixes and before this ticket; nothing changes after the ticket's submit.
