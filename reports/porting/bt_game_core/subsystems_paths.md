## Findings: bt_game_core::subsystems::paths (part `rest_paths_a`, wave 4b; from core2/1EAF950.c and core2/1EA1270.c)

Ported: 26 functions of `g2/paths.md`, in `paths/registry.rs` and `paths/follower.rs`:
`func_800C7FD4`, `func_800C8070` (`advance_parameter`, `advance_parameter_wrapped`),
`func_800D7400`, `func_800D740C`, `func_800D7418`, `func_800D743C`, `func_800D7460`, `func_800D87B0`,
`func_800D8800`, `func_800D7488`, `func_800D7520`, `func_800D7570`, `func_800D75DC`, `func_800D8648`,
`func_800D86F0`, `func_800D7708`, `func_800D8744`, `func_800D87D4`, `func_800D87EC` (registry.rs) and
`func_800D7754`, `func_800D7DE8`, `func_800D7908`, `func_800D7948`, `func_800D7E38`, `func_800D8070`,
`func_800D8588` (follower.rs, with the helpers `hold_follower`, `trigger_passed_nodes`, `tangent_angles`).
Not in this part: `func_800D8808` (F29) and F30 to F51 (the next part). The plan's core had no functions.

Verification: `paths.toml` (registry, 17 entries), `paths_stepper.toml` (2), `paths_follower.toml` (7); the
adapter `port_tests/src/subsystems_paths.rs` with the helpers `subsystems_paths_scene.rs` and
`subsystems_paths_follower.rs`; the test `port_tests/tests/subsystems_paths.rs`. All entries compare with 0
mismatches. Unit tests: 45 (views, G11 to G15, nudge, windows, registry functions).

### Per function

| Function | Cases | Traps / stops | Mismatches found |
|---|---|---|---|
| `func_800C7FD4`, `func_800C8070` | 500 each, with rings (last point = first) in a third | float trap of the evaluator (20, 16), the loop parameter stored before it | none (first run: `traps` missing in the spec) |
| `func_800D7400`, `func_800D740C`, `func_800D8800` | 400 | – | none |
| `func_800D7418`, `func_800D743C`, `func_800D7460`, `func_800D87B0` | 400, loader stubs logged | – | none |
| `func_800D7488` | 400; the heap's resize is a stub, the lists and count compared | – | none |
| `func_800D7520`, `func_800D7570`, `func_800D75DC` | 400; ids -1 to count - 1, parameters on node values (equal, 1.0) | – | none |
| `func_800D7708` | 400 | float trap path | none |
| `func_800D8648` | 400 | – | **the plan reads the copy the wrong way round** (see deviations) |
| `func_800D86F0` | 400, parameters below 0 and above 1 | – | none |
| `func_800D8744` | 400, both clocks | – | none |
| `func_800D87D4`, `func_800D87EC` | 400, slots 0 to 32 | – | none |
| `func_800D7754` | 1500, modes -1 to 9 | – | none |
| `func_800D7908`, `func_800D7DE8` | 600 | – | none |
| `func_800D7948` | 1500: tangent flags, focus (fixed and marker), follow, player, blend, window | stops in the follower tests only | first runs: pointer fields undeclared in the layouts (test fault) |
| `func_800D7E38` | 1500: both directions, end markers, offsets, answers 0/1/2 | G15 walks reported undefined | none |
| `func_800D8070`, `func_800D8588` | 1500 each: every wait, sequence, event, pod, wrap, node answer | – | none |

Traps: the stepper, the arc length and the angle functions end in the float-to-int trap on infinite
tangents; compared (`traps = "float_to_int"`). A stop of the port with a `paths: ` message (G11 to G15) is
undefined in the oracle (the original reads beside a list or through NULL there); the unit tests compare
those stops.

### Deviations from the plan

- **F21 `func_800D8648` (`move_to_path_start`)**: the port is `set_path_start(registry, id, &position)`, which
  copies the position over the path's first control point. Evidence: the assembly (`a0 = v0 + 20`, the
  path's point, `a1` the position; `func_800EE7F8` copies source to destination, first argument the
  destination), and the oracle. The plan says "the path's first point" written to a position. The next part's
  `start_path` (F43, `to_start`) therefore moves the path start to the actor, not the actor to the start; its
  doc must say so.
- **Bounds**: `set_orientation_mode`, `face_point`, `orientation_flags`, `trigger_nodes`, `set_follow_target`
  and the private helpers take `ActorWorld + PathState (+ PathLeafWorld)` instead of `PathsEnv` (more general;
  lets the unit tests use a small world). `PathsEnv` is declared in `registry.rs` (the plan's names
  `PathCalls`, `ProgressCalls`, `EngineWorldAdditions` are stand-ins that K0-D did not make).
