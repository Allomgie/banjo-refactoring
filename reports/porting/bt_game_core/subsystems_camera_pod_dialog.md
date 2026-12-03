## Findings: bt_game_core::subsystems::camera::pod::dialog (from `overlays/nc/pod/dialog.c`; wave 4d, unit l1/pod_dialog, worker w3)

Of the plan `l1/pod_dialog.md` this unit ports all **38 functions** of the TU that the plan keeps (10,608 bytes of code);
`ncpoddialog_entrypoint_0` and `_3` (the allocation and release of the block) are dropped (D-20). They go into
`crates/bt-game-core/src/subsystems/camera/pod/dialog.rs` (the module was two comment lines).

Specification `verification/specs/bt_game_core/subsystems/camera/pod_dialog.toml` (one file, overlays `ncpoddialog` and
`mlspline`, `callees = "tu"`: 38 entries, 3000 cases each, 114,000 cases), adapter `port_tests/src/subsystems_camera_pod_dialog.rs`,
oracle test `port_tests/tests/subsystems_camera_pod_dialog.rs`. The ROM table `D_80802A40_ncpoddialog` (96 bytes, eight
`Vec3`) is ROM content: the spec declares its 24 float words as `[[rom]]` entries named `step_0` to `step_23`, and the port reads
them through the trait ([`DialogFramingSteps`]); no value is in any file of the repositories.

### Design

- One record `DialogCamera` (0x21C bytes; two `Participant`s, the path, rotations and look points as arrays of ten).
- Pure geometry as free functions (`project_point`, `grow_screen_bounds`, `offset_by_rotation`, `interpolate_angles`,
  `interpolate_values`, `place_arc_points`, `clear_sphere`, `shot_is_close_up`, `shot_matches`); shot methods that touch only the
  record on `DialogCamera`; the functions that call the world or send events take `(world, camera)`.
- One narrow trait `DialogCameraWorld`, one method per original callee outside `bt_core` (`dialog_mut`, `pod_player`,
  `pod_set_pose`, `pod_set_field_of_view`, `framing_steps`, `pane_rect`, `map_ray_hit` with the default `path_ray_hit`,
  `pod_event`, `send_main_player_interrupt`, `in_climb_state`, `in_first_person_class`, `player_camera_pose`, `view_pose`,
  `select_node`, `node_position`, `node_rotation`, `frame_delta`). No deferred entry is needed (every service is a narrow
  method, none is a blanket impl).
- The recursion of `func_80800D10`'s step loop stays a loop with the same bounds (`repeat_step_while`).

### Functions ported

All entries: 3000 cases, **0 traps, 0 mismatches** (oracle w3-o0013; the `b10` entries are listed under deviations).

