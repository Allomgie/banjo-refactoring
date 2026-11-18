# Plan: `ui::{intro_text, screen_adjust, screen_draw}` (from `ch/intro/text.c`, `gc/introtext.c`, `ch/screenadjust.c`, `fx/dialog.c`; decomp FORK `banjo-tooie`)

## 1. Summary

Three small screen helpers:

- **Intro text** (kind 0x3B0, `ui::intro_text`): the title card of a map.
  It copies a string, splits it into up to nine lines (a `#` switches the
  font of a line), waits for the screen transition, fades in, holds and
  fades out, and keeps the game flag 0x6AD set while it shows. A ROM table
  (`gc/introtext.c`) gives each map's string; a game flag (0x6CB) turns
  the cards off.
- **Screen adjust** (kind 0x1E8, `ui::screen_adjust`): the options
  screen's picture offset, moved with the stick and stored in the global
  settings (U5), drawn as two sets of corner brackets.
- **Dialog pictures** (`ui::screen_draw`, `fx/dialog.c`): the origin
  and scale that the zoombox (L3) and the infobar (U3) draw their frame
  model and icon sprites with.

Shape: the two kinds follow wave 5's kind pattern (`KindEntry`, typed
blocks, hooks as free functions). The dialog pictures are a leaf record
(R-leaf) in the UI root: `Hud::dialog_pictures`, with methods for the
setters and free functions for the two draws (4d F6's names).

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chintrotext_entrypoint_1`, `_2`, `_3` | a new actor, its two blocks | special sequence test (`func_800A9C98`); the kit's deferred call (`_chbaddiesetup_entrypoint_4`); spawn (`func_80108474`); strings (acquire, find, release); C5 | none | – | – | placement 0..2, timing 0..2 (literal callers; ep2 passes 0, 0) | the deferred words | the string's heap copy |
| C2 | `func_8080000C` (first update) | block 0 (text), block 1 (lines) | flag 0x6AD set | none | – | – | – | – | – |
| C3 | `func_80800154` (update), `func_8080051C` (enter state), `func_80800130` (on remove) | blocks, the actor's timer (+0x58) and state | timer, transition test, fade (`_subaddiefade_entrypoint_1`), easing, flag 0x6AD, removal | none | the state numbers 1..5 | the line positions `i16` | placement 0..2 | – | – |
| C4 | `func_808003EC` (draw) | reads | game-view test (`func_800A819C`), kerned text, text style, fade alpha | none | – | – | – | – | – |
| C5 | `gcintrotext_entrypoint_0` to `_2`, `func_808000C8`, `func_808001AC` | flag 0x6CB; reads the ROM tables | current map (`func_800EA05C`) | none | – | – | – | the tables are ROM content | – |
| C6 | `chintrotext_entrypoint_0`, `chscreenadjust_entrypoint_0` | – | – | none | – | – | – | the descriptors are ROM content | – |
| C7 | `func_80800000_chscreenadjust` (update), `func_8080016C` (message), `func_8080037C`, `func_808001E0` (draw) | the local (+0x18: offset x, y) | stick, frame time, U5 `set_screen_offset` / `screen_offset`, `fill_rectangle` | none | message 0x95 | the offset to `i32` (truncation) | – | – | – |
| C8 | `fxdialog_entrypoint_0` to `_4` | `Hud::dialog_pictures` | model pose, model draw (`func_800DF944`), sprite renderer, asset cache | none | – | the origin `<< 2` | scale > 0 kept | – | – |

Exceptions:

- **O6:** `gcintrotext_entrypoint_2` returns the lookup and two
  out-parameters: `intro_text_for_map(map) -> Option<(IntroTextRecord, bool)>`
  (the bool: not excluded).
- **O5:** placement and timing: ep1's callers pass literals (checked:
  every caller of `_chintrotext_entrypoint_1`), ep2 passes 0 and 0.
  Beyond them: §7.
- **O13:** `gcintrotext_entrypoint_1` returns 0/1 (assembly read): `bool`.

## 3. State                            (ids T…)

- T1 `IntroText` = the two blocks of the kind (block 0 `IntroTextString`,
  block 1 `IntroTextLines`). T2 `ScreenAdjust` (the local block).
- T3 `DialogPictures` (`B_80800290`, 8 words): R-leaf in 4b-4's `Hud`
  (Q-4dL4-14).
- T4 `IntroTextTables` (ROM: the map table of 199 records, the excluded
  maps (2 + 24), the timing rows (3)): `UiTables` through the world.

## 4. Types                            (ids T…)

```rust
/// Block 0: the string, cut into lines (each line ends with a 0).
pub struct IntroTextString(pub Vec<u8>);
/// Block 1 (0x40 bytes).
pub struct IntroTextLines {
    pub count: i16,                  // +0x00
    pub lines: [IntroLine; 10],      // y +0x02, start +0x16, font +0x2A (parallel arrays → one struct)
    pub placement: IntroPlacement,   // +0x3E
    pub timing: u8,                  // +0x3F, index of the timing rows
}
pub struct IntroLine { pub y: i16, pub start: i16, pub font: TextFont }
/// O2: three literals (0, 1, 2).
pub enum IntroPlacement { LowCentre, UpperHalf, Centre }
/// The ROM's per-map record (a packed word: map 10 bits, strings 16, index 6).
pub struct IntroTextRecord { pub map: MapId, pub strings: u16, pub index: u8 }
pub struct IntroTiming { pub fade_in: f32, pub hold: f32, pub fade_out: f32, pub line_height: i32 }
pub struct IntroTextTables { pub records: Vec<IntroTextRecord>, pub excluded: Vec<MapId>, pub timings: Vec<IntroTiming> }
/// The screen adjust's local (+0x18).
pub struct ScreenAdjust { pub offset: [f32; 2] }
/// T3.
pub struct DialogPictures {
    pub origin: [f32; 2],          // +0x00
    pub origin_quarter: [i32; 2],  // +0x08 (x << 2, y << 2)
    pub scale: f32,                // +0x10
    pub inverse_scale: f32,        // +0x14 (not reset by `reset`: §7)
    // +0x18..+0x20: never touched (left out)
}
```

`TextFont` is the font asset of `TextStyle::set_gradient_asset`
(`bt_render::sprite::bitmap_font`); the literal fonts are named constants
(`TITLE_FONT`, `SMALL_FONT`).

## 5. Functions                        (ids F…)

| Id | Original(s) | Rust item | Kind | C | fixed/pref |
|---|---|---|---|---|---|
| F1 | `chintrotext_entrypoint_0` | `intro_text::kind_entry<W>() -> KindEntry<W>` (with `info`) | free | C6 | fixed |
| F2 | `func_8080000C_chintrotext` | `intro_text::first_update(world, actor)` | hook | C2 | fixed |
| F3 | `func_80800130_chintrotext` | `intro_text::on_remove(world, actor)` | hook | C3 | fixed |
| F4 | `func_80800154_chintrotext` | `intro_text::update(world, actor)` | hook | C3 | fixed |
| F5 | `func_808003EC_chintrotext` | `intro_text::draw(world, actor, gfx)` | hook | C4 | fixed |
| F6 | `func_8080051C_chintrotext` | `intro_text::enter_state(world, actor, state)` | free | C3 | fixed |
| F7 | `chintrotext_entrypoint_1` | `show_intro_text(world, strings, index, timing: u8, placement: IntroPlacement)` (4d F6, Q-4dL4-15) | free | C1 | fixed |
| F8 | `chintrotext_entrypoint_2` | `show_map_intro_text(world, even_excluded: bool) -> bool` | free | C1 | fixed |
| F9 | `chintrotext_entrypoint_3` | `spawn_intro_text(world, words: &[u32])` (the deferred hook) | free | C1 | fixed |
| F10 | `gcintrotext_entrypoint_0`, `_1` | `disable_intro_texts(world)`, `intro_texts_disabled(world) -> bool` | free | C5 | fixed |
| F11 | `gcintrotext_entrypoint_2`, `func_808000C8`, `func_808001AC` | `intro_text_for_map(world, map: Option<MapId>) -> Option<(IntroTextRecord, bool)>`; `IntroTextTables::record(map)`, `is_excluded(map)` | free / methods | C5 | fixed |
| F12 | `chscreenadjust_entrypoint_0` | `screen_adjust::kind_entry<W>()` | free | C6 | fixed |
| F13 | `func_80800000_chscreenadjust` | `screen_adjust::update(world, actor)` | hook | C7 | fixed |
| F14 | `func_8080016C_chscreenadjust` | `screen_adjust::on_message(world, actor, message, argument) -> i32` (stage F's `MessageHook`: 1 handled) | hook | C7 | fixed |
| F15 | `func_8080037C`, `func_808001E0` | `screen_adjust::draw(world, actor, gfx)`, `draw_brackets(gfx, rect, arm, thickness, color)` | hook / free | C7 | fixed |
| F16 | `fxdialog_entrypoint_0`, `_1`, `_2` | `DialogPictures::reset`, `set_origin(x, y)`, `set_scale(scale)` | methods | C8 | fixed |
| F17 | `fxdialog_entrypoint_3` | `draw_dialog_model(world, gfx, width, turns, alpha)` | free | C8 | fixed |
| F18 | `fxdialog_entrypoint_4` | `draw_dialog_sprite(world, gfx, sprite, frame, dx, dy, alpha, flip)` | free | C8 | fixed |

Environment: `IntroTextWorld: ActorWorld + LocalsWorld + ProgressWorld + KitWorld + TimeWorld + TextWorld + TransitWorld + UiState` (bundle); `ScreenAdjustWorld: ActorWorld + LocalsWorld + InputWorld + TimeWorld + SettingsWorld (U5)`; the dialog pictures need `UiState + ModelWorld + SpriteWorld`.

## 6. The cut

- Files: `ui/intro_text.rs` (F1 to F11), `ui/screen_adjust.rs` (F12 to
  F15), `ui/screen_draw.rs` (F16 to F18). Every function is under 40
  lines; F4's three placements are a `match` returning the first line's y.
- F7 and F9: the deferred call carries words; F9 reads them back in the
  order of ep3's parameters (strings, index, placement, timing — ep1
  passes the last two swapped into the queue: kept, §7).

## 7. Idioms

- **The undefined start of a line** (F4, state 1): a placement other than
  0..2 leaves the first line's y undefined (the C reads an unset local; in
  the assembly a stack slot). `IntroPlacement::from_raw` panics "intro
  text placement beyond the three styles" at F9 (the place the byte enters).
  Unreachable from the callers (O5); DEVIATIONS row.
- **Timing index beyond the three rows** reads beside the table: the same
  kind of panic "intro text timing beyond the timing rows" in F9.
- **Fonts of the lines** (F2): a `#` sets the font of the line after the
  current one, a newline sets the line after the next to the title font,
  and line 0's font is never written: it keeps the block's initial value
  (0: the block starts zeroed, stage F's `resize_local_data`). Reproduced
  (category G, DEVIATIONS: none, the behaviour is defined).
- **`func_8080051C` passes the state as a third argument** to the fade
  (ignored by the callee): dropped (category D).
- **`chintrotext_entrypoint_1` is a K&R `int` without `return`**: no
  caller uses it: `()`.
- **`fxdialog_entrypoint_0` leaves the inverse scale** as it was while
  the scale becomes 1: the model's translation (F17) uses the stale
  inverse until the next `set_scale`. Reproduced (category G).
- **`fxdialog_entrypoint_3` passes the display list to the pose
  function** (`func_801040D0`): the pose is taken from the display list's
  memory; the port's pose function takes `gfx` (the 4a owner's form).
- **`func_8080016C` passes the actor as a third argument** to the
  settings' `screen_offset` (ignored): dropped (category D); the two
  out-parameters become a returned pair.

## 8. Names                            (ids N…)

- N1 "intro text" (title card), "placement" (the C's style), "timing".
- N2 `IntroTextRecord::index` (the C's `style` of the map table is the
  string's index in its strings: ep2 passes it as ep1's second argument).
- N3 "dialog pictures" (4d F6's words); "turns" (the frame model's
  rotation in quarter turns).

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); the gap was
Q-4dL4-27 (in `option_menu.md`), built by the runner step I20 (P1-01,
2026-11-18).

- Model: the blocks field by field; the actor's state and timer; the
  dialog pictures' eight words (a `[[state]]` block by symbol).
- Stubs (other groups, world methods on the Rust side): strings, fade
  (`_subaddiefade_*`), kerned text (`_fxkern_*`), `fill_rectangle`, model
  draw, sprites, asset cache, and two more:
  - spawn (`func_80108474`): `returns = "ptr"` with
    `object = { type = "Actor*", nullable = true }`; its position is a
    pointee `"f32[3]"` in the caller's frame (`StubArg::local`);
  - the kit's deferred call (`_chbaddiesetup_entrypoint_4`): its first
    argument is the address of `_chintrotext_entrypoint_3`, declared
    `u32`. The adapter passes `Call::address_of("_chintrotext_entrypoint_3", 0)`
    for the port's hook (Q-4d-3: the comparison lives in the adapter).
    The four words that follow are `i32` arguments.
- Calls into another overlay, made directly by the port, run for real
  (the callee overlays named in `overlays`, I20, Q-4dL4-27): `chintrotext`
  → `gcintrotext` (the table lookup), and `chscreenadjust` →
  `glglobalsettings` (U5's `screen_offset` and `set_screen_offset`, whose
  flags are then stubs of the flag owner).
- Bands: the stick ±0.05; offsets at −32, 32, −40, 24; the fade timer.
- ROM content: T4 and the two descriptors.

## 10. Considered and rejected

- The dialog pictures as a global (`static`): R-leaf in the root's struct
  instead.
- One kind module for both kinds: unrelated behaviour.
- `IntroLine` arrays as three arrays: REVIEW §4 parallel arrays.

## 11. Open questions                  (ids Q…)

- **Q-4dL4-14 (demand on 4b-4).** `Hud` gets the field `dialog_pictures:
  DialogPictures` (L4's record); 4d F6's methods `reset_dialog_picture_placement`,
  `set_dialog_picture_origin`, `set_dialog_picture_scale` become L4's
  methods on it, and `draw_dialog_model`/`draw_dialog_sprite` take the
  display list (as L3's Q-4dL3-11 asks). Recommended: so.
  **Answered (2026-11-18, P2-54):** (a): `Hud::dialog_pictures: DialogPictures`, the methods L4's record methods; 4b-4 applies it, the interface's F6 follows.
- **Q-4dL4-15 (4d F6 `show_intro_text`).** Rename the parameters to
  `(strings, index, timing, placement)` and type the last two
  (`u8`, `IntroPlacement`). Recommended: so.
  **Answered (2026-11-18, P2-109):** accepted: `show_intro_text(strings, index, timing: u8, placement: IntroPlacement)`; the interface's F6 follows.
- **Q-4dL4-16 (demand on the kind registry, 4a group 2 / stage F).** The
  two kinds 0x3B0 and 0x1E8 register through `KindEntry` like wave 5's
  kinds; the 4d groups' kinds need a registry list. Recommended: the
  interface plan names it.
  **Answered (2026-11-18, P1-17):** (a): `KindEntry`, `KindDataRef` and the block accessors move to `bt_game_core::actors::framework` (re-exported by `bt_game_content::kind`), and the core exposes a list of its kinds for the registry (5-0 §3.8); the interface plan names it.

## 12. Checks

- [x] C read in full; 24 functions once each in §5.
- [x] Assembly: `func_80800154_chintrotext`, `gcintrotext_entrypoint_1`.
- [x] Closed sets, O4/O5/O6/O13 as listed.
- [x] Grep: `kerned_text`, `remap_cosine_eased`, `step_timer`,
      `transition_objects::main_is_active`, `mark_for_deletion`,
      `skip_alternate_marker` (`func_800E71B8`), `fill_rectangle`,
      `vec3`, 4d F6.
- [x] No values of the tables.
- Not checked: `func_800A9C98` and `func_800A819C` (no port item; 4c or
  4a owner, named in the stubs only).
