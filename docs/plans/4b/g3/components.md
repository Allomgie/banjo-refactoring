# Plan 4b-3 / `components`: seven components of the dynamic camera

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
is §0 of [`views.md`](views.md).

## 1. Summary

Seven of the dynamic camera's 25 components, each a TU part of its own:
the target (12: where the camera looks, by mode, with the flat approach
and the height's spring), the roll (19: the lean from the player's
angle), the yaw (24: requests with priority and the limit), the C-button
turn (2: the held frames per direction), the distance (5: near, far,
height and the frame's range), the pitch (15: the band, the slope's limit,
requests) and the sway (1: the reference yaw and the sway applied to the
rotation). Three TU parts are partial (`1EEC090` 9 of 11, `1EEEF00` 16 of
17, `1EEF790` 9 of 12): the rest belong to other modules. 71 functions, 750 lines of C.

**Tally.** 71 C functions: 64 planned into 58 declarations (6 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 7 dropped (`func_80112160`, `func_801125B0`, `func_801127A0`, `func_80114D90`, `func_80115350`, `func_80115610`, `func_80115EA0`).

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_80112160` (1EEBA50, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80112168` (1EEBA50, 12 lines) | `target_sphere` (F1) | in: `target_sphere`, `target_shared`, `target_raised`, `target_held` … | — | `player`, `func_800F5BC4`, `func_800F5A00`, `func_800EF04C` | the calls out (C3) | — | — | — | O6: radius and centre returned | — |
| `func_801121B8` (1EEBA50, 4 lines) | `target_sphere` (F1) | in: `update_target`, `set_target_mode` | — | `target_sphere` | — | — | — | — | — | — |
| `func_801121D8` (1EEBA50, 7 lines) | `target_at_position` (F2) | in: `update_target` | — | `player`, `func_800F5A00` | the calls out (C3) | — | — | — | — | — |
| `func_80112204` (1EEBA50, 11 lines) | `target_shared` (F2) | in: `update_target` | — | `target_sphere`, `func_800F5470`, `player` | the calls out (C3) | — | — | — | — | — |
| `func_80112250` (1EEBA50, 19 lines) | `target_raised` (F2) | in: `update_target` | — | `player`, `target_sphere`, `position`, `func_800EEAD4`, `func_800EFA4C`, `func_800F51F0`, `func_800F10B4`, `func_80013728`, `func_800F5AE0`, `func_800EF368`, `func_800EF04C` | the calls out (C3) | — | — | — | — | — |
| `func_80112354` (1EEBA50, 6 lines) | `target_held` (F2) | in: `update_target` | — | `target_sphere` | — | — | — | — | — | — |
| `func_80112398` (1EEBA50, 6 lines) | `reset_target` (F4) | in: `create_dynamic_camera`, `reset_from_camera` | — | `set_target_mode`, `func_800EFD24` | the calls out (C3) | — | — | — | D: no return value | — |
| `func_801123D4` (1EEBA50, 27 lines) | `update_target` (F3) | in: `update_dynamic_camera` | — | `target_sphere`, `target_at_position`, `target_raised`, `target_shared`, `target_held`, `updating_now`, `owner`, `func_800EE7F8`, `approach_flat_and_height` | the calls out (C3) | — | — | target mode 0 or ≥ 7 reads an undefined local: panic V7 (glitch candidate) | — | — |
| `func_801124D0` (1EEBA50, 8 lines) | `set_target_mode` (F5) | subsystems::camera::modes::spline 2; actors::player::states::ledge_hang 1; subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; +16 modules; in: `reset_target` | — | `target_sphere` | — | — | — | O5: any `i32` from the leaves (Q-4b3-6) | — | — |
| `func_80112518` (1EEBA50, 4 lines) | `mode` (F6) | subsystems::camera::modes::spline 1 | — | — | — | — | — | — | — | — |
| `func_80112524` (1EEBA50, 4 lines) | `focus` (F6) | subsystems::camera::modes::climb 2; subsystems::camera::modes::death 2; subsystems::camera::modes::jiggy_jig 2; subsystems::camera::modes::ledge 2; +16 modules; in: `look_at_focus`, `rotation_from_focus_to`, `report_distance`, `focus` | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_80112550` (1EEBA50, 4 lines) | `target_sphere` (F1) | subsystems::camera::modes::bee 1; subsystems::camera::modes::fly 1; subsystems::camera::modes::glide 1; subsystems::camera::modes::string 1; in: `distance_to_player`, `turn_by`, `spring_towards`, `target_sphere` … | — | `target_sphere` | — | — | — | — | — | — |
| `func_80112570` (1EEBA50, 5 lines) | `set_extra` (F6) | subsystems::camera::modes::dolly 1; subsystems::camera::modes::fixed_position 1 | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_801125B0` (1EEBEA0, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_801125B8` (1EEBEA0, 7 lines) | `reset` (F7) | in: `create_dynamic_camera` | — | — | — | — | — | — | — | — |
| `func_801125D8` (1EEBEA0, 7 lines) | `set_factor` (F7) | in: `set_roll_factor` | — | — | — | — | — | — | — | — |
| `func_801125E8` (1EEBEA0, 4 lines) | `roll` (F7) | subsystems::camera::modes::pivot 1 | — | — | — | — | — | — | — | — |
| `func_801125F4` (1EEBEA0, 11 lines) | `player_rolls` (F8) | in: `update_roll` | — | `func_800F53D0`, `func_8009D2E4`, `func_8009BAF4` | the calls out (C3) | — | — | — | D: the player passes through | — |
| `func_80112648` (1EEBEA0, 29 lines) | `update_roll` (F9) | in: `update_dynamic_camera` | — | `player`, `func_80013728`, `func_800F5CC0`, `func_800F5CEC`, `func_800F5D70`, `func_800EEFFC`, `func_800F5B0C`, `player_rolls` | the calls out (C3) | — | — | — | — | — |
| `func_80112788` (1EEBEA0, 4 lines) | `factor` (F7) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_801127A0` (1EEC090, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_801127A8` (1EEC090, 4 lines) | `target_sphere` (F1) | in: `update_yaw`, `start_yaw` | — | `target_sphere` | — | — | — | — | — | — |
| `func_80112A84` (1EEC090, 42 lines) | `update_yaw` (F10) | in: `update_dynamic_camera` | — | `func_800D8FF8`, `target_sphere`, `position`, `func_800EFB24`, `func_800F1A88`, `func_801127C8`, `set_override`, `func_801128D4`, `set_limit` | the calls out (C3) | — | — | — | — | — |
| `func_80112C3C` (1EEC090, 18 lines) | `clamp` (F13) | subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::jiggy_jig 1; subsystems::camera::modes::ledge 1; +9 modules | — | `func_800F1738`, `func_800F1DCC` | the calls out (C3) | — | — | — | — | — |
| `func_80112D08` (1EEC090, 6 lines) | `set_limit` (F13) | subsystems::camera::modes::climb 1; subsystems::camera::modes::ledge 1; subsystems::camera::modes::spiral 1; subsystems::camera::modes::suck 1; +1 modules; in: `update_yaw` | — | — | — | — | — | — | — | — |
| `func_80112D2C` (1EEC090, 12 lines) | `start_yaw` (F11) | in: `request_yaw` | — | `position`, `target_sphere`, `func_800EFB24`, `func_800F1EA4` | the calls out (C3) | — | — | — | — | — |
| `func_80112D90` (1EEC090, 14 lines) | `request_yaw` (F12) | in: `request_yaw`, `turn_by`, `avoid_walls` | — | `start_yaw`, `func_800F1DCC` | the calls out (C3) | — | — | kinds and priorities are literals of the callers | — | — |
| `func_80112E50` (1EEC090, 9 lines) | `nudge` (F13) | in: `avoid_walls`, `update_c_button` | — | — | — | — | — | — | — | — |
| `func_80112E84` (1EEC090, 4 lines) | `request_kind` (F13) | in: `turn_by` | — | — | — | — | — | — | — | — |
| `func_80114D90` (1EEE680, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80114D98` (1EEE680, 12 lines) | `press` (F14) | in: `c_button_turn` | — | — | — | — | — | — | D: K&R, the action of `c_button_turn` | — |
| `func_80114DD8` (1EEE680, 28 lines) | `update_c_button` (F15) | in: `update_dynamic_camera` | — | `nudge` | — | — | — | — | D: the angles passed as float words | — |
| `func_80115350` (1EEEC40, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80115358` (1EEEC40, 10 lines) | `clamp` (F16) | subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::jiggy_jig 1; subsystems::camera::modes::ledge 1; +9 modules | — | — | — | — | — | — | — | — |
| `func_8011539C` (1EEEC40, 14 lines) | `set` (F17) | in: `set_distances` | — | `set_range` | — | — | — | — | — | — |
| `func_80115428` (1EEEC40, 5 lines) | `set_range` (F17) | in: `set` | — | — | — | — | — | — | — | — |
| `func_80115444` (1EEEC40, 5 lines) | `current_range` (F17) | subsystems::camera::modes::string 2; subsystems::camera::modes::bee 1; subsystems::camera::modes::fly 1; subsystems::camera::modes::glide 1 | — | — | — | — | — | — | O6: returned | — |
| `func_80115460` (1EEEC40, 4 lines) | `height` (F17) | subsystems::camera::modes::fixed_position 1; in: `distance_height` | — | — | — | — | — | — | — | — |
| `func_8011546C` (1EEEC40, 4 lines) | `near` (F17) | in: `distance_near` | — | — | — | — | — | — | — | — |
| `func_80115478` (1EEEC40, 4 lines) | `far` (F17) | in: `distance_far` | — | — | — | — | — | — | — | — |
| `func_80115484` (1EEEC40, 4 lines) | `focus` (F6) | in: `update_distance` | — | `focus` | — | — | — | — | — | — |
| `func_801154A4` (1EEEC40, 22 lines) | `update_distance` (F18) | in: `update_dynamic_camera` | — | `focus`, `position`, `func_800EFB24`, `func_800EEF94` | the calls out (C3) | — | — | — | — | — |
| `func_80115564` (1EEEC40, 14 lines) | `reset_current` (F17) | in: `apply_zoom` | — | — | — | — | — | — | — | — |
| `func_80115580` (1EEEC40, 11 lines) | `is_too_far` (F17) | subsystems::camera::modes::climb 1; subsystems::camera::modes::ledge 1; subsystems::camera::modes::pan 1; subsystems::camera::modes::pivot 1; +4 modules | — | `position`, `func_800EEB40` | the calls out (C3) | — | — | — | — | — |
| `func_801155E8` (1EEEC40, 7 lines) | `far_limit` (F17) | subsystems::camera::modes::swim 1 | — | — | — | — | — | — | — | — |
| `func_80115610` (1EEEF00, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80115618` (1EEEF00, 38 lines) | `limit_by_slope` (F19) | in: `clamp_pitch` | — | `player`, `func_800F6C5C`, `func_800F5680`, `player_position`, `position`, `func_800EF3DC`, `func_800EF2A0`, `func_80013A7C`, `func_800EEAA4`, `func_800F1DCC`, `func_80013728` | the calls out (C3) | — | — | — | — | — |
| `func_80115750` (1EEEF00, 17 lines) | `clamp_pitch` (F20) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::fly 1; +12 modules | — | `limit_by_slope`, `func_800F1DCC` | the calls out (C3) | — | — | — | — | — |
| `func_80115828` (1EEEF00, 7 lines) | `set_limits` (F24) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::fly 1; +3 modules; in: `update_pitch` | — | — | — | — | — | — | — | — |
| `func_80115858` (1EEEF00, 4 lines) | `set_band_mode` (F24) | subsystems::camera::modes::submarine 2; subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; +12 modules | — | — | — | — | — | — | — | — |
| `func_80115864` (1EEEF00, 4 lines) | `set_slope_suppressed` (F24) | in: `set_slope_suppressed` | — | — | — | the caller's word as a byte | — | — | — | — |
| `func_80115870` (1EEEF00, 9 lines) | `set_slope_offset` (F24) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::fly 1; +12 modules | — | — | — | — | — | — | — | — |
| `func_801158B0` (1EEEF00, 9 lines) | `set_band` (F24) | in: `set_band_from` | — | — | — | — | — | — | — | — |
| `func_801158CC` (1EEEF00, 4 lines) | `target_sphere` (F1) | in: `update_pitch`, `start_pitch` | — | `target_sphere` | — | — | — | — | — | — |
| `func_80115A9C` (1EEEF00, 33 lines) | `update_pitch` (F21) | in: `update_dynamic_camera` | — | `set_limits`, `func_800D8FF8`, `target_sphere`, `position`, `func_800EFB24`, `func_800F1A88`, `func_801158EC`, `set_override` | the calls out (C3) | — | — | — | — | — |
| `func_80115C40` (1EEEF00, 18 lines) | `raise_min` (F24) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_80115CA4` (1EEEF00, 16 lines) | `lower_max` (F24) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_80115D08` (1EEEF00, 15 lines) | `set_band_from` (F24) | in: `set_distances` | — | `func_80013B7C`, `set_band`, `func_800136E4` | the calls out (C3) | — | — | — | D: the second parameter unread | — |
| `func_80115D88` (1EEEF00, 12 lines) | `start_pitch` (F22) | in: `request_pitch` | — | `position`, `target_sphere`, `func_800EFB24`, `func_800F1884` | the calls out (C3) | — | — | — | D: no return value | — |
| `func_80115DEC` (1EEEF00, 10 lines) | `request_pitch` (F23) | in: `request_pitch` | — | `start_pitch`, `func_800F1DCC` | the calls out (C3) | — | — | — | — | — |
| `func_80115E88` (1EEEF00, 4 lines) | `high` (F24) | in: `c_button_turn` | — | — | — | — | — | — | — | — |
| `func_80115EA0` (1EEF790, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80115FB0` (1EEF790, 16 lines) | `reset` (F25) | in: `create_dynamic_camera` | — | `func_80115F98` | the calls out (C3) | — | — | — | — | — |
| `func_80116024` (1EEF790, 5 lines) | `apply_sway` (F27) | in: `update_dynamic_camera` | — | `apply_sway` | — | — | — | — | merged with `func_80116218` (D: K&R, the rotation passes through) | — |
| `func_80116050` (1EEF790, 6 lines) | `set_amount` (F25) | in: `set_sway_amount` | — | — | — | — | — | — | — | — |
| `func_8011607C` (1EEF790, 4 lines) | `set_enabled` (F25) | subsystems::camera::modes::target 2; subsystems::camera::modes::bee 1; subsystems::camera::modes::first_person 1; subsystems::camera::modes::fly 1; +2 modules; in: `update_dynamic_camera` | — | — | — | — | — | — | — | — |
| `func_80116088` (1EEF790, 10 lines) | `set_sway_reference` (F26) | actors::bosses::hag1 1; actors::bosses::klungo 1; actors::bosses::old_king_coal 1; actors::bosses::weldar 1; +1 modules | — | `player_position`, `func_800F1E6C` | the calls out (C3) | — | — | — | — | — |
| `func_801160DC` (1EEF790, 17 lines) | `set_override` (F25) | actors::player::states::rest 2; in: `update_yaw`, `update_pitch` | — | — | — | — | — | — | — | — |
| `func_80116218` (1EEF790, 28 lines) | `apply_sway` (F27) | in: `apply_sway` | — | `func_800F5F50`, `player`, `func_800136E4`, `func_80115EA8`, `func_800137AC`, `func_800137C4`, `func_80116120` | the calls out (C3) | — | — | — | — | — |
| `func_801163A0` (1EEF790, 4 lines) | `set_scale` (F25) | subsystems::camera::modes::first_person 4 | — | — | — | — | — | — | — | — |

## 3. State

Each component is a field of `DynamicCamera` (unit `dynamic`, T4); no
state of its own beyond it. Every byte a component's functions touch is
named; the bytes the core never reads are `unknown_` (Q-4b3-10).

## 4. Types

- T1 `TargetMode(i32)` [O2 newtype: 0 to 6 named, stored by
  `set_target_mode` whose callers are the leaves and the reset, Q-4b3-6];
  T2 `Target`.
- T3 `Roll`.
- T4 `YawLimit(i32)` [O2 newtype: 0 to 5]; T5 `Yaw`.
- T6 `CButtonTurn`.
- T7 `Distance`.
- T8 `PitchBand(i32)` [O2 newtype]; T9 `Pitch`.
- T10 `Sway`.

## 5. Functions

F1 to F27. A function that reads only its component (and the header) is a
method; one that asks the player, the clock or another component takes
the world and the camera (C1).

**O6/O7 exceptions of the unit.**
- O6: `target_sphere` (F1) returns the radius with the centre (the
  original writes the centre through a pointer and returns the radius);
  `Distance::current_range` (F17) returns the pair. No exception.
- O7: none. `update_target` hands the target's two speeds to
  `dynamic::approach_flat_and_height` as `&mut` borrows of the target
  field beside a shared borrow of the spring field (disjoint fields, the
  original's pointers into the block; the store order is kept).
- V7: `update_target` with a mode that has no point reads an
  uninitialised local in the original; the port panics ("target mode
  without a point", glitch candidate).

## 6. The cut

The seven components share one pattern (a struct, a reset, stores, a
frame function) and are read only by the dynamic camera's frame and the
leaves. The collision (component 10) is its own unit (460 lines); the
spring (13) stays with `dynamic`. The size functions `func_80112160`,
`func_801125B0`, `func_801127A0`, `func_80114D90`, `func_80115350`,
`func_80115610`, `func_80115EA0` are dropped (the adapter's layout).

## 7. Idioms

- The target's sphere: `func_80112168`, `func_801121B8`, `func_80112550`
  (no return statement, the radius stays in `$f0` [D]), `func_801127A8`
  and `func_801158CC` are one function (merged, PORTING_GUIDE §6.7).
- The target points of the modes stay one function each (C9).
- `func_80115484` (in the distance's TU part, called only by
  `func_801154A4`) reads the target's focus: merged into `Target::focus`.
- `apply_sway` merges `func_80116024` and `func_80116218` (the second is
  the first's tail, called only by it).
- `CButtonTurn::press` [D: K&R, the dynamic camera passes through].

## 8. Names

`Target`, `TargetMode::{RESET, PLAYER, SHARED, RAISED, POSITION,
PLAYER_ALSO, HELD}`, `Roll`, `Yaw`, `YawLimit`,
`CButtonTurn`, `Distance`, `Pitch`, `PitchBand`, `Sway`; `target_sphere`,
`target_at_position`, `target_shared`, `target_raised`, `target_held`,
`update_target`, `player_rolls`, `request_yaw`, `limit_by_slope`,
`clamp_pitch`, `apply_sway`.

## 9. For the specification and the adapter

- The adapter maps each component's pointer (the dynamic camera's
  +0x00 to +0x60) to the field.
- Snapshot kind: `snapshot` (the component's bytes).

## 10. Considered and rejected

- One file per component with its own world trait: rejected, they share
  `PlayerWorld` and `ClockWorld` and the camera lookup.
- Enums for `TargetMode`, `YawLimit`, `PitchBand`: rejected, the leaves
  write their callers' words (O5, Q-4b3-6).

## 11. Open questions

Of §0.7: Q-4b3-6 (target mode, yaw limit), Q-4b3-10 (the target's and the
sway's untouched bytes).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Oracle build: `func_80116088`'s stack use is in bounds.
- Not checked: the leaves' reads of the `unknown_` bytes (4d).

## Declarations (`src/components.rs`)

```rust
//! `subsystems::camera`, unit `components` (plan `components.md`): seven of
//! the dynamic camera's components: the target (`core2/1EEBA50.c`), the
//! roll (`1EEBEA0.c`), the yaw (`1EEC090.c`), the C-button turn
//! (`1EEE680.c`), the distance (`1EEEC40.c`), the pitch (`1EEEF00.c`), the
//! sway (`1EEF790.c`). The collision (component 10) is unit `collision`,
//! the spring (13) is in `dynamic`. Port files:
//! `subsystems/camera/components/{target,roll,yaw,c_button,distance,pitch,sway}.rs`.
//!
//! Every component's size function (`func_80112160`, `func_801125B0`,
//! `func_801127A0`, `func_80114D90`, `func_80115350`, `func_80115610`,
//! `func_80115EA0`) is dropped: the size table is the adapter's layout
//! (`dynamic` T4). A component function that reads only its component and
//! the header is a method; one that asks the player or the clock takes the
//! world and the camera (C1).

use crate::camera::{CameraRef, CameraState};
use crate::dynamic::DynamicCamera;
use crate::standins::*;
use bt_core::math::vec3::Vec3;

// =================================================================== target (component 12, 0x34 bytes)

/// T1 [fixed]. How the target is found (`s32` at +0x00) [O2: a newtype;
/// stored by `set_mode`, whose callers are the leaves (4d) and the reset].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TargetMode(pub i32);

impl TargetMode {
    pub const RESET: Self = Self(0);
    /// 1 and 5: the player's target sphere.
    pub const PLAYER: Self = Self(1);
    /// 2: the sphere with the other player's flat position.
    pub const SHARED: Self = Self(2);
    /// 3: the sphere raised by a pitch- and distance-dependent offset.
    pub const RAISED: Self = Self(3);
    /// 4: the player's position.
    pub const POSITION: Self = Self(4);
    pub const PLAYER_ALSO: Self = Self(5);
    /// 6: the sphere with the flat position stored at the switch.
    pub const HELD: Self = Self(6);
}

/// T2 [fixed]. Component 12, the target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Target {
    /// +0x00.
    pub mode: TargetMode,
    /// +0x04: the focus the camera looks at.
    pub focus: Vec3,
    /// +0x10, +0x14: the flat speed and the height's velocity of the focus's
    /// approach.
    pub speed: f32,
    pub height_velocity: f32,
    /// +0x18, +0x24: stored by `set_extra` (callers: the leaves); no reader
    /// in the core (Q-4b3-10).
    pub unknown_18: Vec3,
    pub unknown_24: f32,
    /// +0x28: the held point (mode 6).
    pub held: Vec3,
}

/// F1 [fixed]. The player's target sphere: the radius (returned) and the
/// centre (the player's sphere offset plus position) [O6: the centre is
/// returned with the radius]. `func_801121B8` and `func_80112550` are the
/// same call [D: `func_80112550` has no return statement; the radius stays
/// in `$f0`; merged]; `func_801127A8` and `func_801158CC` pass on to it and
/// drop the radius.
#[doc(alias = "func_80112168")]
#[doc(alias = "func_801121B8")]
#[doc(alias = "func_80112550")]
#[doc(alias = "func_801127A8")]
#[doc(alias = "func_801158CC")]
pub fn target_sphere<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> (f32, Vec3) { todo!() }

/// F2 [fixed]. The target points of the modes 4, 2, 3, 6 (C9: one function
/// each, as the original).
#[doc(alias = "func_801121D8")]
pub fn target_at_position<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }
#[doc(alias = "func_80112204")]
pub fn target_shared<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }
#[doc(alias = "func_80112250")]
pub fn target_raised<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }
#[doc(alias = "func_80112354")]
pub fn target_held<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 { todo!() }

/// F3 [fixed]. A frame of the target: the mode's point (no case for 0 and
/// other values: the point is the uninitialised local; panic "target
/// mode without a point", DEVIATIONS row V7, glitch candidate); while the
/// camera updates now the focus is the point, else the flat approach and the
/// height's spring (`dynamic::approach_flat_and_height`).
#[doc(alias = "func_801123D4")]
pub fn update_target<W: CameraState + PlayerWorld + ClockWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F4 [fixed]. The target's reset: mode 0, then `set_target_mode(PLAYER)`,
/// the focus cleared [D: no return value].
#[doc(alias = "func_80112398")]
pub fn reset_target<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F5 [fixed]. Sets the mode; mode 6 first stores the sphere's centre as the
/// held point. [O5: any `i32`; callers the leaves and the reset, Q-4b3-6.]
#[doc(alias = "func_801124D0")]
pub fn set_target_mode<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, mode: TargetMode) { todo!() }

