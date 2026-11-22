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
