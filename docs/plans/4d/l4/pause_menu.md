# Plan: `ui::pause_menu` (from `gc/newpause.c`, decomp FORK `banjo-tooie`)

## 1. Summary

The in-game pause menu: an option menu (U1) of up to five entries chosen
by the game mode (seven variants), the totals pages (items, Jinjos, totals,
one page per level) with sliding header, B button and stick arrows, the
"are you sure" confirmation that cycles texts, the game-over page with its
fading picture, the music ducking on open and close, and the exit kinds
(resume, quit to the menus, restart). `Hud::pause_menu` holds it (4b-4).

Shape: `PauseMenu` is a record of 0x30 bytes plus an embedded `OptionMenu`
(+0x30). The update and the option handler run against the world and
address the record in `Hud::pause_menu` (the option menu's handler reaches
the pause menu that holds it: `OptionMenuAt::PauseMenu`, U1). Pure parts
(the page tables, the header slide) are methods.

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | ep0 (new) | a new record; the header offset from the slide table | `enter_page(Opening)` | none | – | `i8` sums of the slide table | controller 0 to 3 | the table is ROM content; the record is the served-heap block (`Call::alloc`, size from U1 ep2 + 0x30) | – (`[heap]` compares the allocation) |
| C2 | ep1 (free) | the record | `enter_page(Leaving)` | none | – | – | – | the free (`Call::free` of the input record) | – |
| C3 | ep2 (update) | the record; the option menu | 4b-4 counters, frame updates (`func_800D2574`, `func_800C0438`, `func_800E8A68`), input, U1 F1, the totals pages, sounds, transit, replay | U1's update (the handler runs) | page numbers | `u8` decrements | pages 1 to 5 (and others: Start leaves) | – | – |
| C4 | ep3 (draw) | reads | U1 F3, the game-over picture, the arrows, the header | none | – | – | – | – | – |
| C5 | ep4 (option handler) | the record, the option menu | U1 `close`, `hide_others`, `show_others`, `set_option_text`; sounds; session (`func_800D389C`); frontend | none | events 0, 2 to 5 | – | the option index below the variant's size | its own tests call it directly; its address in U1's record is a `fn` word (I21, Q-4dL4-28) | – |
| C6 | `func_80800534` (enter page) | the record | music, sound, frame pacing, the option menu's init (C7), counters | none | page and exit numbers | – | pages 1 to 5 | – | – |
| C7 | `func_80800A08`, `func_80800C54`, `func_80800CE4` | the option menu, the record | U1 setters | none | – | – | variant 0 to 6; status-table index (C14) | – | – |
| C8 | totals pages (`func_80800E10`, `_80800EA8`, `_80800F2C`, `_80800FA8`, `_8080105C`, `_80801844`, `_8080190C`, `_808019A4`, `_80801AF8`, `_80801BF0`, `_80801C3C`, `_80801E80`, `_80801EF0`, `_80801F18`) | reads progress and counts; slots | 4b-4 slots (`show_in_slot`, `slide_out_slot`, `slot_state`, `slot_settled`, `set_slot_extra`, `restyle_slot`), collectibles, abilities | none | the tables' terminators | – | page 0 to 13 | the tables are ROM content | – |
| C9 | header and arrows (`func_80801248`, `_808012CC`, `_80801330`, `_8080136C`, `_80801410`, `_8080152C`, `_80801580`) | the record | sprites, kerned text | none | – | `i16` positions | – | – | – |
| C10 | navigation (`func_808011BC`, `_808015F8`, `_8080162C`, `_80801660`, `_808016A4`, `_808016F0`, `_80801718`, `_808017C8`) | the record | level table, Chuffy's level (`_chchuffycont_entrypoint_3`) | none | – | – | – | – | – |
| C11 | game over (`func_80801CCC`, `_80801CDC`, `_80801DA0`), confirmation (`func_80801E08`), music (`func_80800DE0`) | the record | screen picture, music volume | none | – | the alpha as `i16` | – | – | – |

Exceptions:

- **O6:** none.
- **O9:** C3 calls U1's update, which runs this unit's handler (C5): the
  record is looked up again afterwards (stopping input: none, the pause
  menu is not freed by its handler).
