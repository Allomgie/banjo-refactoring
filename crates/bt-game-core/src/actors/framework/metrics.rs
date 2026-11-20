//! What is measured once per model and the scaled sizes of an actor's model
//! (`core2/1EDCA30.c`): wave 4a, group 1 (`model_draw.md`, §6:
//! `measure_model`, `prepare_model_override`, the centre, the radii, the
//! bounds).
//!
//! Step K0-g1 ported `func_801040A8` ([`bone_matrices_of`]); step K1 ports
//! `func_80103328` ([`measure_model`]), `func_80103D98` ([`hit_volumes_of`]),
//! `func_80103DFC` ([`model_centre`]), `func_80103EAC`
//! ([`scaled_model_radius`]), `func_80103EF4` ([`scaled_model_height`]) and
//! `func_80103F38` ([`sphere_centre`]). Step K1-c1b compares
//! [`hit_volumes_of`] for a marker without a block of bone matrices too,
//! through the hit volumes' surface points (`presentation_volume.toml`).
//!
//! The rest of the unit (step R-model-draw) ports `func_8010347C`
//! ([`prepare_model_override`]), `func_80103FB8` ([`scaled_draw_radius`]) and
//! `func_80104004` ([`scaled_model_bounds`]).
//!
//! - **\[E\]** The metrics of a model are measured once, when the actor's
//!   first radius is 0 ([`measure_model`]); a model whose first radius is 0
//!   is measured at every call.
//! - **\[A\]** The marker's centre is stored one component at a time and the
//!   cached radius after it, as the original does; a stop in a conversion
//!   leaves the fields stored before it.

use super::array::ActorIndex;
use super::components::BoneMatricesId;
use super::markers::MarkerId;
use super::model::{cached_model_of, model_asset_of, model_of};
use super::resources::ResourceWorld;
use super::world::{ActorWorld, Framework, ModelRenderWorld, ModelSectionRef, ModelWorld};
use bt_assets::model::Section;
use bt_core::math::float::truncate_to_u32;
use bt_core::math::vec3::{
    IntVec3, Vec3, add_assign, float_to_short, int_to_float, scale_assign, short_to_float,
};

/// The block of bone matrices of the actor's marker; `None` without one.
///
/// The original hands out the address of the block (`func_800AE080` of the
/// marker's handle, from the actor's first word); the port hands out the id,
/// and the up-calls take it.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_801040A8")]
pub fn bone_matrices_of(framework: &Framework, actor: ActorIndex) -> Option<BoneMatricesId> {
    let marker = framework
        .actors
        .get(actor)
        .marker
        .expect("the actor has a marker");
    framework.markers.get(marker).bone_matrices
}

/// Measures the actor's model once: the model's two header radii, the largest
/// horizontal extent, the lowest and highest y, the centre of the vertices
/// (into the marker) and the radius (the marker's cached radius, whole units).
/// Nothing happens when the actor's first radius is not 0 (it was measured),
/// or when the marker has no model asset. The model asset's use is ended
/// again after the load.
///
/// # Panics
///
/// If the actor has no marker, and for a centre outside the `i32` range or a
/// radius that the console's conversion stops at (`float_to_short`,
/// `truncate_to_u32`); the fields stored before are stored.
#[doc(alias = "func_80103328")]
pub fn measure_model<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ModelWorld,
{
    if world.actors().get(actor).vertex_radius != 0 {
        return;
    }
    let marker = marker_of(world, actor);
    let Some(asset) = model_asset_of(world, marker) else {
        return;
    };
    let id = world.markers().get(marker).model;
    world.end_asset_use(id);
    let vertices = world.model_vertices(asset);
    let (radius, draw_radius) = world.vertex_radii(vertices);
    {
        let this = world.actors_mut().get_mut(actor);
        this.vertex_radius = radius;
        this.vertex_draw_radius = draw_radius;
    }
    let extent = world.max_horizontal_extent(vertices);
    world.actors_mut().get_mut(actor).model_radius = extent as i16;
    let (lowest, highest) = world.vertex_bounds(vertices);
    {
        let this = world.actors_mut().get_mut(actor);
        this.model_min_y = lowest.y as i16;
        this.model_max_y = highest.y as i16;
    }
    let (centre, radius) = world.vertex_centre_and_radius(vertices);
    float_to_short(&mut world.markers_mut().get_mut(marker).centre, &centre);
    let kept = truncate_to_u32(radius) & 0x7FF;
    world.markers_mut().get_mut(marker).set_cached_radius(kept);
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker")
}

/// The section of the model of a marker that holds its hit volumes (the
/// model's word at +0x14); `None` for a marker whose block of bone matrices
/// holds none and for one without a model asset in the cache. A marker without
/// a block is not stopped here: the count of no block is 1. The model asset's
/// use is ended.
#[doc(alias = "func_80103D98")]
pub fn hit_volumes_of<W>(world: &mut W, marker: MarkerId) -> Option<ModelSectionRef>
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    let matrices = world.markers().get(marker).bone_matrices;
    if world.bone_matrix_count(matrices) == 0 {
        return None;
    }
    let model = cached_model_of(world, marker)?;
    let id = world.markers().get(marker).model;
    world.end_asset_use(id);
    world.model_section(model, Section::AtOffset14)
}

