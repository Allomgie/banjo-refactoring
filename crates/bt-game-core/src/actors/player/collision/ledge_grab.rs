//! The ledge grab (`LedgeGrab`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the entry into mode 7 (`func_8009788C`) and the three functions of
//! the probe that call no other core function (`func_800967C8`, `func_8009700C`, `func_800970A4`).
//! Wave 4c's rest ports the ledge's two getters (`func_800974FC`, `func_80097524`), the room above
//! the edge (`func_80097530`) and the test whether the player can grab a ledge (`func_800976DC`).

use crate::actors::player::{Player, PlayerSlot, PlayerStateTimerId, PlayersState};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags};
use bt_core::math::angle::yaw_of_xz_vector;
use bt_core::math::geometry::{closest_point_on_triangle_edges, lerp};
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// T2. The ledge grab (+0x98).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct LedgeGrab {
    pub direction: Vec3,
    pub edge: Vec3,
    pub hang_point: Vec3,
    pub aligned: bool,
    pub state: LedgeProbe,
    pub use_hang_point: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum LedgeProbe {
    #[default]
    Unset = 0,
    Found = 1,
    NoLeftWall = 2,
    NoRightWall = 3,
    FloorBelow = 4,
    WallBelow = 5,
}

/// What the two side probes of a ledge found (`func_80096E30`'s answer 0 to 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeProbe {
    /// No wall edge on the left (answer 0).
    LeftMissed,
    /// No wall edge on the right (answer 1).
    RightMissed,
    /// Both edges found with equal normals (answer 2): the point between them.
    Straight(Vec3),
    /// Both edges found with different normals (answer 3): the point between them.
    Bent(Vec3),
    /// The two walls' normals are further apart than 90 degrees, a dot of at most 0.1 (answer 4).
    Apart,
}

/// The bound of the ledge probes: the roster, the collision and the map's geometry.
pub trait LedgeBounds: PlayersState + CollisionWorld + GeometryWorld {}
impl<W: PlayersState + CollisionWorld + GeometryWorld> LedgeBounds for W {}

/// The surfaces the ledge probes skip when they cast a segment (the original's literal 0x420025).
const PROBE_SKIP: SurfaceFlags = SurfaceFlags(0x42_0025);

/// How many candidate edges the original's scratch list `D_80126E30` holds before it runs into the
/// next symbol of the bss layout \[A\].
pub const LEDGE_HIT_CAPACITY: usize = 10;

/// One candidate wall edge: the ray's distance to it, its end points, the wall's normal and the
/// point the ray meets it (the original's `Hit967C8`, 0x34 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LedgeHit {
    pub distance: f32,
    pub start: Vec3,
    pub end: Vec3,
    pub normal: Vec3,
    pub point: Vec3,
}

/// The candidate edges of one search (the original's scratch `D_80126E30`: a count, then the
/// records; the first record's distance doubles as the nearest distance so far).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LedgeHits {
    pub count: usize,
    pub hits: [LedgeHit; LEDGE_HIT_CAPACITY],
}

impl LedgeHits {
    /// Appends a record.
    ///
    /// # Panics
    ///
    /// With "ledge hit list full" when the list holds [`LEDGE_HIT_CAPACITY`] records: the original
    /// writes beside its scratch list then (glitch candidate; the capacity is from the bss layout).
    fn push(&mut self, hit: LedgeHit) {
        assert!(self.count < LEDGE_HIT_CAPACITY, "ledge hit list full");
        self.hits[self.count] = hit;
        self.count += 1;
    }
}

impl LedgeGrab {
    /// The yaw of the direction towards the wall; 0 for a direction without a horizontal part
    /// (`func_800974FC`).
    #[doc(alias = "func_800974FC")]
    pub fn yaw(&self) -> f32 {
        yaw_of_xz_vector(&self.direction).unwrap_or(0.0)
    }

    /// The state the last probe left (`func_80097524`; the original hands out the byte).
    #[doc(alias = "func_80097524")]
    pub fn state(&self) -> LedgeProbe {
        self.state
    }

