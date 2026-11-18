# Plan: bt_game_core::subsystems::paths::{script, node_events} (from overlays/gl/spline/cs.c, funcs.c, node.c, decomp dd255b2)

Group L8, unit U4. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

Two leaves of 4b-2's `paths` root (R-leaf). **node_events**: what a path
node does to the actor that passes it (the root's `trigger_nodes` calls it
per node). An *action node* starts a script, fades the actor, opens a
scripted dialog or sets a game flag, then may jump the actor to another
node; a *control node* sets the follower's wait, animation, orientation
mode, travel direction, speed class and its interpolation window. **script**:
the path scripts, programs of timed commands in the level's scripts asset
(the loader, U3, decodes the asset once into `PathScripts`, T7 to T9);
the root's `step_follower` runs an actor's script once per step. 44 commands: the follower's holds and
angles, animation, flags, spawns, dialogs, fades, other actors' scripts.

Shape: free functions over the world (the follower is the root's
`PathFollower`, the registry the root's `PathRegistry`); one ROM table
(`NodeEventTables`, a field of the root's `Paths`). This unit names the
fields of the root's records that only L8 reads (the root's "L8's").

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_glsplinecs_entrypoint_0`, `_glsplinenode_entrypoint_0` (the dialog leaf, as a hook) | – | `collected_count(1)` (`func_800D035C`) | none | the callee's result returned [D] | none | – | the hook's three words unused | – |
| C2 | `func_8080002C` (C6, command 38) | w follower `angles` (yaw start, yaw end, pitch start), `blend` (pitch end); actor target yaw, target pitch | bt_core's float truncation | **the rotation's yaw to 9 bits, then (after two stores) the pitch** | the angles as 9 bits of the truncated float | `as u32`, masked | – | – | – |
| C3 | `func_80800228` (C6: 38, 39) | w follower `blend` (mode, on-clock), `window_start`, `window_end` | – | none | – | none | timing `PARAMETER` or `CLOCK` (else only the mode) | – | – |
| C4 | `func_80800310` (C6: 39) | r follower `speed`, path; w `start_speed`, `end_speed` | bt_core `arc_length_between` | none (a time of 0 quarters divides to ±inf or NaN) | – | none | – | – | – |
| C5 | `func_808003A8` (C6) | the actor's animation controller | 4a group 1 `of_actor`, `acquire_animation`; `reset` | none | – | none | – | – | – |
| C6 | `_glsplinecs_entrypoint_1` (the root's `func_800D8588`) | rw follower (all of `head`, `start_time`, `saved_elapsed`, `t`, `speed`, `animation_duration`, `wait`, `options`, `holds`, `cap`, the window); rw registry `script_variables`, `follow_targets`, `focus`; w actor position, target angles, lifecycle bits 19 and 18, behaviour bits 3..0, presentation bits 17..16 and 11..9, the inline block's words 0 and 1 | C1 to C5, C9, C10; `cached_asset` (the call: its log and the cache's ages; the port reads the decoded `PathScripts`); see §7 per command | C2's; **G3, G7, G11 to G16** | the 16-bit argument as the original masks it per command | the holds' fields (`event` 8 bits, `sequence` 9, `wait_mode` 4): `wrapping_add`, masked | follower's script 1 to the program count (data); its command index any word | the scripts asset as an `asset` input (real assets); the adapter builds `PathScripts` with U3's F15 | – |
| C7 | `_glsplinenode_entrypoint_1` (the root's `func_800D7E38`) | as C6 for the node's fields; r `NodeEventTables` | C1, C9; `store_progress_flag`, `start_script_dialog`, `sequence_animation`, the controller's calls, `set_playback_type`, the root's `set_orientation_mode`, `speed_to_end`, `path`; `arc_length_between` | **G7, G8** | as C6 | as C6 | a node of the path's list | – | the result's other values (only 0 or 2) |
| C9 | `_glsplinefuncs_entrypoint_0` (C6: command 21; C7; C10) | r registry paths and nodes | bt_core `spline_path::position` | none | the yaw and pitch as floats of the 9-bit fields; −9999.0 without | none | `id` an 11-bit node id; `current` a path id or −1 | the five outputs as `NodeTarget` (O6) | – |
| C10 | `_glsplinefuncs_entrypoint_1` (the deferred calls, queued by command 36) | w the new actor's follower (path, `t`), target pitch, pitch, behaviour bit 4; follow target | C9; 4a `spawn_at_point`; the root's `follower_mut`, `set_follow_target` | **G9, G10**; the yaw's float to `i32` (never out of range: 9 bits or −9999) | – | none | the words as command 36 queued them | the deferred call's words | – |

**Exceptions.** O6: C9 returns `Option<NodeTarget>` instead of five
pointers (the original writes the two −9999 markers before the search
and the rest only when found: with `None` the callers that read the rest
are G rows). O7: C6 runs its commands in order, each command's stores in
the original's order; C2 stores the yaw start and the yaw end before the
pitch's conversion (O9). O8: none. O9: C2's stopping input is a
rotation pitch of NaN or out of the 32-bit range with a finite yaw: the
case compares the follower's yaw fields written and the rest unchanged.

**[D] forms.** C1 has no `return`; the original returns the value the
callee left (to confirm by the oracle). `_glsplinenode_entrypoint_1`'s
actor is a union of pointer and word. `_glsplinefuncs_entrypoint_0` and
`_1` are K&R; `_1` receives the deferred call's three words and reads its
third as the path index (declared as a record pointer).

**G rows** (panic with a unique message, a DEVIATIONS row each,
reachability unknown unless said: glitch candidates; Q-4dL8-5). Domain
(the case checks, P1-22): G3, G7 to G16 unsettled; they rest on the
maps' path node props and the script assets' commands (one walk of
each would settle them):
- **G3** (with U3) a follower's script beyond the recorded programs.
- **G7** a jump (an action node's value, command 21) to a node id no path
  has: the original stores its uninitialised locals (path, `t`, position).
- **G8** a window whose end node is not in the path's list: the original
  reads the record behind the list.
- **G9** command 36's node id is on no path (uninitialised locals in C10).
- **G10** command 36's spawn gives no actor, or the new actor has no
  follower: the original writes through a null pointer.
- **G11** a slot beyond the follow-target table (commands 34, 35, 37 with
  16-bit slots; 10, 42, 43, 44 with 6-bit slots; the table has 33): the
  original reads or writes the registry's fields behind it.
- **G12** a barrier index of 0x80 or more (commands 32, 33).
- **G13** command 11 with id 0 on a follower without a focus slot: the
  original clears the bit of the slot before the first.
- **G14** commands 10, 42, 43, 44 on an actor without a follower (null).
- **G15** command 34 or 35 on an empty follow-target slot (null marker).
- **G16** a program without an end marker, or a command index whose
  words lie behind the asset (the original's reads leave the asset):
  `PathScripts::command` panics for a word without a decode, and a
  `ScriptOp::Truncated` command panics when it runs.

Reproduced defined behaviour (category G, a DEVIATIONS row each, no
change): **R1** command 43 saves the paused actor's elapsed time from the
*running* actor's start time; **R2** command 36's spawn takes −9999 as
the yaw and the target pitch when the node has no angles; **R3** a
travel kind that "keeps" the speed's sign leaves −0.0 and NaN as they
are (the original negates only below 0); **R4** command 11 with no actor
and no prop of the id sets the follower's focus slot without taking it.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_808009B0_glsplinenode` | initialised data | `NodeEventTables::speed_classes: [i16; 8]` (T5), ROM content loaded by `bt_game`'s loader; a field of the root's `Paths` (Q-4dL8-8) |
| registry +0x000..+0x0FF | the root's `script_variables` | named here: +0x000 the **barriers** (0x80 counters), +0x080 their start values (Q-4dL8-11) |
| registry +0x100 | the root's `follow_targets` | the scripts' **actor slots** as well (commands 34 to 37, 42 to 44); slot 0 is "the actor itself" for every command but 37 |
| registry +0x1A4 | the root's `focus` | command 11 takes and frees slots |

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/script.rs`, `node_events.rs`:

- **T1 `ScriptTiming(pub i32)`** [fixed, O2]: `CLOCK` (times in path-clock
  ticks since the script's start), `PARAMETER` (times in 4,000,000ths of
  the follower's parameter). Any other first word: no command is ever due.
- **T2 `ScriptOp`** [fixed; ARCHITECTURE §4.6 "an enum per opcode set",
  R-4.8]: an enum of the 44 opcodes with their arguments and extra words
  (`PlayAnimation { animation, duration }`, `AngleWindow { angles,
  end_time }`, …), `End` (the opcode word 2), `Other { opcode }` (no
  effect: the original's `switch` has no default) and `Truncated {
  opcode }` (extra words behind the asset: G16).
- **T7 `ScriptCommand { time, op }`** [fixed]: the command that starts at
  a word, with `decode(words, index)` (F17, the parsing layer).
- **T8 `ScriptProgram { start, timing, starts_b_spline }`** [fixed].
- **T9 `PathScripts { commands: Vec<Option<ScriptCommand>>, programs }`**
  [fixed]: the command at every word of the asset (`None` where its time
  or opcode word lies behind the end), with `command(program, index)`
  and `timing(program)`; held by the root's registry (Q-4dL8-8 (d)).
- **T3 `NodeTarget { path, t, position, yaw, pitch }`** [preferred].
- **Node views (for the root's `PathNode`, Q-4dL8-11)** [fixed]:
  `NodeControl` (+0x04), `NodeAnimation` (+0x08, with `path_index()` as
  its low byte), `NodeAction` (+0x0C), `NodeLink` (+0x10); newtypes over
  the word with the accessors of §8. Two views where the original has a
  union (the action view and the control view of +0x04, +0x0C, +0x10).
- **T5 `NodeEventTables { speed_classes: [i16; 8] }`** [fixed, R-1.10].
- **T6 `NodeOutcome { Stayed, Jumped }`** [fixed]: the original's 0 and 2.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_glsplinecs_entrypoint_0`, `_glsplinenode_entrypoint_0` | `jiggy_count_hook` | merged (one body in two TUs) [D] | C1 | fixed |
| F2 | `func_8080002C_glsplinecs` | `set_window_angles` | ported | C2 | fixed |
| F3 | `func_80800228_glsplinecs` | `set_window` | ported | C3 | fixed |
| F4 | `func_80800310_glsplinecs` | `set_window_speeds` | ported | C4 | fixed |
| F5 | `func_808003A8_glsplinecs` | `animation_controller` | ported | C5 | fixed |
| F6 | `_glsplinecs_entrypoint_1` | `run_script` | ported (split: F7 to F10) | C6 | fixed |
| F7 | – | `run_command` | helper (the `switch`; the long commands in their own `fn`s by the porter) | C6 | preferred |
| F8 | – | `script_target` | helper (slot 0 or the slot's actor; 10, 42, 43, 44) | C6 | preferred |
| F9 | – | `focus_on` | helper (command 11) | C6 | preferred |
| F10 | – | `save_elapsed` | helper (seven commands) | C6 | preferred |
| F11 | `_glsplinenode_entrypoint_1` | `run_node` | ported (split: F12 to F14) | C7 | fixed |
| F12 to F14 | – | `run_action_node`, `run_control_node`, `open_window` | helpers | C7 | preferred |
| F15 | `_glsplinefuncs_entrypoint_0` | `find_node` | ported, O6 | C9 | fixed |
| F16 | `_glsplinefuncs_entrypoint_1` | `spawn_path_follower` | ported (a `DeferredHook`) | C10 | fixed |
| F17 | – | `ScriptCommand::decode` | helper (the parsing layer; U3's F15 calls it at every word) | C6 | fixed (R-4.8) |

Counts: 10 originals (6 + 2 + 2); planned 9 items for 10 (F1 merged);
merged 1, split 2 (F6, F11), deferred 0, dropped 0; 8 helpers.

## 6. The cut

Files `subsystems/paths/script.rs` (F1 to F10, F15, F16) and
`subsystems/paths/node_events.rs` (F11 to F14, T1 to T6 of the node).
`_glsplinecs_entrypoint_1` (390 lines) becomes F6 (the hold test, the
resume, the loop, the end) over F7 (the dispatch) with the commands that
take more than a few lines in private functions (14, 21, 40, 41, 42, 43,
10, 11, 32, 38, 39); F7 stays a `match` of one line per short command.
`_glsplinenode_entrypoint_1` (189 lines) becomes F11 over F12, F13, F14.

## 7. Idioms

- **The program (F6, F17).** In the asset a program is word 0 the timing,
  then commands of a time word and an opcode word (opcode in bits 31..16,
  argument in 15..0), some with one or two words more; the end marker is
  an opcode word equal to 2. F17 decodes these at load (U3's F15, at
  every word); F6 calls `cached_asset` as the original does and reads
  `PathScripts::command(script, index)`. The follower's `command()` is the
  word index of the current command's time (0 is read as 1); the loop
  adds 2 plus the command's extra words. Any word can be a command's
  start: command 42 on the actor itself sets its index to 0 and the loop
  then adds 2, so the old program goes on at word 2 (its first command's
  opcode word read as a time) and the new program starts there in the
  next step; hence the decode at every word.
- **The holds.** A wait (`wait` ≠ 0.0), a wait mode, a sequence, a
  barrier (`event`), or a pod time (`cap` > 0.0) stop the script before
  and between commands. Leaving a hold: a saved elapsed time other than
  0.0 moves the start time to the clock minus it (`CLOCK` only) and is cleared.
- **Due.** `CLOCK`: the command's time (an integer) ≤ clock − start
  time, compared as floats. `PARAMETER`: time / 4,000,000 ≤ `t`.
- **The end.** Where the loop stops at the end marker: script 0, command
  0, start time 0, saved elapsed 0.
- **Per command** (argument `a`, the next words `w2`, `w3`): 7, 8 the
  target yaw or pitch to `a` unless the follower faces the player, follows
  a slot or has a focus, and only with its yaw (pitch) interpolation; 9
  the root's `set_orientation_mode`; 10 the target's follow slot (bits
  11..6), focus, faces-player and both interpolations cleared; 11 F9; 12
  the speed class; 13 lifecycle bit 18 = `a ≠ 0`; 14 the animation
  (`sequence_animation(a, false)`, L2's `suppress: bool`, P2-106; duration `w2`/4,000,000, direction forward,
  started, timer 0.00001); 15 the transition duration `w2`/4,000,000; 16, 17
  playback type 1, 2; 18 the root's `speed_to_end(path, t, a)` into the
  speed; 19 the wait `a`/4 s (save); 20 the wait mode `a` − 0x69 (save); 21
  F15 and the actor to it (G7); 27 the sequence flag of `a` & 0x3FFF stored
  with bit 14; 28, 29 the sequence hold `a` + 1, reset bit 0 or 1 (save); 30
  sets the timed spline's branch flag (`BRANCH_FLAG`, U2); 31 the pod time
  `a`; 32 the barrier `a`: decremented unless 0, the hold `a` + 1 (save); 33
  the barrier back to its start value; 34 deletes the marker (self or the
  slot's); 35 the same and the main camera's mode 2; 36 defers F16 with
  `a`, `w2`, the follower's path; 37 the slot `a` names this actor; 38
  F3 (mode 1, end `w3`), then F2 (`w2`); 39 F3 (mode 2), then F4 (`w3`,
  `w2`); 40 the fade (the sign of `a` as a 16-bit number: below 0 out,
  above 0 in, 0 none; speed |a|/4; progress 0); 41 the scripted dialog
  (`a`, `w2`'s bits 29..24, 15..0, 19..16, hook F1); 42 the target's
  script `a` & 0xFFF from the clock (the slot in bits 15..12); 43 the target's
  wait 1,700,000 s (save, R1); 44 the target's wait 0; 45 the path's
  subtype (`a ≠ 0`); 46 the main player's model byte; 47 the main player's
  control lock (`a` ≠ 0: 0, else 2); 48 lifecycle bit 19 = bit 0 of `a`; 49
  the alpha (fade stopped); 51 an intro text (style `a`); 52 sets game flag
  0; 53 the main camera's near override (5.0 or 0.0); 54 presentation bits
  11..9; 55 behaviour bits 3..0; 56 the root's `set_delete_at_end` with bit
  0 of `a` (the root's `bool`; the original's field is one bit).
- **The node (F11).** Action node (`NodeAction::is_action`): kind 0 starts
  the node's script (if any) from the clock; kind 7 sets the fade if the
  link says so (direction from bit 31 of +0x04, speed from bits 30..16)
  and opens the scripted dialog if the action says so; kind 6 stores the
  game flag of +0x04's high halfword as 1; then a non-zero value jumps the
  actor to that node (F15: path, `t`, position, and the yaw and pitch where
  the node has them: rotation and target angle), result `Jumped`. Control
  node: the wait or the wait mode; the animation (`sequence_animation`, the
  duration in quarters, direction forward, started); the orientation mode;
  the travel by kind (2, 3 one-way: the speed's sign forced positive or
  negative as the original does it (R3), playback `Once`; 4, 5 the same with
  `Loop`; 6 travel mode 2 only); the speed class from `speed_classes`;
  holds bit 28 from the link; the speed to the end; the window towards the
  end node (blend bits, on-clock 0, the window's two times; with blend bit
  0 the angles of both nodes and the actor's rotation and target angles to
  the start ones; with blend bit 1 the speeds from the speed to the arc
  length to the end over the end node's time); finally, unless the
  follower faces the player, follows or has a focus, the target yaw and
  pitch to the node's where it interpolates them.
- **find_node (F15).** The node whose link id equals `id`: on `current`
  first, then the other paths by id; the position is the path's point at
  the node's `t` (`spline_path::position`); yaw and pitch only for a
  control node with orientation mode 7.

## 8. Names (ids N)

| Id | Original | Name | Owner |
|---|---|---|---|
| N1 | registry +0x000, +0x080 | **barriers**, **barrier start values** (`script_variables`' two halves) | L8 (for 4b-2, Q-4dL8-11) |
| N2 | follower head bits 23..11 | `command()`: the word index of the current command | L8 (the root's provisional name kept) |
| N3 | follower +0x04, +0x08 | `start_time`, `saved_elapsed` (kept) | L8 |
| N4 | follower +0x1C; options 31..17 | `animation_duration`, `animation()` (kept) | L8 |
| N5 | follower holds bit 28 | **`node_link_bit()`**: the last control node's link bit 8 (written, no reader found) | L8 (NEW) |
| N6 | follower holds bits 27..26 | **`travel_mode()`**: 0 one-way, 1 looping, 2 the kind 6 | L8 (NEW) |
| N7 | node words | `NodeControl`, `NodeAnimation`, `NodeAction`, `NodeLink` and their accessors (§4) | L8 (for 4b-2's `PathNode`) |
| N8 | `PathFocus::unknown_00` | the bits besides `in_use` and `fixed`: written by no function of L8 (command 11 sets the two bits only) | 4b-2 |
| N9 | node kinds | **action node**, **control node**; **timed node** (the loader's bit) | L8 |
| N10 | the opcodes | `ScriptOp`'s constants (`script.rs`) | L8 |
| N11 | presentation bits 17..16, the inline words 0, 1 | the **fade** state, speed and progress (4a group 1's fade kit) | 4a group 1 (Q-4dL8-12) |

## 9. For the specification and the adapter

- **ROM content:** the scripts asset (every level's, `asset` input) and the
  loader's offsets; the case picks a follower with each program and
  clock and parameter values around each command's time.
- **Raw fields:** the follower's words at random (holds, options, head:
  the command index any word of the program, inside the asset), the
  registry's barriers and slots random; arguments over the full 16 bits
  for the commands whose domain is data (G11, G12 as unit tests); command
  42 with slot 0 and the actor's own script (the restart at word 2).
- **Thresholds:** due exactly at the time and one tick before; `wait` 0.0
  and −0.0; `cap` 0.0, −0.0, NaN; the speed's sign at ±0.0 and NaN (R3).
- **O9 case:** C2 with a NaN pitch.
- **Stubs:** every callee outside the paths module is a stub with its
  arguments logged (4a, 4b, 4c, L2, L4); the root's functions and bt_core
  run (allowed); `cached_asset` serves the asset.
- **Unit tests only:** G3, G7 to G16.

## 10. Considered and rejected

- **A newtype of opcodes and the asset's words read at each run** (this
  plan's first form): raw offsets in game code (R-4.8, REVIEW_CRITERIA
  §4.7) against ARCHITECTURE §4.6 and the mapping's `rust_notes` (`enum
  SplineCmd` decoded once). Replaced by T2 and T7 to T9; the cache call
  stays (R-7.4).
- **Decoding the node words into an enum `NodeEvent` at load** (the
  mapping's `asm_review` for `node.c`): the node is a copy of a node prop
  in the root's `PathNode` (4b-2's record), which the root's walk also
  reads (the link bit); its words get views (T4), as 4a group 2's
  `NodeProp` has, decoded where read. No raw offset in game code either way.
- **Two copies of the jiggy hook:** the bodies are one (merged, both aliases).
- **`set_delete_at_end` taking the 16-bit argument:** the root's `bool`
  with bit 0 is the same store (the field is one bit).
- **The node views as one `PathNode` method set in the root:** the root
  reads one bit of them; the views belong where the words are decoded.
- **Writing the fade fields directly:** 4a group 1 owns the fade kit's
  state; a setter keeps one owner (Q-4dL8-12).

## 11. Open questions (ids Q)

- **Q-4dL8-10 (against 4b-4's `DialogWorld`).** `start_script_dialog`
  takes five `i32`; the fifth is a hook (F1: `fn(&mut W, i32, i32, i32) ->
  i32`, the dialog's answer is the jiggy count). Proposed: `hook:
  Option<ScriptDialogHook<Self>>`. Recommended: accept.
  **Answered (2026-11-18, P2-58):** `hook: Option<ScriptDialogHook<Self>>` on 4b-4's `start_script_dialog` (R-hook types the function word).
- **Q-4dL8-11 (demands on 4b-2, the names of the root's L8 fields).**
  (a) `PathNode`'s `unknown_04`, `unknown_08` with `path_index`,
  `unknown_0c`, `flags` become `control: NodeControl`, `animation:
  NodeAnimation` (`path_index()` its low byte), `action: NodeAction`,
  `link: NodeLink` (`triggers_backward()` bit 0). (b) `script_variables`
  becomes `barriers: [u8; 0x80]` and `barrier_starts: [u8; 0x80]`.
  (c) `FollowerHolds` gets `node_link_bit()` (28) and `travel_mode()`
  (27..26); `command()` is the command's word index. (d) Q-4b2-28
  answered: no function of L8 reads the follower's +0x18 as a float (cs.c
  and node.c declare a float there and never touch it). (e) A field
  `Paths::node_events: NodeEventTables`.
  **Answered (2026-11-18, P4-05):** demands accepted; 4b-2 takes the L8 field names of `PathNode` (also settling Q-4b2-28) and the fields above.
- **Q-4dL8-12 (against 4a group 1, the fade kit).** Node kind 7 and
  command 40 write the fade state (presentation bits 17..16) and the fade's
  speed and progress (the inline block's words 0 and 1). Proposed:
  `ActorFade::set_fade(&mut self, state: u32, speed: f32)` (state 0 none,
  1 in, 2 out; the progress 0). Recommended: accept.
  **Answered (2026-11-18, P2-08):** `ActorFade::set_fade` in 4a group 1's fade kit, which owns those bits and fields.
- **Q-4dL8-13 (names, stage F).** Lifecycle bits 19 and 18 (commands 48,
  13), presentation bits 11..9 (54), behaviour bits 3..0 (55) have no names
  in `flags.rs`; L8 writes them from script data only. Recommended: stage
  F or 4a names them; until then the commands are named by the bits.
  **Answered (2026-11-18, P4-02):** stage F's tail names lifecycle bits 19 and 18, presentation bits 11..9 and behaviour bits 3..0; the commands use the bit names meanwhile.
- Shared: Q-4dL8-5 (G3, G7 to G16; R1 to R4 as G rows); Q-4dL8-8 (d)
  and Q-4dL8-9 (changed: the decoded scripts in the registry, the bytes
  read once by the loader).
- **The mapping entries (`cs.c`, `funcs.c`, `node.c`), answered here:**
  the opcode semantics are §7's; "cs" is not a cutscene (any follower runs
  scripts: N9's names); `cs` ep0 and `node` ep0 are one body (F1). The
  conversion constants 4,000,000 and 0.25 stay as literals (§7). `funcs.c`:
  actor +0x44 and +0x50 are the pitch and the target pitch, +0x77 bit
  0x10 the behaviour bit 4 (C10); the `asm_review` warning that the C
  passes the slot as the actor id no longer holds in dd255b2 (the C
  passes the id: Q-4dL8-26 (c)); the −9999 yaw is R2. `node.c`: the
  result is only 0 or 2 and never stops the caller's walk (T6, kept); the
  jump's stores before the found test are G7; the quarter value, the
  +0x26 byte and `D_808009B0` are named (`wait`, the speed class,
  `NodeEventTables::speed_classes`).

## 12. Checks

- [x] The C of all 10 functions read in full; each appears once in §5.
- [x] Contract complete; stop point (C2) and the G rows named.
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: script ids, slots, barriers, nodes (G rows).
- [x] Closed sets: `ScriptTiming` (O2), `ScriptOp` (enum, decoded at
      load, R-4.8), `NodeOutcome`.
- [x] No `&mut` output (F15 returns `NodeTarget`).
- [x] O9 case named (C2).
- [x] No duplicate type (the names grepped in the mapping and crates).
- [x] No function over 80 lines (F6, F11 split; F7's long arms in helpers).
- [x] No placeholder name (N5 named by its source).
- [x] Initialised data: one table, ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile.
- [ ] Not checked: which opcodes and node kinds the ROM's scripts and
      maps use (G11 to G16 reachability).
