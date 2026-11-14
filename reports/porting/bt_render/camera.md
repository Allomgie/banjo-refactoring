## Findings: bt_render::camera (from core2/1EA3AA0.c, core2/1EBCFC0.c, core2/1E9E480.c, core1/1E2C940.c, core2/1ECBCC0.c, core2/1E7EC10.c)

The camera's render side (wave 3b, unit A1): the view object with its lens,
frustum and projection maths, the current view with the commands that load
its matrices, the lenses per view slot, the aspect ratio, the reflection
look-at and five fixed directions of the world overlay.

Ported: 115 of the 117 functions the mapping gives to the module, in
`crates/bt-render/src/camera.rs` and six files under `camera/`:

| File | TU | Ported | Not ported |
|---|---|---|---|
| `view.rs` | `core2/1EA3AA0.c` | 48 of 49 | `func_800CA384` (defragmentation hook, D-20) |
| `current.rs` | `core2/1EBCFC0.c` | 51 of 51 | |
| `lens.rs` | `core2/1E9E480.c` | 11 of 12 | `func_800C54F0` (deferred: the letterbox bars of `bt_render::effects`) |
| `aspect.rs` | `core1/1E2C940.c` | 3 of 3 | |
| `look_at.rs` | `core2/1ECBCC0.c` | 1 of 1 | |
| `screen_edges.rs` | `core2/1E7EC10.c` | 1 of 1 | |

27 of the 48 functions of `core2/1EBCFC0.c` only pass the current view on
to a function of `core2/1EA3AA0.c` (`func_800E4244` to `func_800CA3F4`,
with the current view as the target); they are the same Rust functions,
with both names as doc aliases (guide §6.7), and each has its own entry in
the specification. `func_800E4278` and `func_800E4290` have one body and
are one method.

Compared against the original in the MIPS runner (decomp `dd255b2`):
130 entries (115 distinct originals), 73374 cases, 1369 traps, 0 undefined, 0 mismatches. Specifications
`verification/specs/bt_render/camera/view.toml`, `current.toml`, `lens.toml`,
`aspect.toml`, `look_at.toml` and `screen_edges.toml` (the skeleton
`camera.toml` is split by TU and removed); adapter
`port_tests/src/render_camera.rs`, test `port_tests/tests/render_camera.rs`.

