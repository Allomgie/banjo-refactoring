//! The collision of the cubes' props: markers and models that stand in the
//! grid, asked by the segment, sweep and sphere queries, and the two marker
//! searches (`core2/1EA6B20.c` and the collision part of `core2/1EC3810.c`:
//! `func_800EA628` and its neighbours).
//!
//! Wave 4b's step K0-world ported the provider registry's three queries, the
//! last hit's owner, the querier's reader and the marker-hit hook's setter and
//! clearer; the rest of the plan (`rest_collision_core`) moved them into the
//! module root `subsystems/collision.rs`, where the plan's section 6 puts F1 to
//! F14 and F35, and ports F15 to F34 here:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800CD230` | [`set_query_margin`] (F15) |
//! | `func_800CD23C` | [`cube_props_segment_hit`] (F16) |
//! | `func_800CD3A8` | [`cube_props_sweep_hit`] (F17) |
//! | `func_800CD544` | [`cube_props_sphere_hit`] (F18) |
//! | `func_800EA628` | [`cube_segment_hit`] (F20) |
//! | `func_800EAA2C` | [`cube_sweep_hit`] (F23) |
//! | `func_800EADFC` | [`cube_sphere_hit`] (F24) |
//! | `func_800EB350` | [`misses_bounds`] (F26) |
//! | `func_800CD6B4` | [`sphere_path_hits_marker`] (F27) |
//! | `func_800CD820` | [`first_marker_on_sweep`] (F28) |
//! | `func_800CDBA8` | [`markers_hit_by_spheres`] (F32) |
//! | `func_800CDFA8` | [`marker_hit`] (F34) |
//!
//! Original globals: `D_8012B010` is [`Collision::query_margin`], `D_8012AF70`
//! and `D_8012AFF0` (the byte list behind it, +0x80) are
//! [`Collision::marker_hits`], `D_801259A0` is [`Collision::bound_factors`]
//! (ROM content, R-1.10: the adapter reads it from the build).
//!
//! The three queries walk the cubes the segment, the sweep or the sphere reaches
//! (the margin added), each cube's props in the order of its range, and then
//! the outside cube. A model prop is tested against its model's collision
//! section, a marker's prop against its custom hooks or its actor's model. The
//! results are the last hit of the walk.
//!
//! Equivalence decisions:
//!
//! * **The provider dispatch keeps its seam.** The plan has the registry's
//!   queries call F16 to F18 directly (R-reach: the same module). The other
//!   plans of this module (`queries`, `mover` and `area`; six specifications
//!   and their adapters) test the registry's `CubeProps` arm with the three
//!   functions as stubs, and the registry is the one place where the arms are
//!   chosen, so [`CubePropsQueries`] stays as the registry's up-call for the arm;
//!   the concrete world forwards each method to the function of the same name
//!   here (one line each). This unit's own specification runs the three
//!   functions for real. See the report's deviations (D1).
//! * **The cube props' bound.** [`CubePropsEnv`] is the plan's `CollisionEnv`
//!   for this file: the state, the actor array, the handlers of a marker, the
//!   framework's up-calls, the asset cache, the grid, the model queries and the
//!   physics' carry contact.
//! * **The prop's asset** is the entry of the type table
//!   ([`prop_model`]), a
//!   signed halfword; the asset cache takes the low 16 bits (the table holds no
//!   id beyond), as `set_model` of the same prop does.
//! * **The hook gets a model prop's head** in the sweep (G2, defined but wrong
//!   behaviour of the original): the first word of a model prop holds its type
//!   and angles, and the original hands it to the hook as if it were a marker.
//!   The port reads it as [`CubeProp::marker`] does (the slot plus one), which
//!   panics for a word that is no marker's: a glitch candidate (the report).
//! * **`func_800EA628`'s bounds test and the others'** use
//!   [`sphere_may_touch_segment`], the conservative test the original calls
//!   `func_800AAEF4`; a model prop's reach is its vertex list's second radius
//!   times the prop's scale, an actor's the measured second radius times its
//!   scale times 1.1 ([`misses_bounds`]) or, in the sweep and the sphere query,
//!   that radius times the scale without the factor, compared with the distance
//!   of the segment's end (the centre) from the actor, the query's radius taken
//!   off (equality is a miss).
//! * **`func_800CD820`'s sweep of spheres** places its first sphere at the
//!   asker's centre plus the segment's start plus the centring offset, a sum of
//!   three vectors the original builds in that order.
//! * **K&R.** `func_800EB350` is called with the segment as two more arguments
//!   of a one-parameter function (`func_80103328`): the port passes the actor
//!   only.
//!
//! Glitch candidates and narrowed domains of this file: G1 ([`markers_hit_by_spheres`]
//! beyond 32 hits), G2 (above), G3 (a segment hit in the player's mode with no
//! player as the asker), and the index of [`marker_hit`] (below the list's
//! 32 places, the callers pass an index below the last count).