impl Target {
    /// F6 [fixed]. The mode; the focus; the two stores of `set_extra`.
    #[doc(alias = "func_80112518")]
    pub fn mode(&self) -> TargetMode { todo!() }
    #[doc(alias = "func_80112524")]
    #[doc(alias = "func_80115484")]
    pub fn focus(&self) -> Vec3 { todo!() }
    #[doc(alias = "func_80112570")]
    pub fn set_extra(&mut self, point: &Vec3, value: f32) { todo!() }
}

// =================================================================== roll (component 19, 0x10 bytes)

/// T3 [fixed]. Component 19, the roll.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Roll {
    /// +0x0: the player's lean, folded into -90 to 90.
    pub lean: f32,
    /// +0x4: the player's speed factor, 0 when standing.
    pub speed: f32,
    /// +0x8: the factor (`set_factor`).
    pub factor: f32,
    /// +0xC: the roll.
    pub roll: f32,
}

impl Roll {
    /// F7 [fixed]. Cleared (+0, +4, +8; the roll stays).
    #[doc(alias = "func_801125B8")]
    pub fn reset(&mut self) { todo!() }
    #[doc(alias = "func_801125D8")]
    pub fn set_factor(&mut self, factor: f32) { todo!() }
    #[doc(alias = "func_801125E8")]
    pub fn roll(&self) -> f32 { todo!() }
    #[doc(alias = "func_80112788")]
    pub fn factor(&self) -> f32 { todo!() }
}

