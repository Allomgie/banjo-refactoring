# Plan: `ui::option_menu` (from `gc/newoption.c`, decomp FORK `banjo-tooie`)

## Progress note (group L4, kept current)

- **Cut (final, 7 units, 313 functions: the index lists 305; the C has 6 more in `gc/newoption.c` (ep40, `func_808020C4`, `_808022E0`, `_8080241C`, `_80802674`, `_808027DC`) and 1 more in `ch/coderoombits.c` (`func_80800BF4`); plus `func_801168AC` of the hand assembly; about 6,846 lines of C):**

  | Unit | Plan | Modules | TU parts | Functions | Lines |
  |---|---|---|---|---|---|
  | U1 | `option_menu.md` | `ui::option_menu` | `gc/newoption.c` | 71 (the index lists 65) | 1,813 |
  | U2 | `pause_menu.md` | `ui::pause_menu` | `gc/newpause.c` | 43 | 1,044 |
  | U3 | `infobar.md` | `ui::infobar`, `ui::infobar::{counter_text, icon_row}` | `sc/infobar.c`, `sc/custom.c`, `sc/custom_big.c`, `sc/custom_banjo.c`, `ch/honeyb.c` (ep2 only) | 58 | 1,102 |
  | U4 | `screen_text.md` | `ui::{intro_text, screen_adjust, screen_draw}` | `ch/intro/text.c`, `gc/introtext.c`, `ch/screenadjust.c`, `fx/dialog.c` | 24 | 576 |
  | U5 | `saves.md` | `progress::{save_checksum, save_store, save_data, save_slots, global_settings}` | `gl/crc.c`, `gl/gamestore.c`, `gl/gamedata.c`, `gl/savegame.c`, `gl/obaldata.c`, `gl/obalsettings.c` | 68 + `func_801168AC` (hand assembly) | 1,098 |
  | U6 | `world_unlocks.md` | `progress::{fixups, world_unlocks}` | `gc/gamefix.c`, `su/jiggy.c` (the 12 functions of `world_unlocks`) | 17 | 208 |
  | U7 | `cheats.md` | `cheats::{code_chamber, menu}` | `ch/coderoombits.c`, `ch/eatomenu.c` | 31 (the index lists 30) | 1,006 |