use super::{Collision, CollisionQuerier, CollisionState, MarkerHits};
use super::{querier, source_bit};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::handlers::MarkerHandlers;
use crate::actors::framework::markers::{MarkerId, handlers};
use crate::actors::framework::props::tables::prop_model;
use crate::actors::framework::props::{CubeProp, CubePropRef};
use crate::actors::framework::world::{
    ActorWorld, CubeRef, FrameworkWorld, GeometryWorld, GridWorld, HandlerWorld, ModelWorld,
    PhysicsWorld,
};
use crate::subsystems::collision::Asker;
use crate::world::spatial::{PlacedModel, SurfaceFlags, TriangleHit};
use bt_assets::model::Section;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::spatial::sphere_may_touch_segment;
use bt_core::math::vec3::{
    IntVec3, Vec3, add_assign, distance, distance_squared, length, normalize_into, scale_assign,
    scale_into, short_to_float, subtract,
};

/// The cube props' three queries (the plan's F16 to F18, `func_800CD23C`,
/// `func_800CD3A8`, `func_800CD544`): the up-calls the provider dispatch makes
/// for [`CollisionProvider::CubeProps`](super::CollisionProvider::CubeProps)
/// (the equivalence decision above); the concrete world forwards each to the
/// function of the same name of this file.
pub trait CubePropsQueries {
    /// `func_800CD23C`: the segment against the props of the cubes it reaches.
    fn cube_props_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800CD3A8`: the sweep against the props of the cubes it reaches.
    fn cube_props_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800CD544`: the sphere against the props of the cubes it reaches.
    fn cube_props_sphere_hit(
        &mut self,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
}

/// The world this file's functions need (the plan's `CollisionEnv`, F,
/// preferred: one bound for the file): the module's state, the actors and
/// markers, the handlers and custom hits of a marker, the framework's up-calls,
/// the asset cache, the grid, the model queries of `world::spatial` and the
/// physics' carry contact.
pub trait CubePropsEnv:
    CollisionState
    + ActorWorld
    + HandlerWorld
    + FrameworkWorld
    + ModelWorld
    + GridWorld
    + GeometryWorld
    + PhysicsWorld
{
}

impl<
    W: CollisionState
        + ActorWorld
        + HandlerWorld
        + FrameworkWorld
        + ModelWorld
        + GridWorld
        + GeometryWorld
        + PhysicsWorld,
> CubePropsEnv for W
{
}

/// The factor of the actor's bounds in [`misses_bounds`] (a literal of the
/// original).
const BOUNDS_FACTOR: f32 = 1.1;

/// F15 \[fixed\]. Sets the margin added to every cube props query's reach.
#[doc(alias = "func_800CD230")]
pub fn set_query_margin<W: CollisionState>(world: &mut W, margin: f32) {
    world.collision_mut().query_margin = margin;
}

/// F16 \[fixed\]. The segment against the props of every cube it reaches (z, y,
/// x, outermost first), then the outside cube; the last hit.
#[doc(alias = "func_800CD23C")]
pub fn cube_props_segment_hit<W: CubePropsEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let margin = world.collision().query_margin;
    let (min, max) = query_cubes(world, from, to, margin);
    let mut result = None;
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let cube = world.cube_at_coordinates(&IntVec3 { x, y, z });
                result = cube_segment_hit(world, cube, from, to, normal, skip).or(result);
            }
        }
    }
    let outside = world.outside_cube();
    cube_segment_hit(world, outside, from, to, normal, skip).or(result)
}

/// F17 \[fixed\]. As [`cube_props_segment_hit`] for the sweep (x, y, z,
/// outermost first; the reach is the radius plus the margin).
#[doc(alias = "func_800CD3A8")]
pub fn cube_props_sweep_hit<W: CubePropsEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let reach = radius + world.collision().query_margin;
    let (min, max) = query_cubes(world, from, to, reach);
    let mut result = None;
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let cube = world.cube_at_coordinates(&IntVec3 { x, y, z });
                let hit = cube_sweep_hit(world, cube, from, to, radius, normal, steps, skip);
                result = hit.or(result);
            }
        }
    }
    let outside = world.outside_cube();
    cube_sweep_hit(world, outside, from, to, radius, normal, steps, skip).or(result)
}

/// F18 \[fixed\]. As [`cube_props_sweep_hit`] for the sphere: the cubes around
/// the centre, which the model queries may move meanwhile (Q-4b2-2).
#[doc(alias = "func_800CD544")]
pub fn cube_props_sphere_hit<W: CubePropsEnv>(
    world: &mut W,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let reach = radius + world.collision().query_margin;
    let point = *centre;
    let (min, max) = query_cubes(world, &point, &point, reach);
    let mut result = None;
    for x in min.x..=max.x {
        for y in min.y..=max.y {
            for z in min.z..=max.z {
                let cube = world.cube_at_coordinates(&IntVec3 { x, y, z });
                result = cube_sphere_hit(world, cube, centre, radius, normal, skip).or(result);
            }
        }
    }
    let outside = world.outside_cube();
    cube_sphere_hit(world, outside, centre, radius, normal, skip).or(result)
}

/// F19 \[preferred\]. The cube range of a query with its reach (the margin
/// included), its lower y one less: the cube below holds the props that
/// reach up into the range.
fn query_cubes<W: GridWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    reach: f32,
) -> (IntVec3, IntVec3) {
    let (mut min, max) = world.cube_range(from, to, reach);
    min.y = min.y.wrapping_sub(1);
    (min, max)
}