/// F8 [fixed]. Whether the player is in the one state of two kinds the
/// roll needs [D: declared without parameters; the caller's player passes
/// through to the record's lookup].
#[doc(alias = "func_801125F4")]
pub fn player_rolls<W: PlayerWorld>(world: &mut W, player: PlayerSlot) -> bool { todo!() }

/// F9 [fixed]. A frame of the roll: the lean from the player's angle, the
/// speed (0 when the player stands, is airborne or does not roll), the roll.
#[doc(alias = "func_80112648")]
pub fn update_roll<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

// =================================================================== yaw (component 24, 0x24 bytes)

/// T4 [fixed]. The yaw's limit (`s32` at +0x08) [O2: values 0 to 5 written
/// by the yaw's update (0, 5) and by the leaves through `set_limit`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YawLimit(pub i32);

/// T5 [fixed]. Component 24, the yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Yaw {
    /// +0x00, +0x04, +0x08: the limit's two angles and its kind.
    pub limit_from: f32,
    pub limit_to: f32,
    pub limit: YawLimit,
    /// +0x0C: the request's kind (0 none, 1 by the profile, else by
    /// acceleration) [O2: the raw `s16`; `mode()` returns it].
    pub request: i16,
    /// +0x0E.
    pub priority: i16,
    /// +0x10 to +0x20.
    pub target_yaw: f32,
    pub yaw: f32,
    pub speed: f32,
    pub elapsed: f32,
    pub duration: f32,
}

