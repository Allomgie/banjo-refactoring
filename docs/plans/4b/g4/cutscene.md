# Plan: `bt_game::subsystems::cutscene` (from `core2/1EA1DA0.c` (part), `core2/1EB2B30.c`, `core2/1EB45C0.c` (one function); decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The root of the cutscene module: the game-side delayed actions (a
sound, a positional sound, a line of dialogue, a message to a marker, a
player-control change, the camera's fix and release, a music start and
fade, each queued with a delay in `bt_core::time`'s timed queue and run
by a small callback), the players under cutscene control (park, unpark,
interrupt every slot), and the "in a cutscene" query.

The shape: an empty state struct (the director, 4d L2, adds its field);
schedulers as free functions that build a `TimedCall` and queue it
through `EngineWorld::timed_calls_mut`; the callbacks as free functions
with the queue's word or block signature; two block types with
`encode`/`decode` for the two calls that queue a block.

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800C9974`, `C9994`, `C99B4`, `C99F0`, `C9A38`, `C9AB0`, `C9B30` (the queue) | r the queued words or block | `start_track_at`; `fade_track`; `play_sound_with_value(sound, thousandths / 1000)`; `play_positional_sound`; the zero-vector test, `say` with or without the position; by word: the main player's control lock 0, 1, 3, 2, or `reset_main_camera`; `marker_alive`, then `send_message(marker, 0x22, argument)` if the marker's id is still the queued one | none | words raw (u32); the control word's 4 and above 5: nothing | none | each control word 0 to 6; a marker freed and reused; the position zero and not | the queue's words and block as objects | the third word of `C99B4` (queued, not read) |
| C2 | `C9BB4` (1: wave 5), `C9C04` (1: wave 5), `C9C34` (1: wave 5's jigsaw game), `C9C70` (several: wave 5's actors), `C9CD0` (1: wave 5), `C9F48` (1: the game select), `C9D38`, `C9D60`, `C9D88` (none) | w the timed queue | `schedule(delay, call)` once | `C9BB4`: the float-to-`int` of `value * 1000` | the block's bytes in the original's layout (C1's callbacks read them) | none | delays 0.0 and positive; `pos` null and not (`C9CD0`) | – | – |
| C3 | `D9240` (1: 4c's party), `D9290` (2: wave 5, 4d L2), `D92EC`, `D92F4`, `D9330` (1 each: 4d L2) | – | `D9240`: unpark (the member), the controlled member's index, its map to the cutscene (leaf 10), controlled with 1, the cutscene's mode 1 (leaf 12). `D9290`, `D9330`: per slot below `slot_count` that is in use, in slot order: park; interrupt. `D92F4`: the controlled member, if parked: unpark | none | – | none | 1 to 4 slots, some unused | the party calls as stubs | – |
| C4 | `DB9B0` (33) | – | `progress_flag(CUTSCENE_STORAGE_ACTIVE)` | none | – | none | flag set and not | – | – |

Exceptions to O6, O7: none. The [D] notes (PORTING_GUIDE §6.5): the
music callbacks `C9974`, `C9994` call their callee without arguments
(the queued words pass through); `D9240` is declared without parameters
and its caller's argument passes through to the unpark.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| (none of the root) | – | `Cutscenes {}` (4b S14, fixed) |
| the timed queue (`bt_core::time`) | `bt_core`'s state | reached through `EngineWorld::timed_calls_mut` (4b row 24) |
| the blocks `S_C9C70`, `S_C9CD0` (stack locals copied into the queue) | – | `DelayedSound`, `DelayedLine` with `encode`/`decode` (T27, T28b) |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/cutscene.rs`):

