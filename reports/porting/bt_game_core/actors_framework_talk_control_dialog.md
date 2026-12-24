## Findings: bt_game_core::actors::framework::kit::talk (from `su/baddie/dialog.c`; wave 4a, rest `talk_control_dialog`, worker w8)

Of the plan `g3/talk_control.md` (41 functions in three kit modules, none of them core) this unit
ports the part `dialog` (decision D-4a-9): all **25 functions** of `overlays/su/baddie/dialog.c`, into
`crates/bt-game-core/src/actors/framework/kit/talk.rs`. The plan's other two TUs, `item.c`
(`kit::item_exchange`) and `joy.c` (`kit::joy`), are another unit's.

Specification `verification/specs/bt_game_core/actors/framework/talk_control_dialog.toml` (one file:
the TU is one overlay, `subaddiedialog`; 26 entries for the 25 originals, entry point 4 has an entry
with a point and one without; 3000 cases each), adapter `port_tests/src/actors_framework_talk_control_dialog.rs`,
oracle test `port_tests/tests/actors_framework_talk_control_dialog.rs` (a loop of its own: it installs the
trig tables the angle functions read and draws what random bytes cannot make, see its header).

### Functions ported

All entries: 3000 cases, **0 mismatches** (gate_runner log; 78,000 cases in all).

| Original | Rust item | Traps | What the cases hold |
|---|---|---|---|
| `func_80800000` | `player_in_talk_range` | 0 | the point on the sphere's radius or the cylinder's top and bottom bounds from the sense's position (an axis, a 3-4-5 triangle, one unit off in a quarter); classes 0 to 31 with the specials 0, 1, 2, 4, 7, 8, 0x10, 0x18, -1; the "present" halfword 0 in an eighth; ranges 0 to 1500 and -1, 0x7FFFFFFF, i32::MIN |
| `subaddiedialog_entrypoint_0` | `talk_once_per_visit` | 0 | the latch (behaviour bit 30) set and clear; the player's slot -1 in a tenth |
| `_1` | `can_talk` | 0 | the range test and the player's answer, with `range` as the original's `u32` (0xFFFFFFFF, 0x80000000) |
| `_2`, `_3` | `can_talk_facing`, `can_talk_face_to_face` | 3, 3 | the player's yaw (the stub of `func_800F5F24`) at the yaw to the point plus or minus the angle exactly, one off, or random; the actor's yaw (an `int` input) likewise; the cancel after each failed facing |
| `_4` | `talk_button` | 0 | two entries: with a point (range tested) and with NULL (not tested); the B hold count of pad 0 drawn from 0, 1, 2; the player's word as it is |
| `_5`, `_6` | `talk_button_facing`, `talk_button_face_to_face` | 4, 6 | as `_2`, `_3`, without the cancel |
| `func_8080110C`, `func_8080118C` | `player_faces`, `faces_player` | 8, 15 | the angle threshold (difference equal to the angle, one either side); the sense's position |
| `func_80801208` | `talk_button_in_range` | 0 | the sphere bit (0x20 of the options) added to the range classes only |
| `func_8080141C` | `cancel_talk` | 0 | the slot -1 and others |
| `_16` | `dialog_may_start` | 0 | each of the five tests asked only when the one before allowed; the slot -1 in a third |
| `_7` | `approach` | 1 | every field of the record from small sets (flags 0 or one id, dialogs 0, 1, 0x1234, 0xFFFF, the transformation mask all ones in half, every option bit, animations 0 to 255), the point and the yaws on the thresholds, the answers of the player's tests biased towards yes, the dialog system refusing in a third; the animation start for real (an actor without a controller, a kind without a table) |
| `_8` | `approach_by_form` | 1 | as `_7` over the rules record and 0 to 4 rows of texts (roles mostly 1 to 3, dialogs 0, positive and negative); the actor's reply to a negative dialog drawn from 0, 1, 0x1234, -1, -0x1234 and random |
| `_9` | `role_of_dialog` | 0 | 0 to 4 rows; the asked dialog a row's in two thirds; the actor's reply |
| `_10` | `DialogRole::is_for_own_form` | 0 | 0, 1, 2, 3, 4, -1, 0x300 and random |
| `func_808010C8` | `resolve_dialog` | 0 | dialogs 0, 1, 0x1234, -1, -0x1234, -0x8000, 0x7FFFFFFF, i32::MIN and random; roles 0 to 4 and 255; the real message send (`func_8010108C`) to the kind's hook, with the actor's message flag set and clear |
| `func_80801394`, `func_808013E4` | `first_dialog_pending`, `mark_first_dialog_held` | 0, 0 | options with and without 0x40 (the actor's latch); flags 0, 1, 0x1234, 0xFFFF |
| `_11` | `start_dialog` | 0 | the stub `func_800C0534` with its eight arguments (no hooks), the camera target's address and values (NULL in a quarter of the cases, since unit 5b-6), the owner's reference; the answer as it is |
| `_12`, `_13`, `_14`, `_15` | `send_dialog_message` | 0 each | four entries, each with its message; the halves' values 0, 1, -1, 0x7FFF, 0x8000, 0xFFFF, 0x10000, -0x8000, -0x8001; the reply is compared |

Unit tests (`kit::talk::tests`, 9): the option bits, the sphere bit added to the range classes, the plain
options, the roles of the player's own form, the resolve argument (the role in the high half, the low 16
bits of the negation, the wrap at -0x8000 and i32::MIN), the packing of the two halves (high first,
sign and zero extension), the progress flag's domain (a halfword; 0x10000 and -1 panic).

