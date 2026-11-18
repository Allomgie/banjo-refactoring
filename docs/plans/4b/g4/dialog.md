# Plan: `bt_game::subsystems::dialog` (from `core2/1E99980.c` (part), `core2/1EAEB40.c`, `overlays/ba/dialog.c`; decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The root of the dialog module: the front of the conversation (start,
close, page, end a dialog, the frame with the two portrait boxes'
slide), which hands almost everything to the leaf `dialog::exec` (4d
L3) on the shared conversation block; the line state the zoomboxes set
and the talkers' faces read (expression, speaker, "a line started");
and the player's own dialog hooks (`ba/dialog.c`).

The shape: the state `Dialog<W>` (generic over the world for its
hooks, 4b fixed) holds `Conversation` (the block's fields the root
names; the leaf adds its own, R-leaf), the line state and the hooks.
Methods where only the state is touched; free functions where a leaf or
another module is called.

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800C00BC`, `C00E0`, `D5250` (1 each: `gs/worldDll`), `C0130` (1: the scene's draw) | w `phase`, `enabled` | `C00BC`: the leaf's init. `C00E0`: `remove_duck(0)` if active, `C0658`, the leaf's free, then the two stores. `C0130`: `zoombox draw` for each side's box present, then the third's | none | – | none | boxes present and absent | the zoomboxes as objects (R-object) | – |
| C2 | `C0438` (2: the world's frame, the pause menu), `C0308`, `C0284` (internal) | r/w `flags`, `slide_step`, `box_y`; r `queue`, `current` | `C0438`: with `SLIDING`: `C0308`; then, the game running and not sliding: not active and queued > 0: the leaf's next; else `C0284`. `C0308`: the step ±1, the table's step, both boxes' y and `set_y` (each present), at 12 or 0 `SLIDING` cleared. `C0284`: `phase` not 0: the leaf's update; each box's `update_conversation_zoombox` (Q-4dL3-4); the third's | a step outside the table (16): panic (read beside the table; glitch candidate: paging moves the step without bounds) | `queue`'s high nibble | `box_y` and the line code in 16 bits | steps 0, 1, 11, 12, 15; queued 0 and 1; each flag combination | the table as `rom` | – |
| C3 | `C0534` (2+: wave 5, `ba/dialog`), `C05B8` (12), `C04C8` (2: `gl/spline`) | r `enabled` | the leaf's start (`C05B8`: no choice hook) or script | none | the results raw (u32 / i32) | none | `enabled` 0 and 1 | the hooks as symbols | – |
| C4 | `C0090`, `C0208`, `C0258` (internal or none), `C0638` (22), `C064C` (7), `C067C` (5), `C06C4`, `C0710` (1 each: pause menu), `C07F4` (3), `C082C` (1: wave 5's jigsaw game), `C0850` (12) | r/w `flags`, `slide_step`, `current`, `owner`, `side_options` | `C067C`: the leaf's end(6) when `current == id`; `C0850`: the two clears, the leaf's end(6) | none | `current`'s -0x7FFF (O4 not: the raw value is handed out); the owner's id -1: no match | `slide_step` ±1 in 8 bits | `id` -1, the current, another; `current` -0x7FFF and not | – | – |
| C5 | `C01A8` (15), `C01D8` (1: the leaf), `C0658` (3), `C0808` (none), `C0890` (1: the leaf) | – | one call into a leaf each (the camera's shot; the leaf's 5, 2, 8, 9) | none | – | none | – | – | `return` absent, not read |
| C6 | `D5270` (1), `D527C`, `D52B0`, `D52CC` (1 each: `gc/zoombox`), `D5298`, `D52A4`, `D52F4` (2 each: the face's joints and morphs) | r/w `expression`, `line_started`, `speaker` | `D52CC`: `D52B0` first | none | `expression` = the id's low byte + 1; `speaker` -1 for none | the `+ 1` in 8 bits | id 0, 0xFF, 0x1FF; speaker -1 | – | – |
| C7 | `badialog` 0 to 2 (the hooks), 3 (1: entry 4), 4 (1: wave 5's statue) | – | 0: the owner marker's player; `set_dialog_value_a`, `_b` (the two words), interrupt 0x81. 3: `player_position`, the player's marker, `C0534` with the three hooks. 4: `progress_flag`; if clear: 3; if 3's result: `store_progress_flag(flag, 1)`; `progress_flag` again | none | 4: the flag raw (O1) | none | flag set and not; 3's result 0 and not | – | – |

Exceptions to O6, O7: none. The [D] notes: `badialog` 3 has no
`return` (its value is `C0534`'s); `C05B8` reads its dialog back as the
caller's whole register (the parameter is declared `s16`); `C0638`'s
constant is -0x7FFF after a compile-time conversion (the porter
confirms from the assembly).

Dropped: `func_800C075C` (the defrag, D-20).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_801288B0` (the conversation block, through +0x180; 4b §3.2) | game state shared with the leaf | `Dialog::conversation: Conversation` (T21): the fields of the table in §4; the leaf's own fields its plan adds (R-leaf) |
| `D_80128A0C`, `D_80128A11`, `D_80128A12`, `D_80128A18`, `D_801289DC`, `D_80128A30`, `D_801288B8` | aliases into the block (O8) | the fields `phase`/`flags`, `queue`, `current`, `owner`, `extra_zoombox`, `enabled`; `D_801288B8` is the end of the two-pointer loop (the second side) |
| `D_8012B430` (byte), `D_8012B431` (byte), `D_8012B432` (`s16`) | game state | `expression`, `line_started` (O1 checked: `bool`), `speaker` (4b fixed) |
| `D_8011A7C0` (`s8[16]`) | initialised data | `DialogTables::slide_steps` (T22, ROM) |

