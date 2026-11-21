//! `su/baddie/routeDll.c` (steering inside a territory): wave 4a, group 3
//! (`navigation.md`). **Step K0-D declares the graphs' state**
//! ([`RouteGraphs`], a field of the kit's state); the unit "rest navigation"
//! ports the original's static helpers (F1, F3, F7, F9, F13 to F21 and the
//! counting pass of `func_8080011C_subaddierouteDll`) and the
//! types they work on; the unit "rest navigation_route" ports the ten entry
//! points (`subaddierouteDll_entrypoint_0` to `_9`): [`RouteGraphs::free`],
//! [`acquire_route`], [`release_route`], [`SteerResult::reset`],
//! [`is_turn_frame`], [`turn_after_step`], [`turn_randomly_unless_blocked`],
//! [`steer`], [`follow_territory`] and [`follow_territory_sliding`].
//!
//! **The entry points.** [`acquire_route`] makes the original's calls in the
//! original's order: the counting pass [`neighbour_counts`] runs once for a
//! new graph, only for its calls (the block it sizes is the heap block D-20
//! replaces), then one [`neighbours_of`] per volume. A group that has no
//! graph yet is released without a test in the original (a count that is not
//! 1 is read from a block that was never filled); the port panics (G).
//! [`release_route`] releases by the actor's **own** group, although
//! [`acquire_route`] may have acquired by the respawn record's (G, Q-g3-31).
//! [`steer`] reads the anchor of the step's limit as a parameter (Q-g3-13)
//! and asks the cube search once, also when no obstacle search follows, as
//! the original does. [`follow_territory_sliding`] was ported from the
//! assembly of the pinned build (Q-g3-29); it agrees with the decompiled C.
//!
//! **What is ported here.** The helpers of the steering step, each compared
//! on its own: the three tests a heading must pass ([`clear_of_blockers`],
//! [`stays_in_territory`] with its walk over the neighbour graph
//! [`next_volume`], and [`clear_of_walls`]), the heading's try
//! ([`try_heading`]), the obstacle search ([`find_obstacle`], with
//! [`obstacle_kind`] and [`obstacle_sphere`]), the step's limit
//! ([`limit_step`]), the graph's list of one volume ([`neighbours_of`]), the
//! directory's set-up ([`RouteGraphs::init`]) and two of the result's small
//! helpers ([`SteerResult::clear_block`], [`turn_away_from`]).
//!
//! **The graph block's layout.** `func_8080011C_subaddierouteDll` computes
//! the size and the offsets of the heap block that [`RouteGraph`] replaces
//! (D-20): those are the block's layout, which nothing but the original's
//! allocation reads (assumption \[A\]: the offsets table and the lists are
//! read only through `func_80800F34_subaddierouteDll` and the entry points of
//! the same TU). Its one observable part is the pass over the volumes that
//! asks the territory getters, which is [`neighbour_counts`]: the number of
//! neighbours of every volume, from which the adapter derives the size and
//! the offsets. The plan (Q-g3-28) assumed that the territory getters run for
//! real in the oracle, so that the graph is built in one pass and this
//! function is dropped; the harness cannot make the zone table, so the oracle
//! of this unit uses the getters as stubs (the plan's option b: the report
//! says so), the port makes the original's calls in the original's order,
//! and the counting pass is ported for the caller that builds the graph.
//!
//! **Original globals.** `D_80135A90` (the directory's handle and group
//! count) and the blocks behind its handles are
//! [`RouteGraphs`]/[`RouteGraph`] (a field of `Framework::kit`);
//! `D_80135A94`, which `func_801015BC` clears, is read by nothing and has no
//! field (\[A\]). `B_808018E0_subaddierouteDll` (32 halfwords) is the scratch
//! of [`stays_in_territory`] and [`next_volume`]: written before every read,
//! a local `Vec` of [`stays_in_territory`] with the original's capacity
//! ([`VISITED_CAPACITY`]).
//!
//! **Equivalence decisions.**
//!
//! - The territory group and volume of an actor are read through
//!   [`TerritoryFlags`](crate::actors::framework::flags::TerritoryFlags)'s
//!   views (the stored value less one); `-1` is passed on to the world
//!   unchecked, as the original does.
//! - The radii of the volumes and blockers are the whole-unit `s16` of
//!   `world::spatial`'s records (`ZoneVolume::whole_radius`); every test
//!   converts it to a float first, as the C does.
//! - [`next_volume`] returns the neighbour's **place in the list**, and
//!   [`stays_in_territory`] stores it as the next volume, as the original
//!   does (G, `DEVIATIONS.md`: it is not the neighbour's own index).
//! - The visited list of [`stays_in_territory`] is the original's `s16`
//!   array without its terminator; the original's array holds 32
//!   halfwords, so at most [`VISITED_CAPACITY`] volumes; a 32nd would be
//!   written behind it (R-4.11: the port panics; G).
//! - The obstacle's position is stored component by component with
//!   `float_to_short` into the result (O6/O7): a component outside the `i32`
//!   range stops after the earlier ones were stored.
//! - [`stays_in_territory`] builds the end point of the step with the
//!   actor's height; the original leaves that component unset, and no test
//!   it passes through reads it.
//! - [`find_obstacle`] walks the markers of a cube's props with the marker
//!   flag (the private `markers_in_cube`: the same block as the cube walk of
//!   `kit::find`, which another part ports; the range is asked once per
//!   cube before its props are read).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::{self, MarkerId};
use crate::actors::framework::rotation::{turn_randomly, turn_yaw};
use crate::actors::framework::world::{
    ActorWorld, CubeRef, EngineWorld, Framework, ModelWorld, PhysicsWorld, PlayerWorld,
    SpatialWorld,
};
use crate::world::spatial::{SurfaceFlags, ZoneVolume};
use bt_core::math::angle::{signed_angle_difference, yaw_between_points, yaw_of_xz_vector};
use bt_core::math::geometry::{
    RayCircleHits, is_point_in_circle_xz, is_point_in_cylinder, ray_circle_intersection_xz,
};
use bt_core::math::scalar::{max_f32, min_f32};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign_short_to_float, add_assign_xz_direction, distance_squared,
    distance_squared_xz, distance_xz_octagon, float_to_short, set_xz_direction, short_to_float,
};

/// The neighbour lists of one territory group and the number of actors that
/// use them (the original's block behind a handle, and its count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteGraph {
    /// Per volume, the volumes that overlap it, in ascending order.
    pub neighbours: Vec<Vec<u8>>,
    /// The original's `s16` count of users.
    pub users: i16,
}

