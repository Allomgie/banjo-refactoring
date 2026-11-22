//! The move steps: the table of six rows of steps that move an actor
//! (`core2/1EE4270.c`, `func_8010B990` and its neighbours; plan
//! `g2/physics_steps.md`).
//!
//! The records `g2/physics_steps.md` T1 to T5 are wave 4b's step K0-D's:
//! [`LastStep`] is the state of the last wall and floor tests
//! ([`Physics::last_step`](super::Physics::last_step)); [`Motion`], [`MoveSteps`]
//! and [`MoveResult`] are the arguments and the result of the move methods of
//! [`PhysicsWorld`](super::PhysicsWorld).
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
//! **Not ported by this part (blocked, see the report):** `func_8010AAC0`
//! (F5) needs the collision mover's `MoverState`, `MoverAt` and `resolve_move`
//! (`g2/collision_resolve.md`, a later layer); `func_8010AFF8` to
//! `func_8010B190` (F9), `func_8010B1F4` (F10), `func_8010B330` (F11) and
//! `func_8010B410` (F12) call `func_8010C4AC`, `func_8010C460` and
//! `func_8010C3E8` (F32, F31, F30), which the plan's later part ports.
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
//!   test (the plan's F33, a later part). The guards of the three originals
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

use super::PhysicsState;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::{clear_prop_flag, prop_flag, radius, replace_prop_flag};
use crate::actors::framework::world::{ActorWorld, GeometryWorld, ModelWorld, ZoneWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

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

/// T4 \[fixed\]. The move word: six 4-bit selectors, row `r` in bits
/// `4r + 3 .. 4r`; the bits above 23 are not read. Callers name their words
/// as constants (wave 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveSteps(pub u32);

impl MoveSteps {
    /// The rows, in the order they run.
    pub const ROWS: usize = 6;
}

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
    fn of_hit(hit: bool) -> StepOutcome {
        if hit {
            StepOutcome::Hit
        } else {
            StepOutcome::Nothing
        }
    }
}

/// What the move steps need of the world (the plan's `StepsEnv`, F,
/// preferred: one bound for the module; the plan's `ResolveEnv`, `StepCalls`,
/// `FireCalls` and `RouteCalls` are the stand-ins of the plan's scratch crate
/// and become the traits the later parts' functions call). The framework's
/// state and the markers' radius (`ModelWorld`), the physics state, the
/// providers' segment query (`CollisionWorld`, R-reach), the map's ray, sweep
/// and ground queries (`GeometryWorld`) and the territory volumes
/// (`ZoneWorld`).
pub trait StepsEnv:
    ActorWorld + ModelWorld + PhysicsState + CollisionWorld + GeometryWorld + ZoneWorld
{
}

impl<W> StepsEnv for W where
    W: ActorWorld + ModelWorld + PhysicsState + CollisionWorld + GeometryWorld + ZoneWorld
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
