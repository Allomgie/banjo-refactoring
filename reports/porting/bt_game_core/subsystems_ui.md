## Findings: bt_game_core::subsystems::ui, the first rest (`rest_ui_a`; wave 4b; plan `g4/ui.md`; from `core2/1E7AB30.c`, `core2/1E99980.c` (the pause part), `core2/1EABAC0.c`)

The unit's brief lists 31 functions. **Ported and compared: 20** (plus `func_800C08C0`,
dropped by the plan, D-20). **Not ported: 10**, because a declaration that the shared step
K0-D did not make is missing (the brief: stop at the function, report exactly what is
missing); the list is under "Missing declarations". The oracle: three specifications
(`verification/specs/bt_game_core/subsystems/ui.toml`, `ui_pause.toml`, `ui_counters.toml`),
adapter `port_tests/src/subsystems_ui.rs`, test `port_tests/tests/subsystems_ui.rs`:
10 511 cases, 0 mismatches. Oracle runs until green: 3 (the first two stopped on adapter
faults: a global named without the build, and same-TU callees that must be `allow`ed); a fourth after the first mutation job, which showed the test never drew the stubs' answers for the counters (`stub_outputs`), so `func_800FA708` always answered 0: fixed.

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800A13A0` | `HealthDisplay::note_level_entered` | 500 | the ten bytes compared | 0 |
| `func_800A1658` | `HealthDisplay::request_change` | 507 | argument 0x100, 0x111, 0xFFFFFFFF against bytes 6 and 8 at 0, 1, 0x11, 0xFF | 0 |
| `func_800A1694` | `HealthDisplay::request_hide` | 500 | no `return` in the C | 0 |
| `func_800A16A4`, `func_800A16B0` | `HealthDisplay::change`, `style` | 500 each | | 0 |
| `func_800A16BC` | `HealthDisplay::hold` | 500 | byte 5 at 0, 1, 0xFE, 0xFF: both wraps | 0 |
| `func_800C08F8`, `func_800C0920`, `func_800C0948` | `open_pause_menu`, `close_pause_menu`, `update_pause_menu` | 300 each | the menu's word 0 and non-zero; `close` calls the leaf at word 0 too; the leaf's answer 0 and 1 | 0 |
| `func_800C0A2C` | `reset_pause_layer` | 300 | empty | 0 |
| `func_800C0BB4` | `Hud::pausing_player` | 300 | no caller in the game | 0 |
| `func_800C0F8C` | `keep_paused_frame` | 302 | stub order: draw switch, spare image, frame image, copy (images drawn per case, so a swap shows) | 0 |
| `func_800C1044` | `resume_world_drawing` | 302 | the argument is never read | 0 |
| `func_800D21D0` | `Counters::entry` | 600 | the pointer into the entries' block, items 0xC0, 0x11A and the HUD items | 0 |
| `func_800D21F0` | `Counters::slot_of` | 600 | the test arranges the slots: item in a slot, all free, all taken, a mix (the order of the group) | 0 |
| `func_800D225C` | `Counters::free_slot` | 600 | the same arrangement; the dead load is not ported | 0 |
| `func_800D22C8` | `Counters::first_slot` | 600 | groups 0, 1, 8..11 (counts 1, 2, 4), 25 | 0 |
| `func_800D22E0` | `show_entry` | 600 | 39 float traps (NaN, infinity, beyond the int range); stub answers 0 and 1 | 0 |
| `func_800D2398` | `counter_visible` | 3 x 600 | one entry per answer of `func_800FA8E8` (-1, 0, 1) | 0 |
| `func_800D2438` | `Counters::reset` | 600 | the byte at +3 of each entry stays | 0 |

Unit tests (`subsystems::ui::tests`): the change request's comparisons (byte, above a byte, pending),
the hold's wrap, the slot searches' order, the reset, the table's bounds, and the four panics.

### Missing declarations (functions not ported, with what each needs)

None of these is a decision: each is a service method or trait of another module that
K0-D did not declare (the K0-D report: "Left with the rests"), and the brief forbids a rest porter
to edit those traits. `mapping/deferred.toml` entries are in the fragment.

| Function | Needs |
|---|---|
| `func_800A1240` | `PlayerWorld::health_display_style` (`func_800D5210`) |
| `func_800A1294` | `PlayerWorld::health`, `max_health` (`func_800D4E7C`, `func_800D4EB8`) |
| `func_800A1364` | `PlayerWorld::init_health` (`func_800D517C`), `starting_transformation` (`func_8009E958`) |
| `func_800A13B0` | `PlayerWorld::party_swapped_on_entry`, `swap_running` (`func_800F8B64`, `func_800F99E8`) |
| `func_800A1450` | the five above, `refill_health_on_change` (`func_800D5034`), `show_air_meter` (`func_800CF7F4`, 4c-2), `ScreenEffectWorld::transition_finished` (`func_800C95D4`) |
| `func_800A1624` | `func_800A1294` (it calls it directly) |
| `func_800C0984` | `SessionWorld::game_sub_mode` (`func_800A8178`), the owner of `func_800D58CC`, and `func_800C0FD8` |
| `func_800C0FD8` | `ModelWorld::release_deferred_assets` (`func_800D6E54`); `FrameworkWorld::release_stale_resources` is on main |
| `func_800C0A34` | `ScreenEffectWorld::transition_finished`, `transition_covers_screen` (`func_800C9510`), the pad reader `InputWorld` (`func_80015FA0`; the plan's own trait, to be declared in `ui.rs` with the function) |
| `func_800D23E8` | `func_800FA874` (`slot_settled_in`): the next part ports it; it is no method of `UiWorld` (`UiWorld::slot_settled` is `func_800FA934`) |

`ScreenEffectWorld`, `PlayerWorld`'s health and party methods and `ModelWorld::release_deferred_assets` are the
group stand-ins of `g4/progress.md` (marked NEW there). `FrameImageWorld` (the frame images and their copy) is the
plan's own trait for this unit and is declared in `ui.rs`.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F41, F42, F43, F45, F46, F47, F53, F55, F56 (`func_800C0FD8`), F62 (`func_800D23E8`) | not ported | the declarations above are missing | `cargo check` of the bounds the plan gives: no such method on main |
| F50 | `#[doc(alias = "func_800A16B0")]` on `HealthDisplay::style`, not on `change` | the plan's aliases put `A16B0` on `change`; `style` reads the byte `A16B0` reads | the C: `A16A4` returns byte 7, `A16B0` byte 9 |
| F62 | `counter_visible` carries `func_800D2398` only | `func_800D2820` (the wrapper) is a later part's function; its part adds the alias | the brief's list |
| C8, C12 | `show_entry` and `counter_visible` reach `func_800FA708`, `func_800FA9B4`, `func_800FA8E8` through `UiWorld` (`show_in_slot`, `set_slot_extra`, `slot_state`) | the slot functions belong to a later part and are not on main; the plan reaches own-module functions directly, which cannot compile yet | the later part replaces the three calls by direct ones and lists the functions under `allow` in `ui_counters.toml` |
| C5 | `close_pause_menu` calls the leaf, then sets the field to `None` | `UiWorld::free_pause_menu` "addresses `Hud::pause_menu`" and may not take it; the original frees and then stores 0 | the C |
| §6, §9 | three specifications (one per TU: `ui.toml`, `ui_pause.toml`, `ui_counters.toml`), `callees = "function"` | the specification format has one `tu` per file; the TUs' other functions are stubs or `allow` | `SpecFile::tu` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| all functions of `core2/1E7AB30.c`, `1E99980.c` (the pause part), `1EABAC0.c` (to `func_800D2438`) | plan unclear | the plan's contract rows name the callees by role; the C gave each callee's address, which decided which method on main answers it (this is how the missing declarations above were found) |
| `func_800C0F8C`, `func_800C1044` (plan: no C, P4-25) | unverifiable | read from the build's machine code (`oracle_build/us`): `func_800C0F8C` calls `func_800EA34C(0)`, stores 2 at 0x80128B00, asks `func_8001A0A8` then `func_80014F00`, calls `func_800C0BC0(gfx, spare, frame)`; `func_800C1044` is `func_800EA34C(1)` and never reads its argument |
| `func_800A1618` (vitals; not in this unit) | confirm | the machine code stores to 0x80127092: byte 2 of the health block (see the findings) |

