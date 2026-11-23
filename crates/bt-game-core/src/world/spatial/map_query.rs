//! The map's collision queries across its two layers and its sections
//! (`core2/1E97EF0.c`, `func_800BE600` to `func_800BFA1C`; plan
//! `g1/spatial_map.md` F2 to F14 with the helpers H1 and H2).
//!
//! Step rest_spatial_map ports the thirteen functions of the map as one body
//! of geometry: the floor probe ([`probe_ground_height`] and its two
//! callers), the map's hit model ([`map_hit_model`], [`set_map_hit_model`]),
//! the floor triangles and the path test ([`gather_map_floor_triangles`],
//! [`map_path_is_clear`]), the three queries across sections and layers
//! ([`map_segment_hit`], [`map_sweep_hit`], [`map_sphere_hit`]), the ray
//! ([`map_ray_hit`]), the registration as a collision provider
//! ([`register_map_collision`]) and the box test ([`in_map_bounds`]).
//!
//! Original globals: the map block `D_801285B0` is `world::scene`'s state,
//! read through `SceneWorld::map_layer_geometry`, `map_sections_enabled` and
//! `map_opaque_bounds`; its +0x1B0 (`D_80128760`, the model of the layer the
//! last query hit) is `SceneWorld::last_hit_model` and `set_last_hit_model`
//! (Q-4b1-2: three state methods and a fourth to write). The last hit
//! (`D_80127938`, `D_8012795C`) is `world::spatial`'s own
//! ([`Spatial::last_hit`](super::Spatial::last_hit)); a layer's query gets
//! it copied out of the state and stores it back, as the placed-model
//! wrappers of [`segment_query`](super::segment_query) do.
//!
//! Equivalence decisions:
//!
//! * The sections' queries and the floor and path tests of the sections are
//!   [`GeometryWorld`] up-calls (the leaf `map_sections`); the layers'
//!   queries are the module's own (`segment_query`, `sphere_query`,
//!   `floor_query`), run on the lists the layer's handles name
//!   ([`ModelQueryWorld::collision_list`], [`ModelQueryWorld::vertex_list`]).
//! * The original reaches a layer's vertex set by the record's `vertex_idx`
//!   byte; `map_layer_geometry` has chosen it, so `LayerGeometry::vertices`
//!   is the set the draw flips to. A layer whose collision is on but which
//!   has no collision list or vertex set makes the original read through
//!   NULL; the port panics with its own message (glitch candidate, never
//!   reached in the game: the map's loader makes both for every layer that
//!   has a model).
//! * The probes' float result: `func_800BEA64` and `func_800BED50` are
//!   declared without a result in the decompilation, and their callers read
//!   `$f0`, which still holds the probe's result; the port returns it
//!   (\[D\]).
//! * `func_800BF340`'s `scale` is declared an integer and passed on as a
//!   float; the port takes the float.
//! * `func_800BEE40` passes three words of its caller's frame to the
//!   sections' test; they are its own first three arguments (the caller's
//!   `from`, `to` and `direction`), as the signature says.
//!
//! Bugs of the original: none reproduced here.

use super::collision_list::{LastHit, ModelGeometry};
use super::floor_query::{FloorTriangle, gather_floor_triangles, path_is_clear};
use super::segment_query::{ModelQueryWorld, segment_hit};
use super::sphere_query::{sphere_hit, sweep_hit};
use super::{GeometryWorld, SurfaceFlags, TriangleHit};
use crate::actors::framework::world::AssetRef;
use crate::subsystems::collision::{CollisionProvider, CollisionWorld};
use crate::world::scene::{MapLayer, SceneWorld};
use bt_core::math::vec3::{Vec3, add_assign, copy, set_length, subtract, subtract_assign};

/// What the map's queries reach: the state of `world::spatial` and the
/// engine (the random numbers of the probe, the lists the layers' handles
/// name), the scene's state methods, and the sections' leaf.
pub trait MapQueryWorld: ModelQueryWorld + SceneWorld + GeometryWorld {}