The block's two views (`LocalDialog`, `Struct800C06C4`) name the bits of
+0x15E differently and +0x166 as "step" and "page" (Q-4b4-10): one byte
of flags with named bits, one field `slide_step`.

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/dialog.rs`):

```rust
//! Unit 3: `bt_game::subsystems::dialog` (plan `dialog.md`; from
//! `core2/1E99980.c` (the dialog part), `core2/1EAEB40.c`, `overlays/ba/dialog.c`).
//! Declarations only.
#![allow(dead_code, unused_variables)]

use crate::progress::{GameFlag, ProgressWorld};
use crate::standins::*;

// =============================================================== T: types

/// T28 [fixed 4b T28]. A dialog of the game's text assets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DialogId(pub u32);

/// T20 [fixed 4b S13; fields preferred]. The state of `subsystems::dialog`.
pub struct Dialog<W> {
    /// `D_801288B0`: the conversation's block (4b §3.2), shared with the leaf
    /// `dialog::exec` (R-leaf).
    pub conversation: Conversation,
    /// `D_8012B430` [fixed 4b]: the expression asked of the speaker plus one (0: none).
    pub expression: u8,
    /// `D_8012B431` [fixed 4b, O1 checked: the three writers store 0 or 1]:
    /// a line started this frame. 4b planned `u8` pending this check: `bool`.
    pub line_started: bool,
    /// `D_8012B432` [fixed 4b]: the speaker, -1 for none (callers read the raw value).
    pub speaker: i16,
    /// The hooks of the running dialog (inside `D_801288B0`) [fixed 4b].
    pub hooks: DialogHooks<W>,
    /// +0x184 of the block (4 × 0x2C) [P4-07: Q-4dL3-5; R-field]: the queued
    /// dialogs, L3's `QueuedDialog` (generic for its hooks).
    pub queue: [QueuedDialog<W>; 4],
}

