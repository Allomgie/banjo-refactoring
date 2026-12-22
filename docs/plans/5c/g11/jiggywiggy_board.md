# Plan: `subsystems::minigame::jiggywiggy_challenge`, the picture, cursor and highlight (from `ch/jiggy/gamenew.c`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-11 (2026-12-22):** §2 names in full (the TU's 42
> functions: 22 here, 20 in `jiggywiggy_challenge.md`, none in both);
> §2.1 gives main's items of the calls; entry 2 is reached through
> `bt_render`'s `ProbeEnvironment::update_jiggy_game` and entry 1 through
> `MinigameWorld::jiggy_challenge_hook` (no `PostFrameHook`). Record
> `claude-workspace/wave5/coord/plancheck/PC_5c-11.md`.

Group 5c-11; the group's section §0 and the questions Q-5c11-1..8 are in
`jiggywiggy_challenge.md`. This plan covers the other 22 functions of
`gamenew.c`: the per-frame step of the pieces, the board's draw into an
off-screen picture (render-to-texture, ARCHITECTURE §4.8), the spawn of
the three kinds (entry 1), the post-frame pixel patch (entry 2), the
cursor kind (entry 3) and the highlight kind (entry 4). F ids continue
the module's numbering.

## 1. Summary

The puzzle is drawn into a 160×128 off-screen buffer that the room's
model shows as a texture: the board draws two fixed models, the
highlight's cell model, the board's own model (the 20 pieces as model
parts, placed each frame by the step), then the cursor sprite, and asks
which tray place or cell the cursor's tip is nearest. The cursor is a
hand moved by the stick with acceleration; A picks and places, B drops,
C-left/C-right turn (only once every world is open). The highlight lights
the cell under the cursor; the board lights the tray piece under it.
After the frame, entry 2 copies a few pixels of the frame buffer onto
their right neighbours to hide seams (per screen mode).

## 2. Contract (ids C)