/// F20 \[fixed\]. The segment against one cube's enabled props, in the order
/// of the cube's range; the last hit. A model prop is tested against its
/// model's collision geometry, a marker's prop against its custom hook or its
/// actor's model.
///
/// # Panics
///
/// If the array of cube props does not exist, and as the lookups of the
/// helpers (a marker's prop that holds no marker).
#[doc(alias = "func_800EA628")]
pub fn cube_segment_hit<W: CubePropsEnv>(
    world: &mut W,
    cube: CubeRef,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let range = world.prop_range(cube);
    let mut result = None;
    for prop in world.framework().props.in_range(range) {
        let flags = world.framework().props.prop(prop).flags;
        if !flags.enabled() {
            continue;
        }
        let hit = if flags.is_marker() {
            if !flags.solid() {
                continue;
            }
            let marker = marker_of_prop(world, prop);
            marker_segment_hit(world, marker, from, to, normal, skip)
        } else {
            static_prop_segment_hit(world, prop, from, to, normal, skip)
        };
        result = hit.or(result);
    }
    result
}

/// F23 \[fixed\]. As [`cube_segment_hit`] for the sweep.
#[doc(alias = "func_800EAA2C")]
#[allow(clippy::too_many_arguments)]
pub fn cube_sweep_hit<W: CubePropsEnv>(
    world: &mut W,
    cube: CubeRef,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let range = world.prop_range(cube);
    let mut result = None;
    for prop in world.framework().props.in_range(range) {
        let flags = world.framework().props.prop(prop).flags;
        if !flags.enabled() {
            continue;
        }
        let hit = if flags.is_marker() {
            if !flags.solid() {
                continue;
            }
            let marker = marker_of_prop(world, prop);
            marker_sweep_hit(world, marker, from, to, radius, normal, steps, skip)
        } else {
            static_prop_sweep_hit(world, prop, from, to, radius, normal, steps, skip)
        };
        result = hit.or(result);
    }
    result
}

/// F24 \[fixed\]. As [`cube_segment_hit`] for the sphere.
#[doc(alias = "func_800EADFC")]
pub fn cube_sphere_hit<W: CubePropsEnv>(
    world: &mut W,
    cube: CubeRef,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let range = world.prop_range(cube);
    let mut result = None;
    for prop in world.framework().props.in_range(range) {
        let flags = world.framework().props.prop(prop).flags;
        if !flags.enabled() {
            continue;
        }
        let hit = if flags.is_marker() {
            if !flags.solid() {
                continue;
            }
            let marker = marker_of_prop(world, prop);
            marker_sphere_hit(world, marker, centre, radius, normal, skip)
        } else {
            static_prop_sphere_hit(world, prop, centre, radius, normal, skip)
        };
        result = hit.or(result);
    }
    result
}

/// The marker of a marker's prop.
///
/// # Panics
///
/// If the prop holds no marker (the original reads through the NULL pointer).
fn marker_of_prop<W: ActorWorld>(world: &W, prop: CubePropRef) -> MarkerId {
    world
        .framework()
        .props
        .prop(prop)
        .marker()
        .expect("a marker's prop in a cube holds its marker")
}

/// The asset id of a model prop's type: the entry of the type table (a
/// signed halfword) in the low 16 bits the cache takes (the equivalence
/// decision above).
fn prop_asset_id<W: ActorWorld>(world: &W, prop: &CubeProp) -> u16 {
    prop_model(&world.framework().props.tables.models, prop) as u16
}

/// F25 \[preferred\]. A model prop's position, rotation (0, yaw times 2, pitch
/// times 2, in degrees) and scale (the percent times 0.01).
fn static_prop_pose<W: ActorWorld>(world: &W, prop: CubePropRef) -> (Vec3, Vec3, f32) {
    let prop = world.framework().props.prop(prop);
    let position = Vec3::new(
        f32::from(prop.position.x),
        f32::from(prop.position.y),
        f32::from(prop.position.z),
    );
    let rotation = Vec3::new(
        0.0,
        f32::from(prop.model_yaw()) * 2.0,
        f32::from(prop.model_pitch()) * 2.0,
    );
    let scale = f32::from(prop.flags.model_scale_percent()) * 0.01;
    (position, rotation, scale)
}

/// Calls the hook the querier registered for a hit on a marker, if there is
/// one. The hook is read when it is called.
fn call_hit_hook<W: CollisionState>(world: &mut W, marker: Option<MarkerId>) {
    if let Some((hook, argument)) = world.collision().on_marker_hit {
        hook(world, marker, argument);
    }
}

/// F21 \[preferred\]. A model prop (`is_model`) against the segment: its
/// asset (in the player's querier mode also an asset the cache does not hold
/// yet, loaded), the `solid` bit set when the model has collision geometry,
/// the bounding test, the model query, the asset's use ended.
fn static_prop_segment_hit<W: CubePropsEnv>(
    world: &mut W,
    prop: CubePropRef,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let data = world.framework().props.prop(prop);
    if !data.flags.is_model() {
        return None;
    }
    let id = prop_asset_id(world, &data);
    let model = match world.asset_if_cached(id) {
        Some(model) => model,
        None => {
            if querier(world).mode != CollisionQuerier::PLAYER {
                return None;
            }
            world.cached_asset(id)?
        }
    };
    let mut result = None;
    if let Some(collision) = world.model_section(model, Section::Collision) {
        world
            .framework_mut()
            .props
            .update_prop(prop, |prop| prop.flags.set_solid(true));
        let (position, rotation, scale) = static_prop_pose(world, prop);
        let vertices = world.model_vertices(model);
        let reach = f32::from(world.vertex_radii(vertices).1) * scale;
        if sphere_may_touch_segment(&position, reach, from, to) {
            let placed = PlacedModel {
                collision,
                vertices,
                position: &position,
                rotation: &rotation,
                scale,
            };
            result = world.model_segment_hit(&placed, from, to, normal, skip);
        }
    }
    world.end_asset_use(id);
    result
}

