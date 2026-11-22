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
