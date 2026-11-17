# Plan: `actors::player::appearance::model` (from `core2/1E6B900.c` (75 of 94), `core2/1E75B90.c`, `overlays/ba/preload.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

The model block of a player (0x118 bytes): the model and tint assets, the
vertex instance, the point buffer, the drawn yaw, pitch and roll, the pivot
and its target height, the offset, the centre and radii, the shadow's link,
the tint, the second model (a carried or worn model with its own zone), the
yaw override, the transform, and the detail model of model 0x607. With it:
the accessors (level 1), the body-part points, the asset switches, the
lifecycle's init, free and update, and `ba/preload`'s tables of a
transformation's model, tint and animation.

Shape: `PlayerModel` with readers and setters; the points, assets,
lifecycle and preload are world functions (`ModelBounds`), because they
reach the asset cache, the model render world and the transformation.

## 2. Contract (ids C…)

Unless a row says otherwise: no stop point, no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | the 18 readers (§5 F1); 4d, groups 1 to 4, `model_draw` | one field each | – | [D] `func_80092E80` returns nothing; its caller reads the list the call leaves in `$v0` (the port returns it). `func_80093504` takes the point and the result as implicit arguments [D]: the port takes and returns them | – |
| C2 | the 24 setters (§5 F2); 4d, groups 3, 4 | one or a few fields | – | byte setters keep the low byte [wrap: `as u8`]; `set_drawn_yaw` brings the yaw into 0–360; `set_yaw_override_on` restarts the override when it switches on; `set_scale` scales the radii and the centre; `step_pivot` moves the pivot's height one step toward its target; `set_offset` [D: the source is an implicit argument; no caller] | each byte setter with 0x100; yaw below 0, at 360; the pivot at, below, above its target |
| C3 | `func_800931AC`; 4d | `facing`; the player's yaw | a change to or from BACKWARD turns the player by 180 degrees (group 4's yaw) | – | each pair of facings |
| C4 | `func_800921E0` and its ten wrappers, `func_8009C2A0`; 4d (via AW), groups 4, 6 | the point buffer, `points_filled`, the part table (S1) | the point's look-up in the buffer (`ModelPoints`) | the player's position while the points are not filled | parts 1–10 [O5: Q-4c5-10; a part beyond the table panics, DEVIATIONS row: the original reads beside `D_80117F00`] |
| C5 | `func_80092C90`, `func_80092CDC`, `func_80092D44`; 4d, group 4 | as C4 | as C4 | – | – |
| C6 | `func_80092778`; AW (group 3, 4d) | `model_id`, `tint_asset` | C15 (`form_model`), then C7 | – | each transformation; multiplayer |
| C7 | `func_80092EC8`, `func_8009359C`; 4d | the model or the second model; the instance | `end_asset_use` / `free_asset` of the old, the new asset, the tint instance (C8), the radii (`vertex_draw_radius`), the detail model (`model_draw` F17) | nothing when the id is the current one | the same id, another, 0 |
| C8 | `func_80093070` (helper), `func_8009312C`, `func_8009316C`; 4d | `instance`, the second's | the old instance released, a new tinted one (`bt_render::model::vertex_instances`) | the instance id is a byte [O4, Q-4c5-12] | tint 0 (none) and another |
| C9 | `func_80092B04`, `func_80093738`, `func_80092AD8`, `func_8009370C`; `model_draw`, group 4 | `model_id`, the second's | `cached_asset`, `end_asset_use`; the bone-override list of the asset | [D] `func_80093738` and `func_8009370C` have no `return`; the result is the callee's (`$v0`) as the callers use it. `func_80092B04` for 0x607: the detail model's asset | `keep_in_use` true and false |
| C10 | `func_80092898` (init) | the whole block | the backpack's init (`backpack` F18), the second's shown and view mode, the matrices and the point buffer (4a), the shown bytes, the scale, the facing (C3), `reload_model` (C6), the shadow's scale | – | – |
| C11 | `func_80092A1C` (free) | the assets, the instance, the matrices, the points, the shadow marker | `set_model(0)`, `set_secondary_model(0)`, the matrices' and points' frees, the shadow's despawn (`effect_actors`), the backpack's free, `forget_shadow` | – | shadow marker present or not |
| C12 | `func_80092AB0` (update, early), `func_80093528` | the bone overrides' reset; the frame marks | `bone_overrides`' reset | – | – |
| C13 | `func_80093448` (update) | the shadow marker, the pivot, the transform, the centre | if no shadow marker: the player's position, the deferred spawn (C14); `step_pivot`; the transform (`model_draw` F4); `update_centre` | – | marker present or not |
| C14 | `func_800927C4`; the deferred call of C13 | the shadow marker | a `DeferredHook` (4a group 2): its words are the kind, the position's x, y and z as float bits, and the slot; then `effect_actors`' spawn of the shadow | – | – |
| C15 | `_bapreload_entrypoint_0`, `func_80800000_bapreload`, `_bapreload_entrypoint_1`; C6, 4d, `bt_render::effects` | the preload tables (S1) | in multiplayer the second table set (`func_80800000`) | – | each transformation [O5: the table's rows]; multiplayer slot 0–3 |

Exceptions: O6 — `aim_offset`, `offset`, `to_world`, the points, the
preload's pairs are returned. O7 — one helper (`replace_tinted_instance`,
the original's own `func_80093070`); the ten wrappers of C4 are merged.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the model block (0x118; 4c §3.2's row) | game state | `PlayerModel` (T1) |
| `D_80117F00` (part to point), `D_80117DD0`, `D_80117DF0` (detail models and their maps), `ba/preload`'s five tables | initialised data | `ModelTables` in S1 (T8), loaded by `bt_game`'s loader (R-1.10) |