/// F21 \[preferred\]. A model prop against the sweep: no bounding test and no
/// load; the hook is called on a hit with the prop's head read as a marker
/// (G2).
///
/// # Panics
///
/// For a hit with a hook registered on a prop whose head is no marker's slot
/// plus one (G2, [`CubeProp::marker`]).
#[allow(clippy::too_many_arguments)]
fn static_prop_sweep_hit<W: CubePropsEnv>(
    world: &mut W,
    prop: CubePropRef,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let data = world.framework().props.prop(prop);
    if !data.flags.is_model() {
        return None;
    }
    let id = prop_asset_id(world, &data);
    let model = world.asset_if_cached(id);
    let mut result = None;
    if let Some(model) = model
        && let Some(collision) = world.model_section(model, Section::Collision)
    {
        let (position, rotation, scale) = static_prop_pose(world, prop);
        let vertices = world.model_vertices(model);
        let placed = PlacedModel {
            collision,
            vertices,
            position: &position,
            rotation: &rotation,
            scale,
        };
        let hit = world.model_sweep_hit(&placed, from, to, radius, normal, steps, skip);
        if hit.is_some() {
            if world.collision().on_marker_hit.is_some() {
                call_hit_hook(world, data.marker());
            }
            result = hit;
        }
    }
    if model.is_some() {
        world.end_asset_use(id);
    }
    result
}

/// F21 \[preferred\]. A model prop against the sphere: as the sweep, without
/// the hook and without ending the asset's use.
fn static_prop_sphere_hit<W: CubePropsEnv>(
    world: &mut W,
    prop: CubePropRef,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let data = world.framework().props.prop(prop);
    if !data.flags.is_model() {
        return None;
    }
    let id = prop_asset_id(world, &data);
    let model = world.asset_if_cached(id)?;
    let collision = world.model_section(model, Section::Collision)?;
    let (position, rotation, scale) = static_prop_pose(world, prop);
    let vertices = world.model_vertices(model);
    let placed = PlacedModel {
        collision,
        vertices,
        position: &position,
        rotation: &rotation,
        scale,
    };
    world.model_sphere_hit(&placed, centre, radius, normal, skip)
}

/// The custom-hit table of a marker, if it has one: the getter is called once.
fn custom_hits_of<W: HandlerWorld>(
    world: &mut W,
    marker: MarkerId,
) -> Option<crate::actors::framework::kit::custom_hits::CustomHits<W>> {
    let table = world.markers().get(marker).custom_hits?;
    Some(world.custom_hits(table))
}

/// The player the querier asks as (mode 1).
///
/// # Panics
///
/// If the asker is no player (G3: the original indexes the carry slots with
/// the asker's word).
fn querier_player<W: CollisionState>(world: &W) -> crate::actors::player::PlayerSlot {
    match querier(world).asker {
        Asker::Player(slot) => slot,
        _ => panic!("collision: the querier of mode 1 asks as no player"),
    }
}

/// F22 \[preferred\]. A marker's prop (`solid`) against the segment: nothing
/// without an actor; its custom segment hook if the table has one; else (the
/// actor not `pending_delete`, the bounds met) the model query, the hit hook,
/// in the player's mode the model's hit set-up and the carry contact; the
/// model's use ended.
///
/// # Panics
///
/// In the player's mode on a hit with a querier that asks as no player (G3).
fn marker_segment_hit<W: CubePropsEnv>(
    world: &mut W,
    marker: MarkerId,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if !world.markers().get(marker).has_actor() {
        return None;
    }
    if let Some(table) = custom_hits_of(world, marker)
        && let Some(hook) = table.segment_hit
    {
        return hook(world, marker, from, to, normal, skip);
    }
    let actor = world.actors().of_marker(world.markers(), marker);
    if world.actors().get(actor).lifecycle.pending_delete() {
        return None;
    }
    if misses_bounds(world, actor, from, to) {
        return None;
    }
    if querier(world).mode == CollisionQuerier::PLAYER {
        world.acquire_resources(actor);
    }
    let model = world.cached_model_of(marker)?;
    let mut result = None;
    if let Some(collision) = world.model_section(model, Section::Collision) {
        let this = world.actors().get(actor);
        let (position, rotation, scale) = (this.position, this.rotation, this.scale);
        let vertices = world
            .vertices_for(actor, Some(model))
            .expect("an actor's model has a vertex list");
        let placed = PlacedModel {
            collision,
            vertices,
            position: &position,
            rotation: &rotation,
            scale,
        };
        let hit = world.model_segment_hit(&placed, from, to, normal, skip);
        if hit.is_some() {
            call_hit_hook(world, Some(marker));
            if querier(world).mode == CollisionQuerier::PLAYER {
                world.model_of(marker);
                if world.actors().get(actor).surface_attachment.is_some() {
                    let player = querier_player(world);
                    world.carry_contact(player, marker, to, hit);
                }
            }
            result = hit;
        }
    }
    let model_id = world.markers().get(marker).model;
    world.end_asset_use(model_id);
    result
}