/// The graphs of the map's territory groups (`D_80135A90`: a handle and a
/// count; the slots behind the handle). `None` before the first use and
/// after `free`; a slot is `None` while no actor uses its group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteGraphs {
    /// One slot per territory group.
    pub groups: Option<Vec<Option<RouteGraph>>>,
}

impl RouteGraphs {
    /// Makes the directory: one empty slot per territory group. With no
    /// groups the directory stays absent (the original's handle is 0).
    ///
    /// The count is stored in an `s16`, as the original's directory does, so
    /// a count from 32768 on wraps; the original then asks for a block of a
    /// negative size.
    ///
    /// # Panics
    ///
    /// If the stored count is negative (a group count of 32768 or more: no
    /// map has that many; glitch candidate).
    #[doc(alias = "func_80800000_subaddierouteDll")]
    pub fn init(&mut self, group_count: i32) {
        let count = group_count as i16;
        assert!(
            count >= 0,
            "route graphs: the group count {group_count} does not fit the directory's s16 count"
        );
        self.groups = (count != 0).then(|| vec![None; count as usize]);
    }

    /// Frees every graph and the directory (the map's unload).
    #[doc(alias = "subaddierouteDll_entrypoint_0")]
    pub fn free(&mut self) {
        self.groups = None;
    }
}

/// What a steering step may test and avoid (O2: a bit set of the caller).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SteerOptions(pub u32);

impl SteerOptions {
    /// Avoids the player's marker.
    pub const AVOID_PLAYER: SteerOptions = SteerOptions(0x0001);
    /// Avoids the markers of blocking actors.
    pub const AVOID_ACTORS: SteerOptions = SteerOptions(0x0002);
    /// Does not test the heading against the territory's volumes.
    pub const IGNORE_VOLUMES: SteerOptions = SteerOptions(0x0100);
    /// Does not test the heading against the territory's blockers.
    pub const IGNORE_BLOCKERS: SteerOptions = SteerOptions(0x0200);
    /// Does not probe for walls.
    pub const IGNORE_WALLS: SteerOptions = SteerOptions(0x0400);
    /// Searches the cubes for an obstacle first.
    pub const FIND_OBSTACLE: SteerOptions = SteerOptions(0x0800);
    /// Probes for walls also in a volume that has none.
    pub const ALWAYS_PROBE_WALLS: SteerOptions = SteerOptions(0x2000);
    /// Swaps the wanted and the goal heading.
    pub const SWAP_HEADINGS: SteerOptions = SteerOptions(0x4000);

    /// Whether any bit of `option` is set.
    pub fn has(self, option: SteerOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// Why headings were refused during a steering step (the halfword at +0x06
/// of the result).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SteerBlock(pub u16);

impl SteerBlock {
    /// The step leaves the territory's volumes.
    pub const LEAVES_TERRITORY: SteerBlock = SteerBlock(0x01);
    /// The step meets a blocker.
    pub const BLOCKER: SteerBlock = SteerBlock(0x02);
    /// The step meets an obstacle marker.
    pub const OBSTACLE: SteerBlock = SteerBlock(0x04);
    /// The wall probe hit a wall; the wall lies on one side.
    pub const WALL_ON_ONE_SIDE: SteerBlock = SteerBlock(0x08);
    /// The wall probe hit a wall; the wall lies on the other side.
    pub const WALL_ON_OTHER_SIDE: SteerBlock = SteerBlock(0x10);
    /// The three bits that keep `turn_randomly_unless_blocked` from turning.
    pub const KEEPS_HEADING: SteerBlock = SteerBlock(0x1C);

    /// Whether any bit of `block` is set.
    pub fn has_any(self, block: SteerBlock) -> bool {
        self.0 & block.0 != 0
    }

    /// Sets the bits of `block`.
    pub fn add(&mut self, block: SteerBlock) {
        self.0 |= block.0;
    }
}

/// What a steering step leaves for the kind, 0xC bytes in the original;
/// the kind keeps it between steps (kit state, §4.6 of the interface plan).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SteerResult {
    /// +0x00: where the obstacle is; stays from an earlier step.
    pub obstacle_position: ShortVec3,
    /// +0x06.
    pub block: SteerBlock,
    /// +0x08.
    pub obstacle: Option<MarkerId>,
}

impl SteerResult {
    /// Clears the block bits and the obstacle; the obstacle's position
    /// stays.
    #[doc(alias = "func_80800564_subaddierouteDll")]
    pub fn clear_block(&mut self) {
        self.block = SteerBlock(0);
        self.obstacle = None;
    }

    /// Clears the whole result: the obstacle's position too.
    #[doc(alias = "subaddierouteDll_entrypoint_3")]
    pub fn reset(&mut self) {
        *self = SteerResult::default();
    }
}

/// How another marker counts for the obstacle search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObstacleKind {
    /// An actor that blocks routes: its sphere is tested.
    Actor,
    /// The player's marker: the player's sphere is tested.
    Player,
    /// The steering actor's own marker.
    Own,
    /// Any other marker.
    Other,
    /// An actor that does not block routes.
    PassableActor,
}

/// A sphere an obstacle is tested with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ObstacleSphere {
    /// The sphere's centre.
    pub centre: Vec3,
    /// The sphere's radius.
    pub radius: f32,
}

/// Everything a steering step reaches.
pub trait SteerWorld: ActorWorld + SpatialWorld + PlayerWorld + EngineWorld + ModelWorld {}

impl<W> SteerWorld for W where W: ActorWorld + SpatialWorld + PlayerWorld + EngineWorld + ModelWorld {}

/// The room of [`stays_in_territory`]'s list of visited volumes: the
/// original's `B_808018E0_subaddierouteDll` holds 32 halfwords, the last of
/// which is the list's terminator once 31 volumes are in it.
pub const VISITED_CAPACITY: usize = 31;

/// The range of the step's turn, in degrees, that [`try_heading`] jitters the
/// wall probe's heading by: an integer from -20 to 20.
const PROBE_JITTER: (i32, i32) = (-20, 20);

/// The sphere of an actor obstacle is this part of the asker's radius.
const OBSTACLE_RADIUS_FACTOR: f32 = 0.7;

/// The probe point of [`find_obstacle`] lies this part of the (reduced)
/// radius ahead of the actor; the wall probe of [`clear_of_walls`] runs this
/// part of the marker's radius above it.
const PROBE_FACTOR: f32 = 0.6;

/// [`limit_step`] never lets a step get shorter than this many times the
/// actor's scaled radius.
const MIN_STEP_FACTOR: f32 = 1.2;

/// The player's hit sphere counts four times its radius as an obstacle.
const PLAYER_SPHERE_FACTOR: f32 = 4.0;