## 4. Types (ids T…)

`appearance/model.rs` declares them (fields with offsets and O-tags):

- **T1 `PlayerModel`**: `bone_matrices: Option<BoneMatricesId>`,
  `points: Option<ModelPointsHandle>`, `skin_matrices: Option<MatrixSlot>`,
  `model_id: i16`, `tint_asset: i16`, `posed: bool`, `draws_backpack: u8`,
  `instance: Option<InstanceId>`, `buffer_flip: u8`, `alpha: u8`,
  `facing: ModelFacing`, `points_filled: bool`, `shown: u8`,
  `shown_in_own_view: u8`, `view_mode: u8`, `drawn: bool`, `scale`,
  `pitch`, `roll`, `drawn_yaw: f32`, `pivot`, `pivot_target`, `offset`,
  `local_centre: Vec3`, `base_radius`, `base_draw_radius: f32`, `centre:
  Vec3`, `radius`, `draw_radius: f32`, `shadow: ShadowLink`,
  `tint_enabled: u8`, `tint: [u8; 4]`, `secondary: SecondaryModel`,
  `yaw_override_on: u8`, `yaw_override: f32`, `transform: Mat4`,
  `detail: DetailModel`. All `pub` [O11].
- **T2 `ShadowLink`** (+0x78): `scale`, `scale_changed`, `enabled`,
  `enabled_changed`, `marker: Option<MarkerId>` [O4].
- **T3 `SecondaryModel`** (+0x90): matrices, scale, model and tint ids,
  instance, `posed`, `draw_mode: DrawMode`, `shown`, `zone`,
  `zone_looked_up`, `zone_data: [i16; 3]`, position, rotation.
- **T4 `DetailModel`** (+0x10C): `model`, `pending: i32` [O4: 0 none],
  `timer: f32`.
- **T5 `ModelFacing(u8)`** [O2]: `FORWARD` 1, `BACKWARD` 2, `FIXED` 3.
- **T6 `DrawMode(u8)`** [O2]: `SINGLE` 0, `DUAL` 1, `FIRST_PERSON` 2,
  `FIRST_PERSON_OPAQUE` 3.