/// F22 \[preferred\]. A marker's prop against the sweep: nothing without an
/// actor, nothing for an actor `pending_delete`; its custom sweep hook if the
/// table has one; else the actor's radius test (equality is a miss), in the
/// player's mode the resources, the model query on the actor's model, the
/// model's use ended.
#[allow(clippy::too_many_arguments)]
fn marker_sweep_hit<W: CubePropsEnv>(
    world: &mut W,
    marker: MarkerId,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if !world.markers().get(marker).has_actor() {
        return None;
    }
    let actor = world.actors().of_marker(world.markers(), marker);
    if world.actors().get(actor).lifecycle.pending_delete() {
        return None;
    }
    if let Some(table) = custom_hits_of(world, marker)
        && let Some(hook) = table.sweep_hit
    {
        return hook(world, marker, from, to, radius, normal, steps, skip);
    }
    world.measure_model(actor);
    if outside_reach(world, actor, to, radius) {
        return None;
    }
    if querier(world).mode == CollisionQuerier::PLAYER {
        world.acquire_resources(actor);
    }
    let model = world.cached_model_of(marker);
    let mut result = None;
    if let Some(model) = model
        && let Some(collision) = world.model_section(model, Section::Collision)
    {
        let this = world.actors().get(actor);
        let (position, rotation, scale) = (this.position, this.rotation, this.scale);
        let vertices = world
            .vertices_for(actor, Some(model))
            .expect("an actor's model has a vertex list");
        let placed = PlacedModel {
            collision,
            vertices,
            position: &position,
            rotation: &rotation,
            scale,
        };
        result = world.model_sweep_hit(&placed, from, to, radius, normal, steps, skip);
    }
    if model.is_some() {
        let model_id = world.markers().get(marker).model;
        world.end_asset_use(model_id);
    }
    result
}

/// F22 \[preferred\]. A marker's prop against the sphere: as
/// [`marker_sweep_hit`] with the sphere query, the sphere's centre in place of
/// the sweep's end.
fn marker_sphere_hit<W: CubePropsEnv>(
    world: &mut W,
    marker: MarkerId,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if !world.markers().get(marker).has_actor() {
        return None;
    }
    let actor = world.actors().of_marker(world.markers(), marker);
    if world.actors().get(actor).lifecycle.pending_delete() {
        return None;
    }
    if let Some(table) = custom_hits_of(world, marker)
        && let Some(hook) = table.sphere_hit
    {
        return hook(world, marker, centre, radius, normal, skip);
    }
    world.measure_model(actor);
    if outside_reach(world, actor, centre, radius) {
        return None;
    }
    if querier(world).mode == CollisionQuerier::PLAYER {
        world.acquire_resources(actor);
    }
    let model = world.cached_model_of(marker);
    let mut result = None;
    if let Some(model) = model
        && let Some(collision) = world.model_section(model, Section::Collision)
    {
        let this = world.actors().get(actor);
        let (position, rotation, scale) = (this.position, this.rotation, this.scale);
        let vertices = world
            .vertices_for(actor, Some(model))
            .expect("an actor's model has a vertex list");
        let placed = PlacedModel {
            collision,
            vertices,
            position: &position,
            rotation: &rotation,
            scale,
        };
        result = world.model_sphere_hit(&placed, centre, radius, normal, skip);
    }
    if model.is_some() {
        let model_id = world.markers().get(marker).model;
        world.end_asset_use(model_id);
    }
    result
}

/// Whether the sweep's end (or the sphere's centre) is out of the actor's
/// reach: the actor's measured radius times its scale is not above the distance
/// from the point to the actor, the query's radius taken off (equality is a
/// miss).
fn outside_reach<W: ActorWorld>(world: &W, actor: ActorIndex, point: &Vec3, radius: f32) -> bool {
    let this = world.actors().get(actor);
    f32::from(this.vertex_draw_radius) * this.scale <= distance(point, &this.position) - radius
}

/// F26 \[fixed; \[D\]: the K&R call hands the segment to `func_80103328`, which
/// takes the actor only\]. Whether the segment misses the actor's bounding
/// sphere: the actor's model is measured first, and the reach is 1.1 times
/// the measured second radius times the scale.
#[doc(alias = "func_800EB350")]
pub fn misses_bounds<W: CubePropsEnv>(
    world: &mut W,
    actor: ActorIndex,
    from: &Vec3,
    to: &Vec3,
) -> bool {
    world.measure_model(actor);
    let this = world.actors().get(actor);
    let reach = f32::from(this.vertex_draw_radius) * this.scale * BOUNDS_FACTOR;
    !sphere_may_touch_segment(&this.position, reach, from, to)
}