- **Done:** all C read; U1 to U7 plans written; the declarations of all 313 functions in `workers/p4d/l4/src` (one module per unit, stand-ins in `standins.rs`) pass `cargo check` without errors or warnings; every function of the C of the 21 TU parts (and `func_801168AC`) is an alias there exactly once (checked by a script against the C).
- **Follow-up (2026-11-17, coordinator):** VERIFICATION §4 read in full,
  and every plan's §9 rechecked against what a specification can express.
  New questions:
  - Q-4dL4-27 (cross-overlay calls, L4's part of Q-4dS1-1);
  - Q-4dL4-28 (function addresses as case data);
  - Q-4dL4-29 (nullable `ptr` fields);
  - Q-4dL4-30 (an EEPROM pointee whose length is an argument);
  - Q-4dL4-31 (stub values per call: the retries);
  - Q-4dL4-32 (served-heap blocks on the candidate side);
  - Q-4dL4-33 (scratch buffers under `[heap]`);
  - Q-4dL4-34 (an asset behind a field);
  - Q-4dL4-35 (a ROM read by bus address).

  Q-4dL4-27, 28, 29, 32 and 34 are in this plan's §11, 30, 31 and 33 in
  `saves.md`, 35 in `world_unlocks.md`. All seven §9 sections are revised.
  The "Not obs." cells that said the heap was not observed are corrected:
  with `[heap]`, I11 compares every allocation and free. The crate is
  unchanged (every question is assumed answered by its runner option).
- **Next:** nothing in scope; the final answer to the coordinator.
- **Answers applied (2026-11-18):** Q-4dL4-1 to -35, all (P1-15, P2-109,
  P3-16, P3-20, P2-139, P2-166, P3-15, P2-54, P2-01, P3-01, P4-07,
  P1-17, P4-03, P4-15, P4-18, P4-04, P2-130, P1-01 with Q-4dL4-30 (b));
  every §9 now uses the runner steps I20 to I27. The crate: F7
  `show_intro_text` takes `placement: IntroPlacement` (P2-109); the rest
  already took the recommended options. Open: none. Round 2
  (2026-11-18): the code chamber's subgame is 5c-6's `SubGame`
  (`cheats.md`, crate).
- **TUs read in full (C of every function):** all 21 parts above; for
  `su/jiggy.c` also the 15 functions of `minigame::jiggywiggy_challenge`
  (not planned). Assembly read for: `gcnewoption_entrypoint_15`,
  `func_80802998_gcnewoption`, `func_80800154_chintrotext`,
  `func_80800E28_chcoderoombits`, `func_8080052C_chcheatomenu`,
  `glgamestore_entrypoint_0`, `glgamestore_entrypoint_4`,
  `glgamedata_entrypoint_0`, `glgamedata_entrypoint_2`,
  `sccustom_entrypoint_4`, `sccustom_big_entrypoint_3`, `func_801168AC`.
  Callers read for the domains: every caller of `_gcnewoption_entrypoint_4`,
  `_5`, `_8`, `_10`, `_3`, `_30`, `_43`, `_45`, `_48`; of
  `_chintrotext_entrypoint_1`; `chbaddiesetup_entrypoint_4`;
  `core2/1EAEB40.c` (the hit handler table); `core2/1E80A70.c`,
  `core2/1EAD060.c` (the save data's callers); `su/quiz.c`,
  `core2/1EE7920.c` (the users of `D_80127614`).
- **§3 documents read as §3 names them:** stage F's decision record (whole);
  the 4d interface plan §1 to §11; the 4b-4 plans `ui.md`, `progress.md`,
  `cheats.md`; 4b-1 `triggers.md` (the hit handler's row); L3 `zoombox.md`
  and its crate; L8 `chuffy.md` and its crate; wave-5 interface §3 (K1 to
  K7) and §5.3; the mapping entries of all 21 TU parts
  (`workers/p4d/l4/out/mapping.txt`); ARCHITECTURE §4.3, §4.9, §4.12,
  §4.14, §4.17, §4.19, §4.20 and the decision log; PORTING_GUIDE §3,
  §6.1 to §6.8, §7, §8; VERIFICATION §3 (the runner: callees, stub
  arguments, callbacks, ROM stubs, outcomes), §4 in full (2026-11-17)
  and §6 (pointer normalisation); REVIEW_CRITERIA
  §4 and §5. RULES ids looked up where the guide cites them, not RULES
  whole.

## 1. Summary

A list of up to 30 options shown in up to five zoomboxes with a title
zoombox: it opens the boxes one after the other, moves the selection with
the stick (the boxes scroll and wrap around), reports A, B and stick events
to a handler, and closes again. Warp pads, Chuffy, the jukebox, the silos,
the quiz, the cheat menus, the game select and the pause menu use it.

Shape: `OptionMenu` is a plain record (R-object) of 0x260 bytes in the
original. Its holders are an actor's data block (most kinds; a kind's state
may embed it) and the pause menu. Because the handler's message lets the
owner read and change the menu in the middle of an update, the functions
that call the handler or a zoombox function with the world are free
functions that address the menu through `OptionMenuAt` and look it up
again after every such call (PORTING_GUIDE §6.4). Setters and readers that
touch only the record are methods.

## 2. Contract                         (ids C1…)

Columns: Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable.

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | ep0 (update) | the record, its boxes | the handler (events 0 to 10), L3 box functions, `bt_input` buttons and stick, frame delta | the handler and the box updates (the menu is looked up again after each) | state numbers | none | a menu in state 0 to 13 | `at` resolves to the case's menu | the previous title status when there is no title (never read then) |
| C2 | ep1 (draw) | reads the record; box alpha and y set and restored | L3 `draw_zoombox`, `set_alpha`, `alpha`, `set_y` | none | – | the y as `i32` from floats (C6 of §9) | states 2 to 11 draw | – | – |
| C3 | ep2 (size) | – | – | – | – | – | – | – | dropped (D-20) |
| C4 | ep3 (marked answer) | reads the menu's strings asset | – | none | the 0x8D record code, the digit base | none | a string table with a marked record | asset bytes from the ROM behind +0x23C (`points_to_asset`, I26, Q-4dL4-34) | – |
| C5 | ep4, ep5 (create, reset) | writes the whole record; the block | L3 none; `bt_assets` strings acquire, language | none | – | none | handler one of `OptionHandler`; strings an asset id | – | – |
| C6 | ep6, ep7 (destroy, free) | the boxes, the strings, the block | L3 `free_zoombox`, strings release | none | the closed-state test | none | – | – | – |
| C7 | ep8 to ep14, ep17 to ep25, ep27, ep29, ep31, ep36, ep40 to ep42, ep45 to ep49 (setters, readers) | one field each | ep27, ep41, ep43: L3 `set_highlighted`, `set_lit`; ep41: the portrait voice | none | – | ep8, ep9 store `i16` | indices below 30, slots below 5 (C14) | – | – |
| C8 | ep15, ep16, ep35 (handlers) | ep15 the option's value | the inner handler; ep35 the reply pointer and `send_to_marker` | the inner handler, the message | message 0x20, event numbers | the argument packs two `i16` | events 0 to 10 | the message as a stub | – |
| C9 | ep26, ep28, ep30, ep32 to ep34, ep37 to ep39, ep44 (box commands) | the record and its boxes | L3 box functions; ep30 the RNG and the portrait table | none | – | none | ep30: the exclusion list ends with -1 | ep30's RNG stream | – |
| C10 | local helpers (16) | the record and its boxes | L3 box functions, the strings | none | – | the box positions as `i32` | – | – | – |

Exceptions:

- **O6:** none; no `&mut` output. ep3 returns its digit.
- **O7:** `func_80801B5C` (slide) keeps the order "position, alpha, fade
  counter" per box; the title cycle (`func_80802998`) keeps "clear, set
  string, flag, index, timer".
- **O9:** no stop-point exception besides the handler calls of C1, C8:
  stopping input "the handler destroys the menu" (C1 panics, §7).
- **O5:** visible count 0 to 5 (callers: literals, `min(count, 5)`,
  `count >= 6 ? 5`, `>= 5 ? 4`; all literal or clamped, none from ROM or
  a pointer); option index 0 to 29 (callers: loops below the item count,
  whose sources are counts of at most 30 known entries: cheats 12, tracks,
  stations, pads; the quiz 3); mode 0 to 3 (ep10's callers pass literals
  0, 1, 2, 3).

## 3. State                            (ids T…)

- T1 `OptionMenu`: the 0x260 bytes. Holders: a data block of an actor
  (`KindBlock`, Q-4d-2 with Q-5-1); a kind's state that embeds it (the
  digger boss at +0x10C of block 0, the quiz's heap menu held by its
  block 0: wave 5); `PauseMenu::options` (U2). No global state.

## 4. Types                            (ids T…)

```rust
pub const VISIBLE_CAPACITY: usize = 5;   // the boxes; more panics (C14)
pub const OPTION_CAPACITY: usize = 30;   // the options; more panics (C14)

/// T2. Where a menu lives; resolved by `option_menu_mut` (F2).
pub enum OptionMenuAt { Block { owner: ActorIndex, block: u8 }, PauseMenu }

/// T3. The handler (+0x244) and the inner handler (+0x248). Closed set:
/// every caller of ep4/ep5 passes one of these (R-4.3, O2).
pub enum OptionHandler { MessageOwner, ToggleThenForward, ForwardOthers, PauseMenu, MoleTraining }

/// T4. Events passed to the handler (literals 0 to 10 of this TU).
pub enum OptionEvent { Opened, Toggled, Cancelled, Chosen, Confirmed, Back, Left, Right, Ready, TitleShown, Settled }

/// T5. The state number (+0x00, O2: only this TU writes it).
pub enum OptionMenuState { Idle, Start, Created, Opening, Showing, Choosing, Closing,
    ClosingOthers, ClosingChosen, HidingOthers, ShowingOthers, Closed, Finished, Done }

/// T6. Mode, the three low bits of +0x1C (O2: literals 0 to 3).
pub enum OptionMode { Pick, Toggle, Confirm, Display }

/// T7. Bits of +0x1C above the mode; T8. bits of +0x1D. Typed bit sets (R-bit).
pub struct MenuFlags(u8);   // MOVING 0x80, STICK_HELD 0x40, CANCELLED 0x20, NO_TITLE 0x10, OTHERS_HIDDEN 0x08
pub struct MenuLook(u8);    // TRANSLUCENT 0x80, FROZEN 0x40, WAVY 0x20, TITLE_LATER 0x10, SELECTION_LIT 0x08, TITLE_SET 0x04, RIGHT_SIDE 0x02

/// T9. One visible box (REVIEW 4.9: the parallel arrays at +0x3C to +0xB0).
pub struct OptionBox {
    pub zoombox: Option<Box<Zoombox>>, // +0x3C
    pub shown_text: i16,                // +0x50, -1 none shown
    pub shown_colour: [i16; 3],         // +0x5A
    pub shown_portrait: u8,             // +0x78 (the low byte of the portrait, compared as stored)
    pub y: f32,                         // +0x80
    pub status: Option<ZoomboxStatus>,  // +0x94 (-1: none seen; O4 by equality only)
    pub delay: f32,                     // +0x9C
}

/// T10. One option (+0xB0 to +0x236 per index).
pub struct OptionEntry {
    pub value: i16,          // +0xB0: 0 off, 1 on, -1 not selectable (newtype OptionValue, O2 open: callers store any i16 via ep24)
    pub text: i16,           // +0xEC, string index in the menu's table
    pub colour: [i16; 3],    // +0x128
    pub portrait: Portrait,  // +0x1DC (L3's type)
    pub lit: u8,             // +0x218 (O1: ep27's callers pass 0 and 1, but the byte goes to set_highlighted as stored)
}

/// T1.
pub struct OptionMenu {
    pub state: OptionMenuState,
    pub visible_count: i16, pub option_count: i16, pub selected: i16,
    pub first_visible: i16, pub first_box: i16,
    pub language: i32,                  // +0x0C (s16 in the record, the language index)
    pub input_delay: f32,               // +0x10
    pub spacing: f32,                   // +0x14
    pub open_delay: f32,                // +0x18
    pub mode: OptionMode, pub flags: MenuFlags, pub look: MenuLook,
    pub title: Option<Box<Zoombox>>,    // +0x20
    pub title_status: Option<ZoomboxStatus>, // +0x24
    pub title_text: i16, pub title_first: i16, pub title_last: i16, // +0x26..+0x2A
    pub title_period: f32, pub title_timer: f32,                     // +0x2C, +0x30
    pub fade: i16,                      // +0x34 (written only; kept: state the oracle compares)
    pub title_delay: f32,               // +0x38
    pub boxes: [OptionBox; VISIBLE_CAPACITY],
    pub options: [OptionEntry; OPTION_CAPACITY],
    pub title_portrait: Portrait,       // +0x236
    pub silent: bool,                   // +0x238 (O1: written 0 and 1 only)
    pub strings: Option<StringTable>,   // +0x23C, +0x240 (the acquired table and its asset id)
    pub handler: Option<OptionHandler>, // +0x244 (O4: null in a cleared record, U2's `Default`)
    pub inner: Option<OptionHandler>,   // +0x248 (NULL from most callers)
    pub context: Option<MarkerId>,      // +0x24C (the owner's marker; 0 for the pause menu)
    pub controller: i8,                 // +0x250 (-1: no input; O5 0 to 3 or -1)
    pub box_x: i16, pub box_y: i16,     // +0x254, +0x256
    pub box_scale: f32, pub box_open_extent: f32, // +0x258, +0x25C
}
```

`StringTable` is `bt_assets::text::strings`' acquired table (grep: `acquire`,
`find_string`, `release` exist there); `Portrait`, `Zoombox`,
`ZoomboxStatus` are L3's. `MarkerId`, `ActorIndex` stage F's.

