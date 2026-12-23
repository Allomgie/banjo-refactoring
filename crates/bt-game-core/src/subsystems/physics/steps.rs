//! The move steps: the table of six rows of steps that move an actor
//! (`core2/1EE4270.c`, `func_8010B990` and its neighbours; plan
//! `g2/physics_steps.md`).
//!
//! The records `g2/physics_steps.md` T1 to T5 are wave 4b's step K0-D's:
//! [`LastStep`] is the state of the last wall and floor tests
//! ([`Physics::last_step`](super::Physics::last_step)); [`Motion`], [`MoveSteps`]
//! and [`MoveResult`] are the arguments and the result of the move methods of
//! [`PhysicsWorld`].
//!
//! # Part `rest_physics_steps_a`
//!
//! The first part of the plan's rest ports the wall steps, the three readers
//! of the last results and the lowest vertical step:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010A980` | [`wall_segment_step`] (F1) |
//! | `func_8010AA54` | [`last_wall_normal`] (F2) |
//! | `func_8010AA78` | [`last_step_end`] (F3) |
//! | `func_8010AA9C` | [`last_floor_normal`] (F4) |
//! | `func_8010ACE0`, `func_8010AE30`, `func_8010AF8C` | [`in_walled_volume`] (F6; the guard of the three walled forms, see below) |
//! | `func_8010AD4C` | [`wall_ray_step`] (F7) |
//! | `func_8010AE9C` | [`wall_sweep_step`] (F8) |
//! | `func_8010B69C` | [`cap_below_ground_step`] (F14) |
//!
//! # Part `rest_physics_steps_b`
//!
//! The second part ports the steps of the motion, separation, route and
//! vertical rows, the runner and the helpers they share (the separation
//! functions of the plan's F22 to F28 are in [`separation`](super::separation)):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010AFF8`, `func_8010B040`, `func_8010B088`, `func_8010B0E0`, `func_8010B13C`, `func_8010B190` | [`forward_step`] (F9; one body for the six forms: [`Heading`] and `timed`) |
//! | `func_8010B1F4` | [`fall_step`] (F10) |
//! | `func_8010B330` | [`snap_to_floor_step`] (F11) |
//! | `func_8010B410` | [`lift_onto_floor_step`] (F12) |
//! | `func_8010B514` | [`slow_fall_step`] (F13) |
//! | `func_8010B71C` | [`vertical_velocity_step`] (F15) |
//! | `func_8010B800` | [`follow_volumes_step`] (F16) |
//! | `func_8010B8A4` | [`integrate_velocity_step`] (F17) |
//! | `func_8010B910`, `func_8010B94C` | [`add_velocity_step`] (F18; `timed`) |
//! | `func_8010B990` | [`move_actor`] (F19) with its table [`MoveStep::decode`] and the runner's step `run_step` (F33) |
//! | `func_8010BA80`, `func_8010BAEC` | [`move_actor_or_stay`], [`move_actor_keep_if_all`] (F20, F21) |
//! | `func_8010C3A8` | [`move_actor_scaled`] (F29) |
//! | `func_8010C3E8` | [`delete_if_fallen`] (F30) |
//! | `func_8010C460` | [`probe_height`] (F31) |
//! | `func_8010C4AC` | [`step_speed`] (F32) |
//!
//! The helpers of the separation steps (`first_pushing_actor`, F34, and
//! `spread_fire`, F35) are here too: both the cylinder and the sphere form
//! use them.
//!
//! # Part `rest_physics_steps_c`
//!
//! The last part ports the sphere wall step and its guarded form:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010AAC0` | [`wall_sphere_step`] (F5; with the helper `step_mover`) |
//! | `func_8010ACE0` | [`in_walled_volume`] (part a) and then [`wall_sphere_step`]: the `walled_only` arm of `MoveStep::WallSphere` in `run_step` |
//!
//! The sphere step moves the actor with the collision mover
//! ([`resolve_move`], `g2/collision_resolve.md`) on a [`MoverState`] of its
//! own ([`MoverAt::Local`]): no ground tracker and no hooks, only the lift,
//! the radius and the actor's collision filter. `run_step`'s arm for it uses
//! the move word (`steps`): the vertical row decides the radius factor
//! ([`MoveSteps::follows_ground`]).
//!
//! Equivalence decisions of the part:
//!
//! * `func_8010AAC0` is a function of one body in the original that builds
//!   the mover's state in its frame: the state's fields the function does not
//!   write (the contact vertices, the byte at +0x57) are written by the mover
//!   before anything reads them, so [`MoverState::default`] stands for them.
//! * The mover moves the actor's position through a pointer; the port hands
//!   it a copy of the position and stores the copy back (as the other wall
//!   steps do). The move (`position` less `previous`) is taken before the
//!   mover runs: the mover pushes `previous` out of the geometry in place.
//! * `previous` is `&mut` where the plan's F5 has `&`: the mover writes it
//!   (see [`wall_sphere_step`]).
//! * The original reads the marker's centre `y` (+0x20) as a halfword and
//!   converts it to a float for the lift's comparison; the port reads
//!   `centre.y` the same way.
//! * `func_8010ACE0` is the guard ([`in_walled_volume`]) in front of the
//!   step; the table's selector 3 is that form, selector 2 the plain one.
//!
//! The table `D_80124714` and its five rows are [`MoveStep::decode`]: a
//! `match` of the row and the selector, the one place that knows the
//! selectors (R-4). A selector that names no step panics (G8: the console
//! calls address 0 or reads the next row's words).
//!
//! Original globals: `D_80136F20`, `D_80136F30` and `D_80136F40` are
//! [`Physics::last_step`](super::Physics::last_step).
//!
//! Equivalence decisions:
//!
//! * The three walled forms `func_8010ACE0`, `func_8010AE30` and
//!   `func_8010AF8C` run a wall test only for an actor without a territory or
//!   in a territory volume that asks for it; the guard is the one function
//!   [`in_walled_volume`], and the table's walled arms call it before the
//!   test (`run_step`, the plan's F33). The guards of the three originals
//!   are the same code, so one body stands for all.
//! * A step that writes the actor's position (`func_8010AD4C`,
//!   `func_8010AE9C`) hands the position to the query as a copy and stores
//!   the copy back: the original passes the address of the actor's position,
//!   which the query may move (to the hit point). The raise and the lowering
//!   of `previous` and of the position are float additions and subtractions
//!   of the same lift, in the original's order, so the round trip is
//!   reproduced.
//! * The wall normal (`D_80136F30`) is passed to the query as a copy and
//!   stored back after it: a query that leaves it alone leaves it as it was.
//! * `func_8010A980`, `func_8010AD4C` and `func_8010AE9C` read the actor's
//!   collision filter as the mask of triangle flags the query skips.
//! * `func_8010B69C` calls the ground query `func_800BED50` with the position
//!   and the actor (\[D\]: the callee takes the position alone, the second
//!   word is left over in the argument register); the port passes the
//!   position.
//! * The local block (+0x18 to +0x37) of the actor is [`Motion`], which the
//!   caller copies out of the kind's state and back (Q-5b1-2): the steps take
//!   it as an argument. The original's hook for message 0x4D (the fallen test)
//!   sees the block as it was before the move (Q-4b2-19).
//! * The floor steps pass the last floor normal (`D_80136F40`) to the query as
//!   a copy and store back what the query left, hit or not, as the wall steps
//!   do with the wall normal. The vertical velocity step moves the actor's `y`
//!   first and casts to the actor's own position, which the query may move to
//!   the hit point (the port copies it out and in).
//! * The original calls `func_8010C4AC` and `func_8010C460` without an
//!   argument (\[D\]): the actor is still in the argument register, so the
//!   port passes it ([`step_speed`] the local block).
//! * The step table is initialised data in the build (function pointers);
//!   [`MoveStep::decode`] names the steps by their selectors, a table of
//!   functions of this module and of 4a's route.