/// The number of neighbours of every volume of a territory group, by the same
/// test as [`neighbours_of`] (the pass of the original that sizes the graph's
/// block: the squared ground distance of the centres below the square of the
/// integer sum of the radii). The original returns the block's size and the
/// offsets of the lists, which are a function of these counts (the table of
/// `s16` offsets rounded up to four bytes, then each list of the count byte
/// and the indices rounded up to four bytes).
#[doc(alias = "func_8080011C_subaddierouteDll")]
pub fn neighbour_counts<W: SpatialWorld>(world: &mut W, group: i32) -> Vec<usize> {
    let count = world.territory_volume_count(group) as i32;
    let mut counts = Vec::new();
    for volume in 0..count {
        let node = world.territory_volume(group, volume);
        let mut neighbours = 0;
        for other_index in 0..count {
            if volume != other_index {
                let other = world.territory_volume(group, other_index);
                let radii = i32::from(other.whole_radius) + i32::from(node.whole_radius);
                if distance_squared_xz(&node.centre, &other.centre)
                    < radii.wrapping_mul(radii) as f32
                {
                    neighbours += 1;
                }
            }
        }
        counts.push(neighbours);
    }
    counts
}

/// The list of the neighbours of one volume of a territory group: the
/// volumes (other than itself) whose centres lie closer, in the ground
/// plane, than the sum of the two radii (the squared distance below the
/// square of the integer sum; touching cylinders are not neighbours), in
/// ascending order. The original writes the count and then the indices into
/// the block it is given; the list's length is the count.
#[doc(alias = "func_8080024C_subaddierouteDll")]
pub fn neighbours_of<W: SpatialWorld>(world: &mut W, group: i32, volume: i32) -> Vec<u8> {
    let count = world.territory_volume_count(group) as i32;
    let node = world.territory_volume(group, volume);
    let mut list = Vec::new();
    for other_index in 0..count {
        if other_index != volume {
            let other = world.territory_volume(group, other_index);
            let radii = i32::from(node.whole_radius) + i32::from(other.whole_radius);
            if distance_squared_xz(&node.centre, &other.centre) < radii.wrapping_mul(radii) as f32 {
                list.push(other_index as u8);
            }
        }
    }
    list
}

/// Turns the actor away from a point: its target yaw becomes the opposite of
/// the heading to the point, and unless it already faces that yaw (within 40
/// degrees) it turns towards it ([`turn_yaw`]).
///
/// # Panics
///
/// As [`yaw_between_points`], [`normalize_degrees`] and [`turn_yaw`].
#[doc(alias = "func_808005B0_subaddierouteDll")]
pub fn turn_away_from<W>(
    world: &mut W,
    actor: ActorIndex,
    point: &ShortVec3,
    limit: f32,
    speed: f32,
    acceleration: f32,
) where
    W: ActorWorld + EngineWorld,
{
    let mut target = Vec3::ZERO;
    short_to_float(&mut target, point);
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = normalize_degrees(yaw_between_points(&this.position, &target) + 180.0);
    if !this.facing_target(40.0) {
        turn_yaw(world, actor, limit, speed, acceleration);
    }
}

/// Tries one heading against the tests a steering step runs: the blockers
/// (unless [`SteerOptions::IGNORE_BLOCKERS`]), the territory's volumes
/// (unless `IGNORE_VOLUMES`) and the wall probe (unless `IGNORE_WALLS`; its
/// heading jitters by an integer from -20 to 20 degrees, drawn only when the
/// first two tests passed). A heading that passes becomes the actor's target
/// yaw and the result is true; the first test that fails ends the try.
///
/// # Panics
///
/// As the three tests.
#[doc(alias = "func_8080160C_subaddierouteDll")]
pub fn try_heading<W: SteerWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    heading: f32,
    distance: f32,
    options: SteerOptions,
) -> bool {
    if !options.has(SteerOptions::IGNORE_BLOCKERS)
        && !clear_of_blockers(world, actor, result, heading, distance)
    {
        return false;
    }
    if !options.has(SteerOptions::IGNORE_VOLUMES)
        && !stays_in_territory(world, actor, result, heading, distance)
    {
        return false;
    }
    if !options.has(SteerOptions::IGNORE_WALLS) {
        let jitter = world.rng_mut().next_int_in(PROBE_JITTER.0, PROBE_JITTER.1) as f32;
        if !clear_of_walls(world, actor, result, jitter + heading, distance, options) {
            return false;
        }
    }
    world.actors_mut().get_mut(actor).target_yaw = heading;
    true
}

/// Whether a step of `distance` along `heading` stays clear of the
/// territory's blockers; if not, the result gets [`SteerBlock::BLOCKER`].
///
/// A blocker stops the step when the step's line meets the blocker's circle
/// at two points, both ahead of the actor, the nearer within the step (the
/// step ending exactly on the circle does not count). The blockers are
/// tested from the last to the first.
///
/// # Panics
///
/// As [`set_xz_direction`].
#[doc(alias = "func_808006D0_subaddierouteDll")]
pub fn clear_of_blockers<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    heading: f32,
    distance: f32,
) -> bool {
    let group = world.actors().get(actor).territory.territory_group();
    let count = world.territory_blocker_count(group);
    if count == 0 {
        return true;
    }
    let mut step = Vec3::ZERO;
    set_xz_direction(&mut step, heading, distance);
    let position = world.actors().get(actor).position;
    for blocker in (0..i32::from(count)).rev() {
        let zone = world.territory_blocker(group, blocker);
        if let Some(RayCircleHits::Two(first, second)) =
            ray_circle_intersection_xz(&position, &step, &zone.centre, f32::from(zone.whole_radius))
            && first >= 0.0
            && second >= 0.0
            && min_f32(first, second) < 1.0
        {
            result.block.add(SteerBlock::BLOCKER);
            return false;
        }
    }
    true
}