- **O5:** controller 0 to 3 (the caller is 4b-4's `open_pause_menu`, the
  pausing player); the status-table index `controller × 3 + players − 2`
  is in bounds for 2 to 4 players and controllers 0 to 3 (C7; the
  multiplayer variant 6 only); a sub-page from an option row is below 14
  (ROM rows) or chosen by `func_808011BC`.

## 3. State                            (ids T…)

- T1 `PauseMenu`, held by `Hud::pause_menu: Option<Box<PauseMenu>>` (4b-4).
  No global state; the page tables are ROM content (T8).

## 4. Types                            (ids T…)

```rust
/// T2. +0x00 (O2: only this TU writes it).
pub enum PausePage { Closed, Opening, Main, Totals, Leaving, GameOver }   // 0..5
/// T3. +0x02 (O2: literals 0 to 4).
pub enum PauseExit { None, Resume, GameOverDone, Quit, Restart }
/// T4. +0x0D: which option set (O2: computed 0 to 6).
pub enum PauseVariant { Plain, WithJinjos, WithTotals, WithBoth, Replay, MultiplayerShared, MultiplayerSplit }
/// T5. A totals page (+0x01): 0 items, 1 Jinjos, 2 totals, 3 to 13 a level (O2 open: ROM rows hold it).
pub struct TotalsPage(pub u8);
/// T6. A sliding element: its position and its step (+0x18/+0x1A, +0x24/+0x20, …).
pub struct Slide { pub position: i16, pub step: u8 }
/// T7. Option rows of a variant (ROM: `D_80802070` and its rows, 6 bytes each).
pub struct PauseOptionRow { pub portrait: u16, pub text: u8, pub action: PauseAction, pub page: u8, pub confirm: bool }
pub enum PauseAction { Resume, ShowTotals, GameOver, Quit, Restart }   // 0..4 (O2 open: ROM; other bytes do nothing, §7)
/// T8. The tables of the TU (ROM content of the overlay, read at load):
pub struct PauseTables {
    pub variants: [PauseVariantRow; 7],        // D_80802070 (title text, flag, size, rows)
    pub level_pages: Vec<LevelPageRow>,        // D_808020A8 (level, page), terminated by level 0
    pub items: [ItemSlotRow; 19],              // D_808020D8 (item, slot, ability)
    pub slide_steps: [i8; 12],                 // D_80802124 (and the four rows after it, D_80802126)
    pub counts: Vec<CountRow>,                 // D_80802130 (item type, icon, slot), terminated by -1
    pub moves: Vec<MoveRow>,                   // D_8080215C (page, ability), terminated by -1
    pub split_layouts: [SplitLayout; 6],       // D_80802190 (x, y, right side)
    pub split_layout_index: [u8; 12],          // D_808021B4
    pub sprite_keys: [AnimationKeys; 2],       // D_808021CC, D_808021E4 (the arrows' frame keys)
    pub music_fade: MusicFade,                 // D_808021C0
}
/// T1.
pub struct PauseMenu {
    pub page: PausePage, pub totals_page: TotalsPage, pub exit: PauseExit,
    pub header_motion: i8,          // +0x03: 1 in, -1 out, 0 still (O2 open: three values)
    pub leave_with_start: bool,     // +0x04 (O1: 0/1)
    pub chosen: u8,                 // +0x05, the last option index
    pub slide_distance: i8,         // +0x06, sum of the slide steps
    pub page_turn: i8,              // +0x07: -1, 0, 1
    pub timer: f32,                 // +0x08
    pub controller: u8,             // +0x0C
    pub variant: PauseVariant,      // +0x0D
    pub confirm_text: u8,           // +0x0E (0: not confirming)
    pub sound_delay: u8,            // +0x0F
    pub confirm_first: u8, pub confirm_jingle: u8, pub confirm_end: u8, // +0x10..+0x12
    pub strings: Option<StringTable>,                   // +0x14 (table 0x1864)
    pub header: Slide, pub header_drawn: bool,           // +0x18, +0x1A, +0x1B
    pub b_arrow: Option<AnimatorId>, pub stick_arrows: Option<AnimatorId>, // +0x1C, +0x1D (0: none, O4)
    pub can_left: bool, pub can_right: bool,             // +0x1E, +0x1F
    pub left: Slide, pub right: Slide, pub b: Slide,     // +0x24/+0x20, +0x26/+0x21, +0x28/+0x22
    pub game_over_alpha: i16, pub game_over_fading_in: bool, // +0x2A, +0x2C
    pub options: OptionMenu,        // +0x30 (U1)
}
```