    /// Enters the collision mode 7: the grab is aligned, and the update starts from the hang point
    /// (`func_8009788C`).
    #[doc(alias = "func_8009788C")]
    pub fn enter(&mut self) {
        self.aligned = true;
        self.use_hang_point = true;
    }
}

/// Tests one edge of a floor triangle against the ray and keeps the nearest edges in `hits`
/// (`func_800967C8`): the wall must face the ray and the ray must meet it within the edge's length,
/// and the map must see the path as clear for a wall that steep.
///
/// # Panics
///
/// With "ledge hit list full" at the eleventh edge at the same distance (the list holds ten edges).
#[doc(alias = "func_800967C8")]
pub fn test_wall_edge<W: GeometryWorld>(
    world: &mut W,
    hits: &mut LedgeHits,
    start: &Vec3,
    end: &Vec3,
    origin: &Vec3,
    direction: &Vec3,
) {
    let mut edge = Vec3::ZERO;
    vec3::subtract(&mut edge, end, start);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let mut edge_flat = Vec3::new(edge.x, 0.0, edge.z);
    vec3::normalize(&mut edge_flat);
    let mut normal = Vec3::ZERO;
    vec3::cross(&mut normal, &edge_flat, &up);
    let facing = vec3::dot(direction, &normal);
    if facing >= 0.0 {
        return;
    }
    let plane_distance = vec3::dot(&normal, start);
    let origin_distance = vec3::dot(&normal, origin);
    let t = (plane_distance - origin_distance) / facing;
    if origin_distance < plane_distance {
        return;
    }
    let hit_point = Vec3::new(
        origin.x + direction.x * t,
        origin.y + direction.y * t,
        origin.z + direction.z * t,
    );
    let mut edge_direction = Vec3::new(edge.x, 0.0, edge.z);
    vec3::normalize(&mut edge_direction);
    let to_hit = Vec3::new(hit_point.x - start.x, 0.0, hit_point.z - start.z);
    let along = vec3::dot(&to_hit, &edge_direction);
    if along < 0.0 {
        return;
    }
    if along > vec3::length(&edge) {
        return;
    }
    if world.map_path_is_clear(start, end, &normal, 0.028) {
        let distance = vec3::distance(origin, &hit_point);
        if hits.hits[0].distance < distance {
            return;
        }
        if distance < hits.hits[0].distance {
            hits.count = 0;
        }
        hits.push(LedgeHit {
            distance,
            start: *start,
            end: *end,
            normal,
            point: hit_point,
        });
    }
}

/// Casts a segment from a height above a point to a height below it and returns the normal of what
/// it hits (`func_8009700C`; the original returns 1 and fills the caller's normal on a hit).
#[doc(alias = "func_8009700C")]
pub fn floor_below<W: CollisionWorld>(
    world: &mut W,
    point: &Vec3,
    top: f32,
    bottom: f32,
) -> Option<Vec3> {
    let start = Vec3::new(point.x, point.y + top, point.z);
    let mut end = Vec3::new(point.x, point.y + bottom, point.z);
    let mut normal = Vec3::ZERO;
    world
        .segment_hit(&start, &mut end, &mut normal, PROBE_SKIP)
        .map(|_| normal)
}

/// Whether a segment from `origin` along `direction` for `range` hits something
/// (`func_800970A4`).
#[doc(alias = "func_800970A4")]
pub fn side_blocked<W: CollisionWorld>(
    world: &mut W,
    origin: &Vec3,
    direction: &Vec3,
    range: f32,
) -> bool {
    let mut end = Vec3::ZERO;
    vec3::add_scaled(&mut end, origin, direction, range);
    let mut normal = Vec3::ZERO;
    world
        .segment_hit(origin, &mut end, &mut normal, PROBE_SKIP)
        .is_some()
}

/// How far from the probe's origin along the wall the two side probes start.
const PROBE_SIDE: f32 = 30.0;

