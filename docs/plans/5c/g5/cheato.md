# Plan: `actors::npc::cheato` (from `ch/eato.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0.

## 1. Summary

**Cheato**, the spell book: plays his theme when the player is near,
greets on approach, takes five Cheato pages per cheat through
`ItemExchange`, gives the next of his five cheats and opens a menu that
lists the cheats given so far. 21 functions; three of them are entries
of the group's `dialog_shot` helper (§0.5) with the phase kept in the
ids word's nine bits.

## 2. Contract (ids C)

Data block 0 is the option menu (4d L4 `OptionMenu`, P1-15: `KindState`
gives it through `option_menu()`); data block 1 is `ItemExchange`.
Views: `kind_latch` "the theme plays", `kind_latch_2` "met" (set by the
meeting cutscene), `kind_value` the shot phase (`ShotPhase` in nine
bits; the helpers write only 0, 1, 2), `target_yaw`. The record of
`kit::talk::approach` (`ApproachDialog`, T1) is state: C6 writes its
`repeat_dialog` and `dialog_options` before each use. Cheats are 4b g4's
`Cheat` 1 to 5. No row has a stop point or a random draw.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chcheato_entrypoint_0` | – | – | descriptor: update C3, alternative update `follow_path`, draw C5, first update C2, spawn hook, message C4 | – | registry row | – |
| C2 | `func_8080000C_chcheato` (first update) | block 1 | `ItemExchange::init(PAGE_MODEL, -1, 3)`, `set_count(5)`; `set_target_classes(actor, 9)` | declared `s32` without a return [D] | – | – | the result |
| C3 | `func_80800068_chcheato` (update) | state, `target_yaw` | `keep_out_of_sphere(position, 150, 150, 10)` (4d L9 F1); C8; C9; `add_items(PAGES, 0)` (the show form, P2-01). State 1: bit 19 clear and `PlayerSense::present() ≠ 0` → `target_yaw` := `yaw_to_player`, `turn_yaw_by(4.0)`, C6. 3: `model_centre`, `ItemExchange::update(actor, centre)` → `play_animation(2)`, `start_dialog(marker, 0x115D, 14, position, 0x37)`. 4: `Conversation::active()` false → C21(shot 2, variant 1), C16. 5: `update_option_menu(block 0)`. 6: `destroy_option_menu(actor, 0)`, `set_main_player_control_lock(0)`, `play_animation(1)`, C20 | – | states 1, 3..6, others | – | – |
| C4 | `func_80800204_chcheato` (message hook) | bit 19, latch | `DIALOG_ENDED` → C7(high half, low half, `i16`). `MAP_LOADED` with argument 1 → bit 19 := true, `start_dialog(marker, 0x1143, 4, position, 0x37)`, `main_enter_pod_with_node_camera(marker, None, 1, 0x830)`. `OPTION_EVENT` (0x20) → C15(the message's pointer, high half, low half). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `ACTIVATED` → latch := false. `DIALOG_FRAME_SHOT` → C19(low half, high half **unsigned**), its reply. Handled 1, others 0 | the scale passed as its bits through an unprototyped call (the callee reads the scale) [D] | – | – | – |
| C5 | `func_8080035C_chcheato` (draw) | – | `current_draw_layer() == 3`: state 5 → `draw_option_menu(block 0, list)`; else nothing; other layers: `set_standard_draw` | the display list typed as a word [D] | layer 3 and not; state 5 and not | – | – |
| C6 | `func_808003C4_chcheato` (approach) | `Content` record (state) | options := 14; `repeat_dialog` := C10(&options); `dialog_options` := options; `approach(actor, position, record)`; a dialog that is not 0x1208 → C21(3, 0) | K&R with the actor as a word | dialog none, 0x1208, other | the record is state | – |
| C7 | `func_80800434_chcheato` (dialog ended) | block 1, state | 0x1144: `ItemExchange::begin`, `play_animation(3)`. 0x115D: `start_dialog(marker, C11(), 14, position, 0x37)`. 0x1142: `item_count(PAGES) ≠ 0` → options := 14, `start_dialog(marker, C10(&options), options, …)`; else `set_dialog_camera(0x64, 0)`, `clear_dialog_choice`, `play_animation(1)`, C20. 0x1145: C18 ≠ 0 → `play_animation(4)`, else `play_animation(1)`, C20. 0x1147, 0x115E: `play_animation(4)`. 0x1148: set flag 0x69, then as 0x1145. 0x114B..0x114F: pages ≥ 5 and C17's next cheat exists → `ItemExchange::begin`, `play_animation(3)`; else flag 0x69 clear → `start_dialog(0x1148)`, else 0x115E. 0x1143: `main_release_pod`, `end_cutscene`. Others: `play_animation(1)`, C20 | K&R with the actor as words (marker, position); in 0x1142 the call C10 runs before `options` is read (the C passes both as arguments of one call; IDO evaluates the nested call first) | the dialogs listed, others | – | – |
| C8 | `func_808006B8_chcheato` | – | for the two times: `has_passed(time)` → `set_default_sound(id)`, `play_one_shot(position, page sound)` | the rows copied to the stack first (no effect) | – | – | the copies |
| C9 | `func_8080078C_chcheato` (theme) | latch | near := `player_within(position, 750)`; latch clear and near → `start_track_at(0x44, 0)`, `fade_track(0x44, -1, 500)`, latch := true; latch set and not near → `fade_track(0x44, 0, 500)`, `stop_track_at_zero(0x44)`, latch := false | – | the four combinations | – | – |
| C10 | `func_80800824_chcheato` (offer dialog) | `options` | pages := `item_count(PAGES)`; C17 none → 0x1147; pages < 5 → `options \|= 1`, 0x1145; else 0x1144 | `options` through a pointer (K&R) | – | – | – |
| C11 | `func_80800888_chcheato` (give cheat) | – | cheat := C17; `unlock_cheat(cheat)`; cheat + 0x114A | none (−1) gives 0x1149 and unlocks row −1 [outside the domain: C7 calls it only after the exchange, which C7 starts only with a cheat left] | cheats 1..5 | none excluded | – |
| C12 | `func_808008B8_chcheato` (colour an option) | the menu | `is_off(index)` → colour (given), text `index × 2 + 3`; else `is_unselectable(index)` → colour (missing), text `index × 2 + 4` | the colours are copied to the stack first | – | – | the copies |
| C13 | `func_8080098C_chcheato` (layout) | the menu | `set_title_cycle(0, 1, 2, 4.0)`, `set_box_layout(0x41, 0x22, 0x20, 0.8, 1.0)`, `set_title_portrait(0x37)` | K&R; the actor is not read | – | – | – |
| C14 | `func_80800A04_chcheato` (fill) | the menu | count := C18; for each index i < count, cheat i + 1: `cheat_disabled` → `set_off(i)`, else `set_unselectable(i)`; C12(i); `set_option_portrait(i, cheat_text(cheat))` | the text as `i16` | counts 0..5 | – | – |
| C15 | `func_80800AB4_chcheato` (menu event) | state | event 0 → C14 on the menu the message points to (Cheato's block 0); event 2 → `play_animation(6)`; others nothing | K&R; the index is not read | events 0, 2, others | – | – |
| C16 | `func_80800B00_chcheato` (open the menu) | block 0, state | count := C18; `create_option_menu(actor, 0, forward_others, message_option_owner, 0x1849)`; `set_visible_count(min(5, count))`, `set_option_count(count)`, `set_mode(1)`; C13; `start`; `play_animation(5)`; `set_main_player_control_lock(2)` | – | – | – | – |
| C17 | `func_80800BB8_chcheato` (next cheat) | – | the first cheat 1..5 with `cheat_unlocked` false, else none | −1 as `None` (O4) | – | – | – |
| C18 | `func_80800C0C_chcheato` (cheats given) | – | the number of cheats 1..5 with `cheat_unlocked` | – | 0..5 | – | – |
| C19 | `func_80800C64_chcheato` | phase | F-S5 (§0.5) | – | phase 2 and not | – | – |
| C20 | `func_80800CC0_chcheato` | phase | F-S1 | – | – | – | – |
| C21 | `func_80800D08_chcheato` | phase | F-S2 with Cheato's framing, position and rotation | no arm for phase 3 (§0.5¹); the scale as bits (C4's note) | phases 0..2 | phase 3 excluded | phase 3 |

Exceptions to O6/O7: none. O9: no stop points.

## 3. State (ids T)

- **T1 `CheatoContent`** (`Content::npc.cheato`): `approach:
  ApproachDialog` — the approach record (`D_80800EE0`) whose
  `repeat_dialog` (+0x06) and `dialog_options` (+0x14) C6 writes before
  each use; initial value from the ROM.
- Tables (`CheatoData`, read-only): the framing, the two sound times and
  ids, the page sound row, the two option colours.

## 4. Types (ids T)

```rust
pub const CHEATO_SHOT: ShotParams = ShotParams { owner: PodOwner(0x19) };
/// C17's result [O4: −1 is none].
pub type NextCheat = Option<Cheat>;
pub mod states { /* IDLE 1, THANKING 2, TAKING_PAGES 3, MENU_WAIT 4, MENU 5, MENU_CLOSED 6 */ }
// 0x20 is 4d L4's `Message::OPTION_EVENT` (W4, P1-03): no constant here
```

The phase wrappers read `ShotPhase(kind_value() as i32)` and write
`set_kind_value(phase.0 as u16)`: the nine bits hold 0 to 2 (the stores
of the C keep bits 15..9 of the half-word, as the view does).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chcheato_entrypoint_0` | `cheato_info` (with `cheato_entry`) | ported | C1 | fixed |
| F2 | `8080000C` | `first_update` | ported | C2 | fixed |
| F3 | `80800068` | `update` | ported | C3 | fixed |
| F4 | `80800204` | `on_message` | ported | C4 | fixed |
| F5 | `8080035C` | `draw` | ported | C5 | fixed |
| F6 | `808003C4` | `approach` | ported | C6 | preferred |
| F7 | `80800434` | `dialog_ended(world, actor, dialog, answer)` | ported | C7 | fixed |
| F8 | `808006B8` | `play_page_sounds` | ported | C8 | preferred |
| F9 | `8080078C` | `update_theme` | ported | C9 | preferred |
| F10 | `80800824` | `offer_dialog(world, options: &mut u32) -> TextId` | ported | C10 | preferred |
| F11 | `80800888` | `give_cheat(world) -> TextId` | ported | C11 | preferred |
| F12 | `808008B8` | `colour_option(world, actor, index)` | ported | C12 | preferred |
| F13 | `8080098C` | `lay_out_menu` | ported | C13 | preferred |
| F14 | `80800A04` | `fill_menu` | ported | C14 | preferred |
| F15 | `80800AB4` | `menu_event(world, actor, index, event)` | ported | C15 | fixed |
| F16 | `80800B00` | `open_menu` | ported | C16 | preferred |
| F17 | `80800BB8` | `next_cheat(world) -> NextCheat` | ported | C17 | preferred |
| F18 | `80800C0C` | `cheats_given(world) -> i32` | ported | C18 | preferred |
| F19 | `80800C64` | `answer_dialog_shot` → F-S5 | merged (§0.5) | C19 | fixed |
| F20 | `80800CC0` | `end_shot` → F-S1 | merged | C20 | fixed |
| F21 | `80800D08` | `frame_for_dialog` → F-S2 | merged (phase 3 unobservable) | C21 | fixed |