```rust
//! Unit 4: `bt_game::subsystems::cutscene` (plan `cutscene.md`; from
//! `core2/1EA1DA0.c` (the game-side delayed actions), `core2/1EB2B30.c`,
//! `core2/1EB45C0.c` (`func_800DB9B0`)). Declarations only.
#![allow(dead_code, unused_variables)]

use crate::progress::{GameFlag, ProgressWorld};
use crate::standins::*;
use bt_core::time::{TimedCall, BLOCK_SIZE};

/// T25 [fixed 4b S14]. The state of `subsystems::cutscene`: the root has no
/// global of its own; the leaf `director` (4d L2) adds `Cutscenes::director`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cutscenes {}

/// The state trait [fixed 4b F14].
pub trait CutsceneState {
    fn cutscenes(&self) -> &Cutscenes;
    fn cutscenes_mut(&mut self) -> &mut Cutscenes;
}

/// T26 [preferred; O2 enum: `func_800C9AB0`'s `switch` has no default and
/// does nothing for other values, so `None` from [`PlayerControl::from_word`]
/// is "nothing"]. What a delayed player-control action does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerControl {
    /// Words 0, 1, 2, 3: the main player's control lock 0, 1, 3, 2 (4c's
    /// `ControlLock`, here its raw value).
    Lock(i32),
    /// Word 5: the main camera back to the player.
    ResetCamera,
}
impl PlayerControl {
    /// The queued word (4 and others: none).
    pub fn from_word(word: u32) -> Option<Self> { todo!() }
    pub fn word(self) -> u32 { todo!() }
}

/// T27 [preferred]. The block of a delayed positional sound (`S_C9C70`, in
/// the queue's block of `BLOCK_SIZE` bytes, encoded in the original's order).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedSound {
    pub sound: u32,
    pub pitch: f32,
    pub volume: u32,
    pub position: Vec3,
    pub near: f32,
    pub far: f32,
}
/// T28b [preferred]. The block of a delayed line of the talk kit (`S_C9CD0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DelayedLine {
    pub marker: u32,
    pub text: u32,
    pub options: u32,
    /// The zero vector stands for "no position" (the scheduler stores it
    /// for a null pointer; the callback tests it, `func_800EEEA8`).
    pub position: Vec3,
    pub voice: i16,
}
impl DelayedSound {
    pub fn encode(&self) -> [u8; BLOCK_SIZE] { todo!() }
    pub fn decode(block: &[u8; BLOCK_SIZE]) -> Self { todo!() }
}
impl DelayedLine {
    pub fn encode(&self) -> [u8; BLOCK_SIZE] { todo!() }
    pub fn decode(block: &[u8; BLOCK_SIZE]) -> Self { todo!() }
}

/// F120 [fixed 4b F34 for the first six; 4d F4 (not repeated); NEW by R-up after them].
pub trait CutsceneWorld {
    /// `func_800DB9B0` (committed).
    fn in_cutscene(&mut self) -> bool;
    /// `_glcutDll_entrypoint_1`, `_8`, `_18`, `_19`, `_20` [fixed 4b].
    fn cutscene_playing(&mut self) -> bool;
    fn cutscene_map(&mut self) -> MapId;
    fn cutscene_id(&mut self) -> i32;
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    fn ending_cutscene_runs(&mut self) -> bool;
    // -- NEW: the root's functions with a caller outside the unit (wave 5's
    // actors and the game select; 4c's party; 4d L2's director)
    /// `func_800C9BB4`, `func_800C9C70`, `func_800C9F48`, `func_800C9C04`,
    /// `func_800C9C34`, `func_800C9CD0`.
    fn play_sound_later(&mut self, delay: f32, sound: i32, value: f32, extra: i32);
    fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
    fn send_message_later(&mut self, delay: f32, marker: MarkerId, argument: i32);
    fn start_music_later(&mut self, delay: f32, track: i32, volume: i32);
    fn fade_music_later(&mut self, delay: f32, track: i32, target: i32, rate: i32);
    fn say_later(&mut self, delay: f32, line: DelayedLine);
    /// `func_800D9240`, `func_800D9290`, `func_800D92EC`, `func_800D92F4`, `func_800D9330`.
    fn return_to_parked_member(&mut self, member: i32);
    fn park_all_players(&mut self);
    fn cutscene_hook(&mut self);
    fn unpark_controlled_member(&mut self);
    fn interrupt_all_players(&mut self, interrupt: u32);
    // -- NEW: the root's call into its leaf (R-leaf, 4d §5.5 L2 `gl/cutDll.c` 12)
    /// `_glcutDll_entrypoint_12` (L2's `suppress_theme_hold`, P2-56: the
    /// callers pass a flag; the word stores "is 0").
    fn suppress_theme_hold(&mut self, suppress: bool);
    /// `_glcutDll_entrypoint_10` (4d F4 `set_cutscene_return_map`; repeated here as the root calls it).
    fn set_cutscene_return_map(&mut self, map: MapId);
}

