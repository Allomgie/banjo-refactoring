# Plan: `actors::player::movement`, the physics and its modes (from `core2/baphysics.c` (41 functions), `core2/1E6E760.c`, `overlays/ba/move/goto.c`, `hover.c`, `ledge.c`, `spline.c`, `thrust.c`; decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1).

## 1. Summary

The player's physics block (+0xC8, 0xC4 bytes): the position the
physics works on, the velocity and the velocity it aims at, gravity and
terminal speed, the speed and yaw aimed at, a scale, and the storage of
five movement modes (walk to a point, hover, ledge, follow a path,
thrust). Each frame one of twenty integrators, chosen by the physics
mode, moves the work position, which is then written to the player's
position. The traction override (+0x74) replaces the ground's default
traction per medium.

Shape: the block with its mode storage as sub-structs (one per mode,
each in its own file of `movement::modes`), block methods for the
accessors (level 1), the integrators as world functions (they read the
stick, the floor, the traction defaults and the frame's time), the mode
change with the old mode's leave and the new mode's enter.

## 2. Contract (ids C…)

Stop points: C11's `1 / delta` gives infinity at a delta of 0 (no
stop), but the move times that infinity is inf·0 when the point did not
move: the console stops, the port yields NaN (category A note, a
DEVIATIONS row; the specification keeps the delta above 0, which every
frame has). C11's `length / speed` only with the speed not 0 (no stop);
C8's quotient (`BBB8`) only below the target speed (no stop). No float
conversion. C8's `sqrtf` of a sum of squares cannot stop. Wraps: none.
No random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_8009B590` (the lifecycle) | the block, the position | `Position::get`, `LifecycleWorld::size_factor`, by mode C2 to C8 (each mode's own calls); modes 16 and 17 first call 4d's first-person step (Q-4c4-14), `Position::set`, scale := 1 | the scale is multiplied by the size factor before the step, reset after it; modes 0, 4, 7 and any value outside 0 to 19: no step | each mode 0 to 19, one outside (20, -1) |
| C2 | `func_8009AE08` (the walk integrator; C1 modes 2, 3, 5, 6, 14, 16) | velocity, target velocity, step, work position | `Physics`'s own fields; `collision`'s `stable`, `floor_normal`; the slip amount (`CommonState::slip`, `func_800A3378`; Q-4c4-13, P4-10), `Player::on_hazard_floor`; C10 twice (once per scaled vector); bt_core `set_xz_direction`, `normalize_into`, `dot`, `remap_clamped`, `scale_assign`, `scale_into`, `subtract_assign`, `add_assign`, `zero_small_components`; the frame's delta three times | on stable ground the horizontal target is stretched by the slope: shrunk going up (half the dot; on a hazardous floor the slip amount blends that towards -1), grown going down; the difference of the traction-scaled target and velocity, times 30 delta, is added; gravity times delta; the terminal clamp; the step is the velocity times delta; components below 0.0001 are zeroed | dot exactly 0, negative, positive; vertical speed at the terminal one ±1 ulp |
| C3 | `func_8009B08C` (mode 9), `func_8009B170` (mode 1), `func_8009B1FC` (mode 17), `func_8009B3B8` (mode 8), `func_8009B414` (mode 16), `func_8009B450` (mode 11), `func_8009B27C` (mode 10) | as C2 | bt_core vector helpers; mode 10: the climb target's bottom, kind, facing, radius (`movement_ground`), the yaw; mode 11: `fraction_of_period`, `sin_degrees` | mode 9: the velocity approaches the target by `approach_rate` delta, snapping below a squared difference of 0.02; 1 and 17: gravity with the terminal clamp (17 integrates only y); 8: the plain integration; 16: the step is the player's position minus the work position (after C2); 11: the y bobs around `bob_base` with a period of 1.2; 10: the work position is the climb's bottom plus the radius away along the facing (kind 2: the stored facing plus 180, else the yaw), the horizontal speeds cleared, then mode 9's step | squared difference exactly 0.02; `bob_time` at multiples of 1.2 |
| C4 | `baphysics_set_type` (51; 4c-3's `set_modes`) | `mode`; mode 11 also `bob_base`, `bob_time` | the old mode's leave (13 ledge, 15 thrust, 12 goto, 18 spline, 19 hover), the new mode's enter (12, 13, 15, 18, 19; 11 sets its bob) | nothing at all when the mode is unchanged; the store between leave and enter | each leave/enter pair; same mode |
| C5 | `func_8009B4FC` (the lifecycle) | the block's first part | C6's reset of gravity and terminal speed | mode 0, scale 1, velocity (0, -1, 0), target velocity, step and work position cleared, `approach_rate` 2 | – |
| C6 | `baphysics_reset_gravity`, `_reset_terminal_velocity`, `func_8009BC34` (4d, C5) | gravity, terminal speed | – | the defaults are ROM content (`MovementData`, `movement_ground.md` T3) | – |
| C7 | setters: `baphysics_set_target_horizontal_velocity`, `_set_target_yaw` (normalised), `_set_vertical_velocity`, `_set_horizontal_velocity` (a direction and a length), `_set_gravity`, `_set_terminal_velocity`, `func_8009BA9C`, `func_8009B94C` (velocity, target velocity: copy or clear), `func_8009B98C` (work position), `func_8009BC5C`, `func_8009BD18`, `func_8009B7C0` (target speed 0, velocity z 0, then x := z), `func_8009B9F0` (target speed, target velocity from yaw and speed, velocity's x and z := the target's) | write | – | `B94C`, `BA9C`, `B98C` copy from the caller's second argument, which the K&R calls omit [D]; `BD18` is declared `int` and returns nothing [D] (no caller uses it) | – |
| C8 | getters: `func_8009BADC`, `BAE8`, `BAF4`, `BB0C`, `BB18`, `BB24`, `BB5C`, `BB94`, `BBB8`, `BC08`, `BCD4`, `B4D0`, `baphysics_get_target_horizontal_velocity`, `_get_vertical_velocity` | read | `BB94`: bt_core `length` [D: declared `f32` without a return; the length's register] | `BBB8`: the speed over the target speed when below it, else 1; `BCD4`: the squared horizontal speed not above the squared limit | `BCD4` exactly at the limit; `BBB8` target speed 0 |
| C9 | `func_80094E70` (size), `func_80094F38` (the lifecycle), `func_80094F14` (2, 4d), `func_80094EEC` (none), `func_80094E78` (C10) | the traction override | `collision`'s `medium` | reset clears the five switches (not the factors); the setter stores the switch's low byte as it comes, then the factor | medium 1 to 4 |
| C10 | `func_80094E98` (C2) | the override; the medium | 4a's `PropertyDefaults::value(medium)` (`func_800D8840`) | the override's factor when its switch is not 0, else the default | switch 0, 1, 2 |
| C11 | goto: `func_80800000_bamovegoto`, `bamovegoto_entrypoint_0` to `_14` (states of 4d: the drone, split-up, the torpedo, the detonator) | `GotoMove` | `Physics`'s setters; `Position::get`, `set`; `length_xz`, `length`, `remap_clamped`, `lerp`, `subtract`, `set_length`; the easing and callback hooks (R-hook) | phase 0 and 6 also stop the horizontal motion; timed: the duration from the distance when the speed is not 0, the time advances, the eased parameter (the easing hook or the plain one) interpolates origin to destination, the callback hook sees the point, the velocity is the move over delta, arrival at a parameter of exactly 1; at speed: straight on with optional gravity, arrival when the remaining XZ distance is within one step | `t` exactly 1; speed 0; remaining distance equal to `speed · delta` |
| C12 | hover: `bamovehover_entrypoint_0` to `_4` (4d's taxi) | `HoverMove`, velocity, work position | `add_assign_scaled`, `abs_f32`, `remap_clamped`, `approach` | per axis in order x, y, z: beyond 5 from the anchor, the velocity approaches ±(5..40 remapped to 50..150) by 220 delta | offset exactly 5 |
| C13 | ledge: `bamoveledge_entrypoint_1` to `_3` (`_0` is the size of the block +0xCC, 4c's `LedgeMove`) | velocity, work position | `Physics`'s getters, `scale_assign`, `add_assign`, `set_work_position` | `_1`, `_2` empty | – |
| C14 | spline: `func_80800000_bamovespline`, `func_808000F4_bamovespline`, `bamovespline_entrypoint_0` to `_10`, `func_80800374_bamovespline`, `func_8080057C_bamovespline` | `SplineMove`, velocity, work position, target yaw | the path's point, tangent, parameter advance and nearest parameter (4b-2 `subsystems::paths`, Q-4c4-11); the stick (`Stick::distance`, `angle`, `PlayerInputWorld::stick_angle_in_view`); 4a's `PropertyDefaults::value(2)`; bt_core angle and vector helpers | phase 2 finds the nearest parameter; 3 approaches the path's point (turned to the path's heading or its reverse by the stick within 90; "turned away" over 40; reaching the point switches to 4); 4 moves along the path by the XZ speed, backwards when the target yaw is over 180, and marks the ends; `entrypoint_0`'s tangent is (0, 1, 0) off the path | stick difference exactly 90; yaw difference exactly 40, 90; target yaw exactly 180; progress exactly 0 and 1 |
| C15 | thrust: `func_80800000_bamovethrust`, `bamovethrust_entrypoint_0` to `_6` | `ThrustMove`, velocity, step, work position | `Pitch::get`, `Yaw::get`, `rotate_x_then_y`, `scale_assign`, `add`, `scale_into` | the velocity is the dragged velocity plus the thrust along pitch and yaw; gravity with the terminal clamp | – |

Exceptions to O6: `func_8009BB24`, `BC08`, `B4D0`, `C128`-style getters
return their vectors. `bamovespline_entrypoint_0` returns the tangent.
O7: none (the integrators keep the original's call order; no helper
replaces a sequence with a conversion). O8: `func_8009B414` reads the
player's position into a local the decomp declares as `s32` with
padding: one vector, no alias.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0xC8 (0xC4) | game state | `Physics<W>` (T1) with `GotoMove<W>`, `ThrustMove`, `SplineMove`, `HoverMove` (T2 to T5) |
| block +0x74 (0x1C) | game state | `TractionOverride` (T6) |
| `D_80117EF0`, `D_80117EF4` (baphysics' .data) | initialised data | `MovementData::default_gravity`, `default_terminal_velocity` (`movement_ground.md` T3) |
| the size functions `func_80094E70`, `bamoveledge_entrypoint_0` | layout | nothing |
| block +0xCC (4c's `LedgeMove`, 4 bytes) | nothing reads or writes it | nothing (Q-4c4-20) |

## 4. Types (ids T…)

```rust
/// T1. The physics block (+0xC8, 0xC4 bytes).
pub struct Physics<W> {
    pub mode: PlayerPhysicsMode,   // +0x00 [O2, 4c T15]
    pub position: Vec3,            // +0x04, the work position (4c `work_position`)
    pub velocity: Vec3,            // +0x10
    pub target_velocity: Vec3,     // +0x1C
    pub step: Vec3,                // +0x28, this frame's move
    pub gravity: f32,              // +0x34
    pub terminal_velocity: f32,    // +0x38
    pub target_speed: f32,         // +0x3C
    pub target_yaw: f32,           // +0x40 (4c's `float_40`, named, L1)
    pub approach_rate: f32,        // +0x44 (mode 9)
    pub bob_base: f32,             // +0x48 (mode 11)
    pub bob_time: f32,             // +0x4C
    pub scale: f32,                // +0x50
    pub goto: GotoMove<W>,         // +0x54..+0x83
    pub thrust: ThrustMove,        // +0x84..+0x8F
    pub spline: SplineMove,        // +0x90..+0xAB
    pub hover: HoverMove,          // +0xAC..+0xC3
}
/// T2. +0x54.
pub struct GotoMove<W> {
    pub phase: GotoPhase,          // +0x54 [O2: one setter, literals only]
    pub timed: u8,                 // +0x55 [O1: stored as it comes; tested `== 1`]
    pub gravity: u8,               // +0x56 [O1: stored as it comes; tested `!= 0`]
    pub origin: Vec3,              // +0x58, the position when the walk starts
    pub destination: Vec3,         // +0x64 (4c `set_goto_target`)
    pub duration: f32,             // +0x70
    pub time: f32,                 // +0x74
    pub speed: f32,                // +0x78
    pub on_step: Option<fn(&mut W, PlayerSlot, &mut Vec3, f32)>,   // +0x7C [R-hook]
    pub easing: Option<fn(&mut W, PlayerSlot, f32) -> f32>,        // +0x80 [R-hook]
}                                  // +0x57 padding [O10]
#[repr(u8)]
pub enum GotoPhase { Idle = 0, StartTimed = 2, Timed = 3, StartAtSpeed = 4, AtSpeed = 5, Arrived = 6 }
/// T3. +0x84.
pub struct ThrustMove { pub drag: f32, pub spare_factor: f32, pub speed: f32 } // +0x84, +0x88 (set to 1, read by nothing), +0x8C
/// T4. +0x90.
pub struct SplineMove {
    pub phase: SplinePhase,        // +0x90 [O2: literals 0 to 4]
    pub at_end: bool,              // +0x91 [O1: a comparison]
    pub side_flag: bool,           // +0x92 [O1; O3: "turned away" in Approach, "at the start" in Follow]
    pub path: i16,                 // +0x94 (4c `set_path`; 4b's `PathId` on use)
    pub progress: f32,             // +0x98
    pub approach_from: Vec3,       // +0x9C
    pub step: f32,                 // +0xA8
}                                  // +0x93, +0x96..+0x97 padding [O10]
#[repr(u8)]
pub enum SplinePhase { Off = 0, Reset = 1, Find = 2, Approach = 3, Follow = 4 }
/// T5. +0xAC.
pub struct HoverMove { pub anchor: Vec3, pub anchor_velocity: Vec3 }
/// T6. The traction override (+0x74, 0x1C bytes), indexed by `Medium as usize`.
pub struct TractionOverride {
    pub enabled: [u8; 5],          // +0x00 [O1: stored as it comes]
    pub factors: [f32; 5],         // +0x08
}                                  // +0x05..+0x07 padding [O10]
```

`PlayerPhysicsMode` constants (4c T15's newtype; the names are group
4's, from the header where it has one, P otherwise): `NONE` 0, `FALL` 1,
`WALK` 2, `WALK_KEEP_TARGET` 3 (header: locked rotation), `UNUSED_4` 4
(no step; P), `WALK_BACKWARDS` 5, `WALK_BY_STICK` 6 (header:
airborne), `FREEZE` 7, `INTEGRATE` 8, `APPROACH` 9 (header: no gravity),
`CLIMB` 10, `BOB` 11 (header: transform), `GOTO` 12, `LEDGE` 13,
`WALK_ALONG_YAW` 14, `THRUST` 15, `FIRST_PERSON` 16, `FIRST_PERSON_FALL`
17, `SPLINE` 18, `HOVER` 19. Catalogue: `Physics` (origin the block; the
decomp's `Physics9AE08`, `S_9B450` etc. as aliases), `GotoMove`
(`GotoData`), `ThrustMove` (`MoveThrustState`), `SplineMove`
(`MoveSplineState`, `SplineMove`), `HoverMove`, `TractionOverride`.

## 5. Functions (ids F…)

All fixed unless P. Block methods `&self` unless shown; `World` stands
for the bound `PhysicsBounds` = `PlayersState + LifecycleWorld +
PlayerInputWorld + PlayerStatesWorld + PathCalls (Q-4c4-11) +
PropertyDefaultsAccess (4a) + MovementWorld + FrameClock`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_8009B590` | `update_physics<W: PhysicsBounds>(world, player)` | ported (a lifecycle step) | C1 |
| F2 | `func_8009AE08` | `walk_step<W>(world, player)` with the helper `slope_stretch(&mut Vec3, ...)` (P) | ported | C2 |
| F3 | `func_8009B08C`, `B170`, `B1FC`, `B3B8`, `B414`, `B450`, `B27C` | `Physics::approach_step(&mut self, delta)`, `fall_step(&mut self, delta)`, `fall_step_vertical(&mut self, delta)`, `integrate_step(&mut self, delta)`, `Player::follow_position_step(&mut self)`, `Physics::bob_step(&mut self, delta)`, `Player::climb_step(&mut self, delta)` | ported | C3 |
| F4 | `baphysics_set_type` | `set_physics_mode<W: PhysicsBounds>(world, player, mode)` (4c `MovementWorld::set_physics_mode`) | ported | C4 |
| F5 | `func_8009B4FC`, `func_8009BC34`, `baphysics_reset_gravity`, `baphysics_reset_terminal_velocity` | `reset_physics<W>(world, player)`, `reset_fall_limits`, `reset_gravity`, `reset_terminal_velocity` (world functions: the defaults are ROM content; 4d reaches the last three through `MovementWorld`, R-up) | ported | C5, C6 |
| F6 | `baphysics_set_target_horizontal_velocity`, `_get_…`, `_set_vertical_velocity`, `_get_vertical_velocity`, `func_8009BB24`, `func_8009BA9C`, `func_8009BB5C`, `func_8009BB18`, `func_8009BC08`, `func_8009BD18`, `func_8009BAF4` | `set_target_speed`, `target_speed`, `set_vertical_velocity`, `vertical_velocity`, `velocity`, `set_velocity(Option<&Vec3>)`, `horizontal_speed`, `target_yaw` (4c's `float_40`, N1), `work_position`, `set_scale`, `mode` (4c §5.4.1) | ported | C7, C8 |
| F7 | `baphysics_set_target_yaw`, `baphysics_set_horizontal_velocity`, `baphysics_set_gravity`, `baphysics_set_terminal_velocity`, `func_8009B94C`, `func_8009B98C`, `func_8009BC5C`, `func_8009B7C0`, `func_8009B9F0` | `set_target_yaw(&mut self, yaw: f32)`, `set_horizontal_velocity(&mut self, yaw: f32, speed: f32)`, `set_gravity`, `set_terminal_velocity`, `set_target_velocity(&mut self, velocity: Option<&Vec3>)`, `set_work_position(&mut self, position: &Vec3)`, `set_approach_rate(&mut self, rate: f32)`, `stop_horizontal(&mut self)`, `start_at_speed(&mut self, speed: f32)` | ported | C7 |
| F8 | `func_8009BADC`, `func_8009BAE8`, `func_8009BB0C`, `func_8009BB94`, `func_8009BBB8`, `func_8009BCD4`, `func_8009B4D0` | `gravity() -> f32`, `terminal_velocity() -> f32`, `target_velocity_y() -> f32`, `speed() -> f32`, `speed_ratio() -> f32`, `slower_than(&self, limit: f32) -> bool`, `step() -> Vec3` | ported, O6 | C8 |
| F9 | `func_80094E70`, `bamoveledge_entrypoint_0` | – | dropped (sizes) | – |
| F10 | `func_80094F38`, `func_80094F14`, `func_80094E78`, `func_80094EEC` | `TractionOverride::reset(&mut self)`, `set(&mut self, medium: Medium, enabled: u8, factor: f32)`, `Player::traction_medium(&self) -> Medium` (the K&R call returns the collision's medium [D]), `Player::in_medium(&self, medium: Medium) -> bool` (no caller) | ported | C9 |
| F11 | `func_80094E98` | `traction<W: PlayersState + PropertyDefaultsAccess>(world: &W, player: PlayerSlot) -> f32` | ported | C10 |
| F12 | goto: `func_80800000_bamovegoto` | `GotoMove::set_phase` with the stop of phases 0 and 6 → `Physics::set_goto_phase(&mut self, phase: GotoPhase)` | ported | C11 |
| F13 | `bamovegoto_entrypoint_0`, `_1`, `_5`, `_6`, `_13`, `_14` | `GotoMove::reset(&mut self)`, `Player::arrive(&mut self)`, `Physics::leave_goto(&mut self)`, `GotoMove::enter(&mut self)`, `start_goto<W>(world, player)` (sets the physics mode, then the phase by `timed == 1`), `goto_step<W>(world, player)` (C1 mode 12) | ported | C11 |
| F14 | `bamovegoto_entrypoint_2`, `_3`, `_4`, `_7`, `_8`, `_9`, `_10`, `_11`, `_12` | `time() -> f32` (no caller), `distance_left() -> f32` [D: declared void, the distance's register], `arrived() -> bool`, `set_duration`, `set_speed`, `set_timed(&mut self, value: u8)`, `set_gravity(&mut self, value: u8)`, `set_hooks(&mut self, easing, on_step)`, `set_destination(&mut self, point: &Vec3)` (4c's `Physics::set_goto_target`, N2) | ported; `_7`, `_8` are declared `int` and return nothing [D] | C11 |
| F15 | hover: `bamovehover_entrypoint_0` to `_4` | `leave_hover` (empty: no item, the leave arm does nothing; kept as an empty `fn` for the entry point), `HoverMove::enter(&mut self)` with the velocity set by `Physics::enter_hover(&mut self)`, `hover_step(&mut self, delta)` on `Physics`, `set_anchor(&mut self, anchor: &Vec3)`, `set_anchor_velocity(&mut self, velocity: Option<&Vec3>)` | ported | C12 |
| F16 | ledge: `bamoveledge_entrypoint_1` to `_3` | `leave_ledge`, `enter_ledge` (empty), `Physics::ledge_step(&mut self, delta)` | ported | C13 |
| F17 | spline: `func_80800000_bamovespline` (the drive), `func_808000F4_bamovespline` (the phase setter), `func_80800374_bamovespline` (approach), `func_8080057C_bamovespline` (follow), `bamovespline_entrypoint_10` (the step) | `spline_drive<W>(world, player)`, `Player::set_spline_phase(&mut self, phase: SplinePhase)`, `spline_approach<W>`, `spline_follow<W>`, `spline_step<W>(world, player)` | ported | C14 |
| F18 | `bamovespline_entrypoint_0`, `_1`, `_2`, `_3`, `_4`, `_5`, `_6`, `_7`, `_8`, `_9` | `path_tangent<W>(world, player) -> Vec3` (4c `MovementWorld::path_tangent`), `near_path_start<W>(world, player, radius: f32) -> bool`, `at_end() -> bool`, `side_flag() -> bool` (O3 views `at_start`, `turned_away`), `on_path() -> bool` (4c), `leave_spline` (empty), `enter_spline(&mut self)`, `set_path(&mut self, path: i16)` (4c), `leave_path` (4c: phase 2), `enter_path_at(&mut self, progress: f32)` (4c: phase 4) | ported | C14 |
| F19 | thrust: `func_80800000_bamovethrust`, `bamovethrust_entrypoint_0` to `_6` | `Player::thrust_vector(&self, speed: f32) -> Vec3` (O6), `leave_thrust` (empty), `ThrustMove::enter(&mut self)`, `Player::thrust_velocity(&mut self, speed: f32)`, `set_speed`, `set_drag`, `Player::thrust_step(&mut self, delta)`, `speed() -> f32` | ported; `_3` declared `int` returns nothing [D] | C15 |

95 originals: 93 ported (some as empty entry points), 2 dropped (F9).
The empty leave and enter functions are kept as functions with no body
(PORTING_GUIDE §6.8) and called by F4 as the original does.

Steps: init `reset_physics`, `TractionOverride::reset`; update
`update_physics`.

R-up (§0.3): `MovementWorld::reset_gravity`, `reset_terminal_velocity`,
`reset_fall_limits`, `start_goto`, `near_path_start(player, radius)`;
4a's `PropertyDefaults` through a state accessor (`PropertyDefaultsAccess`,
4a group 1's table of `func_800D8840`); 4d's
`PlayerStatesWorld::update_first_person_movement(player)`
(`_bsfirstp_entrypoint_27`; the 4d interface declares it, Q-4c4-14, P3-18), `LifecycleWorld::size_factor` (exists).

## 6. The cut

`movement/physics.rs` (F1 to F8), `movement/traction.rs` (F9 to F11),
`movement/modes/goto.rs` (F12 to F14), `hover.rs` (F15), `ledge.rs`
(F16), `spline.rs` (F17, F18), `thrust.rs` (F19). F1's `match` on the
mode dispatches to the files; F4's two `match`es call the modes' leave
and enter. No function is over 80 lines (F2 is 45, F1 75 with one arm
per mode).

## 7. Idioms

- F1, F4: `match` on `PlayerPhysicsMode`'s constants; the arms the
  original lacks (0, 4, 7) share the arm for "any other value" with a
  comment (O2's raw newtype).
- F2: the stretch of the target by the slope is one helper; the two
  scaled vectors call the traction twice, as the original (two stubs of
  the property table's reader are not logged: it is a state accessor).
- C3's mode 10: the climb's offset uses `normalize_degrees(facing +
  180)` for kind 2, the yaw otherwise.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | +0x40 (4c's `float_40`) | `target_yaw` |
| N2 | goto's `target` (+0x58), `start` (+0x64) | `origin`, `destination` (the decomp's names are swapped: the step interpolates from +0x58 to +0x64 and arrives at +0x64) |
| N3 | goto `callback`, `easing` | `on_step`, `easing` |
| N4 | spline `unk_91`, `unk_92`, `start_pos` | `at_end`, `side_flag`, `approach_from` |
| N5 | thrust +0x88 | `spare_factor` (set, never read; P) |
| N6 | `func_8009BB94` | `speed` (the velocity's length) |

## 9. For the specification and the adapter

- The adapter maps `Physics<W>` one to one into the 0xC4 bytes; the goto
  hooks to the adapter's hook table (R-hook).
- Raw values: `mode` 0 to 19 and outside; `timed` 0, 1, 2; `gravity` 0,
  1, 2; `enabled` 0, 1, 2.
- Stubs: `size_factor`, `stick_angle_in_view`, `update_first_person_movement`, the slip amount,
  the path's point, tangent, advance and nearest parameter (with a path
  of at least two points: fewer panics in 4b-2), `send`-free.
- Specials: the rows' last column; the delta 0 (C11's `1 / delta` gives
  infinity, no stop).

## 10. Considered and rejected

- An enum with payload for the physics mode with its mode storage: the
  five storages are separate byte ranges that a mode change leaves in
  place (`set_path` and `set_destination` are written before the mode
  is entered); O3's reason to keep separate storage holds, and the
  storages do not overlap, so they are plain sub-structs.
- One `Option` slot for the traction override per medium: the switch
  byte is stored as it comes (O1).
- Merging `set_velocity` and `set_target_velocity`: two vectors, two
  originals with callers.

## 11. Open questions (ids Q…)

- **Q-4c4-11 (demand on 4b-2, `paths.md`).** The spline mode needs the
  point of a path at a parameter (`func_800D7520` with
  `func_800C7A68`), its tangent (`func_800C810C`), the advance of a
  parameter by an arc length (`func_800C7FD4`) and the nearest parameter
  (`func_800C82CC`; 4b's `PathWorld::path_parameter` exists). Proposed:
  `PathWorld::path_position(path: PathId, t: f32) -> Vec3` (P4-05), `path_tangent(path,
  t) -> Vec3`, `advance_path_parameter(path, t, distance) -> f32`. Planned
  so.
  **Answered (2026-11-18, P4-05):** a demand on 4b-2, applied there (part A): the path point, tangent and advance by these names; this plan calls them as written.
- **Q-4c4-1 rows (O5).** `TractionOverride::set`'s medium as `Medium`:
  the two callers (4d's Talon Trot) pass the literal 4, not data, not
  through a pointer (`argdist.py func_80094F14`).
  **Answered (2026-11-18, P2-86):** accepted (literals only; `movement_pose.md` §11).
- **Q-4c4-12 (against 4c §5.4.1, the `block!` list).** The interface
  declares `pub physics: Physics` without the world parameter; the goto
  mode stores two hooks (`on_step`, `easing`) that take the world
  (R-hook), so the block is `Physics<W>` and the player's field
  `physics: Physics<W>`, like Q-4c4-8's `PlayerCollision<W>`. Planned so.
  **Answered (2026-11-18, P2-68):** `physics: Physics<W>`; the interface's block table says so.
- **Q-4c4-13 (demand on 4c-2, `core2/1E7BFA0.c`).** The walk integrator
  reads `func_800A3378`, a float of the block +0xA0 (`CommonState`, the
  word +0x38) that the interface has no accessor for (its
  `Player::first_person_requested` is `func_8008E148`, a different
  function that tests the same float). Proposed:
  `CommonState::slip(&self) -> f32` (P). Planned so.
  **Answered (2026-11-18, P4-10):** 4c-2's `CommonState::slip` (`common.md` F1, N6) is the accessor; it exists, no (P).
- **Q-4c4-14 (R-up, 4d's first-person state).** Physics modes 16 and 17
  call `_bsfirstp_entrypoint_27` before their step; the interface's
  `PlayerStatesWorld` has no such entry. Proposed:
  `PlayerStatesWorld::first_person_step(&mut self, player: PlayerSlot)`.
  Planned so.
  **Settled (2026-11-18, P3-18):** the 4d interface already declares `PlayerStatesWorld::update_first_person_movement` for `_bsfirstp_entrypoint_27`; this plan uses that name.
- **Names marked P** in this unit: `WALK_KEEP_TARGET`, `UNUSED_4`,
  `WALK_BACKWARDS`, `WALK_BY_STICK`, `INTEGRATE`, `WALK_ALONG_YAW`,
  `FIRST_PERSON_FALL`, `spare_factor`; they join Q-4c4-10's list
  (accepted as (P), P2-87). `CommonState::slip` is 4c-2's existing name
  (P4-10), not provisional.
- **Q-4c4-20 (against 4c §3.1, block 51).** `_bamoveledge_entrypoint_0`
  is the size of the block +0xCC (it returns 4); no function of the
  ledge mode, nor any other, reads or writes the block. Proposed: the
  player has no `ledge_move` field (O10). Planned so.
  **Answered (2026-11-18, P2-70):** no field; the interface's block 51 says so.

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`baphysics.c` (the 41), `1E6E760.c`, `move/goto.c`, `hover.c`, `ledge.c`, `spline.c`, `thrust.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (none).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (none over 80 lines (F1 is a match of about 75)); no signature
      over about seven parameters (F4 of `movement_flight` is the longest, seven floats).
- [x] Repeated blocks: the gravity step with the terminal clamp recurs in C2, C3 (modes 1, 17), C11 (at speed) and C15; a shared helper is preferred (not fixed): the porter compares the order of the operations in each before sharing (O7).
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/physics.rs`, `cargo
      check`, 2026-11-17).

Not checked: 4b-2's path signatures (Q-4c4-11); the `PropertyDefaults` accessor's final name in 4a.