### Findings

- **[G, unknown]** `func_800A1618` (the vitals' no-damage flag, `D_80127092`) writes byte 2 of the health display's block `D_80127090`, which `func_800A13B0` overwrites on every map entry and `func_800A1450` reads. One byte serves two states. DEVIATIONS row ("not yet ported"); the decision (which module owns the byte; whether `HealthDisplay::hidden_on_entry` and the vitals' flag stay one field) belongs to the coordinator and 4c's vitals plan.
- **[G, latent]** `func_800D21D0`, `func_800D21F0`, `func_800D225C`, `func_800D22C8`: an item or a group outside the tables, or an empty group, reads beside the tables. The port panics with unique messages ("counter item outside the table", "counter group outside the groups' table", "empty counter group"); three DEVIATIONS rows, glitch candidates. Unit tests cover the panics; the oracle cases stay inside the tables (R-7.3: items 0xC0..0x11A, groups 0..25).
- **[D]** `func_800C1044` has an unused argument; `func_800C0F8C` has no `return`; `D_80127092` is a byte of `D_80127090` (DECOMP_NOTES rows).
- **[E]** `func_800D22E0` and `func_800D2398` take the entry (a pointer) and the item in the original; the port takes the item and reads the entry from the table (plan F57, F61): every caller passes the table's entry of the item. The oracle gives the original an entry of its own and the adapter puts it into the table before the call, so the equivalence is compared for any entry, not only the table's.
- **[A]** `func_800D225C`'s dead load through the unset local: the original returns the same slot for every case; the port does not load. The oracle cannot show a difference that never reaches a result.
- **[A]** The pause menu's record is the leaf's: `PauseMenu` is still an empty provisional record, so the adapter keeps the leaf's word beside the `Hud` and compares the word `D_80128AF0` (zero or the leaf's answer). L4's real record needs this adapter step revisited.
- **[A]** `func_800C0F8C`'s copy (`func_800C0BC0`) is a stub: it writes display-list commands, which the ported `bt_render::gfx::frame_copy::copy_frame_image` compares (`reports/porting/bt_render/gfx.md`). The cursor argument is an opaque word in the specification.
- **[Q]** B-10: the display `displayed` (an `f32`) of the entry layout carries the default B-10 specials; `func_800D22E0` converts it with `truncate_to_i32`, so a value just above the smallest normal truncates to 0 on both sides (no deviation).
- Functions without a caller in the game (decomp `dd255b2`): `func_800A16B0` (`HealthDisplay::style`), `func_800C0BB4` (`Hud::pausing_player`).

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "counter item outside the table: {item}" | `Counters::entry`, `entry_mut` | yes (glitch candidate) |
| "counter group outside the groups' table: {group}" | `slot_of`, `free_slot`, `first_slot` | yes (glitch candidate) |
| "empty counter group {group}: the original reads the next list" | `Counters::first_slot` | yes (glitch candidate) |

### Changes to code on main

None outside `subsystems/ui.rs` (module doc, imports, the new items, unit tests). The root file is the plan's one file (§6), so
the functions went into it; no declaration of K0-D was changed.

### Deferred entries closed

None. The fragment adds three entries (the ten functions above) with `waits_for_step`.

### Fragments

`integration/`: `mapping.toml` (the three TU entries), `deferred.toml`, `deviations.md`, `decomp_notes.md`, `lib_rs.txt` (`pub mod subsystems_ui;`, an adapter with `SPEC` and `candidate`; no helper modules). No `types.toml`: the unit declares no new record (K0-D's entries stand); `FrameImageWorld` is a trait.

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (51 mutants over `subsystems/ui.rs`; one oracle target, the three
specifications, and the unit tests). The ticket, the result path and the counts are in the final answer (the report is in the hashed tree).

### Decisions a reviewer should check

- Not porting ten functions because a service method is missing (versus declaring plan-private query traits in `ui.rs`): the brief and the author's rule (no edits of foreign traits, stop and report) decided it.
- `show_entry`, `counter_visible` calling the slot functions through `UiWorld` until the next part.
- `hidden_on_entry` shares its byte with the vitals' flag (finding above).

---

## Findings: bt_game_core::subsystems::ui, the second rest (`rest_ui_a2`; wave 4b; plan `g4/ui.md`; from `core2/1E7AB30.c`, `core2/1E99980.c`)

The unit's nine functions are **ported and compared: 9 of 9**. The oracle: four specifications now
(`ui.toml` and the new `ui_update.toml` for `core2/1E7AB30.c`, `ui_pause.toml` for `core2/1E99980.c`,
`ui_counters.toml` unchanged), adapter `port_tests/src/subsystems_ui.rs` with the helper module
`subsystems_ui_world.rs`, test `port_tests/tests/subsystems_ui.rs`: 16 926 cases over the whole adapter, 0 mismatches.
Oracle runs until green: 1 (green at the first run; the cases were then checked by the mutation job, see the final answer).

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800A1240` | `set_health_transformation` | 509 | transformation 0, 1, 9, 0x11, 0x1F, 0xFF, 0x100, 0x111, -1 (byte 6 is the low byte) | 0 |
| `func_800A1294` | `show_health_display` | 500 | health and maximum from 0, 1, 2, 3, 4, 0x13, 0xFF (the test draws them); bytes 4 and 7 at 0 in most cases; each of the four conditions failing alone | 0 |
| `func_800A1364` | `reset_health_display` | 500 | `func_800A1240` runs for real (`allow`) | 0 |
| `func_800A13B0` | `prepare_health_display` | 504 | map 0, 1, 0x1FF, 0xFFFF; the two section tests are separate stub calls (`per_call`); [D] both lookups take the argument | 0 |
| `func_800A1624` | `set_health_display` | 500 | show 0, 1, -1, 2, 0x100, the int limits; `func_800A1294` runs for real | 0 |
| `func_800A1450` | `update_health_display` | 3000 | every pending byte 0 and 1, byte 7 0, 1, 2, 0xFF, byte 8 0x11 and not, health 0 to 4; items 0xCF, 0xCD, 0xC9 placed in a slot of their group in half of the cases each (`func_800D2820` and the lookups run for real) | 0 |
| `func_800C0984` | `draw_pause_layer` | 300 | game mode 4 and others, sub-mode 0, 1, 2, -1, drawn 0 and 1, menu word 0 and not, countdown 0, 1, 2 and the int limits; `func_800C0FD8`, `func_800C0F8C`, `func_800C1044` run for real | 0 |
| `func_800C0FD8` | `show_paused_frame` | 302 | countdown 0, 1, 2, -1, the int limits; image order and copy direction by the stubs' arguments | 0 |
| `func_800C0A34` | `pause_pressed` | 300 | level 0 and not, each of the first chain's three tests, single player and multiplayer, 0 to 4 players, the pad's answer 0, 1, 2, -1, the flags 0x6B6 and 0x6E3 | 0 |

No function ended in a trap. Unit tests: the module's existing ones; none was added for the nine (a unit-test world
would have to implement twelve service traits for what the oracle compares bit for bit; no function of the nine panics).

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `PlayerWorld` | `health(transformation: i32) -> u8` | `func_800D4E7C` (4c `HealthTable::current`) | `func_800A1294`, `func_800A1450` |
| `PlayerWorld` | `max_health(transformation: i32) -> u8` | `func_800D4EB8` (4c `HealthTable::max`) | `func_800A1294` |
| `PlayerWorld` | `refill_health_on_change(from: i32, to: i32)` | `func_800D5034` (4c `refill_on_change`) | `func_800A1450` |
| `PlayerWorld` | `init_health()` | `func_800D517C` (4c `init_health`) | `func_800A1364` |
| `PlayerWorld` | `health_display_style(transformation: i32) -> u8` | `func_800D5210` (4c `HealthTable::first_byte`) | `func_800A1240` |
| `PlayerWorld` | `starting_transformation() -> i32` | `func_8009E958` (4c `PlayerHandover::transformation`) | `func_800A1364` |
| `PlayerWorld` | `party_swapped_on_entry() -> bool` | `func_800F8B64` (4c `party_byte_f9`) | `func_800A13B0` |
| `PlayerWorld` | `swap_running() -> bool` | `func_800F99E8` (4c `Party::swap_running`) | `func_800A13B0` |
| `PlayerWorld` | `show_air_meter(show: bool)` | `func_800CF7F4` (4c-2 `show_air_meter`) | `func_800A1450` |
| `SessionWorld` | `game_sub_mode() -> i16` | `func_800A8178` | `func_800C0984` |
| `ModelWorld` | `release_deferred_assets()` | `func_800D58CC` (`bt_assets::cache`) | `func_800C0984` |
| `ModelWorld` | `collect_unused_assets(pass: i32)` | `func_800D6E54` (`AssetCache::collect_garbage`) | `func_800C0FD8` |
| new trait `ScreenEffectWorld` (in `ui.rs`) | `transition_covers_screen() -> bool`, `transition_finished() -> bool` | `func_800C9510`, `func_800C95D4` (`bt_render::effects::transition_objects`) | `func_800A1450`, `func_800C0A34` |
| new trait `InputWorld` (in `ui.rs`, the plan's own) | `start_hold_frames_when_ready(pad: usize) -> i32` | `func_80015FA0` (`bt_input::controller`) | `func_800C0A34` |

Stubs: `unreached_player_health!` (called by `unreached_player_world!`), the two `ModelWorld` methods inside `unreached_model_core!`
(and, for the worlds that do not use it, explicit bodies in `markers.rs`, and `unreached_model_release!` in the runner's
`framework_resource_stubs.rs`), `game_sub_mode` explicit in the six other `SessionWorld` test worlds (two in the crate, four adapters); the macros are in `test_stubs.rs` and, as copies, in the runner's `framework_stubs.rs` / `framework_resource_stubs.rs`. The new traits have no other implementer than the adapter.
`ScreenEffectWorld` has no owner file on main (`bt_render::effects` is a lower crate; INTERFACE 5.2.2 only fixes the name):
it is in `ui.rs` until the coordinator moves it; another unit declaring it at the same time must be merged with it.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F41 to F47 | the transformation is an `i32` (the original's `int`), not `TransformationId`; the new `PlayerWorld` methods take and give `i32` | `TransformationId` is not on main and two plans use it; `PlayerWorld::main_player_transformation` is `i32` | `grep` of `crates/`; the machine code passes words |
| F41, F46, F47 | bounds add `UiWorld` (`set_health_transformation`), and the counters of the later part (`func_800D2748`, `func_800D2498`, `func_800D24E8`, `func_800D284C`) are reached through `UiWorld` (`set_counter_style`, `show_counter`, `set_counter`, `hide_counter`) | the plan calls `Counters::set_style` etc. directly; those functions are a later part's and are not on main (as the first rest did for the slot functions) | `UiWorld` on main has the four methods; the later part replaces the calls by direct ones and adds them to `allow` |
| F46 | `counter_visible(world, item)` is a direct call, `func_800D2820` is its wrapper (`allow` of `func_800D2820`, `func_800D2398`, `func_800D21D0`, `func_800D21F0` in `ui_update.toml`) | the plan's C3 and R-reach: the function is on main | [D] `func_800D2820` returns its callee's result |
| F53, F56 | `draw_pause_layer` bounds: `UiState + UiWorld + SessionWorld + ModelWorld + ManagerWorld + FrameworkWorld + FrameImageWorld`; `show_paused_frame`: `UiState + ModelWorld + FrameworkWorld + FrameImageWorld` (no `ManagerWorld`) | `func_800FFD10` is `FrameworkWorld::release_stale_resources` (K0-D); the draw switch is only reached by the helpers of `draw_pause_layer` | the C; `func_800FFD10(2)` is `release_stale_resources(false)` (the argument 1 is "ten at most") |
| F55 | `pause_pressed` takes `ManagerWorld::current_level` for `LevelQuery`, `DialogWorld::dialog_active` and `CutsceneWorld::in_cutscene` | `LevelWorld` (a `progress.rs` plan item) is not on main; `current_level` is the state `D_8012762C` | `ManagerWorld::current_level(&self)` |
| C7 | the single-player branch asks `func_800F6438` and `func_800DB9B0` whatever the first chain gave (the plan says "each only after the one before") | the machine code does (`func_800F6438` is called unconditionally, `func_800DB9B0` when the player is present) | disassembly of `func_800C0A34`; the oracle compares the call log |
| C6 | `world_drawn` is a `u8` and the spec draws it from 0 and 1 | the original stores only 0 and 1 in it (ROM's first value is 1); a wider word is outside the domain | the C |
| §9 | one more specification file, `ui_update.toml`, for `func_800A1450` | it runs the counters' lookup for real and so needs the counters' table, the slots' items and the groups' lists as state | the file's header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800A13B0` (plan: [D], confirm from the assembly) | unverifiable | the machine code passes `$a0` to the first `_gcsectionDll_entrypoint_2`: both lookups take the map (the plan said "the current map") |
| `func_800A1240` | plan unclear | `func_800D5210` takes the transformation (`$a0` untouched), as the C-level call without an argument hides; the style stored is the callee's low byte |
| `func_800C0A34` | plan unclear | the order of the calls (above) and that the level is a byte read by the function itself |
| `func_800C0FD8` | unverifiable | the two releases take 2; the frame buffer's image is asked first, then the spare image, and the copy gets the frame buffer's as the destination |
| `func_800D2820`, `func_800D2398` (C) | plan unclear | the wrapper returns its callee's result; `func_800D2398` answers 0/1 |
| `func_800FFD10` (C) | plan unclear | the argument 1 means "ten at most", 2 "every actor" |
| `func_800D4E7C`, `func_800D4EB8` (machine code) | stub types | both load a byte (`lbu`): the stubs return `u8` |

### Findings

- **[G, unknown]** `func_800C0A34`: in single player the controlled player is tested but pad 0 is asked and slot 0 stored. Reproduced (DEVIATIONS row, fragment `deviations.md`).
- **[D]** `func_800A13B0` calls its first lookup without an argument, `func_800A1240` calls `func_800D5210` without one, `func_800D2820` and `func_800D27F4` are `void` wrappers that return their callee's result (DECOMP_NOTES rows, fragment `decomp_notes.md`).
- **[D]** `func_800A1624` and `func_800A1694` have no `return` (K&R); no caller reads it (already in the plan, C4).
- **[A]** `_gcsectionDll_entrypoint_2` is a stub that answers 0 or 1 (the record word) and `_gcsectionDll_entrypoint_3` answers 0 or 1; the original stores the raw answer of the second in bytes 2 and 5, the port stores `u8::from(bool)`. The plan says the section test is 0/1; the oracle cannot show a difference for any other answer.
- **[A]** The health and the maximum (`func_800D4E7C`, `func_800D4EB8`), the game mode and sub-mode, the players' count and the pad's answer are drawn by the test from small sets (`tweak` in `tests/subsystems_ui.rs`), the health display's pending bytes are kept in 0 or 1 in most cases: random 32-bit answers would almost never reach the branches. The sets are listed in the test's comments.
- **[A]** The pause menu's record is still the leaf's word (`PauseMenu` is empty, as in the first rest); `_gcnewpause_entrypoint_3` gets the cursor and the word.
- **[A]** `func_800A1450`'s `func_800FA8E8` stub (the box's query) answers 0 or 1 per call; -1 and 0 take the same path in `counter_visible` (checked by `ui_counters.toml`).
- **[Q]** The byte 2 of the health block is also the vitals' no-damage flag (`func_800A1618`): unchanged, a DEVIATIONS row exists ("not yet ported"); this unit does not decide it.
- **[Q]** `ScreenEffectWorld` and `InputWorld` live in `ui.rs` (see above); the coordinator decides where the first goes.
- Functions without a caller in the game: none of the nine.

### Glitch candidates and narrowed domains

None new (no function of the nine panics). The domain of `world_drawn` (0 and 1) and the transformation as an `int` are listed under deviations.

### Changes to code on main

| File | Change | Why |
|---|---|---|
| `actors/framework/world.rs` | nine methods on `PlayerWorld`, two on `ModelWorld` | D-4b-5 (the table above) |
| `session.rs` | `SessionWorld::game_sub_mode` | D-4b-5 |
| `actors/framework/test_stubs.rs` | `unreached_player_health!`, called by `unreached_player_world!`; two methods in `unreached_model_core!` | the stubs of the new methods |
| `actors/framework/{markers,population,player_sense,kit/util}.rs`, `world/transit.rs` (test modules only) | bodies for the new methods in the unit-test worlds | they implement the traits |
| runner `port_tests/src/framework_stubs.rs`, `framework_resource_stubs.rs`, and the adapters whose worlds implement the three traits (24 `impl` blocks) | the same stubs and bodies (one macro line or the `game_sub_mode` body each) | same |

### Deferred entries closed

`core2/1E7AB30.c`: `func_800A1240`, `func_800A1294`, `func_800A1364`, `func_800A13B0`, `func_800A1450`, `func_800A1624`; `core2/1E99980.c`: `func_800C0984`, `func_800C0A34`, `func_800C0FD8` (fragment `deferred.toml`). The entry of `func_800D23E8` stays (it waits for `func_800FA874`).

### Fragments

`integration/`: `mapping.toml` (the notes of the two TUs), `deferred.toml` (the removals), `deviations.md`, `decomp_notes.md`. No `types.toml` (no new record), no `cargo_deps.txt`, no `lib_rs.txt` (the adapter `subsystems_ui` is on main with its registry entry; `subsystems_ui_world` is a helper module: it needs `pub mod subsystems_ui_world;` in `port_tests/src/lib.rs`, without a registry entry).

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (212 mutants over `subsystems/ui.rs`, nine oracle targets by function, the module's unit tests). The ticket, the result path and the counts are in the final answer (the report is in the hashed tree).

### Decisions a reviewer should check

- `i32` for the transformation (no `TransformationId` on main), the nine `PlayerWorld` methods and the other additions as listed.
- `ScreenEffectWorld` and `InputWorld` in `ui.rs`.
- `counter_visible` called directly, the four counter functions of the later part through `UiWorld`.
- The unconditional `func_800F6438` and `func_800DB9B0` calls of `pause_pressed` (the machine code, against the plan's wording).
- Gate and oracle runs: one oracle run to green, two full port gates before the mutation job.