`AnimatorId` is `bt_render::sprite::frame_animator`'s id (`create`,
`destroy`, `frame` exist). `StringTable` as U1. The byte +0x13 and the
halfword +0x2E are padding that nothing writes after the clearing (left
out, §6.2).

## 5. Functions                        (ids F…)

| Id | Original(s) | Rust item | Kind | C | fixed/pref |
|---|---|---|---|---|---|
| F1 | ep0 | `PauseMenu::new(world, controller) -> Box<Self>` (free: `new_pause_menu`) | free | C1 | fixed |
| F2 | ep1 | `free_pause_menu(world)` | free | C2 | fixed |
| F3 | ep2 | `run_pause_menu(world) -> bool` (exit is `Resume`) | free | C3 | fixed (Q-4dL4-9) |
| F4 | ep3 | `draw_pause_menu(world, gfx)` | free | C4 | fixed |
| F5 | ep4 | `on_option_event(world, index, event)` (U1's `OptionHandler::PauseMenu`) | free | C5 | fixed |
| F6 | `func_80800534` | `enter_page(world, page)` | free | C6 | fixed |
| F7 | `func_80800A08`, `_80800C54`, `_80800CE4` | `open_options(world)`, `fill_option_texts(world)`, `choose(world, index)` | free | C7 | fixed |
| F8 | `func_80800DE0` | `duck_music(world, volume)` | free | C11 | fixed |
| F9 | `func_80800E10` | `show_top_counters(world, on)` | free | C8 | fixed |
| F10 | `func_80800EA8`, `_80800F2C`, `_80800FA8`, `_8080105C`, `_808019A4`, `_80801AF8` | `show_page_counts(world, page, motion) -> bool` with private `items_page`, `jinjos_page`, `item_slots`, `level_page`, `totals_page` | free | C8 | fixed |
| F11 | `func_80801844`, `_8080190C` | `slide_count_with_total(...)`, `slide_count(...)` (`-> bool`) | free | C8 | fixed |
| F12 | `func_80801BF0`, `_80801C3C` | `move_count(tables, page)`, `known_move_count(world, page)` | free | C8 | fixed |
| F13 | `func_80801E80`, `_80801EF0`, `_80801F18` | `any_item_held`, `any_key_item_held`, `any_jinjo_found` | free | C8 | fixed |
| F14 | `func_808011BC`, `_808016A4`, `_808016F0`, `_80801718`, `_808017C8` | `current_level_page(world)`, `PauseTables::level_of_page`, `page_visited(world, page)`, `next_page(world, page, direction)`, `set_totals_page(world, page)` | free / method | C10 | fixed |
| F15 | `func_80801248`, `_80801330`, `_80801580` | `Slide::step(tables, motion) -> bool`, `PauseMenu::slide_header`, `slide_arrows` | methods | C9 | fixed |
| F16 | `func_808012CC`, `_8080136C`, `_80801410`, `_8080152C`, `_80801660` | `draw_header`, `create_arrows`, `draw_arrows`, `free_arrows`, `open_totals_header` | free | C9 | fixed |
| F17 | `func_808015F8`, `_8080162C` | `PauseMenu::leave_totals(with_start)`, `turn_page(direction)` (+ the sound) | free | C10 | fixed |
| F18 | `func_80801CCC`, `_80801CDC`, `_80801DA0` | `PauseMenu::start_game_over_fade`, `fade_game_over(delta)`, `draw_game_over(world, gfx)` | method / free | C11 | fixed |
| F19 | `func_80801E08` | `next_confirm_text(world)` | free | C11 | fixed |

Environment: `PauseMenuWorld: UiState + UiWorld + OptionMenuWorld + ProgressWorld + CollectiblesWorld + AbilitiesWorld + SessionWorld + TransitWorld + CameraWorld + MusicWorld + SoundWorld + SpriteWorld + InputWorld` (bundle, K3). Up-calls (4d §5.2.4): collectibles `func_800D0018`, `func_800D035C`; session `func_800D389C`, `func_800D395C`, `func_800D3948`; camera `func_800A946C`; transit `func_800A7AD4`; replay `gcfrontend_entrypoint_11`, `_12`, `_13`; Chuffy `chchuffycont_entrypoint_3` (L8).

## 6. The cut

- Files: `ui/pause_menu.rs` (record, F1 to F7, F17 to F19),
  `ui/pause_menu/totals.rs` (F9 to F14), `ui/pause_menu/header.rs` (F15,
  F16).
- F3 (ep2) is about 100 lines: per-page helpers `update_main`,
  `update_totals` (input, then slides, then leaving), `update_game_over`.
- Repeated blocks: the three arrow and header slides are one `Slide::step`
  (the C already shares `func_80801248`); the four "slide a count, or
  slide it out, or ask if settled" branches share F11 (the C's two
  functions differ in the total and stay two, §5).