/// F10 [fixed]. A frame of the yaw: with a request, the time, the direction
/// to the target sphere, the approach by the request's kind
/// (`approach_yaw_by_profile`, `approach_angle` in `bt_core::math`), the
/// sway's override 0, the request ended when arrived; the limit stored.
#[doc(alias = "func_80112A84")]
pub fn update_yaw<W: CameraState + PlayerWorld + ClockWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F11 [fixed]. Starts a request: the yaw from the direction to the target
/// sphere, speed 0.
#[doc(alias = "func_80112D2C")]
pub fn start_yaw<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F12 [fixed]. A request of at least the current priority: the start when
/// the kind changes, the target, the time (1.2 times the angle over the
/// rate). [O5: kinds and priorities are code literals of the callers.]
#[doc(alias = "func_80112D90")]
pub fn request_yaw<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, target_yaw: f32, rate: f32, kind: i16, priority: i16) { todo!() }

impl Yaw {
    /// F13 [fixed]. The yaw clamped by the limit (1, 2, 5 a range; 3, 4 one
    /// side).
    #[doc(alias = "func_80112C3C")]
    pub fn clamp(&self, yaw: f32) -> f32 { todo!() }
    #[doc(alias = "func_80112D08")]
    pub fn set_limit(&mut self, limit: YawLimit, from: f32, to: f32) { todo!() }
    /// A nudge of the target while a request of `priority` runs.
    #[doc(alias = "func_80112E50")]
    pub fn nudge(&mut self, offset: f32, priority: i16) { todo!() }
    #[doc(alias = "func_80112E84")]
    pub fn request_kind(&self) -> i16 { todo!() }
}