/// Whether a step of `distance` along `heading` stays inside the chain of
/// the territory's volumes: the step is walked from the actor's volume to a
/// volume that overlaps it and holds the point where the step leaves the
/// first, and so on, until its end lies in one (true) or no unvisited
/// neighbour holds the crossing point (false, and the result gets
/// [`SteerBlock::LEAVES_TERRITORY`]).
///
/// # Panics
///
/// As [`set_xz_direction`] and [`next_volume`] (a walk through more than
/// [`VISITED_CAPACITY`] volumes), and if the territory's graph is missing.
#[doc(alias = "func_80800828_subaddierouteDll")]
pub fn stays_in_territory<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    heading: f32,
    distance: f32,
) -> bool {
    let territory = world.actors().get(actor).territory;
    let mut volume = territory.territory_volume();
    let group = territory.territory_group();
    let mut position = world.actors().get(actor).position;
    let mut step = Vec3::ZERO;
    set_xz_direction(&mut step, heading, distance);
    let end = Vec3::new(position.x + step.x, position.y, position.z + step.z);
    // The original stores the volume in a halfword and ends the list with -1:
    // a volume of -1 is an empty list.
    let mut visited: Vec<i16> = Vec::new();
    if volume as i16 != -1 {
        visited.push(volume as i16);
    }
    loop {
        let zone = world.territory_volume(group, volume);
        let radius = f32::from(zone.whole_radius);
        if is_point_in_circle_xz(&zone.centre, radius, &end) {
            return true;
        }
        let entry = match ray_circle_intersection_xz(&position, &step, &zone.centre, radius) {
            None => return true,
            Some(RayCircleHits::One(first)) => first,
            Some(RayCircleHits::Two(first, second)) => max_f32(first, second),
        };
        if entry < 0.0 {
            return true;
        }
        position.x += step.x * entry;
        position.z += step.z * entry;
        step.x -= step.x * entry;
        step.z -= step.z * entry;
        match next_volume(world, &position, group, volume, &mut visited) {
            Some(place) => volume = place as i32,
            None => {
                result.block.add(SteerBlock::LEAVES_TERRITORY);
                return false;
            }
        }
    }
}

/// The neighbour of `volume` (in the graph of `group`) that holds `point`
/// and is not yet in `visited`; it is appended to `visited`. The result is
/// the neighbour's **place in the volume's list**, not its volume number
/// (G: the caller uses it as the volume number); `None` when no unvisited
/// neighbour holds the point.
///
/// `visited` is the original's array of `s16` without its terminator.
///
/// # Panics
///
/// If the directory or the group's graph does not exist, or `volume` has no
/// list (the original reads through a NULL handle or beside the block); and
/// if a volume would be appended to a list that already holds
/// [`VISITED_CAPACITY`] (the original writes behind its array; glitch
/// candidate).
#[doc(alias = "func_80800F34_subaddierouteDll")]
pub fn next_volume<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    point: &Vec3,
    group: i32,
    volume: i32,
    visited: &mut Vec<i16>,
) -> Option<usize> {
    let list = world
        .framework()
        .kit
        .routes
        .groups
        .as_ref()
        .expect("route: the graph directory does not exist")
        .get(usize::try_from(group).expect("route: the actor has no territory group"))
        .expect("route: the group lies outside the graph directory")
        .as_ref()
        .expect("route: the group has no graph (no actor acquired it)")
        .neighbours
        .get(usize::try_from(volume).expect("route: the actor has no territory volume"))
        .expect("route: the volume lies outside the group's graph")
        .clone();
    for (place, &neighbour) in list.iter().enumerate() {
        if visited.contains(&i16::from(neighbour)) {
            continue;
        }
        let zone = world.territory_volume(group, i32::from(neighbour));
        if is_point_in_circle_xz(&zone.centre, f32::from(zone.whole_radius), point) {
            mark_visited(visited, i16::from(neighbour));
            return Some(place);
        }
    }
    None
}

/// Appends a volume to the list of visited volumes.
///
/// # Panics
///
/// If the list already holds [`VISITED_CAPACITY`] volumes (the original writes
/// behind its array; glitch candidate).
fn mark_visited(visited: &mut Vec<i16>, volume: i16) {
    assert!(
        visited.len() < VISITED_CAPACITY,
        "route: the walk through the territory visits more than {VISITED_CAPACITY} volumes (the original writes behind its list)"
    );
    visited.push(volume);
}

/// Whether a step of `distance` along `heading` is free of walls: where the
/// actor's volume asks for the wall probe ([`SteerOptions::ALWAYS_PROBE_WALLS`]
/// probes anywhere), a segment is cast along the step at 0.6 of the marker's
/// radius above the actor. A hit fails the test; if the wall has a ground
/// direction the result gets one of the two wall bits, by the side the
/// wall's direction lies on (a hit with no direction adds no bit).
///
/// # Panics
///
/// If the actor has no marker, and as [`markers::radius`] and
/// [`add_assign_xz_direction`].
#[doc(alias = "func_80800A74_subaddierouteDll")]
pub fn clear_of_walls<W: SteerWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    heading: f32,
    distance: f32,
    options: SteerOptions,
) -> bool {
    let territory = world.actors().get(actor).territory;
    if !options.has(SteerOptions::ALWAYS_PROBE_WALLS)
        && !world
            .territory_volume_has_walls(territory.territory_group(), territory.territory_volume())
    {
        return true;
    }
    let this = world.actors().get(actor);
    let (position, filter, marker) = (this.position, this.collision_filter, this.marker);
    let mut from = position;
    let mut to = position;
    add_assign_xz_direction(&mut to, heading, distance);
    let marker = marker.expect("the actor has a marker");
    from.y += PROBE_FACTOR * markers::radius(world, marker);
    to.y = from.y;
    let mut normal = Vec3::ZERO;
    if world
        .map_segment_hit(&from, &mut to, &mut normal, SurfaceFlags(filter))
        .is_some()
    {
        if let Some(direction) = yaw_of_xz_vector(&normal) {
            let difference = signed_angle_difference(heading + 180.0, direction);
            result.block.add(if difference > 0.0 {
                SteerBlock::WALL_ON_OTHER_SIDE
            } else {
                SteerBlock::WALL_ON_ONE_SIDE
            });
        }
        return false;
    }
    true
}

/// The markers of a cube's props that carry the marker flag, in the prop
/// array's order. The range is asked once, before the props are read.
fn markers_in_cube<W: ActorWorld + SpatialWorld>(world: &W, cube: CubeRef) -> Vec<MarkerId> {
    let range = world.prop_range(cube);
    world
        .framework()
        .props
        .in_range(range)
        .filter_map(|prop| {
            let prop = world.framework().props.prop(prop);
            prop.flags.is_marker().then(|| {
                prop.marker()
                    .expect("a marker's prop in a cube holds its marker")
            })
        })
        .collect()
}

