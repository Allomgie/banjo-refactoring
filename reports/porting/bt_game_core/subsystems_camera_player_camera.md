# Port report: `subsystems::camera::{player_camera, deflect, start, wibble, modes::fixed_pos_rot}` (L1, unit l1/player_camera)

## Wave 4d unit l1/player_camera: the player's camera calls, the deflect pushes, the fixed view, the start placement and the wibble

Worker w4, session W4_P04. Status: **37 of 37 functions ported and verified** (16 of `overlays/pl/camera.c`, 14 of `nc/fixposrot.c`,
1 of `nc/start.c`, 2 of `nc/ba/deflect.c`, 4 of `ch/camerawibble.c`) in `crates/bt-game-core/src/subsystems/camera/{player_camera,
deflect, start, wibble}.rs` and `modes/fixed_pos_rot.rs`. The five TUs are complete. Of the 38 functions of the five TUs one is dropped
(`ncfixposrot_entrypoint_1`, the free of the 0x1C block: D-20, the view is a `Box` on the camera) and two are one Rust function
(`func_8080004C_chcamerawibble` forwards to `func_8080006C_chcamerawibble`: `wibble_update` with both aliases).

### Per function: cases, traps, mismatches (oracle run w4-o0004, 8 tests, 37 entries, 0 mismatches)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `plcamera_entrypoint_0` | `player_camera::reset_player_camera` | 300 | 0 | 0 |
| `plcamera_entrypoint_1` | `player_camera::check_first_person_interrupt` | 300 | 0 | 0 |
| `plcamera_entrypoint_2` | `player_camera::set_player_dynamic_mode` | 300 | 0 | 0 |
| `plcamera_entrypoint_3` | `player_camera::set_player_dynamic_active` | 300 | 0 | 0 |
| `plcamera_entrypoint_4` | `player_camera::set_player_dynamic_position` | 300 | 0 | 0 |
| `plcamera_entrypoint_5` | `player_camera::set_player_dynamic_rotation` | 300 | 0 | 0 |
| `plcamera_entrypoint_6` | `player_camera::deflect_player_camera` | 1500 | 0 | 0 |
| `plcamera_entrypoint_7` | `player_camera::deflect_player_camera_from_sphere` | 1500 | 0 | 0 |
| `plcamera_entrypoint_8` | `player_camera::place_player_camera_behind` | 300 | 0 | 0 |
| `plcamera_entrypoint_9` | `player_camera::set_player_camera_target` | 300 | 0 | 0 |
| `plcamera_entrypoint_10` | `player_camera::player_dynamic_mode` | 300 | 0 | 0 |
| `func_80800300_plcamera` | `player_camera::nearby_probe_prop` | 1500 | 0 | 0 |
| `plcamera_entrypoint_11` | `player_camera::look_from_player_at` | 1500 | 0 | 0 |
| `plcamera_entrypoint_12` | `player_camera::queue_camera_placement` | 300 | 0 | 0 |
| `plcamera_entrypoint_13` | `player_camera::queue_player_camera_turn` | 300 | 0 | 0 |
| `plcamera_entrypoint_14` | `player_camera::player_camera_pose` | 300 | 0 | 0 |
| `ncbadeflect_entrypoint_0` | `deflect::push_out_of_cylinder` | 2500 | 0 | 0 |
| `ncbadeflect_entrypoint_1` | `deflect::push_out_of_sphere` | 2500 | 0 | 0 |
| `ncfixposrot_entrypoint_0` | `FixedView::new` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_2` | `FixedView::look_at` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_3` | `FixedView::set_roll` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_4` | `FixedView::set_rotation` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_5` | `FixedView::set_position` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_6` | `fixed_pos_rot::apply_fixed_view` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_7` | `fixed_pos_rot::fixed_view_from_node` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_8` | `fixed_pos_rot::fix_camera_at_node` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_9` | `fixed_pos_rot::release_fixed_camera` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_10` | `fixed_pos_rot::fix_camera` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_11` | `fixed_pos_rot::fix_camera_looking_at` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_12` | `FixedView::position` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_13` | `FixedView::rotation` | 500 | 0 | 0 |
| `ncfixposrot_entrypoint_14` | `fixed_pos_rot::start_fixed_letterbox` | 500 | 0 | 0 |
| `ncstart_entrypoint_0` | `start::find_camera_start` | 1500 | 0 | 0 |
| `chcamerawibble_entrypoint_0` | `wibble::wibble_kind` | 20 | 0 | 0 |
| `func_8080000C_chcamerawibble` | `wibble::wibble_first_update` | 1500 | 0 | 0 |
| `func_8080004C_chcamerawibble` | `wibble::wibble_update` | 1500 | 0 | 0 |
| `func_8080006C_chcamerawibble` | `wibble::wibble_update` | 1500 | 0 | 0 |