- **The 4d up-calls** (loader entries, node events, script, intro's clock, sequence flag, pod's clock) are the
  methods of `PathLeafWorld`, declared in `registry.rs` by the caller (4d INTERFACE 5.2.4); `sequence_flag`
  returns a `GameFlag` (4d's plan says `i32`); `run_node` takes the path and the node index (the original
  passes two pointers). The coordinator maps them to the leaves when they are ported.
- **`advance_parameter_by`, `wrapped_step`** (pub(crate)) split F1 and F2 so that F19 can step a path that lies
  in the world's own state without a second borrow (the plan's `(world, &mut SplinePath)` forms are kept).
- **Follower accessor**: F33 is the next part's; this part has a private accessor with the same G11 stop.
  The next part adds the public `follower`/`follower_mut`.
- **New stops** beyond G11 to G15 (same status, DEVIATIONS rows in the fragment): a follow slot without a marker
  and a focus slot that needs a marker and has none.
- **F8 `register_path`** takes the values; the adapter reads the two handles' blocks.

### C lookups

The plan's rows give no bodies, so the C of every function was read (plan unclear; kind "plan unclear"):
`func_800D7948` (the field order of the stores, the clear of the window, the 9-bit angles, which focus view),
`func_800D8070` (the order of stores and of the node triggers, the mask test), `func_800D7E38` (end markers),
`func_800D8588`, `func_800D7488`, `func_800D8648` (the copy direction, confirmed in the assembly),
`func_80105494` (NULL for id 0). Gap in the plan: the copy direction of F21 (deviation above).

### Findings

- **[G, unknown]** G11 to G15 as the plan states, plus the two extra stops above; rows in `integration/deviations.md`.
- **[D]** `func_800D8648` copy direction (`decomp_notes.md`); K&R forms of `func_800D7488`, `func_800D7708`;
  `func_800D8588` calls `func_80105494()` without an argument.
- **[A]** `D_8011B920` is 0 in the build (the test compares the data word with `node_nudge()`); the port
  returns the constant. Q: R-1.10 treats an initialised data word as ROM content; propose it as an exception
  (value 0, no function writes it) or give `Paths` a field (needs K0-D).
- **[A]** The oracle cannot see a difference in bytes the port has no field for (path node ids, +0x08 of a path):
  they travel unchanged.
- **[Q]** The focus table has seven slots in the oracle (the loader makes seven); G14 (a number beyond the
  slots) cannot occur for a 3-bit field then; unit-tested with fewer slots.
- **[E]** The registry holds values, not handles (D-20); the handle table is a state block read for real
  (`func_8001B798`); `func_8001B710` is a stub in the oracle.
- **Glitch candidates / narrowed domains:** `trigger_nodes` takes directions +1 and -1 only (a literal in every
  caller; panic "paths: a node walk steps by 1 or -1"); `advance_parameter` panics for fewer than two points.
- **B-10**: switched off (`b10 = ...`) for the entries that take a parameter or point near zero: `func_800D7708`,
  `func_800D86F0`, `func_800C7FD4`, `func_800C8070` and the follower entries that blend angles; the values are
  progress parameters and authored positions, never near the smallest normal float (unreachable).

### Mutation check notes

First job (167 mutants): 26 survivors and 10 caught only by unit tests. Closed by cases: parameters and
speeds near the path ends (wraps, backward walks), axis-aligned paths (exact yaws), more rings, negative waits,
scripts of 1, flags that blend one angle, -1 reaching the three functions that test it (a stop there is now a
mismatch, not undefined), nodes beyond 1.0 (unit test). `sources_after_nodes` was split out of `advance_follower`
and is unit-tested, because the stubbed node events never change the follower's orientation bits.
Equivalent: a speed of 0 (never wraps or crosses nodes), a node at 1.0 against a t above 1.0, a wait of 0 set to 0,
the first-step rotation copy (the orientation overwrites it, except on a trap in between), the sum of the
steps' results (all steps of one call have a path or none). The mutant that makes a step ask for itself again
loops (timeout).

### Deferred entries closed

None (no entry names these functions).

### Runs

Oracle runs until green: 9 (spec errors: `traps`, allow lists, pointer layouts). Gate runs: see the final answer.

## Findings: bt_game_core::subsystems::paths (part `rest_paths_b`, wave 4b; from core2/1EDED00.c and `func_800D8808` of core2/1EAF950.c)