## 5. Functions                        (ids F…)

| Id | Original(s) | Rust item | Kind | C | fixed/pref |
|---|---|---|---|---|---|
| F1 | `gcnewoption_entrypoint_0` | `update_option_menu(world, at)` | free | C1 | fixed |
| F2 | – | `option_menu_mut(world, at) -> &mut OptionMenu` | free (NEW) | – | fixed |
| F3 | `gcnewoption_entrypoint_1` | `draw_option_menu(world, at, gfx)` | free | C2 | fixed |
| F4 | `gcnewoption_entrypoint_2` | dropped (D-20); alias on `OptionMenu` | – | C3 | fixed |
| F5 | `gcnewoption_entrypoint_3` | `OptionMenu::marked_answer(&self) -> i32` | method | C4 | preferred |
| F6 | `gcnewoption_entrypoint_4` | `create_option_menu(world, owner, block, handler, inner, strings)` | free | C5 | fixed |
| F7 | `gcnewoption_entrypoint_5` | `OptionMenu::new(world-free args) -> Self` (+ `reset`) | method | C5 | fixed |
| F8 | `gcnewoption_entrypoint_6` | `destroy_option_menu(world, owner, block)` | free | C6 | fixed |
| F9 | `gcnewoption_entrypoint_7` | `free_option_menu(world, at)` | free | C6 | fixed |
| F10 | ep8, ep9, ep10, ep11 | `set_visible_count`, `set_option_count`, `set_mode`, `start` | methods | C7 | fixed (Q-4dL4-2) |
| F11 | ep12, ep13, ep31 | `set_option_text`, `set_option_colour`, `set_option_portrait` | methods | C7 | fixed (Q-4dL4-2) |
| F12 | ep14 | `set_title_cycle(text, first, last, period)` | method | C7 | fixed (Q-4dL4-2) |
| F13 | ep15 | handler `ToggleThenForward` (`toggle_then_forward`) | free | C8 | fixed |
| F14 | ep16 | handler `ForwardOthers` (`forward_others`) | free | C8 | fixed |
| F15 | ep17 to ep24 | `is_off`, `is_on`, `is_unselectable`, `value`, `set_off`, `set_on`, `set_unselectable`, `set_value` | methods | C7 | fixed |
| F16 | ep25 | `set_frozen(on)` (stores the inverse bit, §7) | method | C7 | fixed |
| F17 | ep26 | `set_translucent(world-free)`: `OptionMenu::set_visible(on)` | method | C9 | preferred |
| F18 | ep27 | `set_option_lit(index, lit)` | method | C7 | fixed |
| F19 | ep28 | `OptionMenu::wave_out()` | method | C9 | preferred |
| F20 | ep29, ep49 | `set_selection_lit(on)`, `set_right_side(on)` | methods | C7 | fixed |
| F21 | ep30 | `pick_random_portraits(world, at, exclude: Option<&[Portrait]>)` | free | C9 | fixed |
| F22 | ep32 | `set_title_portrait(world, at, portrait)` | free | C9 | fixed (Q-4dL4-2) |
| F23 | ep33 | `OptionMenu::silence()` | method | C9 | fixed |
| F24 | ep34 | `OptionMenu::set_title(text)` | method | C9 | fixed |
| F25 | ep35 | handler `MessageOwner` (`message_option_owner`) | free | C8 | fixed |
| F26 | ep36 | `OptionMenu::set_no_title()` | method | C7 | fixed |
| F27 | ep37, ep38, ep39 | `close(cancelled) -> bool`, `hide_others(slow) -> bool`, `show_others() -> bool` | methods | C9 | fixed |
| F28 | ep40 | `set_box_layout(x, y, spacing, scale, open_extent)` | method | C7 | fixed (Q-4dL4-3) |
| F29 | ep41, ep42, ep43 | `select(index)` (free: plays the voice), `set_open_delay`, `set_option_box_lit(index, on) -> bool` | free / methods | C7 | fixed |
| F30 | ep44 | `OptionMenu::set_title_later(on)` | method | C9 | fixed |
| F31 | ep45 to ep48 | `selected()`, `set_controller()`, `title_opened() -> bool`, `is_open() -> bool` | methods | C7 | fixed |
| F32 | `func_80800000`, `_80800038`, `_80800070` | `box_of_slot`, `slot_of_option -> Option<usize>`, `option_of_slot` | methods (private) | C10 | fixed |
| F33 | `func_80800D28`, `func_8080103C` | `create_boxes(world, at)`, `free_boxes(world, at)` | free (private) | C10 | fixed |
| F34 | `func_808010E0` | `play_option_voice(world, at, index)` | free (private) | C10 | fixed |
| F35 | `func_80801114`, `func_80801190` | `OptionMenu::move_up() -> bool`, `move_down() -> bool` | methods | C10 | fixed |
| F36 | `func_808012C8` | `play_toggle_sound(world, value)` | free (private) | C10 | fixed |
| F37 | `func_808019D0`, `func_80801B5C` | `update_boxes(world, at)`, `OptionMenu::slide_boxes()` | free / method | C10 | fixed |
| F38 | `func_80801E68`, `func_808020C4`, `func_808022E0`, `func_8080241C`, `func_80802534`, `func_80802674` | `open_boxes`, `close_all`, `close_others`, `hide_others_step`, `show_others_step`, `close_chosen` (each `-> bool`, all done) | methods (private; they call only box methods) | C10 | preferred |
| F39 | `func_808027DC` | `refresh_box(slot)` | method (private) | C10 | fixed |
| F40 | `func_80802998` | `cycle_title()` | method (private) | C10 | fixed |
| F41 | `func_80802A9C`, `func_80802B24` | `forget_statuses()`, `set_others_hidden(on)` | methods (private) | C10 | fixed |

