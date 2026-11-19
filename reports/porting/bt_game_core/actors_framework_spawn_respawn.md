## Findings: bt_game_core::actors::framework, plan spawn_respawn (step K0-g2: from core2/1E7F4D0.c, core2/1EE06E0.c, core2/1EE1510.c, overlays/ch/bad/diesetup.c)

Wave 4a, step K0-g2 (the leaf porter of group 2): eight functions of the plan
that call no other 4a function. The rest of the plan (`construct_actor`, the
spawns, the state machine, the queue's pushes and flush, the lifecycle) is the
steps after it; they extend `spawn_respawn.toml` and the adapter.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `func_800A5CFC` | `population::update_actors` | `population.rs` | 400 | 0 |
| `func_800A5D60` | `deferred::deferred_calls` | `deferred.rs` | 400 | 0 |
| `func_80106EE0` | `RespawnRecords::release`, `respawn::release_respawn` | `respawn.rs` | 400 + 400 | 0 |
| `func_80106F30` | `RespawnRecords::of_actor`, `of_actor_mut` | `respawn.rs` | 400 + 400 | 0 |
| `func_80107388` | `respawn::respawn_table` | `respawn.rs` | 400 | 0 |
| `func_80107A80` | `respawn::respawn_delay` | `respawn.rs` | 400 | 0 |
| `func_80108CF4` | `spawn::linked_end_node` | `spawn.rs` | 400 | 0 |
| `func_80800000_chbaddiesetup` | `DeferredCalls::has_room` | `deferred.rs` | 400 | 0 |

The oracle test `actors_framework_spawn_respawn` runs 4000 cases, with 0
mismatches. The kind of verification of the five TUs is `snapshot` (set
automatically), confirmed: every function reads or writes the actors, the
respawn pool or the queue's block, and the TUs have global state (R-6.5).

### Cases, traps and mismatches by function

| Function | Cases drawn | Traps | Mismatches found |
|---|---|---|---|
| `func_800A5CFC` | the update over an empty array (cell NULL): the zone query, the cutscene query and so the camera or the player sense position as the reference, the shared animations' update, each both ways | none | none |
| `func_800A5D60` | queue block present and absent, counts 0 to 255 (22 and its neighbours special); the pointer is the state block, the adapter also checks the queue the accessor hands out | none | none |
| `func_80106EE0` | actor without a record and with ids 0 to 12 (the pool's slots), the bits around the id (31, 30, 19..16) set and clear, random links and records in the pool; also through `release_respawn` with the actor between two actors that hold other records | none | none |
| `func_80106F30` | the same actors; the record is found in the pool by its address | none | none |
| `func_80107388` | a kind whose descriptor has a table (an object) in three quarters of the cases and none otherwise; the getter's call is logged | none | none |
| `func_80107A80` | the level byte from 0 to 255 at random, the levels 14 to 27 and 255 first (every case of the switch, 15 to 26, and its neighbours) | none | none |
| `func_80108CF4` | chains built by the test (see below): no node for the start number, a chain of one node, of several, ending in a node that passes the chain on or not, in a link to a number with no node, with the start node passing the chain on and not | none | none |
| `func_80800000_chbaddiesetup` | block present and absent, counts 0 to 255 with 21, 22 and 23 special | none | none |

First oracle run of the specification: one failure, in `func_80108CF4`
(400 of 400 cases): the adapter passed the stub's second argument, the
cube output, as a NULL pointee (`StubArg::null()`) where the log of the
original holds the pointer 0; a fault of the adapter (`StubArg::ptr(0)`).
Every other entry was green at once.

### The test of func_80108CF4

The stub `_gccubesearch_entrypoint_17` hands out a node object per placement
number (0 to 5, I18; a number may have none). A random link could make a
circle through nodes that pass the chain on, on which the original and the
port would both go on for ever, so the test sets the links: the node of
number `v` links to `v + 1` or ends the chain, and passes the chain on or not
(`tests/actors_framework_spawn_respawn.rs`, `build_chain`). In the port the
node is read through the array of node props: the adapter builds the array
from the objects, element `k` being object `k`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F54 (`func_800A5CFC`: `manager::update` gets the alias) | `population::update_actors<W>` forwards to `manager::update` and carries the alias; its bounds are `update`'s | the brief does not allow editing `manager.rs` for an alias | the brief's list of files; the entry compares the original with `func_800FF62C` running for real |
| F56 (`func_800A5D60`: merged into `DeferredWorld::deferred_mut`) | `deferred::deferred_calls<W: DeferredWorld>` forwards to `deferred_mut` and carries the alias | the brief does not allow editing `world.rs` | as above |
| F35 (`func_80107388` and `func_801073F8`: private `respawn_entry(world, actor, state) -> RespawnEntry`) | `respawn::respawn_table(world, actor) -> Option<RespawnTableRef>`, public; `respawn_entry` is not written | the original takes the actor only and returns the descriptor's table pointer; that is the one result an oracle entry can compare. The users that index the table by a state (`func_801073AC`, `func_801073F8`) are the step K1's; they add `respawn_entry` on top | the C of `func_80107388` (the lookup below); `K0` list of the interface plan 17 |
| §9 "Unit tests only" for the private helpers; "`pub(crate)` path the porter chooses" | the leaves are `pub` | the adapter is in another crate (the runner's `port_tests`) | `cargo` visibility |

The fixed signatures of F11 (`linked_end_node`), F26 (`release`,
`release_respawn`), F27 (`of_actor`, `of_actor_mut`), F45 (`respawn_delay`)
and F59 (`has_room`) are as the plan has them, with the bound of F11 being
`W: ActorWorld + SpatialWorld`.

### C lookups

All of these were read at the start of the function, not after a mismatch;
each is a case of "plan unclear or silent about a behaviour I need".

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80107A80` | plan silent | The twelve delays and the level each belongs to: 15: 28, 16: 30, 18: 26, 19: 40, 20: 24, 21: 22, 22: 20, 23: 18, 24: 16.5, 25: 14, 26: 30, default 30. Level 17 has no case (default). The plan fixes the form (a `match` on the level) and the specials, not the numbers |
| `func_80106EE0` | plan unclear | The clear keeps the upper two bits and the lower four of the halfword that holds the id (mask 0xC00F): only the ten id bits go. The slot is passed on unchanged to `freelist_erase`, and nothing tests the pool |
| `func_80107388` | plan unclear | It returns the descriptor's word at +0x44, not an entry, and the C calls `func_80100368()` without an argument: it works because `$a0` still holds the actor (DECOMP_NOTES row) |
| `func_80108CF4` | plan unclear | The order of the three tests of the loop (node present, passes on or first, next link not 0) and the three conditions of the result (first, missing, passes on); the node's "bit 0" is bit 0 of the shape halfword and the link is bits 20..10 of the word at +0x10 |
| `func_80800000_chbaddiesetup` | plan unclear | The room test is `count == 0x16`, not `count >= 0x16` |
| `func_800A5CFC`, `func_800A5D60` | plan unclear | Both are one-line bodies: a call of `func_800FF62C`, and the address of `D_80127110` |
| `func_800E9E88` / `func_800B42A0` (props plan) | see `actors_framework_props.md` | – |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `RespawnRecords::of_actor`, `of_actor_mut`, `release`: no pool | `the respawn pool exists` | §1 row of `func_80106EE0` and `func_80106F30` |
| the same: a record id at or past the pool's capacity | `a respawn record id lies inside the pool` | the same row |

No domain is narrowed beyond the plan's types (`respawn_delay` takes the
level byte as the original reads it; `linked_end_node` the placement as a
`u32`, the original's `int` read through an 11-bit field).

### Bridge

`PendingFramework::release_respawn` (`func_80106EE0`) is removed. Stage F's
call site changes:

- `manager.rs`, `release_components`: `world.release_respawn(actor)` is
  `release_respawn(world.framework_mut(), actor)` (one line, plus the `use`).
- `world.rs`: the method's declaration with its doc.
- the test worlds of stage F lose the method: `manager.rs` and `markers.rs`
  (`#[cfg(test)]`), and the adapters `actors_framework_markers.rs` and
  `actors_framework_manager.rs` of the runner.

`manager.toml`: `func_80106EE0` moves from `stubs` to `allow` in the five
entries that release an actor's components (`func_800FF4A4`, `func_800FF564`,
`func_800FFB74`, `func_801001D8`, `func_801002C0`), with `freelist_erase`. The
respawn pool `D_80136F00` becomes a state word of the specification (a state
block that points to the pool) and the actor layouts and the test's actors
draw the record id from 0 to 12, the pool's slots (it was any of the ten
bits). The manager adapter loads the pool into the framework and writes it
back; the stale bytes the unordered erase leaves behind the new end are taken
at the floor's release, the last up-call of the components' release, with the
record id cleared (the real release follows it). Stage F's four oracle tests
stay at 0 mismatches (array 4800, messages 4400, manager 9200, markers 14000
cases).

### Shared files this step touched, and why

- `world.rs`: the bridge method's removal (the brief's bridge paragraph).
- `manager.rs`: the call site above, the `use`, and the unit-test world.
- `markers.rs`: the unit-test world only.
- `respawn.rs`, `spawn.rs`, `deferred.rs`, `population.rs`, `auto_spawn.rs`,
  `registry.rs`, `props/node.rs`, `props/storage.rs`: the unit's own files.
