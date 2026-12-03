## Findings: bt_game_core::subsystems::camera::pod::{node_cam, fixed} (from `overlays/nc/pod/ucam.c` and `fixpos.c`; wave 4d, unit l1/pod_node_cam, worker w5)

Of the plan `l1/pod_node_cam.md` this unit ports **31 functions**: 25 of `ucam.c` (the node camera, 5,564 bytes of code) into
`crates/bt-game-core/src/subsystems/camera/pod/node_cam.rs` and 6 of `fixpos.c` (the fixed camera) into
`.../pod/fixed.rs`. Dropped (D-20): `ncpoducam_entrypoint_1` and `_6`, `ncpodfixpos_entrypoint_1` and `_2` (the handle table's
dereference and free). Four functions the plan merges into the pod's own items stay with the pod unit (see "Deferred"). Both TUs
are `in_progress`.

Two specifications, `verification/specs/bt_game_core/subsystems/camera/pod_node_cam.toml` (overlays `ncpoducam`, `suspline`,
`susplinet`, `mlspline`; 25 entries, 3000 cases each, 75,000 cases) and `pod_fixed.toml` (overlay `ncpodfixpos`; 6 entries, 18,000
cases); `callees = "tu"` in both. The real overlays of the splines (L8) run in the node camera's spec; the heap's handle table, the
pod's entry points, the camera database's getters, the clocks, the game flags and the two TU-internal look-at functions are stubs
on both sides. Adapters `port_tests/src/subsystems_camera_pod_node_cam.rs` and `..._fixed.rs`, oracle tests
`port_tests/tests/subsystems_camera_pod_node_cam.rs` and `..._fixed.rs`.

### Design

- `NodeCamera` (0x68 bytes): the two spline handles are `Option<Box<SplineFollower>>` and `Option<Box<TimedSpline>>`, the kind a
  newtype `NodeCameraKind` (5, 6, 8, `UNSET` 0xFF; any other byte builds no spline), the state the closed `NodeCameraState`
  (the literals 0 to 3). `PodFixedCamera` (0x44 bytes) with the closed `PodFixedState`.
