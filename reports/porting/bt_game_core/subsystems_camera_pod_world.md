## Findings: bt_game_core::subsystems::camera::pod (world functions and facades of `overlays/nc/pod.c` and `overlays/ca/pod.c`; wave 4d, unit l1/pod, worker w5)

Of the plan `l1/pod.md` this unit ports the rest of the pod: **59 functions**, 36 of `nc/pod.c` (4 were ported by step K-pod, the rest here
as world functions F1 to F45) and 23 of `ca/pod.c` (the main camera's facades G1 to G21), into
`crates/bt-game-core/src/subsystems/camera/pod.rs`. With the 4 merged copies of `ucam.c`/`fixpos.c` the list is 63 functions, 6,612 bytes.
Dropped (D-20): the handle table's dereference and free in `ncpod_entrypoint_0` and `_1`.

Two new specifications, `verification/specs/bt_game_core/subsystems/camera/pod_world.toml` (45 entries) and `pod_facades.toml` (32 entries),
`callees = "tu"`; the node-camera and fixed-camera specs (`pod_node_cam.toml`, 25 entries; `pod_fixed.toml`, 6 entries) are re-run
because their look-at is now real. Adapters `port_tests/src/subsystems_camera_pod_world.rs` and `..._facades.rs`, helper module
`..._support.rs`; oracle tests `port_tests/tests/subsystems_camera_pod_world.rs` and `..._facades.rs`.

### Design

- Four narrow traits, one method per original callee outside the unit, so the Rust stub log equals the C one: `PodRootWorld` (the
  controller: mode, `find_pod`, camera updates, resets), `PodLensWorld` (pane lens, letterbox, retraces, cutscene), `PodPlayerWorld`
  (the main player and the marker's model centre), `PodSubCameraWorld` (the three sub-cameras' block lookups and entry points).
  `PodWorld` is their blanket combination with `CameraState + ActorWorld`.
- `find_pod(camera) -> bool` mirrors each call of `func_80110024`; the `*_block` hooks mirror the sub-camera block lookups. Their
  results are not used by the port (it holds the typed `PodCamera`); the oracle compares the calls.
- `ReplyRef::DialogCamera` is missing on main, so `PodReply` has a `DialogCamera(CameraRef)` variant and the root world sets the
  reply pointer through a hook (`set_reply_pointer`).
- `free_pod` returns the `Box<Pod>`; the adapter writes it back into its object.
- `is_still_there`, `track` and `update_look_at` are the merged items of `nc/pod`, `ucam` and `fixpos` (aliases on the items);
  the node and fixed camera call them through `ActorWorld + PodPlayerWorld`; the stand-ins in `node_cam.rs`/`fixed.rs` are gone.
  `FixedCameraWorld` gained `find_pod(camera)`, called before the look-at.
- The `CameraWorld` pod stand-ins in `camera.rs` stay as root hooks (the controller's own unit owns them).
- Facade V6: the facades that never test the camera panic for a main player without a camera.

### Functions ported

All entries 0 mismatches (final runs: fixed o0001, node camera o0009, pod world o0012, pod facades o0013).

| Original | Rust item | What the cases hold |
|---|---|---|
| `func_80800000_ncpod`, `func_80800038_ncpod` | `freeze_player`, `unfreeze_player` | frozen or not, any player |
| `func_8080006C_ncpod`, `func_808000AC_ncpod` | `hook_cutscene_skip`, `unhook_cutscene_skip` | the NO_SKIP flag, hooked or not |
| `ncpod_entrypoint_0`, `_1` | `create_pod`, `free_pod` | lens and retraces of the pane; letterbox, flags, skip hook |
| `func_80800314_ncpod`, `ncpod_entrypoint_5`, `_6` | `pass_event_to_camera`, `send_pod_event`, `message_pod_target` | owners none/node/dialog/fixed, event 11, answers 4, 5 and others, targets there or gone |
| `ncpod_entrypoint_7`, `_12` | `set_pod_target`, `set_pod_camera_kind` | kinds 0 to 3 from every kind |
| `ncpod_entrypoint_14`, `func_808007D8_ncpod`, `ncpod_entrypoint_15`, `_19` | `update_pod`, `apply_pod_flags`, `set_pod_letterbox`, `set_pod_flags` | every flag combination, pacing bits, pose set or not |
| `ncpod_entrypoint_16`, `_17`, `_18`, `_27` | `enter_pod`, `leave_pod`, `pod_owner`, `release_pod` | in the pod already or not, keep-view, the reset flags |
| `ncpod_entrypoint_20`, `_32`, `_26`, `_33` | `start_node_camera`, `start_fixed_camera`, `enter_pod_with_node_camera`, `enter_pod_with_fixed_camera` | with and without track and target |
| `ncpod_entrypoint_21` to `_25`, `_28` to `_31` | the dialog setters and the node-camera queries | the sub-camera's block lookups and the forwarded values |
| `func_808002E8_ncpod`, `func_808001F0_ncpoducam`, `func_80800000_ncpodfixpos` | `is_still_there` | numbers -1, matching and not |
| `func_808001A8_ncpodfixpos`, `func_8080021C_ncpoducam` | `update_look_at` | track, player, keep and smoothing, the first-frame byte |
| `capod_entrypoint_0` to `_22` | `main_*` facades (G1 to G21; `_14`, `_15`, `_22` are one `main_release_pod`) | the main camera present or absent where the original tests it |

Unit tests in `pod.rs` (43): the K-pod tests plus the lifecycle (enter, leave, free), the kind switch, the event routing and the panics V1 to V5.

### Deviations from the plan

- Four traits instead of the plan's one `PodWorld`; `PodWorld` is a blanket combination.
- `PodReply::DialogCamera` and the reply-pointer hook (see Design).
- The node and fixed specs changed: the look-at is real now; the marker is never null (V2); the `Heap` layout has a typed marker field.
- Facade V6 narrowing (below).

### C lookups

`overlays/nc/pod.c` and `ca/pod.c` read for: the order of the `func_80110024` calls in each entry; which entries test the camera before the
call and which do not (the V6 split); the reply register of `func_80101074`; the pacing mask 0x60000 and its 4/3/saved retraces; the
letterbox speed 2 or 0; which sub-camera each entry expects.

### Glitch candidates and narrowed domains

| Function | Candidate | Port / oracle |
|---|---|---|
| every function that reads the pod | V1: the camera has no pod | panic "pod: the camera has no pod"; the oracle's cameras have one |
| `is_still_there`, `update_look_at`, `live_target` | V2: marker none while its number is set | panic "pod: tracked marker is none but its number is set"; the oracle always stores a marker |
| the entries that forward to a sub-camera | V3: the kind's handle is not the expected sub-camera | panic "pod: the sub-camera is not the one the entry expects"; the oracle sets the kind per entry |
| `is_still_there` | V4: the tracked number was never written | panic "pod: tracked number never written" |
| `set_pod_camera_kind` | V5: kind outside 0 to 3 | panic "pod: camera kind outside 0 to 3"; the oracle draws 0 to 3 |
| the `main_*` facades that do not test the camera | V6: the main player has no camera | panic "pod: main player without a camera"; the oracle's camera word is 1 to 7 there |

DEVIATIONS rows: fragment `integration/deviations.md` (6 rows). No B-10 rows: the pod functions copy values or compare them; the
oracle draws the special float values and found none.

### Deferred entries closed

4: `func_808001F0_ncpoducam` and `func_80800000_ncpodfixpos` (`is_still_there`), `func_8080021C_ncpoducam` and `func_808001A8_ncpodfixpos`
(`update_look_at`); `integration/deferred.toml` removes them.

### Helpers

`port_tests/src/subsystems_camera_pod_support.rs` (no `pub const SPEC:`): `framework_of`, `marker_model_centre`, `main_player_position`,
`main_player_aim_offset`, `populate` (stub-value overrides, the kind per entry, stamps and flags of tracked markers). Needs its `pub mod`
line (`integration/lib_rs.txt`, with the two adapters).

### Mutation check

387 mutants over every function body of `pod.rs` outside the tests (generator `w5/make_mutants.py`, 359 mutants: comparisons
swapped, `&&`/`||` swapped, negations dropped, conditions negated, integer and float constants moved by one, booleans flipped,
`+ - *` swapped, flag, owner, kind, mode and step constants rotated, forwarded arguments changed (`participant + 1`, `!keep_view`,
the target or track dropped, the flags zeroed) and statement calls removed), plus 20 hand-written ones (`m...`) and 7 for the lines
this unit changed in `node_cam.rs` and `fixed.rs` (`x...`: the `find_pod` call, the stored look-at, the look-at's answer, the
still-there test). Each runs against the oracle targets that hold the function (world, facades, node camera, fixed camera) and the
unit tests of the module.

Rounds: w5-0001 (43 hand mutants): 41 caught, 2 survived (the marker look-at's smoothing) -> unit test
`the_look_at_of_a_marker_copies_the_centre_once_and_smooths_afterwards`. w5-0002 (same 43): all caught. w5-0003 (397 mutants, first
generated set): 332 caught, 10 caught by a unit test, 3 survived, 52 build errors (the generator's argument swaps of unequal types,
removed since). Survivors of w5-0003: `_ => CameraStep::NO_CAMERA` -> `RUNNING` in `update_pod` and `PodFlags(0)` -> `PodFlags(1)`
in `leave_pod`: equivalent (the status is only compared with `POD_LEFT`; the reset word only with the two reset flags; marked
`expect = "equivalent"` with a reason); `zoom != 1.0` -> `zoom != 2.0` in `update_pod`: a gap (no case had the zoom exactly 2 at the
field of view 40), closed by a unit-test case. Round w5-0004 (395 mutants, second generated set): 370 caught, 11 caught by a unit test, 2 expected-equivalent (the two above), 8 build
errors (a dropped target or track where the call takes a marker: the generator skips them now) and 4 survivors: the sub-camera flags
handed to the node and fixed camera (`set_node_camera_flags`, `set_fixed_camera_flags` in `start_fixed_camera`,
`enter_pod_with_fixed_camera`) and the facade `main_start_fixed_camera`'s flags. Gap: the adapter's hook sent the raw flag word and
ignored the value the port hands on; the hook now asserts that the port's value is the low half of the raw word (oracle runs o0014
world and o0015 facades, green). The last round is a full job of the final tree; its ticket, `result.md`, counts and the hash line are
in the final message (this report is written before that submit).

### Counts

Oracle runs: 15 (o0014 and o0015 re-ran world and facades after the flag assert; fixed o0001; node camera o0002 to o0009, o0009 green; pod world o0010 to o0012, o0012 green; pod facades o0013). The
failures were adapter and populate faults: marker none with a number (V2), pushed objects unmapped, an untyped pointer token in a
block, V3 per entry, input array pointer tokens. Gate runs: see the final message. Mutation tickets: w5-0001 to w5-0003 and the last round (final message).
