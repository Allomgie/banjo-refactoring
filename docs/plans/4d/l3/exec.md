# Plan: bt_game_core::subsystems::dialog::exec and ::state (from overlays/gc/dialog/exec.c and overlays/gc/dialog/Dll.c, decomp dd255b2)

Progress note of the group: in `zoombox.md`. Group questions Q-4dL3-n:
`zoombox.md` §11.

## 1. Summary

The conversation's interpreter. A dialog asset holds two sides' line
tables; the exec parses them, puts a zoombox on each side (and on demand
an extra box with a string or a two-way choice), feeds them the current
line with its substitutions, runs the commands between lines (pause,
swap, close a side, hand over, change speaker, raise an event, camera
shot, choice, value), counts the boxes' status reports and steps through
the phases until the dialog ends; then it tells the owner, frees the
boxes and starts the next waiting dialog. A queue of four keeps dialogs
asked for while one runs. `dialog::state` (Dll.c, one function) sets the
conversation to its start values.

Shape (R-leaf, 4d §5): the state is the root's `Conversation` (4b-4) plus
a field `exec: ConversationScript` and the queue in `Dialog<W>` (demands
Q-4dL3-5, -6); every function is a free fn over `W: ExecWorld`, reached
by the root through `DialogWorld` (Q-4dL3-8). No record of its own.

## 2. Contract (ids C)

The oracle's state words: the root's block `D_801289D0` (the conversation,
4b-4's layout, with the leaf's meanings of §3) and the queue in it
(+0x184). Entry points get no pointer; NULL tests of their own: the
camera target (ep0), the owner (`func_808001DC`, ep0), the hooks.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (exec, zoombox, camera copies) | r marker | `func_8010A5E8` ff. (4b F91) | none | id -1 none | none | owner from the conversation | merged (§5) | – |
| C2 | `8080002C`, `808000A0`, `80800164`/ep7 (root), `808001DC` | w the conversation, the side boxes, the tables, the asset | zoombox ep0, asset release, hooks (on close: I19), kit ep12, player talk, duck removal, the line state's reset | none (the end hook may start a dialog: R-cb, the state is stored before the call as in the original) | `current` -1 none (Q-4dL3-7) | none | – | hooks as callback stubs | – |
| C3 | `808002E4`, `80800350` | r text; w output (+0x000) | – | none | the mark byte and the alternate mark as the original | the substitution counter (2 bits of +0x15E) | texts of dialog assets | output as a buffer of the case | – |
| C4 | `80800478`, `8080052C`, `8080064C` | the side tables, indices, flags; extra box | event hook (I19), kit ep13, string table (`gldbstring`), zoombox ep5/26/20/7/8/12 | none | the commands' argument bytes | `line_index` (`u8`) | codes from the dialog asset (data-driven) | – | – |
| C5 | `80800A50`/ep6 (root C0850, C0710), `80800D30`/ep5 (root C01D8), `80800F60`/ep9 (root C0890) | phase (+0x15C), counters (+0x15F), side flags, boxes' requests | zoombox requests, close, free; camera ep10; F5 | none | status as the zoombox's byte (U1 T3) | `BoxCounters` (2 bits each) | phase: literals; status from the zoombox | status passed explicitly [D] (zoombox Q-4dL3 §7) | – |
| C6 | `80801008`, `80801020`, `80801038`, `808011A4`/ep4 (no caller), `80801268` | the whole conversation | dialog asset open, zoombox ep5, ep20, ep24, ep25, player talk, duck, camera ep10 | none | the asset's raw bytes (codes 1 to 0x1F → negative; 3 → next byte + 0x75; 0x51, 0x79 → caller's portrait − 12) | none | dialog: data and literals; options: the bits of T4 | asset as a `rom`/buffer region of the case | – |
| C7 | ep0 (root C05B8, C0438 via root), ep1, ep2, ep3, ep8 | the queue (+0x184, +0x161), current, phase | F18, F21, F5 | none | the queue slot: read + count, minus 4 once, no capacity check (§7) | `QueueCursor` nibbles | ep3: `id + 0xE06`; options: T4 | – | – |
| C8 | `80801DB4`, `80802020` | output, extra box | value hook (I19), number text, F7 | none | -1 none | none | – | – | – |
| C9 | ep10 (root C0284) | the conversation, the boxes | zoombox ep8, ep7, requests; input (advance); C4 to C8 | none | – | none | – | – | – |
| C10 | `gcdialogDll` ep0 (root init) — **asm port** | w the conversation's start values | `func_800A9C98` | none | – | none | – | – | – |

Exceptions: **O6:** `substitute` writes the output block a zoombox reads
live (a field, not an out-parameter). **O7:** `begin` keeps the
original's order of box creation, configuration and voice flags (each a
world call that the sound adapter sees). **O8:** the status handlers (F12,
F13) run inside the zoombox's update (F28 of U1): they write the box's
requests and may free the side boxes (phase 8). The conversation's form
of the zoombox update re-fetches the slot (zoombox §2, Q-4dL3-13). No O9
case.