- Two narrow traits, one method per original callee outside `bt_core` and the unit: `NodeCameraWorld: ProgressWorld` (the L8 timed
  spline's `advance_timed_spline` takes a `ProgressWorld`; the camera's own calls are `clear_progress_flag` for the branch flag
  and the splines' hooks) and `FixedCameraWorld`. The heap's dereferences stay visible as hooks (`lookup_*`, `free_*`,
  `adopt_*`), because the oracle compares the stub log.
- The builders walk the node chain with one helper (`walk_chain`): the original walks it twice (the length pass, the build pass)
  and the successor getter answers each walk.
- Idioms: I1 the fall-through switches of `func_808007D0` and `func_80800854` (kinds 5 and 6 run, 8 falls into the empty case) are
  one `match`; I2 the flag test's result is handed on as the key's `on`; I3 state 2 reports and applies the view only.

### Pulled forward from the pod's unit

`LookAt { target, point, smoothing_started }`, `SubCameraFlags(i16)` (with `from_pod` and `any`) and `CameraStep`
(declared by `pod::dialog` before; `dialog` re-exports it) are declared in `pod.rs`, exactly as `l1/pod.md` and the
`p4d/l1` stand-ins have them (checked field by field); the pod unit takes them over. They are needed by both cameras, which are
ported before the pod's own items.

### Functions ported

All entries: 3000 cases, **0 traps, 0 mismatches** (oracle w5-o0004 for the fixed camera and w5-o0010 for the node camera, runs
after the last change; earlier runs listed under Counts).

| Original | Rust item | Traps | What the cases hold |
|---|---|---|---|
| `func_80800000_ncpoducam` | `NodeCamera::reset_view` | 0 | any camera block |
| `ncpoducam_entrypoint_0` | `create_node_camera` | 0 | the allocator's handle 1, the mode flag (only the bytes the original writes are compared: V5) |
| `ncpoducam_entrypoint_2` | `start_at_node` | 0 | node kinds 5, 6, 8 and 7, chains of 1 to 5 nodes, the splines held before (none or both) |
| `ncpoducam_entrypoint_3`, `_4`, `_5` | `track_target`, `NodeCamera::set_flags`, `NodeCamera::flags` | 0 each | actors with every stamp, flags with the low bits and others |
| `func_80800160_ncpoducam` | `free_splines` | 0 | none, one or both handles |
| `func_808003A8_ncpoducam` | `relative_spline_view` | 0 | kind 6, the flags TRACK_TARGET, SMOOTH_LOOK_AT, RELATIVE_TO_TARGET, the smoothing byte, a tracked actor (still there or not) or the placed one, the look-at's answer |
| `func_80800704_ncpoducam` | `position_spline_view` | 0 | kind 5, the look-at's answer, field of view 40 in a third |
| `func_808007D0_ncpoducam` | `step_spline` | 0 | kinds 5, 6 and others, paused and moving followers, progress at the thresholds |
| `func_80800854_ncpoducam` | `report_progress` | 0 | the pod's answers 3, 4, 5 differing per call, a cut jumped or not |
| `func_80800944_ncpoducam` | `advance_time` | 0 | the intro sync byte, kinds 5, 6, 8, timed splines at keys and between |
| `func_80800A18_ncpoducam` | `timed_spline_view` | 0 | a timed spline at keys and between |
| `func_80800A94_ncpoducam` | `apply_view` | 0 | every kind, field of view 40 or not |
| `func_80800B74_ncpoducam` | `check_end` | 0 | the hold flag, the pod's answers, splines at the end threshold |
| `func_80800CB8_ncpoducam` | `chain_length` | 0 | chains of 1 to 5 |
| `func_80800D28_ncpoducam`, `func_80800F64_ncpoducam`, `func_80801274_ncpoducam` | `build_timed_spline`, `build_relative_spline`, `build_position_spline` | 0 each | chains of 1 to 5, the nodes' numbers (ascending with repeats) and flags, the allocator's handle; the real constructors and samplers of L8 run |
| `func_8080145C_ncpoducam` | `set_state` | 0 | states 0 to 3, every node kind |
| `ncpoducam_entrypoint_7` | `update_node_camera` | 0 | states 0 to 3, kinds 5, 6, 8 and others, every flag, the first-frame byte, the pod's answers |
| `ncpoducam_entrypoint_8` | `crosses_this_frame` | 0 | kinds 5 and 6 (kind 8 is V6) |
| `ncpoducam_entrypoint_9`, `_10` | `passed`, `progress` | 0 each | every kind; marks at the progress, at the previous progress, or random |
| `ncpoducam_entrypoint_11` | `NodeCamera::set_look_point` | 0 | any point |
| `ncpodfixpos_entrypoint_0` | `PodFixedCamera::new` | 0 | the allocator's block |
| `func_80800118_ncpodfixpos` | `set_fixed_state` | 0 | both states, node positions and rotations |
| `ncpodfixpos_entrypoint_3`, `_4`, `_5` | `start_fixed_at_node`, `track_fixed_target`, `PodFixedCamera::set_flags` | 0 each | nodes, actors, flag words |
| `ncpodfixpos_entrypoint_6` | `update_fixed_camera` | 0 | both states, the look-at's answer, the field of view at 40 or not |

Unit tests in `node_cam.rs` (the tests of what the oracle cannot give): every kind runs to the end and releases; hold with
`HOLD_AT_END`; the first frame of `ADVANCE_FIRST` is skipped once (V5); the chain length and the builder per kind; the
node without a successor panics; the flag getter without an answer keeps the previous node's flag (timed spline) and cut
bit (kinds 5 and 6); V4 and V6 panics; the crossing test of kind 5 is false; `passed` and `progress` follow the kind.

### Deviations from the plan

- `free_splines`, `passed` and `progress` are free functions with the world, not methods of `NodeCamera` (the plan declared them
  as methods): each makes a heap call (`func_8001B798`) the oracle sees.
- The traits are `NodeCameraWorld` and `FixedCameraWorld`; the plan's `PodWorld` stand-ins are not on main. `NodeCameraWorld`
  requires `ProgressWorld` (see Design).
- `step_spline` hands the sampler the game's frame time also while the follower is paused (the sampler ignores it then; reading
  the clock has no effect in the original or in any world).
- The getters of the camera database answer `Option`: a node without a field leaves the channel as it is (zero) and the flag and
  number locals keep the previous node's value (the original's stack leftover); see the glitch candidates.

### C lookups

