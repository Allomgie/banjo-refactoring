# Plan: `bt_game_content::subsystems::minigame::score_popup` (from `ch/scorepoints.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `player_colour` → `player_controller`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-6 (2026-12-22):** aligned to main `29b3c97` (main's items in §5); `queue` is the API the other minigame groups reach through `MinigameWorld::show_score` (record `claude-workspace/wave5/coord/plancheck/PC_5c-6.md` §8).

The group's progress note, cut and open questions are in `minigame.md`.

## 1. Summary

The number that pops up where a minigame scores: a kind (actor id 0x14E)
without a model that prints its points at the screen position of a point
of the world, bobs for 0.8 seconds, then rises and fades out; with a
jingle for a gain or a loss. Nine minigames queue it through
`MinigameWorld::show_score`.

The shape: a kind module by 5-0's pattern (K2 to K5) with one entry, three
hooks, a spawn function and the queueing function. Its state: a typed
local block (`ScorePopup`), the text in data block 0 (`ScoreText`), two
integers in the actor's `target_pitch` and `target_yaw` (Q-5-4), the
actor's timer. The crate is the content's (Q-5c6-4).

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chscorepoints_entrypoint_0` (the registry) | – | – | – | – | – | – | the descriptor's data from the ROM (K7) | the hooks' slots: the registry's comparison |
| C2 | `func_8080000C_chscorepoints` (first update) | r points, options; w data block 0, timer | the number as text (`func_800E73D4`, `func_800E6DB4`, `func_800E7188`: `bt_core::util::append_int` and the length), `func_80100074(actor, 0, length + 1)`, `func_80100094`, the copy; timer 0.8; with option bit 0: `func_800FC660(0xF)` for negative points, else `(0xE)` | none | only bit 0 of the options is read | none | points any (`i32::MIN` has 11 characters) | data block 0 as an object of the case: the digits and a zero byte | – |
| C3 | `func_808000BC_chscorepoints` (update) | r/w timer, lift, position.y, state number | state 1: `func_800D9078(&timer)`, `func_800F12D4`, `func_80013970`; when the timer ended: `_subaddiefade_entrypoint_3`, `func_80101FDC(actor, 2)`; state 2: `func_800D8FF8` | none | other states: nothing | none | timer in 0 to 0.8 and around both ends | – | – |
| C4 | `func_8080019C_chscorepoints` (draw) | r viewer, gradient, alpha, position, lift, text | `func_800A89F8`, `func_800B8C50`, `_subaddiefade_entrypoint_0`, `func_800B8C8C`, `func_800B8C98(1)`, `func_800B8CE0(gradient)`, `func_800B7F14(gfx)`; if the viewer is -1 or `func_800A940C(viewer)` is the current pane: `func_800C4C34(pane, point)`, and when it is on screen and in front: `func_80100094`, `func_800B8E28(gfx, x, y, text)`; always `func_800B811C(gfx)` | the two screen coordinates are converted to integers after the font's begin: stops for a coordinate of 2^31 or more | the viewer -1 means every pane | none | viewer -1 to 3; projections on and off screen | the projection's three out-parameters | – |
| C5 | `chscorepoints_entrypoint_1` (the deferred call) | w the new actor's points, options, viewer, gradient | `func_80108474(0x14E, point, 0)`, `func_800D3DA4(viewer)` | none (integers to floats) | the viewer and the options are stored as they come | the gradient is a sum (`wrapping_add`) | any | the spawned actor as the stub's object | a spawn that fails: the original writes through NULL, the port panics (G) |
| C6 | `chscorepoints_entrypoint_2` (9 minigames) | r the point | `_chbaddiesetup_entrypoint_6(C5, points, viewer, x, y, z, options)` | the three coordinates are converted before the call: stops for 2^31 or more, with nothing stored before | – | none | points 1 to 3 and negative, viewer -1 to 3 and (the Zubbas' nest) other numbers, options 1 | the deferred call's six words; the hook as the callback's name | – |

No exception to O6 or O7; the two stop points have no store before them
(C6) or only display-list commands (C4, compared as the list up to the
stop; input: a projected x of 3.0e9).

## 3. State (ids T…)

| Where | Class | Becomes |
|---|---|---|
| the local block, +0x10, +0x14, +0x18 (actor +0x28, +0x2C, +0x30) | game state | `ScorePopup` (T-P1) |
| data block 0 (the text, length plus one) | game state | `ScoreText` (T-P2) |
| actor +0x50, +0x54 as integers | game state | the views `gradient(actor)`, `viewer(actor)` over `target_pitch`, `target_yaw` (5-0 T26, Q-5-4) |
| actor +0x58 | game state | `Actor::timer` (5-0 T25) |
| `D_808003C0_chscorepoints` | initialised data: the descriptor | `KindData` at `KindDataRef` (K2); the hooks are code |

No variables of the overlay.

## 4. Types (ids T-P…)

Compiled in `workers/p5/g5c6/src/score_popup.rs`.

```rust
pub const SCORE_POPUP: ActorId = ActorId(0x14E);            // into `actor_ids` (5-0 T7)
pub const BOBBING: AnimationIndex = AnimationIndex(1);       // the kind's two states (K2)
pub const RISING: AnimationIndex = AnimationIndex(2);
pub const EVERY_VIEWER: i32 = -1;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScorePopup {            // T-P1: the local block
    pub points: i32,               // +0x10
    pub options: i32,              // +0x14 [O1: stored as it comes]; plays_jingle()
    pub lift: f32,                 // +0x18
}
impl KindState for ScorePopup {}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScoreText(pub Vec<u8>); // T-P2: data block 0, the digits without the end byte
impl KindState for ScoreText {}
```

- `viewer(world, actor) -> Option<PlayerSlot>`: `None` for the stored -1
  [O4: one test]; the entry points keep the integer [O5: a caller passes
  numbers that are no player].
- Catalogue: `ScorePopup` (origin `ch/scorepoints.c`, alias
  `ScoreDisplay1581`), `ScoreText`.

## 5. Functions (ids F-P…)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-P1 | `chscorepoints_entrypoint_0` | `score_popup_entry<W: ScorePopupWorld>() -> KindEntry<W>`, `score_popup_info<W>() -> ActorInfo<W>` (the alias on the second) | ported (K2) | C1 | fixed |
| F-P2 | `func_8080000C_chscorepoints` | `first_update<W>(world, actor)` (private hook) | ported | C2 | fixed |
| F-P3 | `func_808000BC_chscorepoints` | `update<W>(world, actor)` | ported | C3 | fixed |
| F-P4 | `func_8080019C_chscorepoints` | `draw<W>(world, actor, gfx: &mut DisplayList)` | ported | C4 | fixed |
| F-P5 | `chscorepoints_entrypoint_1` | `spawn<W>(world, points: i32, viewer: i32, x: i32, y: i32, z: i32, options: i32)`; `spawn_deferred<W>(world, words: &[u32])` as the `DeferredHook` that unpacks the six words | ported | C5 | fixed |
| F-P6 | `chscorepoints_entrypoint_2` | `queue<W>(world, points: i32, viewer: i32, position: &Vec3, options: i32)` | ported | C6 | fixed |
| F-P7 | – | `viewer<W: ActorWorld>(world, actor) -> Option<PlayerSlot>`, `gradient<W>(world, actor) -> i32` | views (T26) | – | fixed |

6 originals, 6 ported. The descriptor: update F-P3, alternative update
the paths' standard value (`func_80105834`), draw F-P4, first update
F-P2, spawn the standard value (`func_80107C2C`); no message hook, no
on-remove hook, no data blocks from the descriptor (block 0 is made by
the first update with `set_block`).

`MinigameWorld::show_score` (U1) is implemented by `bt_game`'s `World`
with `queue`. Content of this crate that wants a popup may call `queue`
directly (5-0 §3.5: content calls content); the other minigame groups
plan against `show_score`.

**Bundle → narrow trait (erratum above; plan check 5c-6):**
`ScorePopupServices: ActorWorld + ContentWorld`, bundle
`ScorePopupWorld`, one method per callee below whose bound lies outside
`ActorWorld`. The list it replaces: `ActorWorld + ContentWorld +
FrameworkWorld + DeferredWorld + MusicWorld + SessionWorld + CameraWorld
+ GfxWorld + SpriteWorld + ViewWorld + EngineWorld`.

**Main's names (plan check 5c-6, 2026-12-22, main `29b3c97`).** Every
callee is on main (paths below `bt_game_core` unless a crate is named):

- `func_800D3DA4` `player_colour` → `session::SessionWorld::player_controller` (erratum above).
- `func_800A940C` `CameraWorld::pane_of_player` → `subsystems::camera::views::ViewSlots::pane(slot) -> i32`; `func_800A89F8` → `bt_render::gfx::split_screen`'s `current(&self) -> Option<usize>`.
- `func_800C4C34` → `bt_render::camera::lens::project_to_screen`.
- `func_80108474` → `actors::framework::spawn::spawn_at_point` (`W: ActorWorld`); `_chbaddiesetup_entrypoint_6` → `actors::framework::deferred::DeferredCalls::push(hook, words)`.
- `func_80100074`, `func_80100094` → `actors::framework::array`'s `resize_local_data(slot, size) -> Option<&mut [u8]>` and `local_data(slot) -> Option<&[u8]>` (F-P2 keeps `ScoreText` as the block's typed state, as planned; the two are what the block's size and pointer are on main).
- `_subaddiefade_entrypoint_0`, `_3` → `actors::framework::kit::fade`'s `alpha(&self) -> u8` and `start_fade_out_and_delete(&mut self)`; `func_80101FDC` → `actors::framework::animation::playback::start_animation(world, actor, index)`.
- `func_800FC660` → `MusicWorld::start_track(track: i32)` (`actors::framework::world`).
- The font (`func_800B8C50`, `func_800B8C8C`, `func_800B8C98`, `func_800B8CE0`, `func_800B7F14`, `func_800B8E28`, `func_800B811C`) → `bt_render::sprite::bitmap_font`: `reset`, `set_alpha`, `set_font`, `set_gradient_asset(asset_id)`, `begin`, `draw_string`, `end(list)`.
- `func_800D9078` → `bt_core::time`'s `step_timer(&self, timer: &mut f32) -> bool`; `func_800D8FF8` → `delta()`; `func_800F12D4` → `bt_core::math::scalar::remap_cosine_eased`; `func_80013970` → `bt_core::math::trig::sin_degrees`; the string helpers (`func_800E73D4`, `func_800E6DB4`, `func_800E7188`) → `bt_core::util` (`append_int`; a `Vec<u8>` clears and measures itself).

## 6. The cut

One file, `subsystems/minigame/score_popup.rs`. No function is longer
than 30 lines.

## 7. Idioms

- C2: the text is the points' decimal digits (`append_int` into a `Vec`);
  the original's buffer, its length and the copy are that one value. The
  block holds the digits; the zero byte is the adapter's.
- C3: the timer is stepped in place (K5 point 7), the lift is written
  from the stepped timer, and only then the fade and the state change
  follow.
- C4: `end` is called on every path; the text's block is read only when
  the string is drawn.
- C6 passes the three coordinates truncated to integers (`truncate_to_i32`,
  R-4.5b) and C5 turns them back into floats: the popup stands at whole
  units.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `ScoreDisplay1581.value`, `.flags`, `.color_id`, `.unk_54`; `actorData[6]` | `points`, `options`, the view `gradient`, the view `viewer`, `lift` |
| state numbers 1, 2 | `BOBBING`, `RISING` |
| the functions | §5 |
| tracks 0xE and 0xF | constants of the file: `GAIN_JINGLE`, `LOSS_JINGLE` |

Vocabulary: the **score popup** (5-0 N19), its **viewer**, its **lift**.

## 9. For the specification and the adapter

- The hooks as entries with the overlay loaded (5-0 §9): the actor with
  its local block (the three fields; other bytes random), `target_pitch`
  and `target_yaw` as words with specials -1, 0, 3 and a bit pattern of a
  signalling NaN (Q-5-4), the timer with the bands 0, just above 0, the
  frame's delta, 0.8.
- C2: points 0, 1, -1, 9, 10, `i32::MAX`, `i32::MIN`; options 0, 1, 2, 3.
- C3: state numbers 0, 1, 2, 3 (no case for 0 and 3).
- C4: the viewer equal to and different from the pane's player; the
  projection's two flags in all four combinations; coordinates at 0,
  319.9, -0.5, 3.0e9 (the stop).
- Stubs: the font's functions, the pane, the projection, the colour, the
  spawn (an actor object), the deferred push (the hook as a callback
  value).
- Unit tests: the descriptor's slots; `spawn_deferred` against `spawn`.
- The runner: a kind's hook as an entry with a data block is the trial's
  open point (5-0 §3.9, point 2); C2 creates the block, C4 reads it.

## 10. Considered and rejected

- **The text derived at draw time from the points (no block):** the
  original allocates and fills the block in the first update; the block
  is the actor's state (R-block) and the draw reads it.
- **`viewer: Option<PlayerSlot>` at the entry points:** a caller passes
  numbers outside the slots [O5].
- **The popup in the core beside `MinigameWorld`:** Q-5c6-4.
- **`options: bool`:** the word is stored as it comes [O1].

## 11. Open questions

Q-5c6-2 (`show_score`'s signature), Q-5c6-4 (the crate) of `minigame.md`;
5-0's Q-5-4 (the two integers in the actor's floats).

## 12. Checks

- [x] All 6 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled; the stopping
      inputs named.
- [x] Thresholds: the timer's bands (§9).
- [x] No pointer into a table.
- [x] Sentinels and flags cite O1, O4, O5.
- [x] No `&mut` output.
- [x] No duplicate type; the actor's fields under 4a's and 5-0's names.
- [x] No function over 80 lines; `spawn` has seven parameters (the
      original's, a deferred call's words).
- [x] Names; ROM content (the descriptor); no values, bodies, C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: whether the harness can give a kind's case a data
      block (5-0's trial); what `func_800D3DA4` is beyond its use here.