impl<W: ModelQueryWorld + SceneWorld + GeometryWorld> MapQueryWorld for W {}

/// Where the first cast of the probe starts above the position.
const PROBE_FIRST_ABOVE: f32 = 200.0;
/// Where the first cast of the probe ends below the position.
const PROBE_FIRST_BELOW: f32 = 2000.0;
/// The first later cast starts this far above the position (150, then 300
/// more each time) ...
const PROBE_STEP_ABOVE_START: i32 = 150;
const PROBE_STEP_ABOVE: i32 = 300;
/// ... and ends this far below it (1000, then 2000 more each time), until it
/// would end 51000 below.
const PROBE_STEP_BELOW_START: i32 = 1000;
const PROBE_STEP_BELOW: i32 = 2000;
const PROBE_BELOW_LIMIT: i32 = 51000;
/// How far the later casts' ends move sideways at most.
const PROBE_JITTER: f32 = 1.0;
/// How far the box of the map's opaque layer is grown for `in_map_bounds`.
const BOUNDS_MARGIN: i32 = 100;

/// F2 \[fixed\]. The height of the ground below a position: a cast from 200
/// above to 2,000 below; then up to 25 casts from ever higher to ever lower
/// with both ends shifted by random amounts (four draws per cast: start x,
/// start z, end x, end z, also when the cast then hits); the y of the end
/// the hit moved; 0 without a hit.
///
/// `skip` is the mask of triangle flags the casts ignore.
#[doc(alias = "func_800BE600")]
pub fn probe_ground_height<W: MapQueryWorld>(
    world: &mut W,
    position: &Vec3,
    skip: SurfaceFlags,
) -> f32 {
    let mut normal = Vec3::ZERO;
    let mut start = *position;
    start.y += PROBE_FIRST_ABOVE;
    let mut end = *position;
    end.y -= PROBE_FIRST_BELOW;
    if map_segment_hit(world, &start, &mut end, &mut normal, skip).is_some() {
        return end.y;
    }
    let mut above = PROBE_STEP_ABOVE_START;
    let mut below = PROBE_STEP_BELOW_START;
    while below < PROBE_BELOW_LIMIT {
        start = *position;
        end = *position;
        start.x += world.rng_mut().next_float_in(-PROBE_JITTER, PROBE_JITTER);
        start.y += above as f32;
        start.z += world.rng_mut().next_float_in(-PROBE_JITTER, PROBE_JITTER);
        end.x += world.rng_mut().next_float_in(-PROBE_JITTER, PROBE_JITTER);
        end.y -= below as f32;
        end.z += world.rng_mut().next_float_in(-PROBE_JITTER, PROBE_JITTER);
        if map_segment_hit(world, &start, &mut end, &mut normal, skip).is_some() {
            return end.y;
        }
        above += PROBE_STEP_ABOVE;
        below += PROBE_STEP_BELOW;
    }
    0.0
}

/// F3 \[fixed\]. The probe that skips water. \[D\]: declared without a
/// result; the probe's float stays in the result register. No caller in the
/// game.
#[doc(alias = "func_800BEA64")]
pub fn ground_height_below_ignoring_water<W: MapQueryWorld>(world: &mut W, position: &Vec3) -> f32 {
    probe_ground_height(world, position, SurfaceFlags::WATER)
}

/// F4 \[fixed\]. The model of the layer the last map query hit (the map
/// provider's owner query); `None` for no hit or a layer without a model.
#[doc(alias = "func_800BEB4C")]
pub fn map_hit_model<W: SceneWorld>(world: &W) -> Option<AssetRef> {
    world.last_hit_model()
}

/// F5 \[fixed\]. Stores that model (the sections' queries do). \[D\]: `int`
/// without a result.
#[doc(alias = "func_800BEB58")]
pub fn set_map_hit_model<W: SceneWorld>(world: &mut W, model: Option<AssetRef>) {
    world.set_last_hit_model(model);
}