`overlays/nc/pod/ucam.c` and `fixpos.c` read for: the fall-through switches of `func_808007D0` and `func_80800854`; which of the
getters write into the spline's points (named per getter and index in the adapter's stub log); the zoom hand-over of
`func_80800A94` (kinds 5 and 8 only, at the field of view 40); the order of the pod lookups in the fixed camera (the pod is asked
before the look-at, in the node camera inside the pod's view call); the second parameter `func_808003A8` and `func_80800704`
never read; the first-frame byte at +0x64 read before it is ever written. No decompiled text, assembly or ROM value is in the
repositories.

### Glitch candidates and narrowed domains

| Function | Original | Port |
|---|---|---|
| `ncpoducam_entrypoint_N` (look-at, kind 6) | the tracked number (+0x20) is read before the tracking call writes it (V4) | panic "node camera: tracked number never written"; the oracle's number is always written |
| `ncpoducam_entrypoint_0` | the heap block's unwritten bytes (+0x64 first-frame byte, the anchor, fov, zoom, number, smoothing) are uncleared (V5) | they are zero (the first frame of `ADVANCE_FIRST` is skipped once); no panic; the oracle compares only the bytes the original writes |
| `ncpoducam_entrypoint_8` | the crossing test of kind 8 is handed no frame time (V6) | panic "node camera: the crossing test has no frame time"; the oracle's kind is 5 or 6 |
| `func_80800B74`, `func_80800CB8`, `func_80800D28`, `func_80800F64`, `func_80801274` | a node without a successor loops for ever (budget exceeded) | panic "node camera: node {n} has no successor"; the oracle's chains end in -1 |
| `func_808003A8_ncpoducam` | a node of kind 6 without an actor number reads a stack leftover | panic "node camera: node has no actor number" |
| the builders | a getter that answers nothing leaves the local as it was | zero channel, previous flag and number (unit tests) |
| `func_808007D0` and the frame entry | a looping follower stepped past the last key reads beyond the channel (L8's G2) | the L8 panic; the oracle keeps looping followers below progress 0.9, with slow speeds and no cut keys |

DEVIATIONS rows: fragments `integration/deviations.md` (6 rows) and `integration/deviations_sec5.md` (2 rows; the float
entries of the node camera and the fixed camera's frame; unreachable through the callers).

### Deferred entries closed

None. Four new deferred entries (`integration/deferred.toml`): `func_808001F0_ncpoducam` (the look-at's is-still-there),
`func_8080021C_ncpoducam` (the look-at's update), `func_80800000_ncpodfixpos` and `func_808001A8_ncpodfixpos` (the same two for the
fixed camera): merged into the pod's own items by the plan; the pod unit is not on main. The cameras reach them through the world
traits, and the oracle runs them as stubs of both sides.

### Helpers

None: both adapter modules have `pub const SPEC:` and `pub fn candidate`; the oracle tests hold their own helpers (`populate`,
`fill_follower`, `fill_timed`, `set_chain`, `set_numbers`, `shape_camera`). Both modules need their `pub mod` line
(`integration/lib_rs.txt`).

### Mutation check

157 mutants (operator and semantic edits of `node_cam.rs` and `fixed.rs`: constants, flag tests, channel and key indices, event
numbers, answers kept or not, signs, call orders), each against the oracle target of its file and the unit tests of the
module. First round w5-0001 (158 mutants on the tree before the changes below): 148 caught by the oracle, 1 caught by a unit
test, 9 survived, 0 build errors:

| Mutant | Reason / action |
|---|---|
| `n13` created first-frame byte | the creation leaves the byte uncleared in the original (V5): not comparable by the oracle; the unit test of the first frame catches it |
| `n55` clock read while paused | equivalent: the sampler ignores the time of a paused follower and reading the clock has no effect; the code now reads it always (no mutant left) |
| `n62`, `n63` cut answer not kept / its left test dropped | gap: the stubbed pod answered the same value at every call; the oracle's answers now differ per call |
| `n74`, `n75` zoom for kind 6 / not for kind 8 | gap: no case had the field of view exactly 40 from the spline; the splines' first channel is 40 in a third of the cases |
| `n100` to `n103` flag local forgotten | gap: the oracle's getters always answer (domain); unit tests for a getter without an answer added |

The final round is a full job of the final tree; its ticket, `result.md` and counts are in the final message (the report is
written before that submit).

### Counts

Oracle runs: 10 (fixed camera o0001 to o0004, o0004 green; node camera o0005 to o0010, o0010 green; the earlier ones failed on
spec and adapter faults: an allow list naming an overlay the unit does not load, the marker field as a plain word instead of
a pointer, stub argument types, the callee `func_800EF6A8` missing from the allow list, handles of 0 for the views, a looping
follower past its last key). Gate runs: see the final message.
