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

## Step K1-c3 (wave 4a): the oracle entries of K1's functions

Step K1-c3 compares 16 of the 21 functions that K1 part 1 ported for this plan, in `spawn_respawn.toml` and two files of their own, `spawn_respawn_fade.toml` (`copy_lighting_options`, `begin_vanish`; primary overlay `subaddiefade`) and `spawn_respawn_path.toml` (`spawn_on_path` and its two boundary entries; primary overlay `gspropctrl`). The two files exist because the overlay sweep (`i20_further_overlays`) loads only a specification's primary overlay: an entry that allows another overlay's code (`subaddiefade:*`, `gspropctrl:*`) has to be in a file whose primary overlay it is (the gate's first red run showed it). Their adapters (`actors_framework_spawn_respawn_fade.rs`, `_path.rs`, helpers that expose `SPEC` and `candidate` and use the spawn_respawn adapter's world) and oracle tests are in the runner (main file: adapter `port_tests/src/actors_framework_spawn_respawn.rs`, oracle test `port_tests/tests/actors_framework_spawn_respawn.rs`; 1000 cases per entry, 0 mismatches in the last run). Functions K1 ported that this step does not compare are listed at the end.

| Original | Rust | Entry names | Cases and traps | Mismatches found |
|---|---|---|---|---|
| `chbaddiesetup_entrypoint_0`, `_4`, `_5` | `DeferredCalls::push` | one entry each (0, 4, 5 words) | the block present and absent, the count 0, 1, 21, 22 (counts above 22 are kept inside the block, see below), the hook one of three function addresses (`fn` fields, compared by name), words 0, 1, 0xFFFFFFFF; the block of 22 records is compared as an image (words a push does not write keep their bytes, O10) | one: counts above 22 (see "Findings") |
| `chbaddiesetup_entrypoint_8` | `spawn_at_words` | `spawn_at_words` | the actor id 0xB5 to 0xB9 and the ends 0x545, 0x546; the position as four integers; the registry's stub | none |
| `func_80108C90` | `spawn` | `spawn` | as above plus the yaw and the argument as words; the registry lookup `_gemarkersDll_entrypoint_0` is a stub that answers the getter `kind_a.info` (a callback, I19; `spawn_without_kind` answers NULL), the getter and the spawn hook are callbacks, the hook's result an object or NULL; the hook receives a pointer to the case's position (`i32[3]` pointee) | none |
| `func_80108454` | `spawn_at` | `spawn_at` | as `spawn` | none |
| `func_80108474` | `spawn_at_point` | `spawn_at_point` | the point is floats (specials 0.9, -0.9, 32767.5, 2147483520, 3e9, -3e9): **trap** `float_to_int` (the conversion `func_800EE904`, real, stops before the spawn) | none |
| `func_801084B0` | `spawn_at_actor` | `spawn_at_actor` | the actor is the element of a one-actor vector the test builds (its marker's actor index 0, the caller's reference and the array's cell pointing at it); position and yaw specials as `spawn_at_point` (**trap** `float_to_int`: the conversion of the position, then of the yaw, both before the spawn); the original's re-read of the caller's actor (`func_80106790`) runs for real and the cell is compared after the call | none |
| `func_80107750` | `begin_vanish` (made `pub`) | `begin_vanish` | the presentation word with the fade bits all combinations, the marker's packed word with bit 9 set and clear, the prop's flags with bit 3 set and clear; the overlay `subaddiefade` and the damage setters run for real | none |
| `func_80108DC0` | `spawn_on_path` | `spawn_on_path` | the chain of node props as in `linked_end_node` (the test builds ending chains), the path index from any 32 bits (negative: no follower), the follower's index (ten bits) and parameter and the actor's behaviour bit 4 compared in the objects; `_gspropctrl_entrypoint_9` (the overlay `gspropctrl`) runs for real | none |
| `func_80108658` | `set_lighting_options` (two entries: a placement node, none) | `set_lighting_options`, `set_lighting_options_without_node` | the three first-word mode flags in all combinations, `0x2000`, the second word's two flags with one and with both bits, the node's lighting mode and floor bit; the territory bits 21, 24 and 3; the release path is the bridge stub `func_8010381C` | none |
| `func_80108944` | `copy_lighting_options` | `copy_lighting_options` | the source's light mode 0 to 3, floor bit, tinted instance and tinted bit; the overlay `subaddiefade` (the tint's two functions) and `func_800F2EE0`, `func_800F2F20`, `func_80108658` run for real (file `spawn_respawn_fade.toml`) | none |
| `func_80107200` | `RespawnRecords::record_home` | `RespawnRecords::record_home` | position components and yaw at the ends of the `i32` range and NaN (**trap**), territory words with the group and volume bits, the record id 0 to 12 (an id on the free chain is avoided by the test, see below) | **one: the order of the stores** (below) |
| `func_80107320` | `RespawnRecords::acquire` | `RespawnRecords::acquire` | as `record_home`; the free chain is a chain of the game (acyclic, the head names a slot, so the pool never grows) | none |
| `func_80106E88` | `acquire_respawn` | `acquire_respawn` | the kind's descriptor with and without a respawn table, the placement number 0 and not 0 (the ids word's bits 31..21) | none |
| `func_801073F8` | `has_respawn_option` | `has_respawn_option` | the state 0 to 4, the option mask 0 to 7 (1, 2, 4 special); states beyond the table (-1, 5 and up) read beside the table's block and are covered by unit tests only | none |

### Mismatch found and fixed

- `func_80107200` (`record_home`): the machine code stores the state (0) and the timer (0.0) **before** the instruction that converts the yaw, so a yaw that stops the console (NaN, or out of the `i32` range) leaves the new home, the territory, the cleared state and the cleared timer in the record. The plan (X1) and K1's port had the yaw's conversion first, which left the old state and timer. Fixed in `respawn.rs` (the order is now home, territory, state, timer, yaw), the doc and the unit test (`a_stop_in_the_yaw_clears_the_state_and_the_timer_first`) say so. Evidence: the oracle case with a NaN yaw (original: state and timer cleared; port: old values) and the machine code's order of the stores.

### Changes to K1's code, and why