| Original | Rust item | Traps | What the cases hold |
|---|---|---|---|
| `func_80800000` | `DialogCamera::aim_point` | 0 | participants 0 and 1, the boxes and positions random with the specials |
| `func_8080008C` | `choose_side` | 0 | the sides forced and free, both participants' positions |
| `func_80800128` | `project_point` | 0 | pane rectangles of a real screen in three quarters; in three quarters a point that projects exactly onto the left edge and onto, above or below the top and bottom edge (found with the port's own projection, see the test), camera at the origin; no special value for the point (plan O9) |
| `func_80800338` | `set_dialog_state` | 0 | states 1 and 2, the pod's answers; shots that frame somebody |
| `func_80800584` | `grow_screen_bounds` | 0 | bounds equal to the point's projection on some of the four sides (the growth tests' tie), `has_bounds` 0 and 1 |
| `func_80800698`, `func_808006D4` | `frames_b`, `frames_a` | 0, 0 | every shot from -1 to 10 and beyond |
| `func_80800710` | `project_boxes` | 0 | shots that frame somebody (2 to 6, 8, 9); both participants' boxes |
| `func_80800A98` | `offset_by_rotation` | 0 | the eight step offsets (ROM words), rotations with the angle specials |
| `func_80800B28` | `framing_step` | 0 | steps 0 to 6; the margin test of steps 5 and 6 (see survivors) |
| `func_80800D10` | `refine_framing` | 0 | shots 2 to 6, 8, 9; budget of 60M instructions |
| `func_80801058` | `rebuild_if_pending` | 0 | the flag set and clear, shots that rebuild |
| `_1` | `update_dialog_camera` | 0 | rebuild pending, holding and moving, the pod's answer 3, 4 or 5; movement 0 to 2 |
| `_2` | `DialogCamera::new` | 0 | the zeroed block the allocator hands out, the hand-out stub |
| `func_808012A0` | `read_camera_pose` | 0 | the pose destinations (start, path, the inputs' objects) by caller; first person and climbing |
| `func_80801310` | `set_start_pose` | 0 | the pose of the player's camera and the pod's |
| `func_808013C0`, `func_80801504` | `has_line_of_sight`, `path_is_clear` | 0, 0 | the map ray's hit and miss at each of the ten points (stub values drawn per case) |
| `func_808015CC` | `move_along_path` | 0 | movement 0 to 2, progress across the 0.15 and 0.85 edges, the player's interrupt |
| `func_808017F4` | `set_up_shot` | 0 | every shot, the movement types |
| `func_8080189C`, `func_80801A30`, `func_80801AC0` | `interpolate_angles`, `interpolate_values`, `place_arc_points` | 0 each | ten angles, values and points with the angle specials |
| `func_80801B98` | `build_path` | 0 | shots that frame somebody, the arc and its look points |
| `func_80801DB8`, `func_80801E78`, `func_80801F88` | `close_up`, `side_on`, `over_the_shoulder` | 0 each | angles with the specials, both participants, the flip |
| `func_80802048` | `clear_sphere` | 0 | a sphere between the focus and the camera (the swing and its nudging loop), and in an eighth the first test's tie (whole numbers on an axis) |
| `func_8080230C`, `func_808023B4` | `apply_clearance`, `compute_shot` | 0, 0 | both participants' spheres, every shot, the pulled-back loop |
| `_4`, `_5`, `_6` | `set_participant_box`, `set_participant_position`, `set_participant_rotation` | 0 each | participants 0 and 1; new values on both sides of the change threshold of 10 (current plus or minus 9.99, 10 and 10.01) |
| `_7`, `_8`, `_9` | `set_side`, `set_node`, `set_shot` | 0 each | the sides, nodes and shots (9 with the node database stubs, the player's interrupt) |
| `_10`, `_11` | `shot_is_close_up`, `shot_matches` | 0, 0 | every shot from -1 to 10 and beyond |

No unit tests were added (every function is covered by the oracle).

### Deviations from the plan

- The trait is `DialogCameraWorld` (the plan's `PodWorld`/`PodCamera` stand-ins are not on main); the group crate's stand-ins
  were not copied.
- Types are named `DialogCameraState` (the plan's `DialogState` clashes with `bt_assets::text::dialog::DialogState` in
  `mapping/types.toml`) and `PaneEdges` (an alias; `ScreenRect` exists in `bt_render`).
- `DialogMove`, `DialogShot`, `CameraStep` are newtypes over the original's byte or int (open sets, plan O1/O2), not closed
  enums, except the state (`DialogCameraState`, closed: the literals 1 and 2).

### C lookups

`overlays/nc/pod/dialog.c` read for: the order of the tests in `func_80800128` (the left edge is tested twice, the right one
never, so the flag is true only on the left edge: the port keeps it); `func_80800B28`'s `min`/`max` swap into
`func_80800710`; `func_808015CC`'s speed edges (the last edge value carries between 0.15 and 0.85); `func_80802048`'s one-float
call of `func_800F05F8`; the zeroed state `_2` receives from the allocator; the hand-out stub `func_8001B798` for `_1`/`_2`.
No decompiled text, assembly or ROM value is in the repositories.

### Glitch candidates and narrowed domains

| Function | Original | Port |
|---|---|---|
| `func_808015CC`, `_1` | movement outside 0 to 2: the speeds are stack garbage | panic "dialog camera: movement without speeds"; oracle movement 0 to 2 |
| `_4`, `_5`, `_6` | participant outside 0, 1 writes into the following fields | panic "dialog camera: participant out of range"; oracle participant 0 and 1 |
| `func_80800710`, `func_80800B28`, `func_80800D10` (and the rebuild functions) | a shot that frames neither participant (-1, 7, 10 and beyond): the bounds are stack garbage | panic "dialog camera: shot frames nobody"; the populate picks a shot that frames somebody for the projecting functions and any shot but the non-framing ones for the rebuilding ones |

DEVIATIONS rows: fragment `integration/deviations.md` (the three glitch candidates) and `integration/deviations_sec5.md` (the 25
entries whose spec has `b10`: a subnormal angle or product reaches an int conversion or flush; unreachable through the callers).
Also kept out of the domain: the point exactly in the camera's plane and axis in `project_point` (a NaN result whose bits differ
between the console and the PC, plan O9).

### Deferred entries closed

None (no entry of `mapping/deferred.toml` named this TU's functions).

### Helpers

None: the adapter module has `pub const SPEC:` and `pub fn candidate`; the test file holds its own helpers (`edge_point`,
`near_threshold`, `populate`).

### Mutation check

Operator mutants of `dialog.rs` (627 candidate sites, 420 sampled), each tried against the oracle entries of the function it sits
in. Ticket w3-0002 (420 mutants, first pass: 21 survived); after strengthening `populate` (pane rectangles, bounds equal to the
projection, points on the rectangle's edge, the sphere tie), w3-0003 re-ran the 21 (8 caught, 13 survived) and w3-0004 the tie
mutants of `clear_sphere` and `project_point` (2 caught, 1 survived). The coordinator's review asked for the margin and tie
mutants of `framing_step` and `refine_framing` to be caught: `populate` now steers them (see below), and the final round, w3-0007
(`--only` the 7 mutants, on the final tree), caught all 7 (w3-0006 on the tree before this report: 7 of 7 caught as well).

How the 7 are reached: the test reads the framing offsets of the build into memory (never into a file) and, for `framing_step`
(steps 5 and 6) and `refine_framing`, sets both participants to boxes of no size at the origin without a turn, the camera's
rotation to zero and a pane rectangle of a real screen. It then moves the camera position by a few floating-point steps, asking
the port's own `framing_step`, until the projected point lies exactly on the aim: between 19 and 20 pixels from the left or top
edge (the `20` to `19` mutants), exactly on the right, top or bottom margin (the `<` to `<=` mutants), or exactly on the whole
number of the pane's centre (the two ties of `refine_framing`). The port's projection is itself checked against the original by
the same oracle, so the steering takes no assumption from the port.

Remaining survivors, 4 mutants, with reasons (all accepted in the review):

| Mutant | Reason |
|---|---|
| `grow_by_box-394-33`, `-34` (`*` to `/`) | `half * sx` with `sx` equal to -1.0 or 1.0: a division by 1.0 or -1.0 gives the same float; equivalent |
| `set_participant_box-587-137` (`<` to `<=`) | the radius is the larger of width and depth; on a tie both give the same value; equivalent |
| `project_point-685-169` (`>` to `>=`) | differs only for a depth of exactly zero, where the result is NaN or infinity; kept out by plan O9 (the NaN's bits differ between machines) |

### Counts

Oracle runs: 15 (o0001 to o0015; o0014 failed to build, o0015 green). Gate runs: see the final message.