// =============================================================== F: the delayed actions' callbacks

/// F121 [fixed; D: the two words pass through to the callee, no argument is
/// written]. `func_800C9974`: the queued music start.
#[doc(alias = "func_800C9974")]
pub fn start_music_now<W: MusicWorld>(world: &mut W, track: u32, volume: u32) { todo!() }
/// F122 [fixed; D as F121, three words]. `func_800C9994`: the queued fade.
#[doc(alias = "func_800C9994")]
pub fn fade_music_now<W: MusicWorld>(world: &mut W, track: u32, target: u32, rate: u32) { todo!() }
/// F123 [fixed]. `func_800C99B4`: the queued sound; the thousandths become the value.
#[doc(alias = "func_800C99B4")]
pub fn play_sound_now<W: SoundWorld>(world: &mut W, sound: u32, thousandths: u32, unused: u32) { todo!() }
/// F124 [fixed]. `func_800C99F0`: the queued positional sound.
#[doc(alias = "func_800C99F0")]
pub fn play_positional_sound_now<W: SoundWorld>(world: &mut W, block: &[u8; BLOCK_SIZE]) { todo!() }
/// F125 [fixed]. `func_800C9A38`: the queued line (no position for a zero vector).
#[doc(alias = "func_800C9A38")]
pub fn say_now<W: TalkWorld>(world: &mut W, block: &[u8; BLOCK_SIZE]) { todo!() }
/// F126 [fixed; O13 none: no caller reads its value]. `func_800C9AB0`: the queued player control.
#[doc(alias = "func_800C9AB0")]
pub fn set_player_control_now<W: PlayerWorld + CameraWorld>(world: &mut W, control: u32) { todo!() }
/// F127 [fixed]. `func_800C9B30`: the queued message 0x22, if the marker is in
/// use and still has the queued id.
#[doc(alias = "func_800C9B30")]
pub fn send_message_now<W: FrameworkWorld + MarkerIdQuery>(world: &mut W, marker: u32, id: u32, argument: u32) { todo!() }
/// The marker's id (stage F `Marker`, +0x12 >> 1): state, not a call.
pub trait MarkerIdQuery {
    fn marker_id(&self, marker: MarkerId) -> u32;
}
/// The queued camera callbacks (`func_800A54F8`, `func_800A5524`) are 4b-3's
/// functions; the queue holds these adapters.
pub fn fix_camera_now<W: CameraWorld>(world: &mut W, place: u32) { todo!() }
pub fn release_camera_now<W: CameraWorld>(world: &mut W) { todo!() }

// =============================================================== F: the schedulers

