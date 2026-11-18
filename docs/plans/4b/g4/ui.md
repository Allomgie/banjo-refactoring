# Plan: `bt_game::subsystems::ui` (from `core2/1E7AB30.c`, `core2/1E99980.c` (the pause part), `core2/1EABAC0.c`, `core2/1ED3900.c`; decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The root of the HUD: the health display (when the health counter of the
main player's transformation shows, hides and changes style), the
pause layer (the pause menu's record, the paused frame's picture, the
Start test), the counters (91 items, each with a value rolling to its
target, shown in one of 48 places on the screen) and the places
themselves (each slides in and out on an easing table and holds an
infobar, the leaf's box).

The shape: one state `Hud` with four parts (`health`, the pause fields,
`counters`, `slots`) and the ROM tables; methods where only one part is
touched; free functions where a leaf (the infobar, the pause menu) or
another module is called. The leaves `ui::infobar` and
`ui::pause_menu` (4d L4) are reached through `UiWorld` (R-leaf) where
they need the world, and the infobar's record entry points are L4's
`Infobar` methods (P2-54); their records are owned here (R-object).

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800A1240`, `A1294` (internal) | r/w health bytes 4, 6, 7, 9 | `A1240`: the style of the transformation, then `set_counter_style` of 0xCF, 0xCD. `A1294`: refresh pending, multiplayer, flag 0x6B6, cheat 9, a change pending, in this order (each only when the one before passes); the main transformation, its maximum; 0: nothing; else its health and `show_counter` (at once) or `set_counter` | none | the transformation's low byte (byte 6) | none | at once 0 and 1; each condition failing alone; maximum 0 | – | – |
| C2 | `A1364` (2: `gc/game`, `core1/crc`), `A13A0` (1: `gc/level`), `A13B0` (1: `gc/sectionDll`) | w bytes 0 to 5 | `A1364`: bytes 1, 0, the health's init, `A1240` with the starting transformation. `A13B0`: the section flag 0x1000 of the current map [D] → byte 2; byte 1; the swap test → bytes 1, 3; the duo test → byte 1; byte 4; the flag of `map` → byte 5 | none | the section test is 0/1 (checked) | none | each test 0 and 1 | – | – |
| C3 | `A1450` (1: the world's frame) | r/w bytes 0 to 8 | refill (byte 3); level entered (byte 0: the player present and not hidden on entry → byte 1); refresh (byte 4); show after the transition, else health 1 or 2; a change (byte 7): `A1624(0)`, `hold_timer(1)`, `show_air_meter(false)`, `counter_visible(0xCF)` then (only if false) `(0xCD)`, unless byte 8 is 0x11: `hide_counter(0xC9)`, `counter_visible(0xC9)`; none visible: byte 7 cleared, 1: `A1240(byte 8)`, `A1294(1)`, byte 8 cleared, else byte 6 cleared; last: present, wanted and no hold: `A1294(0)` | none | byte 7 as `TransformationChange` (O2) | none | each byte 0 and 1; health 0, 1, 2, 3; byte 8 0x11 and not; change 1 and 2 | the stubs' results per call | – |
| C4 | `A1624` (1), `A1658` (3), `A1694` (1: `ba/duo`), `A16A4` (1), `A16B0` (none), `A16BC` (7) | r/w bytes 5 to 9 | `A1624`: `A1294(0)` or `hide_counter(0xCF)`. `A1658`: stores 1 and the low byte when the transformation differs from the shown one, or a pending one differs | none | `A1658`'s argument compared whole (above 0xFF always differs) | `hold`: `u8` both ways | 0x11, 0xFF, 0x100; hold 0 and 0xFF | – | `A1624`, `A1694`: no `return` (no caller reads) |
| C5 | `C08F8`, `C0920`, `C0948` (1 each: the game loop) | r/w `pause_menu`; r `pausing_player` | the leaf's new, free (then `None`), run (0 without a menu) | none | the run's result raw | none | menu present and not | the menu as an object (R-object) | – |
| C6 | `C0984` (1: the game loop), `C0A2C` (1: `gc/sectionDll`), `C0F8C`, `C0FD8`, `C1044` (internal) | r/w `world_drawn`, `pause_release_countdown` | not paused: `C1044` if the world was not drawn, then drawn. Paused, sub-mode 0: drawn → `release_deferred_assets`, `C0F8C`, not drawn; else `C0FD8`; the leaf's draw if a menu. `C0F8C`: draw off, countdown 2, the spare image, the frame image, copy. `C0FD8`: countdown 0 → the two releases (2), else count down; the frame image, the spare image, copy | none | `world_drawn` raw (O1: ROM's first value) | the countdown below 0 (never: stops at 0) | game mode 4 and not; sub-mode 0 and not; drawn 0 and 1; countdown 0, 1, 2 | the frame images as words | `C0A2C` empty |
| C7 | `C0A34` (1: the game loop), `C0BB4` (none) | w `pausing_player` | the level, the transition finished, the transition covering, the dialog active (each only after the one before); multiplayer?; single: the main player, present, not in a cutscene; can interact, pad 0's Start hold → slot 0 stored [G]; multi (only if allowed): the count, flags 0x6B6, 0x6E3, per slot the pad, then (if the flags do not allow) present, can interact | none | the pad's result compared with 1 | none | each test alone; 1 to 4 players; the flags' four combinations | – | – |
| C8 | `D27A4`, `D28E8` (1 each: `gc/newpause`), `D27C8` (1), `D2398`, `D23E8`, `D2820` (internal), `D27F4` (2), `D284C` (4 + internal), `D28A0` (5) | r the entry, `slot_items` | the slot of the item in its group, then the slot's query (`FA8E8 == 1`, `FA874 == 1`, `FA818 == 1`) or `FAA74` | none | the queries' -1, 0, 1 compared with 1 | none | items 0xC0, 0x11A; slot found and not | – | [D] `D27C8`, `D27F4`, `D2820`, `D28A0`: the entry looked up without an argument, the item passes in the register; the first three return no value (their callee's passes through) |
| C9 | `D2498` (32), `D24E8` (14), `D2748` (4), `D2770` (9) | w target, extra, displayed, style | `D2498`: target and extra as halfwords, displayed from the whole value, `D22E0`. `D24E8`: unused (target below 0): `D2498` [D: no `return`]; else target, extra, `D22E0`, not shown: displayed = target. `D2770`: displayed, then target | none | target -1 = unused (O4 not: stored raw, read by callers through the style) | target and extra in 16 bits (`D2498`: a value from 0x8000 makes the entry unused) | value 0, 0x7FFF, 0x8000, 0x10000; unused and used | – | `D2748` no `return` |
| C10 | `D2438` (1: `gc/game`) | w every target -1, extra 0, displayed 0.0; every slot item -1 | – | none | – | none | – | – | group, style, variant stay |
| C11 | `D21D0`, `D21F0`, `D225C`, `D22C8` (internal) | r the groups' lists, `slot_items` | – | an item outside 0xC0..0x11A or a group outside the list: panic (DEVIATIONS); `D22C8` on an empty group reads the next list's byte: panic | -1 for none (O4) | none | first, last, outside | the groups' lists as `rom` | `D225C`'s dead load (Q-4b4-9) |
| C12 | `D22E0` (internal), `D2574` (2: the world's frame, `gc/newpause`) | r/w `slot_items`, displayed | `D22E0`: its slot, a free one, the group's first; `FA708(truncate(displayed), slot, style, variant)`; shown: `FA9B4(slot, extra)`, the slot's item. `D2574`: the frame time; per item: its slot; `FA8E8 != 1` → the slot freed; `FA874`: rolls, `D22E0` | the float-to-`int` of displayed (R-4.5b) | style compared as a signed byte in the slot (C17) | none | displayed above and below target, equal after truncation; frame time 0 and large | – | – |
| C13 | `FA010` (1: `gs/worldDll`) | w every slot's wanted, phase, hidden, variant, direction, position; `draw_enabled` | – | the float-to-`s16` of the positions (R-4.5b) | – | position in 16 bits | the four sides | the easing as `rom` | step, timer, style, box stay |
| C14 | `FA130`, `FA240` (internal), `FA2C0` (1: the world's frame) | r/w phase, step, position, timer, wanted, the box | `FA130` (only on a change): 1: new box if none; 2: snap to rest, show the box unless hidden; 3: hide the box; 0: free. `FA2C0`: the frame time; per slot wanted and settled in: timer down, below 0 → 0 and `FA240(0)`; per slot: the box's update, then by phase: 1 steps in (step as unsigned below 10), at 10 phase 2; 2: box settled and not hidden → show; 3: box settled → step out, at 0 phase 0 | phases 2, 3 with no box (the leaf's `new` gave none): the leaf's call on null: panic (DEVIATIONS) | `wanted` raw (O1: the argument stored) | position in 16 bits; step in 8 bits | each phase; step 0, 9, 10, negative; timer 0.0, just above | the box as an object | – |
| C15 | `FA508` (1: the game loop), `FA660` (1: `gs/worldDll`), `FA9A8` (none) | r `draw_enabled`, the boxes; w the boxes | `FA508`: drawing on: special sequence, then (only if not) in a cutscene; each slot with a box, all or only 10, 11, 45: the leaf's draw at the position. `FA660`: each box freed | none | – | none | each restriction; slots 10, 11, 45 and others | – | `FA9A8` no `return` |
| C16 | `FA708` (1: `gc/newpause`; internal), `FAAB4` (1), `FA9B4` (1), `FA9F4` (2: `ch/honey`, `ch/honeyb`), `FAA34` (1), `FA6B8`, `FAA74` (internal) | r/w style, hidden, variant, timer; the box | `FA708`: another style or variant: a busy box or one refusing the style → `false`; stores, `FA240(1)`, timer 2.0, the box's style differs and open → hide; `FA6B8` (variant, value); `true`. `FAAB4`: no box → `false`; style, `FA240(1)`, the box refuses → `false`; timer, hide, hidden → `true`. The setters: nothing without a box | `FA708`, `FA6B8` with no box after `FA240`: the original calls through a null record: panics "slot shown without a box", "slot value without a box" (DEVIATIONS rows, glitch candidates; P4-07: Q-4dL4-13) | variant compared whole | none | style same and not; box busy, refusing; no box | – | – |
| C17 | `FA818`, `FA8E8`, `FA934` (1 each: `gc/newpause`), `FA874` (internal) | r phase, style, the box | no box or another style: `false` / `None`; else `FA818`: `FA240(0)`; `FA874`: phase 2 and the box open; `FA8E8`: phase not 0; `FA934`: phase 2 and the box settled | none | the slot's style read as a signed byte against the whole argument (a style from 0x80 never matches) | none | style 0x7F, 0x80; each phase | – | – |

Exceptions to O6, O7: none (every function stores its fields before
the next call, in the original's order).

Dropped: `func_800C08C0`, `func_800FA608` (the defrag, D-20).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127090` (10 bytes; aliases `D_80127094`, `D_80127097`, `D_80127099`, O8) | game state | `Hud::health: HealthDisplay` (T11) |
| `D_80128AF0`, `D_80128AF4`, `D_8011A7D0`, `D_80128B00` | game state | `pause_menu` (R-object), `pausing_player`, `world_drawn`, `pause_release_countdown` |
| `D_8011AFB0` (91 × 12 bytes), `D_8012B2C0` (48 halfwords) | game state with ROM first values | `Counters` (T13, T14) |
| `D_80123880` (48 × 28 bytes; aliases `D_80123898`, `D_80123998`, `D_801239B4`, `D_80123D6C`), `D_801357B0` | game state with ROM first values | `CounterSlots` (T16, T17); the aliases are field `infobar` and the indices 10, 11, 45 |
| `D_8011B45C` / `D_8011B460` (the groups' lists), `D_80123DC0` (`s8[10]`) | initialised data | `HudTables` (T15, ROM; R-1.10) |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/ui.rs`):

```rust
//! Unit 2: `bt_game::subsystems::ui` (plan `ui.md`; from `core2/1E7AB30.c`,
//! `core2/1E99980.c` (the pause part), `core2/1EABAC0.c`, `core2/1ED3900.c`).
//! Declarations only.
#![allow(dead_code, unused_variables)]

use crate::progress::{GameFlag, ProgressWorld};
use crate::standins::*;

// =============================================================== T: types

/// T30 [fixed 4b T30; O5 narrowed: 0xC0..0x11B, Q-4b4-7]. An item the counters
/// show (entry `item - 0xC0` of the counter table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HudItem(pub u32);

impl HudItem {
    /// N10 [fixed]. The first item of the table (code: the TU's offset).
    pub const FIRST: Self = Self(0xC0);
    /// N11 [fixed]. The table's length (code: the loops' bound 91).
    pub const COUNT: usize = 91;
    /// N12 [preferred, Q-4b4-3]. The health counter (health and maximum of the
    /// main player's transformation, `func_800A1294`).
    pub const HEALTH: Self = Self(0xCF);
    /// N13 [preferred, Q-4b4-3]. The second health counter (its style is set
    /// with the first, `func_800A1240`).
    pub const HEALTH_SECOND: Self = Self(0xCD);
    /// N14 [preferred, Q-4b4-3]. The counter hidden on a change of
    /// transformation unless the new one is 0x11 (`func_800A1450`).
    pub const TRANSFORMATION_COUNTER: Self = Self(0xC9);
}

/// T10 [fixed 4b S12; fields preferred]. The state of `subsystems::ui`.
#[derive(Clone, Debug, PartialEq)]
pub struct Hud {
    /// `D_80127090` (bytes 0 to 9).
    pub health: HealthDisplay,
    /// `D_80128AF0` [O4: tested against 0 once per user; P2-54]: the pause
    /// menu, 4d L4's record (R-object), made by L4's `new_pause_menu` and
    /// freed by its `free_pause_menu` (which address this field).
    #[doc(alias = "func_800C08C0")] // dropped (D-20): the defrag of this record
    pub pause_menu: Option<Box<PauseMenu>>,
    /// `D_80128AF4`: the player who paused (`func_800C0A34` stores, `func_800C0BB4` reads).
    pub pausing_player: PlayerSlot,
    /// `D_8011A7D0` [O1: its first value is ROM content]: the world was drawn
    /// in the last frame (`func_800C0984`).
    pub world_drawn: u8,
    /// `D_80128B00`: frames until the paused game releases its assets.
    pub pause_release_countdown: i32,
    /// `D_8011AFB0`, `D_8012B2C0`: the counters.
    pub counters: Counters,
    /// `D_80123880`, `D_801357B0`: the counters' places on the screen.
    pub slots: CounterSlots,
    /// The ROM tables of the TU parts (T15).
    pub tables: HudTables,
    /// NEW [P2-54: Q-4dL4-14; R-leaf]: the dialog pictures' record, 4d L4's
    /// `DialogPictures` (`screen_text` T3).
    pub dialog_pictures: DialogPictures,
}

/// T11 [preferred]. The health display (`D_80127090`, ten bytes, by index).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealthDisplay {
    /// Byte 0 [O1]: a level was entered (`func_800A13A0`); handled next frame.
    pub level_entered: u8,
    /// Byte 1 [O1]: show once the screen transition has ended.
    pub show_after_transition: u8,
    /// Byte 2 [O1]: the map hides the display on entry (its record's flag 0x1000).
    pub hidden_on_entry: u8,
    /// Byte 3 [O1]: refill the health on the next frame (a party swap on entry).
    pub refill_pending: u8,
    /// Byte 4 (`D_80127094`) [O1]: re-read the transformation next frame.
    pub refresh_pending: u8,
    /// Byte 5 [wraps: `u8` counter, `func_800A16BC`]: the map's or callers'
    /// hold on the automatic display (0 lets it show).
    pub hold: u8,
    /// Byte 6: the transformation shown (its low byte).
    pub transformation: u8,
    /// Byte 7 (`D_80127097`) [O2]: a pending change of transformation.
    pub change: TransformationChange,
    /// Byte 8: the transformation to change to.
    pub next_transformation: u8,
    /// Byte 9 (`D_80127099`): the counters' style of the transformation.
    pub style: u8,
}

/// T12 [preferred; O2: newtype, a byte the callers read back raw (`func_800A16A4`)].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TransformationChange(pub u8);
impl TransformationChange {
    pub const NONE: Self = Self(0);
    /// Show the new transformation's health when the old counters are gone.
    pub const SWITCH: Self = Self(1);
    /// Only hide (`func_800A1694`, the duo's swap).
    pub const HIDE: Self = Self(2);
}

/// T13 [preferred]. The counters (`D_8011AFB0[91]`, `D_8012B2C0[48]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Counters {
    /// `D_8011AFB0`, 12 bytes each, by `item - 0xC0`; initial values from the
    /// ROM (T15), changed at run time.
    pub entries: [CounterEntry; HudItem::COUNT],
    /// `D_8012B2C0`: the item each slot shows [O4: -1 is the one "free" value].
    pub slot_items: [Option<HudItem>; CounterSlots::COUNT],
}

/// T14 [preferred]. One counter (`D_8011AFB0` entry).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CounterEntry {
    /// +0: the group of slots it may take.
    pub group: u8,
    /// +1: its style (the infobar's sub-type; L4's `InfobarItem`).
    pub style: u8,
    /// +2: its variant (passed to the infobar on creation; L4's `InfobarStyle`).
    pub variant: u8,
    /// +3: a byte of the ROM's initial data no function reads; it travels
    /// with nothing (dropped: the table is not moved) [O10].
    /// +4 [O4: below 0 is "unused", `func_800D24E8`]: the value it rolls to.
    pub target: i16,
    /// +6: the second number (a maximum, passed to the infobar).
    pub extra: i16,
    /// +8: the value on the screen, rolling towards `target`.
    pub displayed: f32,
}

/// T16 [preferred]. The 48 places of counters (`D_80123880`, 28 bytes each).
#[derive(Clone, Debug, PartialEq)]
#[doc(alias = "func_800FA608")] // dropped (D-20): the defrag of this record
pub struct CounterSlots {
    pub slots: [CounterSlot; CounterSlots::COUNT],
    /// `D_801357B0` [O1: `func_800FA9A8` stores its argument]: whether the
    /// counters are drawn.
    pub draw_enabled: i32,
}
impl CounterSlots {
    /// [fixed R-4.11] The places (code: the loops' bound).
    pub const COUNT: usize = 48;
    /// [fixed] The places drawn also in a cutscene or a special sequence
    /// (`D_80123998`, `D_801239B4`, `D_80123D6C`: elements 10, 11, 45).
    pub const ALWAYS_DRAWN: [usize; 3] = [10, 11, 45];
}

/// T17 [preferred]. One place (`D_80123880` element).
#[derive(Clone, Debug, PartialEq)]
pub struct CounterSlot {
    /// +0, +2: where it rests (ROM's initial data).
    pub rest_x: i16,
    pub rest_y: i16,
    /// +4: the side it slides in from (ROM; odd: vertical).
    pub side: u8,
    /// +5: the layout the infobar is made with (ROM): L4's `Infobar::side`;
    /// named `layout` here because the slot's own `side` (+4) is the slide's.
    pub layout: u8,
    /// +6, +8: where it is.
    pub x: i16,
    pub y: i16,
    /// +0xA, +0xB: the step's direction.
    pub dx: i8,
    pub dy: i8,
    /// +0xC [O2]: the slide's phase.
    pub phase: SlidePhase,
    /// +0xD: the slide's step, 0..=10 (the easing table's index).
    pub step: i8,
    /// +0xE: the style it shows (L4's `InfobarItem`; the slot keeps its names).
    pub style: i8,
    /// +0x10 [O1: `func_800FA240` stores its argument]: shown is wanted.
    pub wanted: u8,
    /// +0x11 [O1]: shown without its box (`func_800FAAB4`).
    pub hidden: u8,
    /// +0x12: the variant it shows (L4's `InfobarStyle`).
    pub variant: u8,
    /// +0x14: the seconds until it slides out (below 0: never).
    pub timer: f32,
    /// +0x18 [O4: tested against 0]: its box, 4d L4's record (R-object).
    pub infobar: Option<Box<Infobar>>,
}

/// T18 [preferred; O2 enum: every writer stores one of the four, the
/// `switch` of `func_800FA2C0` has no default].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SlidePhase {
    #[default]
    Hidden = 0,
    SlidingIn = 1,
    Shown = 2,
    SlidingOut = 3,
}

