## Findings: bt_game_core::subsystems::dialog, the first rest (`rest_dialog_a`; wave 4b; plan `g4/dialog.md`; from `core2/1E99980.c` (the dialog part) and `core2/1EAEB40.c`)

The unit's brief lists 20 functions. **Ported and compared: 18.** **Not ported: 2**
(`func_800C0534`, `func_800C05B8`), because a declaration that K0-D did not make is missing
(the brief: stop at the function, report exactly what is missing); see "Missing declarations".
The oracle: five specifications (`verification/specs/bt_game_core/subsystems/`: `dialog.toml`,
`dialog_slide_open.toml`, `dialog_slide_close.toml` and `dialog_page.toml` for `core2/1E99980.c`,
`dialog_line.toml` for `core2/1EAEB40.c`), adapter `port_tests/src/subsystems_dialog.rs` (no helper
module), test `port_tests/tests/subsystems_dialog.rs`: 11 915 cases, 0 mismatches, 0 undefined.
Oracle runs until green: 3 (the first stopped on the spec file: TOML does not take `-0x7FFF`; the second
was green but had cases that read beside the slide's table, "undefined in the port", which the mutation
tool takes for a failing entry (baseline red, ticket w6-0001, no mutant ran); the specifications were
then split so that no case is undefined: the third run). The first run that compared was already green
for every function. Gate runs: see the final answer.

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800C0090` | `owner_matches` | 609 | id -1 (never matches), the id's ends 0x7FFF (halfword 0xFFFE, 0xFFFF), 0x8000, 0xFFFF, -2 | 0 |
| `func_800C00BC` | `init_dialog` | 600 | one leaf call | 0 |
| `func_800C00E0` | `free_dialog` | 600 | `current` -1, -0x7FFF (a dialog), 0 and others; `func_800C0638`, `func_800C0658` run for real | 0 |
| `func_800C0130` | `draw_dialog` | 602 | each of the three boxes present and absent (nullable pointers); the cursor word 0x80300000, 0x8011A000 | 0 |
| `func_800C01A8` | `set_dialog_camera` | 630 | shot 0, 100, 107, -1, the halfword's ends; argument -1 and the int limits | 0 |
| `func_800C01D8` | `conversation_box_status` | 616 | portrait and status at their types' ends | 0 |
| `func_800C0208` | `dialog_owner` | 600 | owner NULL and not; id -1, equal, different; the marker's halfword 0xFFFE and 0xFFFF | 0 |
| `func_800C0258` | `Conversation::text_line` | 600 | bit 7 set and clear; line codes 0x7FF4 and 0x7FFF (the 16-bit wrap), -32768 | 0 |
| `func_800C0284` | `update_conversation` | 600 | phase 0, 1, 6, 0xFF; the three boxes present and absent | 0 |
| `func_800C0308` | `slide_step` | 600 + 400 + 400 | main file: steps 1, 11, 12, 13, 14 with OPENING set and clear (flags random); the open file (flags 0x30): steps -1 to 14, the table's indexes 0 to 15 and the end 12; the close file (flags 0x20): steps 1 to 16, the indexes 0 to 15 and the end 0; `box_y` at the 16-bit ends | 0 |
| `func_800C0438` | `update_dialog` | 600 + 400 + 400 | the same three files; SLIDING and OPENING combinations; the session's answer 0 and 1; `current` -1 and not; queue 0x00, 0x0F, 0x10, 0x1F, 0xF0, 0xFF; `func_800C0308`, `func_800C0284`, `func_800C0638` run for real | 0 |
| `func_800C04C8` | `start_script_dialog` | 648 | `enabled` 0, 1, 2, 0xFF; both hooks of the path scripts (`fn` input, compared by name) | 0 |
| `func_800C0638` | `Conversation::active` | 600 | `current` -1, -0x7FFF, 0, 0x7FFF, -32768 | 0 |
| `func_800C064C` | `Conversation::current` | 600 | the halfword sign-extended | 0 |
| `func_800C0658` | `close_conversation` | 600 | one leaf call | 0 |
| `func_800C067C` | `end_dialog_if` | 610 | id equal to `current`; 0xFFFF and 0x10000 against -1 and 0 (the halfword is sign-extended, so they never match) | 0 |
| `func_800C06C4` | `Conversation::next_page` | 400 | `current` -1 and not; step 127 (wraps to -128), -128, 0, -1; the flags byte at 0x00, 0x10, 0x20, 0xFF | 0 |
| `func_800D5250` | `Dialog::reset_line` | 200 | the three bytes at 0, 1, 0xFF / -1, the halfword's ends; `func_800D52B0` runs for real | 0 |

Unit tests (`subsystems::dialog::tests`, 19): the id test and the -1 sentinel, the owner's lookup, init and
free (the duck only while a dialog runs; the order of the closing and the leaf's free), `current` -1 / -0x7FFF /
the halfword's ends, the text line's side and wrap, the paging's wrap, the slide's two directions and its two
ends, the boxes that are not there, the 16-bit wrap of `box_y`, the two panics of the slide (opening past 15, closing
below 0), the frame's order (slide, session, second slide test, leaf), the queue's nibble, the scripted dialog's
`enabled` and hook, `end_dialog_if`, the forwards, the line reset.

### Missing declarations (functions not ported)

| Function | Needs |
|---|---|
| `func_800C0534` (`start_dialog`) | `StartRequest<W>` with its fields: K0-D declared it as `{ marker: PhantomData }` only. 4d L3's compiled form (`workers/p4d/l3/src/exec.rs`) is `{ dialog: i32, options: StartOptions, camera_target: Option<Vec3>, owner: Option<MarkerId>, hooks: DialogHooks<W>, portrait: i16 }`, and `StartOptions(u16)` (L3 T4) is not on main either. Without the fields the leaf's call cannot carry the eight words, so the oracle could not compare it. The function itself is three lines (`enabled` not 0: `start_or_queue_dialog(StartRequest { .. })`, else 0). |
| `func_800C05B8` (`start_dialog_without_choice`) | The same record. It also reads its dialog back as the caller's whole register (the C's parameter is declared `s16`; the plan's [D]) and passes no choice hook (`hooks.on_choice` none) and no argument beyond the low halfword of its last word. |

The coordinator adds the fields on main; the follow-up part (or a short follow-up unit) then ports both with an
oracle entry each (the leaf's entry point 0 as a stub with `args = ["ptr", "i32", "u32", "ptr", "ptr", "u32", "u32", "u32", "i32"]`;
the hooks are `fn` words, I21).

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `SessionWorld` (`session.rs`) | `game_running() -> bool` | `func_800A819C` (the session; `g4/progress.md` names it) | `func_800C0438` |
| `MusicWorld` (`actors/framework/world.rs`) | `remove_duck(request: u32)` | `func_800FECB8` (`bt_audio::music::Music::remove_duck`; `g4/progress.md` names it) | `func_800C00E0` |
| `DialogWorld` (`subsystems/dialog.rs`) | `draw_conversation_zoombox(which: ConversationBox, gfx: &mut DisplayList)` | `_gczoombox_entrypoint_2` (4d L3 `draw_zoombox`) | `func_800C0130` |
| `DialogWorld` | `set_conversation_zoombox_y(which: ConversationBox, y: i16)` | `_gczoombox_entrypoint_38` (4d L3 `Zoombox::set_y`) | `func_800C0308` |
| new query trait `MarkerQuery` (`dialog.rs`) | `marker_id(marker) -> i32` | the marker's id, +0x12 shifted right by one (the plan's F91, "state, not a call") | `func_800C0090`, `func_800C0208` |
| new query trait `DialogTableSource` (`dialog.rs`) | `dialog_tables() -> &DialogTables` | the ROM table `D_8011A7C0` | `func_800C0308`, `func_800C0438` |

Stubs of the new methods: `k0d_dialog_world_stubs!` in `actors/framework/test_stubs.rs` (the two `DialogWorld` methods),
the runner's copy in `port_tests/src/framework_stubs.rs`, and an explicit `unreachable!` body in each test world that
implements `SessionWorld` or `MusicWorld` (three in the crate: `progress.rs`, `world/transit.rs`,
`actors/framework/population.rs`; nine adapters in `port_tests/src/`). The adapter of this unit gives the new methods
real bodies (the stubs of `func_800A819C`, `func_800FECB8`, `_gczoombox_entrypoint_2`, `_38`).

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| C4, F98 (`func_800C0638`) | "no dialog" is `current == -1`; the plan's constant -0x7FFF is replaced (-0x7FFF is a dialog) | the build compares the halfword plus one with 0; the C's `(unsigned long)(float)-0x7FFF` is folded by the compiler to -1. 4d L3's Q-4dL3-7 expected this ("the root's porter confirms -1 from the assembly") | `oracle_build/us`: `lh v0, -30190(v0); addiu t6, v0, 1; sltu v0, zero, t6`; the oracle's cases with `current` -1 and -0x7FFF |
| F97 (`slide_step`, `update_dialog`) | both bounds add `DialogTableSource` | the plan's bounds name no way to the ROM table `D_8011A7C0` (`DialogTables` is not a field of `Dialog<W>`); a query trait of this plan's own file is what the brief allows | the declarations: `Dialog<W>` has no table field, `DialogState` has two methods |
| F97 (the aliases in the plan's code block) | `func_800C0438` is `update_dialog`, `func_800C0284` is `update_conversation`, `func_800C0308` is `slide_step` | the plan's code block puts the aliases `func_800C0284` and `func_800C0438` the other way round, but its §5 table and §8 names agree with the C: `C0438` is the frame (the world's entry), `C0284` the leaf's frame | the C of the three |
| C1, C2 (zoombox calls) | `DialogWorld::draw_conversation_zoombox` and `set_conversation_zoombox_y` (by place), not `Zoombox::draw` / `Zoombox::set_y` | the provisional `Zoombox` has no state and the 4d plan's `draw_zoombox(&mut self, zoombox, gfx)` and `Zoombox::set_y` are not on main; the zoombox library's entry points are stubs in the oracle and must be logged, which an inherent method cannot be; the same reason L3 gave for `update_conversation_zoombox(which)` (Q-4dL3-4) | `DialogWorld::update_conversation_zoombox` on main takes the box's place |
| C5 | `conversation_box_status` and `close_conversation` are free functions of the same names as the trait methods they call | the plan names four forwards "after the leaf's method" (F94, preferred) | – |
| C3 | `start_script_dialog` is a free function over `start_scripted_dialog`; its result is `i32` (the trait's `start_script_dialog`), the leaf's `u32` word cast | the original's `s32` | – |
| §9 | the specifications draw no slide whose step leaves the table (five files instead of one: the main file draws steps 1 to 14, which are indexes whichever way the boxes slide; `dialog_slide_open.toml` and `dialog_slide_close.toml` fix the direction by a constant flags byte and draw the table's ends; `dialog_page.toml` draws the paging's wrap); the unit tests cover the panics | the original reads beside the table: no state the case fixes, and the mutation tool takes an undefined case for a failing entry | the baseline of ticket w6-0001 |
| §3, F99 | `Conversation::next_page` is `Conversation::next_page(&mut self)` (plan: the same), and `previous_page` (`func_800C0710`) is the next part's | the brief's list | – |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800C0638` (machine code) | unverifiable | the constant is -1 (see the deviation) |
| `func_800C0308`, `func_800C0438`, `func_800C0130`, `func_800C0284`, `func_800C04C8`, `func_800C067C`, `func_800C06C4` (machine code, for the stubs' argument types and the order) | plan unclear | the order of the calls (the leaf's frame before the boxes; `func_800A819C` is asked whether or not the boxes slide; the second SLIDING test after the slide); that `func_800C0130` passes its argument as the second word of each box's draw; `func_800C067C` compares the halfword sign-extended with the whole word; the C's wraps (8-bit step, 16-bit `box_y`) |
| `func_800C0208`, `func_800C0090` (C) | plan unclear | the result of `func_800C0208` is the owner pointer as stored, not the id; `func_800C0090` loads an unsigned halfword and shifts it right by one |
| `func_800D5250` (C) | plan unclear | calls `func_800D52B0`, which also stores -1 in the speaker halfword at +2 |