Verification kinds (R-6.5): `core2/1EA3AA0.c` changed from the automatic
`command_list` to `snapshot` (no function writes a list; all work on the
view object and the matrix stack). `core2/1EBCFC0.c` confirmed
`command_list` (four functions write lists; the others are compared by
state). The camera's parts of `core2/1E9E480.c`, `core2/1E7EC10.c` and
`core1/1E2C940.c` are `snapshot` (the specification files say so); the
mapping's kind of these three TUs is left as it is, because their other
parts belong to other units. `core2/1ECBCC0.c` stays `pure`.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `func_800CA1B0` | `View::refresh_left_normal` | `view.toml` | 500 | 0 | 0 |
| `func_800CA218` | `View::set_plane_normals` | `view.toml` | 504 | 0 | 0 |
| `func_800CA2A8` | `View::set_edge_rays` | `view.toml` | 504 | 0 | 0 |
| `func_800CA3A4` | `View::advance` | `view.toml` | 503 | 0 | 0 |
| `func_800CA440` | `View::reset` | `view.toml` | 500 | 0 | 0 |
| `func_800CA510` | `View::set_aspect` | `view.toml` | 502 | 0 | 0 |
| `func_800CA558` | `View::set_fov` | `view.toml` | 505 | 0 | 0 |
| `func_800CA5B8` | `View::set_position_from` | `view.toml` | 510 | 0 | 0 |
| `func_800CA5D8` | `View::set_position_from_int` | `view.toml` | 506 | 0 | 0 |
| `func_800CA5F8` | `View::set_position` | `view.toml` | 1500 | 0 | 0 |
| `func_800CA628` | `View::set_position_and_rotation` | `view.toml` | 610 | 0 | 0 |
| `func_800CA668` | `View::set_rotation_from` | `view.toml` | 511 | 0 | 0 |
| `func_800CA688` | `View::set_rotation` | `view.toml` | 1831 | 0 | 0 |
| `func_800CA6C0` | `View::set_clip_range` | `view.toml` | 564 | 0 | 0 |
| `func_800CA6D4` | `View::clip_range` | `view.toml` | 500 | 0 | 0 |
| `func_800CA6E8` | `View::scale` | `view.toml` | 500 | 0 | 0 |
| `func_800CA6F0` | `View::set_scale` | `view.toml` | 501 | 0 | 0 |
| `func_800CA6FC` | `View::aspect` | `view.toml` | 500 | 0 | 0 |
| `func_800CA704` | `View::depth_of` | `view.toml` | 600 | 0 | 0 |
| `func_800CA740` | `View::forward` | `view.toml` | 510 | 0 | 0 |
| `func_800CA768` | `View::distance_to` | `view.toml` | 510 | 0 | 0 |
| `func_800CA794` | `View::fov` | `view.toml` | 500 | 0 | 0 |
| `func_800CA79C` | `View::cot_half_fov` | `view.toml` | 500 | 0 | 0 |
| `func_800CA7A4` | `View::camera_to_world` | `view.toml` | 500 | 0 | 0 |
| `func_800CA7AC` | `View::world_to_camera` | `view.toml` | 500 | 0 | 0 |
| `func_800CA7B4` | `View::near` | `view.toml` | 500 | 0 | 0 |
| `func_800CA7BC` | `View::lens` | `view.toml` | 500 | 0 | 0 |
| `func_800CA7E4` | `View::position` | `view.toml` | 510 | 0 | 0 |
| `func_800CA8B4` | `View::position_and_rotation` | `view.toml` | 610 | 0 | 0 |
| `func_800CA8F4` | `View::position_and_forward` | `view.toml` | 600 | 0 | 0 |
| `func_800CA9D8` | `View::rotation` | `view.toml` | 511 | 0 | 0 |
| `func_800CAA00` | `View::rotation` | `view.toml` | 500 | 0 | 0 |
| `func_800CAA1C` | `View::yaw` | `view.toml` | 500 | 0 | 0 |
| `func_800CAF00` | `View::heading` | `view.toml` | 510 | 0 | 0 |
| `func_800CAF34` | `View::rebuild` | `view.toml` | 500 | 0 | 0 |
| `func_800CA314` | `View::copy_from` | `view.toml` | 500 | 0 | 0 |
| `func_800CA334` | `View::new` | `view.toml` | 500 | 0 | 0 |
| `func_800CA364` | `drop(View)` | `view.toml` | 500 | 0 | 0 |
| `func_800CA3F4` | `move_towards` | `view.toml` | 532 | 0 | 0 |
| `func_800CA810` | `View::position_on_grid` | `view.toml` | 500 | 0 | 0 |
| `func_800CA810` | `View::position_on_grid` | `view.toml` | 500 | 431 | 0 |
| `func_800CA934` | `View::position_on_grid_short` | `view.toml` | 500 | 0 | 0 |
| `func_800CA934` | `View::position_on_grid_short` | `view.toml` | 500 | 437 | 0 |
| `func_800CAA24` | `View::box_is_visible` | `view.toml` | 516 | 0 | 0 |
| `func_800CAB70` | `View::short_box_is_visible` | `view.toml` | 525 | 0 | 0 |
| `func_800CACEC` | `View::sphere_is_visible` | `view.toml` | 580 | 0 | 0 |
| `func_800CACEC` | `View::sphere_is_visible` | `view.toml` | 502 | 0 | 0 |
| `func_800CAD9C` | `View::point_is_visible` | `view.toml` | 564 | 0 | 0 |
| `func_800CAEA4` | `View::point_is_below_top_plane` | `view.toml` | 564 | 0 | 0 |
| `func_800CB0E8` | `View::edge_ray` | `view.toml` | 520 | 0 | 0 |
| `func_800CB124` | `View::perspective` | `view.toml` | 500 | 0 | 0 |
| `func_800CB124` | `View::perspective` | `view.toml` | 500 | 0 | 0 |
| `func_800E3900` | `View::advance` | `current.toml` | 503 | 0 | 0 |
| `func_800E3B88` | `View::reset` | `current.toml` | 500 | 0 | 0 |
| `func_800E3BAC` | `View::set_position_from` | `current.toml` | 510 | 0 | 0 |
| `func_800E3BD4` | `View::set_position_from_int` | `current.toml` | 506 | 0 | 0 |
| `func_800E3BFC` | `View::set_position` | `current.toml` | 1500 | 0 | 0 |
| `func_800E39D8` | `View::set_position_and_rotation` | `current.toml` | 610 | 0 | 0 |
| `func_800E3C30` | `View::set_rotation_from` | `current.toml` | 511 | 0 | 0 |
| `func_800E3C58` | `View::set_rotation` | `current.toml` | 1831 | 0 | 0 |
| `func_800E3C8C` | `View::set_clip_range` | `current.toml` | 564 | 0 | 0 |
| `func_800E3CB8` | `View::clip_range` | `current.toml` | 500 | 0 | 0 |
| `func_800E42C0` | `View::scale` | `current.toml` | 500 | 0 | 0 |
| `func_800E4064` | `View::aspect` | `current.toml` | 500 | 0 | 0 |
| `func_800E3928` | `View::depth_of` | `current.toml` | 516 | 0 | 0 |
| `func_800E3958` | `View::forward` | `current.toml` | 510 | 0 | 0 |
| `func_800E401C` | `View::camera_to_world` | `current.toml` | 500 | 0 | 0 |
| `func_800E4040` | `View::world_to_camera` | `current.toml` | 500 | 0 | 0 |
| `func_800E4088` | `View::near` | `current.toml` | 500 | 0 | 0 |
| `func_800E3980` | `View::position` | `current.toml` | 510 | 0 | 0 |
| `func_800E39A8` | `View::position_and_rotation` | `current.toml` | 610 | 0 | 0 |
| `func_800E3A58` | `View::rotation` | `current.toml` | 511 | 0 | 0 |
| `func_800E3B50` | `View::rotation` | `current.toml` | 500 | 0 | 0 |
| `func_800E3A80` | `View::yaw` | `current.toml` | 500 | 0 | 0 |
| `func_800E3CE8` | `View::rebuild` | `current.toml` | 500 | 0 | 0 |
| `func_800E3A08` | `View::position_on_grid` | `current.toml` | 500 | 0 | 0 |
| `func_800E3A30` | `View::position_on_grid_short` | `current.toml` | 500 | 0 | 0 |
| `func_800E3AA4` | `yaw_relative_to` | `current.toml` | 512 | 0 | 0 |
| `func_800E3AA4` | `yaw_relative_to` | `current.toml` | 501 | 501 | 0 |
| `func_800E40AC` | `View::heading` | `current.toml` | 500 | 0 | 0 |
| `func_800E3D0C` | `box_is_visible` | `current.toml` | 500 | 0 | 0 |
| `func_800E3DC0` | `short_box_is_visible` | `current.toml` | 525 | 0 | 0 |
| `func_800E3E8C` | `sphere_is_visible` | `current.toml` | 508 | 0 | 0 |
| `func_800E3EFC` | `point_is_visible` | `current.toml` | 564 | 0 | 0 |
| `func_800E3F8C` | `point_is_below_top_plane` | `current.toml` | 564 | 0 | 0 |
| `func_800E3D0C` | `box_is_visible` | `current.toml` | 500 | 0 | 0 |
| `func_800E3DC0` | `short_box_is_visible` | `current.toml` | 525 | 0 | 0 |
| `func_800E3E8C` | `sphere_is_visible` | `current.toml` | 508 | 0 | 0 |
| `func_800E3EFC` | `point_is_visible` | `current.toml` | 564 | 0 | 0 |
| `func_800E3F8C` | `point_is_below_top_plane` | `current.toml` | 564 | 0 | 0 |
| `func_800E41CC` | `ViewContext::save` | `current.toml` | 500 | 0 | 0 |
| `func_800E4208` | `ViewContext::restore` | `current.toml` | 500 | 0 | 0 |
| `func_800E4244` | `move_towards` | `current.toml` | 508 | 0 | 0 |
| `func_800E4278` | `ViewContext::clear` | `current.toml` | 500 | 0 | 0 |
| `func_800E4290` | `ViewContext::clear` | `current.toml` | 500 | 0 | 0 |
| `func_800E42A8` | `ViewContext::current` | `current.toml` | 500 | 0 | 0 |
| `func_800E42B4` | `ViewContext::set_current` | `current.toml` | 500 | 0 | 0 |
| `func_800E42E4` | `ViewContext::set_projection_override` | `current.toml` | 502 | 0 | 0 |
| `func_800E42F0` | `ViewContext::load_orthographic` | `current.toml` | 504 | 0 | 0 |
| `func_800E443C` | `compose_view_projection` | `current.toml` | 520 | 0 | 0 |
| `func_800E44FC` | `ViewContext::load_perspective` | `current.toml` | 500 | 0 | 0 |
| `func_800E44FC` | `ViewContext::load_perspective` | `current.toml` | 500 | 0 | 0 |
| `func_800E4628` | `ViewContext::forget_matrices` | `current.toml` | 500 | 0 | 0 |
| `func_800E4640` | `ViewContext::reload_projection` | `current.toml` | 500 | 0 | 0 |
| `func_800E46A4` | `ViewContext::transform_by_clip_matrix` | `current.toml` | 500 | 0 | 0 |
| `func_800E46D4` | `ViewContext::perspective_normalisation` | `current.toml` | 500 | 0 | 0 |
| `func_800E46E0` | `set_projection_segment` | `current.toml` | 500 | 0 | 0 |
| `func_800E40DC` | `unproject_from_current_screen` | `current.toml` | 2804 | 0 | 0 |
| `func_800E4140` | `is_on_current_screen` | `current.toml` | 548 | 0 | 0 |
| `func_800E4190` | `project_to_current_screen` | `current.toml` | 500 | 0 | 0 |
| `func_800C4B90` | `ViewLenses::add_shake` | `lens.toml` | 518 | 0 | 0 |
| `func_800C4C34` | `project_to_screen` | `lens.toml` | 500 | 0 | 0 |
| `func_800C4E58` | `unproject_from_screen` | `lens.toml` | 608 | 0 | 0 |
| `func_800C5008` | `scale_to_viewport` | `lens.toml` | 500 | 0 | 0 |
| `func_800C5094` | `apply_fov` | `lens.toml` | 504 | 0 | 0 |
| `func_800C5148` | `ViewLenses::set_fov` | `lens.toml` | 504 | 0 | 0 |
| `func_800C51A4` | `ViewLenses::set_zoom` | `lens.toml` | 506 | 0 | 0 |
| `func_800C5094` | `apply_fov` | `lens.toml` | 504 | 0 | 0 |
| `func_800C5148` | `ViewLenses::set_fov` | `lens.toml` | 504 | 0 | 0 |
| `func_800C51A4` | `ViewLenses::set_zoom` | `lens.toml` | 506 | 0 | 0 |
| `func_800C517C` | `ViewLenses::fov` | `lens.toml` | 502 | 0 | 0 |
| `func_800C5190` | `ViewLenses::zoom` | `lens.toml` | 502 | 0 | 0 |
| `func_800C5464` | `ViewLenses::reset` | `lens.toml` | 500 | 0 | 0 |
| `func_800C54CC` | `ViewLenses::store` | `lens.toml` | 502 | 0 | 0 |
| `set_widescreen` | `WidescreenSetting::set` | `aspect.toml` | 502 | 0 | 0 |
| `func_80015CE8` | `WidescreenSetting::apply_viewport_aspect` | `aspect.toml` | 500 | 0 | 0 |
| `func_80015D14` | `WidescreenSetting::viewport_aspect` | `aspect.toml` | 500 | 0 | 0 |
| `func_80015D14` | `WidescreenSetting::viewport_aspect` | `aspect.toml` | 500 | 0 | 0 |
| `func_800F2984` | `look_at_reflect` | `look_at.toml` | 564 | 0 | 0 |
| `func_800A5320` | `ScreenEdgeDirections::compute` | `screen_edges.toml` | 20 | 0 | 0 |

