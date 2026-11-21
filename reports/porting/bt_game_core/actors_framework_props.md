## Findings: bt_game_core::actors::framework::props, plan props (step K0-g2: from core2/1EC2FD0.c, overlays/gs/propctrl.c, overlays/gs/propmarker.c)

Wave 4a, step K0-g2: three functions of the plan. The rest (the pool
functions, the accessors, the loader, the prop lighter) is the later steps';
they extend `props.toml` and the adapter.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `func_800E9E88` | `CubeProps::in_range` | `props/storage.rs` | 400 + 400 | 0 |
| `gspropctrl_entrypoint_9` | `props::node::position_to_int` | `props/node.rs` | 425 | 0 |
| `gspropmarker_entrypoint_3` | `NodeProp::scale` | `props/node.rs` | 400 | 0 |

The oracle test `actors_framework_props` ran green at the first run (1625
cases, 0 mismatches). There are two specifications, one per overlay:
`props.toml` (the resident `func_800E9E88` and `gspropctrl`) and
`props_marker.toml` (`gspropmarker`). The first version had one specification
with `gspropmarker` as a further overlay (`overlays`, I20); its oracle test
was green, but the runner suite's relocation sweep
(`i20_further_overlays::overlay_functions_behave_the_same_relocated`) runs
every function of a specification in the specification's own overlay and
could not find `gspropmarker_entrypoint_3` there, so the function got a
specification of its own. The kind of verification (`snapshot`) is
confirmed: the functions read the array's pointer and header, a node's words
and arrays.