Eight specifications in `verification/specs/bt_game_core/subsystems/camera/` (generated once by the worker's `gen_specs.py`, then
edited by hand: the B-10 notes; do not regenerate): `player_camera.toml`, `player_camera_probe.toml` (the probe functions, whose
cube search receives the address of the ROM id list: load-address dependent, so the overlay is named in `overlays`),
`player_camera_deflect.toml` (the two deflect calls, which run the pushes of `ncbadeflect` for real: `allow ncbadeflect:*`),
`deflect.toml`, `modes_fixed_pos_rot.toml`, `start.toml`, `wibble.toml` and `wibble_descriptor.toml` (the descriptor getter, whose
address moves with the relocated overlay). Every root call is a stub that hands out objects of the case (the controller, the dynamic
camera, the player record, the prop); the harness logs each stub's arguments and pointees, so the order and the routing of every
call are compared. `D_80800510_plcamera` (the 16-byte ROM id list) is declared as case state in the probe specification; the port
gets it from `PlayerCameraServices::probe_ids` and its values are written nowhere.

### Deviations from the plan

- **D1: narrow per-TU service traits instead of the plan's stand-in world bounds.** The plan's `PlayerCameraWorld`/`CameraWorld`
  bounds are not what main has: main's `CameraWorld` already declares the up-calls of the leaves (`reset_player_camera_from_view`, ...)
  that these functions implement. The functions here therefore take their own narrow traits: `PlayerCameraServices` (24 methods, one per
  original callee that the oracle stubs; names distinct from `CameraWorld`'s to stay unambiguous), `DeflectServices`, `StartServices`,
  `FixedViewServices` and `WibbleServices`; `PlayerCameraWorld` is the composite of the first two with a blanket impl. Binding them
  in the concrete `World` is a follow-up (the coordinator agreed).
- **D2: probe ids through a service.** `D_80800510_plcamera` is ROM data: `PlayerCameraServices::probe_ids() -> CameraProbeIds` (the
  plan put it in `LeafTables`; `camera.rs` is not edited).
- **D3: V10 extended.** The panic "player camera: no camera (`<original>`)" of the plan is joined by "player camera: no dynamic camera
  (`<original>`)" for a camera without its dynamic camera (the C reads through NULL in both cases; one message per entry).
- **D4: `start_prop_yaw` is an `i32`.** The plan said f32. The C of `ncstart_entrypoint_0` has no declaration of
  `_gspropctrl_entrypoint_12` (implicit `int`), which returns the high nine bits of the prop's parameter word: the original converts that
  integer (found by the oracle, o0002); the stub of the specification returns an `i32`, drawn 0 to 511.
- **D5: the wibble's descriptor.** `wibble_kind` sets only the two hooks (`update`, `first_update`); the descriptor's other words are the
  build's (plan checklist).
- **D6: edits outside the five files (agreed with the coordinator).** `camera/controller.rs`: the provisional `struct FixedView {}` is
  replaced by `pub use ...::fixed_pos_rot::FixedView;` and its literal (about line 781) by `FixedView::default()`;
  `mips-runner/port_tests/src/subsystems_camera_support.rs:322`: `Box::new(FixedView {})` became `Box::new(FixedView::default())`.
  No mutants on these two lines. `camera.rs` (`LeafTables`) is not edited.
- **D7: the original's letterbox halfword.** `FixedView::letterbox` is a `bool`; `ncfixposrot_entrypoint_14` stores a 1 over any value
  (the adapter forces the 1; the port's bool cannot tell a store of 1 over a non-zero halfword from no store).

### C lookups

- `overlays/nc/start.c`: `_gspropctrl_entrypoint_12` is called without a declaration (implicit `int`); its callee
  (`overlays/gs/propctrl.c`) returns `word >> 23`. The call converts the integer to float (D4).
- `overlays/pl/camera.c` `func_80800300_plcamera`: the prop's position is fetched before the distance test; the test is `dist² <
  4_000_000` (strict). `plcamera_entrypoint_11` (look): positions, offsets, dot, `active = 0`, then (only for dot > 0) the probe, the
  look and a pitch bias of +10.
- `overlays/nc/ba/deflect.c`: the early returns are strict (`reach * reach < dist`; equal pushes), the random direction is drawn in
  x, (y,) z order; the speed of both calls from `plcamera` is 1000.
- `overlays/ch/camerawibble.c`: the speed is `instance_number * 10` (bits 15 to 7 of the behaviour flags), the amplitude the actor's scale;
  `func_8080004C` forwards to `func_8080006C` (K&R, the actor passes through).

### Findings

- The oracle found the `int` return of `_gspropctrl_entrypoint_12` (D4), the unsized symbols `func_800136E4` and `func_80013970`
  (not allow-able by name: the harness resolves `allow` names among sized functions; they run through the callers' allow lists), and the
  halfword store of `ncfixposrot_entrypoint_14` (D7).

### Glitch candidates and narrowed domains

- **V10** "player camera: no camera (`<original>`)" and "player camera: no dynamic camera (`<original>`)": the entries `plcamera_entrypoint_0`,
  `_2` to `_5`, `_8` to `_14` (the deflect calls `_6` and `_7` test both pointers as the C and do nothing). Row in DEVIATIONS §1
  (fragment `deviations.md`); not reachable in play as read (every player gets both at creation); the oracle cannot reach it (the stubs
  hand out objects), so the panic messages are covered by unit tests.
- **V11** "fixed view: none (`<original>`)": `ncfixposrot_entrypoint_6`, `_7`, `_9`, `_10`, `_11`, `_14`; reachable through the facade
  `release_main_camera` when the camera is not in mode 3. Row in DEVIATIONS §1; unit tests for each message.
- **B-10** (`b10` notes in the specifications; rows in DEVIATIONS §5, fragment `deviations_sec5.md`): `push_out_of_cylinder`,
  `push_out_of_sphere`, `deflect_player_camera`, `deflect_player_camera_from_sphere`, `FixedView::look_at`, `FixedView::set_roll`,
  `fix_camera_looking_at`, `wibble_update`, `look_from_player_at`.
- **Narrowed domains:** `plcamera_entrypoint_3` takes the value 0 to 255 (stored as a byte); the prop yaw of `ncstart_entrypoint_0` is 0
  to 511 (nine bits); `node_position` / `node_rotation` returning `None` is untestable in the oracle (the stub always writes its
  out-parameter); covered by the unit tests (`a_node_copies_the_parts_it_has`).

### Declarations

New types: `FixedView` (moved from the provisional declaration in `controller.rs`; `controller` re-exports it), `Wibble`, `CameraProbeIds`;
traits `PlayerCameraServices`, `PlayerCameraWorld`, `DeflectServices`, `StartServices`, `FixedViewServices`, `WibbleServices`.
Fragments in `w4/integration/`: `mapping.toml` (five TUs, status ported), `types.toml` (`FixedView` supersedes the provisional entry
of 4b; `Wibble`), `deviations.md` (V10, V11), `deviations_sec5.md` (B-10 rows), `lib_rs.txt`.

### Deferred

None closed, none opened. (None of the 37 functions had an alias on main or an entry in `mapping/deferred.toml`.)

### Helpers

New module of `port_tests/src`: `subsystems_camera_player_camera` (adapter with `SPEC`, `SPECS`, `candidate`; one test world,
`LeafWorld`, implements the five service traits as the stubs of the original's callees). The oracle tests
(`port_tests/tests/subsystems_camera_player_camera.rs`) reuse the ambient driver
(`subsystems_effects_ambient_driver::run`) with the keys `PLAYER_CAMERA_ONLY`, `_CASES`, `_SCALE_VERBOSE`, `_VERBOSE`. The adapter reads
`read_actor`/`write_actor` and the `MAIN` index of `subsystems_effects_ambient_world` (both already `pub(crate)`). Shared files touched
additively: `port_tests/src/lib.rs` (the `pub mod` line, also in `lib_rs.txt`).

### Unit tests

`player_camera.rs` (the order of the root calls, each V10 message with its site, the first-person branches, the probe distance, the look's
branches), `deflect.rs` (the band and reach edges, the random directions, the sphere's centre), `start.rs` (the id ranges of both
modes, the early return, the yaw), `wibble.rs` (the words' places, the first update, `fn_addr_eq` of both hooks), `fixed_pos_rot.rs` (each
function, the letterbox's open and close, each V11 message). The functions that need the sine or arcsine table (`look_at`, the wibble's
update, the look's rotation) are covered by the oracle only (the table is ROM content).

### Oracle and gate runs

Oracle runs: 4 finished tickets (w4-o0001 to w4-o0004): o0001 specification errors (`func_800136E4` is not a sized function), o0002
first real run (the `int` return, the letterbox store, B-10), o0003 verbose run of `ncstart_entrypoint_0`, o0004 the 8 tests, 37
entries, 0 mismatches. Gate runs: see the final message to the coordinator.

### Mutation check

Job file `scripts/mutants.toml` (generated once by `scripts/gen_mutants.py`, then frozen): 95 generated mutants (operators, constants,
call swaps, deleted calls, per function at most six) plus 49 hand-written ones (call arguments swapped, hook rows, stores into the wrong
field, panic sites) and, appended after round 1, three replacements for build errors: 147 in all, in five files (the cfg(test) modules are
not mutated; no mutants on the two root edits of D6). Seven oracle targets (`PLAYER_CAMERA_ONLY` lists of the originals) and five unit
filters.

Round 1 (w4-0001: the first 72; w4-0002: the other 72; tree before the review of the survivors): 126 caught by the oracle, 11 caught by unit
tests (the panic messages, the hook rows, the random draw order, the letterbox's memory, the probe's reach), 2 survived, 5 build errors.
- m027 (`look_from_player_at`, `dot > 0.0` to `dot > 0.01`): survived: no case has a dot in (0, 0.01]. New unit test
  `a_dot_just_above_zero_counts`.
- m059 (`find_camera_start`, `yaw - 180` to `yaw + 180`): equivalent (`expect = "equivalent"` with the reason in the job file): the prop's yaw is
  an integer 0 to 511, exactly representable; the two angles differ by 360, which `normalize_degrees` removes, so the stored float is the same for
  every domain value.
- Build errors m017, m020, m025, m035, m041 (a method or function that does not exist, a wrong argument count): m017 and m020 are covered by
  the hand-written mutants of the same sites; m025, m035, m041 are replaced by n001, n002, n003.

Final round (after the last edit; the tickets are named in the final message with their "source hash of the result = source hash of the final
tree: yes" line): see the final message to the coordinator.
