//! The ledge grab (`LedgeGrab`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the entry into mode 7 (`func_8009788C`) and the three functions of
//! the probe that call no other core function (`func_800967C8`, `func_8009700C`, `func_800970A4`); the
//! rest is the plan's rest.

use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags};
use bt_core::math::vec3::{self, Vec3};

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
}