The traps: the entries of `func_800CA810` and `func_800CA934` with positions
beyond 2^31 / 500 and the entry of `func_800E3AA4` with a yaw difference
beyond the `i32` range; the console stops in the float conversion and the
port panics for the same inputs, with what was stored before compared. No
case is undefined in the port (the test fails if one is).

Not compared, and how they are covered:

| What | Coverage |
|---|---|
| The swap of unordered corners of a mirrored box (`func_800E3D0C`, `func_800E3DC0`) | unit tests of `current.rs`. The harness gives every call of a stub in a case the same out-values, so both corners get the same mirror image and are never unordered [A] |
| A stop of the sine for an angle beyond 2^31 turns inside the lens and rebuild functions | not exercised here; `trig.toml` compares the stop of the sine itself [A] |
| `View::zeroed`, `ViewContext::new`, `ViewLenses::new`, `WidescreenSetting::new` (the zeroed start state) | unit tests; the oracle sets every state word before a case |
| `ViewContext::restore` without a saved view, `ViewContext::reload_projection` without a matrix (panics) | unit tests; the specification keeps both pointers set |
| The encoding of the variants of `Command::Matrix` that no ported function writes (multiply, push) | unit test in `gbi.rs`, with words worked out by hand from `gbi.h` |
| The matrices that `guOrtho`, `guMtxIdent` and `mlMtxApply` write | not compared: they are stubs and write nothing; their arguments and the pointer each receives are compared |
| The seven deferred functions, `func_800CA384` | not ported |