/// Looks for the wall's edge on either side of `origin` (`func_80096E30`, with `func_80096DD4`
/// merged into [`nearest_wall_edge`]): two segments, `reach` ahead of the origin shifted `back`
/// along `direction`, turned `skew` degrees away from each other, each 30 to its side. Two edges
/// with normals within 90 degrees of each other turn `direction` to point between the walls.
///
/// # Panics
///
/// With "ledge hit list full" as [`nearest_wall_edge`] does.
#[doc(alias = "func_80096E30")]
pub fn probe_sides<W: GeometryWorld>(
    world: &mut W,
    direction: &mut Vec3,
    origin: &Vec3,
    reach: f32,
    back: f32,
    skew: f32,
) -> EdgeProbe {
    let mut shifted = Vec3::ZERO;
    vec3::scale_into(&mut shifted, direction, back);
    let mut centre = Vec3::ZERO;
    vec3::add(&mut centre, origin, &shifted);
    let mut ahead = Vec3::ZERO;
    vec3::scale_into(&mut ahead, direction, reach);
    let (mut left_turn, mut right_turn) = (Vec3::ZERO, Vec3::ZERO);
    vec3::rotate_y(&mut left_turn, &ahead, -skew);
    vec3::rotate_y(&mut right_turn, &ahead, skew);
    let mut left_side = Vec3::new(ahead.z, ahead.y, -ahead.x);
    let mut right_side = Vec3::new(-ahead.z, ahead.y, ahead.x);
    vec3::set_length(&mut left_side, PROBE_SIDE);
    vec3::set_length(&mut right_side, PROBE_SIDE);
    let (mut left_start, mut right_start) = (Vec3::ZERO, Vec3::ZERO);
    vec3::add(&mut left_start, &centre, &left_side);
    vec3::add(&mut right_start, &centre, &right_side);
    let (mut left_end, mut right_end) = (Vec3::ZERO, Vec3::ZERO);
    vec3::add(&mut left_end, &left_start, &left_turn);
    vec3::add(&mut right_end, &right_start, &right_turn);
    let Some((left_point, left_normal)) = nearest_wall_edge(world, &left_start, &left_end) else {
        return EdgeProbe::LeftMissed;
    };
    let Some((right_point, right_normal)) = nearest_wall_edge(world, &right_start, &right_end)
    else {
        return EdgeProbe::RightMissed;
    };
    if vec3::dot(&left_normal, &right_normal) <= 0.1 {
        return EdgeProbe::Apart;
    }
    let mut middle = Vec3::ZERO;
    lerp(&mut middle, &left_point, &right_point, 0.5);
    vec3::add(direction, &left_normal, &right_normal);
    vec3::scale_assign(direction, -0.5);
    vec3::normalize(direction);
    if vec3::equal(&left_normal, &right_normal) {
        EdgeProbe::Straight(middle)
    } else {
        EdgeProbe::Bent(middle)
    }
}

/// The state timer that keeps the player from grabbing again right after letting go.
const LEDGE_COOLDOWN: PlayerStateTimerId = PlayerStateTimerId(7);

impl<W: AnimationEvaluator> Player<W> {
    /// Leaves the collision mode 7: the grab is aligned, and the cooldown of 0.2 seconds starts
    /// (`func_80097858`; the original is called without an argument, the player is still in the
    /// first argument register).
    #[doc(alias = "func_80097858")]
    pub fn leave_ledge_grab(&mut self) {
        self.ledge_grab.aligned = true;
        self.state_timers.set(LEDGE_COOLDOWN, 0.2);
    }
}

