# Plan 4b-3 / `shakes`: the camera shakes

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
is §0 of [`views.md`](views.md).

## 1. Summary

The ten global shake records (`1EBAA10`, `D_8012CF90`): a shake has an
axis, an offset (amplitude) with a decay or a ramp, an optional source
position with a range (the offset scaled by the camera's distance), an
optional curve of up to eight points; the starters (by about 60 callers
across the game), the frame's update and the pose's offset applied to
every camera. 23 functions, 265 lines of C.

**Tally.** 23 C functions: 23 planned into 23 declarations (0 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 0 dropped.

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_800E1120` (1EBAA10, 8 lines) | `offset_up` (F1) | in: `offset_along` | — | `func_800EFA4C`, `func_800EF8BC`, `func_800EF934`, `func_800EF04C` | the calls out (C3) | — | — | — | — | — |
| `func_800E119C` (1EBAA10, 8 lines) | `offset_forwards` (F1) | in: `offset_along` | — | `func_800EFA4C`, `func_800EF8BC`, `func_800EF934`, `func_800EF04C` | the calls out (C3) | — | — | — | — | — |
| `func_800E1218` (1EBAA10, 8 lines) | `offset_sideways` (F1) | in: `offset_along` | — | `func_800EFA4C`, `func_800EF8BC`, `func_800EF934`, `func_800EF04C` | the calls out (C3) | — | — | — | — | — |
| `func_800E1294` (1EBAA10, 16 lines) | `offset_along` (F2) | in: `apply_shakes` | — | `offset_sideways`, `offset_up`, `offset_forwards` | — | — | — | — | — | — |
| `func_800E1338` (1EBAA10, 4 lines) | `amplitude` (F4) | none (no caller in the game) | globals D_8012CFB8 | — | — | — | — | shake outside 0..9 panics V8 | — | — |
| `func_800E1354` (1EBAA10, 4 lines) | `is_running` (F4) | none (no caller in the game) | globals D_8012D004 | — | — | — | — | — | — | — |
| `func_800E1378` (1EBAA10, 11 lines) | `set_defaults` (F7) | actors::bosses::weldar 1; world::environments::hailfire_peaks::volcano 1; in: `init_shakes` | — | `set_amplitude`, `set_decay`, `set_range`, `func_800EA068`, `set_min_scale` | the calls out (C3) | option bit 0x20 (the 4b-1 `MapOptions` name) | — | — | — | — |
| `func_800E13F0` (1EBAA10, 4 lines) | `set_amplitude` (F5) | actors::bosses::weldar 1; interactables::world_entry_doors::opening 1; subsystems::cutscene::intro::anim_cues 1; world::environments::hailfire_peaks::volcano 1; +2 modules; in: `set_defaults`, `start_shake`, `start_shake_at` | globals D_8012CFB8 | — | — | — | — | — | — | — |
| `func_800E1410` (1EBAA10, 15 lines) | `ramp` (F5) | actors::bosses::weldar 1; subsystems::cutscene::intro::anim_cues 1; world::environments::hailfire_peaks::volcano 1 | globals D_8012CF90 | — | — | — | — | — | — | — |
| `func_800E144C` (1EBAA10, 4 lines) | `set_decay` (F5) | actors::transformations::trex::states 1; subsystems::cutscene::intro::anim_cues 1; in: `set_defaults`, `start_shake`, `start_shake_at` | globals D_8012CFAC | — | — | — | — | — | — | — |
| `func_800E146C` (1EBAA10, 4 lines) | `set_min_scale` (F5) | in: `set_defaults` | globals D_8012CFA4 | — | — | — | — | — | — | — |
| `func_800E148C` (1EBAA10, 6 lines) | `set_range` (F5) | interactables::door 1; interactables::wall_crusher 1; world::environments::grunty_industries::quality_control 1; in: `set_defaults` | globals D_8012CF90 | — | — | — | — | — | — | — |
| `func_800E14B8` (1EBAA10, 5 lines) | `set_position` (F5) | in: `start_shake_at`, `start_curve_shake` | globals D_8012CF90 | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_800E14F8` (1EBAA10, 7 lines) | `set_curve` (F5) | in: `start_curve_shake` | globals D_8012CF90 | `rare_memcpy` | the calls out (C3) | — | — | count > 8 writes beside the record: panic V8 (one caller, a literal list) | — | — |
| `func_800E1540` (1EBAA10, 17 lines) | `acquire_shake` (F8) | actors::bosses::weldar 1; subsystems::cutscene::intro::anim_cues 1; world::environments::hailfire_peaks::volcano 1; in: `start_shake`, `start_shake_at`, `start_curve_shake` | globals D_8012CF90 | `func_800DC128` | the random index when all ten run (`Rng`) | — | — | — | — | — |
| `func_800E15CC` (1EBAA10, 9 lines) | `start_shake` (F9) | actors::bosses::klungo 4; actors::bosses::grunty::fireball 2; actors::bosses::targitzan 2; actors::bosses::terry 2; +14 modules | — | `acquire_shake`, `set_amplitude`, `set_decay` | — | — | — | — | — | — |
| `func_800E1610` (1EBAA10, 9 lines) | `start_shake_at` (F9) | actors::bosses::old_king_coal 2; actors::enemies::tnt_box 2; actors::player::abilities::taxi_pack 2; actors::player::effects::impact_shake 2; +22 modules | — | `acquire_shake`, `set_amplitude`, `set_decay`, `set_position` | — | — | — | — | — | — |
| `func_800E1664` (1EBAA10, 21 lines) | `start_curve_shake` (F9) | subsystems::cutscene::intro::anim_cues 1 | globals D_8012CF90 | `acquire_shake`, `set_curve`, `set_position` | — | — | — | — | — | — |
| `func_800E1720` (1EBAA10, 5 lines) | `stop` (F6) | interactables::world_entry_doors::opening 2; world::environments::isle_o_hags::jiggywiggy_world_open_effect 2; interactables::cauldron_keep_entry_door 1; subsystems::minigame::tower_of_tragedy::drop 1; +1 modules; in: `stop_all_shakes`, `update_shakes` | globals D_8012CF90 | — | — | — | — | V8 | — | — |
| `func_800E1748` (1EBAA10, 7 lines) | `stop_all_shakes` (F10) | world::manager::lifecycle 1 | — | `stop` | — | — | — | — | D: no return value | — |
| `func_800E1788` (1EBAA10, 17 lines) | `init_shakes` (F11) | world::manager::lifecycle 1 | globals D_8012CF90 | `func_800EFD24`, `set_defaults` | the calls out (C3) | — | — | — | — | — |
| `func_800E1804` (1EBAA10, 43 lines) | `update_shakes` (F12) | world::manager 1 | globals D_8012CF90 | `func_800D8FF8`, `func_800F0E00`, `func_800F10B4`, `stop`, `func_800F13F0`, `func_800F3780` | the calls out (C3) | — | — | — | — | — |
| `func_800E1A58` (1EBAA10, 33 lines) | `apply_shakes` (F13) | in: `update_camera` | reads the records; the pose; globals D_8012CF90 | `func_800EE7F8`, `func_800F0E00`, `func_800F10B4`, `func_800EEAD4`, `offset_along` | the calls out (C3) | axis values beyond 3 move nothing | — | — | — | — |

## 3. State

`Shakes` (T6) is `Cameras::shakes`: ten `Shake` records (T5, 0x7C bytes,
every byte named). `init_shakes` runs at the map's load (4b F29's
`CameraWorld::init_shakes`), `update_shakes` once a frame
(`CameraWorld::update_shakes`), `apply_shakes` from the camera's update.

## 4. Types

- T1 `ShakeRef(i32)` [the original's slot number, returned to the callers;
  `Shakes::record` panics outside 0 to 9, V8].
- T2 `ShakeAxis(u8)` [O2 newtype: 0 up, 1 sideways, 2 forwards (turned
  by the view's rotation), 3 the world's height; other values move
  nothing; callers pass literals, Q-4b3-6].
- T3 `ShakeState` [O2 enum: written only by this unit].
- T4 `CurvePoint` (`bt_core::math::curve_lookup::CurvePoint`).
- T5 `Shake`; T6 `Shakes`; `SHAKE_COUNT` = 10, `CURVE_POINTS` = 8.

## 5. Functions

F1 to F13. The record stores are `Shakes` methods (F3 to F6); the
starters and the frame take the world for the clock, the random number and
the manager (F7 to F12); the pose's offsets are pure (F1, F2, F13).

**O6/O7 exceptions of the unit.**
- O6: none (the starters return the `ShakeRef` as the original).
- O7: none.
- V8: `set_curve` with more than eight points panics ("shake curve too
  long"; one caller, the intro cutscene, not a glitch candidate); a `ShakeRef` outside 0 to 9
  panics ("shake out of range", glitch candidate).
- `stop_all_shakes` [D: no return value].

## 6. The cut

One TU part; its state is global (not per camera) and its readers are
the game's actors through `CameraWorld` (R-up). It is its own unit so the
shake API (5-0's demands) has one plan.

## 7. Idioms

- The three starters (`start_shake`, `start_shake_at`,
  `start_curve_shake`) share `acquire_shake` and `set_defaults`; each stays
  its own function (different callers, different arguments).
- `offset_up`, `offset_forwards`, `offset_sideways` turn the axis by the
  rotation's pitch and yaw (`bt_core::math`).

## 8. Names

`Shakes`, `Shake`, `ShakeRef`, `ShakeAxis::{UP, SIDEWAYS, FORWARDS,
HEIGHT}`, `ShakeState`; the parameters `(axis, amplitude, decay)`
(Q-4b3-17: wave 5's demands say `(kind, strength, falloff)`).

## 9. For the specification and the adapter

- The adapter maps `D_8012CF90`'s records to `Shakes` and the slot number
  to `ShakeRef`.
- `acquire_shake` draws a random number when all ten are in use: the
  `RngWorld` call is the original's (same order).
- Snapshot kind: `snapshot`.

## 10. Considered and rejected

- `Option<ShakeRef>` from the starters: rejected, the original always
  returns a record (a random one when none is free).
- An enum for `ShakeAxis`: rejected, values beyond 3 are storable and
  move nothing; narrowing them would need the callers' evidence (O5,
  Q-4b3-6).

## 11. Open questions

Of §0.7: Q-4b3-6 (the axis), Q-4b3-17 (the parameter names).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Not checked: wave 5's callers' final signatures.

## Declarations (`src/shakes.rs`)

```rust
//! `subsystems::camera`, unit `shakes` (plan `shakes.md`): the camera shakes
//! (`core2/1EBAA10.c`): ten shake records, their start, their update of a
//! frame and their offset of every camera's pose. Port file:
//! `subsystems/camera/shakes.rs`.

use crate::camera::{CameraState, Cameras};
use crate::standins::*;
use bt_core::math::vec3::Vec3;

/// The shake records (`D_8012CF90`, ten of 0x7C bytes).
pub const SHAKE_COUNT: usize = 10;
/// The points of a shake's curve (`func_800E14F8` copies `count` pairs).
pub const CURVE_POINTS: usize = 8;

/// T1 [fixed]. A shake's index (the original's slot number, returned by the
/// starters and handed back by the callers) [O14: the record's index; a
/// value outside 0 to 9 reads beside the block: panic "shake out of
/// range", DEVIATIONS row V8].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShakeRef(pub i32);

/// T2 [fixed]. The shake's direction (`u8` at +0x75) [O2: a newtype; 0 up,
/// 1 sideways, 2 forwards (each turned by the view's rotation), 3 the
/// world's height; other values move nothing; callers pass literals,
/// Q-4b3-6].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShakeAxis(pub u8);

impl ShakeAxis {
    pub const UP: Self = Self(0);
    pub const SIDEWAYS: Self = Self(1);
    pub const FORWARDS: Self = Self(2);
    pub const HEIGHT: Self = Self(3);
}

/// T3 [fixed]. The record's state (`u8` at +0x74) [O2: an enum; written
/// only by this unit].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShakeState {
    /// 0: the zeroed block before `init_shakes` (never read as a case).
    #[default]
    Cleared = 0,
    /// 1: free.
    Free = 1,
    /// 2: started this frame (the offset is unsigned).
    Started = 2,
    /// 3: swinging, decaying or ramping.
    Swinging = 3,
    /// 4: following its curve.
    Curve = 4,
}

/// T4 [fixed]. A point of a shake's curve (`bt_core::math::curve_lookup`'s
/// `CurvePoint`, eight bytes).
pub type CurvePoint = bt_core::math::curve_lookup::CurvePoint;

/// T5 [fixed]. A shake record (0x7C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shake {
    /// +0x00: the source's position (when `has_position`).
    pub position: Vec3,
    /// +0x0C, +0x10, +0x14: the distance range of the fall-off and the
    /// smallest factor.
    pub near: f32,
    pub far: f32,
    pub min_scale: f32,
    /// +0x18: the ramp's or the curve's length.
    pub duration: f32,
    /// +0x1C: the factor per swing pair.
    pub decay: f32,
    /// +0x20, +0x24: the ramp's end and start (the curve's peak at +0x20).
    pub peak: f32,
    pub ramp_start: f32,
    /// +0x28, +0x2C: the offset and its sign.
    pub amplitude: f32,
    pub sign: f32,
    /// +0x30: the ramp's or the curve's clock.
    pub timer: f32,
    /// +0x34: the curve (`curve_count` points used).
    pub curve: [CurvePoint; CURVE_POINTS],
    /// +0x74 to +0x78.
    pub state: ShakeState,
    pub axis: ShakeAxis,
    /// +0x76 [O1: stored 0/1].
    pub has_position: bool,
    /// +0x77: every other frame decays [O1: toggled with `^ 1`, tested].
    pub phase: bool,
    /// +0x78.
    pub curve_count: u8,
}

/// T6 [fixed]. The shakes (`D_8012CF90`), a field of `Cameras`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shakes {
    pub records: [Shake; SHAKE_COUNT],
}

// =================================================================== the pose's offsets

/// F1 [fixed]. Adds `amount` along one axis turned by the rotation's pitch
/// and yaw to `position` (up, forwards, sideways: three functions as the
/// original).
#[doc(alias = "func_800E1120")]
pub fn offset_up(position: &mut Vec3, rotation: &Vec3, amount: f32) { todo!() }
#[doc(alias = "func_800E119C")]
pub fn offset_forwards(position: &mut Vec3, rotation: &Vec3, amount: f32) { todo!() }
#[doc(alias = "func_800E1218")]
pub fn offset_sideways(position: &mut Vec3, rotation: &Vec3, amount: f32) { todo!() }

/// F2 [fixed]. The axis's offset (3: the height alone; others nothing).
#[doc(alias = "func_800E1294")]
pub fn offset_along(axis: ShakeAxis, position: &mut Vec3, rotation: &Vec3, amount: f32) { todo!() }

// =================================================================== the records

impl Shakes {
    /// F3 [fixed]. The record of a shake (row V8 outside 0 to 9).
    pub fn record(&self, shake: ShakeRef) -> &Shake { todo!() }
    pub fn record_mut(&mut self, shake: ShakeRef) -> &mut Shake { todo!() }

    /// F4 [fixed]. The offset now; whether it runs (state not free).
    #[doc(alias = "func_800E1338")]
    pub fn amplitude(&self, shake: ShakeRef) -> f32 { todo!() }
    #[doc(alias = "func_800E1354")]
    pub fn is_running(&self, shake: ShakeRef) -> bool { todo!() }

    /// F5 [fixed]. The stores.
    #[doc(alias = "func_800E13F0")]
    pub fn set_amplitude(&mut self, shake: ShakeRef, amplitude: f32) { todo!() }
    /// A ramp from the offset now by `change` over `duration`.
    #[doc(alias = "func_800E1410")]
    pub fn ramp(&mut self, shake: ShakeRef, change: f32, duration: f32) { todo!() }
    #[doc(alias = "func_800E144C")]
    pub fn set_decay(&mut self, shake: ShakeRef, decay: f32) { todo!() }
    #[doc(alias = "func_800E146C")]
    pub fn set_min_scale(&mut self, shake: ShakeRef, min_scale: f32) { todo!() }
    #[doc(alias = "func_800E148C")]
    pub fn set_range(&mut self, shake: ShakeRef, near: f32, far: f32) { todo!() }
    #[doc(alias = "func_800E14B8")]
    pub fn set_position(&mut self, shake: ShakeRef, position: &Vec3) { todo!() }
    /// [O5: `count` is the callers' (one caller, the intro cutscene); more
    /// than eight points writes beside the record: panic "shake curve too
    /// long", row V8.]
    #[doc(alias = "func_800E14F8")]
    pub fn set_curve(&mut self, shake: ShakeRef, curve: &[CurvePoint], count: i16) { todo!() }

    /// F6 [fixed]. Stops a shake (free, no position).
    #[doc(alias = "func_800E1720")]
    pub fn stop(&mut self, shake: ShakeRef) { todo!() }
}

/// F7 [fixed]. A shake's defaults: offset, decay, range (code literals), the
/// smallest factor 0 when the map has the option 0x20, else a half.
#[doc(alias = "func_800E1378")]
pub fn set_defaults<W: CameraState + ManagerWorld>(world: &mut W, shake: ShakeRef) { todo!() }

/// F8 [fixed]. Takes the first free record, or a random one
/// (`Rng::next_int_in(0, 10)`) when all ten run; sets the axis, started,
/// phase clear.
#[doc(alias = "func_800E1540")]
pub fn acquire_shake<W: CameraState + RngWorld>(world: &mut W, axis: ShakeAxis) -> ShakeRef { todo!() }

/// F9 [fixed]. The three starters: offset and decay; with the source's
/// position; with a curve (state `Curve`, the peak, the clock, the length,
/// the sign of the peak, the position when given).
#[doc(alias = "func_800E15CC")]
pub fn start_shake<W: CameraState + RngWorld>(world: &mut W, axis: ShakeAxis, amplitude: f32, decay: f32) -> ShakeRef { todo!() }
#[doc(alias = "func_800E1610")]
pub fn start_shake_at<W: CameraState + RngWorld>(world: &mut W, axis: ShakeAxis, amplitude: f32, decay: f32, position: &Vec3) -> ShakeRef { todo!() }
#[doc(alias = "func_800E1664")]
pub fn start_curve_shake<W: CameraState + RngWorld>(world: &mut W, axis: ShakeAxis, peak: f32, duration: f32, position: Option<&Vec3>, curve: &[CurvePoint], count: i16) -> ShakeRef { todo!() }

/// F10 [fixed]. Stops the ten [D: no return value].
#[doc(alias = "func_800E1748")]
pub fn stop_all_shakes<W: CameraState>(world: &mut W) { todo!() }

/// F11 [fixed]. `CameraWorld::init_shakes` (the map's load): every record
/// free, clock 0, no position, the position cleared, the defaults.
#[doc(alias = "func_800E1788")]
pub fn init_shakes<W: CameraState + ManagerWorld>(world: &mut W) { todo!() }

/// F12 [fixed]. `CameraWorld::update_shakes` (4b F29): a frame of each
/// record: a started one gets the sign of its offset and swings; a swinging
/// one ramps by its clock, or decays every other frame, flips its sign, and
/// stops below a threshold unless the decay is 1; a curve follows its curve
/// and stops at its end.
#[doc(alias = "func_800E1804")]
pub fn update_shakes<W: CameraState + ClockWorld>(world: &mut W) { todo!() }

/// F13 [fixed]. Offsets a camera's pose by every running shake, scaled by
/// the fall-off from the source (skipped when the factor is 0); a started
/// shake unsigned, the others signed. Called by `controller::update_camera`.
#[doc(alias = "func_800E1A58")]
pub fn apply_shakes(shakes: &Shakes, position: &mut Vec3, rotation: &Vec3) { todo!() }
```