use super::PhysicsState;
use super::separation::{separate_cylinder_step, separate_sphere_step};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::floor::{invalidate_floor, store_floor_hit};
use crate::actors::framework::kind::{KindFlag, kind_has};
use crate::actors::framework::kit::find::markers_in_cube;
use crate::actors::framework::kit::route::{follow_territory, follow_territory_sliding};
use crate::actors::framework::local::KindState;
use crate::actors::framework::markers::{
    MarkerId, clear_prop_flag, prop_flag, radius, replace_prop_flag,
};
use crate::actors::framework::messages::{Message, send_message};
use crate::actors::framework::metrics::sphere_centre;
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, EngineWorld, ModelWorld, PhysicsWorld, SceneWorld, SpatialWorld,
};
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::collision::mover::{MoverAt, MoverState, ResolveEnv, resolve_move};
use crate::subsystems::effects::EffectsWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::scalar::min_f32;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_direction, add_assign_scaled, add_assign_xz_direction, dot,
    normalize_into, scale_into, subtract,
};

/// T1 \[fixed: S7's third field\]. The results of the last wall and floor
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

/// T3 \[fixed, Q-5b1-2 option (a)\]. The local block (+0x18, 0x20 bytes) of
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

/// `Motion` is the local block's state of every kind the steps move (5-0's
/// R-motion, D-W5-60): the kind reaches it with `local_mut::<W, Motion>`.
impl KindState for Motion {}

/// T4 \[fixed\]. The move word: six 4-bit selectors, row `r` in bits
/// `4r + 3 .. 4r`; the bits above 23 are not read. Callers name their words
/// as constants (wave 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveSteps(pub u32);

impl MoveSteps {
    /// The rows, in the order they run.
    pub const ROWS: usize = 6;

    /// The selector of a row (0: none): the four bits `4 * row + 3 .. 4 * row`
    /// of the word.
    pub fn selector(self, row: usize) -> u32 {
        (self.0 >> (4 * row)) & 0xF
    }

    /// F5's radius choice: whether the vertical row (bits 15 to 12) names
    /// [`MoveStep::Fall`], [`MoveStep::VerticalVelocity`],
    /// [`MoveStep::SlowFall`] or [`MoveStep::SnapToFloor`] (the raw
    /// selectors 1, 3, 5 and 6; a selector that names no step is not one of
    /// them).
    pub fn follows_ground(self) -> bool {
        matches!(self.selector(VERTICAL_ROW), 1 | 3 | 5 | 6)
    }
}

/// The row of the vertical steps (bits 15 to 12 of the move word).
const VERTICAL_ROW: usize = 3;

/// T5 \[fixed\]. The result bits of a move: a step's 1 shifted by its row.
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

    /// Whether any of the bits is set.
    pub fn any(self, bits: MoveResult) -> bool {
        self.0 & bits.0 != 0
    }

    /// Whether all of the bits are set.
    pub fn all(self, bits: MoveResult) -> bool {
        self.0 & bits.0 == bits.0
    }
}

/// T6 \[fixed\]. What a step answers: 0, 1, or -1 (the actor was deleted).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// 0: the step found nothing to report.
    Nothing,
    /// 1: the step hit (the result bit of its row is set).
    Hit,
    /// -1: the step deleted the actor; the run ends with no result.
    Deleted,
}

impl StepOutcome {
    /// 1 for a hit, 0 for none: the answer of a test that cannot delete.
    pub(super) fn of_hit(hit: bool) -> StepOutcome {
        if hit {
            StepOutcome::Hit
        } else {
            StepOutcome::Nothing
        }
    }
}

/// T7 \[preferred\]. The heading of the forward steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// The yaw only (in the XZ plane).
    Flat,
    /// Pitch and yaw.
    Pitched,
    /// The negated pitch and the yaw.
    PitchedInverted,
}

/// T8 \[fixed, R-4\]. The steps of the table, by row. `timed`: the length is
/// scaled by the frame's delta time. `walled_only`: the test runs only in a
/// territory volume with walls (or without a territory).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveStep {
    // Row 0, motion.
    /// `func_8010B040`, `func_8010AFF8`, `func_8010B088`, `func_8010B0E0`,
    /// `func_8010B13C` and `func_8010B190`: [`forward_step`].
    Forward { heading: Heading, timed: bool },
    /// `func_8010B910` and `func_8010B94C`: [`add_velocity_step`].
    AddVelocity { timed: bool },
    /// `func_8010B8A4`: [`integrate_velocity_step`].
    IntegrateVelocity,
    // Row 1, separation.
    /// `func_8010BDB0`: `separate_cylinder_step`.
    SeparateCylinder,
    /// `func_8010C100`: `separate_sphere_step`.
    SeparateSphere,
    // Row 2, route.
    /// `func_8010B800`: [`follow_volumes_step`].
    FollowVolumes,
    /// `_subaddierouteDll_entrypoint_8`: `follow_territory`.
    StayInTerritory,
    /// `_subaddierouteDll_entrypoint_9`: `follow_territory_sliding`.
    StayInTerritorySliding,
    // Row 3, vertical.
    /// `func_8010B1F4`: [`fall_step`].
    Fall,
    /// `func_8010B330`: [`snap_to_floor_step`].
    SnapToFloor,
    /// `func_8010B410`: [`lift_onto_floor_step`].
    LiftOntoFloor,
    /// `func_8010B514`: [`slow_fall_step`].
    SlowFall,
    /// `func_8010B69C`: [`cap_below_ground_step`].
    CapBelowGround,
    /// `func_8010B71C`: [`vertical_velocity_step`].
    VerticalVelocity,
    // Row 5, walls.
    /// `func_8010A980`: [`wall_segment_step`].
    WallSegment,
    /// `func_8010AAC0` and `func_8010ACE0`: [`wall_sphere_step`].
    WallSphere { walled_only: bool },
    /// `func_8010AD4C` and `func_8010AE30`: [`wall_ray_step`].
    WallRay { walled_only: bool },
    /// `func_8010AE9C` and `func_8010AF8C`: [`wall_sweep_step`].
    WallSweep { walled_only: bool },
}

impl MoveStep {
    /// T2. The step of a row's selector (1 to 15; 0 is none and not asked).
    ///
    /// # Panics
    ///
    /// For a selector that names no step (G8): any selector of row 4, the
    /// route row's selector 2 (the table holds address 0) and any selector
    /// past the end of a row. The console calls address 0 or reads the words
    /// of the next row's table as functions.
    #[doc(alias = "D_80124714")]
    #[doc(alias = "D_80124690")]
    #[doc(alias = "D_801246B8")]
    #[doc(alias = "D_801246CC")]
    #[doc(alias = "D_801246D8")]
    #[doc(alias = "D_801246F4")]
    pub fn decode(row: usize, selector: u32) -> MoveStep {
        match (row, selector) {
            (0, 1) => MoveStep::Forward {
                heading: Heading::Flat,
                timed: false,
            },
            (0, 2) => MoveStep::Forward {
                heading: Heading::Pitched,
                timed: false,
            },
            (0, 3) => MoveStep::AddVelocity { timed: false },
            (0, 4) => MoveStep::IntegrateVelocity,
            (0, 5) => MoveStep::Forward {
                heading: Heading::Flat,
                timed: true,
            },
            (0, 6) => MoveStep::Forward {
                heading: Heading::Pitched,
                timed: true,
            },
            (0, 7) => MoveStep::AddVelocity { timed: true },
            (0, 8) => MoveStep::Forward {
                heading: Heading::PitchedInverted,
                timed: false,
            },
            (0, 9) => MoveStep::Forward {
                heading: Heading::PitchedInverted,
                timed: true,
            },
            (1, 1) => MoveStep::SeparateCylinder,
            (1, 2) => MoveStep::SeparateSphere,
            (2, 1) => MoveStep::FollowVolumes,
            (2, 3) => MoveStep::StayInTerritory,
            (2, 4) => MoveStep::StayInTerritorySliding,
            (3, 1) => MoveStep::Fall,
            (3, 2) => MoveStep::CapBelowGround,
            (3, 3) => MoveStep::VerticalVelocity,
            (3, 4) => MoveStep::LiftOntoFloor,
            (3, 5) => MoveStep::SlowFall,
            (3, 6) => MoveStep::SnapToFloor,
            (5, 1) => MoveStep::WallSegment,
            (5, 2) => MoveStep::WallSphere { walled_only: false },
            (5, 3) => MoveStep::WallSphere { walled_only: true },
            (5, 4) => MoveStep::WallRay { walled_only: false },
            (5, 5) => MoveStep::WallRay { walled_only: true },
            (5, 6) => MoveStep::WallSweep { walled_only: false },
            (5, 7) => MoveStep::WallSweep { walled_only: true },
            _ => panic!("physics: move step row {row} has no entry {selector}"),
        }
    }
}

