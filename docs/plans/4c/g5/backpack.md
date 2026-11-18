# Plan: `actors::player::appearance::backpack` (from `overlays/ba/ckpack.c`, `overlays/ba/packctrl.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

What hangs on Banjo's back: a second model chosen by a state (nothing,
released, the five pack models, or Kazooie's form model with its own
animation for the Breegull bash), with its point buffer, vertex instance,
scale and controller; and the backpack's pose (`packctrl`): the strap
angles and the pack bone's offset by a mode (rest, swing, lowered, still),
handed to the bone overrides, and the pack's scale while something rides
in the taxi pack.

Shape: `Backpack<W>` and `BackpackPose` blocks with readers (level 1);
the pose setters are `Player<W>` methods (they write the pose and the bone
overrides, two blocks of one player, level 2); the passenger word is the
roster's (level 3); the model's attach, draw and points are world
functions (`BackpackBounds`).

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `babackpack_set_state`; 4d (22, through AW) | the block | if the old state is 7: C2's free; between two pack states (not 0 or 1): the instance released, the model id cleared; then by the new state: 0 the model stops drawing the pack; 1 (unless already 1) the same, the points and the instance released; 2–6 C3 with the pack's model and scale; 7 the form model (`model` F15), C2's create, C3; the state stored | a state beyond 7 is stored and nothing else [O2] | each state from each (0, 1, 2–6, 7) |
| C2 | `__babackpack_free`, `func_8080003C_babackpack`; C1 | `controller` | the controller's free; its new, the animation, once, the duration, start, evaluation (`bt_render::animation`) | – | – |
| C3 | `func_8080011C_babackpack`; C1 | scale, points, model id, instance, `has_variant`, `buffer_flip`; the model's `draws_backpack` | `set_draws_backpack(1)`; the points if none; the model id if none; the instance if none (the asset's variant test, the vertex instance with the player's tint) | – | points, id, instance present or not |
| C4 | `babackpack_entrypoint_1`, `func_8080021C_babackpack`; the shadow, C5, C6 | model id; instance, flip | `cached_asset`; the instance's vertex buffer of the flip | – | id 0 and not |
| C5 | `babackpack_entrypoint_2`; `bt_render::effects` | state, controller, `has_variant` | state 7: the controller's time from the player's animation timer, its evaluation, the pose, the part selectors (`face` C12); with a variant: the vertex block; else the player's pose (`animation` F9) | – | state 7, a variant, neither |
| C6 | `babackpack_entrypoint_3`; `model_draw` C7 | points, instance, flip, state, scale | the points, the vertex block, the packed vertices, then C5's pose part, `draw_model` with the pivot in 4b's form `offset: Option<[f32; 2]>` until 4c-5's plan check reads the call in the C (APPLY_DECISIONS #14; Q-4c5-6, P3-25; F8's `pivot` follows that check), the flip toggled when a variant exists | the original's fourth argument is not read (dropped) | variant or not |
| C7 | `babackpack_entrypoint_5`, `_6`; 4d, the hit spheres (row 408's hook type) | points | the point buffer's look-up (`ModelPoints`) | `_5` truncates the point to 16 bits [wrap]; the result goes to the caller's vector [O6: returned]; `_6` is point 4, its third argument not read | – |
| C8 | `babackpack_get_state`, `babackpack_get_scale`; 4d, `bt_render::effects` | one field | – | – | – |
| C9 | `babackpack_entrypoint_8` (free), `_9` (init); `model` C10, C11 | the block | C1 with 0; the fields cleared, scale one, then C1 with 1 | the free leaves the points and the instance of a pack state (not observable after the free) | – |
| C10 | `_bapackctrl_entrypoint_5`; 4d (19), group 1 (through AW row 1122) | the pose; the bone overrides | the mode's low byte; by mode: the switches, the angles and the offset; then both into `BoneOverrides` (`pose` F3) | the switch knows 0–5; another mode stores the mode only [O2] | modes 0–5 and one beyond |
| C11 | `_bapackctrl_entrypoint_3` (init), `_2` (free) | the pose; the bone overrides' scale | init: the angles, the offset, mode 0 (row 1719's part), the scale (C12), mode 1; free: mode 0 | – | – |
| C12 | `func_80800008_bapackctrl`; C11, C13 | the bone overrides' scale | the passenger word | larger while the word is not 0 | 0 and not |
| C13 | `_bapackctrl_entrypoint_1`, `_4`; 4d, groups 1, 2 | the handover's word (`PlayerHandover::backpack_occupied`, group 2's N2) | `_4`: the word stored, C12 | [D] `_1` has no `return` (the result is the handover getter's `$v0`, as the callers use it); `_4` returns nothing a caller reads | – |

Exceptions: O6 — C7 returns the point. O7 none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `BaBackpack` (0x18, +0x014 of the player) | game state | `Backpack<W>` (T1; generic by §3.2's rule, Q-4c5-1) |
| the pose block (+0x0D8, 0x20) | game state | `BackpackPose` (T3) |
| the pack models and scales by state | code literals | `set_backpack_state`'s arms (not a table) |

## 4. Types (ids T…)

- **T1 `Backpack<W: AnimationEvaluator>`**: `model_id: i32` [O4],
  `points: Option<ModelPointsHandle>`, `instance: Option<InstanceId>`,
  `buffer_flip: u8` [O1], `has_variant: bool`, `state: BackpackState`,
  `scale: f32`, `controller: Option<AnimationController<W>>` [O4].
- **T2 `BackpackState(i32)`** [O2]: `OFF` 0, `EMPTY` 1, `OPEN` 2, `TAXI`
  3, `SACK` 4, `SHACK` 5, `SNOOZE` 6, `BREEGULL` 7.
- **T3 `BackpackPose { angles: [f32; 4], offset: Vec3, mode:
  BackpackPoseMode }`**.
- **T4 `BackpackPoseMode(u8)`** [O2]: `OFF`, `REST`, `SWING`, `SWING_LOW`,
  `SWING_LOW_SOFT`, `STILL` (0–5).
- **`BackpackBounds`** = `ModelBounds + ControllerTiming + FaceBounds`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `babackpack_set_state` | `set_backpack_state(world, player, state)` (AW, new) | ported | C1 | fixed |
| F2, F3 | `__babackpack_free`, `func_8080003C_babackpack` | private `free_controller`, `create_controller` | ported | C2 | fixed |
| F4 | `func_8080011C_babackpack` | private `attach_model(world, player, model_id, scale)` | ported | C3 | fixed |
| F5, F6 | `babackpack_entrypoint_1`, `func_8080021C_babackpack` | `backpack_asset -> Option<AssetRef>`, private `vertex_block -> Option<VertexBufferRef>` | ported | C4 | fixed |
| F7 | `babackpack_entrypoint_2` | `prepare_backpack_pose(world, player)` | ported | C5 | fixed |
| F8 | `babackpack_entrypoint_3` | `draw_backpack(world, player, list, position, rotation, pivot: Option<&Vec3>)` | ported | C6 | fixed |
| F9, F10 | `babackpack_entrypoint_5`, `_6` | `backpack_point(world, player, point: i16) -> Vec3` (AW, new; also a hit sphere's anchor), `backpack_anchor -> Vec3` (AW, new) | ported | C7 | fixed |
| F11, F12 | `babackpack_get_state`, `babackpack_get_scale` | `Backpack::state`, `scale` | ported | C8 | fixed |
| F13, F14 | `babackpack_entrypoint_8`, `_9` | `free_backpack` (free, via `model`), `init_backpack` (init, via `model`) | ported | C9 | fixed |
| F15 | `_bapackctrl_entrypoint_5` | `Player::set_backpack_pose(mode: u32)` (AW row 1122) | ported | C10 | fixed |
| F16 | `_bapackctrl_entrypoint_3` | `BackpackPose::reset` (row 1719) and `init_backpack_pose(world, player)` (init) | ported; one original, two items (Q-4c5-2) | C11 | preferred |
| F17 | `_bapackctrl_entrypoint_2` | `Player::free_backpack_pose` (free) | ported | C11 | fixed |
| F18 | `func_80800008_bapackctrl` | private `Player::refresh_pack_scale(passenger: i32)` | ported | C12 | fixed |
| F19, F20 | `_bapackctrl_entrypoint_1`, `_4` | `Players::pack_passenger() -> i32`, `set_pack_passenger(world, player, passenger)` (AW, new) | ported | C13 | fixed |
| F21 | `babackpack_get_size`, `_bapackctrl_entrypoint_0` | – | dropped: sizes (D-20) | – | fixed |

22 originals: 20 ported (one in two items), 2 dropped.

## 6. The cut

One file, `appearance/backpack.rs` (the mapping's module). Functions are
short; C1 (about 60 lines) is the switch of states.

## 7. Idioms

- C5 and C6 run the controller through the world (`animation` F33's
  pattern, with the backpack's controller).
- C10 writes `BackpackPose` and `BoneOverrides` of the same player:
  destructure `Player` for the two blocks (4c §5.3 case 3).
- C1's "pack to pack" release is one test before the switch; keep it
  before the switch, as the original.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `BaBackpack.unk0`, `unk4`, `unk8`, `unk9`, `unkA`, `anctrl` | `model_id`, `points`, `instance`, `buffer_flip`, `has_variant`, `controller` |
| `BA_BACKPACK_STATE_7_FREE` | `BREEGULL` (the state's use) |
| the handover's word `D_80127080` | `backpack_occupied` (group 2) / `pack_passenger` (the roster's reader) |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the two blocks, the bone overrides, the handover word; the
  controller as a handle (`Option` from NULL); the served heap `[heap]`
  (I11) for the controller's new and free (C2).
- Run for real: the face's part selectors and the player's pose readers
  (same module); the bone overrides' setters (level 1).
- Stubs: the asset cache, the instance calls, the point buffer, the
  controller's methods that need the evaluator, the draw calls of 4a
  (F8 passes the list on; the call log, Q-4c5-18 (a)).
- Specials: C1's transitions (each old state with each new, the same
  state, a state beyond 7); C10 modes 0–6; C13 the word 0 and not.

## 10. Considered and rejected

- **The pack models as a table:** five literals in a switch; the arms are
  the original's.
- **`backpack_point` returning `Option`:** the point buffer is set while
  a pack is shown; the callers do not test.

## 11. Open questions (this unit's)

- **Q-4c5-2. `_bapackctrl_entrypoint_3` is player-level (row 1719).** The
  interface declares it `BackpackPose::reset(&mut self)`; the function
  also sets the bone overrides' scale (through the passenger word, a
  roster read) and the mode. Blocks: F16 and group 2's init list.
  Options: (a) the lifecycle's step is the world function
  `init_backpack_pose`, `BackpackPose::reset` the block's part; (b) the
  interface's row as it is, the scale left out. Recommended: (a).
  Assumed: both items exist; the init list calls (a).
  **Answered (2026-11-18, P2-71):** (a): a player-level function, not `BackpackPose::reset`.
Q-4c5-17 is withdrawn (**Settled (2026-11-18, P3-01):** merged into Q-4c5-1, P1-13): `Backpack<W>` follows §3.2's rule (a block with
a hook is generic, the group says so); the bound it brings is Q-4c5-1.
F8's verification: Q-4c5-18.

## 12. Checks

- [x] The C of all 22 functions read in full; each once in §5.
- [x] Stop points: none; wraps: C7's point, C10's mode byte.
- [x] Thresholds: none.
- [x] No pointer into a table.
- [x] Flags and closed sets: O1, O2, O4 per field.
- [x] `&mut` output: C7's vector, returned [O6].
- [x] Grep: no backpack type in the crates.
- [x] Declarations compile.
- [ ] Not checked: the strap angles' values per mode (data of the code,
      left to the porter as literals of the C).