/// The centre of the actor's model in the world, as far as the height goes:
/// the actor's position, with the middle of the model's height (scaled by
/// the actor's scale) added to y. A marker whose model is 0xFFFF (only that
/// value) is not measured and has the position itself.
///
/// # Panics
///
/// As [`measure_model`].
#[doc(alias = "func_80103DFC")]
pub fn model_centre<W>(world: &mut W, actor: ActorIndex) -> Vec3
where
    W: ActorWorld + ModelWorld,
{
    let marker = marker_of(world, actor);
    let mut centre = world.actors().get(actor).position;
    if world.markers().get(marker).model == 0xFFFF {
        return centre;
    }
    measure_model(world, actor);
    let this = world.actors().get(actor);
    let lowest = f32::from(this.model_min_y);
    let half_height = (i32::from(this.model_max_y) - i32::from(this.model_min_y)) as f32 * 0.5;
    centre.y += this.scale * (lowest + half_height);
    centre
}

/// The radius of the actor's model (its largest horizontal extent, read as
/// an unsigned 16-bit number) times the actor's scale.
///
/// # Panics
///
/// As [`measure_model`].
#[doc(alias = "func_80103EAC")]
pub fn scaled_model_radius<W>(world: &mut W, actor: ActorIndex) -> f32
where
    W: ActorWorld + ModelWorld,
{
    measure_model(world, actor);
    let this = world.actors().get(actor);
    // The halfword is stored signed and read unsigned.
    this.scale * f32::from(this.model_radius as u16) // lint: allow(float-as-int) i16 to u16
}

/// The height of the actor's model (highest y less lowest y) times the actor's
/// scale.
///
/// # Panics
///
/// As [`measure_model`].
#[doc(alias = "func_80103EF4")]
pub fn scaled_model_height<W>(world: &mut W, actor: ActorIndex) -> f32
where
    W: ActorWorld + ModelWorld,
{
    measure_model(world, actor);
    let this = world.actors().get(actor);
    this.scale * (i32::from(this.model_max_y) - i32::from(this.model_min_y)) as f32
}

/// The sphere around the actor's model: returns its radius (the model's first
/// header radius times the actor's scale); with an output, also gives its
/// centre in the world: the marker's centre times the scale, plus the
/// position.
///
/// # Panics
///
/// As [`measure_model`].
#[doc(alias = "func_80103F38")]
pub fn sphere_centre<W>(world: &mut W, actor: ActorIndex, centre: Option<&mut Vec3>) -> f32
where
    W: ActorWorld + ModelWorld,
{
    measure_model(world, actor);
    let marker = marker_of(world, actor);
    let this = world.actors().get(actor);
    if let Some(centre) = centre {
        short_to_float(centre, &world.markers().get(marker).centre);
        scale_assign(centre, this.scale);
        add_assign(centre, &this.position);
    }
    this.scale * f32::from(this.vertex_radius)
}

/// The draw radius of the actor's model (the second radius of the model's
/// vertex list header) times the actor's scale.
///
/// # Panics
///
/// As [`measure_model`].
#[doc(alias = "func_80103FB8")]
pub fn scaled_draw_radius<W>(world: &mut W, actor: ActorIndex) -> f32
where
    W: ActorWorld + ModelWorld,
{
    measure_model(world, actor);
    let this = world.actors().get(actor);
    f32::from(this.vertex_draw_radius) * this.scale
}

/// Hands the model renderer the model of a marker and the two radii of its
/// actor (the vertex radius and the vertex draw radius, measured first) as
/// the override of the next draw. The original returns the constant 0, which
/// its one caller passes on as the draw's model (`None`); the port returns
/// nothing.
///
/// # Panics
///
/// If the marker belongs to no actor of an existing array, and as
/// [`measure_model`].
#[doc(alias = "func_8010347C")]
pub fn prepare_model_override<W>(world: &mut W, marker: MarkerId)
where
    W: ActorWorld + ModelWorld + ModelRenderWorld,
{
    let actor = world.actors().of_marker(world.markers(), marker);
    measure_model(world, actor);
    let model = world.markers().get(marker).model;
    let this = world.actors().get(actor);
    let (radius, draw_radius) = (
        f32::from(this.vertex_radius),
        f32::from(this.vertex_draw_radius),
    );
    world.set_model_override(model, radius, draw_radius);
}

/// The two corners of the actor's model, each times the actor's scale: the
/// lowest and the highest vertex of the model's vertex list. `None` for an
/// actor whose marker has no model asset (the model is loaded and made
/// ready first: [`model_of`], which acquires the actor's resources). The
/// model asset's use is ended.
///
/// The original writes the corners through two output pointers and returns
/// 1 or 0 for `Some` or `None`; the adapter derives both.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80104004")]
pub fn scaled_model_bounds<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<(Vec3, Vec3)> {
    let marker = marker_of(world, actor);
    let asset = model_of(world, marker)?;
    let id = world.markers().get(marker).model;
    world.end_asset_use(id);
    let vertices = world.model_vertices(asset);
    let (lowest, highest) = world.vertex_bounds(vertices);
    let scale = world.actors().get(actor).scale;
    let corner = |bound: &IntVec3| {
        let mut corner = Vec3::default();
        int_to_float(&mut corner, bound);
        scale_assign(&mut corner, scale);
        corner
    };
    Some((corner(&lowest), corner(&highest)))
}