// =================================================================== C-button turn (component 2, 8 bytes)

/// T6 [fixed]. Component 2: per direction (left, right) the frames held and
/// whether it was pressed this frame [O1: the pressed halfwords are stored
/// 1 or copied; kept as `i16` with the counts].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CButtonTurn {
    pub held: [i16; 2],
    pub pressed: [i16; 2],
}

impl CButtonTurn {
    /// F14 [fixed]. A press of 0 or 1 (others nothing). [D: K&R, the
    /// direction is the caller's action.]
    #[doc(alias = "func_80114D98")]
    pub fn press(&mut self, direction: i32) { todo!() }
}

/// F15 [fixed]. A frame: a direction released after 5 frames or more nudges
/// the yaw by 5 degrees (left negative) at priority 2; the counts and flags
/// cleared as the original orders them. [D: the angles are passed as the
/// words of the floats; same register.]
#[doc(alias = "func_80114DD8")]
pub fn update_c_button(dynamic: &mut DynamicCamera) { todo!() }

// =================================================================== distance (component 5, 0x1C bytes)

/// T7 [fixed]. Component 5, the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Distance {
    /// +0x00 to +0x08: the near and far flat distance and the height.
    pub near: f32,
    pub far: f32,
    pub height: f32,
    /// +0x0C, +0x10: the range this frame.
    pub current_min: f32,
    pub current_max: f32,
    /// +0x14, +0x18: the range.
    pub min: f32,
    pub max: f32,
}