/// Finds the nearest near-vertical wall edge that the segment from `from` to `to` crosses and returns
/// the point on it and the wall's normal (`func_80096ACC`; `func_80096DD4` only copies its two inputs
/// and is merged into it). The point's height runs along the edge's longer horizontal axis.
///
/// # Panics
///
/// With "ledge hit list full" as [`test_wall_edge`] does.
#[doc(alias = "func_80096ACC")]
#[doc(alias = "func_80096DD4")]
pub fn nearest_wall_edge<W: GeometryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
) -> Option<(Vec3, Vec3)> {
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, to, from);
    let lowest = |a: f32, b: f32| if a < b { a } else { b };
    let highest = |a: f32, b: f32| if a > b { a } else { b };
    let box_min = Vec3::new(
        lowest(from.x, to.x),
        lowest(from.y, to.y),
        lowest(from.z, to.z),
    );
    let mut box_max = Vec3::new(
        highest(from.x, to.x),
        highest(from.y, to.y),
        highest(from.z, to.z),
    );
    box_max.y += 100.0;
    let mut triangles = Vec::new();
    if world.gather_map_floor_triangles(&box_min, &box_max, &mut triangles, 15, 0.98) == 0 {
        return None;
    }
    let mut hits = LedgeHits::default();
    hits.hits[0].distance = NO_LEDGE_DISTANCE;
    for triangle in &triangles {
        let mut corners = [Vec3::ZERO; 3];
        for (corner, short) in corners.iter_mut().zip(triangle.0.iter()) {
            vec3::short_to_float(corner, short);
        }
        test_wall_edge(world, &mut hits, &corners[0], &corners[1], from, &direction);
        test_wall_edge(world, &mut hits, &corners[1], &corners[2], from, &direction);
        test_wall_edge(world, &mut hits, &corners[2], &corners[0], from, &direction);
    }
    let nearest = hits.hits[0];
    if nearest.distance == NO_LEDGE_DISTANCE {
        return None;
    }
    let mut point = nearest.point;
    let (start, end) = (nearest.start, nearest.end);
    point.y = if abs_f32(start.z - end.z) < abs_f32(start.x - end.x) {
        remap_clamped(point.x, start.x, end.x, start.y, end.y)
    } else {
        remap_clamped(point.z, start.z, end.z, start.y, end.y)
    };
    Some((point, nearest.normal))
}

/// The distance the search starts from: no edge found yet.
const NO_LEDGE_DISTANCE: f32 = 1e5;

/// Whether the side probes next to the ledge point are free (`func_80097104`; the original returns
/// 0 when blocked): two segments, at the point and 50 below it, reach to the side the player moves
/// towards.
#[doc(alias = "func_80097104")]
pub fn headroom_clear<W: PlayersState + CollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
    point: &Vec3,
    radius: f32,
) -> bool {
    let state = world.player(player);
    let direction = state.ledge_grab.direction;
    let mut heading = state.physics.velocity();
    let mut inset = Vec3::ZERO;
    vec3::scale_into(&mut inset, &direction, radius);
    let mut top = Vec3::ZERO;
    vec3::subtract(&mut top, point, &inset);
    let mut side = Vec3::ZERO;
    vec3::cross(&mut side, &direction, &Vec3::new(0.0, 1.0, 0.0));
    heading.y = 0.0;
    vec3::normalize(&mut heading);
    let side_dot = vec3::dot(&side, &heading);
    let bottom = Vec3::new(top.x, top.y - 50.0, top.z);
    if side_dot > 0.0 {
        let range = radius + 4.0;
        if side_blocked(world, &top, &side, range) || side_blocked(world, &bottom, &side, range) {
            return false;
        }
    }
    if side_dot < 0.0 {
        let range = -(radius + 4.0);
        if side_blocked(world, &top, &side, range) || side_blocked(world, &bottom, &side, range) {
            return false;
        }
    }
    true
}