/// Searches the cubes (the caller's list, or the cubes around the actor and
/// the outside cube) for the first marker whose sphere overlaps the actor's
/// probe sphere: 0.7 of the actor's marker radius, centred 0.6 of that ahead
/// of the actor's centre along `heading`. The marker counts when
/// [`obstacle_sphere`] gives it a sphere. On a find the result gets the
/// sphere's centre (stored as three `s16`, each converted before its store),
/// the marker and [`SteerBlock::OBSTACLE`], and the result is true.
///
/// # Panics
///
/// If the actor has no marker; as [`float_to_short`] for a centre component
/// outside the `i32` range (the components before it are stored by then); and
/// as [`markers::radius`].
#[doc(alias = "func_80800D88_subaddierouteDll")]
pub fn find_obstacle<W: SteerWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    heading: f32,
    options: SteerOptions,
    cubes: Option<&[CubeRef]>,
) -> bool {
    let own = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let radius = markers::radius(world, own) * OBSTACLE_RADIUS_FACTOR;
    let mut probe = world.actors().get(actor).position;
    add_assign_short_to_float(&mut probe, &world.markers().get(own).centre);
    add_assign_xz_direction(&mut probe, heading, PROBE_FACTOR * radius);
    let cubes = match cubes {
        Some(cubes) => cubes.to_vec(),
        None => {
            let position = world.actors().get(actor).position;
            world.cubes_around_and_outside(&position)
        }
    };
    for cube in cubes {
        for marker in markers_in_cube(world, cube) {
            if let Some(sphere) = obstacle_sphere(world, own, marker, options) {
                let squared = distance_squared(&probe, &sphere.centre);
                if squared < (radius + sphere.radius) * (radius + sphere.radius) {
                    float_to_short(&mut result.obstacle_position, &sphere.centre);
                    result.obstacle = Some(marker);
                    result.block.add(SteerBlock::OBSTACLE);
                    return true;
                }
            }
        }
    }
    false
}

/// How `other` counts as an obstacle for the actor whose marker is `own`:
/// the actor's own marker is [`ObstacleKind::Own`]; with
/// [`SteerOptions::AVOID_ACTORS`] an actor's marker is [`ObstacleKind::Actor`]
/// if the actor blocks routes and [`ObstacleKind::PassableActor`] if not;
/// with [`SteerOptions::AVOID_PLAYER`] a marker of kind 0 is
/// [`ObstacleKind::Player`]; any other is [`ObstacleKind::Other`].
///
/// # Panics
///
/// If the actor array does not exist and the marker belongs to an actor.
#[doc(alias = "func_808016F0_subaddierouteDll")]
pub fn obstacle_kind(
    framework: &Framework,
    own: MarkerId,
    other: MarkerId,
    options: SteerOptions,
) -> ObstacleKind {
    if own == other {
        return ObstacleKind::Own;
    }
    let marker = framework.markers.get(other);
    if options.has(SteerOptions::AVOID_ACTORS) && marker.has_actor() {
        let actor = framework.actors.of_marker(&framework.markers, other);
        return if framework.actors.get(actor).lifecycle.blocks_routes() {
            ObstacleKind::Actor
        } else {
            ObstacleKind::PassableActor
        };
    }
    if options.has(SteerOptions::AVOID_PLAYER) && marker.packed.kind() == 0 {
        return ObstacleKind::Player;
    }
    ObstacleKind::Other
}

/// The sphere `other` is tested with, for the actor whose marker is `own`:
/// for a blocking actor, the actor's position plus its marker's centre, with
/// 0.7 of the **asker's** marker radius; for the player, the main player's
/// hit sphere with four times its radius; none for any other kind.
///
/// # Panics
///
/// As [`obstacle_kind`] and [`markers::radius`].
#[doc(alias = "func_80801784_subaddierouteDll")]
pub fn obstacle_sphere<W: SteerWorld>(
    world: &mut W,
    own: MarkerId,
    other: MarkerId,
    options: SteerOptions,
) -> Option<ObstacleSphere> {
    match obstacle_kind(world.framework(), own, other, options) {
        ObstacleKind::Actor => {
            let other_actor = world.actors().of_marker(world.markers(), other);
            let radius = markers::radius(world, own) * OBSTACLE_RADIUS_FACTOR;
            let mut centre = world.actors().get(other_actor).position;
            add_assign_short_to_float(&mut centre, &world.markers().get(other).centre);
            Some(ObstacleSphere { centre, radius })
        }
        ObstacleKind::Player => {
            let (centre, radius) = world.main_player_hit_sphere();
            Some(ObstacleSphere {
                centre,
                radius: radius * PLAYER_SPHERE_FACTOR,
            })
        }
        ObstacleKind::Own | ObstacleKind::Other | ObstacleKind::PassableActor => None,
    }
}

/// Limits a step to the distance to an anchor point (the octagon
/// approximation of the ground distance) and keeps it at least 1.2 times the
/// actor's scale times its model radius (read as unsigned).
#[doc(alias = "func_8080183C_subaddierouteDll")]
pub fn limit_step(framework: &Framework, actor: ActorIndex, distance: f32, anchor: &Vec3) -> f32 {
    let this = framework.actors.get(actor);
    let limited = min_f32(distance, distance_xz_octagon(&this.position, anchor));
    max_f32(
        limited,
        (this.scale * MIN_STEP_FACTOR) * f32::from(this.model_radius.cast_unsigned()),
    )
}

/// Makes sure the actor's territory group has a graph and counts the actor as
/// a user of it. The directory is made on first use. An actor without a
/// territory group of its own takes the group of its respawn record, if it
/// has one.
///
/// A new graph is built with the original's calls in the original's order:
/// the number of volumes, the counting pass ([`neighbour_counts`], run only
/// for its calls), then the list of every volume ([`neighbours_of`]).
///
/// # Panics
///
/// If the actor has no group from either source (the original indexes the
/// slot -1; glitch candidate), if the group lies outside the directory, and
/// as [`RouteGraphs::init`], [`neighbour_counts`] and [`neighbours_of`].
#[doc(alias = "subaddierouteDll_entrypoint_1")]
pub fn acquire_route<W: ActorWorld + SpatialWorld>(world: &mut W, actor: ActorIndex) {
    let mut group = world.actors().get(actor).territory.territory_group();
    if world.framework().kit.routes.groups.is_none() {
        let count = world.territory_group_count();
        world.framework_mut().kit.routes.init(count);
    }
    if group < 0 {
        let framework = world.framework();
        if let Some(record) = framework.respawns.of_actor(framework.actors.get(actor)) {
            let home = record.home_territory.group();
            if home != 0 {
                group = home as i32 - 1;
            }
        }
    }
    let volumes = world.territory_volume_count(group) as i32;
    let slot = route_slot_mut(world.framework_mut(), group);
    if let Some(graph) = slot {
        graph.users = graph.users.wrapping_add(1);
        return;
    }
    // The block's size is not needed (D-20); the pass is made for its calls.
    neighbour_counts(world, group);
    let neighbours = (0..volumes)
        .map(|volume| neighbours_of(world, group, volume))
        .collect();
    *route_slot_mut(world.framework_mut(), group) = Some(RouteGraph {
        neighbours,
        users: 1,
    });
}

