//! The collision queries the game asks on top of the providers' three queries:
//! a segment with a margin and its raised form, the ground snap, the sphere
//! push-outs, the two wall slides, a line of sight, a short sweep and its
//! raised form, the copy of a triangle, the two vertical probes and the surface
//! kind of a triangle's flags (`core2/1ED4440.c`, the probes of
//! `core2/1E9F060.c`, `func_800C84B0` of `core2/1EA1DA0.c`; plan
//! `g2/collision_resolve.md`, F1 to F18).
//!
//! The records T3 to T5 ([`SurfaceKind`], [`SurfaceKinds`], [`GroundHit`]) are
//! wave 4b's step K0-D's. The functions are the plan's rest `rest_collision_resolve`.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800FAB50` | [`segment_hit_with_margin`] (F1) |
//! | `func_800FABF4` | [`raised_segment_hit_with_margin`] (F2) |
//! | `func_800FACA0` | [`snap_to_ground`] (F3) |
//! | `func_800FAD68` | [`push_out`] (F4) |
//! | `func_800FAE44` | [`push_out_from`] (F5) |
//! | `func_800FAF78` | [`slide_along`] (F6) |
//! | `func_800FB040` | [`slide_along_sideways`] (F7) |
//! | `func_800FB1B0` | [`line_of_sight_hit`] (F8) |
//! | `func_800FB1EC` | [`visible_path_parameter`] (F9) |
//! | `func_800FB2AC` | [`snap_to_map`] (F10) |
//! | `func_800FB338` | [`surface_below`] (F11) |
//! | `func_800FB350` | [`surface_at`] (F12) |
//! | `func_800FB3C0` | [`short_sweep_hit`] (F13) |
//! | `func_800FB434` | [`raised_sweep_hit`] (F14) |
//! | `func_800FB508` | [`copy_triangle`] (F15) |
//! | `func_800C5BE4` | [`probe`] (F16) |
//! | `func_800C5CC0` | [`probe_in_steps`] (F17) |
//! | `func_800C84B0` | [`surface_kind`] (F18) |
//!
//! Original globals: `D_801357C0` is
//! [`Collision::slide_side`](super::Collision::slide_side) and `D_8011A930` is
//! [`Collision::surface_kinds`](super::Collision::surface_kinds) (ROM content,
//! R-1.10: the adapter reads the table from the build).
//!
//! The functions call the providers' queries of their own module directly
//! ([`segment_hit`], [`sweep_hit`], [`sphere_hit`], [`hit_owner`] of
//! [`cube_props`](super::cube_props), R-reach) and the map's segment query and
//! the last hit's vertices through [`GeometryWorld`].
//!
//! Equivalence decisions:
//!
//! * The original's out-parameters that are also read stay `&mut` (O6): `to` of
//!   the segment and sweep forms is the segment's end and becomes the hit
//!   point, `position` of the push-outs is moved, the ground snap moves the
//!   position's height.
//! * The hit of a query is a [`TriangleHit`], not a pointer (O14): the original
//!   returns the pointer to the triangle and callers test it against NULL
//!   and read its flags.
//! * `func_800FAB50` copies `to` with a K&R call that passes one argument (the
//!   second argument register still holds `to`): the port copies `to`.
//!   `func_800FB3C0` asks the squared distance of its two points with a K&R
//!   call without arguments (the registers still hold both points): the port
//!   passes them.
//! * `func_800FB1EC` hands a single word as the three-float buffer that
//!   `func_800C7A68` fills (the padding beside it takes the rest): the port uses
//!   a [`Vec3`].
//! * `func_800FB338` and `func_800FB350` never find a surface: they answer 0 and
//!   never write the surface word (G4, `docs/DEVIATIONS.md`); reproduced.
//! * `func_800FB508` stores its five fields out of order; nothing can see the
//!   order, the port returns the copy (O6).
//! * The probes write their record's normal through the query: the record's
//!   first twelve bytes are the `normal` argument of the query, as in the
//!   original. `reserved` is cleared by both outcomes, and `spare` (+0x16) is not
//!   touched.
//! * The surface kinds' material key is the flags' bits 12..8
//!   ([`SurfaceFlags::ALL_MATERIALS`]); `SurfaceFlags::material` of the plan's N3
//!   is not on main, the key is taken here (`material_of`).
//! * The bounds of the functions are the narrowest that each needs
//!   ([`CollisionEnv`] for the providers' queries, [`GeometryWorld`] for the
//!   map's, [`CollisionState`] for the state alone); the plan's `ResolveEnv`
//!   is [`mover::ResolveEnv`](super::mover::ResolveEnv).