impl Distance {
    /// F16 [fixed]. The distance clamped to the frame's range.
    #[doc(alias = "func_80115358")]
    pub fn clamp(&self, distance: f32) -> f32 { todo!() }
    /// F17 [fixed]. The three values and the range from them.
    #[doc(alias = "func_8011539C")]
    pub fn set(&mut self, near: f32, far: f32, height: f32) { todo!() }
    #[doc(alias = "func_80115428")]
    pub fn set_range(&mut self, min: f32, max: f32) { todo!() }
    /// [O6: returned.]
    #[doc(alias = "func_80115444")]
    pub fn current_range(&self) -> (f32, f32) { todo!() }
    #[doc(alias = "func_80115460")]
    pub fn height(&self) -> f32 { todo!() }
    #[doc(alias = "func_8011546C")]
    pub fn near(&self) -> f32 { todo!() }
    #[doc(alias = "func_80115478")]
    pub fn far(&self) -> f32 { todo!() }
    #[doc(alias = "func_80115564")]
    pub fn reset_current(&mut self) { todo!() }
    /// Whether `point` is beyond 1.5 times the frame's maximum.
    #[doc(alias = "func_80115580")]
    pub fn is_too_far(&self, position: &Vec3, point: &Vec3) -> bool { todo!() }
    #[doc(alias = "func_801155E8")]
    pub fn far_limit(&self) -> f32 { todo!() }
}

