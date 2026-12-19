# Plan: bt_game::session::attract (from overlays/gs/attract.c, overlays/ch/attract.c; decomp dd255b2)

Shared questions and the group report: `session.md`.

## 1. Summary

The attract mode (N9): when the title waits, the ticker (4d) starts a
playlist of demos; each demo is a special sequence of kind ATTRACT_DEMO
(or, for an entry marked so, a plain warp) on its map with its recorded
input and start transformation; a timer cues banners (screen-space
models that show, blink and fade: the banner kind of `ch/attract.c`); a
start press or the end of the recorded input moves to the title or the
next demo. Shape: the sequencer's functions over `Session::attract`
(T13), the playlists as ROM rows, the banner as a kind of `bt_game`
(5-0 K2/K3: descriptor, hooks generic over the world, its rows ROM
content), the banner's start deferred through the framework's deferred
calls.

## 2. Contract (ids C-A…)

"AT" is `Session::attract` (`D_80135470` = `D_8013546C` + 4). No stop
points; no wraps (the next demo wraps by comparison, not arithmetic).

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-A0 | gs ep0 → `special_sequence::start` (kind 2) | w AT.timer := 0 | – | – | – | `start_attract_demo` |
| C-A1 | gs ep1 → `special_sequence::update` (kind 2) | r/w AT.timer; r AT.playlist, AT.demo; r the playlist's and the demo's cue flags | `main_is_idle`, [idle] `unclamped_delta`; per cue crossed this frame, in the C's order (late playlist cue, early playlist cue, demo cue): C-A13 with the cue's step (the late cue's step depends on `controller_error`); [`main_is_idle` again and `start_hold_frames_when_ready(0)`] `return_from_special_sequence` | – | – | a cue fires when the timer reaches its threshold this frame (old below, new at or above); `main_is_idle` is called twice |
| C-A2 | gs ep2 → `special_sequence::draw` | – | – | – | – | empty; the K&R parameter is never read |
| C-A3 | gs ep3 → `special_sequence::handle_end_request`, C-A5 | r AT.demo, the playlist's demo count | `is_pending`; [no warp pending] C-A7(next, 0 after the last) | – | – | `next_attract_demo` |
| C-A4 | gs ep4 → `game::start_game` | w AT.playlist := none | – | the "none" value (one past the playlists) | – | `clear_attract_playlist` |
| C-A5 | gs ep5(playlist) → 4d ticker (`start_attract_mode`; committed `TickerServices::leave_attract`) | r/w AT | `is_pending`; [no warp pending] [widescreen] playlist := the widescreen playlist; [changed] C-A6; `Music::stop_theme`; `prepare_special_sequence`; `set_special_sequence_return(the playlist's return map and entrance)`; C-A3 | – | playlists 0, 1 | – |
| C-A6 | `func_80800274(playlist)` → C-A5 | w AT.playlist, AT.demo := the playlist's demo count | – | low byte | playlists | so that C-A3 starts at demo 0 |
| C-A7 | `func_808002A4(index)` → C-A3 | w AT.demo | [entry marked as plain warp] `request_warp_with_reset(its map, the C's entrance, 1)`; else `set_start_transformation(entry's)`, `start_special_sequence(ATTRACT_DEMO, entry's map, entry's demo)` | low byte | demos of the playlist | the entry's demo byte is signed: negative = plain warp |
| C-A8 | ch ep0 → the kind registry (`markersDll`) | – | – | – | – | `banner_info` (5-0 K2) |
| C-A9 | `func_8080000C` → the descriptor (first update) | – | – | – | – | merged into 4a's empty hook (§5) |
| C-A10 | `func_80800014(actor)` → the descriptor (update) | r/w the actor (yaw, timer, phase, alpha via fade); r the banner row | [spin speed nonzero] yaw += speed × `delta`; [not fading and `step_timer(timer)` expired] by phase: HIDDEN → `start_fade_in` (row fades in) or `set_alpha_and_stop_fade(full)`, timer := shown time, phase := SHOWN, `play_animation(kind_state)`; SHOWN → [hidden time nonzero] `start_fade_out` (row fades out) or `set_alpha_and_stop_fade(0)`, timer := hidden time, phase := HIDDEN; else `start_fade_out_and_delete` (row fades out) or `mark_for_deletion` | – | – | §7 for the two phases; stores before `play_animation` keep the order (O7) |
| C-A11 | `func_80800204(actor, list)` → the descriptor (draw) | r the actor (yaw, alpha, position, scale, model) | [yaw nonzero] `set_extra_rotation(0, yaw, 0)`; `set_env_alpha(alpha)`; `set_pre_draw_hook(the standard pre-draw, actor)`; `ModelDraw::draw_in_screen_space(position, 0, scale, none, widescreen, prepare_model_override(model))` | – | – | the model draw writes the list: runs for real (§6.9) |
| C-A12 | `func_808002AC(actor, message, argument)` → the descriptor (message) | w the actor from its row (model, state, timer, scale, render mode, position, spin speed, phase) | [message ACTIVATED] `set_model(row's model)`, `play_animation(row index)`, [row fades in] `start_fade_in`; answers 1; else 0 | – | – | the reply is the hook's return (stage F) |
| C-A13 | ch ep1(step) → C-A1, 4d ticker (`show_attract_banner`; committed `TickerServices::start_attract`) | – | `DeferredCalls::push(C-A14, [step])` | the step as a word | steps 0..3 | – |
| C-A14 | ch ep2(step) → the deferred call | – | `spawn_at(banner actor id, the origin, 0)`; [spawned] instance number := step + 1, marker kind := 1; `Markers::step_number_back` | – | steps 0..3 | the spawn point is a `.bss` point never written: the origin (P2-06) |

15 functions: gs ep0..ep5 (6), two gs helpers, ch ep0..ep2 (3), four ch
hooks.

**Exceptions.** O6, O9: none. O7: C-A10's stores before
`play_animation`, C-A12's stores in the C's order (model, animation,
timer, scale, render mode, fade, position, spin, phase). [D]: C-A2's
unused K&R parameter (dropped).

## 3. State

| Original | Rust | Rule |
|---|---|---|
| `D_8013546C` +0x00 (word) | **not attract state**: the framework's next marker number, reset by `func_800EBB5C` (`Markers::reset_numbers`, 4a/4b, `core2/1EC4CC0.c`) | answers 6-0 T13's L1 item: no field here |
| +0x04 | `Attract::playlist: u8` | O4 raw (one past the last = none), T13 |
| +0x05 | `Attract::demo: u8` | O2 |
| +0x08 | `Attract::timer: f32` | seconds since the demo started (paused while a transition covers the screen) |
| `D_80800490` (two playlist rows) and their entry arrays (6-byte rows) | `SessionData::attract: AttractData` | K6 |
| `D_80800468` (five banner rows of 28 bytes; row 0 unused, a banner's row is its step + 1) | `AttractData::banners: Vec<BannerRow>` | K6 |
| `D_808004F4`, `D_80800440` (the banner's descriptor and animation table) | `KindData` read by the registry walk (5-0 K2/K7) | K6 |
| `B_80800540` | const origin (`SPAWN_POINT`) | P2-06 |
| actor +0x54 | `target_yaw` (4a) as the spin speed | 5-0 fact table (the kind says so) |
| actor +0x58 | `timer` (5-0) | – |
| actor +0x70 bits 15..10 | `kind_state` (4a) | – |
| actor +0x74 bits 15..7 | `instance_number` (4a): the banner's row | – |
| actor +0x78 bits 15..14 | `render_mode` (4a) | – |
| actor +0x78 bits 23..20 (`unk79_4`) | **named here (L1)**: Q-61-10 | – |

## 4. Types

```rust
/// T13 [fixed, 6-0].
pub struct Attract { pub playlist: u8, pub demo: u8, pub timer: f32 }

/// T-A1 [fixed: ROM rows; names preferred].
pub struct AttractData {
    pub playlists: Vec<Playlist>,
    pub banners: Vec<BannerRow>,
}
pub struct Playlist {
    /// Where the attract mode returns to (the special sequence's return).
    pub return_map: MapId,
    pub return_entrance: u8,
    pub demo_count: u8,
    pub demos: Vec<DemoEntry>,
    /// Which of the two playlist cues it shows (bits, O2).
    pub cues: u8,
}
pub struct DemoEntry {
    pub map: MapId,
    /// The recorded demo's number; negative: a plain warp, no demo.
    pub demo: i8,
    /// The entry's own cue (bit, O2).
    pub cues: u8,
    pub start_transformation: TransformationId,
}
pub struct BannerRow {
    pub model: u16,
    pub fades_in: u8,   // O1 raw: the hooks test it
    pub fades_out: u8,  // O1 raw
    pub shown_time: f32,
    pub hidden_time: f32,
    pub scale: f32,
    pub x: i16,
    pub y: i16,
    pub spin_speed: f32,
    pub render_mode: u8,
}
```

- **T-A2 [fixed].** Constants of the code (named, no values here): the
  three cue thresholds, the cue bits, the widescreen playlist, the
  playlist "none", the banner's actor id, the plain warp's entrance, the
  late cue's two steps (with and without a controller error), the
  marker kind the spawn stores.
- **T-A3 [preferred].** The banner's phase (Q-61-10) as two constants
  `SHOWN` and `HIDDEN` of the 4-bit field.

## 5. Functions

| F | Original | Rust item | Trait | C |
|---|---|---|---|---|
| F-A0 | gs ep0 | `start_demo` | F3 `start_attract_demo` (R-up) | C-A0 |
| F-A1 | gs ep1 | `update_demo` | F3 `update_attract_demo` (R-up) | C-A1 |
| F-A2 | gs ep2 | `draw_demo` | F3 `draw_attract_demo` (R-up) | C-A2 |
| F-A3 | gs ep3 | `next_demo` | F3 `next_attract_demo` (R-up) | C-A3 |
| F-A4 | gs ep4 | `clear_playlist` | F3 `clear_attract_playlist` (R-up) | C-A4 |
| F-A5 | gs ep5 | `start_attract_mode` | F2 | C-A5 |
| F-A6 | `func_80800274` | `select_playlist` (private) | – | C-A6 |
| F-A7 | `func_808002A4` | `start_demo_entry` (private) | – | C-A7 |
| F-A8 | ch ep0 | `banner_info` (+ `banner_entry`) | registry (5-0 K2/K7) | C-A8 |
| F-A9 | `func_8080000C` | – | merged: the descriptor names 4a's empty hook (`func_80102EC0`) in `first_update`, with this alias | C-A9 |
| F-A10 | `func_80800014` | `banner_update` (private hook) | – | C-A10 |
| F-A11 | `func_80800204` | `banner_draw` (private hook) | – | C-A11 |
| F-A12 | `func_808002AC` | `banner_on_message` (private hook) | – | C-A12 |
| F-A13 | ch ep1 | `show_banner` | F2 `show_attract_banner` | C-A13 |
| F-A14 | ch ep2 | `spawn_banner` (the deferred hook) | – | C-A14 |

15 functions: 14 items, 1 merged (F-A9), none split, deferred or
dropped. Entry points fixed; private names preferred.

```rust
pub fn start_demo<W: SessionState>(world: &mut W);
pub fn update_demo<W: AttractWorld>(world: &mut W);
pub fn draw_demo<W>(world: &mut W);
pub fn next_demo<W: AttractWorld>(world: &mut W);
pub fn clear_playlist<W: SessionState>(world: &mut W);
pub fn start_attract_mode<W: AttractWorld>(world: &mut W, playlist: i32);
pub fn banner_entry<W: BannerWorld>() -> KindEntry<W>;
#[doc(alias = "chattract_entrypoint_0")]
pub fn banner_info<W: BannerWorld>() -> ActorInfo<W>;
fn banner_update<W: BannerWorld>(world: &mut W, actor: ActorIndex);
fn banner_draw<W: BannerWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList);
fn banner_on_message<W: BannerWorld>(world: &mut W, actor: ActorIndex, message: Message, argument: i32) -> i32;
pub fn show_banner<W: BannerWorld>(world: &mut W, step: i32);
fn spawn_banner<W: BannerWorld>(world: &mut W, words: &[u32]);
```

(The hooks' exact signatures are 4a's `ActorHook<W>`, `DrawHook<W>`,
`MessageHook<W>`, `DeferredHook<W>`; the scratch crate declares them with
stand-ins of those aliases.)

**`AttractWorld`** = `SessionState + SessionWorld` (the special
sequence's starters and return, `set_start_transformation` through
`FrontEndWorld`) `+ FrontEndWorld + BannerWorld` `+` 4b transit
(`is_pending`, `request_warp_with_reset`) `+ bt_render` (`main_is_idle`)
`+` frame time (`unclamped_delta`) `+ bt_input` (`controller_error`,
`start_hold_frames_when_ready`) `+` 4d settings (`WidescreenSetting::
enabled`) `+` music (`stop_theme`).
**`BannerWorld`** = 4a `ActorWorld` + the kit (fade, rotation,
animation, model, deferred calls, markers, spawn) + `bt_render`'s model
draw environment + frame time (`delta`, `step_timer`).

## 6. The cut

- **Files** [preferred]: `session/attract.rs` (the sequencer, F-A0..F-A7)
  and `session/attract/banner.rs` (the kind, F-A8..F-A14), both in the
  module `bt_game::session::attract` (the mapping gives both TUs that
  target).
- **The banner's two phases** (C-A10): one helper per phase
  (`end_shown_phase`, `end_hidden_phase`), each called when the timer
  expires and the actor is not fading.
- **The cues** (C-A1): one helper `crossed(old, new, threshold) -> bool`
  (the C repeats the test three times; O7: the three cues stay in the
  C's order, each tested on the same old and new timer).

## 7. Idioms

- C-A1's three "the timer reached the threshold this frame" tests are
  `old < t && t <= new` (order of the float comparisons as the original).
- C-A3: the next demo is `demo + 1`, back to 0 at the playlist's count
  (comparison, not modulo); C-A6 sets the demo to the count so that the
  first `next_demo` starts demo 0.
- C-A10's phase names: the C's 4-bit field holds 0 while the banner is
  shown (its timer counts the shown time; the message hook starts it so)
  and 1 while it is hidden; the transition from "hidden" to "shown"
  fades in (or sets full alpha) and re-plays the kind's state; from
  "shown" to "hidden" fades out (or sets zero alpha) when the row has a
  hidden time, else the banner ends (fade out and delete, or delete at
  once).
- C-A7: a negative demo number is a plain warp; `i8` keeps the sign.

## 8. Names

| Original | Name |
|---|---|
| `D_8013546C` + 4 | `Attract` (T13) |
| `D_80800490` (+ `D_80800493`, `D_80800494` linker views) | `AttractData::playlists` (`demo_count`, `demos`) |
| `D_80800468` (+ `D_8080046A`, `D_8080046C`, `D_80800470` views) | `AttractData::banners` (`fades_in`, `shown_time`, `hidden_time`) |
| `B_80800540` | `SPAWN_POINT` |
| gs ep0..ep5, `func_80800274`, `func_808002A4` | `start_demo`, `update_demo`, `draw_demo`, `next_demo`, `clear_playlist`, `start_attract_mode`, `select_playlist`, `start_demo_entry` |
| ch ep0..ep2, the hooks | `banner_info`, `show_banner`, `spawn_banner`, `banner_update`, `banner_draw`, `banner_on_message` |

Vocabulary: attract mode, playlist, demo, banner (N9), cue, step.

## 9. For the specification and the adapter

- **Layout:** AT ↔ `D_80135470` (+0 playlist, +1 demo, +4 timer); the
  word at `D_8013546C` is the markers' (not in this model). The banner
  actor: the 4a model with the named fields above.
- **Bands (C-A1):** for each threshold: old below and new below, old
  below and new equal, old below and new above, old equal (no cue);
  `main_is_idle` true and false (the timer does not move when false);
  `controller_error` 0 and nonzero; each cue bit set and clear.
- **Bands (C-A10):** the step timer expiring and not (stub
  `step_timer` answers); fading and not; hidden time zero and nonzero;
  `fades_in`/`fades_out` 0, 1 and another value (O1 raw); spin speed zero
  and nonzero.
- **Raw values:** playlist 0, 1, 2 (none: C-A1 and C-A3 are not called
  then); demo 0..count; the entry's demo byte negative, 0 and positive.
- **Stubs:** every callee at its address; `is_pending`, `main_is_idle`,
  `start_hold_frames_when_ready` (i32), `controller_error` (u8),
  `WidescreenSetting::enabled` (bool), `spawn_at` (a served actor or
  none, I17), `step_timer` (writes the timer, I16).
- **C-A11:** the model draw runs for real; the case gives a frame list
  (as `session_special_sequence.md` C-Q5).
- **Registry:** the banner's `KindData` is compared with the original's
  descriptor (5-0 K7 point 6).

## 10. Considered and rejected

- A field for the word at `D_8013546C` +0 in `Attract`: it is the marker
  counter's (§3).
- The banner's phase as `bool`: the field is 4 bits of an actor word
  other kinds may use differently; the constants name the two values the
  banner stores (Q-61-10).
- `func_8080000C` as a separate empty hook: identical to 4a's empty hook
  (§6.7 merge).
- Spawning the banner directly from `show_banner`: the original defers it
  (the deferred call's order with other deferred calls is observable).

## 11. Open questions

- **Q-61-10 (actor +0x78 bits 23..20).** The banner uses the 4-bit field
  the decomp calls `unk79_4` as its phase (0 shown, 1 hidden). 4a's flag
  view of +0x78 does not name these bits. Options: (a) a generic 4a view
  `kind_phase()` / `set_kind_phase(u8)` (4 bits, the kind's own small
  state) with the banner's `SHOWN`/`HIDDEN`; (b) a banner-only name.
  Recommendation: (a), added by this unit to 4a's view (R-up), because
  other kinds may use the same bits. Meanwhile (a).
  **Answered (2026-12-19):** (a), a generic view, but the live one: PS-1 already declared `PresentationFlags::kind_index` / `set_kind_index` (bits 23..20) in 4a's `flags.rs`. The banner's `SHOWN` / `HIDDEN` sit on it; no `kind_phase`, no R-up for it.
- **Q-61-11 (banner steps).** The four steps (0..3) select banner rows;
  the C does not say what each shows. Options: (a) `step: i32` raw (6-0
  F2); (b) named constants after a look at the models. Recommendation:
  (a) now, names when the banner is ported and its models are seen.
  Meanwhile (a).
  **Answered (2026-12-19):** (a), `step: i32` raw; names when the banner is ported and its models are seen.

## 12. Checks

- [x] 15 functions read, each once in §5.
- [x] Stops/wraps none.
- [x] Bands: C-A1 cues, C-A10 phases (§9).
- [x] O14: rows and indices; the descriptor through `KindData`.
- [x] O1/O2/O4 for every field.
- [x] No `&mut` output (the draw's list is §6.9's form).
- [x] No duplicate type (`MapId`, `TransformationId`, `Message`,
  `ActorInfo`, `KindEntry`, `DisplayList`).
- [x] No values, bodies or quoted C.
- [x] Declarations compiled (group report).
- Not checked: the order of the banner's deferred call against other
  deferred calls in a frame (trace test, B-4/B-5).