/// What the move steps need of the world (the plan's `StepsEnv`, F,
/// preferred: one bound for the module; the plan's `StepCalls`, `FireCalls`
/// and `RouteCalls` are the stand-ins of the plan's scratch crate and become
/// the traits the functions call). The framework's state and the
/// markers' radius (`ModelWorld`), the frame's time and the random numbers
/// (`EngineWorld`), the physics state and the turn's and the route's
/// up-calls (`PhysicsWorld`, `AnimationWorld`), the providers' segment query
/// (`CollisionWorld`, R-reach), the map's queries, the cubes and the
/// territory volumes (`SpatialWorld`), the map's floor level (`SceneWorld`),
/// the step speed's cheat (`CheatWorld`) and the fire that spreads
/// (`EffectsWorld`) and the collision mover of the sphere wall step
/// (`ResolveEnv`, part c).
pub trait StepsEnv:
    ActorWorld
    + ModelWorld
    + EngineWorld
    + AnimationWorld
    + PhysicsState
    + PhysicsWorld
    + CollisionWorld
    + SpatialWorld
    + SceneWorld
    + CheatWorld
    + EffectsWorld
    + ResolveEnv
{
}

impl<W> StepsEnv for W where
    W: ActorWorld
        + ModelWorld
        + EngineWorld
        + AnimationWorld
        + PhysicsState
        + PhysicsWorld
        + CollisionWorld
        + SpatialWorld
        + SceneWorld
        + CheatWorld
        + EffectsWorld
        + ResolveEnv
{
}

/// Runs `step` while the solid bit of the actor's own prop is cleared (the
/// actor's cube prop would be hit by its own query), then puts the bit back as
/// it was.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop (the original reads
/// through the NULL pointer).
fn with_own_prop_not_solid<W, T>(
    world: &mut W,
    actor: ActorIndex,
    step: impl FnOnce(&mut W) -> T,
) -> T
where
    W: ActorWorld,
{
    let was_solid = prop_flag(world, actor);
    clear_prop_flag(world, actor);
    let result = step(world);
    replace_prop_flag(world, actor, was_solid);
    result
}

/// F1 \[fixed\]. The wall step of the segment form: a segment from 4 above
/// the run's start position to 4 above the actor's position, against all the
/// providers (`CollisionWorld::segment_hit`) with the actor's collision
/// filter, while the solid bit of the actor's own prop is cleared and then put
/// back as it was. The query's end point goes into [`LastStep::end`], the
/// normal of a hit into [`LastStep::wall_normal`]. Answers a hit.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop (the original reads
/// through the NULL pointer).
#[doc(alias = "func_8010A980")]
pub fn wall_segment_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    previous: &Vec3,
) -> StepOutcome {
    with_own_prop_not_solid(world, actor, |world| {
        let from = Vec3 {
            x: previous.x,
            y: previous.y + 4.0,
            z: previous.z,
        };
        let (position, filter) = {
            let this = world.actors().get(actor);
            (this.position, this.collision_filter)
        };
        let mut to = Vec3 {
            x: position.x,
            y: position.y + 4.0,
            z: position.z,
        };
        let mut normal = world.physics().last_step.wall_normal;
        let hit = world.segment_hit(&from, &mut to, &mut normal, SurfaceFlags(filter));
        let last = &mut world.physics_mut().last_step;
        last.wall_normal = normal;
        last.end = to;
        StepOutcome::of_hit(hit.is_some())
    })
}

/// F2 \[fixed\]. The normal of the last wall hit of a move step (state, not
/// a call; the original copies it into the caller's vector, O6).
#[doc(alias = "func_8010AA54")]
pub fn last_wall_normal<W: PhysicsState>(world: &W) -> Vec3 {
    world.physics().last_step.wall_normal
}

/// F3 \[fixed\]. Where the last wall test of a move step ended: the hit
/// point, or the tested end (state, not a call; the original copies it into
/// the caller's vector, O6).
#[doc(alias = "func_8010AA78")]
pub fn last_step_end<W: PhysicsState>(world: &W) -> Vec3 {
    world.physics().last_step.end
}

/// F4 \[fixed\]. The normal of the last floor hit of a move step (state, not
/// a call; the original copies it into the caller's vector, O6). No caller in
/// the game (decomp `dd255b2`).
#[doc(alias = "func_8010AA9C")]
pub fn last_floor_normal<W: PhysicsState>(world: &W) -> Vec3 {
    world.physics().last_step.floor_normal
}

/// F6 \[fixed\]. Whether a wall test may run for the actor: true for an actor
/// without a territory, and for one whose territory volume asks for the wall
/// probe (`ZoneWorld::territory_volume_has_walls`, with the group and volume
/// the actor's flag word names). The three originals test this before they
/// run the sphere, ray and sweep wall steps.
#[doc(alias = "func_8010ACE0")]
#[doc(alias = "func_8010AE30")]
#[doc(alias = "func_8010AF8C")]
pub fn in_walled_volume<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> bool {
    let territory = world.actors().get(actor).territory;
    if !territory.has_territory() {
        return true;
    }
    world.territory_volume_has_walls(territory.territory_group(), territory.territory_volume())
}

/// How far a wall test raises both of its points: the actor's collision scale
/// times 0.666 of its marker's radius.
///
/// # Panics
///
/// If the actor has no marker, and as [`radius`].
fn wall_lift<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> f32 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("a wall step needs an actor with a marker");
    let marker_radius = radius(world, marker);
    world.actors().get(actor).collision_scale() * (marker_radius * 0.666)
}