/// Probes for a ledge to grab from `from` and stores what it found in the player's ledge grab
/// (`func_800972BC`): the state of the probe, the edge point and, when the probe gets as far, the
/// hang point (where the player hangs: the edge, pulled back from the wall and down). Answers whether the ledge can be grabbed.
///
/// The side probes turn away from each other by 15 degrees while the grab is aligned, else by 0.
/// A straight wall aligns the grab, a bent one does not; no wall on a side, or walls apart, end it
/// at once. The edge point is checked for room at the sides, then for floor below it.
#[doc(alias = "func_800972BC")]
pub fn probe_ledge<W: LedgeBounds>(world: &mut W, player: PlayerSlot, from: &Vec3) -> bool {
    let (lift, radius) = world.player(player).collision.size();
    let origin = Vec3::new(from.x, from.y + (lift - radius), from.z);
    let ledge = &mut world.player_mut(player).ledge_grab;
    let skew = if ledge.aligned { 15.0 } else { 0.0 };
    let mut direction = ledge.direction;
    let probe = probe_sides(
        world,
        &mut direction,
        &origin,
        radius + PROBE_SIDE,
        -radius * 0.5,
        skew,
    );
    let ledge = &mut world.player_mut(player).ledge_grab;
    ledge.direction = direction;
    let point = match probe {
        EdgeProbe::LeftMissed => {
            ledge.state = LedgeProbe::NoLeftWall;
            return false;
        }
        EdgeProbe::RightMissed | EdgeProbe::Apart => {
            ledge.state = LedgeProbe::NoRightWall;
            return false;
        }
        EdgeProbe::Straight(point) => {
            ledge.aligned = true;
            point
        }
        EdgeProbe::Bent(point) => {
            ledge.aligned = false;
            point
        }
    };
    ledge.edge = point;
    if !headroom_clear(world, player, &point, radius) {
        return false;
    }
    let mut inset = Vec3::ZERO;
    vec3::scale_into(
        &mut inset,
        &world.player(player).ledge_grab.direction,
        radius - 18.0,
    );
    let mut hang = Vec3::ZERO;
    vec3::subtract(&mut hang, &point, &inset);
    hang.y = point.y - lift - 43.0;
    let ledge_state = match floor_below(world, &hang, radius * 0.75 + lift, -50.0) {
        Some(normal) if normal.y > 0.0 => LedgeProbe::FloorBelow,
        Some(_) => LedgeProbe::WallBelow,
        None => {
            let ledge = &mut world.player_mut(player).ledge_grab;
            ledge.hang_point = hang;
            ledge.state = LedgeProbe::Found;
            return true;
        }
    };
    world.player_mut(player).ledge_grab.state = ledge_state;
    false
}

/// One step of the collision mode 7, the ledge grab (`func_800978A4`): probes from the hang point
/// once after entering, else from the player's position. On success the player is put at the hang
/// point with a vertical speed of 1; else it goes back to the position before and keeps the
/// direction it had.
#[doc(alias = "func_800978A4")]
pub fn update_ledge_grab<W: LedgeBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).position.previous();
    let ledge = &mut world.player_mut(player).ledge_grab;
    let start = if ledge.use_hang_point {
        ledge.use_hang_point = false;
        ledge.hang_point
    } else {
        world.player(player).position.get()
    };
    let saved_direction = world.player(player).ledge_grab.direction;
    let target = if probe_ledge(world, player, &start) {
        world.player_mut(player).physics.set_vertical_velocity(1.0);
        world.player(player).ledge_grab.hang_point
    } else {
        world.player_mut(player).ledge_grab.direction = saved_direction;
        previous
    };
    world.player_mut(player).position.set(&target);
}

/// How far in front of the edge the room above it is tested.
const ROOM_REACH: f32 = 25.0;

/// Whether there is room above the ledge for the player (`func_80097530`): a segment from 6 above
/// the point in front of the edge up to the player's height and a bit more, and two spheres at
/// the top and at three quarters of the radius below it, all of them free.
#[doc(alias = "func_80097530")]
pub fn ledge_room_clear<W: PlayersState + CollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let state = world.player(player);
    let (height, radius) = state.collision.size();
    let mut target = Vec3::ZERO;
    vec3::scale_into(&mut target, &state.ledge_grab.direction, ROOM_REACH);
    vec3::add_assign(&mut target, &state.ledge_grab.edge);
    let start = Vec3::new(target.x, target.y + 6.0, target.z);
    let mut end = Vec3::new(target.x, target.y + height + radius + 5.0, target.z);
    let mut normal = Vec3::ZERO;
    if world
        .segment_hit(&start, &mut end, &mut normal, PROBE_SKIP)
        .is_some()
    {
        return false;
    }
    let mut upper = Vec3::new(target.x, target.y + height, target.z);
    if world
        .sphere_hit(&mut upper, radius + 5.0, &mut normal, PROBE_SKIP)
        .is_some()
    {
        return false;
    }
    let mut lower = Vec3::new(target.x, target.y + height - radius * 0.75, target.z);
    world
        .sphere_hit(&mut lower, radius + 5.0, &mut normal, PROBE_SKIP)
        .is_none()
}