Signatures (environment: `OptionMenuWorld: ActorWorld + UiState + DialogWorld + ZoomboxWorld + StringsWorld + InputWorld + SoundWorld + MinigameWorld`, a bound bundle with a blanket impl, K3):

```rust
pub fn update_option_menu<W: OptionMenuWorld>(world: &mut W, at: OptionMenuAt);
pub fn option_menu_mut<W: OptionMenuWorld>(world: &mut W, at: OptionMenuAt) -> &mut OptionMenu;
pub fn draw_option_menu<W: OptionMenuWorld + ZoomboxDrawWorld>(world: &mut W, at: OptionMenuAt, gfx: &mut DisplayList);
pub fn create_option_menu<W: OptionMenuWorld>(world: &mut W, owner: ActorIndex, block: u8,
    handler: OptionHandler, inner: Option<OptionHandler>, strings: i16);
pub fn destroy_option_menu<W: OptionMenuWorld>(world: &mut W, owner: ActorIndex, block: u8);
pub fn run_handler<W: OptionMenuWorld>(world: &mut W, handler: OptionHandler, at: OptionMenuAt,
    context: Option<MarkerId>, index: i32, event: OptionEvent);
pub fn message_option_owner<W: OptionMenuWorld>(world: &mut W, at: OptionMenuAt,
    context: Option<MarkerId>, index: i32, event: OptionEvent);
```