## Design

- **A view is a struct** (`view::View`, 0x168 bytes in the original, every
  byte a float field): position, rotation and lens as inputs; the rotation
  matrices, the view direction, four `Plane`s (left, right, top, bottom) and
  five world-space rays as what the rebuild derives. Getters return values;
  the functions that store component by component before a possible stop
  keep a destination argument.
- **The matrix stack is passed in.** `func_800CAF34` uses the game's matrix
  stack (`bt_core::math::matrix_stack::MatrixStack`) as its scratch matrix
  and leaves it reset to the view's rotation. That is a visible effect on
  state of another module, so `View::rebuild`, `View::reset`, `View::new` and
  `ViewContext::save` take the stack; the oracle compares the whole stack.
- **The current view is a handle.** The original keeps a pointer to a view
  that the frame driver owns. `current::ViewContext` holds a `ViewHandle`
  (an opaque name of the owner, like `ImageHandle` of the foundation) and
  the functions take the view. So the forwarding functions need no context,
  and there is no global and no borrowed view in a long-lived struct.
- **Three traits for what is not ported**: `lens::ViewSlots` (the frame
  driver's viewports and field of view), `current::Mirror` (the map's
  mirror) and `current::MatrixPool` (the frame's fixed-point matrices:
  `guOrtho`, `guMtxIdent`, `mlMtxApply`, `func_80018BC4`). They are called in
  the original's order and only where it calls; the stub log is compared.
- **A matrix in a command is a place in the pool**: `MatrixSlot` (a byte
  offset), which becomes `Address::Frame { buffer: Matrices, offset }`. The
  context remembers slots where the original remembers addresses.