/// T21 [preferred; the leaf's planner (4d L3) adds the fields only it touches,
/// R-leaf; L3's renames and retypes, P4-07: Q-4dL3-6]. The conversation's
/// block (`D_801288B0`, through +0x180), by the fields the root reads or
/// writes, and the leaf's script state (`exec`).
#[derive(Clone, Debug, PartialEq)]
#[doc(alias = "func_800C075C")] // dropped (D-20): the defrag of this record
pub struct Conversation {
    /// +0x000 to +0x116, +0x130 to +0x15A and the leaf's other bytes [P4-07:
    /// Q-4dL3-5]: L3's `ConversationScript` (its `PartialEq` is manual: the
    /// text block has none). The root only defragments +0x104, +0x108 (dropped).
    pub exec: ConversationScript,
    /// +0x118 (`s16[2]`) [was `text_top`]: each side's current line code
    /// (`func_800C0258` adds 12: the code's portrait).
    pub line_codes: [LineCode; 2],
    /// +0x11C, +0x11D [was `side_options`]: each side's flags; bits 6 and 7
    /// are the choice (`func_800C0850` clears).
    pub sides: [SideFlags; 2],
    /// +0x120 [O4]: the two sides' zoomboxes (4d T17, R-object).
    pub zoomboxes: [Option<Box<Zoombox>>; 2],
    /// +0x128 [was `box_x`]: the sides' vertical places (slid by
    /// `func_800C0308`; the boxes rest at 0xC8 and 0x1C).
    pub box_y: [i16; 2],
    /// +0x12C (`D_801289DC`) [O4]: the third zoombox.
    pub extra_zoombox: Option<Box<Zoombox>>,
    /// +0x15C (`D_80128A0C`'s first byte) [was `running`]: the conversation's
    /// phase (tested against 0 by `func_800C0284`, cleared by `func_800C00E0`).
    pub phase: ConversationPhase,
    /// +0x15E (the bit fields of `D_80128A0C`'s word and of two local views,
    /// which disagree in their names: Q-4b4-10, P2-52) [O3: one byte, named
    /// bits; the leaf's bits from L3, Q-4dL3-6].
    pub flags: ConversationFlags,
    /// +0x161 (`D_80128A11`) [was `queued`]: the queue's two nibbles, the
    /// high one the dialogs waiting (`func_800C0438` tests > 0).
    pub queue: QueueCursor,
    /// +0x162 (`D_80128A12`) [O4 kept raw: -0x7FFF is "none"; `func_800C064C`
    /// hands the raw value out]: the running dialog.
    pub current: i16,
    /// +0x166: the slide's step, 0..=12, the slide table's index (one view
    /// calls it the page: Q-4b4-10).
    pub slide_step: i8,
    /// +0x168 (`D_80128A18`), +0x16C: who started it and that marker's id.
    pub owner: Option<MarkerId>,
    pub owner_id: i32,
    /// +0x180 (`D_80128A30`) [O1]: dialogs may start.
    pub enabled: u8,
}

/// T24 [preferred; O3]. The byte +0x15E of the conversation (big-endian bit
/// fields: the first declared is bit 7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConversationFlags(pub u8);
impl ConversationFlags {
    /// Bit 7: the side whose text line `func_800C0258` gives.
    pub const SECOND_SIDE: u8 = 0x80;
    /// Bit 6 [L3, Q-4dL3-6]: the next dialog opens on the boxes kept.
    pub const OPEN_NEXT: u8 = 0x40;
    /// Bit 5 (`busy`, `page_changed`): the boxes slide.
    pub const SLIDING: u8 = 0x20;
    /// Bit 4 (`opening`, `going_back`): they slide in (else out).
    pub const OPENING: u8 = 0x10;
    /// Bit 3 [P, Q-4b4-10; L3's meaning, Q-4dL3-6]: "unattended in a special
    /// sequence", set at init; written by `func_800C082C` (the jigsaw game
    /// clears it around its result line and sets it after), read by the leaf.
    pub const RESULT_LINE_GUARD: u8 = 0x08;
    /// Bit 2 [L3's name, Q-4dL3-6; was `TALKER_QUERY`]: set while phase 6
    /// runs; read by `func_800C07F4` (three talkers test it).
    pub const ADVANCING: u8 = 0x04;
    /// Bits 1..0 [L3, Q-4dL3-6]: the substitution counter.
    pub const SUBSTITUTIONS: u8 = 0x03;
}

/// T22 [fixed R-1.10]. The slide's steps (`D_8011A7C0`, `s8[16]`), read from
/// the ROM by `bt_game`'s loader.
#[derive(Clone, Debug, PartialEq)]
pub struct DialogTables {
    pub slide_steps: [i8; 16],
}

