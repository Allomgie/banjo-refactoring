## Findings: bt_game_core::actors::framework::kit::{item_exchange, joy} (from `su/baddie/item.c` and `su/baddie/joy.c`; wave 4a, rest `talk_control_item_joy`, worker w9)

Of the plan `g3/talk_control.md` this unit ports the part `item_joy` (decision D-4a-9): all **5 functions** of
`overlays/su/baddie/item.c` into `crates/bt-game-core/src/actors/framework/kit/item_exchange.rs` and all **11
functions** of `overlays/su/baddie/joy.c` into `kit/joy.rs`. The part `dialog` is another unit's (on main).

Specifications (one per TU):
`verification/specs/bt_game_core/actors/framework/talk_control_item_joy_item.toml` (no primary `overlay`; `overlays =
["subaddieitem", "subaddielink"]`, because the item functions run the link overlay for real and the runner's i20
sweep loads a file's primary overlay only, so it fails on `subaddielink:*` for a file that names a primary overlay) and `talk_control_item_joy_joy.toml` (overlay `subaddiejoy`). Adapter
`port_tests/src/actors_framework_talk_control_item_joy.rs` (one candidate for both files; `SPEC`, `SPEC_JOY`),
oracle test `port_tests/tests/actors_framework_talk_control_item_joy.rs` (a loop of its own: it installs the trig
tables and draws what random bytes cannot make, see its header).

### Functions ported

All entries 3000 cases, **0 mismatches**.

| Original | Rust item | Traps | What the cases hold |
|---|---|---|---|
| `subaddieitem_entrypoint_0` | `ItemExchange::init` | 0 | item, radius and options as `int`s with the specials around 16 and 8 bits (0xFFFF, 0x10000, 0x12345, -0x8000, 0x103 ...); a state with every byte random, including a link |
| `_1` | `ItemExchange::set_count` | 0 | 255, 256, 257, -1, i32 extremes (the return is undefined in the original and not compared) |
| `_2` | `ItemExchange::begin` | 0 | the stub `func_80090658` with its first argument; state random |
| `_3` | `ItemExchange::update` | 0 | two entries (with a hand-over point, and NULL: the model's middle). Phase 1 in 30%, 2 in 35%, 3 in 10%, 0, 4 and random bytes in the rest; the player's tests answer yes in 80%, the held item is the exchange's in 60%; an actor vector of 1 to 4 actors, the carried item's bits 17, 22, 23 in all combinations, the link's number the marker's (one off in a few), a link that is NULL or stale; frame time steps 0 to 0.05 |
| `func_80800224_subaddieitem` | `ItemExchange::complete` | 0 | options 0 to 3 and every other byte; count 0 and not; the item an actor of the vector (70%) or NULL; the real deletion mark, the real message send to the receiver's hook |
| `subaddiejoy_entrypoint_0`, `_2` | `stick_heading`, `stick_heading_with` | 190, 192/232 | sticks at rest, on an axis, at full tilt, in the corners and in steps of 1/80; camera yaw 0, 90, 180, 270, 359.5, 359.99997, random in [0, 360), and rarely 3e9 and NaN (the conversion's stop); fallbacks incl. i32 extremes; `_2` has an entry with the magnitude's output array and one with NULL |
| `_1`, `_4`, `_5` | `z_button_pressed`, `z_a_or_b_held`, `z_a_or_b_pressed` | 0 | the hold counts of Z, A, B of the actor's pad from 0, 1, 2, 7, -1; each pad 0 to 3 |
| `_6`, `_7` | `button_frames`, `shoulder_frames` | 0 | button 0 to 13, shoulder 0 to 7; the pad of the actor |
| `_8` | `stick` | 0 | the caller's output receives the stick |
| `_3` | `steer_by_stick` | 105 | the target yaw written for a moved stick, nothing for a resting one; strength cut to 1 in the corners |
| `_9` | `stick_strength_or_yaw` | 89 | options 0 to 7, -1, i32::MAX; the caller's float written on two of four paths |
| `_10` | `rumble` | 0 | bit 29 set and clear, the four pads, channels with and without a pak and with a running effect near the replace threshold (the real rumble request runs on both sides) |

Unit tests (4): the exchange's init (truncations, clears), `set_count`, the option bits, the yaw option bits.
Gate runs: oracle runs until green: 4 (plus one rerun after the overlay change above); `gate_full.sh 9`: 2 (the first RED on the i20 sweep, then GREEN) (the first failed on the `func_800136E4` allow name, the second on the
magnitude output written before a stop).

What runs for real in the oracle: the TU's own functions; the link functions (overlay `subaddielink`), the array
lookup (`func_80106790`, `vector_at`), `func_800FFAB0`, the message send (`func_8010108C`, `func_80100368`,
`func_80081D34`), the frame time (`func_800D8FF8`) and the model's middle (`func_80103DFC`, with the receiver's
vertex radius not 0 so the model is not measured); the stick query, the pads' counters, the angle functions and the
rumble request. Stubbed: the player's item functions (`func_800902E4`, `func_8008FE14`, `func_8008FDEC`,
`func_80090818`, `func_80090768`, `func_80090658`), the counters, the music, the camera's yaw, and the kind's getter
and message hook (callbacks, I19).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F29 (`stick_heading_with(world, actor, fallback, mode: i32)`) | the last parameter is `magnitude: Option<&mut f32>`: the stick's strength (at most 1) is written to it | The second parameter of the original's stick query `func_80016A74(pad, f32 *magnitude_out)` is an output pointer, not a mode; entry point 2 passes its caller's third argument through. The sole caller (`ch/dodgemcontrol.c`) passes the address of a local float and reads it; with an integer `mode` the magnitude would be lost. `InputState::stick_direction` has no mode. | `func_80016A74` in `core1/1E2D890.c`; `dodgemcontrol.c:1518`; the oracle (an entry with an output array, one with NULL) |
| F30, F31, F32 (`first_shoulder_pressed`, `action_button_down`, `action_button_pressed`) | named `z_button_pressed`, `z_a_or_b_held`, `z_a_or_b_pressed` | Q-g3-33: the first shoulder count is Z's (`SHOULDERS = [Z, L, R]`) and the first two face counts are A's and B's (`FACE_AND_C`), so they are one button's count / two buttons' counts; the plan allowed the rename. Contract unchanged. | `bt_input::controller::{SHOULDERS, FACE_AND_C}` |
| F33 (`button_frames`) | a narrowed domain: index 0 to 13, else a panic (unique message) | `bt_input` takes a `Button`; the original reads the neighbouring pad's counters. The callers pass the literals 0 and 1 (A, B). | `2dbaddy.c`, `eel.c`, `onearmbandit.c` ... |

Everything else is as the plan: signatures of F23 to F28, F30 to F32 (renamed), F34 to F38, the cut (one method
per phase), the idioms of §7.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddiejoy_entrypoint_2` and `func_80016A74` | plan unclear | the "mode" is `f32 *magnitude_out` (see the deviation) |
| `subaddieitem_entrypoint_3` | plan unclear | the original calls `_subaddielink_entrypoint_2` and then `_4` (which validates again); the port's `validate` then `actor` do the same; the item's bits are 22 and 23 of +0x64 |
| `subaddiejoy_entrypoint_3`, `_9` | plan unclear | order of the sum and of the calls (atan2, then camera yaw, then the wrap, then the minimum); the camera's yaw is called even when the option bits write nothing |

### Glitch candidates and narrowed domains

- `ItemExchange::update`, a receiver without a marker panics ("kit::item_exchange::update: the receiver has no
  marker"): the original hands its parameter's address to the player's item test (`func_800902E4`), which reads
  the actor's marker; an actor of the array has one. Assumption \[A\], no DEVIATIONS row (nothing of the game reaches it).
- `button_frames` index outside 0 to 13: panic "kit::joy::button_frames: the button's index is not one of the pad's
  14 buttons"; `shoulder_frames` negative: "kit::joy::shoulder_frames: the shoulder's index is negative" (3 to 7 run into
  the D-pad counters as the original, larger panic as `bt_input`). Latent: callers pass literals.
- The camera's yaw outside the `i32` range (or NaN) stops at the conversion (a float trap on both sides, compared).

### Assumptions \[A\] (the oracle cannot see)

- The input-frozen byte is 0 or 1 in every writer (O1); the spec draws 0 or 1.
- The deletion mark follows no link in the oracle's cases (the vector's actors have no link); that part of
  `func_800FFAB0` is compared in `manager.toml`.
- The player's item test receives the receiver's marker in the port and the address of the original's parameter (a
  stack address, not compared) in the original.

### Findings

- **\[D\]** `subaddiejoy_entrypoint_2`: the third parameter is declared `s32 mode` in the C, the callee's parameter is an `f32 *` and the caller passes `&sp40`.
- **\[D\]** `subaddiejoy_entrypoint_6`, `_7`, `_8` are declared `void`; the result register holds the callee's result (counter, counter, nothing) and the callers of 6 use it; the second argument is the caller's, passed on.
- **\[D\]** `subaddieitem_entrypoint_1` is `s32` without a return; `func_80800224_subaddieitem` is a K&R definition with implicit `int`s (`npc` is an `Actor *`, `item` an `Actor *` or 0).
- **\[E\]** The options byte is read twice in `func_80800224_subaddieitem` (an always-true `if` for the match); one read.
- No G finding.

### Bridge, call sites and shared files

The port replaces **no** `PendingFramework` method. No shared file is touched; `kit.rs` already declares the two modules,
`Message::ITEM_RECEIVED` and the traits are R-D's. Changes to code on main: none (the two kit files were empty
modules). Runner: the new adapter and test and the `pub mod` line in `lib.rs` (fragment `lib_rs.txt`; the adapter exposes `SPEC` and `candidate`; `SPEC_JOY` is a second specification run by the same test, no helper module).
Fragments: `mapping.toml`, `types.toml` (`ItemExchange`), `lib_rs.txt`; no `deferred.toml` (no entry names these
functions), no `deviations.md` (no G finding), no `decomp_notes.md` rows beyond the \[D\] items above (listed in `decomp_notes.md`).

### Deferred entries closed

None.

Mutation check: first job w9-0001 (122 mutants, 4 equivalent survivors); final job w9-0004 (--only 31,98,104,116, all expected-equivalent).
