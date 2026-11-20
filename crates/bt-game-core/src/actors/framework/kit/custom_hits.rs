//! `su/baddie/customhits.c` (the hit tests of a marker that is more than a
//! sphere): wave 4a, group 3 (`search_links.md`). **Step K0-D declares the
//! types**; the functions (`use_custom_hits`, `custom_hits_table`, the
//! model's hit test and the sphere queries) are the unit's.
//!
//! A marker holds the place of its table in the registry of `bt_game`
//! ([`CustomHitsRef`], O14); the world hands the table out as a
//! [`CustomHits`] value through `HandlerWorld::custom_hits`, as it does the
//! collision handlers (INTERFACE §15, P4-01).
//!
//! **Step K0-g3 ports the first two entry points of the TU:**
//! [`use_custom_hits`] (`subaddiecustomhits_entrypoint_0`: an actor uses a
//! table of custom hits) and [`custom_hits_table`]
//! (`subaddiecustomhits_entrypoint_1`: the kit's own table). **The rest ports
//! the other four:** [`sphere_hits_model`] (entry point 2, the table's hit
//! test, which the collision calls), [`misses_bounding_sphere`] (3),
//! [`hit_sphere`] (4) and [`target_sphere`] (5).
//!
//! **Equivalence decisions.**
//!
//! - The original stores the word it is given at the marker's +0x0C; every
//!   caller passes a table, so the port takes a [`CustomHitsRef`] (non-zero by
//!   its type, Q-g3-25, accepted).
//! - **The hit test** ([`sphere_hits_model`]) asks the collision with the
//!   values the original reads before the call (position, drawn rotation,
//!   scale, the marker whose skeleton poses the model) and writes the
//!   one-entry cache ([`CustomHitCache`]) after it, on a hit only. The
//!   skeleton lookup (`func_801040A8`) and the model's hit-volume section
//!   (`func_800B2824`, [`ModelWorld::model_has_hit_volumes`]) are made in the
//!   original's order whatever the model is (the original's lookups do not
//!   depend on the later tests; the queries are pure in the game), so
//!   the skeleton's count is asked before the model is tested. The hit point
//!   is the collision's out-parameter, the caller's pointer passed on (O6,
//!   D7).
//! - **The sphere queries** read the cache ([`hit_sphere`]: the cache of this
//!   frame and this marker's number, else the actor's own sphere) or the
//!   actor's model ([`target_sphere`]: a prop that is a model has its centre
//!   at the position and the radius the model's second header radius times
//!   the scale times 1.15, any other prop its marker's bounds).
//! - The table the kit hands out (`D_80800350_subaddiecustomhits`, a table of
//!   hooks) is [`CustomHitsRef::MODEL`]; the adapter maps it to the table's
//!   address.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::{MarkerId, bounds};
use crate::actors::framework::metrics::{
    bone_matrices_of, measure_model, model_centre, sphere_centre,
};
use crate::actors::framework::model::cached_model_of;
use crate::actors::framework::world::{
    ActorWorld, CollisionWorld, EngineWorld, ModelRenderWorld, ModelWorld, PendingFramework,
};
use crate::subsystems::collision::PosedModel;
use crate::world::spatial::{SurfaceFlags, TriangleHit};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::Vec3;
use std::num::NonZeroU16;

/// The table behind a marker's +0x0C: its place in the registry of
/// custom-hit tables (O14). The marker holds `Option<CustomHitsRef>`; the
/// original's 0 is `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CustomHitsRef(pub NonZeroU16);

impl CustomHitsRef {
    /// The kit's own table (`D_80800350_subaddiecustomhits`): the hit test
    /// against the model's hit volumes.
    pub const MODEL: CustomHitsRef = CustomHitsRef(NonZeroU16::MIN);
}

/// The hit test of a custom-hit table: the marker, the sphere's centre and
/// radius, where the hit point goes and the filter; the collision's answer.
pub type HitTestHook<W> = fn(&mut W, MarkerId, &Vec3, f32, &mut Vec3, u32) -> i32;