/// T23 [fixed 4b]. The hooks of who starts a dialog (the three functions
/// `func_800C0534` takes).
pub struct DialogHooks<W> {
    pub on_close: Option<DialogHook<W>>,
    pub on_page: Option<DialogHook<W>>,
    pub on_choice: Option<DialogChoiceHook<W>>,
}
impl<W> Clone for DialogHooks<W> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<W> Copy for DialogHooks<W> {}
impl<W> Default for DialogHooks<W> {
    fn default() -> Self {
        Self { on_close: None, on_page: None, on_choice: None }
    }
}
/// A dialog's hook: the owner's marker and two words [fixed 4b].
pub type DialogHook<W> = fn(&mut W, Option<MarkerId>, i32, i32);
/// The hook that answers with a word [fixed 4b].
pub type DialogChoiceHook<W> = fn(&mut W, Option<MarkerId>, i32, i32) -> i32;
/// The scripted dialog's value hook [P2-58: Q-4dL8-10; R-hook]: the three
/// words in, the value the line shows out (L8's jiggy count).
pub type ScriptDialogHook<W> = fn(&mut W, i32, i32, i32) -> i32;

/// The state trait [fixed 4b F13].
pub trait DialogState: Sized {
    fn dialog(&self) -> &Dialog<Self>;
    fn dialog_mut(&mut self) -> &mut Dialog<Self>;
}

// =============================================================== F: the service trait

/// F90 [fixed 4b F33 for the first seven; 4d F5 (not repeated here); NEW by R-up after them].
pub trait DialogWorld: Sized {
    /// `func_800C0534` [fixed 4b].
    /// `camera_target` [P2-57: Q-4dL3-9, Q-4dL8-19; O4]: `None` where the
    /// caller passes none (the original tests it for NULL).
    fn start_dialog(&mut self, dialog: DialogId, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, hooks: DialogHooks<Self>, argument: i16) -> u32;
    /// `func_800C0638` [fixed 4b].
    fn dialog_active(&mut self) -> bool;
    /// `func_800C0438` [fixed 4b].
    fn update_dialog(&mut self);
    /// `func_800D52F4`, `func_800D52A4`, `func_800D5298` [fixed 4b].
    fn dialog_speaker(&mut self) -> i32;
    fn dialog_expression(&mut self) -> i32;
    fn dialog_line_started(&mut self) -> bool;
    /// `func_800D5270` [fixed 4b].
    fn end_dialog_line(&mut self);
    // -- NEW: the root's other functions with a caller outside the unit
    /// `func_800C00BC`, `func_800C00E0`, `func_800C0130`.
    fn init_dialog(&mut self);
    fn free_dialog(&mut self);
    fn draw_dialog(&mut self, gfx: &mut DisplayList);
    /// `func_800C01A8` (5-0's demand): the dialog camera's shot.
    fn set_dialog_camera(&mut self, shot: i16, argument: i32);
    /// `func_800C04C8`: a scripted dialog (the paths' scripts): the dialog,
    /// three words and the value hook (P2-58: Q-4dL8-10).
    #[doc(alias = "func_800C04C8")]
    fn start_script_dialog(&mut self, dialog: i32, first: i32, second: i32, third: i32, hook: Option<ScriptDialogHook<Self>>) -> i32;
    /// `func_800C05B8`: `start_dialog` without the choice hook.
    #[doc(alias = "func_800C05B8")]
    fn start_dialog_without_choice(&mut self, dialog: i16, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, on_close: Option<DialogHook<Self>>, on_page: Option<DialogHook<Self>>, argument: i16) -> i32;
    /// `func_800C064C`, `func_800C0658`, `func_800C06C4`, `func_800C0710`, `func_800C07F4`, `func_800C0850`.
    fn current_dialog(&mut self) -> i16;
    #[doc(alias = "func_800C0658")]
    fn close_dialog(&mut self);
    fn next_dialog_page(&mut self);
    fn previous_dialog_page(&mut self);
    fn dialog_side_bit(&mut self) -> bool;
    fn clear_dialog_choice(&mut self);
    /// `func_800C082C` (the jigsaw game, wave 5).
    fn set_result_line_guard(&mut self, value: u32);
    /// `func_800D5250`.
    fn reset_dialog_line(&mut self);
    // -- NEW: the root's calls into its leaves (R-leaf; L3's names and types,
    // P4-07: Q-4dL3-8)
    /// `_gcdialogexec_entrypoint_0` (L3 F19): the request of `func_800C0534`.
    fn start_or_queue_dialog(&mut self, request: StartRequest<Self>) -> u32;
    /// `_1`, `_2`, `_3` (F20 to F22). The value hook: P2-58's form (L3 still
    /// declares `DialogChoiceHook`; `APPLY_A.md`, requests).
    fn start_next_queued_dialog(&mut self);
    fn close_conversation(&mut self);
    fn start_scripted_dialog(&mut self, text: i32, first: i32, second: i32, third: i32, value_hook: Option<ScriptDialogHook<Self>>) -> u32;
    /// `_5` (F12; no result: [D], nothing reads it), `_9` (F13): the forwards
    /// `func_800C01D8`, `func_800C0890` serve `zoombox_status_changed`.
    #[doc(alias = "func_800C01D8")] // merged: the forward of _gcdialogexec_entrypoint_5
    fn conversation_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
    #[doc(alias = "func_800C0890")] // merged: the forward of _gcdialogexec_entrypoint_9
    fn extra_box_status(&mut self, portrait: Portrait, status: ZoomboxStatus);
    /// `_6` (F11), `_7` (F4), `_8` (F23), `_10` (F26).
    fn enter_conversation_phase(&mut self, phase: ConversationPhase);
    fn reset_conversation(&mut self);
    #[doc(alias = "func_800C0808")] // merged: the forward of _gcdialogexec_entrypoint_8
    fn next_conversation_line(&mut self);
    fn update_conversation_script(&mut self);
    /// `_gcdialogDll_entrypoint_0` (F28).
    fn init_conversation(&mut self);
    /// `_gcdialogcamera_entrypoint_10`.
    fn switch_dialog_shot(&mut self, code: ShotCode, flags: u32);
    /// L3's door for the conversation's boxes (P4-07: Q-4dL3-4):
    /// `func_800C0284` updates the side boxes and the extra box through it.
    fn update_conversation_zoombox(&mut self, which: ConversationBox);
}

