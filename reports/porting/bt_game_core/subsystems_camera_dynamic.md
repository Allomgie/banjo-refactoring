## Findings: bt_game_core::subsystems::camera::dynamic (from core2/1EE9AB0.c)

Step K0-camera, unit `k0_camera_a` (worker w2), wave 4b. Plan `g3/dynamic.md`. 13 of the plan's 17 level-0 functions are
ported (14 entries: `func_80110280` is dropped by the plan). Specification
`verification/specs/bt_game_core/subsystems/camera/dynamic.toml`, adapter `subsystems_camera_dynamic` (helper module
`subsystems_camera_dynamic_world`: no specification, no registry entry).

### Per function

| Original | Rust | Cases | Notes |
|---|---|---|---|
| `func_801106A0`, `20`, `70`, `90`, `F0`, `40`, `98` (`func_80110...`) | `DynamicCamera::mode`, `set_active`, `set_position`, `set_rotation`, `position`, `player`, `owner` | 300 to 306 | 0 mismatches |
| `func_801106A8` | `switch_mode` | 306 | hooks as callbacks of the table block, logged with the camera's mode (order of the store); V6 panic tested apart |
| `func_801107B0` | `player_position` | 300 | stub `func_800F5A00` writes through the caller's out-pointer |
| `func_80110BF0`, `func_80110C2C` | `enter_first_person`, `leave_first_person` | 300; 4 x 300 (leaf state 0, 3, 1, random) | stubs `_ncba1p_entrypoint_5/6/7/10/13` |
| `func_801113B8`, `func_80111590`, `func_80111DB0` | `Spring::clear_vectors`, `set_limits`, `approach_by_profile` | 300; 4396; 3 x 302 (wide, within 1, within 0.02) | B-10 differs for the last (below) |

No real mismatch was found.

### Not ported

- `func_80110280`: dropped by the plan (component pointers; the adapter's layout). Nothing to port.
- `func_80110B68` (`set_player_control`, F12): needs `PlayerWorld::set_appearance_camera_switch(slot, on: bool)`
  (`func_80093700` of the player's record `func_800F53D0`). `slot_in_use` and `interrupt_player` are on main.
- `func_801112B0` (`player_back_yaw`, F21): needs `PlayerWorld::appearance_heading(slot) -> Option<f32>`
  (`func_80092BC4` non-zero test, `func_80092BD0` heading, through `func_800F53D0`); `yaw_of` (`func_800F5F24`) is on main.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| T1 `DynamicMode::row` | added to `dynamic.rs` (K0-D had not declared it) | `switch_mode` needs it (V6) | plan T1 |

### C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_801106A8`, `func_80110C2C`, `func_80110BF0` | plan unclear | `switch_mode` reads the exit row before the enter row (the second row check is after the exit hook); `leave_first_person` tests the byte +0x72 (`frozen`) and the leaf writes the pose through pointers into the header |
| `func_80111DB0` | plan unclear | profile order: accel +0x80, decel +0x84, maximum +0x7C |

### Findings

- **[G, latent]** `switch_mode` with a mode outside 0 to 26 reads beside the table `D_801247A0`: the port panics "dynamic camera mode out of range" (V6, glitch candidate; the old mode's row before the exit hook, the new one's after it). Row in the DEVIATIONS fragment. Tested by `a_mode_outside_the_table_panics` (the oracle cannot compare it).
- **[D]** `func_801107B0` is K&R: its caller's out-pointer reaches `func_800F5A00` in `$a1`; `func_80110C2C` calls `_ncba1p_entrypoint_10` without argument, `$a0` (the dynamic camera) passes through (plan Q-4b3-12, confirmed by the log of the stub).
- **[E]** `func_80110720` takes an `unsigned int` and keeps a byte; the port takes the byte (plan O1); the spec passes a byte.
- **[Q, B-10]** `Spring::approach_by_profile`: with the values on 67 of 1,635 cases of its three entries differ (56 with a B-10 value in the target, 59 in the position, 18 in the speed), all explained by them; unreachable (world coordinates; the approach stops at 0.01). DEVIATIONS section 5 row in the fragment.
- **[A]** The mode table is a state block of callbacks in the oracle; the port never reads the table (R-hook).

### Glitch candidates and narrowed domains

V6 above, message "dynamic camera mode out of range". No narrowing.

### Deferred entries closed

None.

### Mutation check

See the components report and the final answer.

### Decisions a reviewer should check

- The adapter's world macro `camera_world_stubs_but_the_ones_the_dynamic_adapter_answers` is a generated copy of K0-D's `k0d_camera_world_stubs` minus six methods; it must follow that macro when `CameraWorld` grows.
- Camera lookup helpers `dynamic_of`/`dynamic_of_mut` are private to `dynamic.rs`.
