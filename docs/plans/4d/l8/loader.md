# Plan: bt_game_core::subsystems::paths::{loader, find} (from overlays/gl/spline/Dll.c and find.c, decomp dd255b2)

Group L8, unit U3. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

Two leaves of 4b-2's `paths` root (R-leaf). **loader** builds the map's
paths from the node props when a map starts (the root's `load_paths`),
loads the level's path scripts (the root's `load_path_scripts`) and frees
both (the root's `free_paths`). **find** answers which path runs through
a point, two points or a node prop, for the framework (4b's
`find_path_through`, `find_path_at`) and the kinds of wave 5.

A path is a chain of node props: point nodes give its control points,
event nodes (props that carry a time on the path instead of a position)
give its nodes (`PathNode`, the root's T5), sorted by time. The loader's
state is two tables of ROM content (T2), a field of the root's `Paths`.
The scripts asset is parsed here, once per load, into `PathScripts` (U4's
T7 to T9: the command at every word, the programs); no other code reads
the asset's words (R-4.8).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_glsplineDll_entrypoint_0` (the root's `func_800D7418`) | w registry: `intro_sync_clock`, `paths` (replaced), `script_asset`, `programs`, `clock`, `previous_clock`, `focus` (seven slots, `in_use` false); the map's node props (removals) | `AnimationSettings::default_mode_flag` (`func_800E6A00`); `GridWorld::highest_prop_value`, `all_node_props`, `node_by_placement`, `node_prop`, `remove_node_by_placement`; the root's `register_path` (F8), `load_path_scripts` (F25), `path_nodes`, `path`; `ModelWorld::cached_asset`; bt_core `spline_path::set_subtype` | **G1, G2** (§2 G rows); G3 | the intro flag's `int` stored as a byte | none | – | the registry as 4b-2 maps it; the handle lists and the node table's block (D-20) | the decode of `func_80800000` (dropped, F0); the old handle lists (the original drops them without a free) |
| C2 | `func_80800C70` (C1 via C4) | r `PathLoader::script_assets` | – | **a table without the default row: the scan leaves it (G6)** | the row's halfword as `i32` | none | the current level (`WorldManager::level`) | the table from the ROM (T1) | – |
| C3 | `_glsplineDll_entrypoint_1` (the root's `func_800D743C`) | w registry: `paths` (none), `focus` (none), `script_asset` 0, `programs` (none) | – | none | – | none | – | – | the handle and heap frees (D-20) |
| C4 | `_glsplineDll_entrypoint_2` (the root's `func_800D87B0`) | w registry: `script_asset`, `scripts` (the decoded `PathScripts`, in place of the offsets), `script_variables` (both halves) | C2; `cached_asset`; the asset's bytes once (`asset_data`, Q-4dL8-9) | **G4** (the scan leaves the asset) | the variable's start value: the word's low byte | none | – | the asset is an `asset` input of the case (real script assets, I9); the original's offset table is compared with the programs' `start` (× 4) | the decoded commands (the original keeps the asset, the port its decode: the same words) |
| C5 | `_glsplinefind_entrypoint_0`, `_1` (wave 5: ten kinds and the canary race; `_1` Dilberta) | r registry; the node props | `GridWorld::prop_position_by_id`; bt_core `vec3::int_to_float`; C7 | none | – | none | `id` a literal of the kind (11 bits) | `_0`'s second argument written only when the prop exists | – |
| C6 | `_glsplinefind_entrypoint_2` (the framework's `func_80108DC0`; C5) | r registry | `int_to_float`; C7 | none | – | none | an integer position | – | – |
| C7 | `_glsplinefind_entrypoint_3` (eight modules) | r registry `paths` (points) | bt_core `vec3::equal` | none | – | none | – | – | – |
| C8 | `_glsplinefind_entrypoint_4` (the framework's `func_80108DC0`) | r registry | `int_to_float`, `equal` | **G5** | – | none | two integer positions | – | – |

**Exceptions.** O6: F11 returns the prop's position with the path (the
original writes it through its second argument before the search; the
search cannot stop). O7: C1's order is the original's: the node table,
the removals (in id order), the paths in head order (each registered
before the next head is walked), the script fields, the scripts, the
B-spline marks, the focus slots. O8: none.

**G rows** (panic with a unique message, a DEVIATIONS row each,
reachability unknown: glitch candidates; Q-4dL8-5):
- **G1** a chain reaches a node id that no prop has: the original reads
  the uninitialised fields of its node table there.
- **G2** a chain whose last node is an event node: the point walk goes on
  through node 0 and reads beside the table (node 0's next is -1 unless a
  prop has id 0).
- **G3** the first event node of a path names a script beyond the
  recorded programs (C1's B-spline test reads beside the offsets).
- **G4** the scripts asset ends before the end marker (C4 reads beside it).
- **G5** `from` is the last point of a path before the path that matches
  (C8 compares `to` with the 12 bytes behind the path's block).
- **G6** a script asset table without its default row (only with other ROM data).

Reachability of G1, G2, G5: the maps' node props (ROM data); the
specification can walk every map's props once to settle it (not done for
this plan). Domain (the case checks, Q-4dL8-5, P1-22): G1, G2, G5, G6
unsettled (they rest on the maps' path node props and the script
assets; one walk of each would settle them); G3 and G4 likewise rest on
the script assets (ROM).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80800FC8_glsplineDll` | initialised data of the overlay | `PathLoader::script_assets: Vec<ScriptAssetRow>` (T1, T2), ROM content loaded by `bt_game`'s loader (R-1.10) |
| `D_80800FC0_glsplineDll` | initialised data | `PathLoader::b_spline_command: [i32; 2]`, ROM content |
| the node table (heap, freed at the end) | temporary | `Vec<Option<ChainNode>>` (T3), a local of F1 |
| the registry's script part and the focus slots | the root's (T2 of `paths.md`) | written as the root declares them |

`PathLoader` is the leaf's state, a field of the root's `Paths` (R-field;
demand Q-4dL8-8).

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/loader.rs`:

- **T1 `ScriptAssetRow { level: i16, asset: i16 }`** [fixed; R-1.10].
- **T2 `PathLoader { script_assets, b_spline_command }`** [fixed].
- **T3 `ChainNode`** [preferred]: `id`, `next` (−1 none, 0 end after the
  normalisation), `is_event`, `has_previous`, `visited`, `position:
  ShortVec3`; `None` for an id without a prop (G1).
- **The decoded scripts:** `ScriptOp`, `ScriptCommand`, `ScriptProgram`,
  `PathScripts` are U4's (`script.md` T2, T7 to T9: the opcode set is the
  interpreter's); F15 builds them.
- **Typed for the root (its "L8 types it"):** `SplinePath::index` becomes
  the ids of the path's point nodes, `node_ids: Vec<i32>` (the original's
  index object: one word per point, the prop id; no reader in L8's TUs or
  the root's). Demand Q-4dL8-8.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F0 | `func_80800000_glsplineDll` | – | dropped: its results fill fields of the temporary node table that nothing reads; its callee `_gspropctrl_entrypoint_6` only computes | C1 | fixed |
| F1 | `_glsplineDll_entrypoint_0` | `build_paths` | ported (split into F2 to F5) | C1 | fixed |
| F2 | – | `read_chain_nodes` | helper (the node table) | C1 | preferred |
| F3 | – | `build_path` | helper (one chain) | C1 | preferred |
| F4 | – | `sort_events` | helper (the exchange sort) | C1 | fixed (O7: NaN) |
| F5 | – | `path_node_from_prop` | helper (an event node as the registry stores it) | C1 | preferred |
| F6 | `func_80800C70_glsplineDll` | `script_asset_for_level` | ported | C2 | fixed |
| F7 | `_glsplineDll_entrypoint_1` | `free_path_data` | ported | C3 | fixed |
| F8 | `_glsplineDll_entrypoint_2` | `load_path_programs` | ported (split into F9, F10) | C4 | fixed |
| F9, F10 | – | `count_programs`, `program_offsets` | helpers (the two scans, over the words) | C4 | preferred |
| F15 | – | `decode_scripts` | helper (the parse: words, the command at every word, the programs with their B-spline mark) | C4 | fixed (R-4.8) |
| F11 | `_glsplinefind_entrypoint_0`, `_1` | `find_path_at_node_prop` | merged (`_1` is `_0` without the position) | C5 | fixed |
| F12 | `_glsplinefind_entrypoint_2` | `find_path_at` | ported [D: the argument is an integer vector] | C6 | fixed |
| F13 | `_glsplinefind_entrypoint_3` | `find_path_at_point` | ported | C7 | fixed |
| F14 | `_glsplinefind_entrypoint_4` | `find_path_through` | ported | C8 | fixed |

Counts: 10 originals (5 + 5); planned 9, merged 1 (`_1` into F11),
split 2 (F1, F8), deferred 0, dropped 1 (F0); 8 helpers.

Forwarders (R-object, R-leaf): 4b's `PathWorld::find_path_through`,
`find_path_at` forward to F14, F12; 4d F15's `find_path_at_point` to F13;
F15 gets `find_path_at_node_prop(id) -> (PathId, Option<Vec3>)` for
wave 5 (R-up, NEW; the kinds that call `_1` take the `PathId`). The
interface's `find_path_at_point` returns `PathId` (4b's type for path
ids, −1 none; Q-4dL8-7, P2-114).

## 6. The cut

Files `subsystems/paths/loader.rs` (F0 to F10) and
`subsystems/paths/find.rs` (F11 to F14). `_glsplineDll_entrypoint_0` (217
lines) becomes F1 (the order of the steps) over F2 (the table: the props,
the normalisation, the removals, the previous marks), F3 (one chain: the
counting walk, the event list, the point list) and F4; none over 80 lines.

## 7. Idioms

- **The node table.** One entry per id from 0 to the highest prop value;
  every node prop of the map in the grid's order writes the entry of its
  id (id, next id, the event flag of word +0x04 bit 0, the position).
  From id 1 on: a next id beyond the table or −1 becomes 0 (the end), the
  entries a node leads to are marked as having a previous node. An event
  node that has no previous node and leads nowhere is removed from the
  map's props (`remove_node_by_placement(id)`) and its entry is no longer
  an event. Node 0 is never normalised (G2).
- **A chain.** Every id from 1 on that leads somewhere, has no previous
  node and is a point node is a head. The counting walk follows the next
  ids until the end or a node already visited (the marks are reset before
  each head): it counts point nodes and event nodes, the last node
  counting as a point. The event walk collects the counted number of event
  nodes from the head on (no visited test). The point walk collects the
  counted number of point nodes from the head on; their ids form
  `node_ids`. A closed chain therefore repeats its head as the last point.
- **The path.** Count of points, subtype 0, the float at +0x08 0,
  the loop parameter 0, `intro_sync` the registry's flag, `start_node` the
  head's id, the points the positions as floats; the event nodes copied
  from the props (`node_by_placement(id)`, `node_prop`) with byte +0x0B the
  path's index, then sorted by F4 (exchanges of neighbours while the time
  is greater: equal times keep their order, a NaN time never moves).
  Registered with the root's `register_path` before the next head.
- **The B-spline mark.** With programs loaded: for each path whose first
  node is an event node with a script (the node's word +0x04 bit 0, word
  +0x0C bit 0 and its top byte), the program's `starts_b_spline` (F15
  compared its second and third words with `b_spline_command`); set:
  `set_subtype(path, 1)`.
- **The scripts asset (F8 to F10, F15).** The asset's bytes once, as
  big-endian words (`asset_data`): the first scan counts the two program
  header words up to the end of the scripts (an end marker, then the
  end-of-file word); the second records the word index of the first word
  and of every header that follows an end marker; behind the end, each
  word up to the terminator sets both tables' variable (index from bits
  22..16) to its low byte. F15 then decodes the command that starts at
  **every** word (`ScriptCommand::decode`, U4 F17): a follower's command
  index is state that any word can hold (U4 §7), so a decode of the
  programs' command chains alone could not serve every index the
  original reads. The count of the first scan sizes nothing in the port:
  `programs` holds the recorded starts; a script id beyond them is G3
  (and the interpreter's G row in U4).
- **find.** Paths in id order, points in order; exact float equality
  (`equal`, so −0.0 equals 0.0 and NaN equals nothing). F14 compares `to`
  only where `from` matched.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | `D_80800FC8` | `PathLoader::script_assets` (`ScriptAssetRow`) |
| N2 | `D_80800FC0` | `b_spline_command` |
| N3 | the node table | `ChainNode`; **head**, **point node**, **event node** |
| N4 | the path's index object | `node_ids` (for 4b-2's `SplinePath::index`) |
| N5 | `_glsplineDll_entrypoint_0`, `_1`, `_2` | `build_paths`, `free_path_data`, `load_path_programs` |
| N6 | `_glsplinefind_entrypoint_0` to `_4` | `find_path_at_node_prop`, `find_path_at`, `find_path_at_point`, `find_path_through` |

## 9. For the specification and the adapter

- **ROM content:** the case for F1 and F8 is a real map: its node props
  (the grid's adapter, 4a group 2) and its scripts asset (`asset` input,
  `form = "inflated"`, every script asset of `PathLoader::script_assets`).
  `PathLoader`'s two tables come from the build's data (the adapter reads
  them from the ROM, never from the decomp's data files).
- **Mutated inputs:** next ids beyond the table, −1, cycles, a chain into
  an id without a prop (G1, a unit test), an event tail (G2, a unit test),
  event times equal and NaN (F4).
- **find:** registries with points at ±0.0, NaN, a point shared by two
  paths (the first wins), `from` at a path's last point (G5, unit test).
- **Stubs and allowed callees:** the grid's queries and the removal (4a,
  L7) are stubs with the props as state; `cached_asset` serves the asset;
  `func_800E6A00` serves the flag; `register_path`, `path_nodes`, `path`,
  `set_subtype` run (allowed).

## 10. Considered and rejected

- **Porting F0:** nothing reads what it decodes (the node table's fields
  it fills are never read; the table is freed).
- **A `sort_by` on the times:** equal for finite times (both stable), but
  `partial_cmp` on NaN differs from the exchange passes; F4 keeps the
  passes (O7).
- **Keeping the offsets and letting the interpreter read the asset's
  words at each run** (this plan's first form): game code would read raw
  offsets (R-4.8, REVIEW_CRITERIA §4.7), against ARCHITECTURE §4.6 ("an
  enum per opcode set") and the mapping's `rust_notes` and `asm_review`
  ("decode the asset once"). The interpreter still calls `cached_asset`
  at each run (the cache's ages are state, the stub's log is compared,
  R-7.4) and reads the decoded commands.
- **Decoding only the chain of commands from each program's start:** the
  follower's command index can stand on any word (U4 §7: command 42 on
  the actor itself), so F15 decodes at every word; the asset is a few
  thousand words.
- **One `find_path_*` function with an enum of the query:** four callers'
  forms, four entry points; each is a few lines.
- **`programs` sized by the first scan's count:** the entries the second
  scan does not record are uninitialised in the original; a `Vec` of the
  recorded offsets and a panic beyond (G3) is the rule for such reads.

## 11. Open questions (ids Q)

- **Q-4dL8-7 (against the interface, F15).** `find_path_at_point` returns
  `i32` in the interface; 4b's `find_path_at` and `find_path_through`
  return `PathId`. Recommended: `PathId` for all four.
  **Answered (2026-11-18, P2-114):** `find_path_at_point -> PathId`, as the other three.
- **Q-4dL8-8 (demands on 4b-2, the paths root).** (a) A field
  `Paths::loader: PathLoader` (T2), filled by `bt_game`'s loader from the
  ROM. (b) `SplinePath::index: Vec<u8>` becomes `node_ids: Vec<i32>`.
  (c) `SplinePath::unknown_08`: the loader writes 0.0; no reader in L8's
  TUs; the root names or drops it (O10). (d) `PathRegistry`: `programs`
  (the offsets) becomes `scripts: PathScripts` (U4's T9, the decoded
  asset: R-4.8); `script_variables` is two tables of 0x80 (the counters
  and their start values: U4 names them).
  (e) The focus slots: the loader makes seven, all fields but `in_use`
  uninitialised in the original; the port zeroes them (R-zero), the root's
  readers read them only after U4's `track` command wrote them.
  **Answered (2026-11-18, P4-05):** demands accepted; 4b-2 adds `Paths::loader: PathLoader` and `SplinePath::index` as the node ids, with L8's field names.
- **Q-4dL8-9 (against stage F's `ModelWorld`; changed).** Only F8 reads
  the scripts asset now, once per load, to parse it; `cached_asset`
  returns an opaque `AssetRef`. Proposed: `ModelWorld::asset_data(asset:
  AssetRef) -> AssetData` (bt_assets' `cache::AssetData`, the bytes the
  parsers see). Recommended (the word reader `asset_word` of the first
  version is withdrawn: the interpreter reads no asset word).
  **Answered (2026-11-18, P2-16):** `ModelWorld::asset_data` returns the opaque asset, and L8 parses it (F8).
- Shared: Q-4dL8-5 (G1 to G6 here).
- **The mapping entries (`Dll.c`, `find.c`), answered here:** `D_801275E0`
  through `func_800E6A00` is the intro flag the paths copy (`intro_sync`,
  C1); the two words of `D_80800FC0` are `b_spline_command` (ROM content);
  the seven twelve-byte slots at set+0x1A4 are the focus slots (Q-4dL8-8
  (e)); `D_80800FC8` is per **level**, not per map (`ScriptAssetRow`, C2;
  Q-4dL8-26 (d)). The `asm_review`'s "`sort_by` on t is fine (stable)"
  holds for finite times only: F4 keeps the exchange passes for NaN (§10).
  The `rust_notes`' `SplineSet` owning `Vec<SplinePath>` with `Drop` is
  4b-2's `Paths`; the free stays a call (F7: the root calls it at a map
  change, the registry's fields are observable). `find.c`: `Option<PathId>`
  for -1 is Q-4dL8-7.

## 12. Checks

- [x] The C of all 10 functions read in full; each appears once in §5.
- [x] Contract complete; the G rows and their reachability named.
- [x] Thresholds: none numeric; equality and order cases in §9.
- [x] Pointers into tables: path ids (`PathId`), script ids (G3), node ids (G1).
- [x] Flags and closed sets: the event flag (`bool`), none raw kept.
- [x] No `&mut` output (F11 returns the position).
- [x] O9: no stop inside a store sequence.
- [x] No duplicate type (`ScriptAssetRow`, `PathLoader`, `ChainNode`
      grepped in the mapping and the crates).
- [x] No function over 80 lines (F1, F8 split).
- [x] No placeholder name.
- [x] Initialised data: two tables, ROM content, no values.
- [x] R-4.8: the scripts asset is parsed in F8/F15 only (the parsing layer).
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/loader.rs`, `src/find.rs`, stand-ins in `src/iface4d.rs`).
- [ ] Not checked: G1, G2, G5 against the maps' props (ROM data).