// =============================================================== F: functions

/// F91 [fixed]. `func_800C0090`: whether `marker`'s id is `id` (`false` for -1).
#[doc(alias = "func_800C0090")]
pub fn owner_matches<W: MarkerQuery>(world: &mut W, marker: MarkerId, id: i32) -> bool { todo!() }
/// The marker's id (`Marker +0x12 >> 1`): state, not a call (stage F's `Marker`).
pub trait MarkerQuery {
    fn marker_id(&self, marker: MarkerId) -> i32;
}
/// F92 [fixed]. `func_800C00BC`, `func_800C00E0`: init through the state leaf;
/// free: the music's duck 0 removed while a dialog runs, closed, the leaf
/// freed, `phase` and `enabled` cleared.
#[doc(alias = "func_800C00BC")]
pub fn init_dialog<W: DialogState + DialogWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800C00E0")]
pub fn free_dialog<W: DialogState + DialogWorld + MusicWorld>(world: &mut W) { todo!() }
/// F93 [fixed]. `func_800C0130`: draws both sides' and the third zoombox.
#[doc(alias = "func_800C0130")]
pub fn draw_dialog<W: DialogState + DialogWorld>(world: &mut W, gfx: &mut DisplayList) { todo!() }
/// F94 [fixed]. `func_800C01A8`, `func_800C01D8`, `func_800C0808`, `func_800C0890`,
/// `func_800C0658`: one up-call into the leaf each (no `return` read: none).
#[doc(alias = "func_800C01A8")]
pub fn set_dialog_camera<W: DialogWorld>(world: &mut W, shot: i16, argument: i32) { todo!() }
/// F95 [fixed]. `func_800C0208`: the owner, when its marker still has the stored id.
#[doc(alias = "func_800C0208")]
pub fn dialog_owner<W: DialogState + MarkerQuery>(world: &mut W) -> Option<MarkerId> { todo!() }
impl Conversation {
    /// F96 [fixed]. `func_800C0258`: the line code of the side bit 15 picks, plus 12.
    #[doc(alias = "func_800C0258")]
    pub fn text_line(&self) -> i16 { todo!() }
    /// F98 [fixed]. `func_800C0638`, `func_800C064C`.
    #[doc(alias = "func_800C0638")]
    pub fn active(&self) -> bool { todo!() }
    #[doc(alias = "func_800C064C")]
    pub fn current(&self) -> i16 { todo!() }
    /// F99 [fixed]. `func_800C06C4`, `func_800C0710` (only while active).
    #[doc(alias = "func_800C06C4")]
    pub fn next_page(&mut self) { todo!() }
    #[doc(alias = "func_800C0710")]
    pub fn previous_page(&mut self) { todo!() }
    /// F100 [fixed]. `func_800C07F4`, `func_800C082C`: bit 2; bit 3 from
    /// `value`'s bit 0 (Q-4b4-10).
    #[doc(alias = "func_800C07F4")]
    pub fn side_bit(&self) -> bool { todo!() }
    #[doc(alias = "func_800C082C")]
    pub fn set_side_flag(&mut self, value: u32) { todo!() }
}
/// F97 [fixed]. `func_800C0284`, `func_800C0308`, `func_800C0438`: the frame:
/// the slide one step (F97a), then, while the game runs and nothing slides,
/// the next queued dialog or the leaf's frame and the zoomboxes' frames.
#[doc(alias = "func_800C0284")]
pub fn update_dialog<W: DialogState + DialogWorld + SessionWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800C0308")]
pub fn slide_step<W: DialogState + DialogWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800C0438")]
pub fn update_conversation<W: DialogState + DialogWorld>(world: &mut W) { todo!() }
/// F101 [fixed]. `func_800C0534`, `func_800C05B8`, `func_800C04C8`: hand the
/// request to the leaf while dialogs may start, else 0. The second passes no
/// choice hook, its dialog as the caller's whole word (read back from the
/// stack) and its argument's low halfword (C5).
#[doc(alias = "func_800C0534")]
pub fn start_dialog<W: DialogState + DialogWorld>(world: &mut W, dialog: DialogId, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, hooks: DialogHooks<W>, argument: i16) -> u32 { todo!() }
/// F102 [fixed]. `func_800C067C`: ends the dialog `id` if it runs; `true` then.
#[doc(alias = "func_800C067C")]
pub fn end_dialog_if<W: DialogState + DialogWorld>(world: &mut W, id: i32) -> bool { todo!() }
/// F103 [fixed]. `func_800C0850`: clears both sides' choice bits, ends (6).
#[doc(alias = "func_800C0850")]
pub fn clear_dialog_choice<W: DialogState + DialogWorld>(world: &mut W) { todo!() }