/// F6 \[fixed, 4b\]. The probe that skips all five materials. \[D\]:
/// declared without a result.
#[doc(alias = "func_800BED50")]
pub fn ground_height_below<W: MapQueryWorld>(world: &mut W, position: &Vec3) -> f32 {
    probe_ground_height(world, position, SurfaceFlags::ALL_MATERIALS)
}

/// Runs a query on the lists of one layer.
///
/// # Panics
///
/// For a layer without a collision list or a vertex set: the original
/// passes NULL to the query (glitch candidate, not reached in the game).
fn with_layer_geometry<W: MapQueryWorld, R>(
    world: &W,
    layer: MapLayer,
    query: impl FnOnce(&ModelGeometry<'_>) -> R,
) -> R {
    let geometry = world.map_layer_geometry(layer);
    let (Some(collision), Some(vertices)) = (geometry.collision, geometry.vertices) else {
        panic!("the map's layer has collision on but no collision list or vertex set");
    };
    query(&ModelGeometry {
        list: world.collision_list(collision),
        vertices: world.vertex_list(vertices),
    })
}

/// A hit query on the lists of one layer: the last hit is copied out of the
/// state, the query runs, the last hit is stored back.
fn layer_query<W: MapQueryWorld>(
    world: &mut W,
    layer: MapLayer,
    query: impl FnOnce(&mut LastHit, &ModelGeometry<'_>) -> Option<TriangleHit>,
) -> Option<TriangleHit> {
    let mut last_hit = world.spatial().last_hit;
    let hit = with_layer_geometry(world, layer, |geometry| query(&mut last_hit, geometry));
    world.spatial_mut().last_hit = last_hit;
    hit
}

/// Whether a layer's collision is on (the record's byte, tested against 0).
fn collision_on<W: SceneWorld>(world: &W, layer: MapLayer) -> bool {
    world.map_layer_geometry(layer).collision_enabled != 0
}

/// F7 \[fixed\]. The floor triangles of the opaque layer (if its collision
/// is on, with the origin zero); only when that finds none, the sections'.
/// The count found.
#[doc(alias = "func_800BED70")]
pub fn gather_map_floor_triangles<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    found: &mut Vec<FloorTriangle>,
    limit: i32,
    min_normal_y: f32,
) -> i32 {
    if collision_on(world, MapLayer::Opaque) {
        let origin = Vec3::ZERO;
        let count = with_layer_geometry(world, MapLayer::Opaque, |geometry| {
            gather_floor_triangles(geometry, from, to, &origin, found, limit, min_normal_y)
        });
        if count != 0 {
            return count;
        }
    }
    if world.map_sections_enabled() != 0 {
        return world.gather_section_floor_triangles(from, to, found, limit, min_normal_y);
    }
    0
}

/// F8 \[fixed\]. `true` if the opaque layer (collision on) says the path is
/// clear; else what the sections say; `false` without sections. \[D\]: the
/// sections get the caller's three vectors (the decompilation reads them
/// from the stack).
#[doc(alias = "func_800BEE40")]
pub fn map_path_is_clear<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    normal_y_limit: f32,
) -> bool {
    if collision_on(world, MapLayer::Opaque) {
        let origin = Vec3::ZERO;
        let clear = with_layer_geometry(world, MapLayer::Opaque, |geometry| {
            path_is_clear(geometry, from, to, direction, &origin, normal_y_limit)
        });
        if clear {
            return true;
        }
    }
    if world.map_sections_enabled() != 0 {
        return world.sections_path_is_clear(from, to, direction, normal_y_limit);
    }
    false
}

/// H1 \[preferred\]. The segment against one layer's collision list (the
/// last hit copied out of the state, the query, the last hit stored back).
fn layer_segment_hit<W: MapQueryWorld>(
    world: &mut W,
    layer: MapLayer,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    layer_query(world, layer, |last_hit, geometry| {
        segment_hit(last_hit, geometry, from, to, normal, skip)
    })
}