/// F128 [fixed C30]. `func_800C9BB4`: queues F123 with the value in thousandths
/// (a conversion that can stop).
#[doc(alias = "func_800C9BB4")]
pub fn play_sound_later<W: EngineWorld + SoundWorld>(world: &mut W, delay: f32, sound: i32, value: f32, extra: i32) { todo!() }
/// F129 [fixed]. `func_800C9C04`, `func_800C9C34`: queue F121, F122.
#[doc(alias = "func_800C9C04")]
pub fn start_music_later<W: EngineWorld + MusicWorld>(world: &mut W, delay: f32, track: i32, volume: i32) { todo!() }
#[doc(alias = "func_800C9C34")]
pub fn fade_music_later<W: EngineWorld + MusicWorld>(world: &mut W, delay: f32, track: i32, target: i32, rate: i32) { todo!() }
/// F130 [fixed]. `func_800C9C70`, `func_800C9CD0`: queue F124, F125 with their block.
#[doc(alias = "func_800C9C70")]
pub fn play_positional_sound_later<W: EngineWorld + SoundWorld>(world: &mut W, delay: f32, sound: DelayedSound) { todo!() }
#[doc(alias = "func_800C9CD0")]
pub fn say_later<W: EngineWorld + TalkWorld>(world: &mut W, delay: f32, line: DelayedLine) { todo!() }
/// F131 [fixed; no `return` read]. `func_800C9D38`, `func_800C9D60`, `func_800C9D88`:
/// queue F126, the camera's fix and release. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800C9D38")]
pub fn set_player_control_later<W: EngineWorld + PlayerWorld + CameraWorld>(world: &mut W, delay: f32, control: u32) { todo!() }
#[doc(alias = "func_800C9D60")]
pub fn fix_camera_later<W: EngineWorld + CameraWorld>(world: &mut W, delay: f32, place: i32) { todo!() }
#[doc(alias = "func_800C9D88")]
pub fn release_camera_later<W: EngineWorld + CameraWorld>(world: &mut W, delay: f32) { todo!() }
/// F132 [fixed]. `func_800C9F48`: queues F127 with the marker's current id.
#[doc(alias = "func_800C9F48")]
pub fn send_message_later<W: EngineWorld + FrameworkWorld + MarkerIdQuery>(world: &mut W, delay: f32, marker: MarkerId, argument: i32) { todo!() }

/// The calls the schedulers queue, as `bt_core::time` holds them.
pub type DelayedCall<W> = TimedCall<W>;

// =============================================================== F: players under cutscene control (1EB2B30)

/// F133 [fixed; D: declared without parameters, its caller's member (4c's
/// party) passes through to `func_800F8E78`; no `return` read].
/// `func_800D9240`: unparks `member`; the cutscene returns to the parked
/// member's map in mode 1; that member controlled.
#[doc(alias = "func_800D9240")]
pub fn return_to_parked_member<W: PlayerWorld + CutsceneWorld>(world: &mut W, member: i32) { todo!() }
/// F134 [fixed]. `func_800D9290`, `func_800D9330`: every slot in use, in slot
/// order: parked; interrupted with a word.
#[doc(alias = "func_800D9290")]
pub fn park_all_players<W: PlayerWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800D9330")]
pub fn interrupt_all_players<W: PlayerWorld>(world: &mut W, interrupt: u32) { todo!() }
/// F135 [fixed]. `func_800D92EC`: empty (the director's hook). Kept as an entry point.
#[doc(alias = "func_800D92EC")]
pub fn cutscene_hook() {}
/// F136 [fixed]. `func_800D92F4`: unparks the controlled member if parked.
#[doc(alias = "func_800D92F4")]
pub fn unpark_controlled_member<W: PlayerWorld>(world: &mut W) { todo!() }

/// F137 [fixed 4b, committed]. `func_800DB9B0`: flag `CUTSCENE_STORAGE_ACTIVE`.
#[doc(alias = "func_800DB9B0")]
pub fn in_cutscene<W: ProgressWorld>(world: &mut W) -> bool { todo!() }