impl<W> Dialog<W> {
    /// F104 [fixed]. `func_800D5250`, `func_800D52B0`: no expression, no line, no speaker.
    #[doc(alias = "func_800D5250")]
    #[doc(alias = "func_800D52B0")]
    pub fn reset_line(&mut self) { todo!() }
    /// F105 [fixed]. `func_800D5270`: the line ended.
    #[doc(alias = "func_800D5270")]
    pub fn end_line(&mut self) { todo!() }
    /// F106 [fixed]. `func_800D527C`: a line with expression `id` starts (`id + 1`, low byte).
    #[doc(alias = "func_800D527C")]
    pub fn start_line(&mut self, expression: i32) { todo!() }
    /// F107 [fixed]. `func_800D5298`, `func_800D52A4`, `func_800D52F4`.
    #[doc(alias = "func_800D5298")]
    pub fn line_started(&self) -> bool { todo!() }
    #[doc(alias = "func_800D52A4")]
    pub fn expression(&self) -> i32 { todo!() }
    #[doc(alias = "func_800D52F4")]
    pub fn speaker(&self) -> i32 { todo!() }
    /// F108 [fixed]. `func_800D52CC`: reset, then the speaker.
    #[doc(alias = "func_800D52CC")]
    pub fn set_speaker(&mut self, speaker: i16) { todo!() }
}

// =============================================================== F: the player's dialog (ba/dialog.c)