use super::CollisionState;
use super::cube_props::{CollisionEnv, hit_owner, segment_hit, sphere_hit, sweep_hit};
use crate::actors::framework::world::AssetRef;
use crate::world::spatial::{CollisionTriangle, GeometryWorld, SurfaceFlags, TriangleHit};
use bt_core::math::scalar::abs_f32;
use bt_core::math::spline_path;
use bt_core::math::vec3::{self, Vec3};

/// T3 \[fixed, O2: the kinds come from a ROM table; the code names three\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceKind(pub i32);

impl SurfaceKind {
    /// No material bits.
    pub const NONE: Self = Self(0);
    /// A material the table does not list.
    pub const UNLISTED: Self = Self(1);
    /// Flag bit 17 (water, N3).
    pub const WATER: Self = Self(4);
}

/// T4 \[fixed: ROM content, R-1.10\]. `D_8011A930`: material bits → kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceKinds(pub Vec<(u32, SurfaceKind)>);

/// T5 \[fixed\]. The result of a vertical probe (0x1C bytes, `GroundHit` of
/// `core2/1E9F060.c`): 4c's ground tracker holds several.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroundHit {
    /// +0x00.
    pub normal: Vec3,
    /// +0x0C: the hit point's y, or the end of the probe.
    pub height: f32,
    /// +0x10: the triangle's flags, empty without a hit.
    pub flags: SurfaceFlags,
    /// +0x14: cleared by every probe; no reader found (Q-4b2-12).
    pub reserved: u16,
    /// +0x16: not written by the probe; the tracker clears it (4c names it).
    pub spare: u16,
    /// +0x18 \[O4\].
    pub owner: Option<AssetRef>,
}

/// The ground snap's reach above and below the position (`func_800FACA0`).
const SNAP_ABOVE: f32 = 100.0;
const SNAP_BELOW: f32 = 500.0;
/// The push-out's factor (`func_800FAD68`) and the one of its twin (`func_800FAE44`).
const PUSH_FACTOR: f32 = 1.3;
const PUSH_FROM_FACTOR: f32 = 2.0;
/// The least distance a wall slide moves (`func_800FAF78`, `func_800FB040`).
const LEAST_SLIDE: f32 = 5.0;
/// The turn, in degrees, of the sideways slide's normal per unit of the move's dot.
const SLIDE_TURN: f32 = 45.0;
/// A probe's longest part (`func_800C5CC0`).
const PROBE_PART: f32 = 500.0;
/// How far the map's ray of `func_800FB350` reaches above and below the point.
const SURFACE_REACH: f32 = 20.0;

/// F1 \[fixed\]. The segment from `from` to `to` with its end moved outwards by
/// `margin`: the offset is `to - from` set to the length `margin`, the query
/// runs to `to + offset`, and on a hit `to` is the hit point moved back by the
/// offset. `\[D\]`: the copy of `to` is a K&R call with one argument (the
/// second register is `to`). `to` is left alone without a hit.
#[doc(alias = "func_800FAB50")]
pub fn segment_hit_with_margin<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
    margin: f32,
) -> Option<TriangleHit> {
    let mut end = *to;
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &end, from);
    vec3::set_length(&mut offset, margin);
    vec3::add_assign(&mut end, &offset);
    let hit = segment_hit(world, from, &mut end, normal, skip)?;
    vec3::subtract_assign(&mut end, &offset);
    vec3::copy(to, &end);
    Some(hit)
}

/// F2 \[fixed\]. [`segment_hit_with_margin`] with both ends raised by `lift`;
/// on a hit `to` is lowered back by `lift` (the raise and the lowering are
/// float additions, so `to` can differ from the unraised hit point in the last
/// bit).
#[doc(alias = "func_800FABF4")]
pub fn raised_segment_hit_with_margin<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
    margin: f32,
    lift: f32,
) -> Option<TriangleHit> {
    let mut raised_from = *from;
    let mut raised_to = *to;
    raised_from.y += lift;
    raised_to.y += lift;
    let hit = segment_hit_with_margin(world, &raised_from, &mut raised_to, normal, skip, margin)?;
    raised_to.y -= lift;
    vec3::copy(to, &raised_to);
    Some(hit)
}