const _: GameFlag = GameFlag::CUTSCENE_STORAGE_ACTIVE;
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F121 to F127 | `func_800C9974`, `C9994`, `C99B4`, `C99F0`, `C9A38`, `C9AB0`, `C9B30` | `start_music_now` … `send_message_now` | ported | C1 | fixed |
| F128 | `C9BB4` | `play_sound_later` | ported | C2 | fixed |
| F129 | `C9C04`, `C9C34` | `start_music_later`, `fade_music_later` | ported | C2 | fixed |
| F130 | `C9C70`, `C9CD0` | `play_positional_sound_later`, `say_later` | ported | C2 | fixed |
| F131 | `C9D38`, `C9D60`, `C9D88` | `set_player_control_later`, `fix_camera_later`, `release_camera_later` | ported | C2 | fixed |
| F132 | `C9F48` | `send_message_later` | ported | C2 | fixed |
| F133 to F136 | `D9240`, `D9290`, `D9330`, `D92EC`, `D92F4` | `return_to_parked_member`, `park_all_players`, `interrupt_all_players`, `cutscene_hook`, `unpark_controlled_member` | ported | C3 | fixed |
| F137 | `DB9B0` | `in_cutscene` | ported | C4 | fixed |

22 functions, all ported; none merged, split, deferred or dropped.
`fix_camera_now`, `release_camera_now` are the queue's adapters for
4b-3's `func_800A54F8`, `func_800A5524` (the original queues those
functions directly).

## 6. The cut

One file `subsystems/cutscene.rs` (about 180 lines of C); the leaves
(`director`, `intro`, …) beside it (4d L2).

## 7. Idioms

- **The queue holds `fn` items with the world as context:** each
  scheduler queues `callback::<W>` (a monomorphised `fn(&mut W, …)`), so
  `TimedQueue<W>` stores plain function pointers (R-hook's form for a
  queue of calls).
- **A marker in a queued word:** the original queues the marker's
  address and its id, and the callback checks both before sending; the
  port queues `MarkerId`'s raw index and the id, and keeps the check
  (a slot reused by another marker fails the id test).
- **`C9AB0`'s mapping** swaps 2 and 3 (word 2 is lock 3).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the delayed actions of 1EA1DA0 | **later** (scheduler) and **now** (callback) pairs |
| `S_C9C70`, `S_C9CD0` | `DelayedSound`, `DelayedLine` |
| `func_800D9240` … `D9330` | `return_to_parked_member`, `park_all_players`, `cutscene_hook`, `unpark_controlled_member`, `interrupt_all_players` |
| `func_800DB9B0` | `in_cutscene` (4b, committed) |

## 9. For the specification and the adapter

- **State:** the timed queue as `bt_core::time`'s state (the adapter
  maps each queued entry: the callback's symbol to the Rust callback,
  the words, the block).
- **Stubs:** the music, sound and talk calls; the player's control lock;
  the camera's three; `marker_alive`, `send_message`; the party calls
  (slot count 1 to 4, in use per slot); `progress_flag`.
- **Specials:** the control words 0 to 6; `value` 0.0, 0.0005, 1.0 and
  one above `i32` / 1000 (stops); the line's position null and not.
- **Unit tests only:** `encode`/`decode` round trips of both blocks.

## 10. Considered and rejected

- **Closures in the queue:** `TimedCall` is `fn` + words (ported); a
  closure would hide the words the adapter compares.
- **`PlayerControl` with four lock variants:** 4c owns the lock's type;
  the variant carries its raw value (O2: the four values pass through).
- **`Option<Vec3>` in `DelayedLine`:** the block holds the vector; the
  zero vector is the original's "none".

## 11. Open questions

Q-4b4-2 (`IntroSync`), Q-4b4-13 (`release_main_camera`), Q-4b4-18 (the
marker's id). None of its own.

## 12. Checks

- [x] The C of all 22 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: none beyond the conversion (C2).
- [x] Pointers: the marker by index (O14, with the id check).
- [x] Sets: `PlayerControl` (O2), the zero vector.
- [x] No `&mut` output.
- [x] No duplicate type: `TimedQueue`, `TimedCall`, `BLOCK_SIZE` used.
- [x] The declarations compile.
- [x] Callers checked by a grep of the whole decomp (the callers table
      misses overlay callers).
- [ ] Not checked: 4c's names of the party functions.
