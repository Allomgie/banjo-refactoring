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

---

## Findings: bt_game_core::subsystems::ui, the third rest (`rest_ui_b`; wave 4b; plan `g4/ui.md`; from `core2/1EABAC0.c`, `core2/1ED3900.c`)

The unit's 32 functions are **ported and compared: 31 of 31 that the plan ports**; `func_800FA608` (the defrag of the
counters' boxes) is in the brief's list but dropped by the plan (D-20: the boxes are `Box`es, nothing can observe their
addresses), so there is nothing to port. With this part the module is complete (the plan's 62 functions: 60 ported, 2 dropped).
The oracle: five specifications now (`ui.toml`, `ui_update.toml`, `ui_pause.toml`, `ui_counters.toml`, and the new
`ui_slots.toml` for `core2/1ED3900.c`), adapter `port_tests/src/subsystems_ui.rs` with the helper module
`subsystems_ui_world.rs`, test `port_tests/tests/subsystems_ui.rs`: 32 526 cases over the whole adapter, 0 mismatches.

The earlier parts called the counters' and the places' functions through `UiWorld` and promised that this part would
replace those calls by direct ones (R-reach): done (see "Changes to code on main"), so the health display's specifications
(`ui.toml`, `ui_update.toml`) and the counters' (`ui_counters.toml`) now run `func_800D2498`, `func_800D24E8`, `func_800D284C`,
`func_800D2748`, `func_800D22E0` and the places' `func_800FA708`, `func_800FA9B4`, `func_800FA8E8`, ... for real (`allow`); only
the infobar overlay's entry points (`_scinfobar_entrypoint_N`) are stubs. They hold the counters' table, the slot items, the 48
places and the groups' lists as state.

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800D2498` | `show_counter` | 600 | values 0, 0x7FFF, 0x8000, 0xFFFF, 0x10000, 0x12345, the word's limits (halfword wrap; the display from the signed word); float traps of the display | 0 |
| `func_800D24E8` | `set_counter` | 600 (22 traps) | targets -1, 0, 1, 0x7FFF, -32768 in the entries (unused and used path); values around 0x8000; the show refusing (the display jumps to the target) | 0 |
| `func_800D2574` | `update_counters` | 600 (140 traps) | items placed in places of their group with the entry's style, a box and phase 2 in 4 of 10 cases; frame time 0 to 100 s (the cap 1.0, the floor 8); rising and falling; targets equal after truncation; NaN, infinity and out-of-range displays (float traps) | 0 |
| `func_800D2748`, `func_800D2770` | `Counters::set_style`, `set_now` | 600 each | style 0, 0x7F, 0x80, 0xFF; values around 0x8000 and 2^24 + 1 | 0 |
| `func_800D27A4`, `func_800D28E8`, `func_800D27C8` | `Counters::style`, `variant`, `slot` | 600 each | the slot found and not (items arranged in the group's places) | 0 |
| `func_800D23E8`, `func_800D27F4` | `counter_settled` | 600 each | the entry as an object of its own (`func_800D23E8`) and the wrapper; the box's is-shown 0 and 1; phase 2 and not | 0 |
| `func_800D2820` | `counter_visible` (added alias) | 600 | the wrapper of `func_800D2398`, which now runs `func_800FA8E8` for real (style 0x80 against a place's -128) | 0 |
| `func_800D284C`, `func_800D28A0` | `hide_counter`, `flash_counter` | 600 each | places with and without a box, the style matching and not | 0 |
| `func_800FA010` | `reset_counter_slots` | 500 | sides 0 to 3, 0x80, 0xFF; the rests at the halfword's limits; the easing's sum 76 | 0 |
| `func_800FA130` | `set_slot_phase` | 500 | each phase from each phase; hidden and not; a box and none | 0 |
| `func_800FA240` | `want_slot` | 500 | the request 0 and 1 against each phase | 0 |
| `func_800FA2C0` | `update_counter_slots` | 500 | the timer 0.0, -0.0, 0.5, 1, 2, -1 against the frame time 0 to 100 s; step -128, -1, 0, 1, 9, 10; each phase; wanted 0, 1, 2, 0xFF; hidden; positions wrapping in 16 bits | 0 |
| `func_800FA508` | `draw_counter_slots` | 500 | the draw byte 0, 1, 2, 0x80, 0xFF; special sequence and cutscene each alone and both; the places 10, 11, 45 | 0 |
| `func_800FA660`, `func_800FA6B8` | `free_counter_slots`, `set_slot_value` | 500 each | the variant as a whole word (0x100, the int limits); the value's limits | 0 |
| `func_800FA708` | `show_in_slot` | 500 | style 0x7F, 0x80, 0xFF, 0x100, -1, -128, -129 against the place's signed byte; variant 0xFF, 0x100, 0xFFFFFFFF against its byte; the box's item answer equal to the style in half of the cases; opening and refusing boxes | 0 |
| `func_800FA818`, `func_800FA874`, `func_800FA8E8`, `func_800FA934` | `slide_out_slot`, `slot_settled_in`, `slot_state`, `slot_settled` | 500 each | style 0x7F, 0x80 (never equal to a place's byte), 0xFF, -1, -128; each phase; with and without a box | 0 |
| `func_800FA9A8` | `CounterSlots::set_draw_enabled` | 500 | 0x100, 0xFF, -1, the int limits (the switch is one byte) | 0 |
| `func_800FA9B4`, `func_800FA9F4`, `func_800FAA34`, `func_800FAA74` | `set_slot_extra`, `set_slot_option`, `highlight_slot` (mode 1, 2) | 500 each | with and without a box | 0 |
| `func_800FAAB4` | `restyle_slot` | 500 | a box and none; the swap refused (the style stays stored) | 0 |

Unit tests (`subsystems::ui::tests`, 36 now): the places' phases and the box calls they make, the five panics of a missing box,
a place beyond 48, a step beyond the easing, the reset's positions, the signed style compare, the draw byte, the timer, the
slide in and out, the counters' first value (halfword wrap, "unused" path), the jump of the display, the rolling step and its
cap, the freed slot, the setters and the queries. A small world (`PlaceWorld`) implements `UiWorld` for them.

Oracle runs until green: 10 (the first four went to the adapter and the specification: a `Slot` layout copied twice into
`ui.toml`, the trap's partial state that the adapter did not store, the float traps that five entries had to declare (`traps = "float_to_int"`), the
`returns` of `func_800FA708`, NaN and infinity in the timer, which the game never has, and the entry table the adapter
overwrote for the functions that take the entry as an object). No mismatch of the port itself.

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `UiWorld` | `set_infobar_style(infobar: &mut Infobar, style: i32)` | `_scinfobar_entrypoint_3` (4d L4 `Infobar::set_style`) | `func_800FA6B8` |
| `UiWorld` | `set_infobar_extra(infobar: &mut Infobar, extra: i32)` | `_scinfobar_entrypoint_4` (4d L4 `Infobar::set_extra`) | `func_800FA9F4` |
| `UiWorld` | `set_infobar_tint(infobar: &mut Infobar, tint: i32)` | `_scinfobar_entrypoint_5` (4d L4 `Infobar::set_tint`) | `func_800FAA34`, `func_800FAA74` |
| `UiWorld` | `swap_infobar_item(infobar: &mut Infobar, item: i32) -> bool` | `_scinfobar_entrypoint_7` (4d L4 `Infobar::swap_item`) | `func_800FA708`, `func_800FAAB4` |
| `UiWorld` | `set_infobar_value(infobar: &mut Infobar, value: u32)` | `_scinfobar_entrypoint_8` (4d L4 `Infobar::set_value`) | `func_800FA6B8` |
| `UiWorld` | `set_infobar_max(infobar: &mut Infobar, max: i32)` | `_scinfobar_entrypoint_9` (4d L4 `Infobar::set_max`) | `func_800FA9B4` |
| `UiWorld` | `infobar_item(infobar: &Infobar) -> i32` | `_scinfobar_entrypoint_16` (4d L4 field `Infobar::item`) | `func_800FA708` |
| `UiWorld` | `infobar_is_hidden(infobar: &Infobar) -> bool` | `_scinfobar_entrypoint_21` (4d L4 `Infobar::is_hidden`) | `func_800FA2C0`, `func_800FA934` |
| `UiWorld` | `infobar_is_shown(infobar: &Infobar) -> bool` | `_scinfobar_entrypoint_22` (4d L4 `Infobar::is_shown`) | `func_800FA874`, `func_800FA708` |
| `UiWorld` | `infobar_is_opening(infobar: &Infobar) -> bool` | `_scinfobar_entrypoint_23` (4d L4 `Infobar::is_opening`) | `func_800FA708` |

Stubs: one unreached stub each in `k0d_ui_world_stubs!` of `actors/framework/test_stubs.rs` and in the runner's copy
(`framework_stubs.rs`); the unit-test worlds that use the macro (`population.rs`) and the runner's (`actors_framework_spawn_respawn.rs`)
need no further body. The adapter's `HudWorld` (and the helper module `subsystems_ui_world.rs`, which also implements
`EngineWorld` now) gives each method its stub call. `ScreenEffectWorld` and `InputWorld` are as the earlier part left them
(no new method).

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| §3, F80 to F86 (P2-54: "the infobar's record entry points are L4's `Infobar` methods") | the ten record entry points are required methods of `UiWorld` that take the slot's record | `Infobar` is an empty provisional record on main and has no method; a method of it cannot be called, and the oracle could not tell one box from another by a record with no content (the adapter makes the stubs' arguments from a word per box, see the specification's header: every box is the word 1) | `cargo check` (no such method); 4d L4 turns them into the record's methods |
| C14 (phases 2, 3 with no box panic) | phase 2 panics only when the place is not `hidden`; phase 3 always; the update's phases 2 and 3 panic with a message of their own | the C calls the box in phase 2 only when `hidden` is 0 (the function breaks out first), and in the update asks `_scinfobar_entrypoint_21` untested in both phases | the C of `func_800FA130` and `func_800FA2C0` |
| F66, F77 | `update_counters` and `update_counter_slots` read the frame time and call private bodies `roll_counters` and `advance_counter_slots` that take it | the unit tests run the bodies without an `EngineWorld` (fourteen methods) | private helpers (allowed) |
| F63, F65 | a private body `store_and_show_counter` returns `func_800D22E0`'s answer; `show_counter` drops it, `set_counter`'s unused path returns it | the machine code of `func_800D24E8` returns what `func_800D2498` left in `$v0` (plan: "likely", to confirm) | `func_800D2498`, `func_800D24E8` disassembled (`oracle_build/us`) |
| F84 | `set_draw_enabled` stores the argument's low byte as the `i32` field | `D_801357B0` is one byte (`sb`) and the draw test reads it with `lbu`; the plan's O1 "stores its argument" (an `int`) would draw a word the original reads as a byte | machine code of `func_800FA9A8`, `func_800FA508` |
| F62 | `counter_visible` also carries `func_800D2820` and `counter_settled` `func_800D23E8` and `func_800D27F4` | the plan's F62/F71 merge | the plan's aliases |
| F41, F43 (bounds) | `set_health_transformation` and `reset_health_display` bound `UiState + PlayerWorld` only, as the plan has them | the earlier part added `UiWorld` for the counters' call through the service; now direct | the plan's declarations |
| the brief's list | `func_800FA608` not ported | dropped by the plan (D-20) | plan §5, "Dropped" |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800FA130`, `func_800FA240`, `func_800FA2C0`, `func_800FA708`, `func_800FAAB4` (C of `1ED3900.c`) | plan unclear | the exact order and conditions the contract rows only name: phase 2 breaks out when `hidden` before the box call; `func_800FA708` reads the item after `func_800FA240` (a box made by the request is used) and gives the variant whole to `func_800FA6B8`; `func_800FA2C0` compares `wanted` with 1 exactly and the step as an unsigned word (a negative step is never below 10 and is then "above 10"); phase 3 compares the step signed |
| `func_800FA010` (C, machine code) | unverifiable (float to int) | the order of the float operations (`rest - dx * length`), the direction bytes (`1 - side`, `side - 2` as bytes) and the byte store of `D_801357B0` |
| `func_800FA508`, `func_800FA9A8` (machine code) | confirm | the draw switch is a byte; the three always-drawn places are the slots 10, 11, 45 (offsets 0x118, 0x134, 0x4EC); the arguments of the draw (`gfx`, the box, two halfwords) |
| `func_800D2498`, `func_800D24E8`, `func_800D22E0`, `func_800D27C8`, `func_800D27F4`, `func_800D2820`, `func_800D28A0` (machine code, the plan's [D] sites) | confirm | `func_800D21D0` takes the item in `$a0` in all of them; `func_800D2498` returns `func_800D22E0`'s answer, which `func_800D24E8` returns on its unused path; `func_800D27C8` returns the slot lookup's result, `func_800D27F4` and `func_800D2820` their callees'; `func_800D28A0` calls `func_800FAA74` and answers 1 |
| `func_800D2574` (machine code) | confirm | the macros `MAX(a, b) = (a < b) ? b : a` and `MIN(a, b) = (a < b) ? a : b` in the compare and select instructions: the floor is `distance < 8.0 ? 8.0 : distance`, the cap `1.0 < speed * time ? 1.0 : speed * time`; the style of the entry is passed as an unsigned byte (`lbu`) |

### Findings

- **[G, latent]** a place in phase 2 (not hidden) or 3 without a box, a value asked of a place without a box, a step above 10 and a place
  from 48 on: the original calls through a null record or reads beside its tables. The port panics with unique messages (below); five
  DEVIATIONS rows, glitch candidates (fragment `deviations.md`). The world's unload frees the boxes and its load resets the phases
  (`gs/worldDll`), so the null-record states exist only between the two.
- **[D]** `func_800D2498`, `func_800D27C8`, `func_800D28A0` call `func_800D21D0()` without an argument; `func_800D2498` is `void` but its
  answer is returned by `func_800D24E8`; `func_800D2748` and `func_800FA9A8` have no `return`; `func_800FA240` takes a `long`;
  `func_800FA130`'s case 2 compares a position with `target_y` through a cast; the variant of `func_800FA708` is stored as a byte and passed
  whole (DECOMP_NOTES rows, fragment `decomp_notes.md`).
- **[E]** a place's box is `Option<Box<Infobar>>`; a call that needs the record takes it out of the place for the call (the world is
  borrowed meanwhile), and puts it back (module doc).
- **[A]** every box is the word 1 in the oracle (the specification keeps the handle in 0 to 1 and the stub of the box's maker answers 1): which
  place a call went to is seen in the places' state, not in the stubs' arguments. A port that confused two places' boxes is caught by the
  box words after the call; one that sent a box call to the wrong place and changed nothing else cannot be told apart.
- **[A]** the box's item query (`_scinfobar_entrypoint_16`) answers any word in the specification; the test sets it to the style in half of the
  cases of `func_800FA708` only (the other callers' stubs answer random words, so the equal branch is met there by chance only).
- **[A]** the timer of a place has no NaN or infinity (the specification's `timer` has none): the game sets it to 0.0, 2.0 or counts down from
  2.0; the original traps on a NaN compare and the port would not.
- **[A]** `func_800FA240` takes a `long`; the callers pass 0 and 1 (literals): the input is drawn from those two (the port's `u8` is the stored byte).
- **[A]** the oracle test arranges what random bytes almost never reach (the test's `populate`, `arrange_slots`, `avoid_null_boxes`, `tweak`):
  items placed in places, styles equal, boxes given to places that would be asked through a null record, the frame time drawn from a set.
- **[Q]** 4d L4 turns the ten box methods of `UiWorld` into methods of its `Infobar` record (P2-54); the adapter's box word (1) then goes away or
  moves into the record.
- Function without a caller in the game (decomp `dd255b2`): `func_800FA9A8` (`set_draw_enabled`). `func_800D2820` is called by the health
  display (`func_800A1450`), `func_800D27F4` by the egg code (`core2/1E6B900.c`) and `ch/honeyb`; `func_800D23E8` only by its wrapper.

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "slot slid in without a box" | `set_slot_phase` (phase `Shown`, place not `hidden`) | yes (glitch candidate) |
| "slot slid out without a box" | `set_slot_phase` (phase `SlidingOut`) | yes (same row) |
| "slot asked without a box" | `advance_counter_slots` (phases `Shown`, `SlidingOut`) | yes (glitch candidate) |
| "slot shown without a box" | `show_in_slot` | yes (glitch candidate) |
| "slot value without a box" | `set_slot_value` | yes (same row) |
| "slide step beyond the easing table: {index}" | `easing_step` (phase 3, a step above 10) | yes (unreachable) |
| "counter slot beyond the 48 places: {slot}" | `slot_ref`, `slot_mut` | yes (glitch candidate) |

Narrowed domains: none beyond the plan's (the item 0xC0..0x11A and the group of the first part). `want_slot` takes the request as a byte (the plan's F76)
and the transformation as an `int` (the second part).

### Changes to code on main

| File | Change | Why |
|---|---|---|
| `subsystems/ui.rs` | the ported functions; ten methods on `UiWorld`; the health functions (`set_health_transformation`, `show_health_display`, `reset_health_display`, `update_health_display`, `set_health_display`) and `show_entry`, `counter_visible` call the counters' and the places' functions directly instead of through `UiWorld` (the earlier parts' deviation, closed); `set_health_transformation` and `reset_health_display` drop the `UiWorld` bound; the module doc | this unit |
| `actors/framework/test_stubs.rs` | ten unreached stubs in `k0d_ui_world_stubs!` | D-4b-5 |
| runner `port_tests/src/framework_stubs.rs` | the same stubs in the runner's copy | same |
| runner `port_tests/src/subsystems_ui.rs`, `subsystems_ui_world.rs`, `tests/subsystems_ui.rs` | the adapter's world (the box methods, the frame time, `EngineWorld`, the special sequence), the places' state and functions, the arrangement of the test | this unit |
| specifications | `ui.toml`, `ui_update.toml`, `ui_counters.toml` hold the counters' and the places' state and run the counters' and places' functions for real; the stubs of the counters' functions are gone; new `ui_slots.toml` | this unit |

### Deferred entries closed

`core2/1EABAC0.c`: `func_800D23E8` (fragment `deferred.toml`, `remove`).

### Fragments

`integration/`: `mapping.toml` (the notes of `core2/1EABAC0.c`, `core2/1ED3900.c` and `core2/1E7AB30.c`; the first two `ported`), `deferred.toml`
(the removal), `deviations.md` (five rows), `decomp_notes.md` (six rows). No `types.toml` (no new record), no `cargo_deps.txt`, no `lib_rs.txt`
(the adapter `subsystems_ui` and the helper `subsystems_ui_world` are on main with their lines).

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (241 mutants over `subsystems/ui.rs`, nine oracle targets by group of functions, the module's
unit tests; generated by `scripts/gen_mutants.py`). The ticket, the result path and the counts are in the final answer (the report is in the
hashed tree).

### Decisions a reviewer should check

- The ten box methods of `UiWorld` (instead of `Infobar` methods that do not exist yet) and the word-per-box oracle.
- The direct calls of the counters' and the places' functions from the health display and from `show_entry`, `counter_visible` (R-reach), with the
  specifications' growth.
- Phase 2 panics only when the place is not hidden (the C's `break`), and the update's phases 2 and 3 have a message of their own.
- `func_800D24E8` returns the show's answer on the unused path (machine code); the draw switch is a byte.
- The unit tests of the panics run on a small `UiWorld` (`PlaceWorld`), the oracle never reaches them.
