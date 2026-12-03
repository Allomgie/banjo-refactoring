# Port report: `actors::player::states::first_person::camera` (S5, camera)

## Wave 4d unit s5/camera — the first person's glue to the camera in `overlays/bs/firstp.c`

Worker w3, session W4_P02. Status: **15 of 15 functions ported and verified**, all in
`crates/bt-game-core/src/actors/player/states/first_person/camera.rs` (1512 bytes of code, none aliased on main, none deferred or
dropped; the 8-byte jump stub of `bsfirstp_entrypoint_2` is not ported). The TU stays `in_progress`.

### Functions: cases, traps, mismatches (oracle run w3-o0006, the last; see the last section)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_808015C0` | `view_from_player` | 300 | – | 0 |
| `func_80801640` | `current_fov` | 300 | – | 0 |
| `func_80801668` | `set_fov_target` | 300 | – | 0 |
| `func_808016A0` | `step_fov` | 300 | – | 0 |
| `func_8080175C` | `snap_fov` | 300 | – | 0 |
| `bsfirstp_entrypoint_2` | `apply_first_person_camera` | 300 | – | 0 |
| `func_8080187C` | `open_look` | 300 | – | 0 |
| `func_808018E0` | `close_look` | 300 | – | 0 |
| `func_80801928` | `update_camera` | 300 | – | 0 |
| `func_808019B0` | `refresh_near` | 300 | – | 0 |
| `func_808019EC` | `reapply_camera` | 300 | – | 0 |
| `func_80801A34` | `open_and_apply` | 300 | – | 0 |
| `func_80801A5C` | `force_look` | 300 | – | 0 |
| `func_80801A98` | `view_reached_head` | 300 | – | 0 |
| `func_80809250` | `apply_death_camera` | 300 | – | 0 |

### Deviations from the plan

- **Services: a narrow trait, not `CameraWorld`.** L1's first-person mode is not on main as a unit; main's `CameraWorld` has
  methods for the head's position and angles, the view's start and the smooth byte, but is a trait of dozens of methods that the
  adapter cannot implement. The calls go through the new narrow trait `CameraServices` (rule (12); one method per original callee:
  the panes' lens `func_800C517C`/`func_800C5148`, the two camera lookups, the limits, the frozen byte, the head setters and the
  view's start and smooth byte (`_ncba1p_entrypoint_6`, `_7`, `_2`, `_4`, `_10`), the near plane's two setters, the look view's
  query, opening, closing and range, `camera_is_dynamic`, the interrupt byte's getter and setter, and `bone_sample`). Bound
  `CameraBounds: FirstPersonStateBounds + CameraServices`. The concrete world implements it by delegating to `CameraWorld`, the
  player control and L1. No deferred entry.
- **`bone_sample`** is one service method for the two callees `func_800D674C` (the animation asset) and `func_800E0050` (the bone's
  transform): the adapter issues both stubs in the original's order. The port has no caller of `BoneTransform` on main to reuse.
- **The pane's fov** (`func_800C517C`, `func_800C5148`) has no method of a world trait on main (`ViewWorld` has the zoom and the
  shake only); it is in `CameraServices`.
- **Look view by the player's slot.** `func_800A5004`/`func_800A5044` take the control block and the region tracker in the port's
  free functions; the service takes the player, the concrete world supplies the blocks.

### C lookups

- **`bsfirstp_entrypoint_2`, `func_80809250`** (kind: [D] check, assembly of `oracle_build/us`, section `.bsfirstp`): ep2 calls
  `func_80111590` with the limits 0, 0, 360, 360 (not in the plan) and passes the view data's word 0 to `func_8010FD60` in `$a1`
  (the float's bits, the callee's second argument after a pointer); `func_80809250` reads the eye height at +8 of the view data
  (the C names it `local_1`: it is word 2, as in `func_808015C0`) and calls `func_800A4CA8` twice, before each head setter.
- **`func_8080175C`** (the plan's [D]): `func_800A4C68` is called without an argument and `$a0` still holds the player; the port
  passes the player.
- C of the 15 functions read once (the plan's rows are short): nothing else differed from the plan.

No value of a ROM table is in the code, the tests, the specification's comments or this report: the view data row is read from the
build's table by symbol (the combat's `[[rom]]` words).

### Glitch candidates and narrowed domains

- **A null camera**: a player without a dynamic camera or a camera of its view slot hands a null on to the original's camera
  functions; the port panics ("first_person camera: the player has no dynamic camera" / "has no camera"). The look view that just
  opened is missing: "first_person camera: the look view did not open". The oracle's stubs hand out the numbers 1 to 7 (and a
  non-zero look view after the opening). DEVIATIONS row 1 (`deviations.md`).
- **A player without the first person's memory** (the hooks `func_808019EC` and `func_80801A5C` outside the session; Q-4dS5-7):
  `memory()` panics "first_person: the player holds no first person memory". DEVIATIONS row 2.
- **B-10**: the specification keeps the subnormal specials on for every entry (no `b10` text); the oracle run w3-o0006 passed with
  them, so there is no §5 row (the run w3-o0005 had the `b10` texts on; the stricter form was tried afterwards).
- **Domains**: the player's slot is 0 (the adapter's roster has one player); the fov values are 1 to 120 with the specials 0, 30, 45,
  90; the memory's fov and target are drawn equal, near each other (below and above 0.5), or apart.

### Mutation round

First job w3-0001: 61 mutants, 59 caught (oracle), 2 survived: `m018` (`step < 0.5` as `<=`) and `m019` (`distance > 0.5` as `>=`):
equivalent (at the boundary both branches give 0.5). Second job (`--only m018,m019`, `expect = "equivalent"`):
expected-equivalent.

### Declarations added or missing

Added: `CameraServices`, `CameraBounds`; no new data type (the memory's `fov` and `fov_target` were on main). Missing: nothing.
`mapping/types.toml`: no fragment (no type to catalogue).

### Deferred entries closed

None; none opened.

### Names across groups

No catalogue name added.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_first_person_camera` has `SPEC`, `SPECS` and `candidate`. It reuses the combat adapter's loaders (now
`pub(crate)`: `tables_of`, `load_player`, `store_player`, `PLAYER`, `int`, `float`, `set_array3`; its `load_memory` and
`store_memory` gained the two fov floats) and the world helper `actors_player_states_first_person_world`.

### Files and fragments

Port: `camera.rs`, the specification `first_person_camera.toml`. Runner: the adapter, the test
`port_tests/tests/actors_player_states_first_person_camera.rs`, `lib.rs` (`pub mod`), the combat adapter's visibility. Fragments in
`integration/`: `mapping.toml`, `lib_rs.txt`, `deviations.md`.

### Gate and oracle runs

Oracle runs: 6 (w3-o0001 to w3-o0006): o0001 did not build (a borrow in the test), o0002 and o0004 failed on the specification's
`allow` list (sibling functions of the overlay, the animation family, then a name that needs an overlay not loaded), o0003 on
`per_call` of the look view's query, o0005 passed (15 entries × 300 cases, 0 mismatches), o0006 passed without the `b10` texts.
The gate and the mutation result are in the messages to the coordinator.
