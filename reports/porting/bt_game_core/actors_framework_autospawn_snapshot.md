## Findings: bt_game_core::actors::framework::auto_spawn, plan autospawn_snapshot (step K0-g2: from overlays/su/autobaddies.c)

Wave 4a, step K0-g2: of the three functions of the plan in the step, one is
ported and two are blocked on world traits that step K0-D did not declare.
The snapshot (`overlays/su/baddie/store.c`) is the rest porter's.

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `func_80800258_suautobaddies` | `auto_spawn::resume_quiz` | `auto_spawn.rs` | 200 | 0 |
| `func_80800104_suautobaddies` | not ported (blocked, below) | – | – | – |
| `suautobaddies_entrypoint_2` | not ported (blocked, below) | – | – | – |

The oracle test `actors_framework_autospawn_snapshot` ran green at the first
run. The kind of verification (`snapshot`) is confirmed: the functions have no
state of their own, and the effects are the stub calls.

### The function

`resume_quiz` asks the progress flag 0x6B6 and, when it is set, the cutscene
storage flag; when both hold it resumes the quiz. The stubs answer 0 or 1
per case, so the four combinations come up, and the cutscene query is
compared as asked only when the flag is set.

### Blocked functions (stopped at, as the brief says)

| Function | Missing | Where it goes | What exists already |
|---|---|---|---|
| `func_80800104_suautobaddies` (F127, `spawn_intro_text`) | `SessionWorld::in_special_sequence(&mut self) -> bool` (`func_800A9C98`), `SceneWorld::level_feature(&mut self, mask: i32) -> i32` (`_gclevel_entrypoint_4`) | `world.rs` (the coordinator adds them on main) | `CutsceneWorld::{cutscene_playing, cutscene_runs, ending_cutscene_runs}`, `ProgressWorld::progress_flag`, `UiWorld::{intro_text_seen, spawn_intro_text}` |
| `suautobaddies_entrypoint_2` (F133, `hand_over_items`) | `TimerWorld::call_after(&mut self, delay: f32, hook: fn(&mut Self))` (`func_800C9DAC`) | `world.rs` | `CollectiblesWorld::{item_count, set_item_count}` |