- **T7 `BodyPart(i32)`**: 1–10 (the callers' literals) [O5].
- **T8 `ModelTables`** and its rows (`PartPoint`, `DetailModelRow`,
  `DetailMapRow`, `FormModel`, `FormModelPair`).
- **T9 `ModelSlot { Primary, Secondary }`**.
- **`LifecycleWorldUse`** (`is_dragon_kazooie`) and 4a group 2's
  **`DeferredWorld`** (`DeferredCalls::push`): the bounds' parts.

Catalogue: `PlayerModel` (origin the model block of `1E6B900.c`).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_8009224C`, `9239C`, `92738`, `92B80`, `92B8C`, `92BC4`, `92BD0`, `92BDC`, `92BE8`, `92BF4`, `92D18`, `92E50` (no caller), `92E80`, `92EA4`, `92EB0`, `936F4`, `93DF4`, `93504` | `PlayerModel::drawn`, `view_mode`, `draws_backpack`, `model_id`, `aim_offset -> (Vec3, f32)`, `yaw_override_on`, `yaw_override`, `scale`, `drawn_yaw`, `pivot_height`, `offset -> Vec3`, `facing`, `bone_matrices`, `shown`, `shown_in_own_view`, `secondary_shown`, `draw_mode_is(mode)`, `to_world(&Vec3) -> Vec3` | ported (18) | C1 | fixed (names: Q-4c5-3) |
| F2 | `func_8009272C`, `92744`, `92750`, `92864`, `92880`, `92AA4`, `92EBC`, `93230`, `9328C`, `932BC`, `932CC`, `93300`, `9332C`, `9333C`, `93360`, `93370`, `9337C`, `93388`, `93584`, `936CC`, `936D8`, `936E8`, `93700`, `920C8` | `set_draws_backpack`, `set_tint_enabled`, `set_tint(r, g, b, a)`, `set_shadow_scale`, `set_shadow_enabled`, `forget_shadow`, `set_alpha`, `set_scale`, `set_drawn_yaw`, `set_yaw_override`, `set_yaw_override_on`, `set_pivot_height`, `set_pivot_target_height`, `set_offset`, `set_offset_height`, `set_shown`, `set_shown_in_own_view`, `step_pivot`, `clear_skin_matrices`, `set_draw_mode`, `set_secondary_scale`, `set_secondary_shown`, `set_view_mode`, `update_centre` | ported (24) | C2 | fixed |
| F3 | `func_800931AC` | `Player::set_model_facing(i32)` | ported | C3 | fixed |
| F4 | `func_800921E0`, `92C00`, `92C24`, `92C48`, `92C6C`, `92D9C`, `92DC0`, `92DE4`, `92E08`, `92E2C`, `92E5C`, `func_8009C2A0` | `model_point(world, player, part: BodyPart) -> Vec3` (AW) | ported; the ten wrappers (one part each) and `9C2A0` merged | C4 | fixed |
| F5 | `func_80092C90`, `92CDC`, `92D44` | `model_point_by_number(…, point: u32)`, `bone_position(…, point: i32)` (AW), `model_mid_point` (AW) | ported | C5 | fixed |
| F6 | `func_80092778` | `reload_model(world, player)` (AW) | ported | C6 | fixed |
| F7 | `func_80092EC8`, `func_8009359C` | `set_model(…, model_id: i32)`, `set_secondary_model(…, model_id: i32)` (AW, new) | ported | C7 | fixed |
| F8 | `func_80093070`, `9312C`, `9316C` | private `replace_tinted_instance(…, tint_asset, model_id, slot)`, `set_tint_asset(…, u32)`, `set_secondary_tint_asset(…, i32)` (AW, new) | ported | C8 | fixed |
| F9 | `func_80092B04`, `93738`, `92AD8`, `9370C` | `model_asset(…, keep_in_use) -> Option<AssetRef>`, `secondary_model_asset`, `model_bone_overrides`, `secondary_bone_overrides -> Option<BoneOverridesRef>` | ported | C9 | fixed |
| F10 | `func_80092898` | `init_model` | ported (init) | C10 | fixed |
| F11 | `func_80092A1C` | `free_model` | ported (free) | C11 | fixed |
| F12 | `func_80092AB0`, `func_80093528` | `reset_model_bone_overrides` (update), `reset_model_marks` | ported | C12 | fixed |
| F13 | `func_80093448` | `update_model` (update; bound `+ DeferredWorld`) | ported | C13 | fixed |
| F14 | `func_800927C4` | `spawn_shadow(world, words: &[u32])` (`DeferredHook`) | ported (a deferred call's target) | C14 | fixed |
| F15 | `_bapreload_entrypoint_0`, `func_80800000_bapreload`, `_bapreload_entrypoint_1` | `form_model(…, form) -> (i16, i16)`, private `multiplayer_form_model`, `form_animation(world, form) -> (i32, bool)` | ported | C15 | fixed |
| F16 | `func_80092010`, `func_800934C4` | – | dropped: size, defragmentation (D-20) | – | fixed |

79 originals: 77 ported in 66 items (ten wrappers and `9C2A0` merged into
F4), 2 dropped.
AW additions for 4d (R-up): `set_model`, `set_secondary_model`,
`set_tint_asset`, `set_secondary_tint_asset`, `model_point_by_number`,
`form_model`.

## 6. The cut

One file, `appearance/model.rs`, beside `model_draw.rs` (the draw and the
detail model); both are leaves of `appearance`. Functions are short (the
longest, `func_80092EC8`, about 60 lines, keeps its order of frees and
loads; no helper beyond F8's own).

## 7. Idioms

- The readers and setters are block methods; a level-4 caller reads into
  a local before its next world call.
- F4's part is a `BodyPart`; AW's row 1115 has `point: i32` — the AW
  method takes `i32` and wraps it (one conversion, at the door).
- C14 is a deferred call: F13 pushes `spawn_shadow` with its five words
  through 4a group 2's `DeferredWorld` (`DeferredCalls::push`); the call
  happens later, with the world, and reads the words back in the same
  order (the floats by `f32::from_bits`).
- `func_80092E50` and `set_offset` have no caller: their docs end "No
  caller in the game (decomp dd255b2)" (§0.4).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| +0x17, +0x18, +0x1A, +0x1C, +0x44, +0xC4, +0xC8 | `shown`, `shown_in_own_view`, `drawn`, `scale`, `offset`, `yaw_override_on`, `yaw_override` (Q-4c5-3) |
| +0x90 … +0xC3 (`LocalSub`) | `secondary` |
| model 0x607's extra model | `detail` |
| `func_80093504` | `to_world` |

## 9. For the specification and the adapter

- State: the roster with one player; the block (offsets in T1); S1's
  tables as global blocks.
The group's rules: §0.4. This unit:

- Stubs: the asset cache (`cached_asset`, `end_asset_use`,
  `free_asset`), the instances, `vertex_draw_radius`, `ModelPoints`.
- The deferred spawn: `_chbaddiesetup_entrypoint_5` (4a group 2's push)
  runs for real with its overlay loaded, or is one stub at its address if
  the overlay cannot be served; either way the case compares the hook
  word (the address of `func_800927C4`) and the five words [kind 0x215,
  the position's x, y and z float bits, the slot]. C14 is its own case:
  the words as input, the shadow's spawn (`effect_actors`) under
  `allow`.
- Specials: C2's byte setters with 0x100; `set_drawn_yaw` at the wrap
  points; `step_pivot` at the target and one step from it; C7 with the
  current id; C4's parts at both ends and 0.
- C4 beyond 10: a panic (unit test), outside the specification's domain.

## 10. Considered and rejected

- **Eleven point functions** (one per wrapper): they differ in a literal;
  4d calls them through AW, whose row already merges them.
- **`Option<i16>` for the model id:** `set_model` compares the id with
  the stored one; 0 is a model id test, kept as the number [O4 noted].
- **The second model as its own block:** it sits inside the model block
  in the original and is written by the same functions.

## 11. Open questions

Group questions: `animation.md` (Q-4c5-3, -9, -10, -12 concern this unit).

## 12. Checks

- [x] The C of all 79 functions read in full; each once in §5.
- [x] Stop points and wraps: the byte setters, the yaw's range; no stop point.
- [x] Thresholds: `step_pivot`, the yaw's range (§9).
- [x] Pointers into tables: the part table by `BodyPart` [O14], the
      preload rows by transformation.
- [x] Flags and sentinels: O1, O2, O4 per field (T1).
- [x] No `&mut` output.
- [x] Grep: `ModelPoints`, `InstanceId`, `MatrixSlot`, `BoneMatricesId`
      exist and are used; no other player model type.
- [x] Declarations compile.
- [ ] Not checked: the [D] results of C9 against the assembly beyond the
      callers' use; whether `func_80092E50` (no caller) is reached through
      a table.
