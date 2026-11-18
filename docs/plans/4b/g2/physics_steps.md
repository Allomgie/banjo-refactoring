# Plan: bt_game::subsystems::physics, the move steps (from core2/1EE4270.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11. The state struct `Physics` and
the carry: `physics.md`.

## 1. Summary

The generic locomotion of actors: a 24-bit move word holds six 4-bit
step selectors, one per row (motion, separation, route, vertical, an
empty row, walls). The runner invalidates the actor's floor record,
keeps the start position, runs the selected step of each row in order
and collects a result bit per row; a step that deletes the actor (it
fell 1000 below the map's floor) ends the run with no result. Around it:
two forms that put the actor back on a result, the speed-scaled and the
turn-then-move forms, the push-outs (point out of a cylinder, actor out
of an actor's cylinder or sphere), the obstacle slide that 4a's route
uses, and the last results (the wall normal, the end point, the floor
normal) that kinds read afterwards. The steps read and write the kind's
local block as `Motion` (5b-1's demand, Q-5b1-2). Shape: free functions
generic over the world; the step table becomes the `MoveStep` enum and
one `match` (R-4: an enum of the named entries).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8010A980` | r position, `collision_filter`; w `last_step.end`, `last_step.wall_normal`; the prop flag set, then restored | 4a `prop_flag`, `set_prop_flag`, `restore_prop_flag`; `segment_hit` (`collision.md` F3) | none | – | none | – | – | – |
| C2 | `func_8010AA54`, `func_8010AA78`, `func_8010AA9C` | r `last_step` | – | none | – | none | – | – | – |
| C3 | `func_8010AAC0` [D] | r marker radius and centre, `collision_scale`, filter, the move word's vertical selector; w position (the mover slides it), `last_step.wall_normal` on a hit; the prop flag as C1 | stage F `markers::radius`; `resolve_move` (`collision_resolve.md` F) with a local `MoverState`; bt_core `subtract`, `normalize_into`, `dot` | none | – | none | – | – | the mover state's unset bytes (contact vertices, +0x57): written before any read or never read on this path |
| C4 | `func_8010ACE0`, `func_8010AE30`, `func_8010AF8C` | r territory group and volume | 4b-1 `territory_volume_has_walls`; then C3, C5, C6 | none | – | none | – | – | – |
| C5 | `func_8010AD4C` | rw position (raised, possibly moved by the query, lowered), `previous` (raised, lowered); w `last_step.wall_normal`, `last_step.end` | stage F `markers::radius`, `collision_scale`; 4b-1 `map_ray_hit` | none | – | none | – | – | – |
| C6 | `func_8010AE9C` | as C5 | as C5 with `map_sweep_hit` (three steps, the lift as radius) | none | – | none | – | – | – |
| C7 | `func_8010AFF8`, `func_8010B040`, `func_8010B088`, `func_8010B0E0`, `func_8010B13C`, `func_8010B190` [D] | r rotation (pitch, yaw), `Motion::speed`; w position | C32; `frame_time`; bt_core `add_assign_direction`, `add_assign_xz_direction` | the angle's trap (non-finite pitch or yaw) inside the add, **after the store of `y`** (pitched forms) | – | none | – | – | – |
| C8 | `func_8010B1F4` [D], `func_8010B514` | rw `Motion::vertical`, position; w `last_step.floor_normal` | C31, `frame_time`, `min_f32`, 4b-1 `map_segment_hit`, 4a `store_floor_hit` (only with a floor record), C30 | C30's | – | none | – | – | – |
| C9 | `func_8010B330`, `func_8010B410` | w position, `last_step.floor_normal`; B330 w `Motion::vertical` | C31; B330 `segment_hit` (all providers), B410 `map_segment_hit`; `store_floor_hit`; B410 C30 | B410: C30's | – | none | – | – | – |
| C10 | `func_8010B69C` | rw position `y` | 4b-1 `ground_height_below` [D: called with the position and the actor] | none | the result is the comparison after the store (a NaN limit gives 0) | none | – | – | – |
| C11 | `func_8010B71C` | rw position, `Motion::velocity.y`, `Motion::vertical`; w `last_step.floor_normal` | C31, `frame_time`, `map_segment_hit` (the position is the segment's end and takes the hit point), `store_floor_hit` | none | – | none | – | – | – |
| C12 | `func_8010B800` | rw territory volume; w position | 4b-1 `territory_volume_at` | none | – | none | – | – | – |
| C13 | `func_8010B8A4`, `func_8010B910`, `func_8010B94C` | rw `Motion::velocity` (B8A4: `y` first), position | `frame_time`; bt_core `scale_into`, `add_assign`, `add_assign_scaled` | none | – | none | – | – | – |
| C14 | `func_8010B990` | the move word; w position (the steps), the floor record's valid byte | 4a `invalidate_floor`; per row the step (F33); 4a g3 `follow_territory`, `follow_territory_sliding` (route row) | **a selector naming no entry (row 4; a null entry; past the end of its row): panic (G8)** | – | none | any word; G8 for holes | the table `D_80124714` as `MoveStep::decode` | – |
| C15 | `func_8010BA80`, `func_8010BAEC` | rw position (restored on the condition) | C14 | C14's | – | none | – | – | – |
| C16 | `func_8010BB5C` | rw `position` | `frame_time`, `min_f32`, the random float twice when the point is on the axis (x first, then z), `set_length`, `add_assign` | none | – | none | the unused first argument (dropped) | – | – |
| C17 | `func_8010BCC8` | r the mover's `model_min_y`, `model_max_y`, `collision_scale`; the other's position, `model_radius`, `scale`; rw `position` | C16 (margin -30) | none | `model_radius` unsigned | none | – | – | – |
| C18 | `func_8010BDB0`, `func_8010C100` | r cubes, props, markers, the other's territory bit 16, both actors' `burning`; w the mover's position | 4b-1 `cubes_around`, `props_of`; `actor_of_marker`; C17 or C19; 4a `kind_has`; 4d `set_on_fire` | none | – | none | – | – | – |
| C19 | `func_8010C2D8` | r both sphere centres and radii, scales; w the mover's position | 4a `sphere_centre`, `collision_scale`; bt_core `subtract`, `length_squared`, `set_length` | none | – | none | – | – | – |
| C20 | `func_8010BF4C` [D] | w `Motion::speed`; rw rotation | 4a `turn_towards_and_animate` (animation `None`); C14 | the turn's stops (4a C4) | – | none | `max_turn` as an `int` | – | – |
| C21 | `func_8010BFA4` | rw `position` | bt_core `subtract`, `yaw_of_xz_vector`, `yaw_between_points`, `signed_angle_difference`, `copy`, `add_assign_xz_direction`, `normalize_degrees`, `length`, `cos_degrees` | the angle traps (after stores into `position`) | – | none | – | – | – |
| C22 | `func_8010C3A8` [D] | rw `Motion::speed` (scaled, restored) | C14 | C14's (the speed stays scaled: G8 panics) | – | none | – | – | – |
| C23 | `func_8010C3E8` | rw position `y` | 4b-1 `map_floor_level`; stage F `send_message` (0x4D, 1), `mark_for_deletion` | `send_message`'s (after the store of `y`) | – | none | – | – | – |
| C24 | `func_8010C460` [D], `func_8010C4AC` [D] | r sphere radius; `Motion::speed` | 4a `sphere_centre` (no centre); 4b `cheat_active` | none | – | none | – | – | – |

**Exceptions.** O6: C2 returns the vectors; C1, C3, C5, C6 return the
outcome and write `last_step` (state). The position is state of the
actor and written in place everywhere (O7: C7's pitched forms store `y`
before `x` and `z`; C21 writes `position` in the order of the original,
§9). O8: C17 and C24's callers pass the mover's own position as the
point to push while the mover is also an argument: C17 reads only the
mover's height range and scale, so the port copies the position out and
back. C5 and C6 raise and lower `previous` (the runner's copy) in place:
the float round trip can change it; nothing reads it after the wall row
(the last row), and the step keeps the `&mut`. O9: C7's stopping input is
a non-finite yaw with a pitched form; C23's is an actor that accepts
messages without a message hook.

**[D] forms.** `func_8010AFF8`, `func_8010B040`, `func_8010B088` call
C24's speed getter without an argument and `func_8010B1F4` the probe
height likewise: the actor is still in the first argument register (the
first statement), so the port passes the actor. `func_8010AAC0` calls
the prop flag's getter the same way. `func_8010BF4C` and
`func_8010C3A8` are `void` but leave the runner's result in the return
register (checked in the oracle's assembly: no write after the call), and
callers use it: the port returns `MoveResult`.

**G rows.** G8: a selector that names no step (any in row 4, the null
entry of the route row, a value past the end of a row, where the console
reads the next row's words or calls address 0) panics ("physics: move
step row R has no entry N"); a glitch candidate (Q-4b2-20, P1-22). The
DEVIATIONS row says "no caller passes such a word" (`CASE_CHECKS_W4.md`
Q-4b2-20): the 95 literal move words of the callers name no hole; the
seven non-literal sites pick one of two literals, each naming valid
steps, and the one register pass-through (`ch/factory/toxiccloud.c`)
carries its callers' literal; the word is never data-driven and never
comes through a pointer (O5: a closed domain). G9: C17 takes the height band from the mover's model
heights scaled by the other's scale and the radius from the mover's
collision scale times the other's radius and scale: reproduced as
written. G10: the fall steps (C8) add `Motion::vertical` to `y` without
the delta time while the gravity is scaled by it: reproduced.

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_80136F20`, `D_80136F30`, `D_80136F40` | `Physics::last_step: LastStep` | S7 (`physics.md`); three vectors, the padding after each is not state (O10) |
| T2 | `D_80124714` and its five rows (`D_80124690`, `D_801246B8`, `D_801246CC`, `D_801246D8`, `D_801246F4`) | `MoveStep::decode` (a `match`) | R-4 (functions of this file and of 4a's route; the entries are taken from the TU's data by the porter) |

```rust
//! `bt_game::subsystems::physics`, the move steps (plan `physics_steps.md`).
use bt_core::math::vec3::Vec3;

use crate::collision::CollisionEnv;
use crate::collision_resolve::{MoverState, ResolveEnv};
use crate::iface::traits::PhysicsState;
use crate::standins2::*;

/// T1 [fixed: S7's third field]. The results of the last wall and floor
/// tests, for the kinds to read after a move.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastStep {
    /// `D_80136F20`: where the last wall test ended (the hit point, or the
    /// tested end).
    pub end: Vec3,
    /// `D_80136F30`: the normal of the last wall hit.
    pub wall_normal: Vec3,
    /// `D_80136F40`: the normal of the last floor hit.
    pub floor_normal: Vec3,
}
```

## 4. Types (ids T)

```rust
/// T3 [fixed, Q-5b1-2 option (a)]. The local block (+0x18, 0x20 bytes) of
/// every actor the move steps move: eight floats. The kind keeps it as its
/// local-block state or embeds it (5-0's `KindState`); the caller copies it
/// out, passes it and stores it back (4a §4.6).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// +0x18: no step reads it (the kinds' anchor, 5b-1; the eggs' last
    /// move, 4c-6: P4-05, Q-4c6-19).
    pub anchor: Vec3,
    /// +0x24: the forward speed of the motion row (per frame or per
    /// second, by the step).
    pub speed: f32,
    /// +0x28: added by the velocity steps.
    pub velocity: Vec3,
    /// +0x34: the fall steps' vertical speed (added per frame), the
    /// gravity of the vertical-velocity and integrating steps (Q-4b2-21).
    pub vertical: f32,
}

impl Motion {
    /// The block's size.
    pub const SIZE: usize = 0x20;
}

/// T4 [fixed]. The move word: six 4-bit selectors, row `r` in bits
/// `4r + 3 .. 4r`; the bits above 23 are not read. Callers name their words
/// as constants (wave 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveSteps(pub u32);

impl MoveSteps {
    /// The rows, in the order they run.
    pub const ROWS: usize = 6;
    /// The selector of a row (0: none).
    pub fn selector(self, row: usize) -> u32 { todo!() }
    /// F5's radius choice: the vertical row (bits 15..12) names `Fall`,
    /// `VerticalVelocity`, `SlowFall` or `SnapToFloor` (raw selectors; a
    /// hole is not one of them).
    pub fn follows_ground(self) -> bool { todo!() }
}

/// T5 [fixed]. The result bits of a move: a step's 1 shifted by its row.
/// The motion row's steps never answer 1, row 4 has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveResult(pub u32);

impl MoveResult {
    pub const NONE: MoveResult = MoveResult(0);
    /// Row 1: a separation step pushed the actor out of another (Q-4b2-18).
    pub const BUMPED_ACTOR: MoveResult = MoveResult(0x2);
    /// Row 2: the route step put the actor back or its route ended.
    pub const ROUTE_BLOCKED: MoveResult = MoveResult(0x4);
    /// Row 3: the vertical step hit or held the floor (or the cap).
    pub const LANDED: MoveResult = MoveResult(0x8);
    /// Row 5: the wall step hit.
    pub const HIT_WALL: MoveResult = MoveResult(0x20);
    /// Any of the bits.
    pub fn any(self, bits: MoveResult) -> bool { todo!() }
    /// All of the bits.
    pub fn all(self, bits: MoveResult) -> bool { todo!() }
}

/// T6 [fixed]. What a step answers: 0, 1, or -1 (the actor was deleted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    Nothing,
    Hit,
    Deleted,
}

/// T7 [preferred]. The heading of the forward steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// The yaw only (in the XZ plane).
    Flat,
    /// Pitch and yaw.
    Pitched,
    /// The negated pitch and the yaw.
    PitchedInverted,
}

/// T8 [fixed, R-4]. The steps of the table, by row. `timed`: the length is
/// scaled by the frame's delta time. `walled_only`: the test runs only in a
/// territory volume with walls (or without a territory).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveStep {
    // Row 0, motion.
    Forward { heading: Heading, timed: bool },
    AddVelocity { timed: bool },
    IntegrateVelocity,
    // Row 1, separation.
    SeparateCylinder,
    SeparateSphere,
    // Row 2, route.
    FollowVolumes,
    StayInTerritory,
    StayInTerritorySliding,
    // Row 3, vertical.
    Fall,
    SnapToFloor,
    LiftOntoFloor,
    SlowFall,
    CapBelowGround,
    VerticalVelocity,
    // Row 5, walls.
    WallSegment,
    WallSphere { walled_only: bool },
    WallRay { walled_only: bool },
    WallSweep { walled_only: bool },
}

impl MoveStep {
    /// T2. The step of a row's selector (1 to 15; 0 is none and not asked).
    /// Panics for a hole (G8).
    pub fn decode(row: usize, selector: u32) -> MoveStep { todo!() }
}
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_8010A980` | `wall_segment_step` | ported | C1 | fixed |
| F2 | `func_8010AA54` | `last_wall_normal` (R-up on `PhysicsWorld`) | ported, O6 | C2 | fixed |
| F3 | `func_8010AA78` | `last_step_end` (R-up on `PhysicsWorld`) | ported, O6 | C2 | fixed |
| F4 | `func_8010AA9C` | `last_floor_normal` | ported, O6 (no caller) | C2 | fixed |
| F5 | `func_8010AAC0` [D] | `wall_sphere_step` | ported | C3 | fixed |
| F6 | `func_8010ACE0`, `func_8010AE30`, `func_8010AF8C` | `in_walled_volume` | merged: the three guards become one test and the `walled_only` arms of F33 | C4 | fixed |
| F7 | `func_8010AD4C` | `wall_ray_step` | ported | C5 | fixed |
| F8 | `func_8010AE9C` | `wall_sweep_step` | ported | C6 | fixed |
| F9 | `func_8010AFF8`, `func_8010B040`, `func_8010B088`, `func_8010B0E0`, `func_8010B13C`, `func_8010B190` [D] | `forward_step` | merged (one body, `Heading` and `timed`) | C7 | preferred |
| F10 | `func_8010B1F4` [D] | `fall_step` | ported | C8 | fixed |
| F11 | `func_8010B330` | `snap_to_floor_step` | ported | C9 | fixed |
| F12 | `func_8010B410` | `lift_onto_floor_step` | ported | C9 | fixed |
| F13 | `func_8010B514` | `slow_fall_step` | ported | C8 | fixed |
| F14 | `func_8010B69C` | `cap_below_ground_step` | ported | C10 | fixed |
| F15 | `func_8010B71C` | `vertical_velocity_step` | ported | C11 | fixed |
| F16 | `func_8010B800` | `follow_volumes_step` | ported | C12 | fixed |
| F17 | `func_8010B8A4` | `integrate_velocity_step` | ported | C13 | fixed |
| F18 | `func_8010B910`, `func_8010B94C` | `add_velocity_step` | merged (`timed`) | C13 | preferred |
| F19 | `func_8010B990` | `move_actor` (R-up on `PhysicsWorld`, 5b-1's name) | ported | C14 | fixed |
| F20 | `func_8010BA80` | `move_actor_or_stay` (R-up) | ported | C15 | fixed |
| F21 | `func_8010BAEC` | `move_actor_keep_if_all` (R-up) | ported | C15 | fixed |
| F22 | `func_8010BB5C` | `push_point_out_of_cylinder` | ported (the unused actor dropped) | C16 | fixed |
| F23 | `func_8010BCC8` | `push_out_of_actor_cylinder` | ported | C17 | fixed |
| F24 | `func_8010BDB0` | `separate_cylinder_step` | ported | C18 | fixed |
| F25 | `func_8010BF4C` [D] | `turn_and_move` (R-up) | ported, returns the result | C20 | fixed |
| F26 | `func_8010BFA4` | `slide_out_of_circle` (`PhysicsWorld`, interface F26) | ported (no world) | C21 | fixed |
| F27 | `func_8010C100` | `separate_sphere_step` | ported | C18 | fixed |
| F28 | `func_8010C2D8` | `push_out_of_actor_sphere` | ported | C19 | fixed |
| F29 | `func_8010C3A8` [D] | `move_actor_scaled` (R-up) | ported, returns the result | C22 | fixed |
| F30 | `func_8010C3E8` | `delete_if_fallen` | ported | C23 | fixed |
| F31 | `func_8010C460` [D] | `probe_height` | ported | C24 | fixed |
| F32 | `func_8010C4AC` [D] | `step_speed` | ported | C24 | fixed |
| F33 | – | `run_step` | helper: the table's call, one `match` over `MoveStep` | C14 | preferred |
| F34 | – | `first_pushing_actor` | helper: the cube and prop scan F24 and F27 share | C18 | preferred |
| F35 | – | `spread_fire` | helper: the burning test F24 and F27 share | C18 | preferred |

Counts: 40 originals; planned 32 items from them, merged 8 (F6 two, F9
five, F18 one), split 0, deferred 0, dropped 0; 3 helpers.

```rust
/// What this unit needs.
pub trait StepsEnv: PhysicsState + ResolveEnv + StepCalls + FireCalls + RouteCalls {}

/// F1. A segment 4 above the previous and the current position (all
/// providers, the actor's filter, the actor's own prop flagged meanwhile);
/// the end and the normal into `last_step`.
pub fn wall_segment_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, previous: &Vec3) -> StepOutcome { todo!() }
/// F2.
pub fn last_wall_normal<W: PhysicsState>(world: &W) -> Vec3 { todo!() }
/// F3.
pub fn last_step_end<W: PhysicsState>(world: &W) -> Vec3 { todo!() }
/// F4.
pub fn last_floor_normal<W: PhysicsState>(world: &W) -> Vec3 { todo!() }
/// F5. The mover from the previous to the current position (radius: the
/// marker's radius times 0.6 or 0.5 times the collision scale, by
/// `follows_ground`; lift: the larger of 1.25 radius and the marker
/// centre's `y`); a hit whose normal faces the move by less than 20
/// degrees does not count unless the mover is stuck.
pub fn wall_sphere_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, previous: &Vec3, steps: MoveSteps) -> StepOutcome { todo!() }
/// F5's state: the step's `MoverState` (no tracker, no hooks; the filter),
/// handed to the mover as `MoverAt::Local(&mut state)` (APPLY_DECISIONS #8).
fn step_mover<W: StepsEnv>(world: &mut W, actor: ActorIndex, steps: MoveSteps) -> MoverState<W> { todo!() }
/// F6. True without a territory or in a volume with walls.
pub fn in_walled_volume<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> bool { todo!() }
/// F7. Both points raised by the lift (collision scale times 0.666 marker
/// radius), the map's ray of that length, both lowered.
pub fn wall_ray_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, previous: &mut Vec3) -> StepOutcome { todo!() }
/// F8. As F7 with the map's sweep (three steps, the lift as radius).
pub fn wall_sweep_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, previous: &mut Vec3) -> StepOutcome { todo!() }
/// F9. The position advanced by the step speed (times the delta time when
/// timed) along the heading.
pub fn forward_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &Motion, heading: Heading, timed: bool) -> StepOutcome { todo!() }
/// F10. Ray from the probe height above to at least 200 below; a hit
/// lands; otherwise gravity 1200 per second, the fall, the fallen test.
pub fn fall_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion) -> StepOutcome { todo!() }
/// F11. Ray from the probe height above to 100 below (all providers); a hit lands.
pub fn snap_to_floor_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion) -> StepOutcome { todo!() }
/// F12. Ray to 200 below; below the floor: lifted to 1 above it; then the fallen test.
pub fn lift_onto_floor_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome { todo!() }
/// F13. As F10 with gravity 300 per second applied first and a rebound speed of -50 below the floor.
pub fn slow_fall_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion) -> StepOutcome { todo!() }
/// F14. `y` at most 130 below the ground height under the position.
pub fn cap_below_ground_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome { todo!() }
/// F15. `y` by the vertical velocity, the map's segment to the new
/// position; a hit stops both velocity and gravity.
pub fn vertical_velocity_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion) -> StepOutcome { todo!() }
/// F16. With a territory: the volume the position is in from the current
/// one; none: back to the start position.
pub fn follow_volumes_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, previous: &Vec3) -> StepOutcome { todo!() }
/// F17. `velocity.y` by the gravity times the delta time, then the position by the velocity times the delta time.
pub fn integrate_velocity_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion) -> StepOutcome { todo!() }
/// F18. The position by the velocity (times the delta time when timed).
pub fn add_velocity_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &Motion, timed: bool) -> StepOutcome { todo!() }
/// F19. The steps of the word, in row order; `NONE` when a step deleted the actor.
pub fn move_actor<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps) -> MoveResult { todo!() }
/// F20. F19; the position put back if the result has any of `undo_on`.
pub fn move_actor_or_stay<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, undo_on: MoveResult) -> MoveResult { todo!() }
/// F21. F19; the position put back unless the result has all of `keep_on`.
pub fn move_actor_keep_if_all<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, keep_on: MoveResult) -> MoveResult { todo!() }
/// F22. A point inside the cylinder (from `base.y + margin` to `base.y +
/// height`, the radius) moves out horizontally by at most 400 per second;
/// on the axis in a random direction.
pub fn push_point_out_of_cylinder<W: StepsEnv>(world: &mut W, position: &mut Vec3, base: &Vec3, height: f32, margin: f32, radius: f32) -> bool { todo!() }
/// F23. F22 with the other actor's cylinder (G9); false for a radius of 0.
pub fn push_out_of_actor_cylinder<W: StepsEnv>(world: &mut W, actor: ActorIndex, position: &mut Vec3, other: ActorIndex) -> bool { todo!() }
/// F24. Out of the first actor nearby that is solid to actors and whose cylinder holds the actor.
pub fn separate_cylinder_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome { todo!() }
/// F25. The speed set, a turn towards `target` by at most `max_turn`, then F19.
pub fn turn_and_move<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, target: &Vec3, speed: f32, max_turn: i32, steps: MoveSteps) -> MoveResult { todo!() }
/// F26. A point that moved into a circle is placed beside it and slides
/// along it by the move's length times the cosine of the turn; no move:
/// back to `previous`, false.
pub fn slide_out_of_circle(position: &mut Vec3, previous: &Vec3, centre: &Vec3, radius: f32) -> bool { todo!() }
/// F27. As F24 with spheres (the actor's radius 0.7 of its sphere, scaled).
pub fn separate_sphere_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome { todo!() }
/// F28. The actor moved out of the other's sphere, 4 beyond touching.
pub fn push_out_of_actor_sphere<W: StepsEnv>(world: &mut W, actor: ActorIndex, centre: &Vec3, radius: f32, other: ActorIndex) -> bool { todo!() }
/// F29. F19 with the speed scaled for the move.
pub fn move_actor_scaled<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, speed_scale: f32) -> MoveResult { todo!() }
/// F30. Below 1000 under the map's floor: held there; deleted unless the
/// kind answers message 0x4D with more than 0.
pub fn delete_if_fallen<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> bool { todo!() }
/// F31. The larger of 60 and 0.666 of the sphere's radius.
pub fn probe_height<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> f32 { todo!() }
/// F32. The speed, 1.5 times with cheat 8 on (4b-4's `Cheat::SUPERBADDY`
/// (P), Q-4b2-23, P4-07).
pub fn step_speed<W: StepsEnv>(world: &mut W, motion: &Motion) -> f32 { todo!() }
/// F32's cheat, under 4b-4's name.
pub const STEP_SPEED_CHEAT: crate::iface::types::Cheat = crate::iface::types::Cheat::SUPERBADDY;
/// F33. One step: `previous` is the run's start position, `results` what
/// the earlier rows answered (the sliding route step reads `BUMPED_ACTOR`).
fn run_step<W: StepsEnv>(world: &mut W, actor: ActorIndex, motion: &mut Motion, step: MoveStep, previous: &mut Vec3, steps: MoveSteps, results: MoveResult) -> StepOutcome { todo!() }
/// F34. The cubes around the position, their marker props with an actor
/// other than this one, in order; the first other for which `push` moved
/// the actor (then F35).
fn first_pushing_actor<W: StepsEnv>(world: &mut W, actor: ActorIndex, push: &mut dyn FnMut(&mut W, ActorIndex, MarkerId) -> bool) -> bool { todo!() }
/// F35. A burning other sets a non-burning actor on fire (if its kind
/// can burn), or the burning actor the other.
fn spread_fire<W: StepsEnv>(world: &mut W, actor: ActorIndex, other: ActorIndex, other_marker: MarkerId) { todo!() }
```

## 6. The cut

File `subsystems/physics/steps.rs` (F1 to F21, F29 to F35, the types) and
`subsystems/physics/separation.rs` (F22 to F28). `MoveStep::decode` is
the only place that knows the selectors. F5's `MoverState` is a value of
`collision_resolve.md`'s type with `refresh: None` (the change that
plan records).

## 7. Idioms

- The rows are pointers to arrays of different lengths; a row past its
  array reads the next array's words. `decode` panics instead (G8).
- `func_8010B910` is a matching form (constant masks of 0); it adds the
  velocity to the position and returns 0.
- `func_8010BA80` and `func_8010BAEC` carry matching copies of the result.
- The territory group and volume are read through 4a's views (both
  stored plus one, -1 for none) where the C shifts the word.
- The actor's +0x70 halfword and +0x74 byte are read as the words' bits
  16 and 24 (big-endian views).
- F22's random direction: the first draw is `x`, the second `z`; the
  first is also stored in the distance (unused afterwards).

## 8. Names (ids N)

L1: the fields this unit touches.

| Id | Field | Name | Owner / source |
|---|---|---|---|
| N1 | actor +0x14 | `collision_filter` | 4a group 2 |
| N2 | actor +0x18 to +0x37 | `Motion` (local block) | this unit (Q-5b1-2) |
| N3 | actor +0x44, +0x48 | `rotation.x` (pitch), `rotation.y` (yaw) | stage F |
| N4 | actor +0x62 | `model_radius` (read unsigned) | 4a group 1 |
| N5 | actor +0x70 bits 31..25, 9..4 | `territory_group()`, `territory_volume()`, `set_territory_volume` | 4a group 3 |
| N6 | actor +0x70 bit 16 | **`solid_to_actors()`** (NEW; R-bit: no view decided on it) | this unit |
| N7 | actor +0x74 bit 24 | `burning()` | 5b-1 (provisional), setter 4d |
| N8 | actor +0x88, +0x8A | `model_min_y`, `model_max_y` | 4a group 1 |
| N9 | actor +0x8E, +0x92, +0x38 | `floor`, `collision_scale()`, `scale` | stage F, 4a group 3 |
| N10 | marker +0x20 | `centre.y` | stage F |
| N11 | `D_80136F20` to `D_80136F40` | `LastStep` (`end`, `wall_normal`, `floor_normal`) | this unit |
| N12 | the move word, its rows, result bits | `MoveSteps`, `MoveStep`, `MoveResult` | this unit (5b-1's names kept) |

## 9. For the specification and the adapter

- Thresholds: F5's facing test (`dot > -cos 20°`: the hit is dropped;
  equality keeps it); F14 (`y < limit` keeps `y`; the result is `limit ==
  y` after the store); F22 (`y < base + margin`, `base + height < y`,
  `radius² < distance²`: each outside; equality inside; distance 0: the
  random direction); F28 (`distance² < (r + R)²`); F30 (`y < floor -
  1000`; the reply `> 0` keeps the actor); F31 (`height < 60` gives 60:
  a NaN radius gives NaN); F12 (`y < end.y`).
- The order of the position's stores: C7 (`y`, then `x`, `z` in the
  pitched forms), C21 (`position` is set to the centre, moved out, moved
  along, then `y` restored to `previous.y`).
- The adapter maps the local block's eight floats to `Motion` and the
  move word as it is; `LastStep` to the three symbols.
- G8: a unit test per hole (row 4; the route row's null entry; a
  selector past a row's end).
- The runner's start copy is the one the route steps put the actor back
  to; F20 and F21 keep their own copy.

## 10. Considered and rejected

- A trait object per step or a table of `fn` pointers: R-4 asks for an
  enum and a `match`; the holes become panics in one place.
- A view `KindState::motion()` instead of `&mut Motion` (Q-5b1-2's
  option (b)): 5-0's to decide; the steps reach no local block other
  than the mover's except through the fall test's message (Q-4b2-19).
- Six forward functions: one body with `Heading` and `timed` (the
  products are commutative in IEEE arithmetic, so `dt * speed` and
  `speed * dt` agree).

## 11. Open questions

- **Q-4b2-18 (against 5b-1, walker.md and flyer.md).** The result bit of
  row `r` is `1 << r`: the separation steps (actor bumped) answer 0x2,
  0x4 is the route row (the actor put back by its territory or its
  route's end). 5b-1 names 0x4 `BUMPED_ACTOR`. Options: (a)
  `BUMPED_ACTOR` 0x2, `ROUTE_BLOCKED` 0x4 (planned); (b) keep 5b-1's
  value under a new name. Recommended (a); 5b-1 rechecks its tests of
  0x4 (the flyer's "blocked by a wall or an actor").
  **Answered (2026-11-18, P2-157):** (a): the result bit of row `r` is
  bit `r` (`BUMPED_ACTOR` 0x2, `ROUTE_BLOCKED` 0x4); 5b-1 reads the bits
  so (`wave5/plans/5b-1/walker.md`, `flyer.md`).
- **Q-4b2-19 (against 5b-1 Q-5b1-2 and 5-0).** With `Motion` copied out,
  the fall test (F30) sends message 0x4D to the mover's kind before the
  copy is stored back. Kinds that answer 0x4D include the walker library
  (`su/coaster.c`) and the flyer (`su/coaster/fly.c`), by a state change.
  Options: (a) accept: the hook sees the block as before the move and
  its writes to the block are overwritten by the store-back (5b-1 checks
  that its 0x4D handlers do not touch the block); (b) R-view
  (`KindState::motion()`), no copy. Recommended (a).
  **Answered (2026-11-18, P2-158):** (a): the copy stays; 5b-1 checks
  that its handlers of message 0x4D do not touch the block (`walker.md`,
  `flyer.md`).
- **Q-4b2-20 (glitch candidate, G8).** Holes in the step table panic.
  Options: (a) panic (planned); (b) reproduce reading the next row's
  words. Recommended (a): no literal move word of the callers names a
  hole; 31 words built at run time are not checked.
  **Answered (2026-11-18, P1-22):** (a): panic with G8's unique message
  and a DEVIATIONS row marked as a glitch candidate; the case check
  closes the domain (no caller passes such a word; the "31" is 7 local
  sites and one register pass-through, all literal in origin).
- **Q-4b2-21 (against 5b-1's `Motion`).** +0x34 is the fall steps'
  per-frame vertical speed and the gravity of the velocity steps; 5b-1
  calls it `vertical_acceleration`. Options: (a) `vertical` (planned);
  (b) 5b-1's name. Recommended (a).
  **Answered (2026-11-18, P2-159):** (a), `vertical`; 5b-1 takes the
  name.
- **Q-4b2-22 (demand on 4a group 3, F22 and F23 of `navigation.md`).**
  The route row calls `follow_territory(actor, fallback)` and
  `follow_territory_sliding(actor, fallback, reset_at_once)` with the
  run's start position; `reset_at_once` is bit 0x2 (`BUMPED_ACTOR`) of
  the result so far (the original's fourth argument is the accumulated
  mask, tested with 2). Recommended: 4a's signatures as planned; the
  runner passes `results.any(BUMPED_ACTOR)`.
  **Answered (2026-11-18, P4-01):** 4a group 3 keeps both signatures
  (`4a/g3/navigation.md` F22, F23); the runner passes
  `results.any(MoveResult::BUMPED_ACTOR)`.
- **Q-4b2-23 (names, demand on 4b-4).** `cheat_active(8)` makes the step
  speed 1.5 times; 4b-4 names cheat 8 (`STEP_SPEED_CHEAT` is a
  placeholder constant here).
  **Answered (2026-11-18, P4-07):** 4b-4 names cheat 8
  `Cheat::SUPERBADDY` (P) (`4b/g4/cheats.md`, by `gameflags.h`'s order of
  the "active" flags, as its other cheats); F32 uses it.
- **N6 (R-bit, against 4a's flag table).** Territory bit 16 marks an
  actor that others are pushed out of; named `solid_to_actors` here,
  for 4a's table.

## 12. Checks

- [x] The C of all 40 functions read in full; each appears once in §5.
- [x] Contract complete; stop points (C7, C21, C23, G8) and the alias
      effects (O8: C17's position, C5's `previous`) named.
- [x] Thresholds with specials (§9).
- [x] Pointers into tables: the step table (T2, an enum).
- [x] Closed sets: `MoveStep`, `Heading`, `StepOutcome`.
- [x] `&mut` outputs: the position and `Motion` (state), `previous` (C5).
- [x] No duplicate type (`Motion`, `MoveSteps`, `MoveResult` exist only
      in 5b-1's plan as demands).
- [x] One representation per concept.
- [x] No function over 80 lines; `run_step` takes seven parameters
      (the table's four plus the motion, the step and the world).
- [x] Repeated blocks: F34, F35.
- [x] No placeholder name (`STEP_SPEED_CHEAT` is 4b-4's `SUPERBADDY`, Q-4b2-23).
- [x] No initialised data (the table's entries are not written here).
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