/// H2 \[preferred\]. The sections' segment query if the map has sections,
/// then the opaque layer's if that missed and its collision is on.
fn sections_then_opaque_segment_hit<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let mut hit = None;
    if world.map_sections_enabled() != 0 {
        hit = world.sections_segment_hit(from, to, normal, skip);
    }
    if hit.is_none() && collision_on(world, MapLayer::Opaque) {
        hit = layer_segment_hit(world, MapLayer::Opaque, from, to, normal, skip);
    }
    hit
}

/// Stores the model of a layer as the model of the last hit.
fn store_layer_model<W: SceneWorld>(world: &mut W, layer: MapLayer) {
    let model = world.map_layer_geometry(layer).model;
    world.set_last_hit_model(model);
}

/// F9 \[fixed, 4b\]. The segment against the map: the model of the last hit
/// is cleared first.
///
/// * Translucent collision on: unless `skip` holds all five material bits,
///   the sections' query (if the map has sections) and, if that missed and
///   the opaque layer's collision is on, the opaque layer's. Then the
///   translucent layer's query: a hit wins and stores that layer's model.
///   Else the sections are asked **again** (if the map has them): a hit is
///   returned, no model stored. Else the first pair's hit, if any, with the
///   opaque layer's model stored.
/// * Translucent collision off: the sections, then the opaque layer; a hit
///   stores the opaque layer's model (also when the sections made it).
///
/// Every later query starts from the `to` the earlier ones left: each hit
/// shortens it.
#[doc(alias = "func_800BEF00")]
pub fn map_segment_hit<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    world.set_last_hit_model(None);
    if !collision_on(world, MapLayer::Translucent) {
        let hit = sections_then_opaque_segment_hit(world, from, to, normal, skip);
        if hit.is_some() {
            store_layer_model(world, MapLayer::Opaque);
        }
        return hit;
    }
    let mut opaque_hit = None;
    if skip.0 & SurfaceFlags::ALL_MATERIALS.0 != SurfaceFlags::ALL_MATERIALS.0 {
        opaque_hit = sections_then_opaque_segment_hit(world, from, to, normal, skip);
    }
    let translucent_hit = layer_segment_hit(world, MapLayer::Translucent, from, to, normal, skip);
    if translucent_hit.is_some() {
        store_layer_model(world, MapLayer::Translucent);
        return translucent_hit;
    }
    if world.map_sections_enabled() != 0 {
        let section_hit = world.sections_segment_hit(from, to, normal, skip);
        if section_hit.is_some() {
            return section_hit;
        }
    }
    if opaque_hit.is_some() {
        store_layer_model(world, MapLayer::Opaque);
    }
    opaque_hit
}

/// F10 \[fixed, 4b\]. The sweep against the sections, then the opaque layer
/// (if its collision is on and the sections missed), then the translucent
/// layer (if its collision is on), whose hit wins. A hit of the first two
/// stores the opaque layer's model, one of the translucent layer its own;
/// the model is cleared first.
#[doc(alias = "func_800BF0E0")]
#[allow(clippy::too_many_arguments)] // the original's six arguments and the world
pub fn map_sweep_hit<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    world.set_last_hit_model(None);
    let mut opaque_hit = None;
    if world.map_sections_enabled() != 0 {
        opaque_hit = world.sections_sweep_hit(from, to, radius, normal, steps, skip);
    }
    if opaque_hit.is_none() && collision_on(world, MapLayer::Opaque) {
        opaque_hit = layer_query(world, MapLayer::Opaque, |last_hit, geometry| {
            sweep_hit(last_hit, geometry, from, to, radius, normal, steps, skip)
        });
    }
    if opaque_hit.is_some() {
        store_layer_model(world, MapLayer::Opaque);
    }
    if !collision_on(world, MapLayer::Translucent) {
        return opaque_hit;
    }
    let translucent_hit = layer_query(world, MapLayer::Translucent, |last_hit, geometry| {
        sweep_hit(last_hit, geometry, from, to, radius, normal, steps, skip)
    });
    if translucent_hit.is_some() {
        store_layer_model(world, MapLayer::Translucent);
        return translucent_hit;
    }
    opaque_hit
}