/// T15 [fixed R-1.10]. The TU parts' initialised data, read from the ROM by
/// `bt_game`'s loader: the counters' and slots' first values, the groups'
/// slot lists (`D_8011B45C`), the easing (`D_80123DC0`).
#[derive(Clone, Debug, PartialEq)]
pub struct HudTables {
    pub groups: Vec<CounterGroup>,
    pub easing: [i8; 10],
}
/// T19 [preferred]. A group of slots a counter may take, in the order tried.
#[derive(Clone, Debug, PartialEq)]
pub struct CounterGroup {
    pub slots: Vec<u8>,
}

/// The state trait [fixed 4b F12].
pub trait UiState {
    fn hud(&self) -> &Hud;
    fn hud_mut(&mut self) -> &mut Hud;
}

// =============================================================== F: the service trait

/// F40 [fixed 4b F32 for the first seven; 4d F6; NEW by R-up after them]. Up-calls
/// into `subsystems::ui` and its leaves.
pub trait UiWorld: Sized {
    /// `func_800A1450` [fixed 4b].
    fn update_health_display(&mut self);
    /// `func_800D2574`, `func_800FA2C0` [fixed 4b].
    fn update_counters(&mut self);
    fn update_counter_slots(&mut self);
    /// `func_800D2498` [fixed 4b].
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_800D284C` [fixed 4b F32, renamed by P2-28 (Q-4b4-8): it slides the
    /// counter out].
    fn hide_counter(&mut self, item: HudItem) -> bool;
    /// `_gcintrotext_entrypoint_1`, `_chintrotext_entrypoint_2` [fixed 4b].
    fn intro_text_seen(&mut self) -> bool;
    fn spawn_intro_text(&mut self, always: bool) -> bool;
    // -- NEW: the root's other functions with a caller outside the unit
    /// `func_800A1364`, `func_800A13A0`, `func_800A13B0`, `func_800A1624`,
    /// `func_800A1658`, `func_800A1694`, `func_800A16A4`, `func_800A16BC`.
    fn reset_health_display(&mut self);
    fn note_level_entered(&mut self);
    fn prepare_health_display(&mut self, map: MapId);
    fn set_health_display(&mut self, show: i32);
    fn request_transformation_change(&mut self, transformation: u32);
    fn request_health_hide(&mut self);
    fn transformation_change(&mut self) -> TransformationChange;
    fn hold_health_display(&mut self, hold: bool);
    /// `func_800C08F8`, `func_800C0920`, `func_800C0948`, `func_800C0984`,
    /// `func_800C0A2C`, `func_800C0A34`.
    fn open_pause_menu(&mut self);
    fn close_pause_menu(&mut self);
    fn update_pause_menu(&mut self) -> i32;
    fn draw_pause_layer(&mut self, gfx: &mut DisplayList);
    fn reset_pause_layer(&mut self);
    fn pause_pressed(&mut self) -> bool;
    /// `func_800D2438`, `func_800D24E8`, `func_800D2748`, `func_800D2770`,
    /// `func_800D27A4`, `func_800D27C8`, `func_800D27F4`, `func_800D28A0`,
    /// `func_800D28E8`.
    fn reset_counters(&mut self);
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool;
    fn set_counter_style(&mut self, item: HudItem, style: u8);
    fn set_counter_now(&mut self, item: HudItem, value: i32);
    fn counter_style(&mut self, item: HudItem) -> u8;
    fn counter_slot(&mut self, item: HudItem) -> Option<usize>;
    fn counter_settled(&mut self, item: HudItem) -> bool;
    fn flash_counter(&mut self, item: HudItem) -> bool;
    fn counter_variant(&mut self, item: HudItem) -> u8;
    /// `func_800FA010`, `func_800FA508`, `func_800FA660`, `func_800FA708`,
    /// `func_800FA818`, `func_800FA8E8`, `func_800FA934`, `func_800FA9B4`,
    /// `func_800FA9F4`, `func_800FAA34`, `func_800FAAB4`.
    fn reset_counter_slots(&mut self);
    fn draw_counter_slots(&mut self, gfx: &mut DisplayList);
    fn free_counter_slots(&mut self);
    fn show_in_slot(&mut self, value: u32, slot: usize, style: i32, variant: u32) -> bool;
    fn slide_out_slot(&mut self, slot: usize, style: i32) -> bool;
    fn slot_state(&mut self, slot: usize, style: i32) -> Option<bool>;
    fn slot_settled(&mut self, slot: usize, style: i32) -> Option<bool>;
    fn set_slot_extra(&mut self, slot: usize, extra: i32);
    fn set_slot_option(&mut self, slot: usize, value: i32);
    /// `func_800FAA34`: highlight mode 1.
    fn highlight_slot(&mut self, slot: usize);
    fn restyle_slot(&mut self, slot: usize, style: i32) -> bool;
    // -- NEW: the root's calls into its leaves (R-leaf; L4's names and forms, P2-54)
    /// `_gcnewpause_entrypoint_0` .. `_3` (L4 `ui::pause_menu` F1 to F4;
    /// Q-4dL4-9): `new` never fails; the other three address `Hud::pause_menu`;
    /// the run answers `true` on the exit (the root's `update_pause_menu` hands
    /// it on as 0 or 1).
    fn new_pause_menu(&mut self, player: PlayerSlot) -> Box<PauseMenu>;
    fn free_pause_menu(&mut self);
    fn run_pause_menu(&mut self) -> bool;
    fn draw_pause_menu(&mut self, gfx: &mut DisplayList);
    /// L4 `ui::infobar`'s free functions (P2-54: Q-4dL4-11): `_scinfobar_entrypoint_0`
    /// (F1: the slot's style as the item, its layout as the side, its variant
    /// as the style), `_1` (F2), `_2` (F3), `_6` (F6), `_24` (F16). The record's
    /// entry points are `Infobar`'s methods (F4, F5, F7, F10, F11): `_3`
    /// `set_style`, `_4` `set_extra` (`func_800FA9F4`), `_5` `set_tint`, `_7`
    /// `swap_item`, `_8` `set_value`, `_9` `set_max` (`func_800FA9B4`), `_16`
    /// the field `item`, `_21` `is_hidden`, `_22` `is_shown`, `_23` `is_opening`.
    fn new_infobar(&mut self, item: InfobarItem, side: u8, style: InfobarStyle) -> Box<Infobar>;
    fn free_infobar(&mut self, infobar: Box<Infobar>);
    fn update_infobar(&mut self, infobar: &mut Infobar);
    fn show_infobar(&mut self, infobar: &mut Infobar, shown: bool);
    fn draw_infobar(&mut self, gfx: &mut DisplayList, infobar: &mut Infobar, x: i16, y: i16);
}

/// What the pause layer draws with (the platform's frame images; NEW, 4b-4).
pub trait FrameImageWorld {
    /// `func_80014F00`, `func_8001A0A8`.
    fn frame_buffer_image(&mut self) -> u32;
    fn spare_frame_image(&mut self) -> u32;
    /// `func_800C0BC0` (`bt_render::gfx::frame_copy::copy_frame_image`, ported).
    fn copy_frame_image(&mut self, gfx: &mut DisplayList, destination: u32, source: u32);
}

/// The pads (`bt_input::controller`; NEW, 4b-4).
pub trait InputWorld {
    /// `func_80015FA0`.
    fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32;
}

// =============================================================== F: health display (1E7AB30)

/// F41 [fixed]. `func_800A1240`: stores the style of `transformation` and the
/// transformation's low byte; gives both health counters the style.
#[doc(alias = "func_800A1240")]
pub fn set_health_transformation<W: UiState + PlayerWorld>(world: &mut W, transformation: TransformationId) { todo!() }
/// F42 [fixed; callers F46, F47 only]. `func_800A1294`: shows the health counter (now, or rolling)
/// unless refreshing, in multiplayer, suppressed by flag 0x6B6 or cheat 9, a
/// change pending, or the maximum is 0.
#[doc(alias = "func_800A1294")]
pub fn show_health_display<W: UiState + PlayerWorld + SessionWorld + ProgressWorld + CheatQuery>(world: &mut W, at_once: bool) { todo!() }
/// F43 [fixed]. `func_800A1364`: clears bytes 0 and 1, the health's init,
/// then F41 with the starting transformation.
#[doc(alias = "func_800A1364")]
pub fn reset_health_display<W: UiState + PlayerWorld>(world: &mut W) { todo!() }
/// F45 [fixed; D: `func_800A13B0`'s first map lookup takes the register's
/// value, the argument; the porter confirms from the assembly]. Bytes 1..=5 for a new map.
#[doc(alias = "func_800A13B0")]
pub fn prepare_health_display<W: UiState + PlayerWorld + ManagerWorld>(world: &mut W, map: MapId) { todo!() }
/// F46 [fixed]. `func_800A1450`: the frame of the display (see §7 of the plan).
#[doc(alias = "func_800A1450")]
pub fn update_health_display<W: UiState + PlayerWorld + ProgressWorld + ScreenEffectWorld + TimerWorld + CheatQuery + SessionWorld>(world: &mut W) { todo!() }
/// F47 [fixed; O13 none: K&R without `return`, no caller reads it]. `func_800A1624`:
/// shows (non-zero) or slides out the health counter.
#[doc(alias = "func_800A1624")]
pub fn set_health_display<W: UiState + PlayerWorld + ProgressWorld + SessionWorld + CheatQuery>(world: &mut W, show: i32) { todo!() }

/// The cheat query of the health display (`func_800D3E40`, `CheatWorld::cheat_active`).
pub use crate::cheats::CheatWorld as CheatQuery;

impl HealthDisplay {
    /// F44 [fixed]. `func_800A13A0`.
    #[doc(alias = "func_800A13A0")]
    pub fn note_level_entered(&mut self) { todo!() }
    /// F48 [fixed]. `func_800A1658`: asks for a change unless it is the shown one
    /// and no other is pending.
    #[doc(alias = "func_800A1658")]
    pub fn request_change(&mut self, transformation: u32) { todo!() }
    /// F49 [fixed; no `return`: none read]. `func_800A1694`.
    #[doc(alias = "func_800A1694")]
    pub fn request_hide(&mut self) { todo!() }
    /// F50 [fixed]. `func_800A16A4`, `func_800A16B0`: byte 7, byte 9.
    #[doc(alias = "func_800A16A4")]
    #[doc(alias = "func_800A16B0")]
    pub fn change(&self) -> TransformationChange { todo!() }
    /// No caller in the game (decomp `dd255b2`).
    pub fn style(&self) -> u8 { todo!() }
    /// F51 [fixed, wraps]. `func_800A16BC`: `hold` plus or minus one, wrapping.
    #[doc(alias = "func_800A16BC")]
    pub fn hold(&mut self, on: bool) { todo!() }
}

// =============================================================== F: the pause layer (1E99980)

/// F52 [fixed]. `func_800C08F8`, `func_800C0920`, `func_800C0948`: make, free,
/// run the pause menu (run: 0 without one).
#[doc(alias = "func_800C08F8")]
pub fn open_pause_menu<W: UiState + UiWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800C0920")]
pub fn close_pause_menu<W: UiState + UiWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800C0948")]
pub fn update_pause_menu<W: UiState + UiWorld>(world: &mut W) -> i32 { todo!() }
/// F53 [fixed]. `func_800C0984`: the paused frame's picture: outside the pause
/// (game mode not 4) the world is drawn again; in the pause, only while the
/// sub-mode is 0: on the first frame `func_800D58CC` and the frame kept, on
/// the later ones the kept frame shown; then the menu if there is one.
#[doc(alias = "func_800C0984")]
pub fn draw_pause_layer<W: UiState + UiWorld + SessionWorld + ModelWorld + ManagerWorld + FrameImageWorld>(world: &mut W, gfx: &mut DisplayList) { todo!() }
/// F54 [fixed]. `func_800C0A2C`: empty; called at map load. Kept as an entry point.
#[doc(alias = "func_800C0A2C")]
pub fn reset_pause_layer() {}
/// F55 [fixed; G: in single player it tests the controlled player but reads
/// pad 0 and stores slot 0]. `func_800C0A34`: whether a player pressed Start
/// where pausing is allowed; stores that player.
#[doc(alias = "func_800C0A34")]
pub fn pause_pressed<W: UiState + LevelQuery + ScreenEffectWorld + DialogQuery + SessionWorld + PlayerWorld + CutsceneQuery + ProgressWorld + InputWorld>(world: &mut W) -> bool { todo!() }
/// F56 [fixed]. `func_800C0F8C`, `func_800C0FD8`, `func_800C1044` (helpers of F53):
/// keep the frame (draw off, countdown 2, copy screen to spare), show the kept
/// frame (release assets when the countdown is 0, else count down; copy spare
/// to screen), draw on.
#[doc(alias = "func_800C0F8C")]
pub fn keep_paused_frame<W: UiState + ManagerWorld + FrameImageWorld>(world: &mut W, gfx: &mut DisplayList) { todo!() }
#[doc(alias = "func_800C0FD8")]
pub fn show_paused_frame<W: UiState + ModelWorld + ManagerWorld + FrameImageWorld>(world: &mut W, gfx: &mut DisplayList) { todo!() }
#[doc(alias = "func_800C1044")]
pub fn resume_world_drawing<W: ManagerWorld>(world: &mut W) { todo!() }
impl Hud {
    /// F87 [fixed]. `func_800C0BB4`: the player F55 stored. No caller in the
    /// game (decomp `dd255b2`).
    #[doc(alias = "func_800C0BB4")]
    pub fn pausing_player(&self) -> PlayerSlot { todo!() }
}

pub use crate::cutscene::CutsceneWorld as CutsceneQuery;
pub use crate::dialog::DialogWorld as DialogQuery;
pub use crate::progress::LevelWorld as LevelQuery;

// =============================================================== F: counters (1EABAC0)

impl Counters {
    /// F57 [fixed; R-4.11: panics outside the table, C11]. `func_800D21D0`:
    /// the entry of an item.
    #[doc(alias = "func_800D21D0")]
    pub fn entry(&self, item: HudItem) -> &CounterEntry { todo!() }
    pub fn entry_mut(&mut self, item: HudItem) -> &mut CounterEntry { todo!() }
    /// F58 [fixed O4]. `func_800D21F0`: the slot of `group` that shows `item`.
    #[doc(alias = "func_800D21F0")]
    pub fn slot_of(&self, tables: &HudTables, item: HudItem, group: u8) -> Option<usize> { todo!() }
    /// F59 [fixed O4; the dead load through the unset local is not ported:
    /// Q-4b4-9]. `func_800D225C`: the group's first free slot.
    #[doc(alias = "func_800D225C")]
    pub fn free_slot(&self, tables: &HudTables, group: u8) -> Option<usize> { todo!() }
    /// F60 [fixed]. `func_800D22C8`: the group's first slot (an empty group is
    /// a read past its list: panics, C11).
    #[doc(alias = "func_800D22C8")]
    pub fn first_slot(tables: &HudTables, group: u8) -> usize { todo!() }
    /// F64 [fixed]. `func_800D2438`: every counter unused, every slot free.
    #[doc(alias = "func_800D2438")]
    pub fn reset(&mut self) { todo!() }
}

/// F61 [fixed C12]. `func_800D22E0`: shows an entry's counter in the slot that
/// shows its item, else a free one, else the group's first; `true` if shown.
#[doc(alias = "func_800D22E0")]
pub fn show_entry<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool { todo!() }
/// F62 [fixed; F71 merged: D: `func_800D2820`, `func_800D27F4` call
/// `func_800D21D0` without an argument and return no value, F62's result
/// passes through; the porter confirms from the assembly]. `func_800D2398`,
/// `func_800D23E8` with their wrappers `func_800D2820`, `func_800D27F4`: the
/// item's slot holds its style and its phase is not `Hidden` / it has settled
/// in. `counter_visible` has no caller outside the unit.
#[doc(alias = "func_800D2398")]
#[doc(alias = "func_800D2820")]
pub fn counter_visible<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool { todo!() }
#[doc(alias = "func_800D23E8")]
#[doc(alias = "func_800D27F4")]
pub fn counter_settled<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool { todo!() }
/// F63 [fixed; D: `func_800D21D0` called without an argument, the item passes
/// in the register]. `func_800D2498`: target and extra stored as halfwords
/// (wrap), the display from the whole value, then shown.
#[doc(alias = "func_800D2498")]
pub fn show_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem, value: u32, extra: u32) { todo!() }
/// F65 [fixed; D: the "unused" path returns no value, likely F61's result
/// passing through F63; the porter confirms from the assembly]. `func_800D24E8`:
/// unused entry: as F63; else stores target and extra, shows, and jumps the
/// display to the target when it could not show.
#[doc(alias = "func_800D24E8")]
pub fn set_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem, value: i32, extra: i32) -> bool { todo!() }
/// F66 [fixed C12]. `func_800D2574`: the frame: per item in order, a slot
/// that lost the counter is freed; a settled one rolls the display towards
/// the target (a step of at most 1.0, the speed's floor 8 per second; a
/// falling counter always at the floor) and shows it.
#[doc(alias = "func_800D2574")]
pub fn update_counters<W: UiState + UiWorld + EngineWorld>(world: &mut W) { todo!() }
impl Counters {
    /// F67 [fixed; no `return` read]. `func_800D2748`: the item's style.
    #[doc(alias = "func_800D2748")]
    pub fn set_style(&mut self, item: HudItem, style: u8) { todo!() }
    /// F68 [fixed]. `func_800D2770`: the display and the value at once.
    #[doc(alias = "func_800D2770")]
    pub fn set_now(&mut self, item: HudItem, value: i32) { todo!() }
    /// F69 [fixed]. `func_800D27A4`, `func_800D28E8`: style, variant.
    #[doc(alias = "func_800D27A4")]
    pub fn style(&self, item: HudItem) -> u8 { todo!() }
    #[doc(alias = "func_800D28E8")]
    pub fn variant(&self, item: HudItem) -> u8 { todo!() }
    /// F70 [fixed; D: no argument passed, no `return`; the porter confirms the
    /// result from the assembly]. `func_800D27C8`: the item's slot.
    #[doc(alias = "func_800D27C8")]
    pub fn slot(&self, tables: &HudTables, item: HudItem) -> Option<usize> { todo!() }
}
/// F72 [fixed].`func_800D284C`: slides the item's counter out; `true` if it did.
#[doc(alias = "func_800D284C")]
pub fn hide_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool { todo!() }
/// F73 [fixed; D as F70]. `func_800D28A0`: highlights the item's slot; `true` if it has one.
#[doc(alias = "func_800D28A0")]
pub fn flash_counter<W: UiState + UiWorld>(world: &mut W, item: HudItem) -> bool { todo!() }

// =============================================================== F: slots (1ED3900)

/// F74 [fixed C13]. `func_800FA010`: every slot not wanted, in phase `Hidden`,
/// `hidden` and `variant` cleared, its direction from its side, one full slide
/// away from its rest (the easing's sum, truncated); drawing on. Step, timer,
/// style and box stay.
#[doc(alias = "func_800FA010")]
pub fn reset_counter_slots<W: UiState>(world: &mut W) { todo!() }
/// F75 [fixed]. `func_800FA130`: moves a slot to a phase and makes, shows,
/// hides or frees its box (phases 2 and 3 call the box untested: no box
/// panics, C14).
#[doc(alias = "func_800FA130")]
pub fn set_slot_phase<W: UiState + UiWorld>(world: &mut W, slot: usize, phase: SlidePhase) { todo!() }
/// F76 [fixed O1]. `func_800FA240`: asks to slide in (`true`) or out.
#[doc(alias = "func_800FA240")]
pub fn want_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, shown: u8) { todo!() }
/// F77 [fixed]. `func_800FA2C0`: the frame: timers, then the slides.
#[doc(alias = "func_800FA2C0")]
pub fn update_counter_slots<W: UiState + UiWorld + EngineWorld>(world: &mut W) { todo!() }
/// F78 [fixed]. `func_800FA508`: draws the slots with a box (only 10, 11, 45
/// in a special sequence or a cutscene).
#[doc(alias = "func_800FA508")]
pub fn draw_counter_slots<W: UiState + UiWorld + SessionWorld + CutsceneQuery>(world: &mut W, gfx: &mut DisplayList) { todo!() }
/// F79 [fixed]. `func_800FA660`: frees every box.
#[doc(alias = "func_800FA660")]
pub fn free_counter_slots<W: UiState + UiWorld>(world: &mut W) { todo!() }
/// F80 [fixed]. `func_800FA6B8`: the box's variant and value (`Infobar::set_style`,
/// `set_value`). Without a box the original calls through a null record:
/// panic "slot value without a box" (DEVIATIONS row, glitch candidate;
/// P4-07: Q-4dL4-13).
#[doc(alias = "func_800FA6B8")]
pub fn set_slot_value<W: UiState + UiWorld>(world: &mut W, slot: usize, variant: i32, value: u32) { todo!() }
/// F81 [fixed]. `func_800FA708`: shows a value in a slot with a style and a
/// variant, 2 s until it slides out; `false` if the box refuses. Without a
/// box after `func_800FA240` the original reads the item through a null
/// record: panic "slot shown without a box" (DEVIATIONS row, glitch
/// candidate; P4-07: Q-4dL4-13).
#[doc(alias = "func_800FA708")]
pub fn show_in_slot<W: UiState + UiWorld>(world: &mut W, value: u32, slot: usize, style: i32, variant: u32) -> bool { todo!() }
/// F82 [fixed]. `func_800FA818`, `func_800FA874`: slide out / settled, for the style.
#[doc(alias = "func_800FA818")]
pub fn slide_out_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool { todo!() }
#[doc(alias = "func_800FA874")]
pub fn slot_settled_in<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool { todo!() }
/// F83 [fixed O4 for -1]. `func_800FA8E8`, `func_800FA934`: `None` without a
/// box or with another style; else the phase is not `Hidden` / settled in.
#[doc(alias = "func_800FA8E8")]
pub fn slot_state<W: UiState>(world: &mut W, slot: usize, style: i32) -> Option<bool> { todo!() }
#[doc(alias = "func_800FA934")]
pub fn slot_settled<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> Option<bool> { todo!() }
impl CounterSlots {
    /// F84 [fixed; no `return` read]. `func_800FA9A8`. No caller in the game.
    #[doc(alias = "func_800FA9A8")]
    pub fn set_draw_enabled(&mut self, enabled: i32) { todo!() }
}
/// F85 [fixed]. `func_800FA9B4`, `func_800FA9F4`, `func_800FAA34`, `func_800FAA74`:
/// the box's extra, option, highlight 1, highlight 2 (nothing without a box).
#[doc(alias = "func_800FA9B4")]
pub fn set_slot_extra<W: UiState + UiWorld>(world: &mut W, slot: usize, extra: i32) { todo!() }
#[doc(alias = "func_800FA9F4")]
pub fn set_slot_option<W: UiState + UiWorld>(world: &mut W, slot: usize, value: i32) { todo!() }
#[doc(alias = "func_800FAA34")]
#[doc(alias = "func_800FAA74")]
pub fn highlight_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, mode: i32) { todo!() }
/// F86 [fixed]. `func_800FAAB4`: another style for a slot with a box, hidden, 2 s.
#[doc(alias = "func_800FAAB4")]
pub fn restyle_slot<W: UiState + UiWorld>(world: &mut W, slot: usize, style: i32) -> bool { todo!() }

// unused import guard
const _: Option<GameFlag> = None;
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F41 to F43 | `func_800A1240`, `A1294`, `A1364` | `set_health_transformation`, `show_health_display`, `reset_health_display` | ported | C1, C2 | fixed |
| F44, F45 | `A13A0`, `A13B0` | `HealthDisplay::note_level_entered`, `prepare_health_display` | ported | C2 | fixed |
| F46 | `A1450` | `update_health_display` | ported | C3 | fixed |
| F47 to F51 | `A1624`, `A1658`, `A1694`, `A16A4`, `A16B0`, `A16BC` | `set_health_display`, `HealthDisplay::request_change` … `hold` | ported | C4 | fixed |
| F52 | `C08F8`, `C0920`, `C0948` | `open_pause_menu`, `close_pause_menu`, `update_pause_menu` | ported | C5 | fixed |
| F53, F54, F56 | `C0984`, `C0A2C`, `C0F8C`, `C0FD8`, `C1044` | `draw_pause_layer`, `reset_pause_layer`, `keep_paused_frame`, `show_paused_frame`, `resume_world_drawing` | ported | C6 | fixed |
| F55, F87 | `C0A34`, `C0BB4` | `pause_pressed`, `Hud::pausing_player` | ported | C7 | fixed |
| F57 to F60 | `D21D0`, `D21F0`, `D225C`, `D22C8` | `Counters::entry`/`entry_mut`, `slot_of`, `free_slot`, `first_slot` | ported | C11 | fixed |
| F61, F66 | `D22E0`, `D2574` | `show_entry`, `update_counters` | ported | C12 | fixed |
| F62 (F71 merged) | `D2398`, `D23E8`, `D2820`, `D27F4` | `counter_visible`, `counter_settled` | ported; the wrappers merged | C8 | fixed |
| F63, F65, F67, F68 | `D2498`, `D24E8`, `D2748`, `D2770` | `show_counter`, `set_counter`, `Counters::set_style`, `set_now` | ported | C9 | fixed |
| F64 | `D2438` | `Counters::reset` | ported | C10 | fixed |
| F69, F70, F72, F73 | `D27A4`, `D28E8`, `D27C8`, `D284C`, `D28A0` | `Counters::style`, `variant`, `slot`, `hide_counter`, `flash_counter` | ported | C8 | fixed |
| F74 | `FA010` | `reset_counter_slots` | ported | C13 | fixed |
| F75 to F77 | `FA130`, `FA240`, `FA2C0` | `set_slot_phase`, `want_slot`, `update_counter_slots` | ported | C14 | fixed |
| F78, F79, F84 | `FA508`, `FA660`, `FA9A8` | `draw_counter_slots`, `free_counter_slots`, `CounterSlots::set_draw_enabled` | ported | C15 | fixed |
| F80, F81, F85, F86 | `FA6B8`, `FA708`, `FA9B4`, `FA9F4`, `FAA34`, `FAA74`, `FAAB4` | `set_slot_value`, `show_in_slot`, `set_slot_extra`, `set_slot_option`, `highlight_slot` (mode 1, 2), `restyle_slot` | ported; the two highlights merged (mode argument) | C16 | fixed |
| F82, F83 | `FA818`, `FA874`, `FA8E8`, `FA934` | `slide_out_slot`, `slot_settled_in`, `slot_state`, `slot_settled` | ported | C17 | fixed |
| – | `C08C0`, `FA608` | – | dropped (D-20) | – | fixed |

62 functions: 60 ported (in 57 Rust items: three merges, F71's two
wrappers into F62's two and `FAA74` into `FAA34`'s with a mode), 2 dropped;
none split or deferred. O13: none (every 0/1 result is a `bool`
already; the queries with -1 are `Option<bool>`, O4).

## 6. The cut

One file `subsystems/ui.rs` (about 830 lines of C); the leaves
`ui::infobar`, `ui::pause_menu` beside it (4d L4). If the porter wants
two files: `ui/counters.rs` (`1EABAC0`, `1ED3900`) and the rest; one
state either way. No long function (the longest, `A1450`, is 59 lines).

## 7. Idioms

- **The health display's ten bytes** are named fields (T11); the frame
  (F46) is a sequence of "if pending: act, clear" steps in the
  original's order; the porter keeps one `if` per byte.
- **A counter in a place:** a counter is shown in a place of its group:
  the place showing it, else a free one, else the group's first (which
  steals it). The place's item is stored only when the box accepted.
- **The slide** uses the easing table's ten steps; reset puts each place
  one full slide away, so ten steps bring it to rest.
- **The box as `Option<Box<Infobar>>`**: a box made by the leaf is held
  by its place and freed by phase 0 (R-object); calls the original makes
  without a test unwrap it (C14).
- **The paused frame**: on the first paused frame the screen is copied
  to the spare image, after that copied back each frame; the assets are
  released two frames in (the countdown).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80127090` | **health display**; bytes per T11 (preferred) |
| `D_8011AFB0`, `D_8012B2C0` | **counters**, `slot_items` |
| `D_80123880` | **counter slots** (a place on the screen) |
| `func_800D284C` | `hide_counter` (4b F32, renamed by P2-28: Q-4b4-8) |
| the infobar's entry points 0 to 9, 16, 21 to 24 | L4's names (P2-54): `new_infobar`, `free_infobar`, `update_infobar`, `show_infobar`, `draw_infobar` on `UiWorld`; `Infobar::set_style`, `set_extra`, `set_tint`, `swap_item`, `set_value`, `set_max`, the field `item`, `is_hidden`, `is_shown`, `is_opening` |
| `TransformationChange`, `SlidePhase` | preferred |

## 9. For the specification and the adapter

- **State:** the health bytes, the pause words (the menu as an object),
  the 91 entries and 48 halfwords, the 48 places (the box as an
  object), `draw_enabled`; the groups' lists and the easing as `rom`.
- **Stubs:** every infobar and pause menu entry point (the box's
  queries' results chosen per case), the player's health calls, the
  section flags, the transition, the frame images and their copy, the
  draw switch, the releases, the pad.
- **Specials:** C3's byte combinations; C9's 0x8000; C12's truncation;
  C14's step and timer bounds; C17's style 0x80.
- **Unit tests only:** an item outside the table, an empty group, a
  place in phase 2 without a box (panics).

## 10. Considered and rejected

- **The infobar's record entry points as `UiWorld` methods taking the
  record, and the pause menu's run and draw taking `&mut PauseMenu`:**
  replaced by L4's record methods and forms (P2-54: Q-4dL4-9, Q-4dL4-11).
- **One struct per counter with its place:** the original's counter and
  place are separate tables joined by the group's search (a counter
  moves between places).
- **`Option<HudItem>` with a dedicated "unused" target:** the target -1
  is a value the callers read back (`counter_style` and the set path);
  it stays raw.
- **The two highlight entries kept apart:** they differ only in a
  constant; merged with a `mode` argument (callers outside the unit only
  reach mode 1 through `UiWorld::highlight_slot`).

## 11. Open questions

Q-4b4-7 (`HudItem`'s domain), Q-4b4-8 (`counter_shown`), Q-4b4-9 (the
dead load), Q-4b4-12 (the pause menu's field, the infobar methods),
Q-4b4-14 (`func_800CF7F4`'s owner: 4c-2's `show_air_meter`,
APPLY_DECISIONS #13), Q-4b4-19 (the frame
copies). None of its own.

## 12. Checks

- [x] The C of all 62 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: health 1 and 2, step 10, timer 0.0, countdown 0.
- [x] Pointers: the entry by item (O14), the place by index, the
      aliases named (O8); the boxes and the menu as records (R-object).
- [x] Flags: O1 (`world_drawn`, `wanted`, `hidden`, the health bytes),
      O2 (`SlidePhase`, `TransformationChange`).
- [x] No `&mut` output.
- [x] No duplicate type: `PauseMenu`, `Infobar` are 4d's (stand-ins).
- [x] The declarations compile.
- [x] Callers checked by a grep of the whole decomp.
- [ ] Not checked: the infobar's own handling of a null box; the
      registers of the [D] functions (the porter, from the assembly).