What runs for real in the oracle: the TU's own functions, the sense's range tests (`func_8010CAC0`,
`func_8010CB0C`) and position copy (`func_8010D254`), the angle helpers (`func_800F1DF4`, `func_800F1DCC`,
`mlAbsF` and the atan2 under them), the pad's hold count (`func_80016B30`), the animation start of an
approach (`func_80102424` and the functions under it) and the message send of `resolve_dialog`
(`func_8010108C`). Stubbed: the player's functions (4c), the dialog system (4b), the progress flags (4b),
the cutscene state (4b), the kind's getter and message hook (callbacks, I19), and, for the four dialog
messages, `func_8010114C` (see the assumptions).

### Bridge, call sites and shared files

The port replaces **no** `PendingFramework` method; the coordinator has no bridge switch for this unit. No
shared file is touched: `kit.rs` already declares `pub mod talk;`, `Message` already holds the six
messages (`DIALOG_ENDED`, `DIALOG_STEP`, `DIALOG_CHOICE`, `DIALOG_QUERY`, `RESOLVE_DIALOG`,
`ITEM_RECEIVED`), `GameFlag`, `DialogWorld`, `PlayerWorld`, `EngineWorld::input`, `ProgressWorld` and
`CutsceneWorld` are R-D's and stage F's. Changes to code on main: **none** (`kit/talk.rs` was an empty
module). In the runner: the new adapter and test, and the `pub mod` line of `lib.rs` (fragment
`lib_rs.txt`; the adapter exposes `SPEC` and `candidate`, no helper module of its own).

### Deviations from the plan