- **ROM content.** The factor at `D_801255C0` is declared as data in the C
  and is an argument of `ScreenEdgeDirections::compute`; the specification
  reads it from the build by symbol.

## Additions to the foundation (unit A0)

| File | Addition |
|---|---|
| `gfx/display_list.rs` | `Command::Matrix { matrix, target, operation, push }` (`gSPMatrix`), `Command::PerspectiveNormalize(u16)` (`gSPPerspNormalize`); re-exports of the two new enums |
| `gfx/modes.rs` | `MatrixTarget { ModelView, Projection }`, `MatrixOperation { Multiply, Load }` |
| `gfx/gbi.rs` | `load_matrix`, `perspective_normalize`, `matrix_target_code`, `matrix_operation_code`; the constants `G_MTX`, `G_MW_PERSPNORM`, `G_MTX_PUSH`, `G_MTX_LOAD`, `G_MTX_PROJECTION`, `MTX_SIZE`; two arms in `encode`; two unit tests |
| `gfx/address.rs`, `combine.rs`, `port_tests/src/display_list.rs` | nothing. No new address kind and no static data: a matrix is `Address::Frame { Matrices }`, the base of segment 8 is whatever `Address` the caller passes, the call of segment 8 is `Address::Segmented` |

No existing variant or encoding is changed, and none was found wrong.

## What the oracle compares

- **The view**: its whole byte image after every call (all 360 bytes are
  fields), so a write to a field a function must not touch shows.
- **The state**: the matrix stack (31 matrices and the pointer), the seven
  globals of `core2/1EBCFC0.c`, `widescreen_enabled`, the block
  `D_8012A9A0` with the letterbox bytes this unit must leave alone, the five
  vectors of `core2/1E7EC10.c`.
- **Pointers** as references: the matrix a getter returns (the view and the
  offset), the current view, the saved view (a block of the served heap with
  the bytes of the copy), the remembered matrices (the pool and the offset).
- **Lists**: the commands of `func_800E42F0`, `func_800E44FC`,
  `func_800E4640` and `func_800E46E0`, with the matrix addresses as
  references into the pool.
- **The heap**: the allocation of `func_800CA334` and `func_800E41CC`, the
  free of `func_800CA364` and `func_800E4208`.
- **The stub log**: every call of the mirror, the view slots and the matrix
  functions with its arguments (the seven floats of `guOrtho`, the field of
  view the frame driver receives, the source vector of a mirror image).
- Branches on a stub's value have an entry each: the mirror off and on, the
  fixed-point overflow off and on, equal and unequal viewport heights.

## Mutation check

201 mutations, one at a time, each run against the whole oracle test (the
port was rebuilt for each and the file restored after it; the sources were
compared with a copy afterwards): every comparison, boundary, constant, store,
sign, order of operands, command, and question to a trait that the 109
functions have (90 in `view.rs`, 59 in `current.rs`, 20 in `lens.rs`, 5 in `aspect.rs`, 16 in `look_at.rs`, 6 in `screen_edges.rs`, 5 in `gbi.rs`). Script `scripts/mutate.py` of the worker with
its logs `scripts/mutation_first_run.log` and `scripts/mutation.log` (not
kept in the repositories).

**188 caught, 13 survived.** The first run caught 186 (one mutation did not
apply, a pattern that rustfmt had joined into one line; it is caught now).
One survivor showed a gap, which is closed:

- *The sphere test with `<` for `<=`* (`View::sphere_is_visible`): no case
  had a centre exactly its radius outside a plane. `view.toml` has an entry
  for it now (the view at the origin, a centre at the origin, a radius of
  0); the mutation is caught.

The survivors:

| Mutation | Why it survives |
|---|---|
| `box_is_visible`: the corner chosen by `normal > 0` instead of `>= 0` | equivalent: for a component of exactly 0 both corners give a term of 0 |
| `perspective`: `near <= 1` instead of `near < 1` | equivalent: at 1 the assignment stores 1 |
| `perspective`: `far <= near + 100` instead of `<` | equivalent: at equality the assignment stores the same value |
| `perspective`: `near + far < 2` instead of `<= 2` | unreachable: after the two clamps the sum is at least 102, so the branch that returns 0xFFFF is dead code of the original (kept) |
| `perspective`: another value in the clamp's positive branch | unreachable: the depth translation `2nf / (n - f)` is negative for every near below far, which the clamps guarantee |
| `perspective`: `<= -32767` instead of `< -32767` at the clamp | equivalent at the edge: the clamp then recomputes the near distance it already has. The pair that hits the edge exactly (16383.5 and 32767) is an entry of `view.toml` now and matches on both sides of the comparison |
| `yaw_relative_to`: `while difference <= 0` instead of `< 0` | equivalent: a difference of 0 becomes 360 and the second loop takes it back to 0 |
| `box_is_visible` and `short_box_is_visible` with a mirror: the ordering of the mirrored corners removed, its comparison reversed, the corners passed in the other order (4 mutations) | a gap that cannot be closed with the harness as it is: both corners get the same mirror image from the stub, so they are never unordered and never differ. Covered by the unit tests `a_hidden_box_is_tested_again_in_the_mirror` and `unordered_mirror_corners_are_swapped_per_component` [A] |
| `look_at_reflect`: `<= 127` instead of `< 127` for the cap of a light direction | equivalent: at exactly 127 both branches give 127 |
| `ScreenEdgeDirections::compute`: the offset's z for the centre's z in one corner | equivalent: the offset's z is set to the centre's z |