/// F18 [fixed]. A frame of the distance: the minimum grows towards the
/// range's from the focus's distance; the maximum is the range's.
#[doc(alias = "func_801154A4")]
pub fn update_distance(dynamic: &mut DynamicCamera) { todo!() }

// =================================================================== pitch (component 15, 0x38 bytes)

/// T8 [fixed]. The pitch's band (`s32` at +0x0C) [O2: 1 the stored band,
/// 2 the wide band; others none; stored by the leaves through `set_band_mode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PitchBand(pub i32);

/// T9 [fixed]. Component 15, the pitch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pitch {
    /// +0x00, +0x04: the frame's minimum and maximum.
    pub min: f32,
    pub max: f32,
    /// +0x08: the slope's offset.
    pub slope_offset: f32,
    /// +0x0C.
    pub band: PitchBand,
    /// +0x10: the slope limit is on [O1: stored 0/1 by `set_slope_offset`].
    pub slope_on: bool,
    /// +0x11, +0x12 [O1].
    pub has_min: bool,
    pub has_max: bool,
    /// +0x14, +0x18: the band.
    pub low: f32,
    pub high: f32,
    /// +0x1C: suppresses the slope limit [O1: stored as the caller's word
    /// (`func_80115864` through `func_80110D08`), kept as the byte].
    pub slope_suppressed: u8,
    /// +0x1D: a request runs [O1].
    pub turning: bool,
    /// +0x20 to +0x30: the request.
    pub target: f32,
    pub current: f32,
    pub velocity: f32,
    pub elapsed: f32,
    pub duration: f32,
}

/// F19 [fixed]. The slope's limit: on ground steeper-free (normal's height
/// over a threshold), the minimum from the slope between the camera and the
/// player, the maximum raised to it.
#[doc(alias = "func_80115618")]
pub fn limit_by_slope<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, pitch: f32, offset: f32) { todo!() }

/// F20 [fixed]. The pitch clamped by the slope's limit and the band.
#[doc(alias = "func_80115750")]
pub fn clamp_pitch<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, pitch: f32) -> f32 { todo!() }

