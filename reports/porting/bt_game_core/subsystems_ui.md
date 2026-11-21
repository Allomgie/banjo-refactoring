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