- `func_80801844`/`func_8080190C` have six and five parameters; the
  motion is an enum `CountMotion { In = 1, Out = -1, Settled(other) }`.

## 7. Idioms

- **`func_80801844` passes the total in a register** (category D): its C
  calls `func_800FA9B4` with the slot only; the total stays in the second
  argument register. The port calls 4b-4's `set_slot_extra(slot, total)`.
- **ep2 falls through** from the totals page into the empty case 4 (no
  effect); the default case leaves on Start.
- **`func_80801718` going down** stops at page 2 when no level page before
  is visited (the loop ends at 2, which is not below 2): the page turns to
  the totals. Reproduced (DEVIATIONS: none).
- **`func_808011BC`** returns the terminator row's page when the level is
  not in the table. Outside Chuffy's maps it reads L7's
  `Levels::last_entered` (stored as `i8`, `D_8012762D`) as an unsigned
  byte (zero-extended: the oracle build's one byte load in the function
  is unsigned) and compares it with the table's signed halfword level:
  `last_entered as u8` widened to `i32` (Q-4dL7-18, P4-14).
- **ep0 clears only the first 0x30 bytes**; the option menu is cleared by
  `open_options` (C7) before use. The port's `new` gives the option menu
  its `Default` (all zero) and `open_options` resets it: equal.
- **The NON_MATCHING branch of ep2** in the C is an empty stub; the
  matching branch is the behaviour.