/// F27 \[fixed\]. Whether a sphere moved `count` times by `step` hits the
/// marker: its custom hit test (asked with the marker's part; a non-zero answer
/// is stored as the part struck) if its table has one, else its bounds (the
/// squared distance below the squared sum of the radii, equality is a miss).
/// The marker's table is asked for first, whatever the count.
#[doc(alias = "func_800CD6B4")]
pub fn sphere_path_hits_marker<W: CubePropsEnv>(
    world: &mut W,
    marker: MarkerId,
    start: &Vec3,
    radius: f32,
    step: &Vec3,
    count: i32,
) -> bool {
    let hit_test = custom_hits_of(world, marker).and_then(|table| table.hit_test);
    let mut position = *start;
    for _ in 0..count {
        if let Some(hit_test) = hit_test {
            let part = hit_test_part(world, marker);
            let mut hit_point = Vec3::ZERO;
            let answer = hit_test(world, marker, &position, radius, &mut hit_point, part);
            if answer != 0 {
                store_struck_part(world, marker, answer);
                return true;
            }
        } else {
            let (bounds_radius, centre) = world.marker_bounds(marker);
            let reach = bounds_radius + radius;
            if distance_squared(&position, &centre) < reach * reach {
                return true;
            }
        }
        add_assign(&mut position, step);
    }
    false
}

/// The part a marker's custom hit test is asked for: bits 4 to 1 of the
/// marker's halfword at +0x1A (N9).
fn hit_test_part<W: ActorWorld>(world: &W, marker: MarkerId) -> u32 {
    u32::from((world.markers().get(marker).actor_slot >> 1) & 0xF)
}

/// Stores the part a custom hit test struck: the low four bits of its answer
/// into bits 4 to 1 of the marker's halfword at +0x18 (N8).
fn store_struck_part<W: ActorWorld>(world: &mut W, marker: MarkerId, answer: i32) {
    let flags = &mut world.markers_mut().get_mut(marker).flags;
    *flags = (*flags & !0x1E) | ((answer as u16 & 0xF) << 1);
}

/// F28 \[fixed\]. The marker nearest the sweep's first sphere among those the
/// sweep of spheres of `radius` along the segment hits; the asker is
/// excluded, and so is any marker that ignores the querier's source. Equal
/// distances keep the first.
///
/// The sweep tests `steps` spheres (F29), twice the radius apart; a marker is
/// a candidate if the reach of its target sphere plus the spheres' reach (the
/// count times the radius times the sweep's factor) holds the segment's
/// middle. The marker whose test hits and whose distance from the first
/// sphere is the least (the first of equal ones) is the answer.
///
/// # Panics
///
/// For a segment whose length over the spheres' distance does not convert to
/// an integer, a radius of 0 included (the console stops there, before any
/// store), and as the lookups of the helpers.
#[doc(alias = "func_800CD820")]
pub fn first_marker_on_sweep<W: CubePropsEnv>(
    world: &mut W,
    asker: MarkerId,
    from: &Vec3,
    to: &Vec3,
    radius: f32,
) -> Option<MarkerId> {
    let source = source_bit(querier(world).mode);
    let (steps, step, first) = sweep_spheres(world, asker, from, to, radius);
    let mut middle = Vec3::ZERO;
    lerp(&mut middle, from, to, 0.5);
    let cubes = world.cubes_around_and_outside(&middle);
    let mut closest = None;
    let mut closest_distance = 0.0f32;
    for cube in cubes {
        let range = world.prop_range(cube);
        for prop in world.framework().props.in_range(range) {
            let Some((other, actor)) = marker_candidate(world, prop, asker, source) else {
                continue;
            };
            let sweep_reach = steps as f32 * radius * world.collision().bound_factors.sweep;
            let (bounds_radius, bounds_centre) = world.custom_hit_bounds(actor);
            let reach = bounds_radius + sweep_reach;
            if reach * reach < distance_squared(&bounds_centre, &middle) {
                continue;
            }
            let distance = distance_squared(&bounds_centre, &first);
            if closest.is_some() && closest_distance < distance {
                continue;
            }
            if !handlers_accept(world, other, asker) {
                continue;
            }
            if sphere_path_hits_marker(world, other, &first, radius, &step, steps) {
                closest = Some(other);
                closest_distance = distance;
            }
        }
    }
    closest
}

/// F29 \[preferred\]. The number of spheres of a sweep (C14's stop point), the
/// step between two of them and the first one's centre.
///
/// The number is the segment's length over twice the radius, truncated, one
/// more when the truncated number is not above it (always, for a length
/// that is not negative). The step is the segment's direction times twice the
/// radius; the first centre is the asker's marker's centre, plus the segment's
/// start, plus the step times half the part of the quotient that the
/// truncation dropped (the spheres are centred on the segment).
///
/// # Panics
///
/// For a quotient that does not convert to an integer ([`truncate_to_i32`]).
fn sweep_spheres<W: ActorWorld>(
    world: &W,
    asker: MarkerId,
    from: &Vec3,
    to: &Vec3,
    radius: f32,
) -> (i32, Vec3, Vec3) {
    let mut delta = Vec3::ZERO;
    subtract(&mut delta, to, from);
    let segment_length = length(&delta);
    let mut direction = Vec3::ZERO;
    normalize_into(&mut direction, &delta);
    let diameter = radius + radius;
    let quotient = segment_length / diameter;
    let whole = truncate_to_i32(quotient);
    let mut steps = whole;
    let whole_float = whole as f32;
    if whole_float <= quotient {
        steps = steps.wrapping_add(1);
    }
    let mut stride = Vec3::ZERO;
    scale_into(&mut stride, &direction, diameter);
    let mut offset = Vec3::ZERO;
    scale_into(&mut offset, &stride, (quotient - whole_float) * 0.5);
    let mut first = Vec3::ZERO;
    short_to_float(&mut first, &world.markers().get(asker).centre);
    add_assign(&mut first, from);
    add_assign(&mut first, &offset);
    (steps, stride, first)
}