Cursor data block 0 is `CursorData` (T17), its local block `CursorLocal`
(the offset, words 1 and 2). The highlight's data block 0 is
`HighlightState` (T18). `partner` (+0x3C) of the cursor and the highlight
is the board's marker.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `func_80800CC0_chjiggygamenew` step the pieces (~320 lines) | block | the model's part handle (`part_handle(actor, 0x3C)`); none → return; `reset_parts`, `set_part_scale(1.0)`; per piece by state: SOLVED (scale 1, no turn, origin); DEALING (`count_down(timer)` → C25-of-challenge(SKIP_DEAL); progress `remap(timer, 2, 0, 0, 1)`; tray point minus the cell's point, x −= sin(progress × 180) × (100 + 10 × deal); scale 0.75); IN_TRAY (hovered = tray place + 1 and the cursor pointing → timer 0, C25(0x12C)); SHOWN_HOME (count down → C25(RESET), C21; or crossing 0.75 → C21; progress `remap(timer, 1.5, 0, 1, 0)`, the slide); IN_TRAY_SETTLED (step 0.2 → timer 0, not hovered → C25(SKIP_DEAL); the pulse scale); 0xF018 (to the tip; step → C25(0x470)); 0 (held: at the tip, scale 1.1); TURNING_RIGHT, TURNING_LEFT (step 0.2 → C25(0x470), rotation ∓ 1 with only the ≥ 4 wrap; the turn angle); 0x32D4 (back to the tray; → C25(SKIP_DEAL)); 0xB825 (into a wrong cell, x −20 × progress; → C25(0x19C)); WRONG_CELL (in its cell, x −20); 0xB41D (from the tip to a wrong cell; → C25(0x470)); 0xE825 (fade away; → C25(RESET)); then `scale_vec(pos, 0.01)`, the part's translation, rotation (rotation × 90 plus the turn), scale, by the piece's model part (ROM) | an unknown state leaves pos, scale, rotation and alpha from the previous piece (uninitialised for the first; outside the domain); TURNING_RIGHT can leave rotation at −1 (no < 0 wrap; the next ×90 is −90) | the 15 codes (T4 + N1) | – | – |
| C2 | `func_80803668_chjiggygamenew` cursor draw (called by C3) | cursor | project the position to screen (+0x20); size := scale × 650; `scissor_rect(x − size/2, y − size/2, size, size)` (4 float-to-int); standard draw; tip := ROM tip A (POINTING) or B, plus the position; project the tip (+0x18) | **stop points**: the four conversions (O9: a NaN projection) | – | – | – |
| C3 | `func_808024F0_chjiggygamenew` board draw | board, its blocks | off-screen buffer and trip kind 1 (`func_800A9CD0`) or return; `begin_offscreen_view` (C10) → scale; two fixed models (0x866, 0x865) at the origin; two raw other-mode commands; the highlight (C16) when linked; `end_shading`, `begin_shading` (`func_800E7C28`, `func_800E7CF4`); segment 6 := the buffer; `set_scale(board, scale)`; standard draw; two other-mode commands; C2; hovered := C9; `end_offscreen_view`; phase OPENING or DEALING → `fxkern` text: alpha 255 (OPENING) or `remap(remaining, 2, 0, 255, 0)` as i32; `text_alpha`, the font 0xC26, scale 1.1; the non-empty lines centred (x = 0x78 − count/2 × 25, step 25) | **stop point**: the alpha's conversion (O9); the raw commands as typed `Command`s (I3) | phases | display-list commands | the commands' bytes (typed) |
| C4 | `func_80801CE8_chjiggygamenew` board's tray highlight | block | target := hovered − 1; the cursor pointing (F50); per piece: lit := target = its tray place and pointing and F27; changed → G4: lit → fade to colour B over 0.1, else to A over 0.3 | – | – | – | – |
| C5 | `chjiggygamenew_entrypoint_3` | – | descriptor `D_80803E50` (cursor 0x1E2): update F44, alternative update `func_80102EC0`, draw `func_8010A730` (4a's; the visible cursor is drawn by C3 through C2), on-remove F45, first update F43, spawn `func_80107C2C` | – | – | registry row | – |
| C6 | `func_80802F3C_chjiggygamenew` cursor update (~130 lines) | cursor | states 7, 8 → return; board not PLAYING (F38) → return; not PLACED: stick axes (`stick_axis(x, 7, 0x3B)`, `(y, 7, 0x3D)`); per axis: 0 or a sign change → acceleration 1, else × (1 + abs(axis × 0.1)); previous := axis; offset y += axis_y × dt × 150 × acc_y, x likewise; clamp y −100..110, x −135..154; position := origin + offset. States 2..4 and all worlds open: C-left newly → sound 0x487 at 0.9, TURNING_LEFT, F25a; C-right newly → 0x487 at 1.0, TURNING_RIGHT, F25b. hovered := F29. **POINTING**: hovered 1..40, A newly → F22(hovered − 1) ≠ None → selected := hovered − 1; `FromTray` → `start_jingle(0x2F)`, else sound 0x47F; HOLDING; **F22 again** (Q-5c11-7). **HOLDING**: B newly → DROPPED, F23, `start_jingle(0x30)`, selected −1; else hovered 21..40 with A newly → F24(hovered − 21): Right → 0xE, selected −1, PLACED; Wrong → 0xF, selected −1, POINTING; Refused → 0xF; then `schedule(0.25, StartTrackAt(value, 0x6590))`. **TURNING_\***: animation done → HOLDING. **DROPPED** → POINTING. **PLACED**: quick sound (ROM script, 0.5); done → POINTING. Then previous buttons := buttons | the C's clamp `MIN` then `< low` (I4) | states 1..8; buttons A 0x8000, B 0x4000, C 2, 1 | pad stub | – |
| C7 | `func_80802E80_chjiggygamenew` cursor first update | cursor | pad read; origin := position; scale 0.18; the three model offsets (+0x44 59, +0x4C 63, +0x48 −6); accelerations 1; selected, hovered −1; previous buttons := the pad's; previous axes 0; `fade_in(actor, 0xB9)` | – | – | – | – |
| C8 | `func_80803564_chjiggygamenew`, `func_8080356C_chjiggygamenew`, `func_80803598_chjiggygamenew`, `func_808035C4_chjiggygamenew`, `func_808035FC_chjiggygamenew`, `func_8080363C_chjiggygamenew` | cursor | nothing; `set_state(SULKING)`; `set_state(CHEERING)`; tip (copy); tip on screen (copy); state = POINTING | – | – | – | – |
| C9 | `func_808019E0_chjiggygamenew` hover search | board | the tip on screen (F49); the hover rectangle of the screen mode (ROM, `widescreen_enabled`); inside → nearest of the 20 cell points (squared screen distance, the first of equals) → `Cell(i)`; else nearest tray point → under 625 → `Tray(i)`, else `Nothing` | – | – | – | – |
| C10 | `func_80802464_chjiggygamenew`, `func_808024C8_chjiggygamenew` | – | `begin_view(list)`, `set_clip(50, 2000)`, `set_eye(ROM)`, `set_rotation(ROM)`, `apply_view`, `push_view(list)`; returns the ROM scale. `end_view`, `push_view(list)` | – | – | – | – |
| C11 | `func_80801CB0_chjiggygamenew` | block | the piece in IN_TRAY or IN_TRAY_SETTLED | the unused first argument | – | – | – |
| C12 | `chjiggygamenew_entrypoint_1` spawn | – | spawn point := origin; board := `spawn_at(0x1DF, point)`; cursor := `spawn_with_parent(0x1E2, ROM point, board)` (the original's pointer argument rewritten: look the board up again, D-27); links board ↔ cursor (+0x3C both); highlight := `spawn_with_parent(0x1DE, board's position, board)` (look up again); board +0x34 := highlight's marker, highlight +0x3C := board's; marker word +0x12 := (old & 1) \| 2 on the three; `func_800EC828` three times | – | – | – | – |
| C13 | `chjiggygamenew_entrypoint_2` | the frame buffer | `frame_buffer()`; widescreen → 7 pixels, else 10 (ROM pairs x, y): pixel (x + y × 0x130) := its left neighbour | – | the pairs inside the buffer | – | – |
| C14 | `func_8080377C_chjiggygamenew` highlight update | highlight | the model loaded (`unk7C_12` and +0x90): `kind_latch` clear → G4 on all 20 parts (B → A, 0.0), latch; hovered cell := F29 − 0x15; per cell lit := cell = it; changed → G4 (A → B 0.05, or B → A 0.2) | the subtraction gives −21 for `Nothing` (no cell lit) | – | – | – |
| C15 | `chjiggygamenew_entrypoint_4` | – | descriptor `D_80803EBC` (0x1DE): update C14, alternative update `func_80102EC0`, draw `func_8010A730` (4a's), spawn `func_80107C2C`; the picture's draw is C16, called by C3 | – | – | registry row | – |
| C16 | `func_80803928_chjiggygamenew` highlight's off-screen draw | – | the buffer → segment 6 := its physical address; standard draw | the int function without a return (no caller reads it) | – | – | – |

O9: C2, C3. Exceptions to O6/O7: none (F48, F49 return the C's out
values).

### 2.1 Main items of the calls (plan check 5c-11, 2026-12-22)

Reach as in the challenge plan's §2.1 (rule 19a; services trait
`JiggywiggyServices`, shared by both plans of the module).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `part_handle(actor, 0x3C)` (C1) | `func_8010262C` | `actors::framework::animation::posing::bone_overrides_of<W: ActorWorld + ModelRenderWorld>` | services `bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>` |
| `reset_parts`, `set_part_scale`, the part's translation, rotation, scale (C1) | `func_800E0ACC`, `func_800E0AF0`, `func_800E0AFC`, `func_800E0B8C`, `func_800E0C20` | `bt_render::model::bone_overrides::BoneOverrideList::{reset, set_weight, add(OverrideKind, bone, weight, value)}` (the three aliases on `add`) | direct on the list |
| `count_down`, the steps (C1) | `func_800D90A4`, `func_800D91EC` | `bt_core::time::FrameTime::{step_timer_or_expire, count_up_to_limit}` | direct |
| `remap`, the eased slide, lerps, sine (C1) | `func_800F10B4`, `func_800F12D4`, `func_800F1214`, `func_800EFE50`, `func_80013970` | `scalar::{remap_clamped, remap_cosine_eased, lerp}`, `geometry::lerp`, `trig::sin_degrees` | direct |
| `scale_vec`, vector set/sub/add (C1, C3, C12) | `func_800EF334`, `func_800EFA4C`, `func_800EFB24`, `func_800EE780`, `func_800EF04C` | `vec3::{scale_assign, set, subtract, add, add_assign}` | direct |
| project to screen (C2, C9) | `func_800E4140` | `bt_render::camera::current::is_on_current_screen(slots, world) -> (bool, [f32; 2])` | services `is_on_current_screen(&mut self, world: &Vec3) -> (bool, [f32; 2])` |
| hover rectangle by screen mode (C9) | `_glglobalsettings_entrypoint_3` | `progress::global_settings::widescreen_enabled` | `ProgressWorld::widescreen_enabled` |
| off-screen buffer (C3) | `func_800E81D0` | `bt_render::gfx::offscreen::OffscreenTarget::image() -> Option<ImageHandle>` | services `offscreen_image(&mut self) -> Option<ImageHandle>` |
| trip kind 1 (C3) | `func_800A9CD0` | `SessionWorld::special_sequence() -> u8` | `SessionWorld` |
| `begin_offscreen_view`, `end_offscreen_view` (C10) | `func_800E41CC`, `func_800E3C8C`, `func_800E3BAC`, `func_800E3C30`, `func_800E3CE8`, `func_800E44FC`, `func_800E4208` | `bt_render::camera::current::ViewContext::{save, load_perspective, restore}`, `bt_render::camera::view::View::{set_clip_range, set_position_from, set_rotation_from, rebuild}` | services over the world's current view |
| `end_shading`, `begin_shading`, the depth clear (C3) | `func_800E7C28`, `func_800E7CF4`, `func_800E7DE4` | `bt_render::gfx::frame::FrameState::clear_depth_image`, `set_color_image`, `clear_depth_rectangle` | services of those names |
| model draws, render mode, asset (C3) | `func_800DE498`, `func_800DF830`, `func_800D674C` | `bt_render::model::draw::ModelDraw::draw`, `DrawSettings::set_render_mode`, `bt_assets::cache::aged::AssetCache::get` | services |
| `set_scale`, standard draw (C3) | `func_80102FDC`, `func_80101870` | `Actor::set_scale`; `actors::framework::model_draw::set_standard_draw<W: DrawWorld + ManagerWorld>` | direct; services `set_standard_draw` |
| `fxkern` text, alpha, font (C3) | `_fxkern_entrypoint_1..3`, `func_800B8C8C`, `func_800B8CE0`, `func_800E71B8` | `bt_render::sprite::kerned_text::KernedText::{print_centered, reset, set_scale}`, `bitmap_font::TextStyle::{set_alpha, set_gradient_asset}`, `bt_assets::text::skip_alternate_marker` | services over the world's text style |
| segment 6 := the buffer (C3, C16) | `osVirtualToPhysical` | `bt_render` command `Address::Dynamic` (I3) | – |
| G4 `fade_part` (C4, C14) | `func_8010649C`, `func_800EDE54` | `world::mesh_fx::MeshFx::find_controller`, `ControllerEffect::start_color(from, to, duration)` | services `mesh_fx_mut(&mut self) -> &mut MeshFx` (`world::mesh_fx::MeshFxState`'s name) |
| descriptor hooks (C5, C15; challenge C12) | `func_80102EC0`, `func_8010A730`, `func_80107C2C` | `Actor::do_nothing`, `draw::draw_nothing`, `spawn::construct_actor` | direct |
| `stick_axis` (C6) | `func_80015D60`, `func_800169A8` | `bt_input::controller::InputState::{normalise_stick_axis(stick, dead_zone, upper), game_pad}` | services over the input state |
| sounds 0x487, 0x47F (C6) | `func_800C3E88`, `func_800C3F14` | `bt_audio::sfx::Sfx::{play_default, play_with_pitch}` | services `play_default(&mut self, sound: i32)`, `play_with_pitch(&mut self, sound: i32, pitch: f32)` (the port items' names; `SoundWorld` has neither) |
| `start_jingle` (C6) | `func_800FC660` | `Music::start_track_at` (the `func_800FC660` wrapper) | `MusicWorld::start_track` |
| `schedule(0.25, StartTrackAt(value, 0x6590))` (C6) | `func_800C9E20` + `func_800FC63C` | `TimedQueue::schedule(0.25, TimedCall::TwoArgs(start_track_at_now::<W>, [value, 0x6590]))` (challenge §0.2) | `EngineWorld::timed_calls_mut` |
| `dt` (C6) | `func_800D9004` | `FrameTime::unclamped_delta` | direct |
| animation done (C6) | `func_80101DDC` | `animation::playback::is_stopped` | services (`AnimationWorld`) |
| cursor `set_state` (C8) | `func_80102424` | `animation::playback::play_animation<W: AnimationWorld + EngineWorld>` | services `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` |
| quick sound (C6) | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at<W: AnimationWorld + SoundWorld>` | services `play_one_shot_at` (main's name, `interactables::battery`) |
| `fade_in(actor, 0xB9)` (C7) | `_subaddiefade_entrypoint_1` | `Actor::set_alpha_and_stop_fade(alpha)` (`kit::fade`) | direct |
| `spawn_at`, `spawn_with_parent` (C12) | `func_80108474`, `func_80108528` | `actors::framework::spawn::spawn_at_point` (both aliases; the board looked up again after each, D-27) | direct |
| `func_800EC828` (C12) | `func_800EC828` | `actors::framework::markers::Markers::step_number_back` | direct |
| `frame_buffer()` (C13) | `func_80014F00` | `bt_render::gfx::frame::FrameEnvironment::frame_buffer() -> ImageHandle` (core: `FrameImageWorld::frame_buffer_image`); no pixel access on main (missing M5) | services `frame_pixels_mut` (M5) |
| actor by marker, local block | `func_80106790`, `func_80100094` | `Actors::of_marker`, `Actor::local_data` | direct |

Entry 1 (F16 `spawn_puzzle`) is the core's
`MinigameWorld::jiggy_challenge_hook(&self) -> DeferredHook<Self>`: its
type is `fn(&mut W, &[u32])` (`actors::framework::deferred`), pushed
with no words by `auto_spawn` in special sequence 1. Entry 2 (F17
`patch_frame_pixels`) is called by `bt_render::occlusion` through
`ProbeEnvironment::update_jiggy_game(&mut self)` while flag 0xD4E or
0xD4F is set; the concrete world forwards it.

## 3. State (ids T)

- **T1 `JiggywiggyData`** (`Content::minigames.jiggywiggy_challenge`,
  ROM): the cells' points and the tray points (20 each), the pieces'
  model parts, the two hover rectangles, the two pixel lists, the
  cursor's spawn point, its two tip offsets and quick-sound script, the
  highlight's two colours and the board's two, the off-screen view (eye,
  rotation, scale). No variables.

## 4. Types (ids T)

T16 `CursorLocal` (`offset: Vec3`, x unused), T17 `CursorData` (0x44
bytes: origin, tip, tip on screen, on screen, selected, hovered,
accelerations, previous buttons, previous axes), T18 `HighlightState`
(`lit: [bool; 20]`), `BoardView`, `PixelPatches`, `HoverTable`; the
cursor's states N4 (`POINTING` 1 .. `SULKING` 8, `AnimationIndex`).

## 5. Functions (ids F)

| Id | Original | Rust item | fixed / pref |
|---|---|---|---|
| F16, F17 | entry 1, entry 2 | `spawn_puzzle`, `patch_frame_pixels(frame)` | pref |
| F27, F28 | `80801CB0`, `80800CC0` | `pieces::in_tray`, `step_pieces` | pref |
| F34 | `808024F0` | `board::draw` | fixed (hook) |
| F39..F42 | `80801CE8`, `808019E0`, `80802464`, `808024C8` | `board::highlight_hovered_piece`, `hover_search`, `begin_offscreen_view`, `end_offscreen_view` | pref |
| – | entry 3 | `cursor::cursor_entry`, `cursor_info` | fixed |
| F43..F45 | `80802E80`, `80802F3C`, `80803564` | `cursor::first_update`, `update`, `on_remove` | fixed |
| F46..F51 | `8080356C`, `80803598`, `808035C4`, `808035FC`, `8080363C`, `80803668` | `cursor::sulk`, `cheer`, `tip`, `tip_on_screen`, `is_pointing`, `draw` | pref |
| – | entry 4 | `highlight::highlight_entry`, `highlight_info` | fixed |
| F52, F53 | `8080377C`, `80803928` | `highlight::update`, `draw_offscreen` | fixed, pref |

F28 (~320 lines) is split: one `step_piece` per state group returning
(position, rotation, scale, alpha) — dealing and showing home; tray;
held and turning; wrong cells; fading — and the part write
(`place_part`) shared. F44 (~130 lines): `steer`, `axis_step`,
`handle_turn_buttons`, `handle_pointing`, `handle_holding`. G4
`highlight::fade_part`.

## 6. The cut

`jiggywiggy_challenge.rs` (F16, F17, T1), `pieces.rs` (F27, F28),
`board.rs` (F34, F39..F42), `cursor.rs` (entry 3, F43..F51, T16, T17,
N4), `highlight.rs` (entry 4, F52, F53, T18, G4).

## 7. Idioms

- **I1.** C1's step returns the four values from each arm; an unknown
  state is outside the domain (`unreachable!` with the code: the codes
  come from the ROM).
- **I2.** C12's spawns with a parent rewrite the caller's board pointer
  in the original (a spawn may move actors); the port looks the board up
  again by marker after each spawn (D-27).
- **I3.** C3's other-mode and segment commands are typed `Command`s of
  `bt_render` (set segment 6 with the buffer's address as
  `Address::Dynamic`); the buffer is `bt_render`'s render target
  (Q-5c11-3). Plan check 5c-11: main's `gfx::display_list::Command` has
  no raw other-mode variant; the two other-mode words become the typed
  commands of their fields (`SetCycleType`, `SetTextureFilter`,
  `SetTextureLut`, `SetTexturePerspective`, `SetPipelineMode`,
  `SetColorDither`, `SetAlphaCompare`, `SetRenderMode` as the words
  hold), compared as commands (§9).
- **I4.** C6's clamps: `let y = y.min(110.0); if y < -100.0 { -100.0 }
  else { y }` (min first; a NaN stays NaN as in the C).
- **I5.** C13's frame buffer is `&mut [u16]` (the services method of
  missing item M5; plan check 5c-11: was "from the post-frame hook"; the
  call comes from `ProbeEnvironment::update_jiggy_game`, §2.1); the
  width 0x130 is a code literal.

## 8. Names (ids N)

N4 the cursor's states; N5 the buttons (A 0x8000, B 0x4000, C-left 2,
C-right 1); sounds 0x487 (turn), 0x47F (pick from a cell); jingles 0x2F,
0x30; the scheduled track values 0xE (right), 0xF (wrong) with 0x6590;
models 0x865, 0x866; the font 0xC26; the part base 0x190; the model's
part handle 0x3C.

## 9. For the specification and the adapter

- `CursorData`, `HighlightState` as `[[state]]`; the board's T8 as in
  the challenge plan.
- C1: each of the 15 codes; the 0.75 crossing of SHOWN_HOME; a rotation
  of −1 after TURNING_RIGHT.
- C2, C3: NaN projections and remaining (the conversions, O9).
- C3, C16: callbacks through I19 (`callback = true`) for the draws of
  other kinds; the display list compared as commands.
- C6: stick values 0, sign changes, the clamps; each button edge.
- C9: points on the rectangle's edges; distance 625.
- C13: both screen modes (the frame buffer stub).

## 10. Considered and rejected

- One kind with three roles: the TU has three descriptors (§4.14).
- The pieces as actors: they are parts of the board's model.

## 11. Open questions

- **Q-5c11-17 (against `bt_render`, with Q-5c11-3).** C1's part
  functions (`func_8010262C`, `func_800E0ACC`, `func_800E0AF0`,
  `func_800E0C20`, `func_800E0AFC`, `func_800E0B8C`) and the view
  functions of C10 are in no plan read by this group. Recommended: the
  model owner names them; the stand-ins are provisional.
  **Answered (2026-12-12, P4-04):** the coordinator names the owner (the
  `bt_render` model owner); the owner's name wins at port time, the
  porter renames (wave-4 change: work item W-20).

## 12. Checks

- [x] every function has a row and an F id (22)
- [x] stop points: C2, C3
- [x] no random draws
- [x] raw values named (the pixel index, the −21 of C14)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate; `cargo check` clean

> **Coordinator (2026-12-22, D-W5-94, provisional):** M4, the frame-buffer pixel access of entry 2, is a narrow services method of this unit; `bt_game`'s answer stays a generated stand-in until wave 6's host work.