/// F11 \[fixed\]. The sphere at rest against the sections, then the opaque
/// layer, then the translucent layer (whose hit wins); the model of the last
/// hit as for [`map_sweep_hit`]. The sphere query moves `centre` to where it
/// stands clear.
#[doc(alias = "func_800BF228")]
pub fn map_sphere_hit<W: MapQueryWorld>(
    world: &mut W,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    world.set_last_hit_model(None);
    let mut opaque_hit = None;
    if world.map_sections_enabled() != 0 {
        opaque_hit = world.sections_sphere_hit(centre, radius, normal, skip);
    }
    if opaque_hit.is_none() && collision_on(world, MapLayer::Opaque) {
        opaque_hit = layer_query(world, MapLayer::Opaque, |last_hit, geometry| {
            sphere_hit(last_hit, geometry, centre, radius, normal, skip)
        });
    }
    if opaque_hit.is_some() {
        store_layer_model(world, MapLayer::Opaque);
    }
    if !collision_on(world, MapLayer::Translucent) {
        return opaque_hit;
    }
    let translucent_hit = layer_query(world, MapLayer::Translucent, |last_hit, geometry| {
        sphere_hit(last_hit, geometry, centre, radius, normal, skip)
    });
    if translucent_hit.is_some() {
        store_layer_model(world, MapLayer::Translucent);
        return translucent_hit;
    }
    opaque_hit
}

/// F12 \[fixed, 4b\]. The segment query with the end moved outwards by
/// `length`: the end is `towards`, read at the start; the query runs on the
/// segment from `from` to the end moved on along the segment by `length`;
/// on a hit the point moved back by the same vector is written to `towards`
/// (and `normal`). A miss leaves `towards` untouched. \[D\]: the length is
/// declared an integer and used as a float.
#[doc(alias = "func_800BF340")]
pub fn map_ray_hit<W: MapQueryWorld>(
    world: &mut W,
    from: &Vec3,
    towards: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
    length: f32,
) -> Option<TriangleHit> {
    let mut end = Vec3::ZERO;
    copy(&mut end, towards);
    let mut direction = Vec3::ZERO;
    subtract(&mut direction, &end, from);
    set_length(&mut direction, length);
    add_assign(&mut end, &direction);
    let hit = map_segment_hit(world, from, &mut end, normal, skip)?;
    subtract_assign(&mut end, &direction);
    copy(towards, &end);
    Some(hit)
}

/// F13 \[fixed\]. Sets the map model's record up (the leaf's step), then
/// registers the map as a collision provider.
#[doc(alias = "func_800BF444")]
pub fn register_map_collision<W: SceneWorld + CollisionWorld>(world: &mut W) {
    world.init_map_model();
    world.register_provider(CollisionProvider::Map);
}

/// F14 \[fixed\]. Whether a position lies inside the opaque layer's box
/// grown by 100 on each side (the margin is taken off the whole-unit corner,
/// in 32 bits, before the comparison). The faces count as inside; a
/// coordinate that is not a number passes every comparison.
#[doc(alias = "func_800BFA1C")]
pub fn in_map_bounds<W: SceneWorld>(world: &W, position: &Vec3) -> bool {
    let (low, high) = world.map_opaque_bounds();
    let coordinates = [position.x, position.y, position.z];
    let lows = [low.x, low.y, low.z];
    let highs = [high.x, high.y, high.z];
    for axis in 0..3 {
        if coordinates[axis] < lows[axis].wrapping_sub(BOUNDS_MARGIN) as f32 {
            return false;
        }
        if coordinates[axis] > highs[axis].wrapping_add(BOUNDS_MARGIN) as f32 {
            return false;
        }
    }
    true
}