Both get an entry in `mapping/deferred.toml` (fragment `deferred.toml`) with
`waits_for = []` and the missing traits as the step. The bodies are short (a
chain of six `if !` tests and one call; two item counts, two calls and the
re-arming timer call, `1.5` seconds, the hook being the function itself); they
need nothing but the traits.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F127 and F133 (fixed) | not ported | the traits above are not declared (the brief: stop at that function and report) | `world.rs` of the step: no `SessionWorld`, no `TimerWorld`, no `level_feature` |
| F129 (`resume_quiz`, private) | `pub` | the adapter is in another crate | `cargo` visibility |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80800258_suautobaddies` | plan unclear | The order of the tests (flag first, cutscene storage second, as `&&`) |
| `func_80800104_suautobaddies`, `suautobaddies_entrypoint_2` | plan unclear | Which services each one asks (to find what is missing in `world.rs`); no behaviour that the plan lacks |

### Assumptions

- **\[E\]** The quiz's flag has no name in the game's header (Q-g2-43); the
  constant is `QUIZ_FLAG`, named after the rule that tests it.

### Open items

The snapshot (`store.c`: 11 functions), the other eight rules and the
entry points `suautobaddies_entrypoint_0`, `_1` and `_3` are the rest
porter's. Two traits to add on main: `SessionWorld` (with at least
`in_special_sequence`), `SceneWorld::level_feature`, and `TimerWorld`.

## Step K1 (wave 4a)

Ported, **no oracle entry yet** (unit tests for the world-bound pair would need a recording world; not written): the two functions K0 left blocked, `func_80800104_suautobaddies` (`auto_spawn::spawn_intro_text`: the seven conditions in the original's order, short-circuited) and `suautobaddies_entrypoint_2` (`auto_spawn::hand_over_items`: it schedules itself through `EngineWorld::timed_calls_mut`). The names of the world methods follow their docs in `world.rs` (`cutscene_playing` = `_glcutDll_entrypoint_1`, `level_feature` = `_gclevel_entrypoint_4`, `intro_text_seen` = `_gcintrotext_entrypoint_1`).

**Not ported** (the plan's rows C100, C103, C105, C106, C107, C109 need `SessionWorld` methods K0 did not declare, such as the game mode of `func_800D3934`, and `ManagerWorld` and `CollectiblesWorld` queries): `func_8080036C_suautobaddies`, `func_80800298_suautobaddies`, `func_80800194_suautobaddies`, `func_808003DC_suautobaddies`, `suautobaddies_entrypoint_3`, `suautobaddies_entrypoint_0`. The deferred entries K0 made for the two blocked functions are closed; the six are K1 functions that were not reached.


## Step K1-c3 (wave 4a): the auto-spawn's rules

The two functions K1 ported and the six it did not reach are compared in `autospawn_snapshot.toml` (adapter `port_tests/src/actors_framework_autospawn_snapshot.rs`, which uses the world of the spawn_respawn adapter; oracle test `port_tests/tests/actors_framework_autospawn_snapshot.rs`, a test of its own because the kinds' table of a case needs its getters written by the test; 800 cases per entry, 0 mismatches in the last run). The rules' pushes are the stubs `_chbaddiesetup_entrypoint_0` and `_4`: the adapter logs them when the port's queue holds the call (hook address and words), because an entry that allows the overlay `chbaddiesetup` is not possible in this file (the overlay sweep loads the primary overlay only); the queue's block is compared in `spawn_respawn.toml`. The origin actor's spawn runs the resident spawn functions for real; the kind registry's lookup is a stub that hands out a getter.

| Original | Rust | Entries | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_80800104_suautobaddies` | `spawn_intro_text` (K1) | `spawn_intro_text`, `spawn_intro_text_all_clear` | the seven queries drawn 0 or 1 per case (each decides alone in some case), and one entry with all of them 0 | none | none |
| `func_80800194_suautobaddies` | `spawn_story_actor` (new) | four entries | the map 0xAF or another, the level 0xD or another (fixed per entry), the game mode, the four earlier queries drawn; the pushed call (the block image) and the flag set or cleared | none | none |
| `func_80800258_suautobaddies` | `resume_quiz` (K0) | `resume_quiz` | as before, 800 cases | none | none |
| `func_80800298_suautobaddies` | `spawn_origin_actor` (new) | three entries | the map 0x19C, 0x19D and another; the spawn at the origin (the registry stub, the getter, the hook as in the spawn entries) | none | none |
| `func_8080036C_suautobaddies` | `schedule_item_hand_over` (new) | three entries | the maps 0x154, 0xCA and another; the flag and the stored cutscene drawn; the timed call as the stub `func_800C9DAC(1.5, &_suautobaddies_entrypoint_2)` at its place in the log | none | none |
| `func_808003DC_suautobaddies` | `spawn_lens_flare` (new) | one | the query drawn; the push | none | none |
| `suautobaddies_entrypoint_3` | `spawn_all_jiggies_actor` (new) | three entries | the collected count 89, 90, 91 (fixed per entry); the replay mode, the stored cutscene and the unlocked entry drawn | none | none |
| `suautobaddies_entrypoint_2` | `hand_over_items` (K1) | one | the two item counts drawn (the stub answers 0 or 1); the re-armed timer call | none | none |
| `suautobaddies_entrypoint_0` | `spawn_system_actors` (new) | three entries | the seven rules in order (the six functions run for real), then the section option (`func_800EA05C`, `_gcsectionDll_entrypoint_2`, `_3`) and the special sequence 0 or 1; three combinations of map, level and jiggy count fixed per entry | none | none |

### Port decisions (the rest of the rules)