## Findings

- **[G, unknown]** `func_800E4640`: with the override off and no
  view-projection matrix of the frame, the command gets the physical form of
  a NULL pointer (`0x80000000`). The port panics. `DEVIATIONS.md` §1
  (fragment).
- **[G, latent]** `func_800CB0E8`: the ray index is not checked; 5 reads the
  scale and past the block. The one caller passes 0 to 4. The port panics.
  Fragment.
- **[G, latent]** `func_800C5148`, `func_800C517C`, `func_800C5190`,
  `func_800C51A4`, `func_800C54CC`: the view index is not checked. The port
  panics from 5 on. Fragment.
- **[Q]** `func_800CA1B0`, `func_800CA218`: the left and right frustum
  planes use the aspect ratio times half the vertical field of view as the
  horizontal half angle. The true half angle is `atan(aspect * tan(fov /
  2))`, which is smaller (for the default lens 25.9 degrees against the 26.7
  the planes get), so the culling keeps a small margin. Reproduced; whether
  it is an approximation or intended is not known (open questions of the
  TU).
- **[D]** `func_800CA3F4`: target, position and distance, declared as two
  integers and a float array. Fragment `decomp_notes.md`, with eight more
  rows: the local structs of `core2/1EA3AA0.c` (the `s32` pitch and yaw, the
  struct called `Actor`), the float results left in `$f0`, the K&R
  definitions without parameters, the swapped names `box_max` and `box_min`,
  the `s32` radius and the unused parameter in `core2/1EBCFC0.c`, the `s32`
  zoom and the call without an argument in `core2/1E9E480.c`, the
  `OSLogItem` in `core1/1E2C940.c`, `D_801255C0`.
- **[D]** The mapping's notes for `core2/1EA3AA0.c` placed the perspective
  normalisation and the halving of `func_800CB124` in the backend. They are
  what the function computes, and the normalisation goes into a command, so
  they are ported (rust_notes updated in the fragment).
- **[Q]** `func_800CA384` is listed under `bt_render::camera` (`functions =
  "all"`) and is the defragmentation hook: its target should be
  `none::replaced_by_std`. The fragment format cannot change a target; the
  open questions of the TU say so.
- **[Q]** (answered by runner step I17) The seven deferred functions needed
  one thing: a stub that returns a pointer to an object of the case (the
  view and the viewport of a slot). With it six of them are ported; see
  "The projections and the shake" below.
- **[Q]** `D_8012D510` and `D_8012D550` are read by two functions without
  callers and written by nothing in the decomp; `D_8012D554` is written and
  never read; the five vectors of `func_800A5320` have no reader. All are
  ported as they are (guide §6.6) and are candidates for a later clean-up.
- **[Q]** `D_801255C0` is declared as data (`extern const u8[]`, read as a
  float) and so treated as ROM content. It looks like a float constant of
  the TU's own code. If the author sees it as a literal, it becomes a named
  constant (not proposed as an R-1.10a exception: it follows from no public
  standard).
- **[Q]** `guOrtho` and `guMtxIdent` are libultra, `mlMtxApply` and
  `func_80018BC4` belong to `bt_render::gfx`. All four are methods of one
  trait here (`MatrixPool`), because all four need the frame's matrix pool
  and the fixed-point matrix, which the gfx unit designs. At integration the
  later unit replaces the trait's implementation by the real pool; whether
  `guOrtho` is ported (it is public libultra source) or stays a platform
  call is that unit's decision.
- **[A]** The functions take the view where the original reads a global
  pointer; a NULL current view (a stop of the console at address 0) has no
  counterpart. The specification keeps the pointers set.
- **[A]** Mirror corners that arrive unordered, and stops of the sine inside
  the lens and rebuild functions, are not compared (table above).
- **[A]** A viewport of 0 by 0 is the invalid operation 0/0 on the console
  (a stop) and a NaN in `WidescreenSetting::viewport_aspect`. The
  specification keeps the width at 1 or more.
- **[A]** B-10: entries of 17 functions have the special values off,
  each with the count of differing cases and none with them off;
  `func_800CA558` differs for a field of view of exactly 180 degrees (a
  subnormal cotangent). All are judged unreachable and listed in the
  fragment `deviations_sec5.md`.