/// The graph slot of a territory group.
///
/// # Panics
///
/// If the directory does not exist, or the group is -1 or lies outside it
/// (the original reads beside its block).
fn route_slot_mut(framework: &mut Framework, group: i32) -> &mut Option<RouteGraph> {
    framework
        .kit
        .routes
        .groups
        .as_mut()
        .expect("route: the graph directory does not exist")
        .get_mut(usize::try_from(group).expect("route: the actor has no territory group"))
        .expect("route: the group lies outside the graph directory")
}

/// Drops one user of the actor's territory group's graph; at 0 the graph is
/// freed. The group is the actor's own, not the respawn record's that
/// [`acquire_route`] may have taken (G).
///
/// # Panics
///
/// If the directory does not exist, the actor has no group of its own, or
/// the group has no graph (the original reads a count beside its block).
#[doc(alias = "subaddierouteDll_entrypoint_2")]
pub fn release_route(framework: &mut Framework, actor: ActorIndex) {
    let group = framework.actors.get(actor).territory.territory_group();
    let slot = route_slot_mut(framework, group);
    let graph = slot
        .as_mut()
        .expect("route: the group has no graph to release");
    graph.users = graph.users.wrapping_sub(1);
    if graph.users == 0 {
        *slot = None;
    }
}

/// Whether this frame is one of the four the actor's marker number picks: the
/// frame counter's low two bits equal the number's.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "subaddierouteDll_entrypoint_4")]
pub fn is_turn_frame<W: ActorWorld + EngineWorld>(world: &W, actor: ActorIndex) -> bool {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let number = i32::from(world.markers().get(marker).stamp.number());
    world.frame_counter().masked(3) == number & 3
}

/// Turns the actor after a steering step: away from the obstacle when the
/// step found one ([`SteerBlock::OBSTACLE`]), else damped towards its target
/// yaw ([`turn_yaw`]).
///
/// # Panics
///
/// As [`turn_away_from`] and [`turn_yaw`].
#[doc(alias = "subaddierouteDll_entrypoint_5")]
pub fn turn_after_step<W>(
    world: &mut W,
    actor: ActorIndex,
    obstacle: &ShortVec3,
    block: SteerBlock,
    limit: f32,
    speed: f32,
    acceleration: f32,
) where
    W: ActorWorld + EngineWorld,
{
    if block.has_any(SteerBlock::OBSTACLE) {
        turn_away_from(world, actor, obstacle, limit, speed, acceleration);
    } else {
        turn_yaw(world, actor, limit, speed, acceleration);
    }
}

/// Turns the actor to a random yaw ([`turn_randomly`], with the value 0)
/// unless the last step met a blocker, an obstacle or a wall
/// ([`SteerBlock::KEEPS_HEADING`]); then it does not turn and the result is
/// false. The offsets are whole degrees.
///
/// # Panics
///
/// As [`turn_randomly`].
#[doc(alias = "subaddierouteDll_entrypoint_6")]
pub fn turn_randomly_unless_blocked<W>(
    world: &mut W,
    actor: ActorIndex,
    block: SteerBlock,
    mask: u32,
    chance: f32,
    min_offset: i32,
    max_offset: i32,
) -> bool
where
    W: ActorWorld + EngineWorld,
{
    if block.has_any(SteerBlock::KEEPS_HEADING) {
        return false;
    }
    turn_randomly(
        world,
        actor,
        mask,
        0,
        chance,
        min_offset as f32,
        max_offset as f32,
    )
}

/// The turn between two tries of [`steer`]: 30 degrees.
const STEER_STEP: f32 = 30.0;

/// How many pairs of tries [`steer`] makes after the wanted heading.
const STEER_PAIRS: usize = 4;

/// Steers the actor: tries the wanted heading, then, alternating, four
/// steps of 30 degrees to each side, the side of the goal first, until one
/// heading passes [`try_heading`] (it becomes the actor's target yaw and the
/// result is true); false after nine tries.
///
/// The result's block and obstacle are cleared first. With an `anchor` the
/// step is limited ([`limit_step`]). The cube search is asked for the actor's
/// position once; with [`SteerOptions::FIND_OBSTACLE`] the obstacle search
/// over those cubes ([`find_obstacle`], for the wanted heading before the
/// swap) comes first. [`SteerOptions::SWAP_HEADINGS`] swaps the two headings
/// before the tries.
///
/// # Panics
///
/// As the functions it calls.
#[doc(alias = "subaddierouteDll_entrypoint_7")]
pub fn steer<W: SteerWorld>(
    world: &mut W,
    actor: ActorIndex,
    result: &mut SteerResult,
    headings: Headings,
    distance: f32,
    options: SteerOptions,
    anchor: Option<&Vec3>,
) -> bool {
    result.clear_block();
    let distance = match anchor {
        Some(anchor) => limit_step(world.framework(), actor, distance, anchor),
        None => distance,
    };
    let position = world.actors().get(actor).position;
    let cubes = world.cubes_around_and_outside(&position);
    let Headings {
        mut wanted,
        mut goal,
    } = headings;
    if options.has(SteerOptions::FIND_OBSTACLE) {
        find_obstacle(world, actor, result, wanted, options, Some(&cubes));
    }
    if options.has(SteerOptions::SWAP_HEADINGS) {
        std::mem::swap(&mut wanted, &mut goal);
    }
    let side = signed_angle_difference(goal, wanted);
    if try_heading(world, actor, result, wanted, distance, options) {
        return true;
    }
    let (first, second) = if side < 0.0 {
        (-STEER_STEP, STEER_STEP)
    } else {
        (STEER_STEP, -STEER_STEP)
    };
    let (mut heading_a, mut heading_b) = (wanted, wanted);
    for _ in 0..STEER_PAIRS {
        heading_a = normalize_degrees(heading_a + first);
        if try_heading(world, actor, result, heading_a, distance, options) {
            return true;
        }
        heading_b = normalize_degrees(heading_b + second);
        if try_heading(world, actor, result, heading_b, distance, options) {
            return true;
        }
    }
    false
}

/// The two headings of a steering step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Headings {
    /// The heading tried first.
    pub wanted: f32,
    /// The heading the alternatives turn towards: they start on its side.
    pub goal: f32,
}

/// Whether the zone's cylinder (strictly inside its height, strictly inside
/// its circle) holds the position.
fn holds_strictly(zone: &ZoneVolume, position: &Vec3) -> bool {
    let half = f32::from(zone.half_height);
    zone.centre.y - half < position.y
        && position.y < zone.centre.y + half
        && is_point_in_circle_xz(&zone.centre, f32::from(zone.whole_radius), position)
}

