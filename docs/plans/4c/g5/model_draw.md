# Plan: `actors::player::appearance::model_draw` (from `core2/1E6B900.c` (19 of 94); decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`. The block is
`model.md`'s `PlayerModel`.

## 1. Summary

The drawing of the player's model: the drawn yaw by the facing, the frame's
placement and transform, the pre-draw hooks that mark the model drawn, the
alpha with the invisibility's fade, the draw colour and lighting, the draw
of one model, of two (the second model posed and drawn beside), the split
draw by pane and zone (draw modes 1 to 3), the first person's arms, and
the detail model of model 0x607 chosen by the view's distance.

Shape: two `Player<W>` methods (no world); the rest are world functions
with the bound `DrawBounds` (the model's, the animation's, the gfx, view,
zone, lighting, the shadow's, the backpack's and the invisibility's).

## 2. Contract (ids C…)

Unless a row says otherwise: no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_800920F0`; C2 | `facing`, the player's yaw, `drawn_yaw` | – | [D] called without its argument (the player stays in `$a0`): the port takes `self` | each facing; FIXED leaves the yaw |
| C2 | `func_8009216C`, `func_80093ECC` (no caller); the draw | drawn yaw, roll, pitch; position, rotation, pivot, scale, offset | C1 | – [O6: returned] | – |
| C3 | `func_80092018` (update) | `transform` | the matrix stack (`EngineWorldAdditions`) | – | – |
| C4 | `func_80092224`, `func_80092234`; the pre-draw hooks (set by C7) | `drawn`, `points_filled` | – | – | – |
| C5 | `func_80092258`; AW (row 1118), C6 | `tint_enabled`, the tint's alpha or `alpha`; the component switch 0xC; the draw mode, the pane | while the switch is on: the part is 1 only in first-person draw mode with the current pane the player's (`current_pane`, `player_pane`), then `Invisibility::alpha(part)` | **stop point**: the scaled alpha goes from f32 to an unsigned word (`truncate_to_u32`, `PORTING_GUIDE` §6.1), then its low byte [wrap: `as u8`]; no store before the conversion. A factor above 1 wraps the low byte; a negative product gives 0 (above -1.0) or 0xFF (from -1.0, the word 0xFFFFFFFF); it stops only for a product of 2^31 or more. Not reachable in the game: the invisibility's alpha is kept in 0–1 | tint on / off; switch on / off; each draw mode; own pane and other |
| C6 | `func_800923A8`; C7, C9 | the tint, the alpha | `prepare_player_light`, `set_draw_distance_scale`, the points (with `with_points`), the render mode, `set_env_colour` | – | `with_points` both |
| C7 | `func_80092444` (the lifecycle's draw; AW row 1120) | the shadow link, `posed`, `buffer_flip`, `draws_backpack`, the second model | the shadow's two pending changes (helper), the animation's evaluation (`animation` F8, F36), the pose (helper), the pre-draw hook (Q-4c5-4), C6, `draw_model_with_pivot` (Q-4c5-6), the backpack's draw (`backpack`), or C10 for draw modes 1–3 | the order of the shadow's changes before the pose is behaviour | draw mode 0–3; second shown or not; backpack drawn or not |
| C8 | `func_8009375C`, `func_80093864`; C7, C10 | a slot's matrices, instance, alpha | `build_bone_matrices`, `set_packed_vertices_of_instance`, the draw | – | each slot |
| C9 | `func_80093E18`; C10 | the second model's `posed`, position, rotation | `current_pane`, `bind_view` with the player's first-person view, `load_perspective`; if the second is not posed: 4d's `first_person_pose(player, 1)`, `first_person_arms`, C8's pose of the second; then C8's draw of the second; the view bound back, `load_perspective` | – | posed or not |
| C10 | `func_80093AB8`; C7 | the pane, the view, the second model's zone | `current_pane`, `player_pane`, `bind_view`, what the pane draws (helper: nothing, unculled, culled), the visibility and zone test (helper: `sphere_is_visible`, `MapZoneWorld`), C8 per slot, C9 | the pane `None` (the original's -1) draws nothing | each draw mode 1–3; own pane and other; zone shown / hidden; the zone set present or not |
| C11 | `func_80093F30`, `func_80093F7C`, `func_80093FD4`; `model`'s C7 | `detail`; S1's detail rows | `is_dragon_kazooie`, the asset cache | – | model 0x607 and another; the map with and without a row |
| C12 | `func_80094070`; C7 | `detail.timer`, `detail.pending`, the view's position | `view_position`, the distance, `step_stream`, C13 | the distance against the row's distances: **thresholds** (bands, §9) | distances at each row's edge |
| C13 | `func_800941C8`, `func_800942D0`; C12 | `detail`; the row's memory column | `cancel_stream`, the cache; the heap's largest free block (`func_8001BDAC`; D-20: a world query), plus the row's memory while a detail is pending | the sum against a fixed size: a **threshold** (§9) | pending or not; the sum at the size, one below |

Exceptions: O6 — C2 returns the placement (`ModelPlacement`) and the
frame. O7 — four helpers of C7 and C10 (§6), none for a repeated block.

## 3. State (ids T…)

No state of its own: the model block (`model.md` T1), the detail rows (S1).

## 4. Types (ids T…)

- **T10 `ModelPlacement { position: Vec3, rotation: Vec3 }`** (C2's result).
- **T11 `PaneDraw { Nothing, Unculled, Culled }`**: C10's local (0, 1, 3)
  [O2: the three values the switch stores].
- **`DrawBounds`**: `ModelBounds + AnimationBounds + GfxWorld +
  GfxWorldAdditions + ViewWorldUse + MapZoneWorld + PlayerStatesUse +
  LightingWorldAdditions + ShadowBounds + BackpackBounds +
  InvisibilityBounds`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800920F0` | `Player::update_drawn_yaw(&mut self)` | ported | C1 | fixed |
| F2 | `func_8009216C` | `Player::model_placement(&mut self) -> ModelPlacement` | ported | C2 | fixed |
| F3 | `func_80093ECC` | `Player::model_draw_frame(&mut self) -> (ModelPlacement, Vec3, f32)` | ported (no caller) | C2 | fixed |
| F4 | `func_80092018` | `update_model_transform(world, player)` | ported (update) | C3 | fixed |
| F5, F6 | `func_80092224`, `func_80092234` | `mark_drawn`, `mark_drawn_with_points(world, player)` | ported (hooks) | C4 | fixed |
| F7 | `func_80092258` | `model_alpha(world, player) -> i32` (AW) | ported | C5 | fixed |
| F8 | `func_800923A8` | private `set_draw_colour(world, player, with_points: bool)` | ported | C6 | fixed |
| F9 | `func_80092444` | `draw_model(world, player, list)` (AW, the lifecycle's draw) | ported; helpers `pass_shadow_changes`, `pose_primary` | C7 | fixed |
| F10, F11 | `func_8009375C`, `func_80093864` | private `pose_slot`, `draw_slot(world, player, list, slot: ModelSlot)` | ported | C8 | fixed |
| F12 | `func_80093AB8` | private `draw_split(world, player, list)` | ported; helpers `pane_draw`, `passes_zone_test` | C10 | fixed |
| F13 | `func_80093E18` | `draw_first_person_arms(world, player, list)` | ported | C9 | fixed |
| F14–F16 | `func_80093F30`, `func_80093F7C`, `func_80093FD4` | `detail_model_of(world, row) -> i32`, `detail_model_asset(…, keep_in_use)`, `choose_detail_model(…, model_id: u32)` | ported | C11 | fixed |
| F17 | `func_80094070` | `update_detail_model(world, player, position: &Vec3)` | ported | C12 | fixed |
| F18, F19 | `func_800941C8`, `func_800942D0` | `set_detail_model(…, model: i32)`, `detail_fits(…, row) -> bool` | ported | C13 | fixed |

19 originals, all ported; four helpers.

## 6. The cut

One file, `appearance/model_draw.rs`. `func_80092444` (about 90 lines)
gets two helpers (the shadow's changes, the pose); `func_80093AB8` (about
110 lines) two (the pane's switch, the visibility and zone test); each
helper is one contiguous part of the C, called once.

## 7. Idioms

- The pre-draw hook is a `fn(&mut W, PlayerSlot)` handed to the render
  world with the slot (Q-4c5-4); the hooks write the model block through
  the world.
- `current_pane` is `Option<usize>`; the original's -1 is `None`.
- C12's distance compare: write it as the C orders the rows; the
  specification's bands come from the rows (§9), not from literals here.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `func_80093AB8`'s `local_1` | `PaneDraw` |
| the pre-draw hooks | `mark_drawn`, `mark_drawn_with_points` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the model block, the animation block, the invisibility block,
  the backpack, S1's detail rows; the pane and view as stub results.
- Stubs: the render world's calls (in order), the gfx panes and views,
  the zone trait, the view's position and visibility, 4d's arms.
- Thresholds: C12's distances: per row the band below, at and above the
  row's distance (fixed context: model 0x607, a map with a row); C13's
  sum at the fixed size and one below (the free block as a stub result).
- C5's factor: the invisibility block's raw f32 (+0x28 of a part) as
  state; `Invisibility::alpha` runs for real (same module). Specials: 1.5,
  -0.5, -1.0; a product of 2^31 or more stops (a unit test, outside the
  specification's domain).
- The display list goes to the render world's methods only (no command
  written here; C9 passes it to `func_800E44FC`, `load_perspective`):
  the case compares the call log (Q-4c5-18 (a)).
- Specials: C10's pane `None`; draw modes 0 to 3; a zone set absent.

## 10. Considered and rejected

- **One draw function without helpers:** two functions over 80 lines.
- **`PaneDraw` as the raw byte:** only three values are stored and the
  local never leaves the function.

## 11. Open questions

Group questions: `animation.md` (Q-4c5-4, -6, -7, -8, -9 concern this
unit; Q-4c5-18 for the draws). `detail_fits`' free-memory test (D-20: no heap) is planned as a
world query whose stub draws the answer; no question, the rule decides.

## 12. Checks

- [x] The C of all 19 functions read in full; each once in §5.
- [x] Stop points: C5's conversion (no store before it); wraps: C5's low byte.
- [x] Thresholds: C12, C13 (§9).
- [x] Pointers into tables: the detail rows by row index [O14].
- [x] Flags and closed sets: `PaneDraw` [O2], the draw mode (`model.md` T6).
- [x] No `&mut` output (C2 returns).
- [x] Grep: no placement type in `bt_render`; `DisplayList` used.
- [x] Declarations compile.
- [x] The display list: compared by the call log (Q-4c5-18 (a); no
      function of the unit writes a command).
- [x] `func_80093ECC` has no caller: its doc ends with §6.6's line.