- **[E]** The equivalence decisions are in the module docs: the allocation
  and free of a view as a value and its drop, the saved view as a `Box`, the
  `bool` flags (`widescreen_enabled`, `D_8012D508`), `far * 1.0`, the colour
  copy and padding of the look-at lights, the in-place rotations as copies.
- **Functions without a caller** (ported and verified, marked in their
  docs): `func_800CA768`, `func_800CA794`, `func_800CA7BC`, `func_800E3A08`,
  `func_800E3B88`, `func_800E3BD4`, `func_800E3EFC`, `func_800E4040`,
  `func_800E4064`, `func_800E4088`, `func_800E40AC`, `func_800E4244`,
  `func_800E46A4`, `func_800E46D4`; `func_800C5094` and `func_800E443C` have
  callers in their own TU only.

## The projections and the shake (runner step I17)

Six of the seven deferred functions are ported with the stub feature of I17
(VERIFICATION §3, "Pointers as stub outputs"): `func_800C4B90`,
`func_800C4C34` and `func_800C4E58` in `lens.rs`, `func_800E40DC`,
`func_800E4140` and `func_800E4190` in `current.rs`. `ViewSlots` got four
methods for what they ask of the frame driver: `view` (`func_800A8984`),
`viewport_size` (`func_800A89A0`, whose handle the original only reads the
size from), `fov` (`func_800A8AD4`) and `current` (`func_800A89F8`).

- **[E] Stubs, not the split screen under `allow`.** `func_800A8984` and
  `func_800A89A0` are ported (`SplitScreen::view`, `SplitScreen::viewport`)
  and could run for real with the pane table `D_80127688` as a state block.
  The functions use stubs instead: the frame driver is the other side of an
  interface of the architecture (`ViewSlots`, R-7.4), its other callees in
  this TU are stubs already, the split screen hands out handles and not the
  views, and a pointer field of a state block cannot be NULL, so the NULL
  tests of `func_800C4B90` would not run. In the specification the view is
  an object of the layout `View` that the stub returns a pointer to, NULL in
  a quarter of the cases of `func_800C4B90`.
- **[E]** The view and the viewport as `Option`s, the reads of the view
  before the viewport is asked for, the argument the C leaves out and the
  aliasing of `func_800C4E58` are in the module doc of `lens.rs`.
- **[A]** A slot without a view stops the console at address 0 in the two
  projections (they do not test the pointer); the port panics. The
  specification keeps the view set there.
- **[A]** B-10: `func_800C4B90` has the special values off (12 of 662 cases
  differ with them on, none with them off): the product of a shake just
  above the smallest normal float with an aspect ratio below 1. Fragment
  `deviations_sec5.md`.
- **[Q]** `func_800C54F0` stays deferred, now for one reason: it advances
  the letterbox bar of its slot in place and calls `func_800C524C`, which
  are `bt_render::effects`. Its lens part (`func_80015CE8`, `func_800CA6F0`,
  `func_800CA558`, `func_800CA510`, `func_800CAF34` on the slot's view,
  which it writes) needs nothing new from the harness: the view object a
  stub hands out is compared after the call.
- **[Q]** `func_800E40DC` always returns 1.0; the port keeps the return
  value. Its one caller (`overlays/ch/lensflare.c`) decides whether it is
  used.
- **[D]** `func_800C4B90` calls `func_800A8984` without an argument (the row
  of `core2/1E9E480.c` in DECOMP_NOTES); the stub log shows the view index
  in the register, in all 518 cases.

Mutation check by hand (each mutant against the specifications, then
reverted):

| Mutant | Function | Mismatches |
|---|---|---|
| the view is not tested for `None` | `func_800C4B90` | 123 of 518 |
| neither the view nor its absence is looked at | `func_800C4B90` | 123 of 518 |
| the slot's field of view plus 1 | `func_800C4B90` | 257 of 518 |
| times 4/3 in place of over 4/3 | `func_800C4B90` | 256 of 518 |
| the viewport's x is not added | `func_800C4C34` | 39 of 500 (the cases on the screen) |
| in front if the depth is below `+1e-05` | `func_800C4C34` | 2 of 500 |
| the camera-to-world matrix in place of world-to-camera | `func_800C4C34` | 351 of 500 |
| `width <= x`, `x <= 0`, `y <= 0`, `height <= y` (one at a time) | `func_800C4C34` | 0 of 500 each; each caught by the edge cases built by hand (below) |
| the camera's position is not added | `func_800C4E58` | 547 of 608 |
| the flat lens is not tested | `func_800C4E58` | 61 of 608 |
| the near plane added in place of subtracted | `func_800C4E58` | 474 of 608 |
| a depth of 100 in place of 200 | `func_800E40DC` | 2804 of 2804 |
| the rotation is not written | `func_800E40DC` | 2804 of 2804 |
| "in front" in place of "on the screen and in front" | `func_800E4140` | 271 of 548 |
| the slot after the current one | `func_800E4140`, `func_800E4190` | all (the stub log) |