Bugs and limits (DEVIATIONS rows, each with a unique panic message):
- **Queue:** the slot index is read + count with one subtraction of 4: a
  slot of 4 or more (read + count ≥ 8) is beside the four entries: panic
  "queued dialog beside the queue". Count 4 overwrites the next entry to
  start: reproduced (category G). The count nibble wraps (Wraps).
- **Output:** `substitute` writes on without a check: panic "dialog text
  beside the output" at the first byte past 0x100.
- **Extra text:** the same at 0x28 ("extra text beside its buffer").
- **Line tables:** an index past a side's table reads beside the heap
  block: panic "line beside the side's table".

## 3. State (ids T)

| Original (`D_801289D0` +) | Class | Becomes |
|---|---|---|
| 0x000 (0x100) | game state | `ConversationScript::output` (an `AssetData` block, T7 of U1) |
| 0x100 | game state | `asset` |
| 0x104 to 0x116 | game state | `lines`, `texts`, `line_index` (D-20: vectors) |
| 0x118 | root field (`text_top`) | `line_codes: [LineCode; 2]` (Q-4dL3-6) |
| 0x11C, 0x11D | root field (`side_options`) | `[SideFlags; 2]` (Q-4dL3-6) |
| 0x120 to 0x12C | root fields (zoomboxes, box y) | as 4b-4 (`box_x` → `box_y`) |
| 0x130 (0x28) | game state | `extra_text` |
| 0x158, 0x15A | game state | `extra_string`, `options` |
| 0x15C | root (`running`) | `phase: ConversationPhase` |
| 0x15D, 0x15F, 0x160 | game state | `box_total`, `counters`, `answer` |
| 0x15E | root flags | 4b-4's `ConversationFlags` with the leaf's bits (Q-4dL3-6) |
| 0x161 | root (`queued`) | `QueueCursor` |
| 0x162, 0x164, 0x166, 0x167 | root `current`, game state, root `slide_step`, game state | as 4b-4; `previous`; `caller_portrait` |
| 0x168 to 0x17C | root (owner, hooks) and game state | 4b-4's; `player` |
| 0x184 (4 × 0x2C) | game state | `Dialog::queue: [QueuedDialog<W>; 4]` (Q-4dL3-5) |

Bytes of the block no reader reads are no fields (O10). No state of the
overlay's own.

## 4. Types (ids T)

As compiled in `workers/p4d/l3/src/exec.rs`:

- **T1 `LineCode(i16)`** [fixed, O2 newtype; data-driven] with
  `ScriptCommand` (enum of the decoded commands) and `portrait()`.