| Plan id | What I did | Why | Evidence |
|---|---|---|---|
| F20, F21 (`flag: i32`, `flag: u32`) | kept the signatures; a flag outside 0 to 0xFFFF panics (unique message below) | `GameFlag` on main is a halfword (`subsystems::progress`, K0-D's provisional declaration); the plan's `i32` and `u32` come from the original's `int` | every caller passes a table's halfword (`u16` fields of both records); not reachable. Not a change of shape; listed because it narrows a domain the plan states (the plan says "the original takes an int") |

No other deviation. In particular the cut (§6), the helpers' contracts, the order of the up-calls and the
result types (`Option<u32>` for F13 and F14, the word as it is for F6 to F9) are the plan's. Private
helpers added below the planned ones (allowed): `player_can_talk`, `talk_on_button`, `range_classes`,
`rules_classes`, `dialog_options`, `start_actor_dialog`, `resolve_argument`, `pack_halves`, `game_flag`,
and the three per-case functions of `approach_by_form` named `first_text_case`, `repeat_text_case` and
`other_form_text_case`.

### Narrowed domains and glitch candidates

- **Narrowed domain (accepted by the plan's reading: the callers pass halfwords):** `first_dialog_pending`,
  `mark_first_dialog_held` and the progress tests of the approaches panic with "kit::talk: a progress flag
  outside 0 to 0xFFFF (the callers pass table halfwords)" for a flag that does not fit `GameFlag`.
  DEVIATIONS §1 row (deviation, unreachable).
- **Glitch candidates:** none new. The facing tests inherit the panics of `yaw_between_points` and
  `signed_angle_difference` (the console's stops); `approach` and `approach_by_form` panic through
  `truncate_to_i32` for an actor yaw that is NaN or out of range (the original traps at the conversion;
  the oracle compares it, entries `_7` and `_8` declare `traps = "float_to_int"`).
- **\[G, unknown\]** the other-form case after the dialog was held: a failed talk-button test ends the
  approach with `func_8080141C` (cancel), so an actor whose other-form dialog was held cancels the talk
  press in every frame the player stands in its range in another form. The plan says so (§6); the oracle
  compares the up-calls. DEVIATIONS §1 row (reproduced).

### Assumptions \[A\] (what the oracle cannot see)

- **\[A\]** The animation start (`func_80102424`) is compared for an actor without a controller (the handle
  at +0x8C is 0) and a kind descriptor that is all zero, so it reaches the table lookup and the kind state
  (territory bits 15..10), not the controller pool; its playback is compared in `animation_playback.toml`
  (the precedent: `rotation_flags_floor.toml`'s `func_80102844`). The actor does not ask for its table by
  message (presentation bit 19 clear).
- **\[A\]** The four dialog messages are compared at the stub of `func_8010114C`: the port's
  `send_to_marker` runs for real up to the kind's message hook, which the adapter's world answers with
  that stub, so the original's send (stage F, compared against real actors in `messages.toml`) is not
  run twice.
- **\[A\]** The sense's "present" halfword is the only part of the sense block besides the position that the
  tests read; the rest of the block is 0 in the cases (the specification declares only what the functions
  read).
- **\[A\]** The player's talk tests are called with all ones as the transformations (`func_800F4B8C` and
  `func_800F4BB8`) and the classes word as it is; the log of the arguments is compared, the stubs' answers
  are drawn.

### C lookups

I read the whole of `dialog.c` and `baddiedialog.h` once (the plan's rows say what each function does; the
specification and the adapter need the layouts, and the plan marks the sites below as [D]).

| Function | Kind | What the C or the assembly showed that the plan did not say |
|---|---|---|
| `subaddiedialog_entrypoint_10` | \[D\] site | no `return` on the false path; the oracle compares the result: 0, as the plan says |
| `func_80801394_subaddiedialog` | \[D\] site | no `return` for a flag of 0; the oracle compares the result: 0, as the plan says |
| `subaddiedialog_entrypoint_12` to `_15` | \[D\] site | declared `void`; the reply stays in `$v0`; the oracle compares it (the original is `returns = "i32"` in the specification) |
| `func_808010C8_subaddiedialog` | layout lookup | calls `func_8010108C` with a fourth argument (the dialog id); the port sends three, as the callee takes three (DECOMP_NOTES) |
| `subaddiedialog_entrypoint_7`, `_8` | layout lookup | the offsets of the two records (the plan's table of §4 is right; the C's `UnkStruct0` is 0x19 bytes to its last field, the compiler pads it to 0x1C, `UnkStruct2` 0xF and 0x10; the plan says 0x1A for the first) |
| `func_8010108C` | disassembly (adapter set-up) | reads the message flag (+0x74 bit 28), asks `func_80081D34` for the overlay residency, then `func_80100368` for the descriptor, then calls the hook at +0x40 of it: the descriptor of a case must not be NULL |

### Findings

- **\[D\]** `subaddiedialog_entrypoint_10`, `func_80801394` have a path without `return` (the result
  register holds 0); `subaddiedialog_entrypoint_12` to `_15` are declared `void` and return the reply;
  `func_808010C8` passes an argument the callee does not take; `func_8080110C` and `func_8080118C` take a
  range they never read. DECOMP_NOTES rows.
- **\[G, unknown\]** the cancel of the talk press in the other-form case (above). DEVIATIONS §1 row.
- **\[G, deviation, unreachable\]** the progress flag outside a halfword panics (above). DEVIATIONS §1 row.
- **\[B-10\]** `can_talk_facing`, `can_talk_face_to_face`, `talk_button_face_to_face`, `player_faces` and
  `faces_player` reach `func_800F1DF4` (`yaw_between_points`) with positions: with the B-10 values on 2, 1,
  3, 3 and 5 of 3,000 cases differ (the original stops at a float trap where the port goes on with a
  subnormal square); with them off none does. The five entries carry `b10 = "..."`; the other facing
  entries (`talk_button_facing`, `approach`, `approach_by_form`) kept the values on and have 0 mismatches.
  DEVIATIONS §5 row (unreachable: positions in world coordinates; the standing rule).
- **\[E\]** `approach` and `approach_by_form` return an `Option<u32>`; a started dialog 0 is `Some(0)`, which
  the original's callers cannot tell from none. The adapter maps both to 0.
- **\[E\]** `send_dialog_message` is one item for the four copies; each stays an entry of the specification
  with its message, so each original is compared against the one function.
- **\[Q\]** Q-g3-34 stays open (the names `PLAIN_REPEAT` and `PLAIN_FIRST`, bits 0x08 and 0x10): the oracle
  shows only that bit 0x08 decides the repeat options' +3 on the button paths and bit 0x10 the first
  options' +2 on the walk-up paths; the dialog system's meaning of the options is 4b's. In the mapping's
  `open_questions`.
- **\[Q\]** Q-g3-32 (the names of the four dialog messages) is unchanged: stage F's `messages.rs` already
  holds `DIALOG_ENDED`, `DIALOG_STEP`, `DIALOG_CHOICE` and `DIALOG_QUERY`.

### Process

Oracle runs until the first green: 10 (one specification and adapter fix each time: the actor's marker words kept,
the actor's undeclared bytes made explicit, the stub objects drawn with `stub_outputs`, the `b10` switches,
the allow list of the animation start); the rest of the work was a green run. Gate runs: see the final answer.

### Mutation check

First job w8-0001: 301 mutants: 287 caught, 2 caught-unit, 6 survived, 5 expected-equivalent, 1 equivalent-caught.
Gaps closed in the test (classes and dialog options above 0xFF, a dialog answer of 1) and equivalents flagged;
second round w8-0003 (the 14 affected mutants, `result` not stale): 3 caught (classes low byte, options low byte,
answer above 1), 7 expected-equivalent (sphere radius by magnitude: the radius is squared; difference arguments
swapped: the absolute value; the range tested twice; animation six bits: the kind state masks six bits; the first
half packed unsigned or untruncated: the shift drops the upper bits), 4 equivalent-caught (the sphere-bit constant
and `has` for several bits, seen by unit tests only; `yaw computed after the stubs`, caught by the trap order of
`talk_button_facing`: the claim of equivalence was wrong there).