21 originals, 21 entry points. Bundle `CheatoWorld` over `ActorWorld`,
`ContentWorld`, `ProgressWorld`, `PlayerWorld`, `CollectiblesWorld`,
`CheatWorld` (4b g4), `CutsceneWorld`, `ApproachWorld`, `ExchangeWorld`,
`DialogWorld`, `DialogShotServices`, `OptionMenuWorld` (4d L4),
`MusicWorld`, `SoundWorld`, `DeflectWorld`.

## 6. The cut

One module `cheato.rs` (the mapping's one target).

## 7. Idioms

- C7's `match` on the dialog with the shared tails ("idle": animation 1
  and C20) as a private helper `back_to_idle`; the order of calls kept.
- C10's out-parameter stays `&mut u32` (O8: the caller reads it after the
  call, C6 and C7).
- C14's loop as `for i in 0..count`; the cheat as `Cheat(i + 1)`.

## 8. Names (ids N)

N1 `PAGES` (item 0x4A), `PAGE_MODEL` (0x4E3), `THEME` (track 0x44).
N2 flag `HEARD_RULES` (0x69). N3 texts: `MEETING` 0x1143, `TAKE_PAGES`
0x1144, `TOO_FEW` 0x1145, `ALL_GIVEN` 0x1147, `RULES` 0x1148, `CHEAT_1`
0x114B (to 0x114F), `THANKS` 0x115D, `NOT_ENOUGH_AGAIN` 0x115E,
`MENU_STRINGS` 0x1849.

## 9. For the specification and the adapter

- The approach record is a `[[state]]` block (written `repeat_dialog`,
  `dialog_options`).
- C7's 0x1142 arm: the options are read after C10 (an entry with fewer
  than five pages checks 14 | 1).
- C21: phase 3 outside the domain.
- C5: the draw layer as an input.

## 10. Considered and rejected

- Keeping Cheato's shot helpers as own copies (§0.5's first table said
  "own"): the statements are F-S1, F-S2 and F-S5's; only the phase's
  place differs (nine bits), which the wrappers absorb. Merged.
- A `Cheat` newtype of the module: 4b g4's `Cheat` is the type.

## 11. Open questions

- Q-5c5-4 gains 0x20 (`OPTION_EVENT`, 4d L4's message; L4 names it).
  **Answered (2026-12-12, P1-01):** 0x20 is L4's `OPTION_EVENT` (a
  wave-4 sender's name, P1-03), used as `Message::OPTION_EVENT`.

## 12. Checks

- [x] every function has a row and an F id (21)
- [x] stop points: none
- [x] raw values named (K&R calls, the scale's bits, the argument order of C7)
- [x] state named (the approach record)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/cheato.rs`); `cargo check` passed