Ported: 22 of the 25 functions of the part, in `paths/follower.rs` (and `paths/registry.rs` for `func_800D8808`):
`func_800D8808` (`release_path_focus`), `func_80105410`, `func_80105438` (`init_path_followers`,
`free_path_followers`), `func_80105494` (`follower`, `follower_mut`), `func_801054D4` (`step_path`),
`func_8010556C`, `func_80105634` (`acquire_path_follower`, `release_path_follower`), `func_8010568C` (`has_path`),
`func_801056EC` (`set_path_parameter`), `func_8010573C` (`place_and_orient`), `func_80105834`, `func_80105854`,
`func_8010588C` (`follow_path`, `follow_path_to_end`, `follow_path_uncollidable`), `func_801058C4` (`start_path`),
`func_80105998` (`parameter_passed`), `func_80105A5C` (`at_path_end`), `func_80105A9C`, `func_80105AC4`,
`func_80105AE8` (`set_path_speed`, `path_speed`, `follower_parameter`), `func_80105B0C` (`path_yaw`),
`func_80105BAC`, `func_80105BE0` (`set_snap_to_floor`, `set_delete_at_end`). Dropped, as the plan says:
`func_800D7900` (empty), `func_800D8674` and `func_8010545C` (defragmentation, D-20).

Verification: the new specification `paths_actor.toml` (21 entries, `core2/1EDED00.c`) and the entry `func_800D8808` in
`paths.toml`; the arms are in `port_tests/src/subsystems_paths_follower.rs` (`actor_arm`), the scene's pool,
focus and pending-deletes write-back in `subsystems_paths_scene.rs`, the world's `PhysicsWorld` and
animation settings in `subsystems_paths.rs`; the test `tests/subsystems_paths.rs` runs the four specifications.
All entries compare with 0 mismatches. Unit tests: 84 in the paths module (G11, G12, G14, the pool, the motion block).

### Per function

| Function | Cases | Traps / stops | Mismatches found |
|---|---|---|---|
| `func_800D8808` | 400, index 0 to 7 | G14 not reachable in the oracle (seven slots) | none |
| `func_80105410` | 1500, the old pool present or NULL | heap: one allocation of the new block, compared with its bytes | none |
| `func_80105438` | 1500 | heap: one free; the global keeps its pointer | none |
| `func_80105494` | 1500, actors with and without a follower | – | none |
| `func_801054D4` | 1500: snap bit, delete bit, the step's cases | float trap of the angles (3); the move stub's log (actor, 0x6000) | none |
| `func_8010556C` | 1500: free slots chained in a random order, or none (the pool grows: new block, old freed) | – | none |
| `func_80105634` | 1500 | – | none |
| `func_8010568C` | 1500, both delete flags | – | none |
| `func_801056EC`, `func_8010573C` | 1500 each, parameters on the node values and outside 0 to 1 | G12 for -1 reported undefined (about 29 %) | one: a stored `-0.0` was not written back (adapter fault, compared by value) |
| `func_80105834`, `func_80105854`, `func_8010588C` | 1500 each | traps 4, 1, 1 | none |
| `func_801058C4` | 1500, paths -1 to count - 1, start flag both | -1 with the start flag on a follower without a path is undefined (9 %) | none |
| `func_80105998`, `func_80105A5C`, `func_80105A9C`, `func_80105AC4`, `func_80105AE8`, `func_80105BAC`, `func_80105BE0` | 1500 each | – | none |
| `func_80105B0C` | 1500 | G12 undefined (29 %) | none |

The first runs failed in the adapter only: the generated head link of the pool was random (walked as a chain), and
`below(0)` for an empty set of used slots.

### Deviations from the plan