`run_handler` is the dispatch of the handler word (R-4.3). `MoleTraining`
dispatches to `MinigameWorld::mole_training_option_event` (Q-4dL4-7).

## 6. The cut

- Files: `ui/option_menu.rs` (record, methods, F1 to F31),
  `ui/option_menu/boxes.rs` (F32 to F41, the box steps of the state machine).
- F1 is about 190 lines of C: helpers per state (`start`, `opening`,
  `choosing` with `read_buttons` and `read_stick`, `closing` steps); the
  tail "title opened while choosing" (event 9) as `report_title_opened`.
- Repeated blocks: the box step functions (F38) share the shape "for each
  visible box but the chosen one: compare its status with the cached one,
  act on a change, cache it"; one private iterator `other_slots()` and the
  per-step action stay separate (the actions differ: §5 "copies that
  differ"). "Wave in" (`configure(100, 0, 2, 0.1, false, false)`) appears
  four times: one helper `wave(zoombox, duration)` with the durations of the
  callers (100, 30, 15, 0).
- No signature above seven parameters; `set_box_layout` has five.

## 7. Idioms

- **The handler may change the menu** (ep35's message reaches the owner,
  whose message hook reads the reply pointer and calls ep12, ep37 to ep39
  or ep45). F1 never holds `&mut OptionMenu` across `run_handler`; it looks
  the menu up again. If the handler destroyed the menu, the original goes on
  writing into the freed block; the port panics "option menu freed by its
  own handler" (DEVIATIONS §1, glitch candidate: no holder destroys its
  menu on events 0, 1, 4 to 10; on events 2 and 3 the original returns at
  once).
- **ep15 and ep16 forward through registers** (category D). ep15 calls the
  inner handler with only the context in its C; the assembly leaves menu,
  index and event in their registers, so the inner handler gets all four.
  ep16 passes three; the event stays in its register. The port passes all
  four explicitly. ep15 and ep16 call the inner handler without a test:
  `None` panics (every caller passes `MessageOwner`).
- **Null tests of the handler** in ep0 are dead: every caller passes a
  handler. The port's handler is not an `Option`.
- **The title cycle wraps to `first - 1`** (`func_80802998`, assembly
  checked): after the last text it shows `first - 1`, then `first` and on.
  Reproduced as written (category G if it is not the intent; DEVIATIONS:
  none, it is reproduced).
- **ep25 inverts:** a non-zero argument clears the frozen bit.
- **ep26 stores the inverse** of its argument in the translucent bit and
  passes the inverse to each box.