/// F109 [fixed; the hook form of 4b `DialogHook`]. `_badialog_entrypoint_0`:
/// the close hook: the owner's player gets the two words and interrupt 0x81.
#[doc(alias = "_badialog_entrypoint_0")]
pub fn player_dialog_closed<W: PlayerWorld + MarkerPlayer>(world: &mut W, owner: Option<MarkerId>, first: i32, second: i32) { todo!() }
/// `Marker::player()` (4b §5.5, marker +0x1A bits 15..5): state, not a call.
pub trait MarkerPlayer {
    fn marker_player(&self, marker: MarkerId) -> PlayerSlot;
}
/// F110 [fixed]. `_badialog_entrypoint_1`, `_2`: the page hook (nothing) and the choice hook (0).
#[doc(alias = "_badialog_entrypoint_1")]
pub fn player_dialog_page<W>(world: &mut W, owner: Option<MarkerId>, first: i32, second: i32) {}
#[doc(alias = "_badialog_entrypoint_2")]
pub fn player_dialog_choice<W>(world: &mut W, owner: Option<MarkerId>, first: i32, second: i32) -> i32 { 0 }
/// F111 [fixed; O13 D: no `return`, the value is `func_800C0534`'s]. `_badialog_entrypoint_3`:
/// starts a dialog at the player with the three hooks above.
#[doc(alias = "_badialog_entrypoint_3")]
pub fn start_player_dialog<W: PlayerWorld + DialogWorld + MarkerPlayer>(world: &mut W, player: PlayerSlot, dialog: DialogId, options: u32) -> u32 { todo!() }
/// F112 [fixed]. `_badialog_entrypoint_4`: as F111 once per flag; the flag is set when it started.
#[doc(alias = "_badialog_entrypoint_4")]
pub fn start_player_dialog_once<W: PlayerWorld + DialogWorld + MarkerPlayer + ProgressWorld>(world: &mut W, player: PlayerSlot, dialog: DialogId, options: u32, flag: GameFlag) -> bool { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F91 | `func_800C0090` | `owner_matches` | ported | C4 | fixed |
| F92 | `C00BC`, `C00E0` | `init_dialog`, `free_dialog` | ported | C1 | fixed |
| F93 | `C0130` | `draw_dialog` | ported | C1 | fixed |
| F94 | `C01A8`, `C01D8`, `C0658`, `C0808`, `C0890` | `set_dialog_camera` and four leaf forwards (the leaf's methods, called directly) | ported | C5 | fixed |
| F95 | `C0208` | `dialog_owner` | ported | C4 | fixed |
| F96 | `C0258` | `Conversation::text_line` | ported | C4 | fixed |
| F97 | `C0438`, `C0308`, `C0284` | `update_dialog`, `slide_step`, `update_conversation` | ported | C2 | fixed |
| F98 | `C0638`, `C064C` | `active`, `current` | ported | C4 | fixed |
| F99 | `C06C4`, `C0710` | `next_page`, `previous_page` | ported | C4 | fixed |
| F100 | `C07F4`, `C082C` | `side_bit`, `set_side_flag` | ported | C4 | fixed |
| F101 | `C0534`, `C05B8`, `C04C8` | `start_dialog` (and the trait's two siblings) | ported | C3 | fixed |
| F102, F103 | `C067C`, `C0850` | `end_dialog_if`, `clear_dialog_choice` | ported | C4 | fixed |
| F104 to F108 | `D5250`, `D52B0`, `D5270`, `D527C`, `D5298`, `D52A4`, `D52F4`, `D52CC` | `Dialog::reset_line` … `set_speaker` | ported | C6 | fixed |
| F109 to F112 | `badialog` 0 to 4 | `player_dialog_closed`, `_page`, `_choice`, `start_player_dialog`, `_once` | ported | C7 | fixed |
| – | `C075C` | – | dropped (D-20) | – | fixed |

39 functions: 38 ported, 1 dropped; none merged across behaviour,
none deferred. The four forwards of F94 without a declaration of their
own are one-line free functions the porter names after the leaf's
method (preferred; they exist because the leaf calls them).

## 6. The cut

One file `subsystems/dialog.rs` (about 350 lines of C); the leaves
(`exec`, `camera`, the zoombox library's holder) beside it (4d L3).
No long function.

## 7. Idioms

- **The leaf calls the root that calls the leaf:** `func_800C01D8` and
  `C0890` are called only by `dialog::exec` and only call it back; they
  stay (the call order is observable through the leaf).
- **Paging moves the slide's step:** "page" and "step" are one byte;
  `next_page` sets `SLIDING`, clears `OPENING` and increments it, so the
  next frame slides the boxes out from the step after.
- **`text_line`** picks the side by bit 7 of +0x15E.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_801288B0` | the **conversation** (block) |
| +0x15E bits 7, 6, 5, 4, 3, 2, 1..0 | `SECOND_SIDE`, `OPEN_NEXT`, `SLIDING`, `OPENING`, `RESULT_LINE_GUARD` (P), `ADVANCING`, `SUBSTITUTIONS` (bits 6, 2, 1..0: L3's, P4-07: Q-4dL3-6) |
| +0x118, +0x11C, +0x128, +0x15C, +0x161 | `line_codes`, `sides`, `box_y`, `phase`, `queue` (L3's, P4-07: Q-4dL3-6; were `text_top`, `side_options`, `box_x`, `running`, `queued`) |
| `D_8012B430`, `D_8012B431`, `D_8012B432` | `expression`, `line_started`, `speaker` (4b) |
| `func_800C0438`, `C0308`, `C0284` | `update_dialog` (4b), `slide_step`, `update_conversation` |
| `func_800C0534`, `C05B8`, `C04C8` | `start_dialog` (4b), `start_dialog_without_choice`, `start_script_dialog` |
| `badialog` 0 to 4 | `player_dialog_closed`, `player_dialog_page`, `player_dialog_choice`, `start_player_dialog`, `start_player_dialog_once` |

## 9. For the specification and the adapter

- **State:** the block's bytes at the offsets of §3 (the adapter maps
  the named fields; the rest is the leaf's); the three line bytes; the
  slide table as `rom`.
- **Stubs:** every leaf call (logged, the start's result a fixed
  value), the zoombox calls, `remove_duck`, the game's running test,
  the player calls of C7, `progress_flag` / `store_progress_flag`.
- **Specials:** C2's steps 0, 1, 11, 12 (the two ends) with `OPENING`
  set and clear, the queue's high nibble 0 and 1, `phase` 0 and not 0; C4 `current`
  -0x7FFF; C6 expression ids 0xFF and 0x1FF (the low byte); C7 the flag
  set and clear.
- **Unit tests only:** a step of 16 (panic).

## 10. Considered and rejected

- **The leaf calls under the root's `exec_*` names with untyped words:**
  replaced by L3's names and types (P4-07: Q-4dL3-8).
- **`camera_target: &Vec3`:** callers pass none; `Option<&Vec3>`
  (P2-57).
- **`start_script_dialog`'s fifth word as an `i32`:** a hook,
  `Option<ScriptDialogHook<Self>>` (P2-58).
- **`Option<i16>` for `current`:** the raw value is handed out
  (`current_dialog`), -0x7FFF included.
- **Separate `page`, `page_changed`, `going_back` fields:** the views
  overlap (Q-4b4-10).
- **Hooks as an enum:** 4b fixes `fn` hooks (callers pass their own).

## 11. Open questions

Q-4b4-10 (the block's views), Q-4b4-12 (zoombox as `Option<Box<…>>`
with 4d), Q-4b4-18 (the marker's player and id). None of its own.

## 12. Checks

- [x] The C of all 39 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: the step's 0 and 12; queued > 0.
- [x] Pointers: the aliases into the block named (O8); the zoomboxes as
      records (R-object); the owner by `MarkerId` (O14).
- [x] Flags: O1 (`enabled`, the flag of C7), O3 (+0x15E).
- [x] No `&mut` output.
- [x] No duplicate type: `Zoombox` is 4d's T17 (stand-in); `DialogId`,
      `DialogHooks` are 4b's.
- [x] The declarations compile.
- [x] Callers checked by a grep of the whole decomp.
- [ ] Not checked: the leaf's own use of +0x15C and of bits 3 and 2.
