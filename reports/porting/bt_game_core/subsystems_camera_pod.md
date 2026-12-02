# Port report: `subsystems::camera::pod` (L1, unit 6)

## Wave 4d step K-pod — the pod's four forward-called entry points of `overlays/nc/pod.c`

Worker w5, session W4_P03. Status: **4 of 4 functions ported and verified** (100 bytes), in
`crates/bt-game-core/src/subsystems/camera/pod.rs`. The other 37 functions of the TU and the facades of `ca/pod.c` are
the later units' (`pod_dialog`, `pod_node_cam`, `pod`).

### Functions: cases, traps, mismatches (oracle run w5-o0002)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `ncpod_entrypoint_4` | `Pod::player` | 300 | – | 0 |
| `ncpod_entrypoint_8` | `Pod::set_pose` | 300 | – | 0 |
| `ncpod_entrypoint_9` | `Pod::set_field_of_view` | 300 | – | 0 |
| `ncpod_entrypoint_11` | `Pod::set_zoom` | 300 | – | 0 |

Specification: `verification/specs/bt_game_core/subsystems/camera/pod.toml` (primary `overlay = "ncpod"`: the four
functions only read and write the pod's fields and call the vector copy, which runs for real, so none depends on the load
address). The pod is a 0x4C-byte layout with the position, rotation, field of view, zoom, player and pose flag named; the
other bytes are random and must come back unchanged.

### Deviations from the plan

- **S1: `Pod` without the `camera` field.** The sub-camera (T5: `PodCamera` with `DialogCamera`, `NodeCamera`,
  `PodFixedCamera`) needs the types of the units `pod_dialog` and `pod_node_cam`, which are not on main. Left out of `Pod`:
  `camera` (+0x00 to +0x05 and the kind byte +0x41). All other fields of S1 are declared. Approved by the coordinator.
- **The `Pod` placeholder** of `subsystems/camera/controller.rs` (K0-D) is replaced by `pub use ...::pod::Pod;` and its one
  test line uses `Pod::default()` (approved). `Pod` derives `Default` (the plan has `Debug` only) for that test and for the
  adapters that build a pod for a camera.
- **`PodFlags`** keeps 4d-0's declaration and gets T1's named bits and `any`; `PodOwner` (T3) and `TrackedMarker` (T7) are new.

### C lookups

`ncpod_entrypoint_4`, `_8`, `_9`, `_11`: the assembly (section `.ncpod` of the oracle ELF) to confirm what the plan's C5 says:
`_4` loads +0x38; `_8` copies the first vector to +0x18 and the second to +0x24 with the vector copy, then stores 1 at +0x40
(in that order); `_9` stores the float at +0x30, `_11` at +0x34. Nothing the plan did not say.

### Glitch candidates and narrowed domains

None. No domain is narrowed (the specification's ranges are wide, with the B-10 specials on).

### Declarations added

`Pod` (S1, without `camera`), `PodOwner` (T3), `TrackedMarker` (T7) and the bits of `PodFlags` (T1), in `pod.rs`.

### Deferred entries closed

None.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `subsystems_camera_pod` has `SPEC` and `candidate`.

### Files and fragments

Port: `pod.rs`, `controller.rs` (the re-export and one test line), `verification/specs/bt_game_core/subsystems/camera/pod.toml`.
Runner: `port_tests/src/subsystems_camera_pod.rs`, `port_tests/tests/subsystems_camera_pod.rs`, `lib.rs` (`pub mod` and the
registry entry), and one literal in the controller's adapter (`Pod::default()`). Fragments in `integration/`: `mapping.toml`
(the TU stays `planned`), `types.toml` (a complete `Pod` entry with its 15 fields in offset order, `PodFlags`, `PodOwner`,
`TrackedMarker`), `lib_rs.txt`. No deviations rows are needed.

### Unit tests

Four in `pod.rs`: a new pod tracks no marker, the pose is copied and marked set, the lens and the player are plain fields, the
flag bits are tested by mask.

### Gate and oracle runs

Oracle runs: 2 (w5-o0001 failed to build: the controller's adapter still had the literal `Pod {}`). The gate result and the
mutation result are in the messages to the coordinator.