Added beside the three (the unit's own, needed by them): the node prop's
byte conversion `NodeProp::from_bytes` / `to_bytes` (the only place with the
node's offsets, R-4.8) and `CubeProps::node`, which reads a node prop from the
array (needed by `func_80108CF4` of the spawn_respawn plan). Both are the
plan's F70, in part; they have unit tests, and the oracle sees `from_bytes`
through `scale` (the parameter word) and `linked_end_node` (the shape and the
links).

### Cases, traps and mismatches by function

| Function | Cases drawn | Traps | Mismatches found |
|---|---|---|---|
| `func_800E9E88` | two entries by branch: a range with a start of 1 to 10 and a count of 1 to 5 (the first element's address in the pool), and the empty handle (start 0, count 0 to 5; 0) | none | none |
| `gspropctrl_entrypoint_9` | the halfwords at 0, 1, -1, 32767, -32768 and random; the words at the ends | none | none |
| `gspropmarker_entrypoint_3` | the parameter word at 0, 1, 99, 100, 0x7FFFFF, 0x800000, 0x800001, 0xFF800000, 0xFFFFFFFF and random | none | none |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F102 (`gspropctrl_entrypoint_9`: `bt_core::math::vec3::short_to_int` gets the alias) | `props::node::position_to_int` forwards to `short_to_int` and carries the alias | `bt_core` is not among the files this step edits | the brief's list; the oracle compares the original with the forwarding function |
| F71 (`in_range` for `func_800E9E88` and `func_800E9EB4`) | `in_range` carries the alias of `func_800E9E88` only; `func_800E9EB4` is the step K1's | K0 lists `func_800E9E88` only | the interface plan 17, table K0 and K1 |
| §9 of the plan (the entry of `func_800E9E88` over a cube and a pool) | two entries, by branch (a range with props; the empty handle) | the port's iterator is empty for a range with a start and a count of 0, where the original gives the first element's address; the pool's functions never leave such a range (see the assumption). A split by branch keeps the assumption out of the cases and in the specification (PORTING_GUIDE 6.7) | the C of `func_800B42A0` (below) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800E9E88` | plan unclear | The result depends on the range's start only (`func_800B42A0` gives 0 for a start of 0 and the pool's base plus the start times the element size otherwise), not on its count. The plan's "an empty range has one test (start 0)" is right; the iterator's emptiness for a count of 0 is the difference below |
| `gspropctrl_entrypoint_9` | plan unclear | The function declares `s32` and returns nothing; the three words are the halfwords sign-extended |
| `gspropmarker_entrypoint_3` | plan unclear | The parameter's low 23 bits (mask 0x7FFFFF) times 0.01 as a float; 1.0 for 0 |

### Glitch candidates

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `CubeProps::in_range` without the array | `the cube prop array exists` | §1 row of `func_800E9E88` |
| `CubeProps::node` without the array | `the node prop array exists` | the same row |
| `CubeProps::node` past the array | `a node prop reference names an element of the array` | the same row |

### Assumptions

- **\[A\]** A cube's range with a first element (start not 0) holds at least
  one prop. `func_800E9E88` gives the first element's address from the start
  alone, and the port's iterator is empty for a count of 0, so the two would
  differ for a range that starts at an element and has none. The pool's
  functions never leave one: `remove_element` and `free_handle` empty the
  handle (start 0) when the last element goes, and a new handle is empty. The oracle's second entry (the
  empty handle) draws counts from 0 to 5.
- **\[E\]** `NodeProp::scale` is exact in `f32`: the parameter's low part
  has 23 bits, so converting it rounds nothing, and the product is the
  original's single multiplication.
- **\[D\]** `func_800E9E88`, `gspropctrl_entrypoint_9` (DECOMP_NOTES rows).

### Open items

The `NodeProp` codec has unit tests for every field; the oracle compares the
fields it uses (the parameter, the shape, the links). The other fields of
`from_bytes` and all of `to_bytes` are seen by the unit tests only; they
are not original functions.


## Step K1 (wave 4a)

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `func_800E9EB4` | `CubeProps::in_range` (alias; the end of the range) | 400 | 0 | the original is `func_800E9E88(cube) + count * 12`; compared as the reference to the element behind the last prop. **\[A\] narrowed domain:** only ranges that lie inside the pool (start plus count at most 10 of the 11 elements), where the address is a reference; the empty handle has no last prop. A range that ends at the pool's end has an end address without a reference, which the oracle cannot compare |

Deviations from the plan: none. C lookups: `func_800E9EB4` (machine code: `E9E88(cube) + 12 * count`).


## Rest part A, `props_core_a` (wave 4a, worker w10)

The first half of `core2/1EC2FD0.c`: 12 functions. Specification
`verification/specs/bt_game_core/actors/framework/props_core_a.toml` (resident
code, no overlay; `callees = "tu"`, the pool functions and `func_800BE4C4`
under `allow`, the served heap), adapter `port_tests/src/actors_framework_props_core_a.rs`
(helper module `framework_stubs_props.rs`: the stub macros without the methods
this adapter implements), oracle test `port_tests/tests/actors_framework_props_core_a.rs`.
Oracle runs until green: 5 (the first run had 7 entries red: the pool functions
`func_800B3C40` and `func_800B4374` missing from `allow`, the marker heads not
pointer fields, the new blocks without layouts, the stale marker pointers of a
removed prop, and the update not wired). Gate runs: 3 port gates, 2 runner gates,
1 `gate_full`.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `func_800E96E0` | `reset_world_objects` | `props.rs` | 400 | 0 |
| `func_800E9708` | `forget_carried_players` | `props.rs` | 400 | 0 |
| `func_800E9728` | `init_world_objects`, `CubeProps::init` | `props.rs`, `props/storage.rs` | 400 | 0 |
| `func_800E9774` | `free_world_objects`, `CubeProps::free` | same | 400 | 0 |
| `func_800E97C0` | `update_world_objects` | `props.rs` | 400 | 0 |
| `func_800E9804` | `CubeProps::push_prop` | `props/storage.rs` | 400 | 0 |
| `func_800E9898` | `CubeProps::push_node` | same | 400 | 0 |
| `func_800E98C0` | `CubeProps::push_plain_prop`, `new_plain_prop` | same | 400 | 0 |
| `func_800E99E0` | `CubeProps::push_marker_prop`, `new_marker_prop` | same | 400 | 0 |
| `func_800E9A24` | `CubeProps::push_default_node`, `new_node` | same | 400 | 0 |
| `func_800E9AC0` | `CubeProps::take_prop`, `remove_prop` | same | 400 | 0 |
| `func_800E9B74` | `remove_node` | same | 400 | 0 |

Also added (needed by the above): `func_800E9CF4` as `CubeProps::repoint_markers`
(the second half's function, which the pushes and the removal call; it is not
compared on its own, the original runs it for real inside the compared entries),
`CubeProps::{prop, set_prop, update_prop, set_node, update_node}` (F70),
`CubeProp::{from_bytes, to_bytes}`, `CubePropFlags::reset_for_new`,
`NodeLinks::reset_options`. Their unit tests are in the modules (35 tests under
`actors::framework::props`).

### Cases, traps and mismatches by function

The test draws the shape of the case (the generated bytes are the elements'
contents): the cube's range (empty, 1, 2, 3 or 5 elements, at the front, at the
back or between), the elements in use around it and the free runs between them
written as the pool keeps them, a free run directly before and behind the range
or none, the markers of the range's marker props (each names a marker object
whose `prop` points back, the plan's \[A\] of X10), the grid holding the call's
cube so that `func_800BE4C4` runs for real, pointer inputs naming the first, a
middle, the last or the only element of the range, the plain count equal to the
node's index, one above it, 0 or random, the world state 0, 1 or 2.

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| all twelve | 400 each | none | none after the setup fixes above; no divergence of a port |

Paths the cases reach (by the mutation result): growth in place, the run moving
into a free run, the pool growing (new heap block, `BE4C4` for real), removal
at index 0 with and without a free run before, the last removal emptying the
pool (shrinking block).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F95 `forget_carried_players(framework: &mut Framework)` | `forget_carried_players<W: PhysicsWorld>(world: &mut W)` | R-D declared the carry slots as `PhysicsWorld` methods; the function calls `clear_carry_slots` | the trait on main |
| C65: "bits 0, 1, 2, 3, 5 of the flags cleared" | bit 5 is **not** cleared by `push_plain_prop` (bits 0, 1, 2, 3 are, bit 4 set, bits 15..11 cleared, head bit 1 cleared) | the original's C does not write bit 5 | the C of `func_800E98C0` (a lookup); mutant `reset_for_new: bit 5 cleared too` is caught by the oracle (seen with random flags) |
| C66 unchanged | `push_marker_prop` returns the prop (the original returns nothing; the plan's [D]) | the callers use the prop | the plan |
| F79 `repoint_markers` (not in this unit's list) | ported here as `CubeProps::repoint_markers` | `push_prop` and `take_prop` call it; the oracle runs the original under `callees = "tu"` | the second half's porter should take it as on main and add its own entry if it wants one |
| F74/F78 and X10 | as the plan; no port code for `func_800BE4C4` | D-20 | the oracle compares it with the original running `BE4C4` for real |
| C69/F87 wrap | `remove_node` decrements with `wrapping_sub` (the original's byte) | exactness; the wrap needs a negative index, which cannot occur | none (unreachable) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800E98C0` | unverifiable-style (bit-level flags) | bit 5 is not cleared (above); the plan's list had it |
| `func_800E9A24` | plan unclear | the node's position and the links' upper 22 bits are not written (stay as the element held them); shape = radius 50, kind 0, no pass-on |
| `func_800E9AC0` | plan unclear | the model flag is read before the removal; the re-point test is `old_start + 1 != new start` in 32-bit arithmetic |
| `func_800E97C0` | plan unclear | the state is compared as a whole word with 1; the port takes `WorldState(i16)`, the stub returns `i16` |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `CubeProps::free`, pushes, `take_prop` without the array | `the cube prop array exists`, `the node prop array exists` | the row in `integration/deviations.md` |
| `CubeProps::prop`, `set_prop` past the array | `a cube prop reference names an element of the array` | same |
| `repoint_markers`, a marker prop without a marker | `a marker's prop names its marker (the original writes through it)` | same |

Narrowed domains: none beyond \[A\] (a range with a start holds at least one prop;
every marker prop names its marker and the marker points back).

### Assumptions and limits of the oracle

- **\[A\]** X10: with a consistent marker state the port's indices and the
  original's rewritten pointers agree; the oracle's markers are consistent, so
  "re-point always" is not distinguishable by it (mutants `push_prop: always
  re-point` and `take: always re-point` are caught by unit tests only).
- The original's `func_800A5CFC` is a stub, the port runs `manager::update`.
  The adapter's world turns that into the same logged call: the first up-call of
  the update (`map_has_zones`) logs the stub, the world has no actors and an inert
  player. If `update` changes its first up-call, this entry fails.
- The sizes of the grown heap blocks (18 to 22 elements) are layouts of the
  heap (`PropBlock18` to `PropBlock22`) so that the heads compare as references.
- Generated cases without the test (the fuzz registry) leave the pointer inputs
  of `remove_prop` and `remove_node` NULL: they need the test's `populate`, as the
  markers' specification does. The adapter panics with a message for them.
- Free of the arrays: dropping a `RunPool` and freeing it are the same in the port
  (D-20); the adapter reports the original's frees.

### Mutation check

Ticket `w10-0001` (77 mutants): 68 caught, 4 caught-unit, 5 survived. The second
round (the nine non-caught mutants with `expect = "equivalent"`, `--only`) is the
final result; its ticket is in the coordinator report.

| Mutant | Verdict | Judgement |
|---|---|---|
| free: props not freed (m04) | survived | equivalent: dropping equals freeing in the port; the adapter reports the original's frees |
| free: order of the frees (m03), nodes not freed (m05) | caught-unit | equivalent for the oracle for the same reason; the unit test sees the panic message order |
| push_prop: old start altered (m06) | survived | equivalent (the index is at least 1, so the expression keeps the start) |
| repoint: no early return for a count of 0 (m35) | survived | equivalent: an iterator over a count of 0 is empty |
| init/free: arrays before the draw lists (m56, m58) | survived | equivalent: the stub log and the heap log are separate streams, no shared state |
| push_prop/take: always re-point (m12, m34) | caught-unit | equivalent under \[A\] (idempotent for consistent markers) |

## Rest part B, `props_core_b` (wave 4a, worker w5)

The second half of `core2/1EC2FD0.c`: 10 functions, 9 ported and compared, one
(`func_800E9DF8`) dropped by the plan (F93, C77). Specification
`verification/specs/bt_game_core/actors/framework/props_core_b.toml` (resident code,
`callees = "tu"`, the pool functions and `func_800EBE24` under `allow`, the served
heap), adapter `port_tests/src/actors_framework_props_core_b.rs` (helper module
`framework_stubs_props_core_b.rs`: the spatial stub macro less the ranges **and** less
the two searches by a placement number, which this part's adapter implements; the
first half's macro `unreached_spatial_world_without_ranges` stubs them as
unreachable, so it could not be reused for this one trait; the scene and physics
macros of `framework_stubs_props` are reused), oracle test
`port_tests/tests/actors_framework_props_core_b.rs`. The code is in
`props/storage.rs` (only additions). Oracle runs until green: 4 (the first two
failed on the specification: the state global with an offset is not found by the
runner, so the markers are the last eight of a block of 108; the third had four
entries red, all setup: the index entry of the empty handle, the begin of a range
with a start and no count, the old block of a shrunk pool with its heads swapped
at the wrong element size, and the "not found" case of the search). Gate runs:
see the final answer.

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `func_800E9BF4` | `CubeProps::node_at` (3 entries: range with nodes, empty handle, negative count) | 1200 | 0 |
| `func_800E9C44` | `free_cube_props` (`CubeProps::free_ranges`) | 400 | 0 |
| `func_800E9D68` | `CubeProps::nodes_in_range`, the first (2 entries) | 800 | 0 |
| `func_800E9D90` | `CubeProps::nodes_in_range`, the end (2 entries) | 800 | 0 |
| `func_800E9DC4` | `node_count` | 400 | 0 |
| `func_800E9DCC` | `prop_count` | 400 | 0 |
| `func_800E9DD4` | `plain_node_count` | 400 | 0 |
| `func_800E9DF8` | none (dropped, PORTING_GUIDE 6.6) | – | – |
| `func_800E9E4C` | `reset_cube` | 400 | 0 |
| `func_800E9EE8` | `remove_node_by_placement` | 400 | 0 |

`func_800E9CF4` (`CubeProps::repoint_markers`, the plan's F79) is on main from
part A and is not compared on its own; the plan's row asks for nothing more than
the port does.

### Cases, traps and mismatches by function

The test draws the shape of a case (the generated bytes are the elements'
contents): the cube's ranges and the pool's used and free elements as in part A
(empty, 1, 2, 3 or 5 elements at the front, the back or between, a free run
before and behind or none, shrinking of the emptied pool); for the release the
marker props name one of the eight markers (none, half or all of the props, so a
marker is freed twice in some cases), with random stamps and bitmap bits; the
index of `node_at` at -1, 0, count - 1, count and the generated one (with the
`i32` extremes as specials); the search of `func_800E9EE8` finds the first, a middle,
the last or the only node of the cube's range in three of four cases; the plain
count is the index, index + 1, 0 or random. No traps (no floats).

| Function | Cases | Traps | Mismatches found |
|---|---|---|---|
| all ten | 400 per entry | none | none in a port; four setup faults of the first runs (above) |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F90 `reset_cube<W: SpatialWorld>(world, cube)` | as planned | – | – |
| F89 `free_cube_props<W>`: bound `ActorWorld + SpatialWorld` | as planned; the body is `CubeProps::free_ranges` (a private helper over the two ranges, the markers and the arrays) so that unit tests need no world | testability (PORTING_GUIDE 6.8) | unit tests `a_cube_gives_its_markers_and_both_ranges_back` and others |
| F73 `node_at` | as planned; the array is asked only for an index inside the range | the original returns before it touches the array for an index outside | the C |
| F92 `plain_node_count<W: SpatialWorld>(world, cube) -> u8` | takes `&mut W` (the plain count accessor is `&mut self`) | the trait | the trait on main |
| C71 "`func_800E9E4C`: the two ranges cleared" | the prop range first, then the node range, then the plain count | the order of the original (not observable) | the C |
| F93 `func_800E9DF8` dropped | dropped | as the plan | – |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800E9D68`, `func_800E9D90` | unverifiable ([D]) | `E9D68` is a K&R forwarder of `func_800B42A0(D_80132DB0, cube)`; `E9D90` calls it without an argument and adds the node count times 0x14 (the count is the cube's halfword at +2). Confirmed by the oracle (begin and end) |
| `func_800E9E4C` | plan unclear | `func_800B4290` is the handle's clear (not a free): the port's `RunHandle::clear`; the order is the prop range, then the node range; the second parameter is unused |
| `func_800E9C44` | plan unclear | the test is on the prop range's first element (start not 0), the node range is freed either way; the pool free (`func_800B422C`) takes the address of the global, so a shrinking reallocates the array |
| `func_800E9BF4` | plan unclear | the bounds test is signed and against the node count at +2; for an index inside the range the answer is `D68(cube) + index * 0x14` |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `node_at`, `nodes_in_range` without the array | `the node prop array exists` | `integration/deviations.md` |
| `node_at` on a range with a count and no start | `a cube's range with nodes has a start (the original answers a stray address)` | same |
| `free_cube_props` for a marker prop without a marker | `a marker's prop names its marker (the original frees it)` | same |

Narrowed domain: a range with a start holds at least one node (the module's \[A\]:
`func_800E9D68` answers the start for a count of 0, the iterator is empty; the
begin entry draws counts of 1 to 5, the empty-handle entry start 0).

### Assumptions and limits of the oracle

- **\[A\]** A range with a start and no node (and one with a count and no start) is
  never left by the pool's functions; the oracle does not compare it (above).
- `func_800E9C44` is compared with `func_800EBE24` running for real on the markers
  of the pool (slots 100 to 107, stamp and bitmap); the order of the release
  and of the two pool frees against each other is only seen through the heap log
  (the props' events first, as the original), not through the markers.
- The pool free in `free_ranges` drops the cut-off tail (D-20); the adapter
  rebuilds the old block's bytes from a copy, as in part A.
- Generated cases without the test (the fuzz registry) leave the search's node NULL
  (nothing found) and the release's ranges random: the release then panics
  or frees through garbage; like part A, the entry needs the test's `populate`.

### Bridge methods this part replaces

None: no `PendingFramework` method has a counterpart in this half
(`new_cube_prop`, `remove_cube_prop`, `cube_prop`, `cube_prop_mut` are part A's).
`node_and_cube_by_placement` and `plain_node_count_mut` are `SpatialWorld`
methods on main and are used as they are.

### Changes to code on main

`props/storage.rs`: additions only (the methods and functions above, the module
doc, unit tests). `in_range` and the first half are untouched.

### Mutation check

First job `w5-0001` (47 mutants): 42 caught, 2 caught-unit, 1 timeout, 1 expected
equivalent, 1 survived. The second round (`--only` the five non-caught and the
survivor's fix) is the final result; its ticket and counts are in the final answer.

| Mutant | Verdict | Judgement |
|---|---|---|
| `node_at`: unsigned comparison with the count (na-unsigned) | survived | a gap in the spec: a negative count (never left by the pool) was not drawn; closed with the entry `CubeProps::node_at (a negative count)` (layout `CubeNegativeNodes`), re-run in the second round |
| `nodes_in_range`: array assertion removed (nir-assert-gone) | caught-unit | only a unit test sees a panic on an absent array (X13); the oracle has no case without the array |
| `node_at`: no panic for a range with a count and no start (na-expect-gone) | caught-unit | the narrowed domain (\[A\]): the oracle does not draw it, the unit test does |
| `free_cube_props`: the two ranges swapped (fc-ranges-swapped) | timeout | caught as a loop: the original's walk over a garbage range does not end in the mutant |
| `free_ranges`: nodes freed before props (fr-order) | expected-equivalent | the two arrays are separate; the heap log's order is the adapter's |

## Rest part A of the overlays, `props_overlays_a` (wave 4a, worker w9)

The accessors of `overlays/gs/propctrl.c`: 13 functions (`gspropctrl_entrypoint_0`
to `_8` and `_10` to `_13`; `_9` was step K0-g2's). Specification
`verification/specs/bt_game_core/actors/framework/props_overlays_a.toml` (overlay
`gspropctrl`, `callees = "function"`, no callee beyond the TU), adapter
`port_tests/src/actors_framework_props_overlays_a.rs`, oracle test
`port_tests/tests/actors_framework_props_overlays_a.rs`. Verification kind
`snapshot`, confirmed (R-6.5): the functions read single fields of a node prop and
one table. Oracle runs until green: 1 (green at the first run). Gate runs: 1 port
gate, 1 runner gate (fmt, clippy, the oracle test), 1 `gate_full`.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `gspropctrl_entrypoint_0` | `NodeProp::trigger` | `props/node.rs` | 400 | 0 |
| `gspropctrl_entrypoint_1` | `NodeProp::position_and_radius` | same | 405 | 0 |
| `gspropctrl_entrypoint_2` | `NodeProp::kind` | same | 400 | 0 |
| `gspropctrl_entrypoint_3` | `NodeProp::parameter` | same | 400 | 0 |
| `gspropctrl_entrypoint_4` | `NodeProp::id` | same | 400 | 0 |
| `gspropctrl_entrypoint_5` | `NodeProp::set_parameter` | same | 406 | 0 |
| `gspropctrl_entrypoint_6` | `NodeProp::spline_control` | same | 400 | 0 |
| `gspropctrl_entrypoint_7` | `props::node::node_distance` | same | 404 | 0 |
| `gspropctrl_entrypoint_8` | `NodeProp::radius` | same | 400 | 0 |
| `gspropctrl_entrypoint_10` | `bt_core::math::vec3::copy_short` (alias) | `vec3.rs` | 425 | 0 |
| `gspropctrl_entrypoint_11` | `bt_core::math::vec3::short_to_float` (alias) | `vec3.rs` | 445 | 0 |
| `gspropctrl_entrypoint_12` | `NodeParameter::high` | `props/node.rs` | 400 | 0 |
| `gspropctrl_entrypoint_13` | `NodeParameter::low` | same | 400 | 0 |

### Cases, traps and mismatches by function

Every entry has a layout of the whole node (0x14 bytes, all nine fields declared with
random values) and special values for the fields the function reads; the other fields
are random, so a read of a neighbouring field is a mismatch.

| Function | Cases drawn | Traps | Mismatches found |
|---|---|---|---|
| `_0` | trigger byte 0, 1, 0x7F, 0x80, 0xFF and random | none | none |
| `_1` | positions at 0, -1, 32767, -32768 and random; shape 0, 0x7F, 0x80, 0xFFFF; the output words at the ends | none | none |
| `_2` | shape 0, 1, 2, 0x0A, 0x0C, 0x0D, 0x7E, 0x7F, 0x80, 0xFFFF (the kind's bit edges and the special kinds 6 to 12) | none | none |
| `_3`, `_12`, `_13` | parameter 0, 1, 0x7FFFFF, 0x800000, 0xFF800000, 0x80000000, 0x7FFFFFFF, 0xFFFFFFFF | none | none (`_13`'s result register is compared and equals the masked word) |
| `_4` | id 0, 1, 0x7FFF, 0x8000, 0xFFFF | none | none |
| `_5` | the same parameters, and the stored value 0, 1, 0x7FFFFF, 0x800000, 0x80000000, 0xFFFFFFFF; the node's bytes are compared afterwards | none | none |
| `_6` | links 0, 5, 7, 8, 0xFFFFFFF8, 0xFFFFFFFF; trigger 0, 7, 8, 0x10, 0x18, 0x20, 0xE7, 0xFF | none | none |
| `_7` | index 0, 1, 30, 31 and random in 0 to 31; the table from the build (32 `rom` words) | none | none |
| `_8` | shape 0, 0x7F, 0x80, 0x8000, 0xFFFF | none | none |
| `_10`, `_11` | halfwords at 0, 1, -1, 32767, -32768 and random; the float output between -100000 and 100000 and its specials | none | none |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F103 `copy_position` (preferred) | no new function: `gspropctrl_entrypoint_10` is an alias of `bt_core::math::vec3::copy_short` | the same three-halfword copy exists in `bt_core` (PORTING_GUIDE 6.7, as F102 does for `_9` and `_11`) | the oracle compares `copy_short` with the original, 0 mismatches |
| F102 (`short_to_float` gets the alias) | as the plan: the alias `gspropctrl_entrypoint_11` is on `short_to_float` | -- | -- |
| §6 / F101: `node_distance` in `tables.rs` | `node_distance` is in `props/node.rs` (not re-exported in `props.rs`) | the part B of the overlays (worker w7) extends `tables.rs` and `props.rs` at the same time; one file apiece avoids a merge conflict | none beyond the cut |
| C79 (the original reads past the table, the port panics) | as the plan, also for a negative index | -- | the unit tests |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| the whole TU (104 lines) | read in full for the bodies | `_2` and `_6` take their bits from words, not bytes: `_2` shifts the word at +4 (z and shape) left by 25 and right by 26 (the shape's bits 6 to 1); `_6` takes the word at +8 (id, trigger, reserved), left by 19 and right by 30: bits 12 and 11, the trigger's bits 4 and 3; added to the links' bits 2 to 0 times four |
| `_12`, `_13` | plan unclear | `_12` masks with 0xFFFFFFFF in an unsigned context (a logical shift: 0 to 0x1FF); `_13` has no `return`, the masked word is left in `$v0` (the oracle compares it and it agrees) |
| `_10`, `_11` | plan unclear | both are declared `s32` and have no `return`: nothing is compared but the two arrays |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `node_distance` with an index outside the 32 entries | `the node distance index lies inside the table` | the row in `integration/deviations.md` (no caller in the game: latent) |

Narrowed domains: the index of `_7` is drawn in 0 to 31 (the table; outside it the
original reads beside the block and the port panics).

### Assumptions and limits of the oracle

- **\[A\]** The sign extension of `node_distance`'s table entries is not visible to the
  oracle: every entry of `D_80800140_gspropctrl` is between 0 and 0x251C. The unit test
  `a_distance_is_the_table_entry_sign_extended` checks it with a negative entry.
- **\[A\]** The `special` values of a layout's fields are mixed into the random cases and
  not combined as a product (a function with only layout specials shows 400 cases); the
  mutation check shows the bit edges are reached.
- `_9` (K0-g2's) stays in `props.toml`; this specification has no entry for it.

### Bridge methods this part replaces

None. No `PendingFramework` method has a counterpart among the accessors.

### Changes to code on main

- `bt_core::math::vec3`: the aliases `gspropctrl_entrypoint_10` on `copy_short` and
  `gspropctrl_entrypoint_11` on `short_to_float` (documentation only).
- `props/node.rs`: the methods `trigger`, `position_and_radius`, `kind`, `parameter`,
  `id`, `set_parameter`, `spline_control`, `radius` of `NodeProp`, `node_distance`, the aliases
  of `NodeParameter::high` and `low`, and unit tests; the module document says so.
- `port_tests/src/lib.rs` in the runner: the line `pub mod actors_framework_props_overlays_a;`
  (also in `integration/lib_rs.txt`; the adapter exposes `SPEC` and `candidate`, no helper
  modules).

### Mutation check

Ticket `w9-0001` (58 mutants over `props/node.rs` and `vec3.rs`'s `copy_short` and
`short_to_float`): 55 caught, 1 survived, 2 caught-unit. In the final round the
out-of-unit mutant (47) was dropped; the final job (`w9-0002`, `--only` 24 and 32) shows 24
as expected-equivalent and 32 as caught-unit (a unit test, not the oracle: see below).

| Mutant | Verdict | Judgement |
|---|---|---|
| spline control: `\|` instead of `+` (24) | survived | equivalent: the links' part times four has its two low bits clear and the trigger's part is 0 to 3 |
| distance zero-extended (32) | caught-unit | equivalent for the oracle: the table has no negative entry (\[A\] above); the unit test sees it |
| zone kind one bit (47, `NodeLinks::zone_kind`) | caught-unit | not a function of this unit (the zone bounds read it); dropped from the final job file |

## Rest part `props_overlays_b` (wave 4a, worker w7)

The overlay functions of `gs/proplookup.c`, `gs/propsDll.c` (without
`gspropsDll_entrypoint_2`, 4b's) and `ch/proplighter.c`: 11 functions. Code:
`props/tables.rs` (`prop_model`, `prop_sprite`), `props/loader.rs`
(`CubeProps::spawn_nodes`, `CubeProps::partition_plain_nodes`,
`NodeProp::is_plain`, `sort_plain_nodes_first`, `insert_node`, `insert_prop`,
`spawn_placed_actors`), `prop_lighter.rs` (`info`, `first_update`, `update`).
Four specifications, one per file the runner needs: `props_lookup.toml`
(overlay `gsproplookup`), `props_dll.toml` (overlay `gspropsDll`),
`props_dll_spawn.toml` (no primary overlay: it runs `gspropctrl` and
`gspropmarker` for real) and `props_lighter.toml` (no primary overlay: it runs
`gsproplookup` and `subaddiefade` for real). Adapter
`port_tests/src/actors_framework_props_overlays_b.rs` with the helper module
`actors_framework_props_overlays_b_world.rs` (the world; no specification, no
registry entry), oracle test `port_tests/tests/actors_framework_props_overlays_b.rs`.
Oracle runs until green: 5 (the lookups green at once; the dll entries green at
once; the spawn entry looped on random chains until the test built acyclic
ones; the lighter lacked the sine table and an allow). Gate runs: see the final
answer.

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `gsproplookup_entrypoint_0` | `props::tables::prop_model` | 400 | 0 |
| `gsproplookup_entrypoint_1` | `props::tables::prop_sprite` | 400 | 0 |
| `gspropsDll_entrypoint_0` | `CubeProps::spawn_nodes` (two entries: a range with a start; the empty handle) | 400 + 400 | 0 |
| `func_808004E0_gspropsDll` | `NodeProp::is_plain` | 400 | 0 |
| `func_80800524_gspropsDll` | `sort_plain_nodes_first` (`CubeProps::partition_plain_nodes`) | 400 | 0 |
| `gspropsDll_entrypoint_3` | `insert_node` | 400 | 0 |
| `gspropsDll_entrypoint_4` | `insert_prop` | 400 | 0 |
| `gspropsDll_entrypoint_1` | `spawn_placed_actors` | 600 | 0 |
| `func_8080000C_chproplighter` | `prop_lighter::first_update` | 600 (218 stop in the position's conversion) | 0 |
| `func_8080017C_chproplighter` | `prop_lighter::update` | 600 | 0 |
| `chproplighter_entrypoint_0` | `prop_lighter::info` | not compared | – |

`prop_lighter::info` holds the kind's hooks only (the descriptor's data is ROM
content, Q-g2-22 option a, as the shadow kind's `info`): the original hands out
the address of initialised data, and the port's descriptor needs the full
`DrawWorld` to be instantiated, which no adapter world has. **\[A\]** The hooks
are the plan's (update, alternative update, standard draw, first update, generic
spawn); the compiler checks their types, nothing else sees them.

### Cases, traps and mismatches by function

The test (`populate`) shapes the generated cases: the pools never grow (a free
element right behind the cube's range, some free element for an empty range),
the cube's node kinds come from an alphabet around the special kinds 6 to 12,
the chain nodes of the search stub get acyclic links, and the lighter's actor
gets a marker of the pool with a prop, the territory's resource bit cleared and
the marker's model set to the table's entry for the found prop (so that
`func_80103140` returns at once).

| Function | Traps | Mismatches found |
|---|---|---|
| `spawn_placed_actors` | none | none (the first run did not end: a random chain of nodes can cycle; the test builds acyclic chains, as the spawn_respawn test) |
| `first_update` | the position's conversion (`3e9`): the original stops before any store, the port panics | none |
| the others | none | none |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F80/F81 (`partition_plain_nodes`, `spawn_nodes` in `storage.rs`) | both are methods of `CubeProps` in `props/loader.rs` | `storage.rs` is the other rests' file; the cut (§6) puts F106 to F109 in `loader.rs` and the methods are their helpers | merge safety |
| F107 `NodeProp::is_plain` | `impl NodeProp` in `props/loader.rs`, over `shape.kind().is_plain()` | `node.rs` is part A's file for the views | – |
| F111 `first_update<W>` bounds | `ResourceWorld + SpatialWorld + TriggerWorld` (the callees' union) | compiler | – |
| F110 `info<W>` | `info<W: PropLighterWorld>`, `PropLighterWorld = DrawWorld + ManagerWorld + PathWorld + TriggerWorld` | the hooks' bounds | compiler |
| F104 `prop_model` / `prop_sprite` | free functions in `props/tables.rs`, not re-exported by `props.rs` (a shared file) | the brief; callers use `props::tables::prop_model` | – |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gspropsDll_entrypoint_3` | plan unclear | the `unk_12` store is bit 8 of the links word (the "end of the chain" bit) and is set only when the loaded node's shape bit 0 is clear; the loaded node is copied whole first |
| `gspropsDll_entrypoint_4` | plan unclear | the flags' low byte gets bit 4 (enabled) set; for a model prop (flags bit 1) bit 5 is cleared; the head and position are copied whole; the push draws a random phase that the copy then overwrites (the random stream advances) |
| `gspropsDll_entrypoint_1` | unverifiable-style | the fifth argument of `func_80108DC0` (the next link) is unused; the spawn argument is the node pointer; `unk74_7` and `unk7A_5` are behaviour bits 15..7 and presentation bit 5 (confirmed by the oracle through the actor's words) |
| `func_8080000C_chproplighter` | plan unclear | the yaw is stored at +0x48 (rotation.y) from `prop[2]`, the pitch at +0x44 from `prop[3]`; the lookup is called with the prop itself (its first halfword) and its result masked to 16 bits; the model is set with animation 0 |
| `func_800136E4` | mismatch (allow list) | a label inside `func_800136D0`: the allow list names the latter |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `prop_model` / `prop_sprite` past the table | `a prop's type index lies inside the model table (the original reads past it)` (`... sprite table ...`) | `integration/deviations.md`, row 1 |
| `partition_plain_nodes` for a range with a count and no start | `a cube's range with nodes has a start (the original answers a stray address)` | row 2 |

Narrowed domains: the oracle draws type indices inside the tables; ranges with a
start whenever the count is not 0; pools that never grow (a growth is compared
in `props_core_a.toml`).

### Assumptions and limits of the oracle

- **\[A\]** The callees of `first_update` run for real on their shallow paths:
  `set_model` returns at once (the marker holds the requested model and
  animation 0), `copy_lighting_options` releases nothing (no resources held),
  the floor cast never hits (a hit is compared in
  `rotation_flags_floor_probe.toml`), `mark_for_deletion` meets no link. The
  oracle therefore verifies `first_update`'s own steps and their order (the
  arguments the callees get, the stub log of the cast, the sync and the search),
  not the callees' deep paths, which their own specifications compare.
- The spawn entry shares one actor object between all spawns of a case (the
  stub's object is the same in every call); both sides accumulate the same way.
- The model table of the lighter is a state block of the further overlay
  (`gsproplookup:D_80800040_gsproplookup`); the lookups' tables are state blocks
  too (random per case): ROM content never enters the repository.
- `gspropsDll_entrypoint_0` appends to a list of eight (the original's table has
  500); the count starts at 0 to 2.

### Bridge methods this part replaces

None: `first_update` leaves `markers::set_prop_flag` (which reaches the prop
through `PendingFramework::cube_prop_mut`) in place; the coordinator switches it
at integration. `gspropsDll_entrypoint_1`'s port replaces nothing; the bridge's
`SpatialWorld::spawn_placed_actors` (`func_800BDCB8`) is 4b's caller of it.

### Changes to code on main

Additions only: the three bodies (`tables.rs`, `loader.rs`, `prop_lighter.rs`) and
their unit tests (`loader.rs`: 7; `tables.rs`: 4).

### Mutation check

First job `w7-0001` (52 mutants): 48 caught, 4 survived. The second round (the
four, with the unit tests added below) is the final result; its ticket and counts
are in the final answer.

| Mutant | Verdict | Judgement |
|---|---|---|
| lookup: index masked to eleven bits (m02) | survived | equivalent in the oracle's domain (the tables have 90 and 62 entries); closed for the unit tests: `the_type_index_has_all_twelve_bits` |
| partition: the current node's test dropped in the exchange loop (m10) | survived | equivalent: the node being moved down is plain at the start and stays plain |
| partition: count clamped at 200 (m14) | survived | unreachable by the oracle (ranges of at most five nodes); closed for the unit tests: `the_count_of_plain_nodes_is_exact_up_to_a_byte` (255, 256, 257 nodes) |
| spawn: the node not read again after the spawn (m33) | survived | equivalent while nothing writes the node during the spawn; the stub's hook cannot |