The edges of the viewport were a gap of the specification: a projected
coordinate that is exactly 0, the width or the height is not reached by
random positions, so the four mutants of the comparison survived the
generated cases. The test `the_edges_of_the_viewport_are_on_the_screen`
(`port_tests/tests/render_camera.rs`) closes it with nine cases built by
hand (a view along -z with a cotangent of 1 and a viewport of 128 by 128,
where a point at depth 64 lands on whole pixels without rounding): the
original puts the four edges on the screen and half a pixel past each edge
off it, and the port agrees; each of the four mutants fails the test.
"On the screen" alone in `is_on_current_screen` is an equivalent mutant: a
point on the screen is in front. No other mutant survived.


## Wave 3 tail (2026-11-14)

`func_800C54F0` (the update of a frame for one view slot) is ported as `ViewLenses::update`
(`core2/1E9E480.c`); with it all 12 functions the mapping gives to `bt_render::camera::lens` are ported.

### Findings: bt_render::camera::lens (from core2/1E9E480.c)

- **[D]** `func_800C54F0`: `func_800A89A0()` is called without its argument; the register still holds the view
  index (the same artefact as `func_800C4B90`'s call). The port passes the index. Row for DECOMP_NOTES in the fragment.
- **[D]** `func_800C54F0`: `func_800CA6F0(view, ((s32 *) D_8012AA04)[view_index])` passes the zoom as the `s32` the block
  declares; the callee takes a float and the call has no prototype, so the word is read back as the float. The port
  passes the float.
- **[E]** The update asks for the viewport before the view (`func_800A89A0`, `func_800A8984`), `func_800C4B90` the other
  way round; the port keeps each order (the stub log is compared). The viewport's size is read from the handle
  without a call (`ViewUpdateSlots::viewport_size_of`), the view behind the handle is changed in place
  (`ViewUpdateSlots::view_mut`); the trait adds those to `LetterboxSlots` (an addition: a new trait, nothing
  existing changed).
- **[E]** `func_80015CE8` is called for real (`WidescreenSetting::apply_viewport_aspect`) on the view the
  handle names, as the original does; the adapter does the same inside `set_bar_height`, where the letterbox
  spec stubs it (`LetterboxSlots::apply_viewport_aspect`).
- **[A]** A bar that reaches its full height while the slot has no viewport or no view would pass the missing
  handle to `func_800C524C`, whose callees read through it. The port has no missing handle there and panics;
  the oracle does not compare it (`lens_update_unseated.toml` keeps the bars far from their height, so that the
  guard runs and the viewport is not made lower). Nothing in the port or the oracle shows that the game
  opens a bar on such a slot.
- **[A]** The field of view the driver holds (`func_800A8AD4`) is a fixed 60 degrees in the specification: with a random
  one the final field of view reaches 180 degrees, where `View::set_fov` differs by the flush of a subnormal
  cotangent (B-10, DEVIATIONS §5, known for that function). The update adds the shake offsets to it; the
  reachability of 180 degrees is the one of that row (the base field of view of a slot is 1 to 179 degrees, the offsets are sums of
  shakes).
- **[G, latent]** The view index is not checked (an index of 5 or more reads and writes the neighbouring fields of the
  block); the port's arrays have five elements and panic, as for the other functions of the unit.

### Verification

Two specifications beside `lens.toml`: `lens_update.toml` (the slot always has a viewport and a view; the bars hold
small numbers, so that an opening bar's height plus step falls below, on and above its full height, and a closing bar goes
below 0 in a step; the final state of the letterbox, the lens block, the view and the matrix stack are compared)
and `lens_update_unseated.toml` (each handle is NULL in a quarter of the cases; the bars are far from their full
height). The letterbox (`func_800C524C`, in the TU), the view (`core2/1EA3AA0.c`), the viewport's aspect ratio
(`func_80015CE8`, `func_80015D14`) and the sine unit run for real; the stubs are the frame driver's (the handles
of the slot as objects of the case, I17; the rectangles, I16; the field of view the driver holds and the one the
lens hands over; the move of the viewport, `func_80015B34`). Adapter: `port_tests::render_camera` (`lens_update`,
`UpdateSlots`, which reads a view from its object when the port first asks for it and writes it back). Result:
1502 cases per specification, 0 traps, 0 mismatches. Verification kind: `snapshot`, as the rest of the file
(the update writes no display list).

### Mutation check

25 mutants of `ViewLenses::update`; 23 caught, 1 survived and 1 declared equivalent from the start:

| Mutant | Verdict |
|---|---|
| `set_fov` after `set_aspect` | equivalent: each setter recomputes every field that depends on the other (the edge rays and the left normal), so the final view is the same; no trap arises in the domain (0 traps) |
| `aspect_offset = 0.0` in place of `= fov_offset` | equivalent: the field of view offset has just been set to 0.0 |
