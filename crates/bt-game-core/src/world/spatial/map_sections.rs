//! `world::spatial::map_sections` (TU `gc/mapsects.c`, the geometry's part;
//! plan `plans/4d/l7/spatial_map_sections.md`, F1 to F10): the map sections'
//! queries. Which section's box holds a point, whether a section holds this
//! frame's point, the water level of the sections around a point, and the
//! map queries (floor triangles, a clear path, a segment, a sweep, a sphere at
//! rest) against the models of the sections that hold this frame's point.
//!
//! The module has no state of its own: the sections are the scene part's
//! [`MapSections`] (`world::scene::map_sections`, the block `D_801285B0`
//! +0x68 to +0x83), read through [`SceneState`]. The first four functions
//! need nothing else. The six queries call other units' functions
//! (the model asset cache, a model's sections, the collision tests of a
//! placed model); each is one method of the narrow trait
//! [`SectionQueryServices`], one method per original callee, so that the
//! oracle's stubs map one to one. The concrete world binds
//! [`GeometryWorld`](super::GeometryWorld)'s leaf methods (`section_at`,
//! `section_holds_point`, `section_water_level_at`, `section_segment_hit`,
//! `sections_segment_hit`, `sections_sweep_hit`, `sections_sphere_hit`,
//! `gather_section_floor_triangles`, `sections_path_is_clear`) and
//! `bt_audio::music`'s environment method to the free functions here.
//!
//! Original globals: none of its own. `func_800BF704` (the block's address) is
//! the world's [`SceneState`]; `func_800EFED0` and `func_800EFFB4` are
//! `bt_core::math::geometry::{is_point_in_box, is_point_in_sphere}`.
//!
//! Equivalence decisions:
//!
//! * The original passes the section record's address as the model's
//!   position (the record's first field is its origin), NULL as the
//!   rotation and 1.0 as the scale. The port builds a
//!   [`PlacedModel`] with the origin, a zero rotation (Q-4dL7-35) and 1.0;
//!   the service gets the section's index besides, which names the record.
//! * The holding-section loops run over a copy of what the query needs
//!   (index, model ids, origin): the queries take `&mut W`, and none of the
//!   services changes the sections.
//! * `section_water_level_at` and `section_at_cached` read the current
//!   section (`MapSections::current`) first; the decomp reads the loop
//!   counter before the loop (a matching artefact without effect).
//! * The pairs of calls the original makes in a different order than a
//!   reader expects are kept: a model's collision section is asked before its
//!   vertices, and `section_segment_hit` asks a translucent model's
//!   collision section twice (once for the test, once for the query).
//!
//! Bugs of the original:
//!
//! * G-L7-11: a model the cache does not give is not tested before its
//!   collision section is asked (the opaque model in `gather_section_floor_triangles`
//!   and `sections_path_is_clear`, the translucent model in
//!   `sections_segment_hit` and `section_segment_hit`); the original reads
//!   through the null asset. The port panics: "map sections: model {id} of
//!   section {index} not in the cache". The opaque model's collision section
//!   is not tested either; the port panics with "map sections: model {id} of
//!   section {index} has no collision section" (glitch candidate, never
//!   reached: every map model of a section has one).
//! * G-L7-12: `section_holds_point` (except for -1) and `section_segment_hit`
//!   do not test the index against the count; past it the original reads
//!   beside the records' block. The port panics: "map sections: section
//!   {section} of {count}". The current section of `section_water_level_at` and
//!   `section_at_cached` is read unchecked too; the port panics with "map
//!   sections: current section {section} of {count}".
//! * G-L7-13 (reproduced): `sections_segment_hit` does not return a hit on a
//!   translucent model at once and does not set the map's hit model for it;
//!   a later holding section's opaque test overwrites the result, and with
//!   none it is returned (the shortened end and the normal stay written either
//!   way).