/// F3 \[fixed\]. The ground snap: the segment from 100 above the position to 500
/// below it; a hit whose normal faces down and whose triangle is not two-sided
/// is ignored; else the position is raised to the hit point if it lies below
/// it. The original's second argument is unused.
#[doc(alias = "func_800FACA0")]
pub fn snap_to_ground<W: CollisionEnv>(
    world: &mut W,
    position: &mut Vec3,
    _unused: f32,
    skip: SurfaceFlags,
) {
    let mut top = *position;
    let mut bottom = *position;
    top.y += SNAP_ABOVE;
    bottom.y -= SNAP_BELOW;
    let mut normal = Vec3::ZERO;
    if let Some(hit) = segment_hit(world, &top, &mut bottom, &mut normal, skip) {
        if normal.y < 0.0 && hit.triangle.flags.0 & SurfaceFlags::TWO_SIDED.0 == 0 {
            return;
        }
        if position.y < bottom.y {
            position.y = bottom.y;
        }
    }
}

/// F4 \[fixed\]. The sphere of `radius` at the position raised by `lift`; on a
/// hit the position is moved by 1.3 times the answer, and put on the ground
/// ([`snap_to_ground`]) if `snap`.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800FAD68")]
pub fn push_out<W: CollisionEnv>(
    world: &mut W,
    position: &mut Vec3,
    radius: f32,
    lift: f32,
    snap: bool,
    skip: SurfaceFlags,
) {
    let mut centre = Vec3::new(position.x, position.y + lift, position.z);
    let mut push = Vec3::ZERO;
    if sphere_hit(world, &mut centre, radius, &mut push, skip).is_some() {
        position.x += PUSH_FACTOR * push.x;
        position.y += PUSH_FACTOR * push.y;
        position.z += PUSH_FACTOR * push.z;
        if snap {
            snap_to_ground(world, position, lift + radius, skip);
        }
    }
}

/// F5 \[fixed\]. As [`push_out`] with twice the answer, and `pushed` gets the
/// position before the snap (the position itself without a hit).
#[doc(alias = "func_800FAE44")]
pub fn push_out_from<W: CollisionEnv>(
    world: &mut W,
    position: &mut Vec3,
    pushed: &mut Vec3,
    radius: f32,
    lift: f32,
    snap: bool,
    skip: SurfaceFlags,
) {
    let mut centre = Vec3::new(position.x, position.y + lift, position.z);
    let mut push = Vec3::ZERO;
    vec3::copy(pushed, position);
    if sphere_hit(world, &mut centre, radius, &mut push, skip).is_some() {
        let moved = Vec3::new(
            position.x + push.x * PUSH_FROM_FACTOR,
            position.y + push.y * PUSH_FROM_FACTOR,
            position.z + push.z * PUSH_FROM_FACTOR,
        );
        vec3::copy(pushed, &moved);
        vec3::copy(position, &moved);
        if snap {
            snap_to_ground(world, position, lift + radius, skip);
        }
    }
}

/// F6 \[fixed\]. A wall slide: `to` is moved along the normal by the difference
/// of the move and of the raised move against it (negated), at least 5.
/// `\[D\]`: the original's parameters are typed as addresses.
#[doc(alias = "func_800FAF78")]
pub fn slide_along(
    from: &Vec3,
    to: &mut Vec3,
    raised_from: &Vec3,
    raised_to: &Vec3,
    normal: &Vec3,
) {
    let mut moved = Vec3::ZERO;
    let mut raised_moved = Vec3::ZERO;
    let mut difference = Vec3::ZERO;
    vec3::subtract(&mut moved, to, from);
    vec3::subtract(&mut raised_moved, raised_to, raised_from);
    vec3::subtract(&mut difference, &moved, &raised_moved);
    let mut distance = vec3::dot(normal, &difference);
    distance = -distance;
    if distance < LEAST_SLIDE {
        distance = LEAST_SLIDE;
    }
    to.x += distance * normal.x;
    to.y += distance * normal.y;
    to.z += distance * normal.z;
}

