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