- `PauseAction` from ROM rows: an unknown byte does nothing in `choose`
  (the C's switch has no default); the conversion keeps the byte
  (`PauseAction::from_byte -> Option`, `None` does nothing).

## 8. Names                            (ids N…)

- N1 page (the menu's screens), totals page (the sub-page), header (the
  sliding title), arrows (B button, stick), confirm text (the "are you
  sure" cycle), game-over picture.
- N2 exits: `Resume`, `Quit` (`gcfrontend_entrypoint_11`), `Restart`
  (`_12`), `GameOverDone` (after `_13`).
- N3 variants: computed in `enter_page(Opening)`: replay (session test
  `func_800D395C`), multiplayer shared/split (camera type), otherwise the
  base plus 1 when a key item is held and 2 when a Jinjo was found.

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); the gaps were
Q-4dL4-27, Q-4dL4-28 and Q-4dL4-32 (in `option_menu.md`), built by the
runner steps I20, I21, I23, I24 (P1-01, 2026-11-18).

- Model: `PauseMenu` with `options` as U1's model at +0x30, a `[[layout]]`
  for the struct input of ep1 to ep4.
- `[heap]`: ep0 allocates the record and ep1 frees it. Both are compared
  (I11): the adapter reports the port's `Box<PauseMenu>` as
  `Call::alloc` with the record's bytes in the original's layout, and
  ep1's drop as `Call::free` of the input. The block's size comes from
  `_gcnewoption_entrypoint_2` (U1's ep2, dropped by D-20): it runs for
  real (`gcnewoption` loaded as a further overlay, I20). ep0 zeroes only the 0x30 header and leaves the option record to
  U1. The served heap hands out zeroed blocks, so a read of an unwritten
  option byte shows as a difference against the game, not against the
  candidate.
- Pointer fields: the record's embedded option menu holds box pointers
  once U1 has created its boxes. `[heap] layouts` names the pause record's
  layout, so inside the heap block they are compared as references (I24,
  Q-4dL4-32); ep0's heap image is compared in full.
- U1's functions (`_gcnewoption_entrypoint_*`) are calls into another
  overlay: they run for real (`overlays` names `gcnewoption`, I20,
  Q-4dL4-27). The handler that ep4 passes to U1's ep5
  (`_gcnewpause_entrypoint_4`) is a function address: a `fn` word, compared
  by name (I21, Q-4dL4-28).
- Stubs (other groups, world methods on the Rust side): 4b-4's counters
  and slots, collectibles, abilities (`func_800C6E38`), progress, music
  (`func_800FC348`, `func_800FC124`, `func_800FC1A8`, `func_800FCAE0`,
  `func_800FCA90`, `func_800FC660`, `func_800FE4E4`, `func_800FEC60`,
  `func_800FECB8`), `_gcaudiolist_*`, `_gcfrontend_*`, `_gclevel_*`,
  `_chchuffycont_entrypoint_3`, sprites, kerned text (`_fxkern_*`),
  `func_800D674C` (a sprite per asset id: an object with `keyed = true`).
  A stub whose two calls must differ gets `values` or `per_call` (I23),
  so the spec covers those paths as well.
- Bands: stick ±0.75 with the timer exactly 0; the timer steps
  (`func_800D9078`); the game-over alpha 255 and 0 with `delta × 200`.
- ROM content: all tables of T8 (I9, read from the developer's ROM).

## 10. Considered and rejected

- `run_pause_menu(&mut PauseMenu)` (4b-4's stand-in): the option handler
  (C5) needs the pause menu while U1's update runs; a taken-out record is
  not reachable. Q-4dL4-9.
- One function for `func_80801844` and `func_8080190C`: they differ in the
  total (the first restyles with it), §5.

## 11. Open questions                  (ids Q…)

- **Q-4dL4-9 (demand on 4b-4, `UiWorld`).** Replace the stand-ins by
  `new_pause_menu(player) -> Box<PauseMenu>` (ep0 never fails: not
  `Option`), `free_pause_menu()`, `run_pause_menu() -> bool`
  (ep2 returns 0/1: O13), `draw_pause_menu(gfx)`; the last three address
  `Hud::pause_menu`. Options: (a) so; (b) 4b-4's `&mut PauseMenu` with a
  take-out (breaks C5). Recommended (a). 4b-4's own
  `update_pause_menu` (`func_800C0948`) keeps its name; L4's is
  `run_pause_menu(world) -> bool`.
  **Answered (2026-11-18, P2-54):** (a): `Hud::pause_menu: Option<Box<PauseMenu>>`, with L4's `new_pause_menu` and `free_pause_menu`; 4b-4 applies it.
- **Q-4dL4-10 (against 4b-4 F85, `set_slot_extra`).** The pause menu's
  call passes the total only through the register (§7); L4 calls
  `set_slot_extra(slot, total)`. Confirm the second argument is the
  total. Recommended: so.
  **Answered (2026-11-18, P2-01):** the porter reads the site in `oracle_build/us`; the register that passes through becomes the explicit parameter `set_slot_extra(slot, total)` with the caller's value.

## 12. Checks

- [x] C read in full; 43 functions once each in §5.
- [x] Contract complete (grouped rows).
- [x] Bands (§9).
- [x] Tables: T8 typed, ROM content (O14 for the rows of a variant: an
      index into `variants[v].rows`).
- [x] Closed sets: T2 to T5, `PauseAction` (O2 with the ROM's open bytes),
      flags O1, arrows O4, domains O5.
- [x] No `&mut` output.
- [x] Grep: 4b-4 slots and counters, `frame_animator`, `kerned_text`,
      `StringTable`. No pause type existed (4b-4's stand-in only).
- [x] Helpers for F3; no signature over seven parameters.
- [x] Glossary §8; no values of the tables in the plan.
- [x] Questions with options.
- Not checked: whether `gcfrontend_entrypoint_11` and `_12` are quit and
  restart in the replay plan's words (their owner is L2/`session::replay`;
  names N2 provisional).