/// One of the two lifted wall tests (F7, F8): both points raised by the lift,
/// the query `query` run from `previous` to the position with the normal, the
/// end into [`LastStep::end`], both points lowered again. The query may move
/// the position (to the hit point).
fn lifted_wall_step<W, Q>(
    world: &mut W,
    actor: ActorIndex,
    previous: &mut Vec3,
    query: Q,
) -> StepOutcome
where
    W: StepsEnv,
    Q: FnOnce(&mut W, f32, &Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> bool,
{
    let lift = wall_lift(world, actor);
    previous.y += lift;
    let (mut position, filter) = {
        let this = world.actors_mut().get_mut(actor);
        this.position.y += lift;
        (this.position, this.collision_filter)
    };
    let mut normal = world.physics().last_step.wall_normal;
    let hit = query(
        world,
        lift,
        previous,
        &mut position,
        &mut normal,
        SurfaceFlags(filter),
    );
    let last = &mut world.physics_mut().last_step;
    last.wall_normal = normal;
    last.end = position;
    previous.y -= lift;
    position.y -= lift;
    world.actors_mut().get_mut(actor).position = position;
    StepOutcome::of_hit(hit)
}

/// F7 \[fixed\]. The wall step of the map's ray form: both points raised by
/// the lift (the collision scale times 0.666 of the marker's radius), the
/// map's ray (`GeometryWorld::map_ray_hit`) from `previous` towards the
/// position with the lift as its length and the actor's collision filter, the
/// end into [`LastStep::end`], both lowered. `previous` is the runner's copy
/// of the start position: the float round trip can change it. Answers a hit.
///
/// # Panics
///
/// If the actor has no marker, and as [`radius`].
#[doc(alias = "func_8010AD4C")]
pub fn wall_ray_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    previous: &mut Vec3,
) -> StepOutcome {
    lifted_wall_step(
        world,
        actor,
        previous,
        |world, lift, previous, position, normal, skip| {
            world
                .map_ray_hit(previous, position, normal, skip, lift)
                .is_some()
        },
    )
}

/// F8 \[fixed\]. As [`wall_ray_step`] with the map's sweep
/// (`GeometryWorld::map_sweep_hit`: three steps, the lift as the radius).
///
/// # Panics
///
/// If the actor has no marker, and as [`radius`].
#[doc(alias = "func_8010AE9C")]
pub fn wall_sweep_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    previous: &mut Vec3,
) -> StepOutcome {
    lifted_wall_step(
        world,
        actor,
        previous,
        |world, lift, previous, position, normal, skip| {
            world
                .map_sweep_hit(previous, position, lift, normal, 3, skip)
                .is_some()
        },
    )
}

/// The factor of the sphere wall step's radius (times the actor's collision
/// scale) for a move word whose vertical row follows the ground
/// ([`MoveSteps::follows_ground`]).
const SPHERE_RADIUS_ON_GROUND: f32 = 0.6;
/// The same for every other move word.
const SPHERE_RADIUS_OFF_GROUND: f32 = 0.5;
/// How much higher than the radius the sphere's lift is at least (times 1.25).
const SPHERE_LIFT_FACTOR: f32 = 1.25;
/// A hit whose normal faces the move by less than 20 degrees does not count:
/// the dot product of the normal and the move's direction must be at most
/// this (minus the cosine of 20 degrees).
const SPHERE_FACING_LIMIT: f32 = -0.9396926;

/// The mover state of the sphere wall step: the radius (the marker's radius
/// times 0.6 or 0.5 times the actor's collision scale, by whether the move
/// word's vertical row follows the ground), the lift (the larger of 1.25
/// radius and the marker centre's `y`) and the actor's collision filter as
/// the surfaces to skip. No tracker and no hooks; everything else is zero (the
/// contact vertices, which the original leaves unset, are written by the mover
/// before anything reads them).
///
/// # Panics
///
/// If the actor has no marker, and as [`radius`].
fn step_mover<W: StepsEnv>(world: &mut W, actor: ActorIndex, steps: MoveSteps) -> MoverState<W> {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the sphere wall step needs an actor with a marker");
    let marker_radius = radius(world, marker);
    let this = world.actors().get(actor);
    let factor = if steps.follows_ground() {
        SPHERE_RADIUS_ON_GROUND
    } else {
        SPHERE_RADIUS_OFF_GROUND
    };
    let radius = marker_radius * (factor * this.collision_scale());
    let centre_y = f32::from(world.markers().get(marker).centre.y);
    let raised = radius * SPHERE_LIFT_FACTOR;
    MoverState {
        lift: if raised < centre_y { centre_y } else { raised },
        radius,
        skip: SurfaceFlags(this.collision_filter),
        ..MoverState::default()
    }
}

/// F5 \[fixed\]. The wall step of the sphere form: the actor is moved from
/// the run's start position to its position by the collision mover
/// ([`resolve_move`]) as a sphere (`step_mover`: the radius and lift, the
/// actor's collision filter), with the solid bit of the actor's own prop
/// cleared meanwhile and put back as it was. The mover slides the position
/// along what it hits and pushes `previous` out of the geometry. A hit (the
/// mover counted a contact) puts the mover's contact normal into
/// [`LastStep::wall_normal`]; then, unless the mover is stuck, a hit whose
/// normal faces the move by less than 20 degrees (the dot product of the
/// normal and the move's direction above minus the cosine of 20 degrees;
/// equality keeps the hit) is dropped. Answers whether the hit counts. The
/// answer is not the mover's contact count (a byte that wraps): any
/// non-zero count is a hit.
///
/// `previous` is written (the plan's signature has a shared reference): the
/// mover pushes the start out of the geometry and starts its passes from the
/// pushed point, so the runner's copy holds the pushed position afterwards;
/// nothing reads it after the wall row.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop (the original reads
/// through the NULL pointer), and as [`radius`] and [`resolve_move`].
#[doc(alias = "func_8010AAC0")]
pub fn wall_sphere_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    previous: &mut Vec3,
    steps: MoveSteps,
) -> StepOutcome {
    with_own_prop_not_solid(world, actor, |world| {
        let mut state = step_mover(world, actor, steps);
        let mut position = world.actors().get(actor).position;
        let mut movement = Vec3::ZERO;
        subtract(&mut movement, &position, previous);
        resolve_move(
            world,
            MoverAt::Local(&mut state),
            previous,
            &mut position,
            &movement,
        );
        world.actors_mut().get_mut(actor).position = position;
        let mut hit = state.contact_count != 0;
        if hit {
            world.physics_mut().last_step.wall_normal = state.contact_normal;
            if state.stuck == 0 {
                let mut direction = Vec3::ZERO;
                normalize_into(&mut direction, &movement);
                if dot(&state.contact_normal, &direction) > SPHERE_FACING_LIMIT {
                    hit = false;
                }
            }
        }
        StepOutcome::of_hit(hit)
    })
}

/// F14 \[fixed\]. Caps `y` at the limit 130 under the height
/// `GeometryWorld::ground_height_below` answers for the position: `y` stays
/// where it is if it is below the limit, else it becomes the limit. Answers
/// whether the limit equals `y` after the store. A NaN limit is outside the
/// domain (the console stops at the comparison, an invalid operation; a
/// ground height is a height of the map); here the answer would be no.
#[doc(alias = "func_8010B69C")]
pub fn cap_below_ground_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome {
    let position = world.actors().get(actor).position;
    let limit = world.ground_height_below(&position) - 130.0;
    let height = position.y;
    let capped = if height < limit { height } else { limit };
    world.actors_mut().get_mut(actor).position.y = capped;
    StepOutcome::of_hit(limit == capped)
}

/// F32's cheat (4b-4's `Cheat::SUPERBADDY`, cheat 8; Q-4b2-23): the step speed
/// is 1.5 times as large while it is on.
pub const STEP_SPEED_CHEAT: Cheat = Cheat::SUPERBADDY;

/// F32 \[fixed\]. The speed of a forward step: [`Motion::speed`], 1.5 times
/// while cheat 8 ([`STEP_SPEED_CHEAT`]) is on. The original takes no
/// argument (\[D\]: the actor is still in the argument register).
#[doc(alias = "func_8010C4AC")]
pub fn step_speed<W: StepsEnv>(world: &mut W, motion: &Motion) -> f32 {
    if world.cheat_active(STEP_SPEED_CHEAT) {
        motion.speed * 1.5
    } else {
        motion.speed
    }
}

/// F31 \[fixed\]. The height above the actor from which the floor rays start:
/// 0.666 of the radius of the actor's sphere ([`sphere_centre`]), at least 60.
/// The original is called with the actor in the argument register (\[D\]).
///
/// # Panics
///
/// As [`sphere_centre`].
#[doc(alias = "func_8010C460")]
pub fn probe_height<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> f32 {
    let height = sphere_centre(world, actor, None) * 0.666;
    if height < 60.0 { 60.0 } else { height }
}