- The world methods the plan names and K1 found missing are declared on main: `SessionWorld::{special_sequence, in_story_mode, in_replay_mode, replay_entry_unlocked}` (`func_800A9CD0`, `func_800D3934`, `func_800D395C`, `_gcfrontend_entrypoint_3`) in `session.rs`, and `ManagerWorld::map_has_lens_flare` (`_chlensflare_entrypoint_0`; the plan puts it on `SceneWorld`, `level_feature` of the same family is on `ManagerWorld` on main, so it sits there) in `world.rs`. None of the traits had an implementer on main, so nothing else changed.
- The five actor ids, the four flags and the maps are named after the header (`MAP_AF_SM_SPIRAL_MOUNTAIN`, `MAP_19C_CS_CREDITS`, `MAP_19D_CS_CHARACTER_PARADE`, `MAP_154_IOH_PINE_GROVE`, `MAP_CA_MT_KICKBALL_3`; the flags `FLAG2_647`, `6A7`, `650`, `6E7` are unnamed in the header: Q-g2-43).
- `func_800EA05C` then `_gcsectionDll_entrypoint_2` then `_gcsectionDll_entrypoint_3(…, 0x2000)` (the section actor's test) is `ManagerWorld::map_has(MapOptions(0x2000))`: the adapter's method makes the three calls in the original's order. The port calls `map_has` without a `current_map` before it.
- The original `func_800DA544` and `func_800DA524` take the flag alone (set and clear): `ProgressWorld::set_progress_flag` and `clear_progress_flag`.
- The rules' deferred spawns are pushes of the hook `spawn_at_words` with the actor id and three zero words (the original passes the loader stub's address of `chbaddiesetup_entrypoint_8`; the adapter maps the hook to the `fn` symbol `_chbaddiesetup_entrypoint_8`).

### Findings

