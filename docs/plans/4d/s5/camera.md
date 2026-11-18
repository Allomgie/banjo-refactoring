# Plan: `player::states::first_person::camera` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

Group S5, unit 3 of 6. Progress note, group decisions and group questions:
`first_person.md`. Declarations: `workers/p4d/s5/src/first_person/camera.rs`.

## 1. Summary

The first person's glue to the camera: the head's pose from the player
(eye height of the view data, yaw + 180), the look view of the player
camera (4b-3: open, close, clip range, near plane), the field of view
(a target and a current value stepped by half the gap, at least 0.5), and
L1's first-person mode (begin the view, the smooth byte, the head's
position and angles, its state). 15 functions, 198 lines of C. R-hook
free functions `(world, player)`.

## 2. Contract (ids C) [fixed]

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_808015C0` | r view data (eye height), the player's position and yaw | `Player::position`, `player_own_yaw` | none | – | none | – | O6: the two out-vectors returned | – |
| C2 | `_1640`, `_1668`, `_16A0`, `_175C` | rw `fov`, `fov_target` | `player_pane`, bt_render `fov`, `set_fov`, `sign_or_zero`, `abs_f32` | none | – | none | – | `_175C` calls `player_pane` without an argument: `$a0` still the player [D] | – |
| C3 | `bsfirstp_entrypoint_2` (E2: `camera::player_camera`, S5) | r view data word 0, word 1 | `dynamic_camera_of`, `set_limits`, `set_frozen(1)`, C1, `CameraWorld::set_first_person_position`, `_angles`, `first_person_by_interrupt`, `begin_first_person_view`, `set_first_person_byte_50(0)`, `set_near_once`, C2 | none | the near plane: word 0 passed in `$a1` as the float's bits (o32: first argument an integer) [D] | none | – | – | – |
| C4 | `_187C`, `_18E0` | r the look view | `look_view`, `open_look_view`, `set_clip_range` (code literals as float bits), C2, `set_frozen(0)`, `set_near_override(0)`, `close_look_view` | none | – | none | – | – | – |
| C5 | `_1928`, `_19B0`, `_19EC`, `_1A34`, `_1A5C`, `_1A98` | r `pitch` | C1, C3, C4, `set_near_once`, `camera_is_dynamic`, `set_first_person_by_interrupt(1)`, `first_person_state == 2` | none | – | none | – | – | – |
| C6 | `_9250` (the dying states) | r the arms' animation | `controller`, `animation_timer`, `animation_id`, the asset cache, `bone_transform(…, 3)`, the head setters | none | – | none | – | – | – |

## 3. State

Memory fields read or written: `fov_target`, `fov`, `pitch` (T5 of
`first_person.md`). No scratch.

## 4. Types

None of its own. `CameraRef` and L1's `FirstPersonState` (T14 of
`l1/first_person.md`) through `CameraWorld` (interface F3).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `func_808015C0_bsfirstp` | `view_from_player -> (Vec3, Vec3)` | ported, O6 | C1 | preferred |
| F2 | `func_80801640_bsfirstp` | `current_fov` | ported | C2 | preferred |
| F3 | `func_80801668_bsfirstp` | `set_fov_target` | ported | C2 | preferred |
| F4 | `func_808016A0_bsfirstp` | `step_fov` | ported | C2 | preferred |
| F5 | `func_8080175C_bsfirstp` | `snap_fov` | ported | C2 | preferred |
| F6 | `bsfirstp_entrypoint_2` | `apply_first_person_camera` | ported (interface method) | C3 | fixed |
| F7 | `func_8080187C_bsfirstp` | `open_look` | ported | C4 | preferred |
| F8 | `func_808018E0_bsfirstp` | `close_look` | ported | C4 | preferred |
| F9 | `func_80801928_bsfirstp` | `update_camera` | ported | C5 | preferred |
| F10 | `func_808019B0_bsfirstp` | `refresh_near` | ported | C5 | preferred |
| F11 | `func_808019EC_bsfirstp` | `reapply_camera` (code 0x99) | ported | C5 | preferred |
| F12 | `func_80801A34_bsfirstp` | `open_and_apply` | ported | C5 | preferred |
| F13 | `func_80801A5C_bsfirstp` | `force_look` (code 0x73) | ported | C5 | preferred |
| F14 | `func_80801A98_bsfirstp` | `view_reached_head -> bool` | ported | C5 | preferred |
| F15 | `func_80809250_bsfirstp` | `apply_death_camera` | ported | C6 | preferred |

15 originals: 15 planned; merged 0, split 0, deferred 0, dropped 0.

## 6. The cut

One file `camera.rs`. No function over 80 lines.

## 7. Idioms

The camera calls go through the interface's `CameraWorld` methods with
`dynamic_camera_of(player)` (L1 F68, F70, F72, F73, F76 by their
interface names); L1's `require` panics on `None` (V15). `player_pane`,
`player_camera`, `look_view` are 4b-3's free functions (`CameraState`).

## 8. Names (ids N)

N1 the look view (4b-3's term); N2 the head's pose (L1's).

## 9. For the specification and the adapter

The FOV step (C2) and F1 are pure enough for level-1 tests through a
world double. The [D] items: C2's argumentless `player_pane`, C3's word.

## 10. Considered and rejected

- A `FovBlend` struct apart from the memory: the two floats sit inside
  the 0x2A8 block (O3 forbids a second owner).
- Writing L1's component directly: R-field (L1 §1).

## 11. Open questions

None of its own (group questions in `first_person.md`). E2 (C3) reads the memory
through `set_fov_target` and is not shown to run inside the session: a glitch
candidate (Q-4dS5-7, P2-80: the family-view panic with a DEVIATIONS row,
`first_person.md` §3 and §9).

## 12. Checks

- [x] Every original planned once, with its alias (script check, group).
- [x] Contract columns filled; "none" where checked.
- [x] No body, formula, quoted C or initialised data.
- [x] Declarations compile (`cargo check`).
- [ ] Not checked: the assembly for the two [D] items (porter, `oracle_build/us`).