/// F30 \[fixed\]. The actor fell: below 1000 under the map's floor level
/// ([`SceneWorld::map_floor_level`]) its height is set to that limit, and it
/// is marked for deletion unless its kind answers message 0x4D with more than
/// 0 (an actor that does not accept messages answers -1). Answers whether it
/// was marked.
///
/// # Panics
///
/// If the actor accepts messages and its kind has no message hook (the
/// original calls through the NULL pointer; after the store of the height).
#[doc(alias = "func_8010C3E8")]
pub fn delete_if_fallen<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> bool {
    let floor = world.map_floor_level();
    let limit = floor - 1000.0;
    if world.actors().get(actor).position.y < limit {
        world.actors_mut().get_mut(actor).position.y = limit;
        if send_message(world, actor, Message::FELL_OUT, 1) > 0 {
            return false;
        }
        world.framework_mut().mark_for_deletion(actor);
        return true;
    }
    false
}

/// F9 \[preferred\]. The forward step: the position advances by the step
/// speed ([`step_speed`]; times the frame's delta time when `timed`) along the
/// heading: the yaw alone, the pitch and the yaw, or the negated pitch and
/// the yaw. The pitched forms store `y` before `x` and `z`.
///
/// # Panics
///
/// If the pitch (pitched forms) or the yaw is not finite or too large for the
/// sine table's angle (the console stops there); the pitched forms have then
/// stored `y`. As [`step_speed`].
#[doc(alias = "func_8010B040")]
#[doc(alias = "func_8010AFF8")]
#[doc(alias = "func_8010B088")]
#[doc(alias = "func_8010B0E0")]
#[doc(alias = "func_8010B13C")]
#[doc(alias = "func_8010B190")]
pub fn forward_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &Motion,
    heading: Heading,
    timed: bool,
) -> StepOutcome {
    let speed = step_speed(world, motion);
    let length = if timed {
        world.frame_time().delta() * speed
    } else {
        speed
    };
    let this = world.actors_mut().get_mut(actor);
    let (pitch, yaw) = (this.rotation.x, this.rotation.y);
    match heading {
        Heading::Flat => add_assign_xz_direction(&mut this.position, yaw, length),
        Heading::Pitched => add_assign_direction(&mut this.position, pitch, yaw, length),
        Heading::PitchedInverted => add_assign_direction(&mut this.position, -pitch, yaw, length),
    }
    StepOutcome::Nothing
}

/// The ray of the floor steps: from `probe` above the actor's position to the
/// point `end_offset` from it in height, and the actor's collision filter.
fn floor_ray<W: StepsEnv>(
    world: &W,
    actor: ActorIndex,
    probe: f32,
    end_offset: f32,
) -> (Vec3, Vec3, SurfaceFlags) {
    let this = world.actors().get(actor);
    let mut start = this.position;
    start.y += probe;
    let mut end = this.position;
    end.y += end_offset;
    (start, end, SurfaceFlags(this.collision_filter))
}

/// Stores the floor a ray hit in the actor's floor record, if it has one (the
/// original tests the record's id): [`store_floor_hit`] with the floor's
/// normal as the query left it, the hit point and the triangle's flags.
fn store_floor_if_recorded<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    normal: &Vec3,
    hit: &Vec3,
    flags: SurfaceFlags,
) {
    if world.actors().get(actor).floor.is_some() {
        store_floor_hit(world, actor, normal, hit, flags.0);
    }
}

/// F10 \[fixed\]. The fall step: a ray from the probe height ([`probe_height`])
/// above the actor down to its position moved by the vertical speed times the
/// delta time (at least 200 down; `Motion::vertical` is the speed per frame
/// here, G10), against the map. A hit lands: the vertical speed is 0, the
/// actor stands on the hit point, the floor is stored in its record; answers 1.
/// Otherwise the gravity of 1200 per second is added to the vertical speed
/// (times the delta time), `y` moves by the speed (without the delta time:
/// G10) and the fallen test ([`delete_if_fallen`]) decides between 0 and -1.
///
/// # Panics
///
/// As [`probe_height`], [`delete_if_fallen`] and [`store_floor_hit`].
#[doc(alias = "func_8010B1F4")]
pub fn fall_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
) -> StepOutcome {
    let probe = probe_height(world, actor);
    let delta = world.frame_time().delta();
    let (start, mut end, filter) = floor_ray(
        world,
        actor,
        probe,
        min_f32(motion.vertical * delta, -200.0),
    );
    let mut normal = last_floor_normal(world);
    let hit = world.map_segment_hit(&start, &mut end, &mut normal, filter);
    world.physics_mut().last_step.floor_normal = normal;
    if let Some(hit) = hit {
        motion.vertical = 0.0;
        world.actors_mut().get_mut(actor).position = end;
        store_floor_if_recorded(world, actor, &normal, &end, hit.triangle.flags);
        return StepOutcome::Hit;
    }
    motion.vertical -= 1200.0 * delta;
    world.actors_mut().get_mut(actor).position.y += motion.vertical;
    if delete_if_fallen(world, actor) {
        return StepOutcome::Deleted;
    }
    StepOutcome::Nothing
}

/// F11 \[fixed\]. The floor snap: a ray from the probe height above the actor
/// to 100 below its position, against all the providers
/// ([`CollisionWorld::segment_hit`]). A hit lands: the vertical speed is 0,
/// the actor stands on the hit point, the floor is stored in its record;
/// answers 1.
///
/// # Panics
///
/// As [`probe_height`] and [`store_floor_hit`].
#[doc(alias = "func_8010B330")]
pub fn snap_to_floor_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
) -> StepOutcome {
    let probe = probe_height(world, actor);
    let (start, mut end, filter) = floor_ray(world, actor, probe, -100.0);
    let mut normal = last_floor_normal(world);
    let hit = world.segment_hit(&start, &mut end, &mut normal, filter);
    world.physics_mut().last_step.floor_normal = normal;
    if let Some(hit) = hit {
        motion.vertical = 0.0;
        world.actors_mut().get_mut(actor).position = end;
        store_floor_if_recorded(world, actor, &normal, &end, hit.triangle.flags);
        return StepOutcome::Hit;
    }
    StepOutcome::Nothing
}

/// F12 \[fixed\]. The lift onto the floor: a ray from the probe height above
/// the actor to 200 below its position, against the map. A hit is stored in
/// the actor's floor record; if the actor is below the hit point, it is lifted
/// to 1 above it and the step answers 1. Otherwise (no hit, or the actor above
/// the floor) the fallen test ([`delete_if_fallen`]) decides between 0 and -1.
///
/// # Panics
///
/// As [`probe_height`], [`delete_if_fallen`] and [`store_floor_hit`].
#[doc(alias = "func_8010B410")]
pub fn lift_onto_floor_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome {
    let probe = probe_height(world, actor);
    let (start, mut end, filter) = floor_ray(world, actor, probe, -200.0);
    let mut normal = last_floor_normal(world);
    let hit = world.map_segment_hit(&start, &mut end, &mut normal, filter);
    world.physics_mut().last_step.floor_normal = normal;
    if let Some(hit) = hit {
        store_floor_if_recorded(world, actor, &normal, &end, hit.triangle.flags);
        let this = world.actors_mut().get_mut(actor);
        if this.position.y < end.y {
            this.position.y = end.y + 1.0;
            return StepOutcome::Hit;
        }
    }
    if delete_if_fallen(world, actor) {
        return StepOutcome::Deleted;
    }
    StepOutcome::Nothing
}