- `respawn.rs`: `record_home` (the order above) and its unit test.
- `deferred.rs`: `push` panics with "a deferred call is queued inside the block" for a count above 22 (the original writes beside the block; K1's port panicked with a Rust index message): a unique message, the DEVIATIONS row (fragment `deviations.md`), a unit test.
- `spawn.rs`: `set_lighting_options` and `copy_lighting_options` release the resources through the bridge method `PendingFramework::release_resources` (K1 had called the ported `resources::release_resources`, which needs the whole `ResourceWorld` bound: the animation, model, model renderer, mesh effect and physics worlds). The coordinator's bridge switch replaces the call, as for the other callers of the bridge. The ported release is compared in the manager's and the resources' specifications.
- `session.rs`, `world.rs`: `SessionWorld::{special_sequence, in_story_mode, in_replay_mode, replay_entry_unlocked}`, `ManagerWorld::map_has_lens_flare` (the auto-spawn's rules, see `actors_framework_autospawn_snapshot.md`).
- The adapter's pool (`store_pool`) keeps the link bytes of a slot that is in use: the original's record overlaps the link of its slot (the record's first float, the timer, is written over it), the port keeps the link beside the record, where nothing reads it. This is an adapter rule, not a port change.

### Test cases the oracle test builds itself (`tests/actors_framework_spawn_respawn.rs`)

- the respawn pool's free chain (`build_pool`): a chain of 1 to 12 distinct slots in random order, so that a take never grows the pool and the chain has no circle; the actor's record id names a slot that is not on the chain (a record written for a slot on the chain would break the chain: unreachable, the ids come from the pool's own allocation);
- the queue's count is kept inside the block for the pushes (`keep_count_inside`).

### Findings

- **\[A\]** The kind registry's answer is fixed per entry (the getter, or NULL in `spawn_without_kind`); the id is compared as the stub's argument, the choice of the getter by the id is the registry's own specification's (`registry.toml`).
- **\[A\]** The harness leaves nested objects of an input layout (`points_to`) zero and gives only the direct input objects their specials. The entries therefore take the marker, the prop and the vector as inputs of their own (`begin_vanish`, `spawn_at_actor`), and the test links them. `spawn_on_path` has two more entries (`spawn_on_path_index_0`, `spawn_on_path_index_minus_1`) with the splines' answer fixed at 0 and -1 (the boundary of the follower test).
- **\[G, latent\]** `chbaddiesetup_entrypoint_0` to `_6`: the queue's room test is for a count of exactly 22 (`func_80800000_chbaddiesetup`), so a count above 22 has room and the push writes beside the block. No code makes such a count. The port panics ("a deferred call is queued inside the block"). DEVIATIONS row in the fragment `deviations.md`; glitch candidate.
- **\[D\]** `func_80107200`: the C's order of the stores (the yaw before the state and the timer) is not the machine code's (the scheduler moves the two stores before the conversion). Only visible at a stop of the console.
- **\[A\]** The respawn state machine's functions that start an animation, a sound or a marker move (`announce_state`, `restore_home`, `begin_wait`, `begin_return`, `set_respawn_state`) are not compared in this step (see below).
- **\[A\]** An actor whose record id names a slot on the free chain (the original would break the chain) is not compared; unreachable.
- **\[A\]** `spawn_on_path`'s follower is the object the stub `func_8010556C` hands out; the port's `set_follower_path` (the adapter's) writes the index into the ten bits at +2 and the parameter at +0xC, as the original does.

### Not compared in this step (K1's functions without an oracle entry)

| Original | Rust | Why |
|---|---|---|
| `func_801073AC` | `announce_state` | calls `func_80102424` (`play_animation`: the animation stack, the controller pool and the asset cache) and `func_8010108C` |
| `func_8010754C` | `restore_home` | calls `func_80103014` (`sync_marker_rotation` and `markers::place`: the marker's move through the cube grid) |
| `func_80107448` | `begin_wait` | calls `restore_home`, the floor and the level |
| `func_801075E4` | `begin_return` | calls `restore_home`, the fade and the sound one-shot |
| `func_80107070` | `set_respawn_state` | calls all of the above |

These five need the animation, sound and cube-grid worlds in the adapter, which this step did not build (a stop at these functions, not a runner fault: no runner feature is missing, the adapter's world would need the stubs of the cube grid and of the animation controller). They keep K1's code and unit tests; their callee `begin_vanish` and the setters are compared. The plan's rest (the updates, the burst) is later. **Closed by step K1-c3b below.**

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| X1 (the order of `record_home`'s stores) | state and timer before the yaw's conversion | the machine code's order | the oracle (NaN yaw) |
| C10 (`func_80108658` calls `func_8010381C` through the ported `release_resources`) | the bridge method `PendingFramework::release_resources` | the ported function's bound is the whole `ResourceWorld`; the bridge switch is the coordinator's | `spawn.rs` |
| §9 "the lookup `kind_of`" as `registry` call | the lookup `_gemarkersDll_entrypoint_0` is a stub returning the address of the getter callback (`value = 2164258816`, the first callback of the file) | the registry's own specification compares the lookup; a state global of a further overlay cannot be relocated by the overlay sweep (`i20_further_overlays`), so the real table cannot be a state word | `spawn_respawn.toml`, the gate's first red run |

### C lookups

| Function | Kind | What the C or the machine code showed that the plan did not say |
|---|---|---|
| `func_80107200` | mismatch | the order of the stores (above), from the machine code |
| `func_80107320` | plan unclear | returns the record's address, not the slot; the slot is stored into the actor's id bits |
| `chbaddiesetup_entrypoint_0` to `_5` | plan unclear | `_0` writes only the hook and the count (0); every push writes the words it is given, the count and the hook at `count * 0x20` |
| `chbaddiesetup_entrypoint_8` | plan unclear | the hook receives `(id, x, y, z)`; the position is built in its frame, the yaw is 0 |
| `func_80108944` | plan unclear | the second argument is the source; the order of the tint calls (`subaddiefade_9`, then `_11`) |

Gate and oracle runs: see the final answer.

## Step K1-c3b (wave 4a): the oracle entries of the five respawn state-machine functions

K1-c3b compares the five functions K1-c3 left open: `func_801073AC` (`announce_state`), `func_8010754C` (`restore_home`), `func_80107448` (`begin_wait`), `func_801075E4` (`begin_return`) and `func_80107070` (`set_respawn_state`). **0 mismatches in 1000 cases per entry; no change to the port's behaviour.** The mutation check over the five functions (117 mutants, tickets `w6-0009`, `w6-0010` and `w6-0011`): 113 caught, 4 equivalent or invisible to the oracle (below).

**Files.** New specification `spawn_respawn_state.toml` (generated by a script of the worker, hand-readable; the layouts and the stubs are commented). It has **no primary overlay** (`overlay`), only `overlays = ["subaddiefade", "subaddieaudioquick"]`: the entries run both overlays for real, and a file with two overlays it needs cannot have one as its primary; a file without a primary overlay is outside the overlay sweep (`i20_further_overlays` collects by `overlay`; `manager.toml` has the same form). `callees = "tu"` (the TU `core2/1EE06E0.c` runs for real). Adapter module `actors_framework_spawn_respawn_state.rs` (exposes `SPEC` and `candidate`, which is the spawn_respawn adapter's) and oracle test `tests/actors_framework_spawn_respawn_state.rs` (filter `SPAWN_RESPAWN_STATE_ONLY`). The stand-ins live in the adapter's world (`TestWorld`): the animation world (`AnimationWorld`, `AnimationEvaluator`, `PoseBuffers`), the sound world (`SoundWorld`), the trigger world, the cube grid (`SpatialWorld`'s `cube_id`, `cube_by_id`, `cube_id_at`; `PendingFramework`'s `new_cube_prop`, `remove_cube_prop`, props by object), the random stream of the grid's new props, the level, the floor pool and the kind descriptor's animation table, shadow scale, flags and message hook. No shared test world of another plan was changed; the main adapter got the new fields and the arm, and `Slots`, `read_record`, `write_record`, `tables_of` and three `TestWorld` fields became `pub(crate)`.

**What runs for real, what is a stub** (both sides): real are the TU's functions, the animation start (`func_80102424` and its callees), `send_message` (`func_8010108C`, `func_80081D34`), the marker's move (`func_80103014`, `func_800EC124` and the marker functions below it), the damage setters (`func_8010A570`, `func_8010A624`), the floor record's lookup (`func_80104580`), `func_80107A80`, and the two overlays (`subaddiefade:*`, `subaddieaudioquick:*`). Stubs: the kind's getter, its message hook (a callback, I19), the cube grid (`func_800BD97C`, `func_800BDB9C`, `func_800BD948`, `func_800E9AC0`, `func_800E99E0`, `func_800CDFD0`) and the sound library (`func_800C4350`, `func_800C3418`, `func_800C32C4`, `func_800C3BDC`). The scripts the sound stubs get are addresses: the overlay's one-shot defaults (`D_808001D0_subaddieaudioquick`) and the two respawn sounds (`D_801244F0`, `D_801244FC`); the port's `SoundScriptRef` numbers 2, 100 and 101 stand for them.

| Original | Rust | Cases and traps | Mismatches |
|---|---|---|---|
| `func_801073AC` | `announce_state` | state 0 to 4; the kind's animation table present (4 entries) and NULL; the respawn entry's animation index 0 to 3; the actor accepts messages (behaviour bit 28) or not; the hook's answer random; the kind state (territory bits 15..10) set by the animation start | none |
| `func_8010754C` | `restore_home` | home position, territory (group and volume words at their widths), yaw (full `i16`); the marker's cube kept (the stub answers the marker's cube: half of the cases) or changed (new prop from the grid, the random stream, the old prop removed); the packed rotation and the touch-triggers bit; **trap** pitch or roll NaN (stop inside the marker's rotation wrap, after the position, territory and yaw stores) | none |
| `func_80107448` | `begin_wait` | the option `KEEPS_PRESENCE` of state 3 set and clear (random options 0 to 7); every flag word random (lifecycle, territory, behaviour, presentation, activity); the floor handle 0 to 8 with the valid byte set and clear; the level 0 to 255 with 14 to 27 special (the timer); the record random; the marker's collidable bit and the prop's solid bit random; the trap of `restore_home` | none |
| `func_801075E4` | `begin_return` | options of states 3 and 4 in all combinations; the kind's shadow scale 0.0, -0.0, positive; the kind's second flag word with bits 4, 8 and 0x1000 in all combinations (and all ones); the actor's flag words random; the sound's position pointer is compared by its values (the position after the restore); the trap of `restore_home` | none |
| `func_80107070` | `set_respawn_state` | the state -1 to 5 each (a third of the cases with the record already in the state, and always where the state has no table entry: the early return); the record id 0 (no record: false) and 1 to 12 (a slot off the free chain, the chain of 1 to 8 slots in random order); every transition from every record state; the record's home, territory, yaw and cursor random; the sounds of state 1 and of the return; the `STAYS_ACTIVE` option in each arm | none |

**Findings.**

- **\[A\]** The animation start reached from `announce_state` is compared without a controller: every actor of the entries has the animation handle 0 and the kind's table entries have no animation asset, so `func_80102424` reaches the table, the kind state and `release_animation` of an actor without a controller, not the controller pool. The controller's path (`acquire_animation`, the flags cascade) is `play_animation`'s own and nobody compares it yet (`func_80102424` has no oracle entry; it is not in this unit's list). The respawn entry's animation index lies inside the kind's table (the port panics beyond it, the original reads beside the block: not comparable).
- **\[A\]** A state outside 0 to 4 where the table is read (`announce_state` with 5 or -1, `set_respawn_state` with a record not yet in that state) reads beside the table in the original; the port panics. `set_respawn_state` draws -1 and 5 only with the record already in that state (the early return, compared); the panic itself is a unit test of K1 (`respawn_entry`).
- **\[A\]** The order of the last two steps of `set_respawn_state` (the announcement, then the record's state, as the machine code does) is invisible to the oracle: the kind's message hook is a stub that reads no record. A real hook can read the state (`in_cycle`, `is_returning`); no unit test of the order was written (it needs a world with every trait of the state machine). Mutant `sr-order`, judged by the machine code.
- **\[A\]** A kind's shadow scale is a ROM float: the entries draw it in `[-100, 100]` (and 0.0, -0.0). A signalling NaN there stops the console at the compare in `begin_return` (the first run with random bits found one: `c.eq.s` raises the invalid-operation exception) where the port goes on; unreachable (the value is ROM data).
- **\[A\]** `b10` is off for the four entries that reach the marker's rotation wrap, with the reason of `markers.toml`'s `place`: an angle just above the smallest normal float diverges there (the port's truncation panics, the console flushes to zero and goes on), latent because an actor's rotation fields are wrapped angles. Reason in the specification.
- **\[A\]** The two stub-created props of the cube grid and the one input prop are compared as objects; the marker's other fields (handlers, model, ...) are not read by these functions and are not declared.
- Harness: an undeclared byte of a layout is 0 in the cases, and a decoded case has as many random bytes as the test gives (the first oracle run, with 512 bytes and undeclared actor flag words, passed with 0 mismatches and **33 surviving mutants**: every flag word was 0 and the state objects used up the bytes of the later inputs). The entries now declare the flag words (`range = "any"`) and the test gives 8192 bytes per case; the mutation check found it, not the oracle.

**Mismatches found and fixed: none.** The machine code of the five functions (read with `mips-linux-gnu-objdump` from `oracle_build/us`) was compared with K1's code once more: the order of the calls and the stores, the two bit positions of `begin_return`'s kind flags (second word, bits 4, 8, 0x1000) and the order of the getter calls (`begin_return` asks the kind first, then the option tests ask it again) agree.

### Changes to K1's and K1-c3's code, and why

- `respawn.rs`: `announce_state`, `restore_home`, `begin_wait`, `begin_return` are `pub` (the plan has them private; the adapter lives in another crate; `begin_vanish` was made `pub` by K1-c3 the same way) and the module doc says that the five are compared. No change of behaviour.
- The spawn_respawn adapter (runner repository): the world got the fields and trait impls listed above; `cube_id`, `cube_by_id`, `cube_id_at`, `new_cube_prop`, `remove_cube_prop`, `cube_prop`, `cube_prop_mut`, `rng_mut` and `current_level` were `unreachable!` stubs and are now the stand-ins. The other entries do not call them.

### Mutation check

- Ticket `w6-0009` (117 mutants over the five functions: the animation index, the message and its argument, the order of the calls, every mask, shift and offset of the territory restore, every flag clear and set of the wait and the return, every option test and its state, the timer, the health, the filter bit, the sounds and their position, every arm of the state machine and its stays-active test, the early return, the store and the result): 84 caught, 33 survived. The survivors came from the weak spec (flag words 0, see the harness finding); with the declared flag words:
- Ticket `w6-0010` (the 33 again, `--only`): 28 caught, 4 expected-equivalent, 1 equivalent-caught (`bw-order`, which is caught in the stop cases of `restore_home`: the home first would skip the floor invalidation when the marker's rotation wrap stops; its `expect` was removed).
- Ticket `w6-0011` (`--only` the five judged ones, on the final tree: the last result, so that it is not stale): see the line at the end of this section.
- **Equivalent:** `rh-vol-mask` (volume masked with 0x7F instead of 0x3F: the territory volume is stored in six bits), `rh-grp-mask2` (group masked with 0xFF instead of 0x7F: stored in seven bits), `bw-order2` (the collision and the prop flag after the floor invalidation: independent steps with no stub between).
- **Not visible to the oracle:** `sr-order` (see the findings).
- The 84 caught in `w6-0009` were caught by the weaker spec and are not re-run (the stronger spec only adds inputs). `build-error` 0, `not-applied` 0.
- Result of `w6-0011`: `workers/w6/mut/w6-0011/result.md` (4 expected-equivalent, 1 caught; `source hash of the result = source hash of the final tree: yes`).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F36 to F39 (private helpers) | `announce_state`, `restore_home`, `begin_wait`, `begin_return` are `pub` | the oracle's adapter is in the runner's crate | `respawn.rs` |

### C lookups

| Function | Kind | What the C or the machine code showed that the plan did not say |
|---|---|---|
| `func_80107070`, `func_80107448`, `func_801075E4`, `func_8010754C`, `func_801073AC` | machine code, confirmation | nothing new: the plan's rows C28 to C34a and K1's code agree with the code (order of the calls and stores; `func_80103014` passes the position, the marker and the rotation to `func_800EC124` in that order) |
| `func_80102424`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`, `func_80104328` | stand-in design | without a controller (handle 0) the original reaches no pool: `func_80104248` returns 0 for the handle 0 and `func_801042D8` does nothing; with a table entry that has an asset it acquires a controller from the pool (not compared here) |
| `subaddieaudioquick_entrypoint_1`, `_2` | stand-in design | the first script of a one-shot is the overlay's own data (`D_808001D0_subaddieaudioquick`), the second the caller's; the listener mode and the reverb stubs are `func_800C3418` and `func_800C32C4` |

Gate and oracle runs: 2 mutation jobs; about 16 runs of the unit's oracle test until green (the first full run was green with the weak spec; the strong spec found the signalling-NaN case and the B-10 divergence, the third change was the byte count); gate scripts run twice; the whole runner suite once (see the final answer).


## Step spawn_a (wave 4a): the rest of `core2/1EE1510.c`

Worker w5, branch `port/w4a-rest-spawn-a`. The 14 functions of the TU that were not on main: with them all 22 functions of `core2/1EE1510.c` are ported. **0 mismatches** in every entry (1000 cases each). Files:

- `crates/bt-game-core/src/actors/framework/spawn.rs` (the functions, the module doc and 20 unit tests more);
- specifications: `spawn_respawn.toml` (extended), `spawn_respawn_path.toml` (extended), and two new files: `spawn_respawn_defer.toml` and `spawn_respawn_construct.toml`;
- runner: adapter `actors_framework_spawn_respawn.rs` (extended), new adapters `actors_framework_spawn_respawn_defer.rs` and `actors_framework_spawn_respawn_construct.rs` (they expose `SPEC` and `candidate` and use the main adapter's world), oracle tests `actors_framework_spawn_respawn{,_path,_defer,_construct}.rs`, and the state adapter's `animation_tables_of` (a table of any size) and `message_hook` (an actor in a vector);
- fragments in `integration/`: `mapping.toml`, `deviations.md`, `decomp_notes.md`, `lib_rs.txt` (two new `pub mod` lines, both adapters with `SPEC` and `candidate`, so both get a fuzz registry entry; no helpers). No `deferred.toml` and no `types.toml` (no deferred entry names these functions; the plan's types are in the catalogue already, and no type is new).

### The functions

| Original | Rust | Entry (file) | Cases and traps | Mismatches |
|---|---|---|---|---|
| `func_80107C20` | `spawn::actor_handlers` | `actor_handlers` (main) | the result is the address of `D_80124580`, which the adapter compares with `HandlersRef::ACTOR` | none |
| `func_80107C2C` | `spawn::construct_actor`, `construct_from_argument` (the kind's spawn-hook form; the placement is the node's index plus one) | `construct_actor`, `construct_actor_without_node`, `construct_actor_model_type_7`, `construct_from_argument` (construct) | per entry: a random descriptor (marker kind, actor id, model 0xFFFF or any, state with the six-bit wrap, radius, shadow scale 0.0, -0.0, positive and negative, both kind flag words random with all single bits and all-ones as specials, local data sizes 0 to 64, handlers and message hook NULL or a getter, table of animations, respawn table or none), 0 to 3 actors there before, a node or none (all of `links`), the model asset type 7 or not (the stub answers 7 in one entry), the marker pool's bitmap and running number random, the respawn pool's free chain, the map's zone and territory stubs random; the callees run for real on both sides (the array push, the local data, the marker with its cube grid stubs, the kind-flag test, the target class, the lighting, the animation start, the respawn record, the floor probe up to its map query, the territory and zone overlays) | none |
| `func_80108528` | alias of `spawn::spawn_at_point` | `spawn_at_point_with_reference` (main) | as `spawn_at_point` and the caller's actor reference as in `spawn_at_actor` (**trap** `float_to_int`) | none |
| `func_8010856C` | `spawn::spawn_pitched` | `spawn_pitched` (path) | the position (specials 0.9, 32767.5, 2147483520.0, 3e9) and the yaw (NaN, 3e9) as the **traps**; the placement chain and the path of `spawn_on_path` for real; the pitch into the new actor | none |
| `func_801085CC` | `spawn::spawn_at_short` | `spawn_at_short` (main) | the 16-bit components at the ends | none |
| `func_80108618` | `spawn::delete_if_flag` | `delete_if_flag` (main) | the flag 0 to 65535, the test a stub (true and false); the mark runs for real (`func_800FFAB0`: the counter `D_80135A50`, the lifecycle, behaviour and presentation words) | none |
| `func_801088A8` | `spawn::reset_lighting_options` | `reset_lighting_options`, `reset_lighting_options_without_node` (main) | the map's light state a stub (0 or not), then `func_80108658` for real as in its own entries | none |
| `func_80108A30` | `spawn::defer_spawn` | `defer_spawn` (defer) | the position and the yaw as words of floats (specials 0, -0.0, -1, NaN, 0.9, 2^31), the id 0 to 4095, the value; the push is a stub (six words and the hook's address) | none |
| `func_80108A8C` | `spawn::spawn_deferred` | `spawn_deferred` (main) | the six words as the bits of floats (the same specials), the yaw's truncation **trap** before the position's; the new actor is an object whose yaw and behaviour word are compared | none |
| `func_80108B04`, `func_80108BD4` | `spawn::defer_message`, `defer_alternate_message` | one entry each (defer) | the stamp of the marker 0 to 7 and the high values; the push is a stub (three words) | none |
| `func_80108B44`, `func_80108B8C` | `spawn::deliver_message`, `deliver_alternate_message` | one entry each (main) | one to three actors, each with a marker; the hook's marker is an actor's in three quarters of the cases, its number the marker's in half of them; the marker's has-actor bit and index random (also past the array); the actors' behaviour word random (bit 28 lets the message through to the kind's hook, a stub); `func_801069A4` and `func_8010114C` run for real | none |
| `func_80108C14` | `spawn::delete_flagged_kinds` | `delete_flagged_kinds` (main) | 0 to 3 actors of two kinds (two getters), the removal flag a halfword (0 for none), the flag test a stub; the mark runs for real; the overlay unload `func_800819B4` is a stub that the adapter logs after each mark | none |

The first oracle runs of the new entries found only faults of the adapters and specifications (listed under "Mismatches found"); every function of the port was green at once.

### Mismatches found

None in the port. Faults on the way, all of the specification or the adapter, none of the port: an undeclared pointer field of a layout is not relocated (the vector's pointers and the markers' pointers must be `ptr` fields); undeclared bytes of an input layout are random (the actor's link and kind, the marker's getter of handlers); the candidate needs the build for `address_of` (the test calls `run_candidate_with`); a stub of an overlay that the file loads runs the overlay's code (the three functions that push onto the queue moved to a file without the overlay `chbaddiesetup`); the animation start through a message reads the reply register by `func_80101080` (allowed).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F1 (`actor_handlers() -> HandlersTable`) | returns `HandlersRef`, the registry place `HandlersRef::ACTOR` | step R-D declared `HandlersRef::ACTOR` and not a `HandlersTable`; the marker holds the place (O14) | `markers.rs`, R-D's report |
| F7 (`func_80108528` merged into `spawn_at_point`) | none: the alias is on `spawn_at_point`; an entry of its own (`spawn_at_point_with_reference`) compares the original's re-read of the caller's actor | plan | the oracle |
| F19, F20 (names, word conversions) | none | | |
| §6.2 (the option table) | the table has 7 rows (the bits without a named view); every other flag uses its view's setter inline, in the C's order | the views of the flags words that K0-D and R-D declared (`flags.rs`) are more than the plan's list: `set_fades_with_distance`, `set_keeps_environment_zone`, `set_shadow_stays_put` are named there | `flags.rs` |
| §6.2 step 7 (`assign_target_class`, `apply_kind_options`, `create_actor_marker`, `init_actor_fields`) | private functions of `spawn.rs` as the plan names them; `apply_kind_options` and `init_actor_fields` have no generic world | plan (preferred names) | |
| F18 `spawn_deferred` takes `&[u32]` of six words | and panics for a wider actor id than 16 bits | O5: the plan's `ActorId` has 16 bits, never narrow silently (DEVIATIONS row, narrowed domain) | unit test |
| F20 `deliver_message` | a word 0 (no marker) panics | the original reads through NULL (DEVIATIONS row, glitch candidate) | unit test |
| F9 `spawn_pitched` | panics when the spawn makes no actor | plan: the original stores through NULL (DEVIATIONS row, glitch candidate) | unit test |
| §9 adapter ("the hook as `func_80108A8C`") | `hook_of` of the main adapter maps the hooks' names to the real functions `spawn_deferred`, `deliver_message`, `deliver_alternate_message` (they were stand-ins) | the hooks are ported now | `actors_framework_spawn_respawn.rs` |
| §5.4 `construct_actor` bounds | `W: ResourceWorld + SpatialWorld + SceneWorld`, `spawn_pitched`: `ActorWorld + PathWorld + SpatialWorld`; no new world trait | the calls the constructor makes (R-D declared every method) | `cargo check` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80107C2C` | unverifiable-style (27 flag-to-bit copies; the oracle compares them, but the C is the only source for the bit positions) | The order of the stores and calls (the table's order, which the oracle cannot see where no call lies between the stores); the bit names `bit_N` of the C's byte unions count from the least significant bit of the byte (`bit_7` is 0x80), so byte +0x71 `bit_5` is territory bit 21; the model's type is compared with 7 only for a model other than 0xFFFF; the handlers word of the marker is the kind's own getter or the address of `func_80107C20`; the collision filter is the constant 0x4A0021 and the health bytes 0x63, the tint 255 and the alpha 255 (`func_800F31FC` with four 0xFF) |
| `func_80108A8C`, `func_80108A30` | plan unclear | K&R definition with six `int` parameters; `func_80108A30` takes `s32 *pos` and passes three words and the yaw's bits (decomp note) |
| `func_80108B04`, `func_80108B44` | plan unclear | the first parameter is the actor (its first word the marker); the hooks' first parameter is the marker; the number is the marker's halfword at +0x12 over two |
| `func_80108C14` | plan unclear | the despawn ends with `func_800819B4` of the actor's getter (the overlay unload), which the port does not do (R-3.6): the oracle logs the call from the adapter |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `spawn_pitched`: the spawn makes no actor | `a pitched spawn makes an actor` | `deviations.md`, row 1 |
| `deliver_message`, `deliver_alternate_message`: the first word names no marker | `a deferred message names a marker` | row 2 |
| `spawn_deferred`: an actor id of more than 16 bits (narrowed domain) | `a deferred spawn's actor id fits 16 bits` | row 3 |
| `spawn_deferred`, `deliver_*`: fewer words than the hook reads | `a deferred spawn has six words, not N`, `a deferred message has three words, not N` | none (the queue stores a call's words as pushed; no code of the game passes fewer) |
| `defer_message`, `defer_alternate_message`: an actor without a marker | `an actor that is sent a deferred message has a marker` | none (every actor has a marker from its constructor) |

### Bridge

None of the 14 functions replaces a `PendingFramework` method. `PendingFramework::{init_respawns, free_respawns, init_respawn_delay, update_respawn}` stay with the steps of the plan's other rows.

### Assumptions \[A\]

- **\[A\]** The caller's marker names the caller's actor (`func_80108528`, as `func_801084B0`): the original's re-read of the actor pointer is a no-op for the port's index.
- **\[A\]** The floor probe in the constructor's entries finds no floor (the map query's stub answers NULL): the probe's work after a hit is compared in `rotation_flags_floor_probe.toml`; the constructor's two flags (0x40000000, 0x10) reach it through the query's arguments (the collision filter 0x4A0021 included).
- **\[A\]** The kind's animation table has no assets in the entries (no controller), as in `spawn_respawn_state.toml`; the table has 64 entries (the kind state is six bits) and the animation start reaches it for every state 0 to 63.
- **\[A\]** The constructor's stores of zero into the new actor (draw mode, the local block's last word, the territory word's bits that are 0) are not seen by the oracle (the push zeroes the actor).
- **\[A\]** The original's local data blocks come from the handle table, which the entries stub (every new block gets the handle 3 and is 64 bytes); the blocks' sizes up to 64 are compared, larger ones are not.
- **\[A\]** The marker pool has a free slot (a full pool is a panic in `markers::create`, K0's row).

### Changes to code on main, and why

- `deferred.rs`, `respawn.rs`, `markers.rs`, `flags.rs`, `world.rs`, `kind.rs`: none.
- `spawn.rs`: `spawn_at_point` carries a second alias; the new functions.
- Runner: the state adapter's `animation_tables_of` takes the table's size from its object (four entries stay four); `message_hook` asks the world for the actor's reference (`actor_pointer`), which is the vector's element in the new entries and the object's start in the old ones. No change to behaviour of the old entries (all four old oracle tests, 0 mismatches).

### Mutation check

Job file `scripts/mutants.toml` (generator `scripts/gen_mutants.py`): 167 mutants of `spawn.rs` (constants, comparisons, stores, orders and wiring of the 14 functions; per function, the entries of its target; the constructor's by `construct`, with the unit tests `spawn-unit` behind every oracle target).

**Round 1, ticket w5-0001** (167 mutants, source hash of the submit before the predecessor's last tidying): 153 caught, 2 caught-unit, 2 equivalent-caught, 10 survived.

**Survivors of round 1 and what closed them** (all gaps of the specification, none of the port):

| Mutants | Why they survived | Closed by |
|---|---|---|
| `o-row0-flag` to `o-row6-flag` (an extra bit in a row's kind flag of the option table), `t-class3` (target class 3 became 5) | the flag words of the descriptor were random with few single bits as specials, so the bit `0x1000000` alone, or `0x400000` alone, came in about 2 per cent of the cases | `spawn_respawn_construct.toml`: every single bit 0 to 30 of both flag words is a special value now |
| `r-alt` (the lit-alternative bit is not cleared) | with a light state of 0 nothing else clears the bit, and the actor's behaviour word had no special with bit 25 | `spawn_respawn.toml`, layout `LightActor`: the behaviour word's specials `0x2000000`, `0x2000040`, `0x12000000`, `0x12000040` |
| `c-probe-swap` (the constructor's two probe flags swapped) | the entries' map query finds no floor (\[A\] below), so the probe's two flags are only tested as a pair | a unit test of the new private `floor_probe_options` (the call's two flags moved into it, no change of behaviour) |

**Round 2, ticket w5-0002** (`--only` the 122 mutants of the construct, option-table, target-class and reset groups and `sd-wide`, on the tree after the predecessor's tidying of the construct adapter, its unit test and my changes): **117 caught, 5 caught-unit, 0 survived, 0 build-error, 0 not-applied.** The other 45 mutants (the deferred-queue, delivery, flagged-kinds, point, pitched, handlers and short groups) are unaffected by those changes and keep their round 1 verdict `caught`.

**The caught-unit mutants** (a unit test sees them and the oracle cannot, or the oracle must not):

| Mutant | Verdict | Class |
|---|---|---|
| `c-local-range`, `c-draw-mode` | caught-unit | the oracle cannot see: the new actor's local block and behaviour word are zero from the push, so a larger clear of zeros or a smaller clear of a zero word changes nothing (\[A\]); the unit test `a_new_actor_is_filled_from_the_descriptor` fills them first. They had `expect = "equivalent"` in round 1 and the flag was removed: they are not equivalent, only invisible to the oracle |
| `c-visible` | caught-unit | in `construct_actor` an equivalent mutant: `set_visible(true)` in `init_actor_fields` is overwritten by the later `set_visible(!flags.has(0x80000200))` before anything reads it; the port keeps the store because the original stores it in that order; the unit test of `init_actor_fields` sees it alone |
| `c-probe-swap` | caught-unit | the oracle's map query finds no floor (\[A\]), so which flag asks for the tint and which for the snap is seen only by the unit test `the_floor_probe_of_a_new_actor_follows_two_kind_flags` (`rotation_flags_floor_probe.toml` compares the probe itself with a hit) |
| `sd-wide` | caught-unit | the narrowed domain (an actor id of more than 16 bits is a panic): the oracle never passes one (O5), the unit test `a_deferred_spawn_with_a_wide_actor_id_is_a_panic` sees it |

Survivors in the final tree: none. `caught` includes the `caught-panic`s and `timeout`s (none of either).

**Round 3, ticket w5-0003** (the final job, `--only` the 11 mutants of the survivors, the gaps closed and the caught-unit mutants: `o-row0-flag`, `o-row6-flag`, `t-class3`, `r-alt`, `c-probe-tint`, `c-probe-snap`, `c-probe-swap`, `c-visible`, `c-local-range`, `c-draw-mode`, `sd-wide`), submitted after the report and the gate on the final tree (`cargo fmt` had reformatted the new helper after round 2). Its verdicts are the ones of the tables above: see `workers/w5/mut/w5-0003/result.md`.

- Final ticket: **w5-0003**, `workers/w5/mut/w5-0003/result.md`.
- source hash of the result = source hash of the final tree: yes (checked with `mut.sh result w5-0003` after the submit; the tree is not touched after it)

### Gate (follow-up)

Run once on the final tree (the unit tests, the helper and the specifications as above); one `cargo fmt` pass was needed for the new helper.

| Command | Result |
|---|---|
| `cargo fmt --check` (port) | pass |
| `cargo clippy --all-targets -- -D warnings` (port) | pass |
| `cargo test` (port; `spawn::` 42 unit tests: 21 + 21) | pass |
| `cargo doc --no-deps -p bt_game_core` with `-D warnings` | pass |
| `check_mapping.py tree`, `coverage`; `lint_port.py` (304 files, 0 findings) | pass |
| `spec_skeleton.py --check spawn_respawn*.toml` (6 files, 0 TODO) | pass |
| runner `cargo fmt --check`; `cargo clippy --release --all-targets -- -D warnings` | pass |
| the six oracle tests `spawn_respawn`, `_path`, `_defer`, `_construct`, `_fade`, `_state` | pass, 0 mismatches in every entry |
| `gate_full.sh 5 --no-stamp` | GREEN (137 executables, 394 passed, 235 s) |

Runs needed: 1 oracle run of the construct and of the reset entries after the specification changes (0 mismatches at once), 1 port gate with one fmt fix, 1 full gate (green at the first run).


## Step spawn_b (wave 4a): the rest of `core2/1E7F4D0.c` and `ch/bad/diesetup.c`

Worker w3, branch `port/w4a-rest-spawn-b`. Files: `deferred.rs` (the queue's allocation, the flush, the by-value spawn wrappers, 8 unit tests), `population.rs` (the lifecycle functions, 1 unit test); specifications `spawn_respawn.toml` (extended: pushes 1, 2, 3, 6 and wrappers 7, 9, 10) and the new `spawn_respawn_population.toml`; runner: adapter `actors_framework_spawn_respawn_population.rs` and its test, `actors_framework_spawn_respawn.rs` (new arms, the physics world's two methods). Fragment: `lib_rs.txt` (one new `pub mod`, adapter with `SPEC` and `candidate`), `mapping.toml`, `deviations.md`.

`ch/bad/dieDll.c` (4 functions) is in no porter's list; the plan merges them into the lifecycle functions (F47, F50, F52, F58) and the lifecycle functions call them, so they are ported here (`init_population`, `start_population`, `free_population`, `flush_deferred`).

### The functions

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `chbaddiesetup_entrypoint_1`, `_2`, `_3`, `_6` | `DeferredCalls::push` (aliases) | 1000 each; the hook one of three, words with specials, count 0..255 around 22 | 0 |
| `chbaddiesetup_entrypoint_7` | `spawn_here` | 1000; the position's float_to_int traps (3e9, 2147483520.0), ids with and without kind | 0 |
| `chbaddiesetup_entrypoint_9`, `_10` | `spawn_bounced`, `spawn_bouncing` | 1000 each; the call order of `_chbounce_entrypoint_2` and `_6`, the angle with NaN/subnormal specials | 0 |
| `func_800A5BE0` (+ `chbaddieDll_entrypoint_0` real) | `init_population` | 1000 | 0 |
| `func_800A5C04` | `DeferredCalls::allocate` | 1000 (served heap: 0x2C0 zero bytes, pointer replaced) | 0 |
| `func_800A5CF0` | `Population::set_spawn_after_load` | 1000 (0x100, 0x1FF, -1 as specials) | 0 |
| `chbaddieDll_entrypoint_3` | `flush_deferred` | 1000; 22 calls, hooks as callbacks `hook.n0..n6`, counts 0..6 and skipped counts 7, -1, MAX, MIN | 0 |
| `func_800A5C28`, `chbaddieDll_entrypoint_1` | `start_map`, `start_population` | **not compared** | n/a |
| `func_800A5C94` | `spawn_after_load` | **not compared** | n/a |
| `func_800A5CC4`, `chbaddieDll_entrypoint_2` | `end_map`, `free_population` | **not compared** | n/a |
| `func_800A5D1C` | `end_frame` | **not compared** | n/a |
| `func_800A5D6C` | dropped (defragmentation, §6.6, D-20) | n/a | n/a |

### Not compared, and why (open item for a follow-up porter)

`start_population`, `start_map`, `end_map`, `free_population`, `spawn_after_load` and `end_frame` call ported manager functions directly (`manager::init`, `free`, `settle_actors`, `remove_marked`, `refresh_player_sense`) and `spawn_system_actors`. Run for real on the original side (as the plan's §9 says) they need the manager's pools in the spawn_respawn adapter world (the animation pool, floor pool, pose cache, shared slots, the vector's block: the state words and layouts of `manager.toml`'s `init`/`free` entries, about 15 state words), the player world (`PlayerWorld` is not implemented in the spawn_respawn `TestWorld`), and the `SpatialWorld`, `PendingFramework`, `PathWorld`, `MeshFxWorld`, `SessionWorld`, `CollectiblesWorld`, `ManagerWorld`, `PlayerWorld` methods that are `unreachable!` there today (zone bounds, cube zones, collectibles, taxi pack, map restore, population_suppressed, the init/free of floors, paths, mesh effects, respawns). The ports compile with the bounds that follow from their callees and the orchestration follows the C order read in this step (C lookups below); they have no oracle entry and only `Population` has a unit test. The suggested follow-up: one spec file with `overlay = "chbaddieDll"`, `overlays = ["suautobaddies"]` (the pushes of the auto-spawn are logged stubs, as in `autospawn_snapshot.toml`), the manager's `init`/`free` allow lists and states, and `pending_deletes` in -3..0 so that `remove_marked` is trivial.

### Deviations from the plan

| Plan id | What was done | Why | Evidence |
|---|---|---|---|
| F57 (`func_800A5D6C` dropped) | as planned; no Rust item | defragmentation | module doc of `population.rs` |
| F47, F50, F52, F58 | ported although `ch/bad/dieDll.c` is not in the brief's function list | the lifecycle functions need them | |
| F61, F63, F64 | `spawn_here`, `spawn_bounced`, `spawn_bouncing` in `deferred.rs` (plan §6.1) | | |
| F58 `flush_deferred` | skips a call whose count is outside 0..=6, panics for a call without hook or a queue without block | the original's `default: break` and its NULL calls | unit tests |

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_800A5BE0`, `chbaddieDll_entrypoint_0` | plan unclear | the overlay's init writes the bytes at +4 and +5 of the block's address: the count and `D_80127115` (1) |
| `func_800A5D1C` | plan unclear | the test is the count `D_80127114`, not the block |
| `chbaddieDll_entrypoint_1`, `_2` | plan unclear | order: count 0, zone bounds, cube zones, manager init, then (not suppressed) placed actors, auto-spawn; the free: manager free, zone bounds, `heap_free`, pointer 0, count 0 |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `flush_deferred`: a call to run without hook | `a queued call has a hook` | `deviations.md` row 1 |
| `flush_deferred`: count above 0 without a block | `a queue that is flushed has its block` | row 1 |

### Bridge

None of the functions replaces a `PendingFramework` method.

### Assumptions \[A\]

- **\[A\]** `heap_free(NULL)` in `chbaddieDll_entrypoint_2` is not modelled (the block exists at the map's end).
- **\[A\]** The words of a call a push did not write are the old bytes: compared for the pushes; the flush reads only the count's words.

### Changes to code on main, and why

`deferred.rs`: new functions, aliases on `push`. `population.rs`: the functions; `Population::set_spawn_after_load`, `spawns_after_load`. Runner: `queue_of` is `pub(crate)`; the spawn_respawn world's `PhysicsWorld` impl writes out its methods (the macro could not be mixed with the two real ones).

### Mutation check

16 mutants (`scripts/mutants.toml`: flush bounds, count range, index step, word slice, allocation, wrapper yaw and order, push room and count, flag wrap, init), final ticket **w3-0002** (`workers/w3/mut/w3-0002/result.md`): 16 caught, 0 survived, 0 build-error, 0 not-applied. Source hash of the result = source hash of the final tree: yes. Gate: cargo fmt/clippy/test, check_mapping tree and coverage, lint_port, spec_skeleton, cargo doc, runner fmt/clippy and both oracle tests green; `gate_full.sh 3 --no-stamp` red only at `types_classify.py --check` (types_local.toml regenerated at integration). Runs: 3 oracle runs of the main test, 3 of the population test, 1 full gate.

## Step spawn_b-b (wave 4a): the oracle entries of the six lifecycle functions

Worker w3, branch `port/w4a-rest-spawn-b`. The six functions that step spawn_b ported without an oracle entry (`start_map`, `start_population`, `spawn_after_load`, `end_map`, `free_population`, `end_frame`) are compared, have unit tests and mutants. The Rust bodies are unchanged; the work is the specifications, the adapter world, the tests and the mutation check. Files: port repo `population.rs` (module doc, 8 new unit tests), `test_stubs.rs` (macro split, below), the specifications `spawn_respawn_lifecycle.toml` (new, `start_map`, `start_population`) and `spawn_respawn_lifecycle_end.toml` (new, `end_map`, `free_population`, `spawn_after_load`, `end_frame`); runner `port_tests`: adapters `actors_framework_spawn_respawn_lifecycle.rs` (new) and `actors_framework_spawn_respawn_lifecycle_end.rs` (new, a thin module with its own `SPEC`), the oracle test `tests/actors_framework_spawn_respawn_lifecycle.rs` (new, two tests), `actors_framework_spawn_respawn.rs` (the world, extended), `actors_framework_spawn_respawn_population.rs` (`callback_queue` helper), `framework_stubs.rs` (macro split), `lib.rs`. Fragments: `lib_rs.txt` (the two adapter modules and the population one), `mapping.toml` (the three TUs `verified`), `deviations.md` (unchanged from spawn_b).

### The functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800A5C28` | `start_map` | 600; 14666 up-calls | the order of the nine steps; the suppression asked twice (the population's and the map's), answered per call; the map passed to `_cosectionstor_entrypoint_4`; the queue count 0..22 before the reset | 0 |
| `chbaddieDll_entrypoint_1` | `start_population` | 600; 11317 up-calls | called with the address of `D_80127110` (an input fixed to 0x80127110); the count reset (initial 0, 1, 5, 21, 22 and random), the set-up order, the guard, placed actors before the rules; the rules' pushes logged as the stubs and the count written back without them | 0 |
| `func_800A5C94` | `spawn_after_load` | 600; 4504 | the flag 0, 1, 2, 255 and random (the byte is tested for not 0); the residency stubs after the settling | 0 |
| `func_800A5CC4` | `end_map` | 600; 10800 | taxi pack before the population; the pool, array, collector and shared-slot frees in the manager's order; the queue's block freed last | 0 |
| `chbaddieDll_entrypoint_2` | `free_population` | 600; 10200 | the block freed and its pointer and count cleared; an array without a vector, or with an empty one | 0 |
| `func_800A5D1C` | `end_frame` | 600; 8619 | the count 0, 1, 5, 21, 22 (the test is for not 0); the sense and the flush with 22 hooks `hook.n0..n6` and skipped counts; `pending_deletes` -3..3 over an empty vector (the removal sets a positive count to 0) | 0 |

How the world is built (the predecessor's proposal, as it turned out):

- **One adapter world.** The spawn_respawn adapter's `TestWorld` serves the lifecycle: it already answers the auto-spawn rules (`spawn_system_actors` runs for real in `suautobaddies_entrypoint_0`, with the stubs of `autospawn_snapshot.toml`) and the queue. What the lifecycle added: `PlayerWorld` (the sense's five stubs, the taxi pack's two) and `ActorLightingEnvironment` (the collector's free) in the new adapter module; in `actors_framework_spawn_respawn.rs` the up-calls that were `unreachable!` now log their stub (the zone bounds, cube zones, placed actors and end of the cubes' set-up; the population question; the stored map state; the collectibles; the set-up and free of floors, paths, mesh effects and respawns; the auto-spawn's entry 1) and two fields (`lighting`, `sense_object`). The macros `unreached_spatial_extras` and `unreached_player_world` of `framework_stubs.rs` (and of `test_stubs.rs`) are split so that the zone methods and the taxi methods can be replaced: the old names expand to the same code.
- **The manager runs for real** (`manager::init`, `free`, `settle_actors`, `remove_marked`, `refresh_player_sense` against `func_800FF390`, `func_800FF564`, `func_801002C0`, `func_800FFB74`, `func_8010D1E8`), with the layouts of the pools copied from `manager.toml` by `scripts/gen_lifecycle_spec.py` (animation pool, pose cache, floor pool, shared slots, collector cell, player sense) and the adapter code of the manager's adapter (`k1bb_pools::load/store/store_new_pool`, `decode_shared_slots`, `vector_block`), over an array that holds no actor: the manager's loops over actors are compared in `manager.toml`.
- **The queue.** The pushes of the auto-spawn rules are stubs in the original (the overlay `chbaddiesetup` is not loaded), so the original leaves the block and its count as the reset left them. The adapter logs the calls the port queued as `_chbaddiesetup_entrypoint_0` and `_4` (existing code) and writes the count back without them; an initial count that was not reset would make the port log the old records and fail. The flush of `end_frame` runs the hooks of the population spec (`hook.n0..n6`, callbacks).
- **Two specifications.** `func_801002C0` calls `_suautobaddies_entrypoint_1`, which cannot be a stub where the overlay `suautobaddies` is loaded (I14); `suautobaddies_entrypoint_0` needs it loaded. So `start_map` and `start_population` are in `spawn_respawn_lifecycle.toml`, with `chbaddieDll` and `suautobaddies` both as further overlays (`overlays`) and **no primary overlay**: the overlay sweep (`i20_further_overlays::overlay_functions_behave_the_same_relocated`) loads only the primary overlay of the first spec file of an overlay, so a primary `chbaddieDll` with a second overlay made it fail (`suautobaddies_entrypoint_0` not found relocated; the first `gate_full` run was red there until I dropped the primary overlay). The other four (`overlay = "chbaddieDll"`, nothing further) are in `spawn_respawn_lifecycle_end.toml`. Each file has its own adapter module (the second only names its `SPEC` and delegates), so the fuzz registry gets two entries.
- **The overlay entries** (`chbaddieDll_entrypoint_1`, `_2`) get their `state` argument as a `u32` input fixed to 0x80127110, the address of the state block `D_80127110` (the symbol names the address), so the original's pushes and frees and the port's queue are the same block.

### Not observable, and the reasons

- **\[A\]** `delete_flagged_kinds` and the `remove_marked` of `start_map` see no actor in any case: the set-up `func_800FF390` makes a new empty vector, and the placement and the spawn functions are stubs (`func_800BDCB8`, `info.spawn`), so no actor exists when they run. The oracle sees the calls only as real code over an empty vector, which logs nothing. The unit tests (`the_map_starts_with_the_collectibles_and_ends_with_the_cubes`) put a marked actor in with the placement and fix the order.
- **\[A\]** The removal at the end of `end_frame` is visible through `pending_deletes` (-3..3 over a vector without actors: a positive count is set to 0), but its order against the flush is not (the hooks are callbacks that mark nothing): the unit test `the_frame_ends_with_the_removal_and_senses_and_flushes_only_when_calls_are_queued` fixes it.
- **\[A\]** `heap_free(NULL)` of the queue's block is not modelled (the block is there in every case), as in step spawn_b.
- **Runner behaviour found.** A random word of an object that has the top nibble 0xE or 0xF is read as a reference to an object, and relocated in the original only: a hand-made vector object with random bytes failed in about every third case at one random word. The vector's bytes are zero.

### Deviations from the plan

None. The six functions are as step spawn_b ported them (F49 to F52, F55); no code of `population.rs` changed.

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_800FF390`, `func_801065E0`, `func_80106A20` | mismatch | `vector_new(0x9C, 0x1E)` for the array and an empty `func_80106A20`: nothing the plan or the port misses. The mismatch was the runner behaviour above (a random body in my vector object), not the port |
| `func_80108C90`, `func_80108DC0` | mismatch | `func_80108C90` only calls `info->spawn`; nothing writes the returned actor in the paths the lifecycle reaches |

### Glitch candidates and narrowed domains

None new.

### Bridge

None of the functions replaces a `PendingFramework` method.

### Deferred entries

None closed; none opened.

### Mutation check

46 mutants of the six functions in `population.rs` (`scripts/mutants.toml`, written by `scripts/gen_mutants.py`): per function the call removed, the order swapped, the guard inverted, dropped or changed (`!= 0` to `> 1` or to the block's presence, the flag `!= 0` to `== 1`), the reset or the clearing of the queue left out, the wrong map restored. Targets: the lifecycle oracle test (both specifications) and, for survivors, the unit tests of `population`.

- **First job w3-0003** (`workers/w3/mut/w3-0003/result.md`): 42 caught, 4 `caught-unit`, 0 survived, 0 build-error, 0 not-applied.
- The four `caught-unit` are not gaps of the specification that can be closed; the oracle cannot see them, and the unit tests do:
  - `sm-no-despawn`, `sm-no-remove`, `sm-remove-first` (`start_map`: the despawn of the flagged kinds and the removal of the marked actors, and their order). The array is empty when they run in every oracle case: the set-up makes a new empty vector, and the placement and the spawn functions that would fill it are stubs. The real code loops over nothing and logs nothing. Caught by `the_map_starts_with_the_collectibles_and_ends_with_the_cubes`, whose placement puts a marked actor in.
  - `ef-remove-first` (`end_frame`: the removal before the flush). The flush's hooks are callbacks that mark nothing, so the order shows in no state. Caught by `the_frame_ends_with_the_removal_and_senses_and_flushes_only_when_calls_are_queued` (a hook runs before the removal).
- **Final job w3-0004** (`workers/w3/mut/w3-0004/result.md`): the four above and `sp-no-reset`, `ef-no-remove` and `sal-always` re-run on the final tree (after the specification lost its primary overlay, the report and the comments were written): 3 caught, 4 `caught-unit`. Source hash of the result = source hash of the final tree: yes.

### Gate

- Port repo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (the 9 `population` unit tests included), `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check verification/specs/bt_game_core/actors/framework/spawn_respawn*.toml` (9 files, 0 TODO markers), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`: all green.
- Runner repo: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, the oracle tests `actors_framework_spawn_respawn_lifecycle` (6 entries x 600 cases, 0 mismatches), `actors_framework_spawn_respawn` and `actors_framework_spawn_respawn_population`: green.
- `gate_full.sh 3 --no-stamp`: 399 of 399 runner tests passed; red only at `types_classify.py --check` ("mapping/types_local.toml is out of date"), which is regenerated at integration (not this step's). The first run was red at `i20_further_overlays::overlay_functions_behave_the_same_relocated` (a spec with a primary overlay and a second overlay, see above); fixed.
- Runs: 17 runs of the lifecycle oracle test (3 to find the world's gaps, 4 for the vector, the rest after changes), 2 `gate_port.sh`, 2 `gate_full.sh`.

## Step spawn_b-c (wave 4a): the lifecycle oracle on the bridge-B2 base

Worker w12, branch `port/w4a-rest-spawn-b-c`. No Rust function is new and none changed in `population.rs` or `deferred.rs`: step spawn_b and spawn_b-b ported and compared all 19 functions of the unit. This step brings their lifecycle oracle onto the main that has bridge-B2 (commit `1656d1c`): since B2, `manager::init` runs `FloorRecords::init` (`func_80104350`), `manager::free` runs `FloorRecords::free` (`func_80104378`), and `release_components` runs `kit::audio::stop_loop_sound` (`subaddieaudioloop_entrypoint_2`, which calls `_3` and the sound's `func_800C2FDC`).

### Spec changes (stubs to allow)

Both lifecycle specifications are written by `scripts/gen_lifecycle_spec.py` from `manager.toml`, so the change is in the generator (it kept `func_80104378` in the free stubs by name) and the files were regenerated.

| Specification | Entries | Change |
|---|---|---|
| `spawn_respawn_lifecycle.toml` | `start_map`, `start_population` | `func_80104350` leaves `stubs` and enters `allow` (with `manager.toml`'s `init` allow list); `subaddieaudioloop_entrypoint_2` and `_3` enter `allow` (from the removal's list); `subaddieaudioloop` joins `overlays` |
| `spawn_respawn_lifecycle_end.toml` | `end_map`, `free_population`, `spawn_after_load`, `end_frame` | `func_80104378` leaves `stubs` and enters `allow` (with `manager.toml`'s `free` allow list); `subaddieaudioloop_entrypoint_2` and `_3` enter `allow`; `subaddieaudioloop` joins `overlays`; the primary `overlay = "chbaddieDll"` becomes `overlays = ["chbaddieDll", "subaddieaudioloop"]` (the overlay sweep loads only the primary overlay of a spec file, a spec with a second overlay has none, as `spawn_respawn_lifecycle.toml` did since step spawn_b-b) |

Checked in every other spawn_respawn specification (`spawn_respawn`, `_construct`, `_defer`, `_fade`, `_path`, `_population`, `_state`, `autospawn_snapshot*`): none names `func_80104350`, `func_80104378`, `func_80104780`, `subaddieaudioloop_entrypoint_2` or `func_8010A79C`, neither as a stub nor in `allow`, so nothing else changed. `func_80104780` and `func_8010A79C` were not reached by the lifecycle entries as stubs either.

### Adapter changes

- `actors_framework_spawn_respawn_lifecycle.rs`: after a set-up the new floor pool is stored with `component_pools::store_new_floor_pool` (the original's allocation after the controllers' pool); the freed pool is written back through `component_pools::store`'s fourth argument (`freed_floors`, the pool as it was before the free).
- `actors_framework_spawn_respawn.rs`: `TestWorld` has the field `floors_seen`, kept in `framework_mut` as in `actors_framework_manager.rs`, and the item `FloorRecord` is imported.
- Port repo, `population.rs` unit tests (no code): the test world no longer logs `init_floors`/`free_floors` (the floors are `Framework::floors`, which the manager runs itself): the set-up test checks that the floor pool exists afterwards and the end-of-map test that it is gone; `stop_loop_sound` is no longer logged by the test world (an actor without a loop sound stops nothing), so one new test, `the_removal_stops_the_loop_sound_of_a_removed_actor`, gives the removed actor a source and expects `finish_source` between the hook and the marker's free.

### Oracle results

| Test | Entries | Cases | Mismatches |
|---|---|---|---|
| `actors_framework_spawn_respawn_lifecycle` | `start_map` 600, `start_population` 600, `end_map` 600, `free_population` 600, `spawn_after_load` 600, `end_frame` 600 | 3600 | 0 |
| `actors_framework_spawn_respawn` | all entries of the main specification | unchanged | 0 |
| `actors_framework_spawn_respawn_population` | `init_population`, `allocate`, `set_spawn_after_load`, `flush_deferred`, pushes | unchanged | 0 |

The floor pool is compared as memory: the block `FloorRecords::init` makes (header, free chain) and the freed pool's block as it was before the free. Unit tests of the port: 450 passed in `bt_game_core`.

### Not observable (assumptions \[A\])

- **\[A\]** The loop sound's stop (`subaddieaudioloop_entrypoint_2`) is allowed in the specification but never runs in an oracle case: the array holds no actor in any lifecycle case (see step spawn_b-b), so `release_components` has nothing to release. The unit test above fixes the stop and its place before the marker's free. The call is compared where an actor exists, in `manager.toml`.

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

None new.

### Mutation check

`scripts/mutants.toml` (the lifecycle's 46 mutants, unchanged) run once on the final tree: final ticket **w12-0001** (`workers/w12/mut/w12-0001/result.md`). The verdicts and the source-hash line are in the final answer of this step (the result is produced after this report is written and cannot be quoted in it without making it stale; the line was checked to read "source hash of the result = source hash of the final tree: yes").

### Gate

- Port repo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (9 files, 0 TODO markers), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`: green. Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, the three oracle tests with 0 mismatches: green.
- `gate_full.sh 12 --no-stamp`: GREEN (406 of 406 suite jobs passed, `types_classify.py --check` and `gen_tu_map.py --check` included, which passed at this base).
- Runs: 4 runs of the lifecycle oracle test (a missing `freed_floors` argument, then the missing overlay `subaddieaudioloop`, then green), 1 each of the other two oracle tests, 1 `gate_port.sh`, 1 `gate_full.sh`. No internal compiler error.

## Step 4a-rest-respawn (wave 4a): rest respawn, the thirteen functions of `core2/1EE06E0.c` not yet on main

Worker w5. Port: `crates/bt-game-core/src/actors/framework/respawn.rs`. Specification: `verification/specs/bt_game_core/actors/framework/spawn_respawn_respawn.toml`. Adapter: `port_tests/src/actors_framework_spawn_respawn_respawn.rs`; test: `port_tests/tests/actors_framework_spawn_respawn_respawn.rs` (19 entries, 1000 cases each, 0 mismatches).

### The functions

| Original | Rust item | Bridge method it replaces | Entry / cases | Traps and mismatches |
|---|---|---|---|---|
| `func_80106DF0` | `RespawnRecords::init` | `PendingFramework::init_respawns` | `RespawnRecords::init`, 1000 (the new block on the served heap is compared with its bytes) | none |
| `func_80106E18` | `RespawnRecords::free` | `PendingFramework::free_respawns` | `RespawnRecords::free`, 1000; the pool is absent in one case of four | none |
| `func_80106E50` | – (defragmentation, dropped, PORTING_GUIDE 6.6) | – | no entry | – |
| `func_80106F70` | `update_respawn` | `PendingFramework::update_respawn` | `update_respawn`, 1000: record state -1, 0, 1 to 4, 5 (1 to 4 in 70 per cent); timer at 0, below, at, just above and well above the frame step; alpha 0 / 0xFF forced in half / three of four; the player 199, 200, 201, 0, 150 and 400 units from the home, present in three of four | first run: the player test's callee `func_800EFFB4` (and four vector helpers) were missing from `allow`; the timer entries had subnormal link bytes as timers (a case of the test, not of the port); no mismatch of the port |
| `func_801072A8` | `RespawnRecords::in_cycle` | – | 1000, states -1 to 5 | none |
| `func_801072E4` | `RespawnRecords::is_returning` | – | 1000 | none |
| `func_80107B70` | `RespawnRecords::home_of` | – | 1000 (output array and result) | none |
| `func_80107BB0` | `init_respawn_delay_factor` | `PendingFramework::init_respawn_delay` | 1000; the search stub answers any count, the node is an object (`NodeProp`, scale from the parameter) | none |
| `func_80107C00` | `RespawnRecords::delay_factor` | – | 1000 | none |
| `func_801078AC` | `wait_elapsed` | – | 1000; timer around the step | none |
| `func_80107858` | `update_relocation` (and `update_relocation_with`) | – | `update_relocation` 1000 (volume function real, actor not drawn); `update_relocation_with` 1000 (volume function stubbed: whether the burst runs is compared) | none |
| `func_80107784` | `update_return` (and `update_return_with`) | – | 1000 each, as above; alpha 0xFF in three of four, kind flags at their special values | none |
| `func_801078DC` | `emit_burst` / `emit_burst_from` | – | `emit_burst_from` with the volume function stubbed to answer -1, 0, 1, 9 and 20 (points, cursor and centre drawn), 1000 each; `emit_burst` with the real volume function and an actor that is not drawn, 1000 | none |

Bridge methods for the coordinator's switch: `init_respawns` is `RespawnRecords::init`, `free_respawns` is `RespawnRecords::free`, `init_respawn_delay` is `init_respawn_delay_factor`, `update_respawn` is `update_respawn`. The bridge methods are left in place (D-4a-5). The `update_fade` call sites need nothing of this unit.

### Deviations from the plan

| Plan id | What I did | Why, evidence |
|---|---|---|
| F41, F42 (`update_relocation`, `update_return`: private, preferred) | `pub`, and each has a `_with` twin that takes the burst as an argument | the oracle: the burst of an actor that is drawn needs the model world (hit volumes, bone matrices, the matrix stack), which the adapter's world does not have; with the actor not drawn the volume function answers -1 without a call, so a mutant that always or never bursts survived (mutants 44 to 51 of the first round). The `_with` twin lets the entry stub the volume function and see whether the burst runs |
| F44 (`emit_burst`, private, preferred) | `pub emit_burst` is `emit_burst_from(world, actor, surface_points)`; `emit_burst_from` takes the function that picks the points | same reason; the volume function has its own specification (`presentation_volume.toml`) |
| T6 `RespawnData::burst_setup`, `burst_particle` (K0's `Vec<i16>`) | `ParticleScriptRef` | the plan's `run_script(.., script: &[i16])` became `ParticleWorld::run_particle_script(.., ParticleScriptRef)` in step R-D (ROM content is a place in the world's table, as the sounds are); nothing used the fields. `RespawnData` is now not `Eq`-different (still derives the same traits) |
| §5.4 `PlayerSense` | `framework.player_sense.player_within` is read directly | the sense is a `Framework` field on main (`func_8010CAC0` is a method of it) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_801078DC` | unverifiable (particles) | the order: volume points, cursor stored, then (with points) the sphere's centre, the emitter of slot 0x11, the set-up script with no position and no point, and per point: offset = point - centre, set to length 40, point += offset, offset = centre - point, scaled by -1, target = point + offset, the particle script from the point to the target |
| `func_80106F70`, `func_80107784`, `func_80107858`, `func_801078AC`, `func_80107B70`, `func_80107BB0` | read for the order of the calls (they are the unit's whole body) | `func_80107784` asks the kind once per flag (`func_80102F74`, three getter calls), counts the timer only at alpha 0xFF and sets lifecycle bit 24 from the kind's second flag 1; `func_80107BB0` passes the address of a one-word local to the search (limit 4) |

### Glitch candidates and narrowed domains

Three rows are in `integration/deviations.md`: `update_respawn` on an actor without a record (panic "an actor in the respawn cycle has a record"; the record helper existed on main); the delay factor's search writing up to four pointers into a one-word local (not modelled, assumption \[A\]: a map has at most one prop with the id); a burst count beyond twenty (panic "a burst has at most BURST_POINTS points (the original's buffer)", unreachable through `surface_points`).

Narrowed domains in the specification: the record state of the update steps is 0 to 4 where the table is read (a state beyond the table panics, an existing glitch candidate); the actor is not drawn where the volume function runs for real; the node search finds at most one node (the adapter hands out one).

### Assumptions \[A\]

- **\[A\]** The path of the burst through a model's hit volumes inside `update_respawn` is not compared with a drawn actor (the adapter's world has no model service): `update_respawn` runs the real volume function on an undrawn actor (-1), and the burst itself is compared through the stubbed volume function in `emit_burst_from`, `update_relocation_with` and `update_return_with`. The composition `emit_burst = emit_burst_from(.., surface_points)` is one call; `surface_points` is compared in `presentation_volume.toml`. Two mutants of that composition are therefore expected-equivalent.
- **\[A\]** The first node the search returns is the only one the port needs (see the glitch candidate above).
- **\[A\]** Writing the burst cursor back: the port keeps the low 16 bits, as the original's halfword store does; the cursor entries draw out-of-halfword values (32768, -40000 to 40000) so this is compared.
- B-10: the update and burst entries switch the special values off with a reason (`b10`), as the state machine's entries do (subnormal pitch or roll in the marker's rotation wrap; subnormal timers; subnormal differences of world positions).

### Changes to code on main, and why

- `respawn.rs`: the items above; `RespawnData` fields (see the table); module documentation.
- Runner `port_tests` (no `runner/`): `framework_stubs.rs` splits `unreached_spatial_extras_rest!` into `unreached_props_with_id!` and `unreached_spatial_extras_rest_but_props_with_id!` (the old macro calls both; nothing else changes); `actors_framework_spawn_respawn.rs`: `TestWorld` gets the field `time` (the frame step, `frame_time` answered `unreachable!` before), a `props_with_id` that calls the search stub, and `new_world` initialises it; `lib.rs`: the line `pub mod actors_framework_spawn_respawn_respawn;` (also in `integration/lib_rs.txt`; the adapter exposes `SPEC` and `candidate`, no helper module).

### Mutation check

`scripts/mutants.toml`: 82 mutants over the thirteen functions (constants, boundaries, inversions, swapped scripts and arguments, missing writes, wrong state in the update, the player radius 199 and 201, the alpha test, the order of the timer and the alpha test, the burst's order and signs). First job w5-0001 (81 mutants): 73 caught, 2 build errors (rewritten), 6 survivors, of which four were the unobservable burst test (closed by the `_with` entries), `emit_burst never asks the volumes` (expected-equivalent, see \[A\]) and `+ 0` (equivalent). The final ticket and the source-hash line are in the final answer (the result is produced after this report is written).

### Gate

Port repo: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (respawn unit tests: 23), `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`. Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, the oracle test. Runs: 5 runs of the oracle test until green (missing `allow`, a kind word in the burst actor, the overlay stub's name, subnormal test timers), 1 `gate_full.sh`. No internal compiler error.
