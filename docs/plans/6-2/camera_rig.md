# Plan: bt_game::session::game_select::camera_rig (from overlays/ch/gameselect.c, block I; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The camera rig (entry point 7, 0x4B9) moves the view between nodes of
the camera database: a `MOVE_CAMERA` message names a node and a mode
(cut, move, swing through a point between the last node and the new one,
slow move); while moving, each update advances the progress by its rate
times the frame time, blends the rig's position and rotation to the
target, sets the view and tells the cursor the view changed. Shape:
three hooks and one start function; the local block holds the target
pose, rate and progress; the node is the actor's `kind_value` (5-0).

## 2. Contract (ids C-R…)

No wraps; no stop points.

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-R1 | ep7 → registry | – | – | – | first update C-R2, update C-R3, message C-R4; on remove `func_808079C8` is empty: merged into 4a's empty hook |
| C-R2 | `808078F0` first update | w `kind_value` := 0 | – | – | – |
| C-R3 | `80807900` update | r state, rig; w progress | in `MOVING`: progress += rate × `frame_time`; ≥ 1.0 → 1.0 and `start_animation(STILL)`; `lerp(position → to_position, progress)`, `blend_angles(rotation → to_rotation, progress)`, `set_position_and_rotation`, `VIEW_CHANGED` to the cursor's id | progress band [0, 1] | the view is set each frame of a move, also the last |
| C-R4 | `808079D0` message | – | `MOVE_CAMERA` → C-R5(node, mode) from the argument's halves; answers 1; else 0 | the packing as U6 C-S21 packs | – |
| C-R5 | `80807A10` `start_move(node, mode)` | w position, rotation (the view's), rig, `kind_value`, `kind_latch` | `position_and_rotation` into the actor; `select(node)`, `node_position`, `node_rotation` into the target; distance; by mode: `Cut` progress 1, rate 1, node stored, latch 0; `Move` progress 0, rate 1.0, node, latch 0; `Swing` the last node's pose (`select(kind_value)`, …) blended 0.3 into the target, progress 0, rate 320 / distance when the latch is set else 1 / 0.6, latch 1; `Slow` progress 0, node, rate 1 / 0.6, latch 0; distance < 0.01 → `start_animation(STILL)` else `MOVING` | modes 0..3 (T-8 `CameraMove`); other modes: no arm (as the C) | the `Swing` arm keeps the old node (as the C); the distance there is measured again to the blended target only when the latch was set |

## 3. State

`CameraRig` (T16): `to_position: Vec3` (+0x18), `rate: f32` (+0x24),
`to_rotation: Vec3` (+0x28), `progress: f32` (+0x34). Actor fields: the
node in `kind_value` (5-0 view, as `i16` through a kind view `node`),
`kind_latch` (bit 20) as "the last move was a swing".

## 4. Types

`CameraRig`; `rig_state::STILL` 1, `MOVING` 2 (5-0 K2). Uses U6's
`CameraMove` (T-8).

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-R1 | ep7 (+ `808079C8` merged) | `camera_rig_info` | C-R1 |
| F-R2 | `808078F0`, `80807900`, `808079D0` | `rig_first_update`, `rig_update`, `rig_on_message` | C-R2–R4 |
| F-R3 | `80807A10` | `start_move` | C-R5 |

## 6. The cut

One file; `start_move` (54 lines) keeps its four arms inline.

## 7. Idioms

- `Cut` stores the integer 1 into the float rate: the port writes 1.0
  (the C converts).
- `lerp` and `blend_angles` are bt_core's (`func_800EFE50`,
  `func_800F16AC`); the view calls are bt_render's camera view (4a
  `ViewWorld`).

## 8. Names

`CameraRig`, `to_position`, `to_rotation`, `rate`, `progress`, `node`
(view), `STILL`, `MOVING`.

## 9. For the specification and the adapter

- C-R3 with progress below, at and above 1 after the step.
- C-R5 per mode, the distance at 0.01 ± ulp, `Swing` with the latch set
  and not.
- Stubs: the camera database (node position and rotation), the view.

## 10. Considered and rejected

- Keeping the node in the local block: the C keeps it in the actor's
  9-bit field, which 5-0 names.

## 11. Open questions

None.

## 12. Checks

- [x] 6 functions read (one empty, merged).
- [x] Band of the progress, the distance threshold.
- [x] Declarations compiled.
- Not checked: whether `select` with the stored node 0 (never moved)
  answers a node (C-R5 `Swing` as the first move; the controller's first
  move is `Cut`, so unreachable).