/// The first word of a custom-hit table, the segment query: the marker, the
/// segment's start, its end (the hit point on a hit), the normal and the
/// flags to skip.
pub type CustomSegmentHook<W> =
    fn(&mut W, MarkerId, &Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;

/// The second word, the sweep query.
#[allow(clippy::type_complexity)]
pub type CustomSweepHook<W> = fn(
    &mut W,
    MarkerId,
    &Vec3,
    &mut Vec3,
    f32,
    &mut Vec3,
    i32,
    SurfaceFlags,
) -> Option<TriangleHit>;

/// The third word, the sphere query.
pub type CustomSphereHook<W> =
    fn(&mut W, MarkerId, &mut Vec3, f32, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;

/// A custom-hit table, four words in the original; the first three are
/// zero in the only table the framework knows (4b's collision reads them).
pub struct CustomHits<W> {
    /// The segment query (+0x00).
    pub segment_hit: Option<CustomSegmentHook<W>>,
    /// The sweep query (+0x04).
    pub sweep_hit: Option<CustomSweepHook<W>>,
    /// The sphere query (+0x08).
    pub sphere_hit: Option<CustomSphereHook<W>>,
    /// The hit test (+0x0C).
    pub hit_test: Option<HitTestHook<W>>,
}

impl<W> Clone for CustomHits<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for CustomHits<W> {}

impl<W> Default for CustomHits<W> {
    /// A table without hooks.
    fn default() -> Self {
        CustomHits {
            segment_hit: None,
            sweep_hit: None,
            sphere_hit: None,
            hit_test: None,
        }
    }
}

/// Marks the actor as using a table of custom hits: the table goes into its
/// marker, and the actor's behaviour word says the hits are set up (bit 31).
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer;
/// \[A\] every actor of the kit's kinds has one).
#[doc(alias = "subaddiecustomhits_entrypoint_0")]
pub fn use_custom_hits<W: ActorWorld>(world: &mut W, actor: ActorIndex, hits: CustomHitsRef) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("kit::custom_hits::use_custom_hits: the actor has no marker");
    world
        .markers_mut()
        .get_mut(marker)
        .set_custom_hits(Some(hits));
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_hits_set_up(true);
}

/// The kit's own table of custom hits: the hit test against the model's hit
/// volumes.
#[doc(alias = "subaddiecustomhits_entrypoint_1")]
pub fn custom_hits_table() -> CustomHitsRef {
    CustomHitsRef::MODEL
}

/// Tests a sphere against the hit volumes of the marker's actor's model; the
/// collision's answer (0 for a miss). The answer is 0 without a model in the
/// cache, without a skeleton matrix (a block of no matrices) and for an actor
/// of scale 0 (the collision is not asked). On a hit the sphere and the
/// marker's number go into the cache of the last hit, with this frame.
///
/// `hit_point` is the caller's out-parameter, passed to the collision as it
/// is.
///
/// # Panics
///
/// If the marker's actor has no marker, and as the up-calls do.
#[doc(alias = "subaddiecustomhits_entrypoint_2")]
pub fn sphere_hits_model<W>(
    world: &mut W,
    marker: MarkerId,
    centre: &Vec3,
    radius: f32,
    hit_point: &mut Vec3,
    filter: u32,
) -> i32
where
    W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + CollisionWorld,
{
    let actor = world.actors().of_marker(world.markers(), marker);
    let model = cached_model_of(world, marker);
    let skeleton = bone_matrices_of(world.framework(), actor);
    let matrices = world.bone_matrix_count(skeleton);
    let Some(model) = model.filter(|_| matrices != 0) else {
        return 0;
    };
    let _ = world.model_has_hit_volumes(model);
    let this = world.actors().get(actor);
    let (position, scale, owner) = (this.position, this.scale, this.marker);
    let hit = if scale == 0.0 {
        0
    } else {
        let rotation = this.drawn_rotation();
        let posed = PosedModel {
            model,
            position: &position,
            rotation: &rotation,
            scale,
            actor: owner,
        };
        world.sphere_hits_model(&posed, centre, radius, hit_point, filter)
    };
    if hit != 0 {
        let number = i32::from(world.markers().get(marker).stamp.number());
        let frame = world.frame_counter().frames();
        world.framework_mut().kit.custom_hit = CustomHitCache {
            centre: *centre,
            radius,
            marker_number: number,
            frame,
        };
    }
    hit
}

/// Whether a point lies **outside** the sphere of the actor's model bounds:
/// the centre of its model, the radius the model's second header radius
/// times the scale plus the margin.
///
/// # Panics
///
/// As [`model_centre`].
#[doc(alias = "subaddiecustomhits_entrypoint_3")]
pub fn misses_bounding_sphere<W>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    margin: f32,
) -> bool
where
    W: ActorWorld + ModelWorld,
{
    let centre = model_centre(world, actor);
    let this = world.actors().get(actor);
    let radius = f32::from(this.vertex_draw_radius) * this.scale + margin;
    !is_point_in_sphere(&centre, radius, point)
}

/// The sphere of an actor's custom hit (or its own sphere).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitSphere {
    /// The sphere's centre.
    pub centre: Vec3,
    /// The sphere's radius.
    pub radius: f32,
    /// Whether the sphere is the cache's, the last model hit of this frame
    /// (the original's result 1), and not the actor's own (0).
    pub from_model_hit: bool,
}