/// F13 \[fixed\]. The slow fall: as [`fall_step`] with the gravity of 300 per
/// second applied before the ray, and the move by the new vertical speed
/// before the fallen test, hit or not. A hit lands: if the actor ended below
/// the hit point it stands on it with a rebound speed of -50, else the
/// vertical speed is 0; the floor is stored in its record; answers 1.
///
/// # Panics
///
/// As [`fall_step`].
#[doc(alias = "func_8010B514")]
pub fn slow_fall_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
) -> StepOutcome {
    let probe = probe_height(world, actor);
    let delta = world.frame_time().delta();
    let (start, mut end, filter) = floor_ray(
        world,
        actor,
        probe,
        min_f32(motion.vertical * delta, -200.0),
    );
    motion.vertical -= 300.0 * delta;
    let mut normal = last_floor_normal(world);
    let hit = world.map_segment_hit(&start, &mut end, &mut normal, filter);
    world.physics_mut().last_step.floor_normal = normal;
    world.actors_mut().get_mut(actor).position.y += motion.vertical;
    if delete_if_fallen(world, actor) {
        return StepOutcome::Deleted;
    }
    let Some(hit) = hit else {
        return StepOutcome::Nothing;
    };
    motion.vertical = 0.0;
    let this = world.actors_mut().get_mut(actor);
    if this.position.y < end.y {
        motion.vertical = -50.0;
        this.position.y = end.y;
    }
    store_floor_if_recorded(world, actor, &normal, &end, hit.triangle.flags);
    StepOutcome::Hit
}

/// F15 \[fixed\]. The vertical velocity: `y` moves by `Motion::velocity.y`
/// times the delta time, and the map's segment from the probe height above
/// the old position to the new one is cast (the new position takes the hit
/// point). A hit stops the velocity and the gravity (both 0), stores the floor
/// in the actor's record and answers 1; otherwise the gravity
/// (`Motion::vertical`) times the delta time is taken off the velocity.
///
/// # Panics
///
/// As [`probe_height`] and [`store_floor_hit`].
#[doc(alias = "func_8010B71C")]
pub fn vertical_velocity_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
) -> StepOutcome {
    let probe = probe_height(world, actor);
    let delta = world.frame_time().delta();
    let this = world.actors_mut().get_mut(actor);
    let start = Vec3 {
        x: this.position.x,
        y: this.position.y + probe,
        z: this.position.z,
    };
    let filter = SurfaceFlags(this.collision_filter);
    // The actor's own position is the segment's end: it moves first and the
    // query may move it to the hit.
    this.position.y += motion.velocity.y * delta;
    let mut end = this.position;
    let mut normal = last_floor_normal(world);
    let hit = world.map_segment_hit(&start, &mut end, &mut normal, filter);
    world.physics_mut().last_step.floor_normal = normal;
    world.actors_mut().get_mut(actor).position = end;
    if let Some(hit) = hit {
        motion.velocity.y = 0.0;
        motion.vertical = 0.0;
        store_floor_if_recorded(world, actor, &normal, &end, hit.triangle.flags);
        return StepOutcome::Hit;
    }
    motion.velocity.y -= motion.vertical * delta;
    StepOutcome::Nothing
}

/// F16 \[fixed\]. The route by volumes: an actor with a territory asks which
/// volume of its group holds its position, trying its own volume first
/// (`ZoneWorld::territory_volume_at`). None (-1): the actor is put back at
/// the run's start position and the step answers 1; else the answer becomes
/// the actor's volume and the step answers 0. An actor without a territory is
/// left alone.
#[doc(alias = "func_8010B800")]
pub fn follow_volumes_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    previous: &Vec3,
) -> StepOutcome {
    let this = world.actors().get(actor);
    let territory = this.territory;
    if !territory.has_territory() {
        return StepOutcome::Nothing;
    }
    let position = this.position;
    let next = world.territory_volume_at(
        &position,
        territory.territory_group(),
        territory.territory_volume(),
    );
    let this = world.actors_mut().get_mut(actor);
    if next == -1 {
        this.position = *previous;
        return StepOutcome::Hit;
    }
    this.territory.set_territory_volume(next);
    StepOutcome::Nothing
}

/// F17 \[fixed\]. The velocity step: `velocity.y` grows by the gravity
/// (`Motion::vertical`) times the delta time, then the position by the
/// velocity times the delta time. Answers 0.
#[doc(alias = "func_8010B8A4")]
pub fn integrate_velocity_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
) -> StepOutcome {
    let delta = world.frame_time().delta();
    motion.velocity.y += motion.vertical * delta;
    let mut step = Vec3::ZERO;
    scale_into(&mut step, &motion.velocity, delta);
    add_assign(&mut world.actors_mut().get_mut(actor).position, &step);
    StepOutcome::Nothing
}

/// F18 \[preferred\]. The position grows by `Motion::velocity` (times the
/// delta time when `timed`). Answers 0.
#[doc(alias = "func_8010B910")]
#[doc(alias = "func_8010B94C")]
pub fn add_velocity_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &Motion,
    timed: bool,
) -> StepOutcome {
    if timed {
        let delta = world.frame_time().delta();
        add_assign_scaled(
            &mut world.actors_mut().get_mut(actor).position,
            &motion.velocity,
            delta,
        );
    } else {
        add_assign(
            &mut world.actors_mut().get_mut(actor).position,
            &motion.velocity,
        );
    }
    StepOutcome::Nothing
}

/// F33 \[preferred\]. One step of the table: `previous` is the run's start
/// position (the wall tests raise and lower it, the route steps put the actor
/// back to it), `steps` the move word (the sphere wall step reads its
/// vertical row, [`MoveSteps::follows_ground`]) and `results` what the
/// earlier rows answered (the sliding route step takes the actor's bump from
/// it).
///
/// # Panics
///
/// As the step.
fn run_step<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    step: MoveStep,
    previous: &mut Vec3,
    steps: MoveSteps,
    results: MoveResult,
) -> StepOutcome {
    match step {
        MoveStep::Forward { heading, timed } => forward_step(world, actor, motion, heading, timed),
        MoveStep::AddVelocity { timed } => add_velocity_step(world, actor, motion, timed),
        MoveStep::IntegrateVelocity => integrate_velocity_step(world, actor, motion),
        MoveStep::SeparateCylinder => separate_cylinder_step(world, actor),
        MoveStep::SeparateSphere => separate_sphere_step(world, actor),
        MoveStep::FollowVolumes => follow_volumes_step(world, actor, previous),
        MoveStep::StayInTerritory => StepOutcome::of_hit(follow_territory(world, actor, previous)),
        MoveStep::StayInTerritorySliding => StepOutcome::of_hit(follow_territory_sliding(
            world,
            actor,
            previous,
            results.any(MoveResult::BUMPED_ACTOR),
        )),
        MoveStep::Fall => fall_step(world, actor, motion),
        MoveStep::SnapToFloor => snap_to_floor_step(world, actor, motion),
        MoveStep::LiftOntoFloor => lift_onto_floor_step(world, actor),
        MoveStep::SlowFall => slow_fall_step(world, actor, motion),
        MoveStep::CapBelowGround => cap_below_ground_step(world, actor),
        MoveStep::VerticalVelocity => vertical_velocity_step(world, actor, motion),
        MoveStep::WallSegment => wall_segment_step(world, actor, previous),
        MoveStep::WallSphere { walled_only } => {
            if walled_only && !in_walled_volume(world, actor) {
                return StepOutcome::Nothing;
            }
            wall_sphere_step(world, actor, previous, steps)
        }
        MoveStep::WallRay { walled_only } => {
            if walled_only && !in_walled_volume(world, actor) {
                return StepOutcome::Nothing;
            }
            wall_ray_step(world, actor, previous)
        }
        MoveStep::WallSweep { walled_only } => {
            if walled_only && !in_walled_volume(world, actor) {
                return StepOutcome::Nothing;
            }
            wall_sweep_step(world, actor, previous)
        }
    }
}

