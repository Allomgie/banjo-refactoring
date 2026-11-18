# Plan: `actors::player::movement`, the pose (yaw, roll, pitch, turning, position) (from `core2/yaw.c`, `core2/baroll.c`, `core2/1E75710.c`, `core2/1E76880.c`, `core2/1E75920.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group 4c-4; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P1-05, P1-08, P1-09, P1-12, P1-14,
>   P1-25, P2-12, P2-66 to P2-70, P2-81, P2-86 to P2-90, P3-01, P3-18,
>   P4-03, P4-05, P4-10, P4-14 (`wave4/APPLY_B.md` §1); the crate follows
>   and carries the missing `doc(alias)` attributes (`APPLY_B.md` §5;
>   `cargo check` clean); then P2-116 (part C's request: the hit table's
>   entries by L9's names in `collision_contact` C4, C5 and the crate's
>   `CombatCalls`) and APPLY_DECISIONS #8 (part A's request: `MoverAt`,
>   `collision.md`). Open: none of the group's questions.
> - **State (2026-11-17):** all seven plans are written, each with its
>   §12 Checks: `movement_pose` (this file), `movement_ground`,
>   `collision`, `movement_physics`, `collision_contact`,
>   `movement_flight`, `collision_knockback`. The declarations are in
>   `workers/p4c/g4/src/` (`c4/` the interface plan's, copied by
>   `scripts/setup_c4.sh` with group 4's blocks taken out by
>   `scripts/patch_c4.py`; `blocks.rs` and one file per unit are the
>   group's); `cargo check` passes with all units. Open questions
>   Q-4c4-1 to Q-4c4-21 (Q-4c4-22 withdrawn: confirmed).
> - **Read in full:** the planner brief (below its first rule), both group
>   briefs, `STAGE_F_RECORD.md`, 4c's `INTERFACE.md`, 4c-3's `machine.md`
>   (the form) and the heads of its other plans, `PORTING_GUIDE` §3,
>   §6.1 to §6.8, §7, §8, `ARCHITECTURE` §4.1, §4.6, §4.10, §4.20, §5 and
>   the decision log, `VERIFICATION` §3 and §4, `REVIEW_CRITERIA` §4 and
>   §5, `QUESTIONS_W4_W5.md`; 4b-2's `collision_resolve.md`, `collision.md`
>   (§4, §5, questions), `physics.md` (Q-4b2-17), `paths.md` (C1, C4, F1,
>   F9, §5 signatures), 4b-1's `manager.md` (`MovementWorld`); the group
>   rows of `shared_4c_v2.txt`.
> - **C read in full so far:** `yaw.c`, `baroll.c`, `1E75710.c`,
>   `1E75920.c`, `1E76880.c`, `1E6E760.c`, `baphysics.c` (the 41),
>   `move/goto.c`, `move/hover.c`, `move/ledge.c`, `move/spline.c`,
>   `move/thrust.c`, `1E9F060.c` (whole).
> - **Scripts** (`workers/p4c/g4/scripts/`): `g4fns.py summary|list|tu`
>   (the group's functions from the mapping), `body.py <tu> [--head]`
>   (their C), `calls.py list|callees|callers|ext` (outputs in `out/`),
>   `alias.py` (bt_core names), `argdist.py <fn> <arg>` (the literal
>   arguments of all calls).

## 0. The group

### 0.1 The cut

| Unit, plan | Rust files (`actors/player/…`) | Originals | Functions | Lines of C |
|---|---|---|---|---|
| `movement_pose` (this file) | `movement/yaw.rs`, `roll.rs`, `pitch.rs`, `turning.rs`, `position.rs` | `yaw.c`, `baroll.c`, `1E75710.c`, `1E76880.c`, `1E75920.c` | 60 | 471 |
| `movement_physics` | `movement/physics.rs`, `movement/traction.rs`, `movement/modes/{goto,hover,ledge,spline,thrust}.rs` | `baphysics.c` (41), `1E6E760.c`, `move/*.c` | 95 | 1,000 |
| `movement_ground` | `movement/ground_tracker.rs`, `movement/water.rs`, `movement/climb_target.rs` | `1E9F060.c` (37), `1E79FD0.c` (10), `1E71B00.c` (16) | 63 | 563 |
| `movement_flight` | `movement/flight.rs`, `movement/flight_boost.rs`, `movement/swim.rs`, `movement/root_motion.rs` | `fly.c`, `boost.c`, `swim.c`, `translate.c` | 50 | 580 |
| `collision` | `collision.rs`, `collision/body.rs` | `1E6F080.c` | 59 | 557 |
| `collision_contact` | `collision/marker.rs`, `collision/hit_spheres.rs`, `collision/hit_spline.rs`, `collision/ledge_grab.rs` | `1E67DA0.c`, `1E77A20.c` (12), `hitspline.c`, `1E700B0.c` | 47 | 806 |
| `collision_knockback` | `collision/knockback/reaction.rs`, `knockback.rs`, `spin_out.rs` | `bounce.c`, `react.c`, `spin.c` | 22 | 283 |

396 functions, 4,226 lines of C by the index (`g4fns.py summary`). Order:
`movement_pose`, `movement_ground` and `collision` (the blocks the others
read), `movement_physics`, `collision_contact`, `movement_flight`,
`collision_knockback`. A unit calls the ones before it directly.

### 0.2 How the group's functions are reached — fixed (4c §5.1)

- **Inside `movement` and `collision`** a call is direct, also across the
  two modules (one group, one owner; 4b §5.1).
- **Levels 1 to 3** (block methods, `impl<W> Player<W>` methods, readers
  with the bound `PlayersState` alone) are called directly by every module
  of the player and by 4d's states.
- **Level 4 from another module:** `MovementWorld`, `PlayerCollisionWorld`
  (4c §5.2.1). The methods the group adds by R-up are in §5 of each plan
  and collected in §0.3.
- **The frame's time** is a parameter `delta: f32` of every block method
  that steps (as 4c-3's Q-4c3-13); a world function reads it once from
  the frame (`EngineWorld::frame_time`, 4a's addition, a state accessor
  that is not logged) before its first call that needs it.
- **The group's lifecycle steps** (4c §3.4, group 2's `LifecycleStep`
  forwards to these) are named in each plan's §5 under "steps".

### 0.3 What the group asks of others

Collected from the units' §5 and §11; the owners confirm.

| Callee | Asked of | Method |
|---|---|---|
| `bastick_getX`, `bastick_distance`, `bastick_getAngle` | group 2, `Stick` (exists, 4c §5.4.1) | `x`, `distance`, `angle` (used as they are) |
| `bastick_getAngleRelativeToBanjo` | group 2, `PlayerInputWorld` (exists) | `stick_angle_in_view` |
| `func_800C5BE4`, `func_800C5CC0`, `func_800FB508` | 4b-2 (Q-4c4-3, P4-05) | `probe`, `probe_in_steps`, `copy_hit_triangle` |
| the splash effects, the climbable props | 4d L5, L7 (Q-4c4-4, P4-14) | `EffectsWorld::{spawn_splash, spawn_ripple, spawn_flat_splash, spawn_air_bubbles}`, `nearest_prop_with_ids_nearby` (`movement_ground.md` C12, C17) |
| `MoverState`'s hooks and embedding | 4b-2 (Q-4c4-8, P1-12: handles) | `collision.md` F10 |
| `func_800D7520` with `func_800C7A68`, `func_800C810C`, `func_800C7FD4`, `func_800C82CC` | 4b-2 (Q-4c4-11, P4-05) | `path_position` (P4-05), `path_tangent`, `advance_path_parameter`, `path_parameter` |
| `func_800D8840` | 4a (state accessor) | `PropertyDefaults::value` |
| `func_800A3378` | 4c-2 (Q-4c4-13, P4-10) | `CommonState::slip` (P) |
| `_bsfirstp_entrypoint_27` | 4d, exists (Q-4c4-14, P3-18) | `PlayerStatesWorld::update_first_person_movement` |
| `func_800A3048` | 4c-2 (exists) | `LifecycleWorld::size_factor` |
| `func_8008E1C4` | 4c-2 (exists) | `Player::on_hazard_floor` |
| `func_800C6C94`, `func_800FAB50`, `func_800C6A7C`, `func_800CDBA8`, `func_800CDFA8` | 4b-2 (exist) | `sphere_hit`, `segment_hit_with_margin`, `segment_hit`, `markers_hit_by_spheres`, `marker_hit` |
| `func_800BED70`, `func_800BEE40` | 4b-1 (exist) | `gather_map_floor_triangles`, `map_path_is_clear` |
| the player's handler table | 4a group 3 (Q-4c4-18, P2-12) | `HandlersRef::PLAYER`, registered by this group through `HandlerWorld` |
| `_bamotor_entrypoint_1` | 4c-2 (Q-4c4-15, P1-09) | `PlayerInputWorld::rumble(player, RumbleRequest::Fading { start, end, duration })` |
| `_bsfirstp_entrypoint_14`, `func_800F6C1C` | 4d, exists; 4c-1 (Q-4c4-17, P2-88) | `PlayerStatesWorld::touch_other_players`, `PlayerWorld::state_has_interrupt_hook` (4c-1's by-slot facade) |
| `glhittableDll` 2 to 9 (L9's `HitMatch::is_cell`, `resolve_matched_hit`, `match_hit`, `hit_player_response`, `hit_health_counter`, `hit_player_damage`, `hit_damage`; P2-116), `_chbounce_entrypoint_10` | 4d `CombatWorld`, R-up | `collision_contact` C4, C5 |
| `func_800A32C4`, `func_800A32EC`; `func_8008C9E4`, `func_8008C958`, `func_80092B04`, `func_800931AC`, `baanim_*` | 4c-2; 4c-5 (Q-4c4-21, P4-10) | `CommonState::hit_origin`, `hit_kind`; `PlayerAnimation::set_pins_root_bone`, `root_offset`, `model_asset`, `Player::set_model_facing`, the animation's (the owners' names, P4-10) |
| the sound, camera, shake and status calls of the flight | 4b (asks, `movement_flight` §11) | `SfxWorld`, `CameraWorld` |
| `MapOptions` 0x20, 8, 0x4000; player flags 8, 0x3B; `PartyMode` 3 | 4b-1, 4c-2, 4c-1 (R-bit; P1-05) | names by the owners (`PartyMode::SWAPPING` (P) exists; the flags and map options are the owners' constants, P1-05) |

(All seven units' rows are in.)

## 1. Summary

The pose of a player: its yaw (the facing, following an ideal yaw in one
of four ways), roll and pitch (each following an ideal at a limited
rate), the turn control that sets the ideal yaw from the stick in one of
ten modes, and the position with its two predecessors and a pending
displacement.

Shape: five blocks with accessors (level 1). The yaw, roll and pitch each
have one stepping method that takes the frame's delta. Three player
methods (level 2) touch two blocks: the turn control's reset (it also
resets the yaw), the steering by the stick's X axis and the alignment of
pitch and roll to the floor. One world function: the turn control's
update, which needs the stick's angle in the camera's view.

## 2. Contract (ids C…)

No wrap (floats only, no integer arithmetic). No random draw. No float
conversion. One division (C4), which can be 0/0; no other operation that
can stop. Stores of a value that the next store of the same function
overwrites (the yaw's mode in C3) are not observable [A].

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `__yaw_update_limited` (yaw modes 1 and 3) | yaw `angle`, `ideal`; writes `last_speed`, `angle` | `normalize_degrees_signed`, `clamp_f32`, `smaller_magnitude`, `normalize_degrees` (bt_core) | the speed is the signed difference times the rate; if it is not 0 it is clamped to [-limit, -3] or [3, limit]; it is stored, then the step (speed times delta, no farther than the difference) is added and the angle normalised | difference 0; speed exactly ±3; limit below 3 (a reversed clamp: bt_core's first test wins) |
| C2 | `__yaw_update_limitless` (yaw mode 2) | `angle`, `ideal`, the speed field | – | speed times delta; difference wrapped once by ±360 when its magnitude is over 180; the step is the speed with the difference's sign (the speed itself when the magnitude is still over 180); added if not farther than the difference, else the angle becomes the ideal; then one ±360 into [0, 360) | magnitude exactly 180 and one ulp above; step equal to the difference; angle exactly 360, -0.0, just below 0 |
| C3 | `yaw_init` (by C12), `yaw_update` (2: C13, 4d's first person), `yaw_setUpdateType` (32), `yaw_setVelocityBounded` (61), `yaw_setVelocityUnbounded` (1) | the yaw block | C1 or C2 by mode | reset: angle, ideal 0; bounded 700/7.5 and unbounded 360 by the setters; mode 0, then 1. Update: mode 1 is C1 with the literal limits (not the fields), 3 is C1 with the fields, 2 is C2, every other value nothing | mode 0 to 3 and one outside (4, -1) |
| C4 | `yaw_rotateTimed` (3, 4d's flips) | `angle`, `ideal`; writes the unbounded speed | – | the magnitude of the wrapped difference over `time` | **stop:** `time` 0 with a difference of 0 is 0/0 (invalid operation) before the only store; `time` 0 otherwise stores an infinity (no stop). The port yields NaN where the console stops (category A, §9) |
| C5 | `yaw_set`, `yaw_setIdeal`, `yaw_applyIdeal`, `yaw_get`, `yaw_getIdeal` (5, 110, 34, 83, 70) | the two angles | `normalize_degrees` in the setters | – | – |
| C6 | `__baroll_update` (by C7), `baroll_update` (the lifecycle) | roll `angle`, `ideal`, `limit`, `rate` | `clamp_f32` | the step limit is limit times delta; difference wrapped once by ±360 over 180; the step (difference times rate times delta) is clamped to [-max, -0.1] when negative, else to [0.1, max] (a step of 0 becomes 0.1); added if not farther than the difference, else the angle becomes the ideal; one ±360 into [0, 360) | difference 0 (the angle snaps to the ideal); step exactly ±0.1; max below 0.1 |
| C7 | `baroll_reset` (the lifecycle), `baroll_setAngularVelocity` (26), `baroll_resetAngularVelocity` (7), `baroll_set` (none), `baroll_setIdeal` (64), `baroll_applyIdeal` (2), `baroll_get` (4), `baroll_getIdeal` (1) | the roll block | `normalize_degrees` in the setters | reset: angles 0, then the default rate (700, 7.5) | – |
| C8 | `func_8009BE28` (by C9) | pitch `angle`, `ideal` | as C1 | as C1 without the stored speed (the pitch keeps none) | as C1 |
| C9 | `func_8009BF04` (the lifecycle), `func_8009BF34` (the lifecycle), `func_8009BF5C` (74), `func_8009BF8C` (none), `func_8009BFBC` (2), `func_8009BFCC` (19), `func_8009BFD8` (12), `func_8009BFE4` (33), `func_8009C000` (7) | the pitch block | `normalize_degrees` in the setters | reset: angles 0, then the default rates (500, 0.8) | – |
| C10 | `func_8009CFE8` (by C13, mode 6) | stick X, the ideal yaw | `remap_clamped_mirrored` | X magnitude over 0.03: remapped from 0..1 to 1..6, mirrored; else 0; added to the ideal (normalised) | X exactly ±0.03 and one ulp above |
| C11 | `func_8009D2F0` (16), `func_8009D3A8` (50) | the floor's flags and normal (`PlayerCollision`), the yaw; writes the pitch's and the roll's ideal | `slope_pitch_and_roll` (bt_core) | nothing when the floor's flag bit 1 (value 2) is set; else the facing is the yaw, or the yaw plus 180 normalised when `reversed` is not 0; the pitch's ideal before the roll's | flag bit set and clear; `reversed` 0 and other values; a flat normal (bt_core returns false and the angles are 0) |
| C12 | `func_8009CF98` (the lifecycle), `func_8009CFD8` (2), `func_8009D2D8` (33), `func_8009D2E4` (3) | the turn block; the reset also the yaw block | `yaw_init` (C3), with the player passed on [D] | reset: the yaw first, then the threshold 0, the mode 0, the mode 1 | – |
| C13 | `func_8009D088` (the lifecycle) | the turn block, the stick, the yaw | `PlayerInputWorld::stick_angle_in_view` (stub), C10, C3 | by mode: 1 ideal := stick angle if the stick is pushed; 5 the same plus 180; 4 the same and the yaw := the ideal; 7 ideal := stick angle if the threshold is not above the magnitude of the difference from the ideal (the stub is called twice, before and inside the test); 8 stick angle, or the yaw when the stick rests; 6 C10; 3 and 9 nothing; then the yaw's update for 1, 3 to 9; 0, 2 and any other value do nothing at all | each mode 0 to 9 and one outside; distance 0 and above; in mode 7 a threshold equal to the difference |
| C14 | `func_8009C038` (the lifecycle), `func_8009C08C` (the lifecycle), `func_8009C25C` (the lifecycle), `func_8009C21C` (C14, `hitspline`) | the position block | – | reset clears all four vectors; the shift copies the previous to the oldest, then the position to the previous; the update shifts, then clears the pending vector; the apply adds the pending vector to the position, then clears it | – |
| C15 | `func_8009C0BC` (1), `func_8009C0F8` (6), `func_8009C118` (1), `func_8009C1B4` (5), `func_8009C1F8` (2) | writes the position (and for `C0BC` the previous; for `C1F8` the pending vector) | – | `C0F8` and `C1F8` copy from the caller's second argument, which their definitions omit [D] | – |
| C16 | `func_8009C128` (185), `func_8009C150` (23), `func_8009C15C` (5), `func_8009C188` (1), `func_8009C1CC` (1) | read | – | results returned (O6) | – |

Exceptions to O6 and O7: none. O9: none (C4's stop has no store before
it and no C-shaped form depends on it).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0xF8 (`BaYaw`, 0x1C bytes) | game state | `Yaw` (T1) |
| block +0xF4 (`BaRoll`, 0x10) | game state | `Roll` (T2) |
| block +0xDC (0x10) | game state | `Pitch` (T3) |
| block +0xFC (0x8) | game state | `TurnControl` (T4) |
| block +0xE4 (0x30) | game state | `Position` (T5) |
| the size functions `yaw_size`, `baroll_getStructSize`, `func_8009BE20`, `func_8009CF90`, `func_8009C030` | layout (D-20) | nothing |

## 4. Types (ids T…)

```rust
/// T1. +0xF8 (`BaYaw`).
pub struct Yaw {
    pub angle: f32,                 // +0x00, degrees in [0, 360) after every setter
    pub ideal: f32,                 // +0x04
    /// +0x08: the speed the limited follow computed last (written, read by nothing of the game).
    pub last_speed: f32,
    pub mode: YawUpdateMode,        // +0x0C [O2, 4c T15]
    pub unbounded_speed: f32,       // +0x10, degrees per second
    pub bounded_limit: f32,         // +0x14
    pub bounded_rate: f32,          // +0x18, the share of the difference per second
}
/// T2. +0xF4 (`BaRoll`).
pub struct Roll { pub angle: f32, pub ideal: f32, pub limit: f32, pub rate: f32 } // +0, +4, +8, +C
/// T3. +0xDC.
pub struct Pitch { pub angle: f32, pub ideal: f32, pub limit: f32, pub rate: f32 } // +0, +4, +8, +C
/// T4. +0xFC.
pub struct TurnControl {
    pub mode: TurnMode,             // +0x00 [O2, 4c T15]
    pub threshold: f32,             // +0x04, degrees (mode 7)
}
/// T5. +0xE4.
pub struct Position {
    pub current: Vec3,              // +0x00
    pub previous: Vec3,             // +0x0C, the position before the last shift
    pub before_previous: Vec3,      // +0x18, the one before that (4c's `vector_18`, named, L1)
    pub pending: Vec3,              // +0x24, added by the apply step, then cleared
}
```

Derives: `Clone, Copy, Debug, PartialEq` for all five, `Default` for all
but `Yaw` and `TurnControl` (their mode types have no default value). Fields
`pub` [O11].

Constants (4c T15's newtypes; the names are group 4's, P):

- `YawUpdateMode`: `NONE` 0, `DEFAULT` 1 (the limited follow with the
  fixed limit), `UNBOUNDED` 2, `BOUNDED` 3 (the limited follow with the
  fields). Other values: no update (C3).
- `TurnMode`: `OFF` 0, `FACE_STICK` 1, `STILL` 2, `FOLLOW` 3,
  `SNAP_TO_STICK` 4, `FACE_AWAY_FROM_STICK` 5, `STEER` 6,
  `FACE_STICK_PAST_THRESHOLD` 7, `FACE_STICK_OR_HOLD` 8, `FOLLOW_ALSO` 9.
  0 and 2 behave alike, as do 3 and 9; the constants stay apart because
  the states pass them apart (`argdist.py`: 1, 2, 3, 6, 7, 8, 9 and 0 are
  passed; 4 and 5 by no literal call).

Catalogue (`types.toml`): `Yaw` (origin `BaYaw`), `Roll` (`BaRoll`),
`Pitch`, `TurnControl`, `Position` (no struct names in the decomp; the
origins are the blocks' offsets). Searched for existing types: bt_core
`math::angle`, the 4c interface's types (no pose type exists).

## 5. Functions (ids F…)

All fixed, except the names marked P. `&self` unless shown.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `yaw_size`, `baroll_getStructSize`, `func_8009BE20`, `func_8009CF90`, `func_8009C030` | – | dropped (size functions, D-20) | – |
| F2 | `yaw_init` | `Yaw::reset(&mut self)` | ported | C3 |
| F3 | `yaw_update` | `Yaw::update(&mut self, delta: f32)` | ported | C3 |
| F4 | `__yaw_update_limited` | `Yaw::follow_limited(&mut self, limit: f32, rate: f32, delta: f32)` (pub(crate)) | ported (a helper of F3 with its own entry) | C1 |
| F5 | `__yaw_update_limitless` | `Yaw::follow_unbounded(&mut self, speed: f32, delta: f32)` (pub(crate)) | ported | C2 |
| F6 | `yaw_setUpdateType`, `yaw_setVelocityBounded`, `yaw_setVelocityUnbounded` | `set_update_mode(&mut self, mode: YawUpdateMode)`, `set_bounded_speed(&mut self, limit: f32, rate: f32)`, `set_unbounded_speed(&mut self, speed: f32)` | ported | C3 |
| F7 | `yaw_rotateTimed` | `Yaw::turn_within(&mut self, time: f32)` (P) | ported | C4 |
| F8 | `yaw_get`, `yaw_getIdeal`, `yaw_set`, `yaw_setIdeal`, `yaw_applyIdeal` | `get`, `ideal`, `set`, `set_ideal`, `apply_ideal` (4c §5.4.1) | ported | C5 |
| F9 | `__baroll_update`, `baroll_update` | `Roll::follow(&mut self, limit: f32, rate: f32, delta: f32)` (pub(crate)), `Roll::update(&mut self, delta: f32)` | ported | C6 |
| F10 | `baroll_reset`, `baroll_setAngularVelocity`, `baroll_resetAngularVelocity`, `baroll_set` | `reset(&mut self)`, `set_rate(&mut self, limit: f32, rate: f32)`, `reset_rate(&mut self)`, `set(&mut self, angle: f32)` | ported (`set` has no caller; kept as the entry point, PORTING_GUIDE §6.8) | C7 |
| F11 | `baroll_get`, `_getIdeal`, `_setIdeal`, `_applyIdeal` | `get`, `ideal`, `set_ideal`, `apply_ideal` (4c §5.4.1) | ported | C7 |
| F12 | `func_8009BE28`, `func_8009BF34` | `Pitch::follow(&mut self, limit, rate, delta)` (pub(crate)), `Pitch::update(&mut self, delta: f32)` | ported | C8, C9 |
| F13 | `func_8009BF04`, `func_8009BFE4`, `func_8009C000`, `func_8009BF8C` | `reset`, `set_rate`, `reset_rate`, `set` (no caller) | ported | C9 |
| F14 | `func_8009BFCC`, `func_8009BFD8`, `func_8009BF5C`, `func_8009BFBC` | `get`, `ideal`, `set_ideal`, `apply_ideal` (4c §5.4.1) | ported | C9 |
| F15 | `func_8009CF98` | `Player::reset_turning(&mut self)` (level 2: yaw and turn block) | ported (a lifecycle step) | C12 |
| F16 | `func_8009CFD8`, `func_8009D2D8`, `func_8009D2E4` | `TurnControl::set_threshold(&mut self, degrees: f32)`, `set_mode(&mut self, mode: TurnMode)` (4c-3's R-up ask), `mode()` (4c §5.4.1) | ported | C12 |
| F17 | `func_8009CFE8` | `Player::steer_by_stick(&mut self)` (level 2: stick, yaw) | ported | C10 |
| F18 | `func_8009D088` | `update_turning<W: PlayersState + PlayerInputWorld>(world: &mut W, player: PlayerSlot)` | ported (a lifecycle step) | C13 |
| F19 | `func_8009D2F0`, `func_8009D3A8` | `Player::align_to_floor_scaled(&mut self, reversed: bool, scale: f32)`, `Player::align_to_floor(&mut self, reversed: bool)` | ported; `reversed` is only tested [O1] | C11 |
| F20 | `func_8009C038`, `func_8009C08C`, `func_8009C25C`, `func_8009C21C` | `Position::reset(&mut self)`, `update(&mut self)`, `apply_pending(&mut self)`, `shift_history(&mut self)` | ported (the first three lifecycle steps) | C14 |
| F21 | `func_8009C0BC`, `func_8009C0F8`, `func_8009C118`, `func_8009C1B4`, `func_8009C1F8` | `place(&mut self, position: &Vec3)` (4c §5.4.3, left to group 4), `set(&mut self, position: &Vec3)`, `set_y(&mut self, y: f32)`, `add_y(&mut self, dy: f32)`, `set_pending(&mut self, displacement: &Vec3)` (4c) | ported | C15 |
| F22 | `func_8009C128`, `func_8009C150`, `func_8009C15C`, `func_8009C188`, `func_8009C1CC` | `get() -> Vec3`, `y() -> f32`, `previous() -> Vec3`, `before_previous() -> Vec3` (4c's `vector_18`, renamed, N5), `pending() -> Vec3` | ported, O6 | C16 |

60 originals: 55 ported, 5 dropped. The three player methods (F15, F17,
F19) and F18 are the group's; the block methods are reached directly.

Steps of the lifecycle: init `Position::reset`, `Pitch::reset`,
`Roll::reset`, `Player::reset_turning`; update `Position::apply_pending`
(after the physics), `Pitch::update`, `Roll::update`, `update_turning`,
`Position::update`. The caller of each stepping method passes
`world.frame_time().delta()`.

`update_turning`'s bound: `PlayersState + PlayerInputWorld`. The yaw's
update inside it is direct (`Yaw::update`); it needs the delta, so the
concrete bound adds 4a's `EngineWorld` (`frame_time`).

## 6. The cut

Five files, one per block, by the components the lifecycle steps; the
player methods F15, F17 and F19 go to `turning.rs` (F15, F17) and
`pitch.rs` (F19, which sets pitch and roll from the floor). No function is
over 45 lines; F18 is one `match` on the turn mode with an arm per
behaviour (§7).

## 7. Idioms

- F18: the arms are by the mode's constants, with `_ => {}` **not**
  allowed alone: the arm for "no reaction" names `OFF`, `STILL` and every
  other value in one arm with a comment that the original has no
  `default` and does nothing (O2's raw newtype).
- F3: the same for the yaw's modes.
- C2, C6: the "one ±360" wrap is not a normalisation: one correction, as
  the original (an angle of 800 stays above 360).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | `BaYaw.unk8` | `last_speed` |
| N2 | `velocity_degPerSec`, `limit_degPerSec`, `step_percent` | `unbounded_speed`, `bounded_limit`, `bounded_rate` |
| N3 | `yaw_rotateTimed` | `turn_within` (P) |
| N4 | `func_8009BE28`, `__baroll_update` | `follow` |
| N5 | the position block's +0x18 (4c's `vector_18`) | `before_previous` |
| N6 | `func_8009D2F0` | `align_to_floor_scaled` |
| N7 | `func_8009CFE8` | `steer_by_stick` |

Vocabulary: *angle* (the current value), *ideal* (the target), *follow*
(step the angle toward the ideal), *limit* and *rate* (the follow's
bounds), *reset* (the init of a block).

## 9. For the specification and the adapter

- Layouts: as T1 to T5; the adapter maps each block one to one (no
  padding). The yaw's `mode` and the turn's `mode` take raw values
  including outside 0 to 3 and 0 to 9 (C3, C13).
- Specials: as the rows' last column. The delta: the frame's time of 1/60
  and 1/30 and 0.
- C4: the specification keeps `time` 0 with `angle == ideal` out of its
  ranges (0/0 stops the console, the port yields NaN): a DEVIATIONS row,
  category A, reachability unknown (the three callers pass a state's
  duration; not traced to a zero).
- Stubs: only `stick_angle_in_view` (F18), with its count per mode (two in
  mode 7 when the stick is pushed). The yaw's update inside F18 is
  direct.
- Unit tests: F2's intermediate mode store (not observable).

## 10. Considered and rejected

- An `enum` for `TurnMode` and `YawUpdateMode`: blocked by O2 (the
  setters store any value, the update has no default; 4c T15 fixes the
  newtype).
- One generic "angle follower" for yaw, roll and pitch: the three differ
  in the clamp's floor (3, 0.1, 3), in the stored speed (yaw only) and in
  the wrap (normalise against one ±360); a shared helper would need flags
  for each and hide the differences. Each block keeps its `follow`.
- Merging `Position::set` and `place`: `place` also writes the previous
  position; both have callers.

## 11. Open questions (ids Q…)

The group's questions that concern more than one unit are here.

- **Q-4c4-1. O5 narrowings of the group, one list.** Each row: the
  parameter, the typed form, where the argument comes from. The author
  decides the list as a whole (recommended: accept). Meanwhile the plans
  use the typed forms. This unit: none (all parameters are floats or the
  4c newtypes, which hold every value).
  The rows, each in its unit's §11:
  - `movement_physics`: `TractionOverride::set`'s medium as `Medium`
    (literal 4 from 4d's Talon Trot).
  - `collision_contact`: the hit sphere index as `usize` below 3
    (literals and loop indices; data-driven through 4c-2's
    `func_800F3B3C`; 4d's `NULL`); the bone stored to 16 bits
    (literals).
  - `movement_flight`: `crash_launch`'s mode (literals 0, 1); the root
    motion mode (literals 1, 2, stored as it comes).
  - `collision_knockback`: the knockback mode as `u8` (literals and the
    van's argument, data-driven); the spin-out's turns and first-person
    byte (literals).
  - `movement_ground`, `collision`: none (their mode types are newtypes
    that hold every value; `Medium` is written only with the literals 1
    to 4 inside `1E6F080.c`).
- **Q-4c4-22** (withdrawn by the group in its second pass).
  **Settled (2026-11-18, P3-01):** withdrawn; nothing to decide.
  **Answered (2026-11-18, P2-86):** accepted, with each data-driven row's range stated: the sphere index reaches `func_800F3B3C` as a loop index below the hit-sphere count (core2/1EE5DF0.c:365-402) or below 3 (ch/1pfreeze.c:96), or as the literal 0 (core2/1ECD170.c:144), so 0 to 2; the knockback mode is a literal at every call, the van's included (1 and 2, bs/van.c:585, :625; the plan's "data-driven" was a misreading); every other row has literals only.

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`yaw.c`, `baroll.c`, `1E75710.c`, `1E75920.c`, `1E76880.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (none in this unit).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (none needed); no signature
      over about seven parameters.
- [x] Repeated blocks: the three angle blocks share no code (each is its own block).
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/pose.rs`, `cargo
      check`, 2026-11-17).

Not checked: the reachability of the turn modes 5 to 9 in 4d (wave 5).