/// F30 \[preferred\]. The marker of a prop and its actor, if the marker may be
/// hit by a search: the prop is enabled and a marker's, the marker is
/// collidable, has a model (0 and 0xFFFF are none) and an actor, is not the
/// asker, and its actor is not `pending_delete` and does not ignore the
/// source.
///
/// # Panics
///
/// If a marker's prop holds no marker.
fn marker_candidate<W: ActorWorld>(
    world: &W,
    prop: CubePropRef,
    asker: MarkerId,
    source: u32,
) -> Option<(MarkerId, ActorIndex)> {
    let prop = world.framework().props.prop(prop);
    if !prop.flags.enabled() || !prop.flags.is_marker() {
        return None;
    }
    let other = prop
        .marker()
        .expect("a marker's prop in a cube holds its marker");
    let data = world.markers().get(other);
    if !data.packed.collidable()
        || other == asker
        || data.model == 0
        || data.model == 0xFFFF
        || !data.has_actor()
    {
        return None;
    }
    let actor = world.actors().of_marker(world.markers(), other);
    let lifecycle = world.actors().get(actor).lifecycle;
    if lifecycle.pending_delete() || lifecycle.ignored_hit_sources_among(source) != 0 {
        return None;
    }
    Some((other, actor))
}

/// F31 \[preferred\]. Whether the candidate's handlers let the asker hit it:
/// its `accepts_hit` hook, if it has one, answers non-zero.
fn handlers_accept<W: ActorWorld + HandlerWorld>(
    world: &mut W,
    candidate: MarkerId,
    asker: MarkerId,
) -> bool {
    let MarkerHandlers { accepts_hit, .. } = handlers(world, candidate);
    accepts_hit.is_none_or(|accepts_hit| accepts_hit(world, candidate, Some(asker)) != 0)
}

/// F32 \[fixed\]. Every marker one of the spheres hits, at most one entry per
/// marker (the first sphere, in the order of the list, that hits it), into
/// [`Collision::marker_hits`]; the number found. A sphere hits a marker by its
/// custom hit test (a non-zero answer is stored as the part struck) if its
/// table has one, else by its bounds.
///
/// The candidates are the markers whose bounds meet the set's bound (F33).
///
/// # Panics
///
/// For no spheres (the original reads the list beside its first element) or a
/// list of radii of another length ("collision: no spheres" and the like are
/// the messages of the asserts), and for the 33rd hit: the original writes
/// beside the list (G1, "collision: more than 32 marker hits").
#[doc(alias = "func_800CDBA8")]
pub fn markers_hit_by_spheres<W: CubePropsEnv>(
    world: &mut W,
    asker: MarkerId,
    centres: &[Vec3],
    radii: &[f32],
) -> usize {
    assert!(
        !centres.is_empty() && centres.len() == radii.len(),
        "collision: markers_hit_by_spheres needs as many radii as centres, and one at least"
    );
    let source = source_bit(querier(world).mode);
    let (middle, reach) = spheres_bound(world, centres, radii);
    let cubes = world.cubes_around_and_outside(&middle);
    let mut found = 0;
    for cube in cubes {
        let range = world.prop_range(cube);
        for prop in world.framework().props.in_range(range) {
            let Some((other, actor)) = marker_candidate(world, prop, asker, source) else {
                continue;
            };
            let (bounds_radius, bounds_centre) = world.custom_hit_bounds(actor);
            let sum = bounds_radius + reach;
            if sum * sum < distance_squared(&bounds_centre, &middle) {
                continue;
            }
            if !handlers_accept(world, other, asker) {
                continue;
            }
            let hit_test = custom_hits_of(world, other).and_then(|table| table.hit_test);
            for (index, (centre, sphere_radius)) in centres.iter().zip(radii).enumerate() {
                let hit = if let Some(hit_test) = hit_test {
                    let part = hit_test_part(world, other);
                    let mut hit_point = Vec3::ZERO;
                    let answer =
                        hit_test(world, other, centre, *sphere_radius, &mut hit_point, part);
                    if answer != 0 {
                        store_struck_part(world, other, answer);
                    }
                    answer != 0
                } else {
                    let (bounds_radius, bounds_centre) = world.marker_bounds(other);
                    let sum = *sphere_radius + bounds_radius;
                    distance_squared(centre, &bounds_centre) < sum * sum
                };
                if hit {
                    record_hit(world.collision_mut(), found, other, index);
                    found += 1;
                    break;
                }
            }
        }
    }
    found
}

/// Writes a hit into the list: the marker and the index of the sphere that
/// hit it.
///
/// # Panics
///
/// For the 33rd place (G1).
fn record_hit<W>(collision: &mut Collision<W>, place: usize, marker: MarkerId, sphere: usize) {
    assert!(
        place < MarkerHits::ROOM,
        "collision: more than 32 marker hits"
    );
    collision.marker_hits.markers[place] = Some(marker);
    collision.marker_hits.spheres[place] = sphere as u8;
}

