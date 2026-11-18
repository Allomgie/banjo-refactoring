# Plan: `ui::infobar` (from `sc/infobar.c`, `sc/custom.c`, `sc/custom_big.c`, `sc/custom_banjo.c`, `ch/honeyb.c` ep2; decomp FORK `banjo-tooie`)

## 1. Summary

The box of one HUD counter: it slides open and closed, shows an item's
icon (animated for some items), draws the value in one of nine styles
(a number, "value/max", a clock, the big font, a row of icons, the air
meter, Honey B's growing honeycomb row) and cross-fades to another item's
icon when the counter's slot changes item. 4b-4's counter slots
(`CounterSlot::infobar`, `core2/1ED3900.c`) make, update, draw and free it.

Shape: `Infobar` is a plain record (R-object, 0x34 bytes in the
original) held by 4b-4's `CounterSlot`. Only the record is touched by the
setters and tests (methods); the functions that start or stop the icon's
animator, read the frame time, draw or ask the player's air are free
functions `(world, &mut Infobar, …)`; the holder takes the box out of the
slot for the call (R-up) — nothing the infobar calls reaches the slot.
The function-pointer table of the styles (`D_80800D54`) becomes the enum
`InfobarStyle` with two matches (draw and width).

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | ep0, ep1 | a new record / the record | animator create, keys, duration, destroy | none | state bytes 0x64..0x67 | – | item 0..98, style 0..8 | the record is the served-heap block (`Call::alloc`; ep1 `Call::free`); +3 (0) and +0x10 (ep10's `frames / (24 × scale)`) are written and never read, so not fields: the adapter writes them (ep0, ep10) and carries the input's bytes through elsewhere | – |
| C2 | ep2 | the record | frame time; C4 | none | – | – | – | – | – |
| C3 | ep3 to ep10 (setters, swap) | the record | none (ep3 reads the style's scale) | none | `pending` bytes 0, 0x65, 0x67 | deferred value, max and style stored as `i16` | style 0..8 | – | – |
| C4 | `func_80800000`, `_808000B0`, `_808000C4`, `_80800144` | the record | animator; the style's width (C7) | none | – | – | item 0..98 | width called with the record in `a0` (category D) | – |
| C5 | ep11 to ep23 (reads) | reads | none | none | – | – | – | – | – |
| C6 | ep24, `func_80800608`, `_808006EC` | reads | the dialog pictures (U4 `screen_draw`), the style's draw (C7), animator frame | none | – | – | item < 100 and not 0 (icon drawn) | – | – |
| C7 | the styles: `sccustom_entrypoint_0` to `_7`, `sccustom_big_entrypoint_0` to `_3`, `sccustom_banjo_entrypoint_0` to `_3`, `chhoneyb_entrypoint_2`, and the helpers of `custom.c`/`custom_big.c` | reads; `custom` ep2 writes the tint | text style, glyphs, number and clock text, sprites, the player's air (`func_800CF6B0`, `_800CF6D0`), frame counter | none | – | – | – | `func_800E73D4`, `_800E6A58`, `_800E7188` become string operations (§9) | the static text buffers (16 bytes each) |

Exceptions:

- **O6:** none.
- **O7:** the draw order of C6 is kept (frame, value, icons; in a
  cross-fade the current icon first).
- **O5:** the item comes from 4b-4's slot (`CounterSlot::style`, written
  from 4b-4's counter entries: ROM data) and the style from 4b-4's
  `variant` (ROM data, or a literal of a caller of `show_in_slot`).
  Items 99 and up read beside the icon table (99 rows): panic (§7);
  styles 9 and up read beside the style table: panic in
  `InfobarStyle::from_raw`.

## 3. State                            (ids T…)

- T1 `Infobar` (owned by 4b-4's `CounterSlot`). T7 `InfobarTables`
  (ROM content, I9), reached through `InfobarWorld::infobar_tables()`.
  No global state; the three static text buffers of `custom.c` and the
  two of `custom_big.c` become locals (T6).

## 4. Types                            (ids T…)

```rust
/// T2 (O2: written only by this TU, literals 0x64..0x67).
pub enum BarState { Hidden = 0x64, Opening, Shown, Closing }
/// T3 (O2: literals 0, 1, 2; reset to 0 each update).
pub enum Tint { None, Grey, Pulse }
/// T4 (O2 closed: the style table's 9 rows, code).
pub enum InfobarStyle { Number, Fraction, IconRow, AirMeter, Clock, BigNumber, BigFraction, GrowingIconRow, NumberOrLots }
// 0 custom ep0/ep3, 1 custom ep2/ep5, 2 banjo ep0/ep2, 3 banjo ep1/ep3, 4 custom ep6/ep7,
// 5 big ep0/ep2, 6 big ep1/ep3, 7 honeyb ep2 / banjo ep2, 8 custom ep1/ep4 (draw/width)
/// T5. The infobar's item (index of the icon table; 4b-4's "style" of a slot).
pub struct InfobarItem(pub i16);
/// T1.
pub struct Infobar {
    pub state: BarState,                     // +0x00
    #[doc(alias = "scinfobar_entrypoint_15")]
    pub side: u8,                            // +0x01: 4b-4's slot layout (ROM); 2 mirrors the text, the frame turns side*90°
    pub swap_after: Option<BarState>,        // +0x02 (O4: 0 none; Opening or Closing)
    #[doc(alias = "scinfobar_entrypoint_16")]
    pub item: InfobarItem,                   // +0x04
    pub next_item: Option<InfobarItem>,      // +0x06 (O4: -1)
    #[doc(alias = "scinfobar_entrypoint_12")]
    pub slide_length: i16,                   // +0x08 (pixels; ep10 stores the low half)
    #[doc(alias = "scinfobar_entrypoint_17")]
    pub tint: Tint,                          // +0x0A (+0x0B: always 0, left out)
    #[doc(alias = "scinfobar_entrypoint_18")]
    pub scale: f32,                          // +0x0C, the style's scale
    #[doc(alias = "scinfobar_entrypoint_13")]
    pub slide: f32,                          // +0x14, 0 closed .. 1 open
    pub slide_speed: f32,                    // +0x18, per second
    pub style: InfobarStyle,                 // +0x1C
    #[doc(alias = "scinfobar_entrypoint_19")]
    pub value: i32,                          // +0x20
    #[doc(alias = "scinfobar_entrypoint_20")]
    pub max: i32,                            // +0x24
    #[doc(alias = "scinfobar_entrypoint_14")]
    pub extra: i32,                          // +0x28: icon-row mode, or an f32's bits (`extra_fraction`, O3)
    pub deferred_value: i16, pub deferred_max: i16,  // +0x2C, +0x2E
    pub deferred_style: InfobarStyle,        // +0x30 (cleared to raw 0 = Number)
    pub icon: Option<AnimatorId>,            // +0x32 (O4: 0)
}
/// T6. A counter's text (the C's 16-byte static buffers).
pub struct CounterText(pub Vec<u8>);
/// T8. The glyph spacing of a text style (code constants).
pub struct GlyphLayout { pub spacing: f32, pub margin: f32, pub min_glyphs: i32, pub big_font: bool }
// SMALL 8/4/3, WIDE 10/4/3 (the fixed text), BIG 16/8/2 (font 0xC26, no tint)
/// T7 (ROM, I9).
pub struct InfobarTables {
    pub icons: Vec<IconRow>,          // D_808008B0, 99 rows of 12 bytes
    pub style_scales: [f32; 9],       // D_80800D54, the third word of each row
    pub lots_text: Vec<u8>,           // the string D_80800920 points to (value 999)
}
pub struct IconRow {
    pub icon: i16,                    // +0
    pub offset: [i8; 2],              // +2, +3
    pub draw_scale: i16,              // +4 (/256 when not 0)
    pub mirrored: bool,               // +6 bit 15
    pub animation_scale: u16,         // +6 low 15 bits (/256; 0: no animator)
    pub keys: Option<AnimationKeysRef>, // +8 (O14: a reference into the ROM's key tables)
}
```

`AnimatorId` is `bt_render::sprite::frame_animator`'s id (`create`
800E8B74, `set_duration` E8D28, `set_keys` E8D5C, `destroy` E8C08,
`frame` E8C58). `InfobarStyle::from_raw(i32) -> InfobarStyle` panics
"infobar style beyond the style table" for 9 and up.

## 5. Functions                        (ids F…)

| Id | Original(s) | Rust item | Kind | C | fixed/pref |
|---|---|---|---|---|---|
| F1 | ep0 | `new_infobar(world, item, side, style) -> Box<Infobar>` | free | C1 | fixed |
| F2 | ep1 | `free_infobar(world, Box<Infobar>)` | free | C1 | fixed |
| F3 | ep2 | `update_infobar(world, &mut Infobar)` | free | C2 | fixed |
| F4 | ep3 | `Infobar::set_style(tables, style)` | method | C3 | fixed |
| F5 | ep4, ep5, ep8, ep9 | `set_extra`, `set_tint`, `set_value`, `set_max` | methods | C3 | fixed |
| F6 | ep6 | `show_infobar(world, bar, shown)` | free | C3 | fixed |
| F7 | ep7 | `Infobar::swap_item(item) -> bool` (`false`: a swap is pending) | method | C3 | fixed |
| F8 | ep10 | `Infobar::set_slide_length(length: i32)` | method | C3 | fixed |
| F9 | ep11 | `Infobar::slide_offset() -> i32` | method | C5 | fixed |
| F10 | ep12 to ep20 | the pub fields of T1 (aliases on the fields) | merged (O11) | C5 | fixed |
| F11 | ep21, ep22, ep23 | `is_hidden`, `is_shown`, `is_opening` | methods | C5 | fixed |
| F12 | `func_80800000` | `start_icon(world, bar)` | free | C4 | fixed |
| F13 | `func_808000B0` | `Infobar::clear_deferred()` | method | C4 | fixed |
| F14 | `func_808000C4` | `finish_swap(world, bar)` | free | C4 | fixed |
| F15 | `func_80800144` | `enter_state(world, bar, state)` | free | C4 | fixed |
| F16 | ep24 | `draw_infobar(world, gfx, bar, x, y)` | free | C6 | fixed |
| F17 | `func_80800608`, `_808006EC` | `draw_icon(world, gfx, item, alpha, animator)`, `draw_frame(world, gfx, bar, x, y)` | free | C6 | fixed |
| F18 | the draws: `sccustom_entrypoint_0`, `_1`, `_2`, `_6`, `sccustom_big_entrypoint_0`, `_1`, `sccustom_banjo_entrypoint_0`, `_1`, `chhoneyb_entrypoint_2` | `InfobarStyle::draw(world, gfx, bar, x, y)` (a match) | free | C7 | fixed |
| F19 | the widths: `sccustom_entrypoint_3`, `_4`, `_5`, `_7`, `sccustom_big_entrypoint_2`, `_3`, `sccustom_banjo_entrypoint_2`, `_3` | `InfobarStyle::width(world, bar) -> i32` (a match) | free | C7 | fixed |
| F20 | `func_80800000_sccustom`, `_80800264_sccustom`, `func_808000B4_sccustom_big` | `counter_text::draw_glyphs(world, gfx, bar, x, y, text, layout)` | free | C7 | fixed |
| F21 | `func_808004C8_sccustom`, `func_80800000_sccustom_big` | `counter_text::number_text(bar) -> CounterText` | free | C7 | fixed |
| F22 | `func_8080050C_sccustom`, `func_80800044_sccustom_big` | `counter_text::fraction_text(bar) -> CounterText` | free | C7 | fixed |
| F23 | `func_8080084C_sccustom` | `counter_text::clock_text(bar) -> CounterText` | free | C7 | fixed |
| F24 | `func_808006C4_sccustom`, `func_80800314_sccustom_big` | `counter_text::text_width(bar, text, layout) -> i32` | free | C7 | fixed |
| F25 | (the three icon rows' shared fade) | `icon_row::fade_in(slide, length) -> i32`, `icon_row::offset(i, scale) -> i32` | free (new helpers) | C7 | preferred |

Merges and their cases (§6.7): F20 to F22 and F24 are duplicates that
differ only in constants (case: same code, a `GlyphLayout` parameter);
F18 and F19 replace a function-pointer table by matches (case: closed
set of code, REVIEW §4 "closed sets"); F10 replaces accessors by pub
fields (O11). The `sep` parameter of F22's originals is always `'/'`
(both callers' literal): narrowed.

Environment: `InfobarWorld: UiWorld (F6 dialog pictures) + TextStyleWorld + SpriteWorld + AnimatorWorld + TimeWorld + VitalsWorld (the air)` with `fn infobar_tables(&self) -> &InfobarTables`.

## 6. The cut

- Files: `ui/infobar.rs` (T1 to T5, T7, F1 to F17),
  `ui/infobar/counter_text.rs` (T6, T8, F20 to F24 and the text arms of
  F18/F19), `ui/infobar/icon_row.rs` (the three icon-row draws, their
  widths, F25). `InfobarStyle::draw` and `width` live in `infobar.rs` and
  call into the two sub-modules.
- Every function is under 60 lines; the largest are F20 (~45) and the
  icon rows (~35 each).
- `chhoneyb_entrypoint_2` is not merged with `sccustom_banjo_entrypoint_0`:
  it draws only lit icons and slides the last one by the fraction (case:
  similar loops, different behaviour, §6.7 "split by use"); both share F25.

## 7. Idioms

- **The width function is called with the record in `a0`** (category D):
  `func_80800144` calls the style's width without arguments. The port
  passes the record.
- **The width functions of `custom.c` and `custom_big.c` return their
  helper's result** without a `return` (K&R; assembly read for
  `sccustom_entrypoint_4` and `sccustom_big_entrypoint_3`): the port
  returns it.
- **`sccustom_entrypoint_4` calls `_scinfobar_entrypoint_19` without its
  argument** (the record stays in `a0`, category D).
- **ep3 is a K&R `int` without `return`**: no caller uses the value
  (4b-4's `func_800FA6B8`, F1, F14): `()`.
- **Item 99 and up** (C1, C6): `func_80800000` indexes the 99-row icon
  table without a check and ep24's icon draw checks `< 100`: item 99 or
  more reads beside the table. Panic "infobar item beyond the icon table"
  (glitch candidate: the items come from 4b-4's ROM counter entries, not
  known to reach 99). DEVIATIONS row.
- **`custom` ep2 sets the grey tint when value equals max** (inside a
  draw); kept: F18 takes `&mut Infobar`.
- **The air meter's blue colour is set for lit icons and not reset**
  (`func_800E24F8` only in the lit branch): the renderer keeps it; kept.
- **ep2 resets the tint every update**; the tint is set again by 4b-4
  (`highlight_slot`) or the draw: kept.
- The pulse: `(frames << 5) & 0x1FF`, folded at 0x100, halved, plus 0x7F.

## 8. Names                            (ids N…)

- N1 "infobar" (the box), "slide length" (C: frames; it is the pixels
  the box slides, the width of the text), "swap" (the cross-fade to
  another item; C: pending), "tint", "side".
- N2 4b-4 calls the infobar's item a slot's "style" and the infobar's
  style its "variant": Q-4dL4-11.

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); the gap was
Q-4dL4-27 (in `option_menu.md`), built by the runner step I20 (P1-01,
2026-11-18).

- Model: T1 field by field as a `[[layout]]` (no pointer fields);
  `swap_after` as 0/0x65/0x67; `icon` as the animator byte. ep0 and ep1
  are compared under `[heap]` (§2 C1).
- Stubs (other groups, world methods on the Rust side): animator
  (`func_800E8B74` returns the id: `value = "random"`, one per case),
  sprites, text style, glyphs, `func_800D8FF8`, `func_8001211C`,
  `func_800CF6B0`/`_800CF6D0`, `func_800E6DB4`, `func_800DB8BC`.
- Calls into another overlay, made directly by the port, run for real
  (the callee overlays named in `overlays`, I20, Q-4dL4-27):
  - the style table's entries (`_sccustom_entrypoint_*`,
    `_sccustom_big_*`, `_sccustom_banjo_*`, `_chhoneyb_entrypoint_2`),
    called through the table in the overlay's data. The runner has the
    data at its link address, and a call through it reaches the symbol;
    the port uses the `InfobarStyle` match;
  - the dialog pictures (`_fxdialog_*`, U4);
  - the styles' calls back into `scinfobar`.
- `func_800E73D4` (clear), `func_800E6A58` (append a byte) and
  `func_800E7188` (length) are resident, and the port replaces them with
  std (`Vec<u8>`, function index). They are listed in `allow`: they run
  for real in the original and are no stubs, so their calls are not
  compared. What they write into the TU's bss text buffers (T6) is
  compared as `[[state]]` blocks, by symbol.
- Bands: the slide against 1.0 and 0.0; the text's fade at
  `24 × scale + 4` (+8 big); the icon fade at `40 × scale`.
- ROM content: T7.

## 10. Considered and rejected

- 4b-4's form `UiWorld::new_infobar(…) -> Option<Box<Infobar>>` and the
  `&mut self` methods for every entry: ep0 never fails (`Box`), and the
  setters touch only the record (methods, no world). Q-4dL4-11.
- A trait object per style: a closed set of nine (enum and match).
- Keeping the static buffers: no state survives a draw (T6 locals).

## 11. Open questions                  (ids Q…)

- **Q-4dL4-11 (demand on 4b-4, `UiWorld` and `CounterSlot`).** Replace the
  infobar methods of 4b-4's `UiWorld` by L4's items: `new_infobar(world,
  item, side, style) -> Box<Infobar>`, `free_infobar`, `update_infobar`,
  `show_infobar` (free); `set_style(tables, …)`, `set_value`, `set_max`,
  `set_extra`, `set_tint`, `swap_item`, `is_hidden`, `is_shown`,
  `is_opening` and the field `item` (methods). Rename 4b-4's slot fields:
  `CounterSlot::style` → `item`, `variant` → `style`, `layout` → `side`
  (or keep 4b-4's names and say so in the docs). Options: (a) so; (b)
  4b-4's world methods. Recommended (a).
  **Answered (2026-11-18, P2-54):** (a): the infobar items are L4's record methods; 4b-4 applies it.
- **Q-4dL4-12 (withdrawn: settled by the function index).** The string
  helpers `func_800E73D4`, `func_800E6A58`, `func_800E7188` are mapped to
  `none::replaced_by_std` (4c's `fnindex.tsv`); L4 uses `Vec<u8>`
  operations. Nothing to decide.
  **Settled (2026-11-18, P3-01):** settled by the function index (`none::replaced_by_std`); nothing to decide.
- **Q-4dL4-13 (4b-4, `func_800FA708` and `func_800FA6B8`).** With no
  infobar in the slot, 4b-4's C calls ep16 and ep3/ep8 through a null
  record. Not L4's code; noted for 4b-4's DEVIATIONS (read through null:
  panic). Recommended: 4b-4 checks it in its plan.
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: a DEVIATIONS check of the two null-record calls.

## 12. Checks

- [x] C read in full; 58 functions once each in §5.
- [x] Assembly: the K&R returns and the register arguments (§7).
- [x] Tables: T7 ROM; style pointers as an enum.
- [x] Closed sets T2 to T4; O4 for `swap_after`, `next_item`, `icon`; O5
      with sources.
- [x] No `&mut` output; texts returned.
- [x] Grep: `frame_animator`, `renderer`, `TextStyle`, `bitmap_font`,
      `append_int`, `append_clock_time`, `aged::get`; 4b-4's `Infobar`
      stand-in and methods; 4d F6's dialog pictures.
- [x] No values of the tables.
- Not checked: which HUD items reach styles 2, 3 and 7 (data-driven; no
  effect on the plan).