use super::floor_query::FloorTriangle;
use super::{PlacedModel, SurfaceFlags, TriangleHit};
use crate::actors::framework::world::{AssetRef, ModelSectionRef, VertexBufferRef};
use crate::world::scene::SceneState;
use crate::world::scene::map_sections::{MapSection, MapSections, SectionFlags};
use bt_core::math::geometry::{is_point_in_box, is_point_in_sphere};
use bt_core::math::vec3::Vec3;

/// `gcmapsects_entrypoint_6` ignores a level within this distance of the
/// point's height: a point near a section's water is not "at" it (the code
/// constant 2000.0 of the function).
pub const WATER_BAND: f32 = 2000.0;

/// The level `gcmapsects_entrypoint_6` takes for no level (its `-1.0f`).
const NO_LEVEL: f32 = -1.0;

/// A query's `skip` mask with all five material bits set (0x1F00) tests no
/// triangle.
const ALL_MATERIALS: u32 = 0x1F00;

/// The rotation of a placed section model: none (the original passes NULL).
const NO_ROTATION: Vec3 = Vec3::ZERO;

/// What the six queries call besides the scene's state: one method per
/// original callee (the concrete world binds each to the owner's function).
#[allow(clippy::too_many_arguments)]
pub trait SectionQueryServices {
    /// `func_800D674C`: the model asset of an id in the cache.
    fn cached_model(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800D62E4`: ends one use of the asset.
    fn end_model_use(&mut self, id: u16);
    /// `func_800B2720`: the model's collision section, if it has one.
    fn model_collision(&mut self, model: AssetRef) -> Option<ModelSectionRef>;
    /// `func_800B2840`: the model's vertex list.
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// `func_800BEB58`: sets the model of the map layer the last query hit.
    fn set_hit_model(&mut self, model: Option<AssetRef>);
    /// `func_800AD2C8`: the floor triangles of a placed model between two
    /// points; `section` is the record whose origin the model is placed at.
    fn placed_floor_triangles(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &Vec3,
        found: &mut Vec<FloorTriangle>,
        limit: i32,
        min_normal_y: f32,
    ) -> i32;
    /// `func_800AD894`: whether the path between two points through a placed
    /// model is clear.
    fn placed_path_is_clear(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &Vec3,
        direction: &Vec3,
        normal_y_limit: f32,
    ) -> bool;
    /// `func_800AB868`: the segment against a placed model.
    fn placed_segment_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800AC848`: the sweep against a placed model.
    fn placed_sweep_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800AD1AC`: the sphere at rest against a placed model.
    fn placed_sphere_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
}

/// The world the queries need.
pub trait SectionQueryWorld: SceneState + SectionQueryServices {}

impl<W: SceneState + SectionQueryServices> SectionQueryWorld for W {}

fn sections<W: SceneState>(world: &W) -> &MapSections {
    &world.scene().map.sections
}

/// The record of the current section; the original reads it unchecked (G-L7-12).
fn current_record(sections: &MapSections) -> Option<&MapSection> {
    let current = sections.current;
    if current == -1 {
        return None;
    }
    let count = sections.records.len();
    match usize::try_from(current)
        .ok()
        .and_then(|index| sections.records.get(index))
    {
        Some(record) => Some(record),
        None => panic!("map sections: current section {current} of {count}"),
    }
}

/// The index of a section as a record; the original reads beside the records'
/// block past the count (G-L7-12).
fn checked_index(section: i32, count: usize) -> usize {
    match usize::try_from(section) {
        Ok(index) if index < count => index,
        _ => panic!("map sections: section {section} of {count}"),
    }
}

/// The index of the section whose box holds the point; -1 for none.
#[doc(alias = "gcmapsects_entrypoint_4")]
#[doc(alias = "_gcmapsects_entrypoint_4")]
pub fn section_at<W: SceneState>(world: &W, point: &Vec3) -> i32 {
    for (index, section) in sections(world).records.iter().enumerate() {
        if is_point_in_box(&section.low, &section.high, point) {
            return index as i32;
        }
    }
    -1
}

/// Whether the section holds this frame's point; -1 and a map without
/// sections always do.
///
/// # Panics
///
/// "map sections: section {section} of {count}" for an index past the count
/// (G-L7-12).
#[doc(alias = "gcmapsects_entrypoint_5")]
#[doc(alias = "_gcmapsects_entrypoint_5")]
pub fn section_holds_point<W: SceneState>(world: &W, section: i32) -> bool {
    if section == -1 {
        return true;
    }
    let sections = sections(world);
    if sections.records.is_empty() {
        return true;
    }
    let index = checked_index(section, sections.records.len());
    sections.records[index].flags.has(SectionFlags::HOLDS_POINT)
}

/// Takes the level of a section into `best` when it is a level and the
/// highest so far.
fn take_highest(best: &mut f32, level: f32) {
    if level != NO_LEVEL && (*best < level || *best == NO_LEVEL) {
        *best = level;
    }
}

/// The highest water level of the sections around the point: the current
/// section's alone when its box holds the point, else every section whose
/// sphere and box hold it. `None` for no level and for a point within
/// [`WATER_BAND`] of the level.
#[doc(alias = "gcmapsects_entrypoint_6")]
#[doc(alias = "_gcmapsects_entrypoint_6")]
pub fn section_water_level_at<W: SceneState>(world: &W, point: &Vec3) -> Option<f32> {
    let sections = sections(world);
    let mut best = NO_LEVEL;
    let mut search_all = true;
    if let Some(current) = current_record(sections)
        && is_point_in_box(&current.low, &current.high, point)
    {
        search_all = false;
        take_highest(&mut best, current.water_level);
    }
    if search_all {
        for section in &sections.records {
            if is_point_in_sphere(&section.centre, section.radius, point)
                && is_point_in_box(&section.low, &section.high, point)
            {
                take_highest(&mut best, section.water_level);
            }
        }
    }
    if best == NO_LEVEL {
        return None;
    }
    if best - WATER_BAND < point.y && point.y < best + WATER_BAND {
        return None;
    }
    Some(best)
}

/// The index of the section holding the point, the current section first;
/// -1 for none.
#[doc(alias = "gcmapsects_entrypoint_7")]
#[doc(alias = "_gcmapsects_entrypoint_7")]
pub fn section_at_cached<W: SceneState>(world: &W, point: &Vec3) -> i32 {
    let sections = sections(world);
    if let Some(current) = current_record(sections)
        && is_point_in_box(&current.low, &current.high, point)
    {
        return i32::from(sections.current);
    }
    for (index, section) in sections.records.iter().enumerate() {
        if is_point_in_sphere(&section.centre, section.radius, point)
            && is_point_in_box(&section.low, &section.high, point)
        {
            return index as i32;
        }
    }
    -1
}

/// What a query needs of a section that holds this frame's point.
struct Holding {
    index: usize,
    models: [u16; 2],
    origin: Vec3,
}

/// The sections that hold this frame's point, in order.
fn holding_sections<W: SceneState>(world: &W) -> Vec<Holding> {
    let records = &sections(world).records;
    let held = |(index, section): (usize, &MapSection)| {
        section
            .flags
            .has(SectionFlags::HOLDS_POINT)
            .then_some(Holding {
                index,
                models: section.models,
                origin: section.origin,
            })
    };
    records.iter().enumerate().filter_map(held).collect()
}

fn section_count<W: SceneState>(world: &W) -> usize {
    sections(world).records.len()
}

/// The model of an id that the original does not test against the cache
/// (G-L7-11).
fn cached_unchecked<W: SectionQueryServices>(world: &mut W, id: u16, index: usize) -> AssetRef {
    match world.cached_model(id) {
        Some(model) => model,
        None => panic!("map sections: model {id} of section {index} not in the cache"),
    }
}

/// The collision section of an opaque model, which the original does not test
/// either (G-L7-11).
fn opaque_collision<W: SectionQueryServices>(
    world: &mut W,
    model: AssetRef,
    held: &Holding,
) -> ModelSectionRef {
    match world.model_collision(model) {
        Some(collision) => collision,
        None => panic!(
            "map sections: model {} of section {} has no collision section",
            held.models[0], held.index
        ),
    }
}

/// A section's model placed at the section's origin, unrotated, at scale 1.
fn placed<'a>(
    collision: ModelSectionRef,
    vertices: VertexBufferRef,
    origin: &'a Vec3,
) -> PlacedModel<'a> {
    PlacedModel {
        collision,
        vertices,
        position: origin,
        rotation: &NO_ROTATION,
        scale: 1.0,
    }
}

/// The floor triangles of the first holding section's opaque model; 0 for no
/// holding section.
///
/// # Panics
///
/// G-L7-11, see the module.
#[doc(alias = "gcmapsects_entrypoint_20")]
#[doc(alias = "_gcmapsects_entrypoint_20")]
pub fn gather_section_floor_triangles<W: SectionQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    found: &mut Vec<FloorTriangle>,
    limit: i32,
    min_normal_y: f32,
) -> i32 {
    let Some(held) = holding_sections(world).into_iter().next() else {
        return 0;
    };
    let model = cached_unchecked(world, held.models[0], held.index);
    let collision = opaque_collision(world, model, &held);
    let vertices = world.model_vertices(model);
    let model = placed(collision, vertices, &held.origin);
    world.placed_floor_triangles(held.index, &model, from, to, found, limit, min_normal_y)
}

/// Whether the path through the first holding section's opaque model is
/// clear; false for no holding section.
///
/// # Panics
///
/// G-L7-11, see the module.
#[doc(alias = "gcmapsects_entrypoint_21")]
#[doc(alias = "_gcmapsects_entrypoint_21")]
pub fn sections_path_is_clear<W: SectionQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    normal_y_limit: f32,
) -> bool {
    let Some(held) = holding_sections(world).into_iter().next() else {
        return false;
    };
    let model = cached_unchecked(world, held.models[0], held.index);
    let collision = opaque_collision(world, model, &held);
    let vertices = world.model_vertices(model);
    let model = placed(collision, vertices, &held.origin);
    world.placed_path_is_clear(held.index, &model, from, to, direction, normal_y_limit)
}

/// The segment against one model of a holding section.
fn segment_in_model<W: SectionQueryServices>(
    world: &mut W,
    held: &Holding,
    collision: ModelSectionRef,
    model: AssetRef,
    ends: (&Vec3, &mut Vec3),
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let vertices = world.model_vertices(model);
    let model = placed(collision, vertices, &held.origin);
    world.placed_segment_hit(held.index, &model, ends.0, ends.1, normal, skip)
}

/// The segment against the models of the sections that hold this frame's
/// point: each section's opaque model (cached ones only), then its translucent
/// model. A hit on an opaque model is returned at once and becomes the map's
/// hit model; a hit on a translucent model is kept as the result but the loop
/// goes on (G-L7-13), and the hit model stays unset.
///
/// # Panics
///
/// G-L7-11, see the module.
#[doc(alias = "gcmapsects_entrypoint_22")]
#[doc(alias = "_gcmapsects_entrypoint_22")]
pub fn sections_segment_hit<W: SectionQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if section_count(world) == 0 {
        return None;
    }
    world.set_hit_model(None);
    let mut result = None;
    for held in holding_sections(world) {
        let Some(model) = world.cached_model(held.models[0]) else {
            continue;
        };
        world.end_model_use(held.models[0]);
        result = if skip.0 & ALL_MATERIALS == ALL_MATERIALS {
            None
        } else {
            let collision = opaque_collision(world, model, &held);
            segment_in_model(
                world,
                &held,
                collision,
                model,
                (from, &mut *to),
                normal,
                skip,
            )
        };
        if result.is_some() {
            world.set_hit_model(Some(model));
            return result;
        }
        if held.models[1] != 0 {
            let model = cached_unchecked(world, held.models[1], held.index);
            world.end_model_use(held.models[1]);
            if let Some(collision) = world.model_collision(model) {
                result = segment_in_model(
                    world,
                    &held,
                    collision,
                    model,
                    (from, &mut *to),
                    normal,
                    skip,
                );
            }
        }
    }
    result
}

/// The sweep against the opaque models of the sections that hold this frame's
/// point; the first hit is returned and becomes the map's hit model.
#[doc(alias = "gcmapsects_entrypoint_23")]
#[doc(alias = "_gcmapsects_entrypoint_23")]
pub fn sections_sweep_hit<W: SectionQueryWorld>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if section_count(world) == 0 {
        return None;
    }
    world.set_hit_model(None);
    for held in holding_sections(world) {
        let Some(model) = world.cached_model(held.models[0]) else {
            continue;
        };
        world.end_model_use(held.models[0]);
        let collision = opaque_collision(world, model, &held);
        let vertices = world.model_vertices(model);
        let placed = placed(collision, vertices, &held.origin);
        let hit =
            world.placed_sweep_hit(held.index, &placed, from, to, radius, normal, steps, skip);
        if hit.is_some() {
            world.set_hit_model(Some(model));
            return hit;
        }
    }
    None
}

/// The segment against one section: its opaque model, then, with no hit, its
/// translucent model. A hit on the opaque model becomes the map's hit model;
/// the translucent hit is returned without setting it.
///
/// # Panics
///
/// G-L7-11 and G-L7-12, see the module.
#[doc(alias = "gcmapsects_entrypoint_25")]
#[doc(alias = "_gcmapsects_entrypoint_25")]
pub fn section_segment_hit<W: SectionQueryWorld>(
    world: &mut W,
    section: i32,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let count = section_count(world);
    if count == 0 {
        return None;
    }
    world.set_hit_model(None);
    let index = checked_index(section, count);
    let record = &sections(world).records[index];
    let held = Holding {
        index,
        models: record.models,
        origin: record.origin,
    };
    let model = world.cached_model(held.models[0])?;
    world.end_model_use(held.models[0]);
    let mut hit = None;
    if skip.0 & ALL_MATERIALS != ALL_MATERIALS {
        let collision = opaque_collision(world, model, &held);
        hit = segment_in_model(
            world,
            &held,
            collision,
            model,
            (from, &mut *to),
            normal,
            skip,
        );
    }
    if hit.is_some() {
        world.set_hit_model(Some(model));
    } else if held.models[1] != 0 {
        let model = cached_unchecked(world, held.models[1], held.index);
        world.end_model_use(held.models[1]);
        if world.model_collision(model).is_some() {
            let Some(collision) = world.model_collision(model) else {
                return hit;
            };
            hit = segment_in_model(world, &held, collision, model, (from, to), normal, skip);
        }
    }
    hit
}

/// The sphere at rest against the opaque models of the sections that hold
/// this frame's point; the first hit is returned and becomes the map's hit
/// model.
#[doc(alias = "gcmapsects_entrypoint_26")]
#[doc(alias = "_gcmapsects_entrypoint_26")]
pub fn sections_sphere_hit<W: SectionQueryWorld>(
    world: &mut W,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    if section_count(world) == 0 {
        return None;
    }
    world.set_hit_model(None);
    for held in holding_sections(world) {
        let Some(model) = world.cached_model(held.models[0]) else {
            continue;
        };
        world.end_model_use(held.models[0]);
        let collision = opaque_collision(world, model, &held);
        let vertices = world.model_vertices(model);
        let placed = placed(collision, vertices, &held.origin);
        let hit = world.placed_sphere_hit(held.index, &placed, centre, radius, normal, skip);
        if hit.is_some() {
            world.set_hit_model(Some(model));
            return hit;
        }
    }
    None
}

#[cfg(test)]
mod tests;