- **\[A\]** The timed call's delay and hook are compared as the stub call `func_800C9DAC(1.5, &_suautobaddies_entrypoint_2)`, logged by the adapter when the port's queue holds the entry (before the next stub call); the timed queue's own behaviour is `bt_core::time`'s.
- **\[A\]** `_gcsectionDll_entrypoint_4` (the map's level) is read as a byte (`LevelId(u8)`): the stub's values 0xD and 0xC, 0xE are compared; a value above 255 would be cut by the port and not by the original (the callers pass the map table's level bytes).
- No bug of the game, no deviation.

### Deviations from the plan

None. (F127 to F134 and the entry point are ported as the plan has them; the three private rules are `pub` because the adapter is in another crate, as K0 did for `resume_quiz`.)

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80800194_suautobaddies` | plan unclear | `func_800EA05C` is asked first; `func_800D3934` only after the four earlier tests and the level test; the flag 0x6A7 is set and the push made when the game mode is on or the map is Spiral Mountain, and cleared otherwise |
| `func_80800298_suautobaddies` | plan unclear | the flag 0x650 is asked first and the map only when it is set; the origin is `func_800EFD24` (a zeroed vector) |
| `func_8080036C_suautobaddies` | plan unclear | `func_800DB9B0` is asked after the map; the flag 0x6E7 is cleared before the timed call is made |
| `suautobaddies_entrypoint_0` | plan unclear | the order of the seven rules, then the section test, then the jiggy challenge push |

### Not in this step

The snapshot (`su/baddie/store.c`) and `suautobaddies_entrypoint_1` (the cutscene broadcast) are the rest porter's.


## Rest step (wave 4a, worker w7): the snapshot, the cutscene broadcast and the entrance lookup

The rest porter of the plan ports the snapshot (`su/baddie/store.c`, ten of its eleven functions; `func_80800FD0_subaddiestore` is dropped, as the plan has it), `suautobaddies_entrypoint_1` (`auto_spawn::broadcast_cutscene`, F126) and, given to this unit by the coordinator (Q-g2-31, row F124), `gemarkersDll_entrypoint_1` (`world::transit::entrance_marker_id`). Every function is compared against the original in the runner without a mismatch. The specifications are `autospawn_snapshot_store.toml` (overlay `subaddiestore`, generated by a script from the pools of `manager.toml`), `autospawn_snapshot_entrance.toml` (overlay `gemarkersDll`) and an entry added to `autospawn_snapshot.toml`; the oracle test file `actors_framework_autospawn_snapshot.rs` runs the three (the auto-spawn's, the snapshot's and the entrance's).

### Files

| File | What |
|---|---|
| `actors/framework/snapshot.rs` | the types (`ActorRecord`, `MarkerRecord`, `AnimationRecord`, `StorePolicy`), `store_policy`, `save_record`, `restore_snapshot`, `apply_record` and its three steps |
| `actors/framework/kit/store.rs` | `Snapshot`, `SnapshotEntry`, `Snapshot::find`, `take_snapshot`, `count_entries`, `save_placement`, `has_no_live_actor`, `Actor::has_local_data` |
| `actors/framework/auto_spawn.rs` | `broadcast_cutscene` |
| `world/transit.rs` | `entrance_marker_id` |
| runner repo (`port_tests`) | the adapters `actors_framework_autospawn_snapshot_store` and `_entrance`, the helpers `_world` (the world and the blob's byte form) and `_cases` (the cases), the broadcast arm of `actors_framework_autospawn_snapshot` |

Nothing of main was changed: no shared file, no bridge method removed.

### Per function

| Original | Rust | Entries | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_80800F98_subaddiestore` | `Actor::has_local_data` | 1 | 400 | – | 0 |
| `func_80801054_subaddiestore` | `Snapshot::find` | 1 | 400 (0 to 3 records of every shape, 0 to 3 placements; the three answers 242 / 92 / 66) | – | 0 |
| `func_80800330_subaddiestore` | `has_no_live_actor` | 1 | 400 (placement 0, found, not found) | – | 0 |
| `func_80800260_subaddiestore` | `store_policy` | 1 | 400 (every bit of the policy; the cutscene stubs and both maps drawn) | – | 0 |
| `func_808003AC_subaddiestore` | `count_entries` | 1 | 400 (extra data on any actor: the sizes' stub calls are replayed at their places) | – | 0 |
| `func_80800AD8_subaddiestore` | `save_placement` | 1 | 400 | – | 0 |
| `func_808004FC_subaddiestore` | `save_record` | 2 | 400 + 400 | 62 (X20: the stopping entry makes one float of the controller stop the conversion) | 0 |
| `func_80800B24_subaddiestore` | `apply_record` | 1 | 400 (every combination of follower, respawn record, extra data and animation in the record and the live actor) | 35 (a coordinate or angle that stops a conversion) | 0 |
| `subaddiestore_entrypoint_0` | `take_snapshot` | 1 | 400 (0 to 6 actors, three passes, extra data) | – | 0 |
| `subaddiestore_entrypoint_1` | `restore_snapshot` | 1 | 400 (0 to 3 records, 0 to 3 placements, live actors 0 to 6; spawns, deletions, cutscene-only records) | 22 (a saved yaw that stops the conversion before the spawn) | 0 |
| `suautobaddies_entrypoint_1` | `broadcast_cutscene` | 1 | 800 | – | 0 |
| `gemarkersDll_entrypoint_1` | `entrance_marker_id` | 1 | 616 | – | 0 |

Runs until green: the entrance entry at the first run; the snapshot's entries needed 9 oracle runs between them (all failures were cases or adapter faults, listed below; none was a fault of the port except the first one in the next list) and the final full run of the three tests is green. Gate runs: see the final answer.

### Findings

- **\[E\]** (found by the oracle) The original clears the record's marker pointer and animation handle behind the animation block, not before it: a save that stops in a conversion of the controller's floats leaves both. The first version of `save_record` cleared them with the other fields; the stopping entry showed the mismatch (the first difference at +0x0 of the record), and `save_record` now clears the two behind `save_animation`. This is a deviation from the plan's F136 text (which lists the animation among the fields cleared in the copy); the oracle case: `save_record_stopping`, any case that stops.
- **\[A\]** The adapter's world replays calls of the original that the port does not make (the handle table's `func_8001B7B8`, `func_8001B798`, `func_8001B754`, `func_8001B668`: the extra data blocks are owned buffers, D-20) at their places in the log: for the three passes of a save by following which actor's policy is being decided, for a restore of one record after the staging calls. A restore of a whole snapshot is compared without extra data on the live actors and in the records (`apply_record` has them in every combination).
- **\[A\]** Narrowed domains of the cases (the specification's header lists them): the saved playback type is 0 to 4 (the port panics for 5 to 7); a record's marker stays in the grid (the stamp's outside-cubes bit clear, so the sync keeps the marker in its cube and the cube grid is not entered: `markers.toml` compares the move between cubes); the handles are 0 to 3 (a block has the stub's size, 8 bytes); the spawn hook hands out an actor (the original applies the record to NULL otherwise); a restore either releases controllers of live actors or makes new ones, with at most two new controllers per call: the adapter's look at the animation pool does not follow a slot that is released and taken again in one call (the two bytes of its callback argument and span flag that the original leaves in the slot, which no game state reads) and models one growth of the pose cache; the controllers' floats in a save are inside 0 to 1 (Q-g2-42, answer (a)), except in the stopping entry; the blob a take appends to has at least four bytes (the served heap's reallocation of an object of no bytes would copy the object behind it).
- **\[A\]** Restoring spawns an actor per call of the spawn hook; the stub hands out an object per saved yaw (keyed by the argument), so two records that are respawned are applied to two actors. Records with the same placement number (other than 0) are not generated: a later record would find the actor an earlier one was applied to alive in the port and, in the original, not in the array (the hook's object is not an element of the vector).
- **\[A\]** The staged blob is compared as bytes: only the first 0x9C bytes of a record change in a restore (the marker pointer, the animation handle, the follower id and the respawn id, the rest of the record's first 0x9C bytes as the port's actor holds them); the parts behind it are the original's input and are not changed.
- **\[A\]** The stub of `func_8010556C` (the path follower, 4b) does not store the new follower id in the staged record, as the real function does; neither does the adapter's `restore_path_follower` (the port clears the id before it calls it, and the live actor then ends with id 0 in both).
- **\[G\]** Seven findings (the leak of the live actor's blocks and handles on a restore, the failed respawn applied to NULL, the missing respawn table, the stale animation handles, the playback type, the stopping conversions): rows in the fragment `deviations.md`, each with its reachability; the panics' messages are in "Glitch candidates" below.
- **\[D\]** Four rows in `decomp_notes.md` (the policy called without its argument, the walk called with a second argument, the blob's types, the marker's bit views).
- **\[B-10\]** No new row. A subnormal controller timer (the first four bytes of a free slot hold the chain's link) makes the original's conversion stop; the cases give a slot in use a timer in 0 to 1, as a controller's timer is.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F136 (fixed) | `save_record` clears the saved actor's marker and animation handle behind `save_animation`, not in the copy | a stopped save keeps both in the original | `save_record_stopping`: mismatch at +0x0 of the record before the change, none after |
| F139 (fixed, in `array.rs`) | `Actor::has_local_data` is an `impl Actor` in `kit/store.rs` | the brief and step R-D's report: the rests put their `impl` blocks in their own module files; `array.rs` is a shared file | – |
| §4 (`MarkerRecord::target_classes` from `MarkerPacked::target_classes()` / `set_target_classes`) | the class mask is read and written with `MarkerPacked::draw_layers()` / `set_draw_layers(DrawLayerMask)`, the same bits (8 to 1 of +0x28) | group 3's accessors of that name are not on main; main has the draw layers' view (K0-g3) | `restore_snapshot` and `apply_record` entries with every class mask |
| §6.4 (restore of the marker: "the prop's solid bit (set, never cleared: group 3's accessor)") | `replace_prop_flag` (`func_8010A654`) sets or clears the bit as the saved bit says | the original calls `func_8010A654` with the saved bit, which clears as well | `apply_record` entries with the solid bit clear and the prop's bit set |
| §6.4 (restore of the marker: the triggers bit) | the bit (10 of the packed word) is written with `marker.packed.0` in `snapshot.rs` | `MarkerPacked` has no setter for it and `markers.rs` is a shared file (the collidable bit, 9, has one) | – |
| §5.2 F126 | `broadcast_cutscene` ported; the bridge method `PendingFramework::auto_spawn` stays | the brief (D-4a-5): the coordinator switches the call site | – |

No other deviation: F125 to F135, F137 to F145 as the plan has them (F127 to F134 are K0's and K1's).

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_808004FC_subaddiestore` | unverifiable (the record's bits) | the bit positions of the record's tail (the plan names the fields, the C's views `SSW9C`, `SSB9C`, `SSB9D`, `SSH9E`, `SSB9F`, `SSBAC`, `SSHAC`, `SSBAE`, `SSBAF` place them: the word at +0x9C holds smooth, triggers, collidable, the marker's kind, the playback type, the animation index and the solid bit; +0xAC the direction and the number; +0xAE the animation flag, the class mask's six bits, the outside bit and the slot flag); the clears of the marker and the animation handle come after the animation block and the flag after the conversions |
| `func_80800B24_subaddiestore` | unverifiable | the same positions for the reads; the extra data section runs per slot (free the live handle, make the new block, copy), before the copy over the actor; the class mask is stored through an eight-bit field (the top two bits cleared); the live marker's number takes the whole saved halfword (the direction bit drops out of the 15-bit field) |
| `subaddiestore_entrypoint_1` | plan unclear | the second loop asks `func_80800330` for every record again (a spawned actor counts for the later records); the yaw is truncated before the spawn; the first loop asks `_glcutDll_entrypoint_1` only for a cutscene-only record |
| `func_80800260_subaddiestore` | plan unclear | the order of the cutscene's map and the current map (the cutscene's first) |
| `func_80801054_subaddiestore` | plan unclear | the placement entries are searched after the records, and the cell gets NULL for a placement entry |
| `func_808003AC_subaddiestore`, `func_80800AD8_subaddiestore`, `func_80800F98_subaddiestore`, `func_80800330_subaddiestore` | plan unclear | nothing beyond the plan |
| `suautobaddies_entrypoint_1` | plan unclear | `func_8010108C` is called for every actor, also for one marked for deletion (not the broadcast of the messages file) |
| `gemarkersDll_entrypoint_1` | plan unclear | nothing beyond the plan |

### Glitch candidates and narrowed domains

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `restore_snapshot` (the spawn fails) | "a saved actor could not be spawned again" | glitch candidate, `subaddiestore_entrypoint_1` |
| `stage_components` (respawn record without a table or a number) | "the staged actor wants no respawn record" | glitch candidate, `func_80800B24_subaddiestore` |
| `save_record` (empty controller slot) | "the stored actor's animation handle has no controller" | glitch candidate, `func_808004FC_subaddiestore` and `func_80800B24_subaddiestore` |
| `restore_animation` (empty controller slot) | "the live actor's animation handle has no controller" | the same row |
| `restore_animation` (playback type above 4) | "a saved playback type is 0 to 4" | glitch candidate, `func_80800B24_subaddiestore` |
| `save_animation` (a conversion does not fit) | `bt_core`'s float trap | row: the conversions stop the game |

Narrowed domains: none of the port's (every panic above is a state the original cannot reach with the game's data); the specifications' are listed in the findings.

### Deferred entries closed

None (no deferred entry named these functions).

### Bridge methods replaced

`PendingFramework::auto_spawn` (`manager::settle_actors` calls it) is replaced by `auto_spawn::broadcast_cutscene` (`suautobaddies_entrypoint_1`): the bridge's name described another function. It stays until the coordinator switches the call site.

### Assumptions \[A\] of the port

- Every actor the policy lets through has a marker and its marker a prop; an animation handle names a controller in its slot; a saved respawn record exists exactly when the staged actor's kind has a respawn table and the actor a placement number; the follower and the respawn record are present in a record exactly when the saved actor's id bits say so (X23); a block of the extra data has a positive size (the original's `func_8001B668` is asked for sizes above 0 only, a record's handle with size 0 would stay as it was saved).
- The oracle cannot see a store of 0 into a zeroed block (the unwritten tail bits of a record are 0 in the new block and in the port's encoding alike): recorded as assumed, not verified.
- `broadcast_cutscene`'s order of the cutscene's id before the walk is compared through the stub's log.

### Mutation check

Two jobs. `w7-0001` ran all 183 mutants (12 targets, 3 unit commands): 168 caught, 13 survived, 1 caught by a unit test, 1 build error. The gaps it showed were closed in the oracle, not in the port: the adapter's record encoder no longer masks the fields (class mask, animation index), the `AnimPool` ranges were widened (animation id to the full 15 bits, subrange start and end beyond 0 and 1, negative timers), and two mutants were replaced by real ones (m096 rewritten, m168/m169 new). `w7-0003` re-ran the 15 affected ids: 8 caught (m062, m064, m073, m074, m085, m096, m168, m169), 7 expected-equivalent with a reason (m107, m121, m122, m123, m140, m145, m176); no survivor. A last full job `w7-0004` on the final tree (after a test-only clippy fix): 183 mutants, 176 caught, 7 expected-equivalent, 0 survivors. Source hash of the result = source hash of the final tree: yes.

### Not done

Nothing of the unit's list is left. Open for others: the coordinator's switch of `PendingFramework::auto_spawn` to `broadcast_cutscene`; wave 5's comparison of `gemarkersDll_entrypoint_0` against `bt_game`'s registry.