- **T2 `ScriptLine`** [fixed, O14: the table's pointer as `TextRef`].
- **T3 `ConversationPhase(u8)`** [fixed, O2 newtype; Q-4dL3-6].
- **T4 `StartOptions(u16)`** [fixed, R-bit].
- **T5 `SideFlags`**, **T6 `BoxCounters`**, **T7 `QueueCursor`** [fixed,
  O3: one byte, named views; `kept` stays raw: written 0 and 1, tested
  against 0 and 2 (O1 no)].
- **T8 `QueuedDialog<W>`**, **T9 `ConversationScript`** [fixed; R-field].
- `StartRequest<W>` [preferred]: what ep0 and the queue carry.
- Catalogue: the nine types; `ConversationScript` aliases the decomp's
  `DialogExec`-style views of the block (R-5.4).

## 5. Functions (ids F)

Signatures: `workers/p4d/l3/src/exec.rs` (compiled, with `doc(alias)`).

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000` (and zoombox `808006B4`, camera `8080003C`) | `caller_still_there` = 4b's `owner_matches` | merged (§6.7) | C1 | fixed |
| F2 to F4 | `8080002C`, `808000A0`, `80800164` + ep7 | `free_side_boxes`, `drop_script`, `reset_conversation` | ported; ep7 merged (thin) | C2 | fixed |
| F5 | `808001DC` | `end_conversation` | ported | C2 | fixed |
| F6, F7 | `808002E4`, `80800350` | `count_marks`, `substitute` | ported | C3 | preferred names |
| F8 to F10 | `80800478`, `8080052C`, `8080064C` | `raise_event`, `open_extra_box`, `step_script` | ported | C4 | preferred |
| F11 | `80800A50` + ep6 | `enter_phase` | merged (thin) | C5 | fixed |
| F12, F13 | `80800D30` + ep5, `80800F60` + ep9 | `side_box_status`, `extra_box_status` | merged (thin) [D] | C5 | fixed |
| F14 to F17 | `80801008`, `80801020`, `80801038`, `808011A4` + ep4 | `box_y`, `box_on_right`, `parse_script`, `configure_side_boxes` | ported; ep4 merged | C6 | preferred |
| F18 | `80801268` | `begin` | ported (cut §6) | C6 | fixed |
| F19 to F23 | ep0, 1, 2, 3, 8 | `start_or_queue`, `start_next_queued`, `close_conversation`, `start_scripted` (its value hook is 4b-4's `ScriptDialogHook<W>`, `fn(&mut W, i32, i32, i32) -> i32`, P2-58), `next_line` | ported | C7 | fixed |
| F24, F25 | `80801DB4`, `80802020` | `choice_line`, `value_line` | ported | C8 | preferred |
| F26, F27 | ep10 | `update_conversation_script` + `starting_frame`, `next_line_frame`, `show_line`, `waiting_frame`, `extra_frame` | split into helpers | C9 | fixed / preferred |
| F28 | `gcdialogDll` ep0 | `init_conversation` (module `dialog::state`) | ported **from the assembly** | C10 | fixed |

32 functions (31 + 1): 26 ported, 5 entry points merged with their
statics (ep4, 5, 6, 7, 9), 1 merged across TUs (F1); none deferred or
dropped. No caller in the game (decomp dd255b2): ep4.

World: `ExecWorld: DialogState + DialogWorld + ZoomboxWorld` (D-27; the
player's talk calls with 4c's names, the kit's talk ep12/13 (4a), the
dialog asset and string table, the advance button, the music duck).

## 6. The cut

Files under `subsystems/dialog/exec/`: `script.rs` (T1, T2, F6, F7, F10,
F16, F24, F25), `phases.rs` (F11 to F13, F2 to F5), `start.rs` (F18 to F23,
the queue, T7, T8), `frame.rs` (F26, F27); `dialog/state.rs` (F28).
`begin` (about 230 lines) is cut by its steps: the reset and parse, the
counters, the boxes per side (portrait from the code, y and side from
F14, F15), the options' voice flags, the configuration (F17), the camera
and the player; each a private helper in order. ep10 (about 200 lines)
is one helper per phase it handles (F27).

## 7. Idioms

- **The queue's slot:** computed as the original (read + count, minus 4
  once), not as a ring buffer index: the overflow behaviour is the
  original's (§2).
- **Commands:** `step_script` returns 0 (show), 1 (command done) or the
  camera shot + 1: kept as `i32` (the caller decodes it, O6 result).
- **Status counting:** each status bumps a 2-bit counter that wraps; the
  phase moves when a counter reaches the box total: compare as the
  original (raw `u8`).
- **The extra box's portrait** is the "no portrait" literal with voice
  mode silent (U1 F23).

## 8. Names (ids N)

| Original | Name |
|---|---|
| `gc/dialog/exec` | **exec** (the interpreter) |
| +0x15C | `phase` |
| the root's `exec_*` calls | Q-4dL3-8 |
| ep0's eight words | `StartRequest` |
| codes -1 to -11 | `LineCode` constants |

## 9. For the specification and the adapter

- State: the root's block as 4b-4 plus the leaf's offsets (§3); the queue
  entries with their hooks as callback fields (I19).
- Stubs: zoombox entry points (or `allow` U1 in a joint case), camera
  ep10, asset open/release (the asset a `rom` region), string table,
  player talk, kit ep12/13, music duck, advance button.
- Specials: each command code; each phase × each status; counters at the
  box total ± 1; queue count 0 to 4 with read 0 to 3 (the panic case as a
  unit test); options bits singly; raw bytes 1, 0x1F, 0x20, 3, 0x51, 0x79.
- Unit tests: the output and extra-text overflows.

## 10. Considered and rejected

- **A ring buffer for the queue:** changes the overflow (§7).
- **An enum for `ConversationPhase`:** the root passes literals (6) and 9
  is no case: O2 newtype.
- **Owning the boxes in the exec:** they are the root's fields (4b-4); the
  exec reaches them through `DialogState`.
- **Splitting the status handlers per status:** they are short; one
  `match` each.

## 11. Open questions

The group's Q-4dL3-4 to -9 and -13 concern this unit (demands on 4b-4,
the re-fetch of F28 of U1). None of its own besides.

## 12. Checks

- [x] All 32 functions read; each once in §5.
- [x] Contract rows with stop points, raw values, wraps.
- [x] Overflows with panics and DEVIATIONS rows; the queue's overwrite
      reproduced.
- [x] O1 to O4 applied (T3 to T7; `answer`, `extra_string` raw: -1 tested
      as a value, not only as none).
- [x] No duplicate type (grep of `types.toml`, 4b-4's crate).
- [x] Declarations compile.
- [ ] Not checked: the assembly of `gcdialogDll` ep0 and of `begin`'s
      unclear C (the porter's asm review); the root's C0638 constant
      (Q-4dL3-7).
