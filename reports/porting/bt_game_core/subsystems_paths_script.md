## Findings: bt_game_core::subsystems::paths::script and ::node_events (from overlays/gl/spline/{cs,funcs,node}.c; wave 4d l8)

The path scripts and the node events: 10 functions (`glsplinecs` 6, `glsplinefuncs` 2,
`glsplinenode` 2; `glsplinecs_entrypoint_0` and `glsplinenode_entrypoint_0` are one
function, `jiggy_count_hook`), 1 trait (`PathScriptServices`) and the decoded asset
(`PathScripts`, `PathScriptCommand`, `ScriptOp`), the node words' views (`NodeControl`,
`NodeAnimation`, `NodeAction`, `NodeLink`) and `NodeEventTables`.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `glsplinecs_entrypoint_0` | `jiggy_count_hook` | 8000 | 0 | 0 |
| `func_8080002C_glsplinecs` | `set_window_angles` | 8000 | 660 | 0 |
| `func_80800228_glsplinecs` | `set_window` | 8000 | 0 | 0 |
| `func_80800310_glsplinecs` | `set_window_speeds` | 8000 | 0 | 0 |
| `func_808003A8_glsplinecs` | `animation_controller` | 8000 | 0 | 0 |
| `glsplinecs_entrypoint_1` | `run_script` | 8000 | 3 | 0 |
| `glsplinefuncs_entrypoint_0` | `find_node` | 800 | 0 | 0 |
| `glsplinefuncs_entrypoint_1` | `spawn_path_follower` | 800 | 0 | 0 |
| `glsplinenode_entrypoint_0` | `jiggy_count_hook` | 4000 | 0 | 0 |
| `glsplinenode_entrypoint_1` | `run_node` | 4000 | 8 | 0 |
Total 57,600 cases, 0 mismatches; 570 cases are undefined in the port (glitch candidates,
below) and not compared.