### Findings

- **[G, glitch candidate]** `func_800C0308` with `func_800C06C4` (paging): the slide step is a byte that paging moves by one without a bound and the slide moves again; a step outside 0 to 15 reads the bytes beside the 16-entry table. The port panics, "dialog slide step <n> is outside the 16-entry table: the original reads beside it (glitch candidate)"; DEVIATIONS row (fragment `deviations.md`); unit tests `opening_past_the_table_panics`, `closing_below_the_table_panics`. The oracle draws no case of this kind (the adapter would answer "undefined in the port").
- **[D]** `func_800C0638`: the C says `!= (unsigned long)(float)-0x7FFF`; the build tests `current != -1` (DECOMP_NOTES row, fragment `decomp_notes.md`). The mapping's evidence ("`D_80128A12 != -0x7FFF`") is misleading.
- **[D]** `func_800C01A8` and `func_800C01D8` have no `return` / return the leaf's word that nothing reads (plan C5): nothing is compared.
- **[A]** The owner's id (`MarkerId`) is not observable in the oracle: `dialog_owner` answers the owner pointer, which the adapter maps to `MarkerId(0)` and back. The id lookup itself is compared (the marker's halfword).
- **[A]** The boxes are `Zoombox::default()` (the provisional record has no state): only their presence, the pointers handed to the stubs and the heights are compared. When 4d L3 completes `Zoombox`, the adapter's `read_block` is the place to build real boxes.
- **[A]** `func_800D52B0` (alias of `reset_line`) has no entry of its own (it is the next part's); `func_800D5250` covers the body.
- **[Q]** B-10: no float in this unit.
- Functions without a caller in the game (decomp `dd255b2`): none of the 18 (`func_800C0258` and `func_800C0208` have callers in `ch/` and the dialog leaf).

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "dialog slide step {step} is outside the 16-entry table: the original reads beside it (glitch candidate)" | `slide_step` (and so `update_dialog`) | yes (glitch candidate) |

No narrowed domain beyond the types K0-D fixed: the portrait of `conversation_box_status` is an `i16` and the status a `u8` (the original passes `s32`; the zoombox's listener passes those types).

### Changes to code on main

Besides `subsystems/dialog.rs` (module doc, imports, the new items, unit tests, the two `DialogWorld` methods,
nothing of K0-D's declarations changed): `session.rs` (`SessionWorld::game_running`), `actors/framework/world.rs`
(`MusicWorld::remove_duck`), `actors/framework/test_stubs.rs` (the macro `k0d_dialog_world_stubs`), and the test worlds
listed above, each given an `unreachable!` body for the new method. In the runner: `port_tests/src/framework_stubs.rs`
(the copy of the macro) and the nine adapters. All of this is D-4b-5.

### Deferred entries closed

None (the TUs have no deferred entry).

### Fragments

`integration/`: `mapping.toml` (the two TU entries), `deviations.md`, `decomp_notes.md`, `lib_rs.txt`
(`pub mod subsystems_dialog;`: an adapter with `SPEC` and `candidate`; no helper module). No `types.toml`: the unit
declares no new record (the two new items are query traits), and K0-D's entries are unchanged. No `deferred.toml`,
no `cargo_deps.txt`.

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`: 132 mutants over
`subsystems/dialog.rs`, one oracle target per original function (`SUBSYSTEMS_DIALOG_ONLY`) and the unit tests
`subsystems::dialog`). Each mutant names the targets of the functions that reach the changed code (a change in
`active` is run by `func_800C0638` and the three functions that call it for real, and so on). The tickets, the result
paths, the counts and the line "source hash of the result = source hash of the final tree" are in the final answer
(the report is in the hashed tree, so it cannot hold the last result).

### Decisions a reviewer should check

- Not porting `func_800C0534` and `func_800C05B8` because `StartRequest` has no fields on main (versus declaring a second request type in `dialog.rs`: rejected, the leaf's trait method takes `StartRequest<Self>`).
- The two `DialogWorld` methods by place (`draw_conversation_zoombox`, `set_conversation_zoombox_y`) instead of the 4d form.
- `DialogTableSource` as a query trait of this file for the ROM table.
- `active` is `current != -1` (the assembly), not `!= -0x7FFF` (the plan).
- Five specification files instead of one, so that no case reads beside the slide's table (the test fails on any undefined case).

---

## Findings: bt_game_core::subsystems::dialog, the second rest (`rest_dialog_b`; wave 4b; plan `g4/dialog.md`; from `core2/1E99980.c`, `core2/1EAEB40.c` and `overlays/ba/dialog.c`)

The unit's brief lists 21 functions: `func_800C0534`, `func_800C05B8`, `func_800C0710`, `func_800C075C`, `func_800C07F4`,
`func_800C0808`, `func_800C082C`, `func_800C0850`, `func_800C0890`, `func_800D5270`, `func_800D527C`, `func_800D5298`,
`func_800D52A4`, `func_800D52B0`, `func_800D52CC`, `func_800D52F4` and `badialog_entrypoint_0` to `_4`.
**Ported and compared: 20.** **Dropped: 1** (`func_800C075C`, the defragmentation of the conversation's handles, D-20 as the
plan says; its alias is on `Conversation` since K0-D). `func_800D52B0` has the body of `func_800D5250` (`Dialog::reset_line`, ported
by the first rest) and an oracle entry of its own now.

The oracle: specifications `dialog.toml` (extended), `dialog_page.toml` (extended), `dialog_line.toml` (extended) and the new
`dialog_player.toml` (`overlays/ba/dialog.c`, overlay `badialog`); adapter `port_tests/src/subsystems_dialog.rs` (extended: a new
`PlayerCase` world and the arms for the new functions; no helper module), test `port_tests/tests/subsystems_dialog.rs`
(unchanged: its `SPECS` list gained the new file). Oracle runs until green: 3 (after two builds that failed to compile: the
private `LevelId` path and the `PlayerWorld` methods of five older adapters). The first run that compared failed 2620 cases of
the start functions on the adapter's hook table (an adapter fault, no port mismatch: see "Adapter traps"); the second run was
the same fault investigated with the hooks' addresses printed; the third (hooks as `#[inline(never)]` plain functions) was green
for every function. One more oracle run after the adapter learned to ask the roster again for a second slot (green). Gate runs: 1
full `gate_full.sh 6 --no-stamp` before the mutation check (green: the port's and the runner's checks, 443 suite tests), the last
one after the last edit is in the final answer.

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800C0534` | `start_dialog` | 4650 + 3 × 600 | four entries: all of camera target, owner and the three hooks present / all NULL / no owner / owner and page hook only; `enabled` 0, 1, 2, 0xFF; options at 0, the bit masks and 0xFFFF; the dialog at 0, 0x133A, -1 and 0x80000000; the portrait at -1 and the halfword's ends; hooks drawn from three functions each | 0 |
| `func_800C05B8` | `start_dialog_without_choice` | 2490 + 3 × 600 | the same four entries; the dialog as a whole word (0x10000, 0x7FFF8000, -1, the int minimum: the machine code stores `$a0` whole); the last word's high half (0x10005, 0x7FFFFFFF) is dropped, only the low halfword is the portrait; no choice hook | 0 |
| `func_800C0710` | `Conversation::previous_page` | 400 | `current` -1 and not; step -128 (wraps to 127), 0, 1, 127; flags 0x00, 0x10, 0x20, 0xFF | 0 |
| `func_800C07F4` | `Conversation::side_bit` | 600 | the flags byte at every combination of bit 2 with its neighbours | 0 |
| `func_800C0808` | `next_conversation_line` | 600 | one leaf call | 0 |
| `func_800C082C` | `Conversation::set_side_flag` | 610 | the argument's bit 0 with bits 1, 15 and 16 set (only bit 0 counts) | 0 |
| `func_800C0850` | `clear_dialog_choice` | 600 | both sides' flags at 0, 0x40, 0x80, 0xC0, 0xFF; the leaf's phase call | 0 |
| `func_800C0890` | `extra_box_status` | 616 | portrait and status at their types' ends | 0 |
| `func_800D5270` | `Dialog::end_line` | 200 | the three bytes at their special values | 0 |
| `func_800D527C` | `Dialog::start_line` | 209 | id 0, 1, 0xFE, 0xFF, 0x100, 0x1FF (the low byte plus one wraps to 0), -1 and the int ends | 0 |
| `func_800D5298` | `Dialog::line_started` | 200 | 0 and 1 (O1) | 0 |
| `func_800D52A4` | `Dialog::expression` | 200 | the byte zero-extended (0xFF) | 0 |
| `func_800D52B0` | `Dialog::reset_line` | 200 | same body as `func_800D5250` | 0 |
| `func_800D52CC` | `Dialog::set_speaker` | 205 | the speaker -1, 0x7FFF, -32768; `func_800D52B0` runs for real | 0 |
| `func_800D52F4` | `Dialog::speaker` | 200 | the halfword sign-extended | 0 |
| `badialog_entrypoint_0` | `player_dialog_closed` | 625 | the owner marker's halfword at +0x1A at 0, 0x1F, 0x20, 0xFFE0, 0x7FE0, 0xFFFF (the player is its bits 15 to 5: 0 to 2047); the two words at their ends; no result is compared | 0 |
| `badialog_entrypoint_1` | `player_dialog_page` | 600 | does nothing | 0 |
| `badialog_entrypoint_2` | `player_dialog_choice` | 600 | answers 0 | 0 |
| `badialog_entrypoint_3` | `start_player_dialog` | 680 | the player -1 to 8; the player's marker (`func_8008E938`) an object or NULL; the position written by `func_8009C128` into a local; the hooks as the loader stubs' addresses; the result is `func_800C0534`'s word (no `return`) | 0 |
| `badialog_entrypoint_4` | `start_player_dialog_once` | 780 | the flag set and clear (the stub answers per call: the second answer may differ from the first); the start's word 0 and not; `badialog_entrypoint_3` runs for real | 0 |

Unit tests (`subsystems::dialog::tests`, 13 new, 32 in all): the start functions' request (every word, the hooks by
calling them, no choice hook, the whole-word dialog, `enabled` 0), the panic for options above 16 bits, the page back,
the side bit and the guard bit, the cleared choice bits and the phase, the forwards, the line state (wraps, the speaker
after the reset), the close hook (the order and the panic without an owner), the page and choice hooks, the player's dialog
(order, owner, hooks, no owner) and the once-per-flag start.

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `PlayerWorld` (`actors/framework/world.rs`) | `player_marker(slot) -> Option<MarkerId>` | `func_8008E938` (4c's `PlayerMarker::marker`; `g4/progress.md` names `player_marker` for the same call) | `badialog_entrypoint_3` |
| `PlayerWorld` | `set_dialog_value_a(slot, value)` | `func_8009AD20` (4c's `Interrupt::set_word`; the name is the plan's) | `badialog_entrypoint_0` |
| `PlayerWorld` | `set_dialog_value_b(slot, value)` | `func_8009AD2C` (the same) | `badialog_entrypoint_0` |
| new query trait `MarkerPlayer` (`dialog.rs`) | `marker_player(marker) -> PlayerSlot` | the marker's halfword at +0x1A, bits 15 to 5 (the plan's F109: "state, not a call") | `badialog_entrypoint_0` |

Reused, not declared again: `PlayerWorld::player_own_position` (`func_8009C128`), `PlayerWorld::interrupt_player`
(`func_800F7B9C`, which 4c merges with `func_8009E7C8`, the callee the original names), `ProgressWorld::progress_flag` and
`store_progress_flag`, `DialogWorld::start_dialog`. Searched before declaring: `player_marker`, `set_dialog_value`,
`marker_player` (grep over `crates/` and `port_tests/`): none on main.
Stubs of the new methods: in the existing macro `unreached_player_volumes` of `actors/framework/test_stubs.rs` (split into
`unreached_player_volumes_but_dialog` and the new `unreached_player_dialog`, so that a world that gives the three methods a body
can still use the first), the runner's copy in `port_tests/src/framework_stubs.rs`, and `unreached_player_dialog!` in the five
adapters that implement `PlayerWorld` without those macros (`subsystems_camera_dynamic_world.rs`, `subsystems_camera_k1a_world.rs`,
`subsystems_collision_volumes/area.rs`, `subsystems_collision_volumes/push.rs`, `subsystems_ui_world.rs`). The adapter of this unit
gives the three methods real bodies.

### Changes to code on main

- `StartRequest<W>` has the fields of 4d L3's compiled form (D-4b-12): `dialog: i32`, `options: StartOptions`,
  `camera_target: Option<Vec3>`, `owner: Option<MarkerId>`, `hooks: DialogHooks<W>`, `portrait: i16`. Every use on main only
  names the type in a method signature, so nothing else changed. `StartOptions(u16)` is declared (with L3's bit constants).
- The module doc of `subsystems/dialog.rs`: the "not ported yet" paragraph is replaced.
- The files of "Declarations added".

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F101 (`func_800C05B8`) | the free function `start_dialog_without_choice` takes `dialog: i32`; the trait method `DialogWorld::start_dialog_without_choice` (K0-D) keeps `dialog: i16` | the plan's [D] note and F101: the dialog is the caller's whole word; an `i16` cannot carry a word with high bits | `oracle_build/us`: `sw a0,48(sp)` ... `lw a1,48(sp)`; the oracle's dialog inputs 0x10000, 0x7FFF8000, the int minimum. The coordinator may widen the trait method (a world's implementation forwards `i32::from(dialog)` for now) |
| F101 (`start_dialog` options) | a word above 16 bits panics ("dialog start options 0x... do not fit the leaf's halfword (narrowed domain)") | `StartRequest::options` is 4d L3's `StartOptions(u16)` (fixed); the brief: a value outside the domain panics, never cut silently (rule O5: the callers' flags may come from tables) | unit test `start_options_above_sixteen_bits_panic`; DEVIATIONS row (fragment) |
| F109 (`player_dialog_closed`) | an owner of `None` panics ("the player's close hook of a dialog without an owner reads beside the marker (glitch candidate)") | the original reads the halfword at address 0x1A without a test; the plan's contract names no stop point | unit test; DEVIATIONS row (fragment, glitch candidate) |
| F111 (`start_player_dialog`) | `DialogWorld::start_dialog` (the trait method) is called, not the free function `start_dialog` | R-reach: `ba` reaches the dialog front end (`core2`) through its service trait; the free function would be the same module's call | the plan's F111 signature (`W: PlayerWorld + DialogWorld + MarkerPlayer`, no `DialogState`) |
| F101 (`start_dialog`'s `StartRequest`) | `StartRequest` fields are public and `camera_target` is a copy (`Option<Vec3>`) | L3's compiled form | – |
| C7 (`func_800F53D0`) | the roster's record of the player is not a call of the port | 4c merges `Players::get` into the slot-based world methods; the adapter asks the oracle's stub of `func_800F53D0` where the port first uses the player (the same place in the log: nothing is logged between) | `dialog_player.toml` header; [A] below |
| F109 to F112 (hooks) | the hook values are the port's functions (`player_dialog_closed::<W>` etc.); the original passes the addresses of the loader stubs `_badialog_entrypoint_0` to `_2` | the hooks are `fn` words (4b fixes `fn` hooks) | the adapter compares them by function address and logs the loader stubs' addresses |

### C lookups

| Function | Kind | What the C (or the machine code) showed that the plan did not say |
|---|---|---|
| `func_800C05B8` (C and machine code) | unverifiable ([D]) | the dialog word is the whole register (`sw a0,48(sp)`, `lw a1,48(sp)`); the portrait is `lh 74(sp)`, the low halfword of the seventh word; the choice hook is the literal 0 |
| `badialog_entrypoint_0` to `_4` (machine code, overlay `badialog`) | unverifiable (the oracle cannot see the hooks' identity otherwise) | `func_8009C128` is called with the player as it is and a local vector; the hooks are the core's loader stubs `0x800847C0`, `0x800847C8`, `0x800847D0`; `badialog_entrypoint_3` leaves the call's word in `$v0`; the flag is read, the start run, the flag stored 1 and read again |
| `func_800D527C`, `func_800D52CC` (C) | plan unclear | the expression byte is the id's low byte plus one in 8 bits (the C's `& short(-1)` is the identity); `func_800D52CC` calls `func_800D52B0` first, which also stores -1 in the speaker |
| `func_800C0534` (C) | plan unclear | the portrait is the low halfword of the eighth word (`short unk_0 = param_7`); the `enabled` test indexes the byte `D_80128A30[0 & 0xFF]` |

### Adapter traps (not port findings)

- A port hook compared by function address needs one function per kind with one address: a generic function
  (`close_hook::<N>`) and a tiny non-generic one were each instantiated more than once in a release build (different
  addresses for the same function), so the adapter's hook table failed 2620 cases. The hooks are `#[inline(never)]` plain functions.
- `fn_addr_eq` of the player's own hooks (`player_dialog_closed::<PlayerCase>`) in `PlayerCase::start_dialog`: the same
  risk in principle (a generic function of another crate); all 680 + 780 cases pass in the current build, and a false
  inequality would show as a panic ("the hook is not the player's own"), never as a false pass.

### Findings

- **[G, glitch candidate]** `badialog_entrypoint_0`: the close hook reads its owner marker without a NULL test (see the deviation); DEVIATIONS row.
- **[G, narrowed domain]** the options of a start above 16 bits (see the deviation); DEVIATIONS row.
- **[D]** `func_800C05B8`'s `s16` parameter is read as a whole word; `badialog_entrypoint_3` has no `return`; `func_800D527C`'s mask is the identity (DECOMP_NOTES rows).
- **[A]** The oracle cannot see `Dialog::line_started` being a `bool` (O1: the three writers store 0 and 1, the spec draws 0 and 1).
- **[A]** The oracle's camera target is three random floats of an object; the leaf's stub logs them; whether the leaf copies or keeps the pointer is the leaf's.
- **[A]** The marker's player (`+0x1A >> 5`) is read by the adapter (`MarkerPlayer`), the oracle checks the slot through the stub arguments (the record `func_800F53D0` is asked for that slot).
- **[Q]** B-10: no float is computed here; the camera target's floats are copied.
- Functions without a caller in the game (decomp `dd255b2`): none of the 20 (`func_800C0808` has no caller of its own: it is the leaf's forward, the plan's C5 "none"; `func_800C0890`'s only caller is the leaf).

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "the player's close hook of a dialog without an owner reads beside the marker (glitch candidate)" | `player_dialog_closed` | yes (glitch candidate) |
| "dialog start options {options:#x} do not fit the leaf's halfword (narrowed domain)" | `start_dialog` (and so `start_dialog_without_choice`) | yes |

### Deferred entries closed

None (no deferred entry names these functions).

### Fragments

`integration/`: `mapping.toml` (the three TU entries), `types.toml` (`StartRequest` completed, `StartOptions`),
`deviations.md` (two rows), `decomp_notes.md` (three rows). No `lib_rs.txt` (the adapter module `subsystems_dialog` exists on
main), no `deferred.toml`, no `cargo_deps.txt`.

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`). The tickets, the counts, the survivors and
the line "source hash of the result = source hash of the final tree" are in the final answer (the report is in the hashed tree, so
it cannot hold the last result).

### Decisions a reviewer should check

- `start_dialog_without_choice` takes the whole word while the trait method keeps `i16` (above).
- The panic for options above 16 bits instead of a silent cut.
- `player_dialog_closed` panics for no owner.
- The three `PlayerWorld` methods and their names (`player_marker` is the name `g4/progress.md` already uses; if that unit declares it too, one declaration must go at integration).
- The split of the stub macro `unreached_player_volumes`.
