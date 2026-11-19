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
//! (`subaddiecustomhits_entrypoint_1`: the kit's own table). The hit test and
//! the sphere queries (entry points 2 to 5) are K1 and the plan's rest.
//!
//! **Equivalence decisions.**
//!
//! - The original stores the word it is given at the marker's +0x0C; every
//!   caller passes a table, so the port takes a [`CustomHitsRef`] (non-zero by
//!   its type, Q-g3-25, accepted).
//! - The table the kit hands out (`D_80800350_subaddiecustomhits`, a table of
//!   hooks) is [`CustomHitsRef::MODEL`]; the adapter maps it to the table's
//!   address.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::world::spatial::{SurfaceFlags, TriangleHit};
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