/// The first neighbour of `volume` in the group's graph (a volume number, not
/// a place in the list) that `holds` the position.
///
/// # Panics
///
/// As [`next_volume`] for a missing directory, graph or list.
fn neighbour_holding<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    group: i32,
    volume: i32,
    holds: impl Fn(&ZoneVolume) -> bool,
) -> Option<u8> {
    let list = world
        .framework()
        .kit
        .routes
        .groups
        .as_ref()
        .expect("route: the graph directory does not exist")
        .get(usize::try_from(group).expect("route: the actor has no territory group"))
        .expect("route: the group lies outside the graph directory")
        .as_ref()
        .expect("route: the group has no graph (no actor acquired it)")
        .neighbours
        .get(usize::try_from(volume).expect("route: the actor has no territory volume"))
        .expect("route: the volume lies outside the group's graph")
        .clone();
    list.into_iter()
        .find(|&neighbour| holds(&world.territory_volume(group, i32::from(neighbour))))
}

/// Puts the actor back at the fallback position.
fn reset_position<W: ActorWorld>(world: &mut W, actor: ActorIndex, fallback: &Vec3) {
    world.actors_mut().get_mut(actor).position = *fallback;
}

/// Keeps the actor's territory volume up to date as it moves. Inside a
/// blocker (strictly inside its height and circle) the position is reset to
/// `fallback` and the result is true. Inside its own volume the result is
/// false. Inside an overlapping neighbour that becomes the actor's volume
/// (false). Otherwise the position is reset (true).
///
/// # Panics
///
/// If the directory, the group's graph or the volume's list is missing when
/// a neighbour is looked for, and as the territory getters.
#[doc(alias = "subaddierouteDll_entrypoint_8")]
pub fn follow_territory<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    fallback: &Vec3,
) -> bool {
    let territory = world.actors().get(actor).territory;
    let (group, volume) = (territory.territory_group(), territory.territory_volume());
    let blockers = world.territory_blocker_count(group);
    for blocker in 0..i32::from(blockers) {
        let zone = world.territory_blocker(group, blocker);
        if holds_strictly(&zone, &world.actors().get(actor).position) {
            reset_position(world, actor, fallback);
            return true;
        }
    }
    let zone = world.territory_volume(group, volume);
    if holds_strictly(&zone, &world.actors().get(actor).position) {
        return false;
    }
    let position = world.actors().get(actor).position;
    if let Some(neighbour) =
        neighbour_holding(world, group, volume, |z| holds_strictly(z, &position))
    {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_territory_volume(i32::from(neighbour));
        return false;
    }
    reset_position(world, actor, fallback);
    true
}

/// Whether the cylinder of a zone holds the position (its height bounds are
/// inclusive here, [`is_point_in_cylinder`]).
fn holds_in_cylinder(zone: &ZoneVolume, position: &Vec3) -> bool {
    let half = f32::from(zone.half_height);
    is_point_in_cylinder(
        &zone.centre,
        f32::from(zone.whole_radius),
        half,
        -half,
        position,
    )
}