- Runner repository: `actors_framework_manager.rs` (the pool, the stale
  capture), `actors_framework_markers.rs` (the trait method),
  `tests/actors_framework_manager.rs` (the record ids), `lib.rs` (the four
  `pub mod` lines, also in the fragment `lib_rs.txt`).

### Assumptions

- **\[A\]** A node chain ends (no circle of nodes that pass the chain on):
  the original and the port would both loop. The test builds ending chains.
- **\[A\]** The record ids of actors come from the pool's allocation, so they
  lie inside the pool. The oracle cannot compare an id beside the block (the
  original writes outside the case's objects); unit tests cover the panics.
- **\[A\]** `update_actors` is compared over an empty array. The update over
  actors is compared in `manager.toml` for `func_800FF62C`; this entry shows
  that the wrapper calls it once and nothing else.
- **\[A\]** In the oracle the pool's records are random bytes with the free
  list's links over them; a store of the value that a byte already holds is
  not seen (the erase writes the head and the slot's link, which differ from
  the old values in about every case).
- **\[E\]** `release_respawn` is `RespawnRecords::release` on the actor of the
  array: the free function is the form the manager calls, the method the
  form the kinds will call through the framework.

### Open items

- `PendingFramework`'s other methods of this plan stay with their steps
  (`init_respawns`, `free_respawns`, `init_respawn_delay`, `update_respawn`).
- The two functions of `autospawn_snapshot.md` that are blocked on world
  traits are in `actors_framework_autospawn_snapshot.md`.


## Step K1 (wave 4a)

All 21 functions ported, **none verified by the oracle** (no specification entries yet): `chbaddiesetup_entrypoint_0`, `_4`, `_5` (`DeferredCalls::push`, merged with the other copies), `chbaddiesetup_entrypoint_8` (`spawn_at_words`), `func_80107200` (`RespawnRecords::record_home`), `func_80107320` (`RespawnRecords::acquire`), `func_80106E88` (`acquire_respawn`), `func_801073F8` (`has_respawn_option`), `func_801073AC` (`announce_state`), `func_80107448`, `func_8010754C`, `func_801075E4`, `func_80107750` (`begin_wait`, `restore_home`, `begin_return`, `begin_vanish`), `func_80107070` (`set_respawn_state`), `func_80108C90` (`spawn`), `func_80108454`, `func_80108474`, `func_801084B0` (`spawn_at`, `spawn_at_point`, `spawn_at_actor`), `func_80108DC0` (`spawn_on_path`), `func_80108658`, `func_80108944` (`set_lighting_options`, `copy_lighting_options`). Unit tests: the record's home and id, the deferred queue.

C lookups (machine code, because the decompiled bit-field names are ambiguous): `func_80108658` (all bit positions and the order), `func_8010754C` (the territory's group and volume copy). Both confirm the plan's C10 and C34a rows. The bit names of the bitfields in the C count from the most significant bit (`unk_74_11` is bit 20). Unnamed bits stay raw in `respawn.rs` (behaviour and lifecycle bit 24). `NodeLinks::lit_by_floor` and `lighting_mode` were added (props.md's views, missing on main).

Findings: **[G, latent]** a respawn state without a table entry (panics).