- **`func_808027DC` compares the portrait as a byte** (+0x78 is `u8`, the
  option's portrait `s16`): a portrait above 255 refreshes every frame.
  Reproduced.
- **ep3 walks the string table** without a bound until the record code
  0x8D: without one the port panics "no marked answer" (glitch candidate;
  the quiz tables of the ROM are tested by §9).
- **ep8 above 5, an index above 29**: the original writes into the next
  fields; the port panics (C14, DEVIATIONS §1, "the port panics when
  full"; unreachable from the callers read, O5).

## 8. Names                            (ids N…)

- N1 option menu, option (N12 of the interface plan); box = the zoombox of
  a visible slot; slot = a visible position 0 to 4; title.
- N2 `visible_count` (+0x02, ep8; T18's `set_option_count`), `option_count`
  (+0x04, ep9; T18's `set_word_04`): Q-4dL4-2.
- N3 events: `Opened` 0, `Toggled` 1, `Cancelled` 2, `Chosen` 3,
  `Confirmed` 4, `Back` 5, `Left` 6, `Right` 7, `Ready` 8, `TitleShown` 9,
  `Settled` 10.
- N4 modes: `Pick` 0 (A chooses, value -1 reports `Chosen` without
  closing), `Toggle` 1, `Confirm` 2 (A reports `Confirmed`, B `Back`),
  `Display` 3 (no input, the boxes stay lit).
- N5 `wavy` (+0x1D bit 0x20): the boxes open with the slow wave
  (`configure(100, …)`), set by ep28 too.

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); what §4 could not
express was asked (Q-4dL4-27 to Q-4dL4-29, Q-4dL4-32, Q-4dL4-34) and is
built by the runner steps I20 to I26 (P1-01, 2026-11-18).

- Model: `OptionMenu` field by field (offsets in §4) as a `[[layout]]`;
  the menu is the object `func_80100094` hands out (I17) for
  `Block { owner: 0, block }`, or a struct input for `PauseMenu`. The title
  (+0x20) and the five boxes (+0x3C, a pointer per slot) are `ptr` fields
  with `points_to` L3's `Zoombox` layout. The original tests each of them
  for NULL (destroy, draw, update): each field is `nullable = true` (I22,
  Q-4dL4-29), so one file (`option_menu.toml`) reaches the mixed
  patterns.
- L3's box functions (`_gczoombox_entrypoint_*`, `_gczoomboxdata_*`) are
  calls into another overlay, which the port makes directly (Q-4dL4-8).
  They run for real: `overlays` names `gczoombox` and `gczoomboxdata`,
  `allow` their code (I20, Q-4dL4-27), and L3's box creation allocates
  its boxes from the served heap (`[heap]`): the boxes' allocations are
  compared, and their pointer fields as references through `[heap]
  layouts` (I24, Q-4dL4-32).
- Stubs (other groups, reached through the world on the Rust side):
  `func_80015E80`, `func_80016068`, `func_800D8FF8`, `func_800DC128`,
  `_gldbstring_entrypoint_0/1/2`, `_gldialog_entrypoint_0`,
  `func_800FC6B0`, `func_80100074`, `func_80100094`, `func_80101074`,
  `func_8010114C`, and `_chmole_training_entrypoint_0` (the `MoleTraining`
  handler, `MinigameWorld` on the Rust side, Q-4dL4-7).
- The handler words (+0x244, +0x248) hold the addresses of the handlers'
  entries (resident loader stubs, `_gcnewoption_entrypoint_15`, `_16`,
  `_35`, `_gcnewpause_entrypoint_4`, `_chmole_training_entrypoint_0`). A
  call through them reaches that symbol: the real handler (I20,
  `gcnewpause` loaded as a further overlay), or the mole training stub.
  The words are `fn` fields, and ep4's and ep5's handler arguments `fn`
  inputs, with `one_of` the five symbols, drawn per case (I21,
  Q-4dL4-28); the adapter maps the token to `OptionHandler` and back
  (`harness::fn_ref`, `fn_name`).
- Bands: the stick threshold 0.8 (both signs, equal values: `0.8` does not
  move), the debounce 0.6 and 0.2 s (delta near the remaining time), the
  slide limit `1.9 × spacing`, the fade window `0.66 × spacing` and
  `(count + 0.66) × spacing`, alpha 236 and 20.
- Fixed contexts: states 3, 5, 9, 10 with a title present (event 9);
  mode 3 (state 4).
- ep3 walks the string table behind the record's +0x23C pointer: the
  field has `points_to_asset` the function's string-table asset input
  (I26, Q-4dL4-34), so the cases sweep the real tables of the ROM.

## 10. Considered and rejected

- `&mut OptionMenu` in the interface's F6 signatures with the holder taking
  the record out: the handler's message reaches the owner, who reads the
  menu through the reply pointer; a taken-out menu is not there (Q-4dL4-1).
- `OptionMenuHook<W>` as a stored `fn` pointer: makes `OptionMenu` generic
  over the world, so it cannot be a `KindState` of the block; the set of
  handlers is closed (five), so an enum (R-4.3).
- A trait object per holder: no state of its own to dispatch on.
- Keeping `+0x94` and `+0x9C` as parallel arrays: REVIEW 4.9.
- An enum for the option's value: ep24's callers store any `i16`.

## 11. Open questions                  (ids Q…)

- **Q-4dL4-1 (against the 4d interface F6 and T18; L8's stand-ins).** The
  functions that call the handler or the world take `at: OptionMenuAt`
  (owner and block, or the pause menu), not `&mut OptionMenu`; the handler
  is the enum `OptionHandler`, not `OptionMenuHook<W>`;
  `create_option_menu(owner, block, handler, inner, strings)` (the
  interface's "argument" is the handler, its "hook" the inner handler).
  Options: (a) so; (b) the interface's form with a taken-out record (the
  owner's message hook cannot reach the menu); (c) `OptionMenu<W>`.
  Recommended (a). L8 adopts `at` for its `update_option_menu_of`.
  **Answered (2026-11-18, P1-15):** (a): `at: OptionMenuAt`, the enum `OptionHandler`, `create_option_menu(owner, block, handler, inner, strings)`; L8 adopts `at`.
- **Q-4dL4-2 (renames of T18's fixed names, Q-4d-10).** ep8
  `set_visible_count` (was `set_option_count`), ep9 `set_option_count`
  (was `set_word_04`), ep12 `set_option_text` (was `set_option_value`:
  +0xEC is the text), ep31 `set_option_portrait` (was `set_option_text`:
  +0x1DC is the portrait, ep30 and `func_808010E0` read it as one), ep14
  `set_title_cycle` (was `set_layout`), ep42 `set_open_delay` (was
  `set_float_18`), ep32 `set_title_portrait` (was `set_option_menu_title`).
  `set_mode`, `start` keep. Options: (a) rename; (b) keep T18's names.
  Recommended (a). L8's calls rename with it.
  **Answered (2026-11-18, P2-109):** (a): T18's names are renamed as listed (the owner's names); the interface's T18 follows.
- **Q-4dL4-3 (answers Q-4dL8-21).** ep40 is
  `OptionMenu::set_box_layout(x: i32, y: i32, spacing: i32, scale: f32, open_extent: f32)`:
  +0x254 the boxes' x (`place`'s first argument), +0x256 the top y, +0x14
  the spacing (stored as `f32`), +0x258 and +0x25C `place`'s scale and open
  extent. Recommended so.
  **Settled (2026-11-18, P3-16):** ep40 is `OptionMenu::set_box_layout(x, y, spacing, scale, open_extent)`, not `set_colours`; L4, the owner, read the fields.
- **Q-4dL4-4 (demand on stage F / 4a, `ReplyRef`).** ep35 sets the reply
  pointer to the menu: `ReplyRef::OptionMenu(OptionMenuAt)`, declared by
  L4. Options: (a) the variant; (b) the owner finds its menu by its own
  block without the register. (b) breaks the digger boss, which reads it.
  Recommended (a).
  **Settled (2026-11-18, P3-20):** covered by §E: D1's typed `ReplyRef` variants, one per reference type; stage F adds `OptionMenu(OptionMenuAt)`.
- **Q-4dL4-5 (demand on 5-0, `KindState`).** A provided method
  `fn option_menu(&mut self) -> Option<&mut OptionMenu> { None }`, which
  `OptionMenu` and the states that embed one (digger boss, quiz) override;
  F2 resolves `Block` through it. Options: (a) so; (b) `Embeds<OptionMenu>`
  plus a downcast per holder kind in `bt_game`. Recommended (a).
  **Answered (2026-11-18, P1-15):** (a): 5-0's `KindState` gets the provided `option_menu()`, which holders override.
- **Q-4dL4-6 (against L8 `chuffy.md` C6).** Message 0x20's argument: the
  high half is the option index, the low half the event (ep35 packs
  `(index, event)` as two halfwords), not "the option's value" and "the
  menu's reply". Recommended: L8 reads it as `(index, OptionEvent)`.
  **Answered (2026-11-18, P2-139):** L8's `chuffy.md` takes `(index, OptionEvent)`; the sender L4 packs both.
- **Q-4dL4-7 (demand on wave 5, `MinigameWorld`).**
  `fn mole_training_option_event(&mut self, at: OptionMenuAt, context: Option<MarkerId>, index: i32, event: OptionEvent)`
  for `_chmole_training_entrypoint_0` as a handler. Options: (a) so; (b) a
  sixth variant carrying a content function pointer (generic again).
  Recommended (a).
  **Answered (2026-11-18, P2-166):** (a): wave 5 declares `MinigameWorld::mole_training_option_event` (R-up).
- **Q-4dL4-8 (answers L3's Q-4dL3-3, Q-4dL3-11, Q-4dL3-14).** L4 calls the
  zoombox's methods directly (no `DialogWorld` doors for ep32, 38, 42:
  agree to drop them); the dialog drawing functions take the display list
  first (agree, U4 follows); L4 uses L3's renamed names (agree).
  **Settled (2026-11-18, P3-15):** the doors go (L3's `src/world.rs` drops them), L4 takes `gfx` first and uses L3's names.

Group questions from the check of every §9 against VERIFICATION §4
(2026-11-17). Each unit's plan cites the ones that touch it.

- **Q-4dL4-27 (L4's part of Q-4dS1-1: the runner loads one overlay).**
  The port makes these calls into another overlay as direct Rust calls.
  The runner cannot run them for real, because only one overlay is
  loaded, and the port cannot log them as stubs:
  - U1 → `gczoombox`, `gczoomboxdata` (L3, Q-4dL4-8), and the handler
    `_gcnewpause_entrypoint_4`.
  - U2 → `gcnewoption`.
  - U3: `scinfobar` ↔ `sccustom`, `sccustom_big`, `sccustom_banjo`, and
    → `chhoneyb`, `fxdialog`.
  - U4: `chintrotext` → `gcintrotext`; `chscreenadjust` →
    `glglobalsettings`.
  - U5, between its layers:
    - `glgamestore` → `glcrc`, `glglobaldata`;
    - `glgamedata` → `glcrc`, `glsavegame`;
    - `glsavegame` → `glgamedata`, `glgamestore`;
    - `glglobaldata` → `glcrc`;
    - `glglobalsettings` → `glgamestore`, `glglobaldata`.
  - U7: `chcheatomenu` → `gcnewoption`.

  Calls into other groups go through world methods and are stubs on both
  sides; they are not affected. Options are S1's:
  - (a) the runner loads further overlays and relocates them as the
    game's loader does;
  - (b) a world method for every such call (about 100 distinct entry points
    in L4's C, most of them L3's box functions and U1's setters; it would
    turn units into environment traits of each other);
  - (c) unit tests only for the affected functions.

  Recommended (a), as S1 (brief §7: a missing harness feature is reported,
  not designed around). The plans' §9 name these callees as
  "for real under (a)".
  **Answered (2026-11-18, P1-01):** (a): the runner loads further overlays and resolves their stubs (I20); the plans' §9 run these callees for real.
- **Q-4dL4-28 (U1, U2, U7: a function address as case data).** The
  handler words (+0x244, +0x248) and the handler arguments of ep4 and ep5
  hold addresses of resident loader stubs. §4 can compare such a word in
  the adapter (`Call::address_of`, Q-4d-3), but a generated case cannot
  draw one: an input or field has no "one of these function symbols"
  type, and a random word makes the original jump anywhere. The I19
  `callback` field draws a fake address, but it turns the handler call
  into a logged stub, and the port's enum dispatch is a direct call that
  the adapter cannot log. Options:
  - (a) runner: an input and field type `fn` with
    `one_of = ["_gcnewoption_entrypoint_15", …]`, overlay-qualified where
    needed, drawn per case and compared as the symbol;
  - (b) callback fields plus a world method
    `OptionMenuWorld::run_option_handler` that the test world logs. This
    changes the design: the dispatch moves into the world.
  - (c) hand-built cases only, with the words from `Call::address_of`.

  Recommended (a). The crate keeps `run_handler` as a free function.
  **Answered (2026-11-18, P1-01):** (a): `fn` fields and inputs with `one_of` (I21); §9 uses them.
- **Q-4dL4-29 (U1, U5: nullable `ptr` fields).** A `ptr` field of a
  `[[layout]]` is NULL in every case, or refers to its `points_to` object
  in every case (§3). `nullable` exists only for stub outputs (I17, I18)
  and callback fields (I19). The original tests these pointers one by one:
  - U1: the title (+0x20) and the five box pointers (+0x3C…);
  - U5: the three cache pointers of `D_80127618` (`free_cache`,
    `scan_slots`).

  Options:
  - (a) runner: `nullable = true` on `ptr` fields, NULL in about a
    quarter of the cases, each field on its own;
  - (b) one specification file per pattern (all set; title NULL; all NULL
    for the cache), so the mixed patterns are never reached.

  Recommended (a).
  **Answered (2026-11-18, P1-01):** (a): `nullable = true` on `ptr` fields (I22); §9 and `saves.md` §9 use it.
- **Q-4dL4-32 (U1, U2, U5: served-heap blocks on the candidate side).**
  Three gaps of I11 (§3 "The served heap", "Out-parameters"):
  - (i) a stub's out-parameter that points into a heap block: the
    original's EEPROM read fills a buffer the function just allocated. §3
    lists "a write into a block of the served heap on the Rust side" as
    not built.
  - (ii) a reference to a heap block that the candidate passes in a stub's
    log or stores in a state field: U5 stores the cache images' pointers
    in `D_80127618`. `Call::alloc` is not documented to return such a
    reference.
  - (iii) "pointer fields inside a new block are compared as raw bytes
    for now". This hits U2's pause record, whose embedded option menu
    holds the box pointers, and L3's boxes once U1 creates them for real
    (Q-4dL4-27 a). The candidate cannot produce the original's raw
    addresses.

  Options:
  - (a) runner: `Call::alloc` returns a reference usable in `StubArg` and
    in state fields, `stub_out` writes into such a block, and a layout per
    heap block normalises its pointer fields;
  - (b) the adapter derives the served heap's raw addresses from the
    order of the allocations (fragile; it depends on the runner's
    allocator).

  Recommended (a).
  **Answered (2026-11-18, P1-01):** (a): `Call::alloc`'s reference in stub arguments and state words, `stub_out` into a new block, `[heap] layouts` (I24); the heap logs are compared in full.
- **Q-4dL4-34 (U1: an asset behind a struct field).** ep3 reads the string
  table through the record's +0x23C pointer. §4 gives a function ROM
  content as an `asset` input (one per function) or a `[[rom]]` symbol,
  but not as the target of a pointer field. Options:
  - (a) runner: a `ptr` field with `points_to_asset = "<input name>"` (the
    case's asset input) in a layout;
  - (b) pinned byte layouts (§9) and no ROM sweep.

  Recommended (a).
  **Answered (2026-11-18, P1-01):** (a): `points_to_asset` (I26); §9 uses it.

## 12. Checks

- [x] C read in full; each of the 71 functions once (the function index lists 65: it lacks ep40, `func_808020C4`, `_808022E0`, `_8080241C`, `_80802674`, `_808027DC`) in §5 (ep2 dropped by
      D-20, the 21 locals in F32 to F41).
- [x] Contract table complete (grouped rows; stop points and wraps filled).
- [x] Bands and specials (§9); fixed contexts named.
- [x] Pointers into tables: the zoomboxes are owned (O14 not needed); the
      strings table is `StringTable`.
- [x] Closed sets, flags, sentinels: T4 to T8 (O2), `silent` (O1),
      statuses (O4), domains (O5 with sources).
- [x] No `&mut` output (O6); stop points with their stopping input (O9).
- [x] Grep: `bt_assets::text::strings` (acquire, find_string, release),
      `bt_input::controller` (buttons, stick), `bt_core::time` (delta,
      step_timer), `bt_core::math::rng::next_int_in`, stage F's `Message`,
      `ReplyRef`, `MarkerId`, L3's `Zoombox`, `Portrait`, `ZoomboxStatus`.
      No option-menu type existed.
- [x] One representation per concept (portrait: L3's `Portrait`).
- [x] F1 has helpers; no signature over seven parameters.
- [x] Repeated blocks: `wave`, `other_slots` (O7 kept).
- [x] Glossary §8.
- [x] No initialised data (this TU has none besides float literals).
- [x] No body, formula or quoted C.
- [x] Ids and fixed/preferred; rejected forms §10.
- [x] Questions with options and a recommendation.
- [x] Declarations in `workers/p4d/l4/src/option_menu.rs`; `cargo check`
      result in the final answer.
- Not checked: whether any ROM string table used with ep3 lacks the 0x8D
  record (needs the ROM; the specification's sweep does it).