/// As [`follow_territory`], with another test and another way out of a
/// blocker: the cylinder test ([`is_point_in_cylinder`]); inside a blocker
/// the position is reset at once with `reset_at_once`, else the actor is slid
/// back out of the blocker's circle ([`PhysicsWorld::slide_out_of_circle`]);
/// if that does not apply the result is true without a reset; else the other
/// blockers are tested for the position (the circle only) and the first one
/// that holds it resets the position (true). The search over the blockers
/// ends at the first blocker that held the position.
///
/// # Panics
///
/// As [`follow_territory`].
#[doc(alias = "subaddierouteDll_entrypoint_9")]
pub fn follow_territory_sliding<W: ActorWorld + SpatialWorld + PhysicsWorld>(
    world: &mut W,
    actor: ActorIndex,
    fallback: &Vec3,
    reset_at_once: bool,
) -> bool {
    let territory = world.actors().get(actor).territory;
    let (group, volume) = (territory.territory_group(), territory.territory_volume());
    let blockers = i32::from(world.territory_blocker_count(group));
    for blocker in 0..blockers {
        let zone = world.territory_blocker(group, blocker);
        if !holds_in_cylinder(&zone, &world.actors().get(actor).position) {
            continue;
        }
        if reset_at_once {
            reset_position(world, actor, fallback);
            return true;
        }
        let mut position = world.actors().get(actor).position;
        let slid = world.slide_out_of_circle(
            &mut position,
            fallback,
            &zone.centre,
            f32::from(zone.whole_radius),
        );
        world.actors_mut().get_mut(actor).position = position;
        if !slid {
            return true;
        }
        for other in 0..blockers {
            let zone = world.territory_blocker(group, other);
            if other != blocker
                && is_point_in_circle_xz(
                    &zone.centre,
                    f32::from(zone.whole_radius),
                    &world.actors().get(actor).position,
                )
            {
                reset_position(world, actor, fallback);
                return true;
            }
        }
        break;
    }
    let zone = world.territory_volume(group, volume);
    if holds_in_cylinder(&zone, &world.actors().get(actor).position) {
        return false;
    }
    let position = world.actors().get(actor).position;
    if let Some(neighbour) =
        neighbour_holding(world, group, volume, |z| holds_in_cylinder(z, &position))
    {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_territory_volume(i32::from(neighbour));
        return false;
    }
    reset_position(world, actor, fallback);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directory_has_a_slot_per_group_and_none_without_groups() {
        let mut graphs = RouteGraphs::default();
        graphs.init(3);
        assert_eq!(graphs.groups, Some(vec![None, None, None]));
        graphs.init(0);
        assert_eq!(graphs.groups, None);
        graphs.init(65_536);
        assert_eq!(graphs.groups, None, "the count is stored in an s16");
    }

    #[test]
    #[should_panic(expected = "does not fit the directory's s16 count")]
    fn a_group_count_that_wraps_negative_panics() {
        RouteGraphs::default().init(32_768);
    }

    #[test]
    fn the_visited_list_holds_31_volumes_and_a_32nd_panics() {
        // The original's array holds 32 halfwords, one of them the terminator.
        assert_eq!(VISITED_CAPACITY, 31);
        let mut visited = vec![0i16; VISITED_CAPACITY - 1];
        mark_visited(&mut visited, 5);
        assert_eq!(visited.len(), VISITED_CAPACITY);
        assert_eq!(visited.last(), Some(&5));
        let panicked = std::panic::catch_unwind(move || mark_visited(&mut visited, 6));
        assert!(panicked.is_err());
    }

    /// A framework with two markers: marker 0 is the steering actor's, marker
    /// 1 belongs to actor 0 (which blocks routes if `blocks`) and has kind 0
    /// if `player`.
    fn framework_with_other(blocks: bool, other_has_actor: bool, player: bool) -> Framework {
        let mut framework = Framework::default();
        let mut actor = crate::actors::framework::array::Actor::default();
        actor.lifecycle.set_blocks_routes(blocks);
        framework.actors = crate::actors::framework::array::Actors::from_actors(vec![actor]);
        let other = framework.markers.get_mut(MarkerId(1));
        other.flags = u16::from(other_has_actor);
        other.set_actor_index(ActorIndex(0));
        other.packed.set_kind(if player { 0 } else { 5 });
        framework
    }

    #[test]
    fn a_marker_is_classified_by_the_options_in_the_order_own_actor_player_other() {
        let (own, other) = (MarkerId(0), MarkerId(1));
        let all = SteerOptions(0x3);
        let framework = framework_with_other(true, true, true);
        assert_eq!(obstacle_kind(&framework, own, own, all), ObstacleKind::Own);
        assert_eq!(
            obstacle_kind(&framework, own, other, all),
            ObstacleKind::Actor
        );
        let framework = framework_with_other(false, true, true);
        assert_eq!(
            obstacle_kind(&framework, own, other, all),
            ObstacleKind::PassableActor
        );
        // Without the actor option the player's kind decides, then "other".
        assert_eq!(
            obstacle_kind(&framework, own, other, SteerOptions::AVOID_PLAYER),
            ObstacleKind::Player
        );
        let framework = framework_with_other(true, true, false);
        assert_eq!(
            obstacle_kind(&framework, own, other, SteerOptions::AVOID_PLAYER),
            ObstacleKind::Other
        );
        assert_eq!(
            obstacle_kind(&framework, own, other, SteerOptions(0)),
            ObstacleKind::Other
        );
    }

    #[test]
    fn the_step_is_limited_by_the_anchor_and_by_the_scaled_radius() {
        let mut framework = Framework::default();
        let actor = crate::actors::framework::array::Actor {
            scale: 2.0,
            model_radius: -1,
            ..crate::actors::framework::array::Actor::default()
        };
        framework.actors = crate::actors::framework::array::Actors::from_actors(vec![actor]);
        let anchor = Vec3::new(100.0, 0.0, 0.0);
        // The radius is read unsigned: 2 * 1.2 * 65535 is far above the step.
        let least = limit_step(&framework, ActorIndex(0), 50.0, &anchor);
        assert_eq!(least, (2.0 * 1.2) * 65535.0);
        framework.actors.get_mut(ActorIndex(0)).model_radius = 10;
        assert_eq!(limit_step(&framework, ActorIndex(0), 500.0, &anchor), 100.0);
        assert_eq!(limit_step(&framework, ActorIndex(0), 50.0, &anchor), 50.0);
        assert_eq!(limit_step(&framework, ActorIndex(0), 1.0, &anchor), 24.0);
    }

    #[test]
    fn the_result_keeps_the_obstacle_position_when_the_block_is_cleared() {
        let mut result = SteerResult {
            obstacle_position: ShortVec3 { x: 1, y: 2, z: 3 },
            block: SteerBlock(0x1F),
            obstacle: Some(MarkerId(4)),
        };
        result.clear_block();
        assert_eq!(result.block, SteerBlock(0));
        assert_eq!(result.obstacle, None);
        assert_eq!(result.obstacle_position, ShortVec3 { x: 1, y: 2, z: 3 });
    }

    #[test]
    fn the_option_and_block_bits_are_where_the_plan_puts_them() {
        assert!(SteerOptions(0x2800).has(SteerOptions::FIND_OBSTACLE));
        assert!(!SteerOptions(0x1000).has(SteerOptions::SWAP_HEADINGS));
        let mut block = SteerBlock::default();
        block.add(SteerBlock::WALL_ON_OTHER_SIDE);
        assert!(block.has_any(SteerBlock::KEEPS_HEADING));
        assert!(!block.has_any(SteerBlock::BLOCKER));
    }

    /// A framework whose actor 0 has the territory group `group` (or none).
    fn framework_with_graphs(group: Option<i32>, users: i16) -> Framework {
        let mut framework = Framework::default();
        let mut actor = crate::actors::framework::array::Actor::default();
        actor.territory.0 = group.map_or(0, |g| ((g + 1) as u32) << 25);
        framework.actors = crate::actors::framework::array::Actors::from_actors(vec![actor]);
        framework.kit.routes.groups = Some(vec![
            None,
            Some(RouteGraph {
                neighbours: vec![vec![1], vec![0]],
                users,
            }),
        ]);
        framework
    }

    #[test]
    fn releasing_drops_users_and_frees_the_graph_at_zero() {
        let mut framework = framework_with_graphs(Some(1), 2);
        release_route(&mut framework, ActorIndex(0));
        let graph = framework.kit.routes.groups.as_ref().unwrap()[1]
            .as_ref()
            .unwrap();
        assert_eq!(graph.users, 1);
        release_route(&mut framework, ActorIndex(0));
        assert_eq!(framework.kit.routes.groups.as_ref().unwrap()[1], None);
    }

    #[test]
    fn the_user_count_wraps_like_the_originals_halfword() {
        let mut framework = framework_with_graphs(Some(1), i16::MIN);
        release_route(&mut framework, ActorIndex(0));
        let graph = framework.kit.routes.groups.as_ref().unwrap()[1]
            .as_ref()
            .unwrap();
        assert_eq!(graph.users, i16::MAX);
    }

    #[test]
    #[should_panic(expected = "the group has no graph to release")]
    fn releasing_a_group_without_a_graph_panics() {
        let mut framework = framework_with_graphs(Some(0), 1);
        release_route(&mut framework, ActorIndex(0));
    }

    #[test]
    #[should_panic(expected = "the actor has no territory group")]
    fn releasing_an_actor_without_a_group_panics() {
        let mut framework = framework_with_graphs(None, 1);
        release_route(&mut framework, ActorIndex(0));
    }

    #[test]
    fn free_drops_the_directory_and_reset_clears_the_whole_result() {
        let mut framework = framework_with_graphs(Some(1), 1);
        framework.kit.routes.free();
        assert_eq!(framework.kit.routes.groups, None);
        let mut result = SteerResult {
            obstacle_position: ShortVec3 { x: 1, y: 2, z: 3 },
            block: SteerBlock(0x1F),
            obstacle: Some(MarkerId(4)),
        };
        result.reset();
        assert_eq!(result, SteerResult::default());
    }
}