/// F33 \[preferred\]. The mean of the spheres' centres and the reach of the set
/// from it: the largest of the radii plus the distance of the centre from the
/// mean, times the set's factor.
fn spheres_bound<W: CollisionState>(world: &W, centres: &[Vec3], radii: &[f32]) -> (Vec3, f32) {
    let mut middle = centres[0];
    for centre in &centres[1..] {
        add_assign(&mut middle, centre);
    }
    scale_assign(&mut middle, 1.0 / centres.len() as f32);
    let mut reach = radii[0] + distance(&middle, &centres[0]);
    for (centre, radius) in centres.iter().zip(radii).skip(1) {
        let sphere = radius + distance(&middle, centre);
        if reach < sphere {
            reach = sphere;
        }
    }
    (middle, reach * world.collision().bound_factors.spheres)
}

/// F34 \[fixed; O6: the out-parameter becomes the pair\]. The entry `index` of
/// the last search's list: the marker and the index of the sphere that hit it.
/// (The original stores the index as a word through the caller's byte
/// pointer; the caller's own locals are the caller's.)
///
/// # Panics
///
/// For an index beyond the list's 32 places (the original reads the words
/// that follow the list).
#[doc(alias = "func_800CDFA8")]
pub fn marker_hit<W: CollisionState>(world: &W, index: usize) -> (Option<MarkerId>, u8) {
    assert!(
        index < MarkerHits::ROOM,
        "collision: the marker hit list has 32 places"
    );
    let hits = &world.collision().marker_hits;
    (hits.markers[index], hits.spheres[index])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::collision::{CollisionProvider, MarkerHits};

    /// A world with the collision state and nothing else of the traits (the
    /// queries are the oracle's business; these tests cover the state's
    /// functions and the panics the oracle cannot reach).
    struct State(Collision<State>);

    impl CollisionState for State {
        fn collision(&self) -> &Collision<Self> {
            &self.0
        }
        fn collision_mut(&mut self) -> &mut Collision<Self> {
            &mut self.0
        }
    }

    #[test]
    fn the_margin_is_stored() {
        let mut state = State(Collision::default());
        set_query_margin(&mut state, 123.5);
        assert_eq!(state.0.query_margin, 123.5);
    }

    #[test]
    fn a_marker_hit_is_read_from_the_list() {
        let mut state = State(Collision::default());
        state.0.marker_hits = MarkerHits::default();
        state.0.marker_hits.markers[3] = Some(MarkerId(9));
        state.0.marker_hits.spheres[3] = 2;
        assert_eq!(marker_hit(&state, 3), (Some(MarkerId(9)), 2));
        assert_eq!(marker_hit(&state, 4), (None, 0));
    }

    #[test]
    #[should_panic(expected = "collision: the marker hit list has 32 places")]
    fn a_marker_hit_beyond_the_list_panics() {
        marker_hit(&State(Collision::default()), 32);
    }

    #[test]
    fn the_bound_of_the_spheres_is_the_largest_reach_from_the_mean() {
        let mut state = State(Collision::default());
        state.0.bound_factors.spheres = 2.0;
        let centres = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0)];
        let (middle, reach) = spheres_bound(&state, &centres, &[1.0, 3.0]);
        assert_eq!(middle, Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(reach, 2.0 * (3.0 + 2.0));
    }

    #[test]
    fn the_33rd_hit_panics_and_the_32nd_is_stored() {
        let mut collision: Collision<State> = Collision::default();
        for place in 0..MarkerHits::ROOM {
            record_hit(&mut collision, place, MarkerId(1), place % 3);
        }
        assert_eq!(collision.marker_hits.spheres[31], 1);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            record_hit(&mut collision, MarkerHits::ROOM, MarkerId(1), 0);
        }));
        let message = *outcome
            .expect_err("a 33rd hit panics")
            .downcast::<&str>()
            .expect("a message");
        assert_eq!(message, "collision: more than 32 marker hits");
    }

    #[test]
    fn the_player_of_mode_one_is_the_askers_slot() {
        let mut state = State(Collision::default());
        state.0.querier = CollisionQuerier {
            mode: CollisionQuerier::PLAYER,
            asker: Asker::Player(crate::actors::player::PlayerSlot(3)),
        };
        assert_eq!(querier_player(&state), crate::actors::player::PlayerSlot(3));
    }

    #[test]
    #[should_panic(expected = "collision: the querier of mode 1 asks as no player")]
    fn mode_one_without_a_player_asker_panics() {
        let mut state = State(Collision::default());
        state.0.querier = CollisionQuerier {
            mode: CollisionQuerier::PLAYER,
            asker: Asker::Actor(ActorIndex(3)),
        };
        querier_player(&state);
    }

    #[test]
    fn the_providers_of_the_registry_are_not_touched_by_the_margin() {
        let mut state = State(Collision::default());
        state.0.providers.push(CollisionProvider::CubeProps);
        set_query_margin(&mut state, 1.0);
        assert_eq!(state.0.providers, [CollisionProvider::CubeProps]);
    }
}