/// The sphere of the actor's hit: the cache of the last model hit when it is
/// this frame's and this actor's marker's, else the actor's own sphere
/// ([`sphere_centre`]).
///
/// # Panics
///
/// If the actor has no marker, and as [`sphere_centre`].
#[doc(alias = "subaddiecustomhits_entrypoint_4")]
pub fn hit_sphere<W>(world: &mut W, actor: ActorIndex) -> HitSphere
where
    W: ActorWorld + EngineWorld + ModelWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("kit::custom_hits::hit_sphere: the actor has no marker");
    let number = i32::from(world.markers().get(marker).stamp.number());
    let cache = world.framework().kit.custom_hit;
    if cache.marker_number == number && world.frame_counter().frames() == cache.frame {
        return HitSphere {
            centre: cache.centre,
            radius: cache.radius,
            from_model_hit: true,
        };
    }
    let mut centre = Vec3::default();
    let radius = sphere_centre(world, actor, Some(&mut centre));
    HitSphere {
        centre,
        radius,
        from_model_hit: false,
    }
}

/// The sphere a shot at the actor aims at: its marker's bounds for a prop
/// that is not a model, else the actor's position and the radius of its
/// model times its scale times 1.15. The radius comes first.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop, and as [`bounds`] and
/// [`measure_model`].
#[doc(alias = "subaddiecustomhits_entrypoint_5")]
pub fn target_sphere<W>(world: &mut W, actor: ActorIndex) -> (f32, Vec3)
where
    W: ActorWorld + ModelWorld + PendingFramework,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("kit::custom_hits::target_sphere: the actor has no marker");
    let prop = world
        .markers()
        .get(marker)
        .prop
        .expect("kit::custom_hits::target_sphere: the marker has no prop");
    if !world.cube_prop(prop).flags.is_model() {
        return bounds(world, marker);
    }
    measure_model(world, actor);
    let this = world.actors().get(actor);
    let radius = f32::from(this.vertex_draw_radius) * this.scale * 1.15;
    (radius, this.position)
}

/// The last hit of the model test (`D_80124400`, handed out by
/// `func_80104124`): a one-entry cache.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomHitCache {
    /// The sphere's centre (+0x00).
    pub centre: Vec3,
    /// The sphere's radius (+0x0C).
    pub radius: f32,
    /// The number of the marker that was hit (+0x10).
    pub marker_number: i32,
    /// The frame of the hit (+0x14).
    pub frame: i32,
}

impl Default for CustomHitCache {
    /// The original's initial values (`D_80124400`): a centre and radius of
    /// zero, a marker number no marker has (-1) and frame 0.
    fn default() -> Self {
        CustomHitCache {
            centre: Vec3::default(),
            radius: 0.0,
            marker_number: -1,
            frame: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    #[derive(Default)]
    struct Hits(Framework);

    impl ActorWorld for Hits {
        fn framework(&self) -> &Framework {
            &self.0
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.0
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the custom hits ask no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the custom hits ask no kind")
        }
    }

    #[test]
    fn an_actor_that_uses_custom_hits_hands_the_table_to_its_marker_and_sets_bit_31() {
        let mut world = Hits::default();
        world.0.actors = Actors::from_actors(vec![Actor {
            marker: Some(MarkerId(9)),
            ..Actor::default()
        }]);
        world.0.actors.get_mut(ActorIndex(0)).behaviour.0 = 0x0000_1234;
        let table = CustomHitsRef(NonZeroU16::new(0x77).unwrap());
        use_custom_hits(&mut world, ActorIndex(0), table);
        assert_eq!(world.0.markers.get(MarkerId(9)).custom_hits, Some(table));
        assert_eq!(world.0.actors.get(ActorIndex(0)).behaviour.0, 0x8000_1234);
        assert_eq!(custom_hits_table(), CustomHitsRef::MODEL);
    }

    #[test]
    #[should_panic(expected = "the actor has no marker")]
    fn an_actor_without_a_marker_cannot_use_custom_hits() {
        let mut world = Hits::default();
        world.0.actors = Actors::from_actors(vec![Actor::default()]);
        use_custom_hits(&mut world, ActorIndex(0), CustomHitsRef::MODEL);
    }

    #[test]
    fn the_cache_starts_with_a_number_no_marker_has() {
        let cache = CustomHitCache::default();
        assert_eq!(cache.marker_number, -1);
        assert_eq!((cache.radius, cache.frame), (0.0, 0));
        assert_eq!(cache.centre, Vec3::default());
    }

    #[test]
    fn the_model_table_is_the_first_place_of_the_registry() {
        assert_eq!(CustomHitsRef::MODEL.0.get(), 1);
        let table = CustomHits::<()>::default();
        assert!(table.segment_hit.is_none() && table.hit_test.is_none());
        let copy = table;
        assert!(copy.sweep_hit.is_none() && copy.sphere_hit.is_none());
    }
}