/// F19 \[fixed\]. Runs the steps the move word names, row by row in order
/// (the motion, separation, route, vertical, an empty and the wall row): the
/// actor's floor record is invalidated first and the actor's position is
/// kept as the start position the route and wall steps use. A step that
/// answers 1 sets the result bit of its row; one that deleted the actor ends
/// the run with no result.
///
/// # Panics
///
/// For a selector that names no step (G8; see [`MoveStep::decode`]), and as
/// the steps.
#[doc(alias = "func_8010B990")]
pub fn move_actor<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    steps: MoveSteps,
) -> MoveResult {
    let mut results = MoveResult::NONE;
    invalidate_floor(world.framework_mut(), actor);
    let mut previous = world.actors().get(actor).position;
    for row in 0..MoveSteps::ROWS {
        let selector = steps.selector(row);
        if selector == 0 {
            continue;
        }
        let step = MoveStep::decode(row, selector);
        match run_step(world, actor, motion, step, &mut previous, steps, results) {
            StepOutcome::Deleted => return MoveResult::NONE,
            StepOutcome::Nothing => {}
            StepOutcome::Hit => results.0 |= 1 << row,
        }
    }
    results
}

/// F20 \[fixed\]. [`move_actor`]; the actor's position is put back to where
/// it was if the result has any of the bits of `undo_on`. Answers the result.
///
/// # Panics
///
/// As [`move_actor`].
#[doc(alias = "func_8010BA80")]
pub fn move_actor_or_stay<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    steps: MoveSteps,
    undo_on: MoveResult,
) -> MoveResult {
    let saved = world.actors().get(actor).position;
    let result = move_actor(world, actor, motion, steps);
    if result.any(undo_on) {
        world.actors_mut().get_mut(actor).position = saved;
    }
    result
}

/// F21 \[fixed\]. [`move_actor`]; the actor's position is put back to where
/// it was unless the result has all of the bits of `keep_on`. Answers the
/// result.
///
/// # Panics
///
/// As [`move_actor`].
#[doc(alias = "func_8010BAEC")]
pub fn move_actor_keep_if_all<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    steps: MoveSteps,
    keep_on: MoveResult,
) -> MoveResult {
    let saved = world.actors().get(actor).position;
    let result = move_actor(world, actor, motion, steps);
    if !result.all(keep_on) {
        world.actors_mut().get_mut(actor).position = saved;
    }
    result
}

/// F29 \[fixed\]. [`move_actor`] with the speed ([`Motion::speed`]) scaled by
/// `speed_scale` for the move and put back after. Answers the result (the
/// original is declared `void` and leaves it in the return register,
/// \[D\]).
///
/// # Panics
///
/// As [`move_actor`]; the speed then stays scaled.
#[doc(alias = "func_8010C3A8")]
pub fn move_actor_scaled<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    steps: MoveSteps,
    speed_scale: f32,
) -> MoveResult {
    let saved = motion.speed;
    motion.speed *= speed_scale;
    let result = move_actor(world, actor, motion, steps);
    motion.speed = saved;
    result
}

/// F34 \[preferred\]. The scan the separation steps share: the cubes around
/// the actor's position (asked once, before any move), their props that are a
/// marker's, with a marker that belongs to an actor other than `actor`, in
/// the cubes' and the props' order; the first of those actors that is solid to
/// actors and for which `push` moves `actor` ends the scan: the fire spreads
/// ([`spread_fire`]) and the answer is true. `push` gets the other actor and
/// its marker.
///
/// # Panics
///
/// If the array of cube props does not exist, or a marker's prop has no marker.
pub(super) fn first_pushing_actor<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    push: &mut dyn FnMut(&mut W, ActorIndex, MarkerId) -> bool,
) -> bool {
    let this = world.actors().get(actor);
    let (position, own_marker) = (this.position, this.marker);
    for cube in world.cubes_around(&position) {
        for marker in markers_in_cube(world, cube) {
            if Some(marker) == own_marker {
                continue;
            }
            let other = world.actors().of_marker(world.markers(), marker);
            if !solid_to_actors(world.actors().get(other)) {
                continue;
            }
            if push(world, other, marker) {
                spread_fire(world, actor, other, marker);
                return true;
            }
        }
    }
    false
}

/// The kinds that can burn (`KindFlag::BURNS` of 4d's combat; the second word's
/// bit 17).
const BURNS: KindFlag = KindFlag(0x8002_0000);

/// Bit 16 of the territory word (N6, the halfword at +0x70 read as the word's
/// bit 16): the actor is one that others are pushed out of. No view of
/// [`TerritoryFlags`](crate::actors::framework::flags::TerritoryFlags) names
/// it yet.
fn solid_to_actors(actor: &Actor) -> bool {
    actor.territory.0 >> 16 & 1 != 0
}