- **N10 `path_steered` (F42)**: not declared. The bit `func_8010588C` sets (byte +0x2A, mask 4 of the marker) is bit 10
  of the marker's packed word, which stage F already names `touches_triggers` and `move_to` reads
  (`func_800EC058`'s `field_28`). The plan's "read by no function" is wrong. `follow_path_uncollidable` sets that bit
  directly (`MarkerPacked` has no setter for it; the coordinator may add `set_touches_triggers`).
  Evidence: C of `func_800EC058` (the marker view), `MarkerPacked` bit 10.
- **D-4b-6 (coordinator's note)**: `node_nudge()` is replaced by the field `Paths::node_nudge` (`false` by `Default`);
  the adapter sets it from the build's word (`[[rom]]` of the specification); part a's assertion that the port's constant
  equals the data's word is gone (the two are now the same value by construction).
- **`PathsEnv`** gets the supertrait `PhysicsWorld` (the plan's `StepsEnv`: `step_path` runs `move_actor`). The functions
  of the part use narrower bounds where they need less (`ActorWorld + PathState`, `+ EngineWorld` for the two that make
  a follower), as part a's did; `follower`/`follower_mut` take `ActorWorld + PathState`, not `PathsEnv`.
- **`start_path`, `acquire_path_follower`** are split into `begin_path`, `acquire_with` (private) so that the unit tests
  can run them without an `EngineWorld`; `with_motion` is the private seam of the move step's `Motion` (Q-4b2-25 (a)).
- **F31 `free_path_followers`** leaves `followers` as `None`; the original keeps the stale pointer (glitch candidate row).
- **F51 `set_delete_at_end`** takes the plan's `bool`; the original's `int` is stored into a one-bit field (low bit);
  the oracle input is 0 or 1 (no caller exists, `func_80105BE0` has none in the decompilation).
- **F37 `has_path`** `delete_if_not` is a `bool` (the original's `int`; callers pass literals, not checked; the oracle gives 0 and 1).

### C lookups

`func_80105494`, `func_801054D4`, `func_8010556C`, `func_80105634`, `func_8010568C`, `func_801056EC`, `func_8010573C`,
`func_8010588C`, `func_801058C4`, `func_80105998`, `func_80105B0C`, `func_80105BAC`, `func_80105BE0` and
`func_800D8808` were read (kind "plan unclear": the plan has no bodies). They showed: the bit-field widths of the
stores (one-bit fields take the low bit), `func_80105BAC`'s `u8` store, the orientation flags of `func_8010573C` and
`func_80105B0C` being tested for 0x100 and 0x200 only (the turned tangent, F54 with `forward = false`), the K&R calls
without an argument, and the marker bit of `func_8010588C` (deviation above). `func_800EC058`'s marker view was read
to name that bit.

### Findings

- **[G, unknown]** G11 for the nine follower getters and setters, G12 for the three that place or read the tangent on the
  follower's path and for `start_path`'s start flag, G14 for `release_path_focus`, and the stale pool after
  `free_path_followers`; all glitch candidates with unique messages (`paths: <function> on an actor without a follower`,
  `paths: no path <id>`, `paths: focus <n> beyond the slots`, `paths: no follower pool`); rows in `integration/deviations.md`.
- **[D]** the marker bit, one-bit field stores, K&R forms (`integration/decomp_notes.md`).
- **[A]** The oracle cannot see a stale link in a slot in use or the bytes of a free slot beyond its link (the adapter
  writes none); `func_80105410`'s replaced pool is lost in both (no observable). The motion block is compared as bytes
  (the stub leaves it alone); the write-back of a changed motion is checked by a unit test (`with_motion`).
- **[A]** `D_801275E0` is a state word (0 to 3 and 254, 255); only its low bit counts.
- **[Q]** Add `MarkerPacked::set_touches_triggers` (or name the bit for F42) in stage F's markers; none is declared here.
- **B-10**: switched off (`b10 = ...`) for the entries with a parameter, a position or a time (`func_801054D4`, `func_801056EC`,
  `func_8010573C`, `func_80105834`, `func_80105854`, `func_8010588C`, `func_801058C4`, `func_80105B0C`), as part a's follower
  entries: progress parameters and authored positions, never near the smallest normal float.
- **Missing declarations / service methods added:** none (`PhysicsWorld::move_actor` and `EngineWorld::animation_settings`
  are on main). The adapter's world implements `PhysicsWorld` with `move_actor` as the stub of `func_8010B990`.

### Mutation check notes

First job (85 mutants): 76 caught, 1 timeout, 3 caught only by unit tests, 4 survivors, 1 build error.
- `b06` (a no-op control) and `b62` (`parameter_passed`: `previous < current` against `<=`; equal parameters return
  before) are equivalent.
- `b25` (the follower id masked to 8 bits instead of 12): equivalent for the oracle's pool of five slots; closed by the
  unit test `a_follower_id_is_the_whole_slot_up_to_twelve_bits` (a pool of 300).
- `b60` (`start_path` never makes a follower): a gap of the adapter, which reported the port's stop as undefined. The
  adapter now reports a stop of `start_path` for a missing follower as a mismatch; re-run.
- `b26` (release erases another slot) loops (timeout): caught.
- `b47` did not compile (type annotation): rewritten; it then survived because the scene's markers had no packed bits (the
  collidable bit was already clear): the test now gives every marker random packed bits (+0x28), and the mutant is caught.
  Second and third jobs (3 and 4 mutants) closed `b25`, `b60`, `b47`; `b15` stays unit-only.
- Caught only by unit tests: `b15` (the motion block is not stored back: the stub leaves the block alone, so the oracle
  cannot see it; unit test `the_move_step_runs_on_the_motion_of_the_local_block`), `b31` (a follower path id of -2 or
  below: the scene's ids are -1 or registered, a field of 10 bits may hold others; unit test), `b68` (`t >= 1.0` against
  `== 1.0`: followers in the scene never exceed 1; unit test).

### Deferred entries closed

None.

### Runs

Oracle runs until green: 5 (adapter faults; 1 mismatch for `-0.0`). Gate runs: see the final answer.