/// F7 \[fixed\]. As [`slide_along`] along the normal turned about the Y axis by
/// 45 degrees times the dot of the normal and the difference's direction, to
/// the side remembered ([`Collision::slide_side`](super::Collision::slide_side),
/// renewed from the difference's perpendicular if `renew_side`).
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`vec3::rotate_y`].
#[doc(alias = "func_800FB040")]
pub fn slide_along_sideways<W: CollisionState>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    raised_from: &Vec3,
    raised_to: &Vec3,
    normal: &Vec3,
    renew_side: bool,
) {
    let mut moved = Vec3::ZERO;
    let mut raised_moved = Vec3::ZERO;
    let mut difference = Vec3::ZERO;
    let mut direction = Vec3::ZERO;
    let mut perpendicular = Vec3::ZERO;
    let mut slide = Vec3::ZERO;
    vec3::subtract(&mut moved, to, from);
    vec3::subtract(&mut raised_moved, raised_to, raised_from);
    vec3::subtract(&mut difference, &moved, &raised_moved);
    vec3::normalize_into(&mut direction, &difference);
    vec3::rotate_y(&mut perpendicular, &direction, 90.0);
    let dot = vec3::dot(normal, &direction);
    if renew_side {
        world.collision_mut().slide_side = vec3::dot(normal, &perpendicular);
    }
    let side = if world.collision().slide_side < 0.0 {
        -1.0
    } else {
        1.0
    };
    vec3::rotate_y(&mut slide, normal, side * dot * SLIDE_TURN);
    let mut distance = -vec3::dot(&slide, &difference);
    if distance < LEAST_SLIDE {
        distance = LEAST_SLIDE;
    }
    to.x += distance * slide.x;
    to.y += distance * slide.y;
    to.z += distance * slide.z;
}

/// F8 \[fixed\]. The first hit between the two points, `None` when the way is
/// clear (the segment query of all providers; the end is a copy, the caller's
/// point is not moved).
#[doc(alias = "func_800FB1B0")]
pub fn line_of_sight_hit<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let mut end = *to;
    let mut normal = Vec3::ZERO;
    segment_hit(world, from, &mut end, &mut normal, skip)
}

/// F9 \[fixed\]. The first of `t`, 1 and 0 whose point of the path is in sight of
/// `from` ([`line_of_sight_hit`]); `t` if none is. The path is a spline path's
/// subtype and points ([`spline_path::position`] clamps `t` to 0..1 for the
/// point, the answer is `t` itself).
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800FB1EC")]
pub fn visible_path_parameter<W: CollisionEnv>(
    world: &mut W,
    subtype: u8,
    points: &[Vec3],
    t: f32,
    from: &Vec3,
    skip: SurfaceFlags,
) -> f32 {
    let point = spline_path::position(subtype, points, t);
    if line_of_sight_hit(world, from, &point, skip).is_none() {
        return t;
    }
    let point = spline_path::position(subtype, points, 1.0);
    if line_of_sight_hit(world, from, &point, skip).is_none() {
        return 1.0;
    }
    let point = spline_path::position(subtype, points, 0.0);
    if line_of_sight_hit(world, from, &point, skip).is_none() {
        return 0.0;
    }
    t
}

/// F10 \[fixed\]. The map's segment from `height` above the position to `height`
/// below it, skipping every material ([`SurfaceFlags::ALL_MATERIALS`]); on a hit
/// the position moves to the hit point.
#[doc(alias = "func_800FB2AC")]
pub fn snap_to_map<W: GeometryWorld>(
    world: &mut W,
    position: &mut Vec3,
    height: f32,
) -> Option<TriangleHit> {
    let offset = Vec3::new(0.0, height, 0.0);
    let mut top = Vec3::ZERO;
    let mut bottom = Vec3::ZERO;
    let mut normal = Vec3::ZERO;
    vec3::add(&mut top, position, &offset);
    vec3::subtract(&mut bottom, position, &offset);
    let hit = world.map_segment_hit(&top, &mut bottom, &mut normal, SurfaceFlags::ALL_MATERIALS)?;
    vec3::copy(position, &bottom);
    Some(hit)
}

/// F11 \[fixed\]. Always `false` (no surface found); `height` gets the point's
/// y (G4).
#[doc(alias = "func_800FB338")]
pub fn surface_below(point: &Vec3, height: &mut f32) -> bool {
    *height = point.y;
    false
}

/// F12 \[fixed\]. The surface word cleared and `height` the position's y; then
/// [`snap_to_map`] 20 either way and [`surface_below`] on a hit. Always `false`
/// (G4).
#[doc(alias = "func_800FB350")]
pub fn surface_at<W: GeometryWorld>(
    world: &mut W,
    position: &Vec3,
    surface: &mut i32,
    height: &mut f32,
) -> bool {
    *surface = 0;
    *height = position.y;
    let mut ground = *position;
    if snap_to_map(world, &mut ground, SURFACE_REACH).is_none() {
        return false;
    }
    surface_below(&ground, height)
}

/// F13 \[fixed\]. `None` when the points lie farther apart than the radius
/// (`radius * radius < distance²`; equality sweeps); else the providers' sweep.
/// `\[D\]`: the distance is a K&R call without arguments.
#[doc(alias = "func_800FB3C0")]
pub fn short_sweep_hit<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let distance_squared = vec3::distance_squared(from, to);
    if radius * radius < distance_squared {
        return None;
    }
    sweep_hit(world, from, to, radius, normal, steps, skip)
}

