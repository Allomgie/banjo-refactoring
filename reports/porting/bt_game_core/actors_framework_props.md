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