- **\[A\]** The scripts asset is decoded once (`PathScripts`): the command that starts at every
  word (a follower's command index is any word) and the programs. The original decodes
  the words at every run.
- **\[A\]** The callees outside the paths are one narrow trait, `PathScriptServices`, with the
  concrete world forwarding each method to the function it is named after; the oracle
  makes each a stub. The dialog, the deferred spawn and the intro text receive their
  hooks as function pointers (`jiggy_count_hook`, `spawn_path_follower`); the unit tests
  compare each pointer by identity.
- **\[A\]** The actor the original takes as a pointer or a word is an `ActorIndex`.
- **\[A\]** A store into a bit field keeps the low bits of the value: the setters narrow.
- **\[E\]** The oracle's stubs answer every call alike (one value per stub per case): the
  scripts' calls that depend on an earlier answer are unit-tested instead.
- **\[B\]** None. The float traps of `set_window_angles` (pitch to `u32`) are in the
  specification (`float_to_int`).

### Deviations from the plan

- The plan's `PathScriptServices` was open between a trait and a deferral; a narrow
  trait was chosen (nothing is deferred).
- `IntroPlacement` on main knows only `Top` and `Bottom`; the trait passes `placement: u8`
  (= 2, the original's third style).
- `ActorFade::set_fade` is not on main: `script.rs` has its own helper `set_fade`
  (a fade state plus the speed and 0 in the actor's first two local words).
- The lifecycle bits 18 and 19 have no names on main: `script.rs` has own setters.
- Small edits outside the two files: `paths.rs` re-exports the node views and `PathScripts`
  and declares the test modules; `follower.rs` made `bit_field`, `with_field` and
  `with_flag` `pub(crate)`.
- Trait changes found by the oracle: `cube_prop_position(prop, slot)` takes the slot,
  `set_main_player_model_byte` takes a `u16`, `show_intro_text` takes the index as `u16`
  (the original passes the whole word, the callee uses 16 bits).
- `set_window_speeds` is specified for `quarters >= 1`: 0/0 traps on the console (invalid
  operation) where Rust yields NaN (DEVIATIONS row).
- `set_window_angles`, `set_window`, `set_window_speeds` and `animation_controller` are `pub`
  (the plan had them private): the oracle needs an entry for each.
- `glsplinecs_entrypoint_0` and `glsplinenode_entrypoint_0` are one Rust function; the oracle
  candidate picks the original's resident jump stub by the original's name.
- The specifications name no primary `overlay`: all their overlays are listed in `overlays` (relocated).
  The relocation sweep (`i20_further_overlays`) loads the primary overlay alone, and the calls of these
  functions into the other overlays do not resolve there (the first gate runs found it).
- The oracle's test is three specifications (one per TU) driven by one hand-built-case
  test; the scripts are synthetic objects built in `populate`.

### C lookups

The plan has the signatures and the opcode table; the C of `cs.c` (the switch and the
long commands), `node.c` and `funcs.c` was read in full to write the bodies, and
the decompiled `func_800D7E38` (the root's node walk) for the return value's use.

### Glitch candidates and narrowed domains

| Id | Panic message starts with | Where | DEVIATIONS row |
|---|---|---|---|
| G3 | `paths: script` | a script beyond the recorded programs (`PathScripts::program`) | 1 row |
| G7 | `paths: command 21 names`, `paths: a node jumps` | command 21; a node's jump to a node no path has | 2 rows |
| G8 | `paths: a window ends` | a window whose end node the path's list lacks (`run_node`) | 1 row |
| G9, G10 | `paths: command 36` | the deferred spawn: node on no path, no actor, actor without follower | 1 row |
| G11, G14, G15 | `paths: focus`, `... on an actor without a follower`, `paths: command ... names the empty follow slot` | follow slots, actors without followers, empty slots | 1 row |
| G12 | `paths: barrier` | a barrier of 0x80 or more | 1 row |
| G13 | `paths: command 11 frees` | command 11 with the id 0 and no focus slot | 1 row |
| G16 | `paths: script ... has no command`, `paths: command ... has words` | no end marker or words behind the asset | 1 row |
| G17 | `paths: a script runs its commands without an end` | command 42 restarts the script at the time 0 again and again: the original hangs, the port stops after four runs of every word of the asset (found by the oracle at 8000 cases) | 1 row |
| - | `paths: a window on a follower without a path`, `paths: a speed window ...`, `paths: no path -1` | a follower on no path | 1 row |

Reproduced original behaviour (DEVIATIONS rows, unit-tested): R1 (command 43 saves the
running actor's start time), R2 (a spawn at a node without angles takes -9999 as yaw and
target pitch), R3 (the travel kinds that keep the speed's sign leave -0.0 and NaN),
R4 (command 11 without an actor and a prop sets the slot without taking it).

Narrowed domains: `quarters >= 1` of `set_window_speeds`; node ids, jump values and event
ids drawn from the nodes of the paths in the scene (otherwise 40 % of the draws were
glitch cases); a scene's current path inside the count. The undefined cases of the last
oracle run: `set_window_speeds` 126, `run_script` 53, `spawn_path_follower` 70,
`run_node` 321, 0 in the others.

### Declarations

`ScriptTiming`, `ScriptOp`, `PathScriptCommand`, `ScriptProgram`, `PathScripts`, `NodeTarget`
(`script.rs`) and `NodeControl`, `NodeAnimation`, `NodeAction`, `NodeLink`,
`NodeEventTables`, `NodeOutcome` (`node_events.rs`) in `integration/types.toml`; they
complete 4b's provisional declarations of the same names (module changes to the two
files). Missing: none.

### Deferred entries closed

None.

### Helpers

`port_tests/src/subsystems_paths_script.rs` has `SPEC`, `SPEC_FUNCS` and `SPEC_NODE`; no
src module without a `pub const SPEC: `. `subsystems_paths_scene.rs` (4d l8's scene) was
extended: `write_back` returns the barriers, the path subtype byte, the focus fixed bit
and the focus positions and markers.

### Files and fragments

- `crates/bt-game-core/src/subsystems/paths/script.rs`, `node_events.rs`, the tests
  `script_tests.rs`, `node_tests.rs`, `test_support.rs`; edits in `paths.rs`, `follower.rs`
- `verification/specs/bt_game_core/subsystems/paths_script.toml`, `paths_script_funcs.toml`,
  `paths_node_events.toml`
- `port_tests/src/subsystems_paths_script.rs`, `subsystems_paths_scene.rs`,
  `port_tests/tests/subsystems_paths_script.rs`
- fragments: `lib_rs.txt`, `mapping.toml`, `types.toml`, `deviations.md`, `decomp_notes.md`

### Runs

Oracle: 14 runs for the unit (w5-o0001 to w5-o0014; the last, on the final tree, green at the
full counts above; o0010 found the endless restart, G17). Unit tests: 229 in
`subsystems::paths`, all green. Gate: GATE_PENDING.

### Mutation check

568 mutants of `script.rs` and `node_events.rs` (comparisons, arithmetic, constants, bit-field
widths, conditions, removed calls, hook rows), generated once by `scripts/make_mutants.py`;
tried against the oracle test (two targets: the script functions, the node functions) and the
unit tests. The first round (w5-0001, 575 mutants) gave 483 caught by the oracle, 4 timeouts
(loops: `||` to `&&` at the hold test, the command index step, the removed index store), 62
caught by unit tests only, 16 survivors and 10 mutants that do not build. The 10 were dropped
(`|` to `&` in match patterns, `+` to `-` in the trait bound, `<` after a cast, the two hook
swaps between functions of different types) and three appended in their place (the dialog
hook removed in `script.rs` and in `node_events.rs`, the strict clock comparison). The oracle
test then ran with its full counts (8000 and 4000 cases; the first round capped them at 400),
which caught more of the 62; two rounds on the rest followed (w5-0002, w5-0003, 81 mutants
each), and a last round on the final tree.

Final state of the 568: 540 caught by the oracle, 4 loops (timeouts), 13 caught by unit
tests only, 11 equivalent, 0 survivors, 0 not applied, 0 build errors.

Caught by unit tests only (a spec domain the oracle's draws do not leave, or a field width
that no draw widens):

- `FOCUS_SLOTS` 7 to 8 (`script-1`): the case's table has exactly seven slots; the eighth is
  read beside it. Unit test `a_placement_with_all_slots_taken_changes_no_slot`.
- `set_travel_mode` and `set_yaw_start` widths (`script-91`, `script-95`): the oracle stores
  only values inside the field; the setters keep the low bits (unit test
  `the_setters_keep_the_low_bits_and_leave_their_neighbours`).
- A program of another timing than 0x10005 and 0x10006 (`script-166`): the asset of the game
  has no such program; unit test `a_program_of_an_unknown_timing_runs_no_command`.
- The masks of the follow, start and spawn arguments (`script-255`, `script-330`,
  `script-351`, `script-355`): the oracle's arguments have no bits above the field; unit
  tests `a_follow_command_names_the_slot_and_clears_the_rest`,
  `a_script_started_on_the_actor_itself_goes_on_at_its_second_word`,
  `a_spawn_puts_the_actor_on_the_node`.
- `find_node` with the current path -2 instead of -1 (`script-344`): a path of the case is
  never -2 (G: the registry has no such path); unit test
  `a_node_is_found_on_the_current_path_first`.
- Two widths of the control word's views (`node_events-372`, `node_events-386`): the
  blend and flag bits read beside the used ones; unit test
  `a_control_nodes_words_split_where_the_original_does`.
- The speed-class table's length (`node_events-457`): the unit tests do not build with a
  nine-element array.
- A fade of 0 quarters (`node_events-478`): the oracle's draws leave the fade speed 0
  nearly never; unit test `a_fade_of_one_quarter_has_a_speed_and_one_of_none_has_none`.

Equivalent (11, marked `expect = "equivalent"`): a field that ends at bit 31 made one bit wider
(`script-79`, `script-83`, `script-85`, `script-93`, `node_events-368`, `-384`, `-392`, `-394`,
`-416`, `-426`, `-436`); the wider mask only adds bit 32, which the 32-bit word does not have.