/// F14 \[fixed\]. The providers' sweep with both ends raised by `lift`; on a
/// hit `to` is the swept end lowered back.
#[doc(alias = "func_800FB434")]
#[allow(clippy::too_many_arguments)] // the interface's sweep form has eight
pub fn raised_sweep_hit<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    lift: f32,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let raised_from = Vec3::new(from.x, from.y + lift, from.z);
    let mut raised_to = Vec3::new(to.x, to.y + lift, to.z);
    let hit = sweep_hit(
        world,
        &raised_from,
        &mut raised_to,
        radius,
        normal,
        steps,
        skip,
    )?;
    vec3::set(to, raised_to.x, raised_to.y - lift, raised_to.z);
    Some(hit)
}

/// F15 \[fixed\]. A copy of the triangle record (all twelve bytes); the original
/// stores its fields out of order, which nothing can see (O6: returned).
#[doc(alias = "func_800FB508")]
pub fn copy_triangle(triangle: &CollisionTriangle) -> CollisionTriangle {
    *triangle
}

/// F16 \[fixed\]. The vertical segment from `from_y` to `to_y` (added to the
/// position's height) over the position: the map alone when every material is
/// skipped ([`SurfaceFlags::ALL_MATERIALS`]), else every provider. `hit` gets
/// the normal (through the query), the end's height, the triangle's flags (empty
/// without a hit), the cleared `reserved` and the owner of the last hit.
#[doc(alias = "func_800C5BE4")]
pub fn probe<W: CollisionEnv>(
    world: &mut W,
    position: &Vec3,
    from_y: f32,
    to_y: f32,
    skip: SurfaceFlags,
    hit: &mut GroundHit,
) -> Option<TriangleHit> {
    let mut from = *position;
    from.y += from_y;
    let mut to = *position;
    to.y += to_y;
    let triangle = if skip == SurfaceFlags::ALL_MATERIALS {
        world.map_segment_hit(&from, &mut to, &mut hit.normal, skip)
    } else {
        segment_hit(world, &from, &mut to, &mut hit.normal, skip)
    };
    match triangle {
        Some(found) => {
            hit.flags = found.triangle.flags;
            hit.reserved = 0;
        }
        None => {
            hit.flags = SurfaceFlags(0);
            hit.reserved = 0;
        }
    }
    hit.height = to.y;
    hit.owner = hit_owner(world);
    triangle
}

/// F17 \[fixed\]. [`probe`] in two parts when the span exceeds 500 (equality is
/// one probe): the first 500 of it, then, if that found nothing, the rest
/// starting one unit back into the first part.
#[doc(alias = "func_800C5CC0")]
pub fn probe_in_steps<W: CollisionEnv>(
    world: &mut W,
    position: &Vec3,
    from_y: f32,
    to_y: f32,
    skip: SurfaceFlags,
    hit: &mut GroundHit,
) -> Option<TriangleHit> {
    if abs_f32(to_y - from_y) > PROBE_PART {
        if from_y < to_y {
            let found = probe(world, position, from_y, from_y + PROBE_PART, skip, hit);
            if found.is_none() {
                return probe(world, position, from_y + PROBE_PART - 1.0, to_y, skip, hit);
            }
            found
        } else {
            let found = probe(world, position, from_y, from_y - PROBE_PART, skip, hit);
            if found.is_none() {
                return probe(world, position, from_y - PROBE_PART + 1.0, to_y, skip, hit);
            }
            found
        }
    } else {
        probe(world, position, from_y, to_y, skip, hit)
    }
}

/// The key of the kind table: the flags' material bits 12..8.
fn material_of(flags: SurfaceFlags) -> u32 {
    flags.0 & SurfaceFlags::ALL_MATERIALS.0
}

/// F18 \[fixed\]. The kind of surface a triangle's flags give: water (bit 17)
/// first, none for no material bits, the table's kind for the first entry whose
/// key is the material, or unlisted.
#[doc(alias = "func_800C84B0")]
pub fn surface_kind<W: CollisionState>(world: &W, flags: SurfaceFlags) -> SurfaceKind {
    if flags.0 & SurfaceFlags::WATER_SURFACE.0 != 0 {
        return SurfaceKind::WATER;
    }
    let material = material_of(flags);
    if material == 0 {
        return SurfaceKind::NONE;
    }
    world
        .collision()
        .surface_kinds
        .0
        .iter()
        .find(|(key, _)| *key == material)
        .map_or(SurfaceKind::UNLISTED, |(_, kind)| *kind)
}