/// F35 \[preferred\]. Fire spreads when an actor pushes another out of its
/// way: a burning `other` sets a non-burning `actor` on fire (with `other`'s
/// marker as the source) if its kind can burn; then, with the flags read
/// again, a burning `actor` does the same to a non-burning `other` (the
/// actor's marker is the source).
fn spread_fire<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    other: ActorIndex,
    other_marker: MarkerId,
) {
    if world.actors().get(other).behaviour.burning()
        && !world.actors().get(actor).behaviour.burning()
        && kind_has(world, actor, BURNS)
    {
        world.set_on_fire(actor, Some(other_marker));
    }
    if !world.actors().get(other).behaviour.burning()
        && world.actors().get(actor).behaviour.burning()
        && kind_has(world, other, BURNS)
    {
        let source = world.actors().get(actor).marker;
        world.set_on_fire(other, source);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::ActorInfo;
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::framework::props::{CUBE_PROP_SIZE, CubeProp, CubePropFlags, CubePropRef};
    use crate::actors::framework::world::Framework;
    use crate::actors::framework::{Actor, Actors, KindRef};
    use crate::subsystems::physics::Physics;
    use bt_core::collections::RunPool;

    /// A world that holds the physics state alone.
    #[derive(Default)]
    struct StateOnly(Physics);

    impl PhysicsState for StateOnly {
        fn physics(&self) -> &Physics {
            &self.0
        }

        fn physics_mut(&mut self) -> &mut Physics {
            &mut self.0
        }
    }

    #[test]
    fn motion_is_a_local_block_state() {
        use crate::actors::framework::KindBlock;
        let mut block = KindBlock::default();
        block.or_default::<Motion>().speed = 2.5;
        assert_eq!(block.expect::<Motion>().speed, 2.5);
        assert_eq!(block.expect::<Motion>().anchor, Vec3::default());
    }

    #[test]
    fn the_three_readers_give_their_own_vector_of_the_last_results() {
        let mut world = StateOnly::default();
        world.0.last_step = LastStep {
            end: Vec3::new(1.0, 2.0, 3.0),
            wall_normal: Vec3::new(4.0, 5.0, 6.0),
            floor_normal: Vec3::new(7.0, 8.0, 9.0),
        };
        assert_eq!(last_step_end(&world), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(last_wall_normal(&world), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(last_floor_normal(&world), Vec3::new(7.0, 8.0, 9.0));
    }

    #[test]
    fn a_hit_is_one_and_nothing_is_zero() {
        assert_eq!(StepOutcome::of_hit(true), StepOutcome::Hit);
        assert_eq!(StepOutcome::of_hit(false), StepOutcome::Nothing);
    }

    #[test]
    fn the_move_results_are_the_bits_of_their_rows() {
        assert_eq!(MoveSteps::ROWS, 6);
        assert_eq!(Motion::SIZE, 0x20);
        assert_eq!(MoveResult::NONE.0, 0);
        assert_eq!(MoveResult::BUMPED_ACTOR.0, 1 << 1);
        assert_eq!(MoveResult::ROUTE_BLOCKED.0, 1 << 2);
        assert_eq!(MoveResult::LANDED.0, 1 << 3);
        assert_eq!(MoveResult::HIT_WALL.0, 1 << 5);
    }

    #[test]
    fn the_selectors_are_the_nibbles_of_the_word() {
        let steps = MoveSteps(0x00F7_E5C3);
        let rows: Vec<u32> = (0..MoveSteps::ROWS)
            .map(|row| steps.selector(row))
            .collect();
        assert_eq!(rows, [3, 0xC, 5, 0xE, 7, 0xF]);
        // The bits above 23 are not a row.
        assert_eq!(MoveSteps(0xFF00_0000).selector(5), 0);
    }

    #[test]
    fn follows_ground_names_the_four_floor_steps_of_the_vertical_row() {
        let follows = |selector: u32| MoveSteps(selector << 12).follows_ground();
        let table: Vec<bool> = (0..16).map(follows).collect();
        // None, Fall, CapBelowGround, VerticalVelocity, LiftOntoFloor,
        // SlowFall, SnapToFloor, then selectors that name no step.
        assert_eq!(
            table,
            [
                false, true, false, true, false, true, true, false, false, false, false, false,
                false, false, false, false
            ]
        );
        // Another row's selector is not the vertical row's.
        assert!(!MoveSteps(0x1).follows_ground());
        assert!(!MoveSteps(0x10_0000).follows_ground());
    }

    #[test]
    fn the_sphere_facing_limit_is_minus_the_cosine_of_20_degrees() {
        let cosine = 20.0f32.to_radians().cos();
        assert!((SPHERE_FACING_LIMIT + cosine).abs() < 1.0e-6);
    }

    #[test]
    fn the_result_bits_are_asked_for_any_and_for_all() {
        let result = MoveResult(0b101010);
        assert!(result.any(MoveResult::BUMPED_ACTOR));
        assert!(result.any(MoveResult(0b10)));
        assert!(!result.any(MoveResult::ROUTE_BLOCKED));
        assert!(!result.any(MoveResult::NONE));
        assert!(result.all(MoveResult(0b1010)));
        assert!(!result.all(MoveResult(0b1011)));
        assert!(result.all(MoveResult::NONE));
    }

    #[test]
    fn the_table_names_every_step_of_every_row() {
        use Heading::{Flat, Pitched, PitchedInverted};
        let forward = |heading, timed| MoveStep::Forward { heading, timed };
        let row = |row: usize, count: u32| -> Vec<MoveStep> {
            (1..=count).map(|n| MoveStep::decode(row, n)).collect()
        };
        assert_eq!(
            row(0, 9),
            [
                forward(Flat, false),
                forward(Pitched, false),
                MoveStep::AddVelocity { timed: false },
                MoveStep::IntegrateVelocity,
                forward(Flat, true),
                forward(Pitched, true),
                MoveStep::AddVelocity { timed: true },
                forward(PitchedInverted, false),
                forward(PitchedInverted, true),
            ]
        );
        assert_eq!(
            row(1, 2),
            [MoveStep::SeparateCylinder, MoveStep::SeparateSphere]
        );
        assert_eq!(MoveStep::decode(2, 1), MoveStep::FollowVolumes);
        assert_eq!(MoveStep::decode(2, 3), MoveStep::StayInTerritory);
        assert_eq!(MoveStep::decode(2, 4), MoveStep::StayInTerritorySliding);
        assert_eq!(
            row(3, 6),
            [
                MoveStep::Fall,
                MoveStep::CapBelowGround,
                MoveStep::VerticalVelocity,
                MoveStep::LiftOntoFloor,
                MoveStep::SlowFall,
                MoveStep::SnapToFloor,
            ]
        );
        let walled = |walled_only| walled_only;
        assert_eq!(
            row(5, 7),
            [
                MoveStep::WallSegment,
                MoveStep::WallSphere {
                    walled_only: walled(false)
                },
                MoveStep::WallSphere {
                    walled_only: walled(true)
                },
                MoveStep::WallRay { walled_only: false },
                MoveStep::WallRay { walled_only: true },
                MoveStep::WallSweep { walled_only: false },
                MoveStep::WallSweep { walled_only: true },
            ]
        );
    }

    /// The selectors of the rows that name no step (G8), by their message.
    fn hole(row: usize, selector: u32) -> String {
        let caught = std::panic::catch_unwind(|| MoveStep::decode(row, selector));
        let payload = caught.expect_err("a hole panics");
        payload
            .downcast_ref::<String>()
            .cloned()
            .expect("the message is a formatted string")
    }

    #[test]
    fn a_selector_that_names_no_step_panics_with_its_row_and_number() {
        // Row 4 has no entry at all, the route row's second entry is the
        // null pointer, and every row ends before selector 15.
        for selector in 1..16 {
            assert_eq!(
                hole(4, selector),
                format!("physics: move step row 4 has no entry {selector}")
            );
        }
        assert_eq!(hole(2, 2), "physics: move step row 2 has no entry 2");
        for (row, first_hole) in [(0, 10), (1, 3), (2, 5), (3, 7), (5, 8)] {
            for selector in first_hole..16 {
                assert_eq!(
                    hole(row, selector),
                    format!("physics: move step row {row} has no entry {selector}")
                );
            }
        }
    }

    /// One actor with a marker and a prop: the framework alone.
    struct OneActor(Framework);

    impl ActorWorld for OneActor {
        fn framework(&self) -> &Framework {
            &self.0
        }

        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.0
        }

        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the prop test asks no kind")
        }

        fn kind_of(&mut self, _: crate::actors::framework::kind::ActorId) -> Option<KindRef> {
            unreachable!("the prop test asks no kind")
        }
    }

    /// A world whose only actor (index 0) has a marker (0) whose prop (1) has
    /// the given solid bit.
    fn one_actor_with_solid(solid: bool) -> OneActor {
        let mut framework = Framework::default();
        framework.markers.get_mut(MarkerId(0)).prop = Some(CubePropRef(1));
        framework.actors = Actors::from_actors(vec![Actor {
            marker: Some(MarkerId(0)),
            ..Actor::default()
        }]);
        framework.props.props = Some(RunPool {
            element_size: CUBE_PROP_SIZE as i16,
            capacity: 2,
            elements: vec![0; 2 * CUBE_PROP_SIZE as usize],
        });
        let mut flags = CubePropFlags(0);
        flags.set_solid(solid);
        framework.props.set_prop(
            CubePropRef(1),
            &CubeProp {
                flags,
                ..CubeProp::default()
            },
        );
        OneActor(framework)
    }

    #[test]
    fn the_actors_own_prop_is_not_solid_while_the_step_runs_and_is_put_back() {
        for solid in [false, true] {
            let mut world = one_actor_with_solid(solid);
            let during = with_own_prop_not_solid(&mut world, ActorIndex(0), |world| {
                prop_flag(world, ActorIndex(0))
            });
            assert!(!during, "the bit is cleared during the step (was {solid})");
            assert_eq!(
                prop_flag(&world, ActorIndex(0)),
                solid,
                "the bit is put back as it was"
            );
        }
    }

    #[test]
    fn a_step_that_sets_the_bit_has_it_put_back_to_the_old_value() {
        let mut world = one_actor_with_solid(false);
        with_own_prop_not_solid(&mut world, ActorIndex(0), |world| {
            crate::actors::framework::markers::set_prop_flag(world, ActorIndex(0));
        });
        assert!(!prop_flag(&world, ActorIndex(0)));
    }
}