/// F21 [fixed]. A frame of the pitch: the band's limits; with a request the
/// time, the direction, the approach (`approach_angle`), the sway's override
/// 0, the end when reached.
#[doc(alias = "func_80115A9C")]
pub fn update_pitch<W: CameraState + PlayerWorld + ClockWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F22 [fixed]. Starts a request: the current pitch from the direction to
/// the target sphere, velocity 0 [D: no return value].
#[doc(alias = "func_80115D88")]
pub fn start_pitch<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F23 [fixed]. A request (the start unless one runs).
#[doc(alias = "func_80115DEC")]
pub fn request_pitch<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, target: f32, speed: f32) { todo!() }

impl Pitch {
    /// F24 [fixed]. The stores.
    #[doc(alias = "func_80115828")]
    pub fn set_limits(&mut self, min: f32, max: f32) { todo!() }
    #[doc(alias = "func_80115858")]
    pub fn set_band_mode(&mut self, band: PitchBand) { todo!() }
    #[doc(alias = "func_80115864")]
    pub fn set_slope_suppressed(&mut self, value: i32) { todo!() }
    #[doc(alias = "func_80115870")]
    pub fn set_slope_offset(&mut self, offset: f32) { todo!() }
    #[doc(alias = "func_801158B0")]
    pub fn set_band(&mut self, low: f32, high: f32) { todo!() }
    /// The minimum raised to `min` (bounded by the maximum).
    #[doc(alias = "func_80115C40")]
    pub fn raise_min(&mut self, min: f32) { todo!() }
    /// The maximum lowered to `max` (bounded by the minimum).
    #[doc(alias = "func_80115CA4")]
    pub fn lower_max(&mut self, max: f32) { todo!() }
    /// The band from the distance's angle and a range [D: the second
    /// parameter is not read; the caller passes the near distance].
    #[doc(alias = "func_80115D08")]
    pub fn set_band_from(&mut self, far: f32, height: f32, range: f32) { todo!() }
    #[doc(alias = "func_80115E88")]
    pub fn high(&self) -> f32 { todo!() }
}

// =================================================================== sway (component 1, 0x5C bytes)

/// T10 [fixed]. Component 1, the sway [L1: the bytes +0x00 to +0x27 that
/// this unit touches are named by their stores; O3: +0x04 is both the
/// second word of the vector the reset clears and the amount].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    /// +0x00: cleared by the reset; +0x04 is the amount (`set_amount`).
    pub unknown_00: [f32; 3],
    /// +0x0C, +0x10: copies of the override (`set_override`); no reader in
    /// the core (Q-4b3-10).
    pub unknown_0c: f32,
    pub unknown_10: u8,
    /// +0x14: cleared by the reset; +0x18 is half the amount.
    pub unknown_14: [f32; 3],
    /// +0x20, +0x24: the override's value and flag as stored first.
    pub unknown_20: f32,
    pub unknown_24: u8,
    /// +0x28, +0x2C: the reference yaw and whether it is set this frame.
    pub reference_yaw: f32,
    pub has_reference_yaw: bool,
    /// +0x2E [O1: stored as the caller's word, tested; kept].
    pub enabled: i16,
    /// +0x34, +0x3C: the offset and its velocity.
    pub offset: f32,
    pub offset_velocity: f32,
    /// +0x40: the target (the amount).
    pub target: f32,
    /// +0x44, +0x48: the override for one frame.
    pub override_target: f32,
    pub override_set: bool,
    /// +0x4C, +0x50: the flat speed and position of the sway.
    pub speed: f32,
    pub position: [f32; 2],
    /// +0x58.
    pub scale: f32,
}

impl Sway {
    /// F25 [fixed]. The reset, the stores.
    #[doc(alias = "func_80115FB0")]
    pub fn reset(&mut self) { todo!() }
    #[doc(alias = "func_80116050")]
    pub fn set_amount(&mut self, amount: f32) { todo!() }
    #[doc(alias = "func_8011607C")]
    pub fn set_enabled(&mut self, enabled: i32) { todo!() }
    #[doc(alias = "func_801160DC")]
    pub fn set_override(&mut self, value: f32) { todo!() }
    #[doc(alias = "func_801163A0")]
    pub fn set_scale(&mut self, scale: f32) { todo!() }
}

/// F26 [fixed]. The reference yaw from the player's position to `point`
/// (set when the direction has one).
#[doc(alias = "func_80116088")]
pub fn set_sway_reference<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef, point: &Vec3) { todo!() }

/// F27 [fixed]. The sway applied to `rotation`, then the reference cleared
/// (`func_80116024` [D: K&R, the rotation passes through]); the yaw relative
/// to the reference or the player's yaw, the offset's approach
/// (`approach_value_by_profile`), the flat approach
/// (`approach_point_by_profile`), the pitch and yaw changed, the override
/// cleared.
#[doc(alias = "func_80116024")]
#[doc(alias = "func_80116218")]
pub fn apply_sway<W: CameraState + PlayerWorld + ClockWorld>(world: &mut W, camera: CameraRef, rotation: &mut Vec3) { todo!() }
```