/// The contact normal heights between which a surface is no wall to grab: flatter than a wall, steeper
/// than a floor.
const NO_GRAB_NORMAL_Y: (f32, f32) = (0.028, 0.98);

/// Whether the player can grab a ledge now (`func_800976DC`): the cooldown timer is over, the sweep
/// has touched something and the touched surface is a wall or a floor; the direction to the wall is
/// the one from the player's top to the nearest point of the contact triangle's edges; the probe
/// then finds a ledge from the position and again from the hang point it stored.
#[doc(alias = "func_800976DC")]
pub fn can_grab_ledge<W: LedgeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let state = world.player(player);
    if state.state_timers.is_active(LEDGE_COOLDOWN) || state.collision.contact() == 0 {
        return false;
    }
    let normal = state.collision.contact_normal();
    if NO_GRAB_NORMAL_Y.0 < normal.y && NO_GRAB_NORMAL_Y.1 > normal.y {
        return false;
    }
    let mut top = state.position.get();
    let (height, _) = state.collision.size();
    top.y += height;
    let vertices = state.collision.contact_vertices();
    let mut nearest = Vec3::ZERO;
    closest_point_on_triangle_edges(&mut nearest, &vertices, &top);
    let ledge = &mut world.player_mut(player).ledge_grab;
    vec3::subtract(&mut ledge.direction, &nearest, &top);
    ledge.direction.y = 0.0;
    vec3::normalize(&mut ledge.direction);
    if ledge.direction.x == 0.0 && ledge.direction.z == 0.0 {
        return false;
    }
    ledge.aligned = true;
    let from = world.player(player).position.get();
    if !probe_ledge(world, player, &from) {
        return false;
    }
    // The probe overwrites the hang point it starts from at its end: it gets a copy (O8).
    let hang_point = world.player(player).ledge_grab.hang_point;
    probe_ledge(world, player, &hang_point)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(distance: f32) -> LedgeHit {
        LedgeHit {
            distance,
            ..LedgeHit::default()
        }
    }

    #[test]
    fn the_list_holds_ten_edges() {
        let mut hits = LedgeHits::default();
        for i in 0..LEDGE_HIT_CAPACITY {
            hits.push(hit(i as f32));
        }
        assert_eq!(hits.count, LEDGE_HIT_CAPACITY);
        assert_eq!(hits.hits[9].distance, 9.0);
    }

    #[test]
    #[should_panic(expected = "ledge hit list full")]
    fn the_eleventh_edge_writes_beside_the_list() {
        let mut hits = LedgeHits::default();
        for i in 0..=LEDGE_HIT_CAPACITY {
            hits.push(hit(i as f32));
        }
    }

    #[test]
    fn entering_the_ledge_grab_aligns_and_uses_the_hang_point() {
        let mut ledge = LedgeGrab {
            direction: Vec3::ZERO,
            edge: Vec3::ZERO,
            hang_point: Vec3::ZERO,
            aligned: false,
            state: LedgeProbe::NoLeftWall,
            use_hang_point: false,
        };
        ledge.enter();
        assert!(ledge.aligned && ledge.use_hang_point);
        assert_eq!(ledge.state, LedgeProbe::NoLeftWall);
    }

    #[test]
    fn a_zero_direction_has_yaw_zero_and_the_state_is_the_probe() {
        let ledge = LedgeGrab {
            direction: Vec3::ZERO,
            edge: Vec3::ZERO,
            hang_point: Vec3::ZERO,
            aligned: false,
            state: LedgeProbe::WallBelow,
            use_hang_point: false,
        };
        assert_eq!(ledge.yaw(), 0.0);
        assert_eq!(ledge.state(), LedgeProbe::WallBelow);
    }
}
