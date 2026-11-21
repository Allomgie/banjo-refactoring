//! The single-bit setters, the territory test, the marker's sync with the
//! actor and the shadow request (`core2/1EDC7B0.c`): wave 4a, group 1
//! (`rotation_flags_floor.md`, §6). The kind's flag test is in
//! [`kind`](super::kind) ([`KindFlags::has`](super::kind::KindFlags::has)).
//!
//! Step K0-g1 ports `func_80102FDC` ([`Actor::set_scale`]), `func_80103110`
//! ([`Actor::set_active`]) and `func_80103014` ([`sync_marker_rotation`]).
//! Step R-g1 ports the rest of the TU: `func_80102EC0` ([`do_nothing`]),
//! `func_80102EC8` ([`in_territory`]), `func_80102F14`
//! ([`Actor::take_behaviour_latch`]), `func_80102F44`
//! ([`Actor::take_presentation_latch`]), `func_80102FE8`
//! ([`Actor::set_marker_fixed`]) and `func_80103040` ([`update_shadow`], with
//! [`shadow_request`]).
//!
//! - **\[E\]** The original's `set` parameter of `func_80103110` and
//!   `func_80102FE8` is only tested (O1); the port takes a `bool`.
//! - **\[D\]** `func_80102EC8` has no `return` for an actor without a
//!   territory (group 0): the machine code leaves the result of its test, 1,
//!   in the result register, so the port answers `true` without asking the
//!   zones. `func_80102F14` and `func_80102F44` read and set the same bit 18 of
//!   two different flag words (+0x74 and +0x78).
//! - **\[E\]** `func_80103040` ends in a call of the shadow kind's entry
//!   point (`chbadshad_entrypoint_1`, [`place_shadow`]) when the shadow is
//!   asked for. [`update_shadow`] is [`shadow_request`] followed by that call;
//!   the oracle compares [`shadow_request`] with the original under a stub of
//!   the entry point (the placement itself has no oracle entry yet).

use super::array::{Actor, ActorIndex};
use super::kind::actor_info;
use super::markers::place;
use super::shadow::{ShadowWorld, place_shadow};
use super::world::{ActorWorld, EngineWorld, PhysicsWorld, SpatialWorld, TriggerWorld};
use bt_core::math::vec3::Vec3;

impl Actor {
    /// Sets the actor's scale (the float at +0x38).
    #[doc(alias = "func_80102FDC")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// Sets or clears the active bit of the activity word (bit 14).
    #[doc(alias = "func_80103110")]
    pub fn set_active(&mut self, active: bool) {
        self.activity.set_active(active);
    }

    /// Sets or clears the bit that keeps the marker in its place (bit 5 of
    /// the behaviour word).
    #[doc(alias = "func_80102FE8")]
    pub fn set_marker_fixed(&mut self, fixed: bool) {
        self.behaviour.set_marker_fixed(fixed);
    }

    /// Takes the kind's latch in the behaviour word (bit 18): returns true
    /// if it was set already, else sets it and returns false.
    #[doc(alias = "func_80102F14")]
    pub fn take_behaviour_latch(&mut self) -> bool {
        if self.behaviour.kind_latch() {
            return true;
        }
        self.behaviour.set_kind_latch(true);
        false
    }

    /// Takes the kind's latch in the presentation word (bit 18): returns true
    /// if it was set already, else sets it and returns false.
    #[doc(alias = "func_80102F44")]
    pub fn take_presentation_latch(&mut self) -> bool {
        if self.presentation.kind_latch() {
            return true;
        }
        self.presentation.set_kind_latch(true);
        false
    }
}

/// A function that does nothing: the hook that kinds use where they have
/// nothing to do.
#[doc(alias = "func_80102EC0")]
pub fn do_nothing(_actor: ActorIndex) {}

/// Whether a position lies in the territory of the actor: the volume of the
/// actor's territory group that holds it. An actor without a territory
/// (group 0) answers true without asking; otherwise the answer is whether the
/// zone query finds a volume at all (its -1 for none is false).
#[doc(alias = "func_80102EC8")]
pub fn in_territory<W>(world: &mut W, actor: ActorIndex, position: &Vec3) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    let territory = world.actors().get(actor).territory;
    if !territory.has_territory() {
        return true;
    }
    let (group, volume) = (territory.territory_group(), territory.territory_volume());
    world.territory_volume_at(position, group, volume) != -1
}

/// Where and how large the actor's blob shadow is asked for in this frame:
/// the actor's position and its scale times the kind's shadow scale. An
/// actor with a blob shadow asks for it when it was drawn in this frame, or
/// when the actor it is linked to (its shadow) was drawn or is not on a
/// floor. The kind's descriptor is asked once, and only when a shadow is
/// asked for.
///
/// # Panics
///
/// If the actor has a link and the link's marker names no actor of the array,
/// and, when a shadow is asked for, if the actor has no kind.
pub fn shadow_request<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<(Vec3, f32)> {
    let this = world.actors().get(actor);
    if !this.behaviour.has_blob_shadow() {
        return None;
    }
    let (position, scale, link) = (this.position, this.scale, this.link);
    if !this.activity.drawn_this_frame() {
        let link = link?;
        let framework = world.framework();
        let parent = framework.actors.of_marker(&framework.markers, link);
        let parent = framework.actors.get(parent);
        if !parent.activity.drawn_this_frame() && parent.lifecycle.shadow_on_floor() {
            return None;
        }
    }
    let shadow_scale = actor_info(world, actor).shadow_scale;
    Some((position, scale * shadow_scale))
}

/// Draws the actor's blob shadow: asks the shadow kind to place it
/// ([`place_shadow`]) where and as large as [`shadow_request`] says.
///
/// # Panics
///
/// As [`shadow_request`] and [`place_shadow`].
#[doc(alias = "func_80103040")]
pub fn update_shadow<W: ShadowWorld>(world: &mut W, actor: ActorIndex) {
    if let Some((position, scale)) = shadow_request(world, actor) {
        place_shadow(world, actor, &position, scale);
    }
}

/// Moves the actor's marker to the actor: its position, and its rotation
/// wrapped into `[0, 360]` ([`place`]).
///
/// # Panics
///
/// If the actor has no marker (the original passes the NULL pointer on), and
/// as [`place`].
#[doc(alias = "func_80103014")]
pub fn sync_marker_rotation<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    let this = world.actors().get(actor);
    let marker = this.marker.expect("the actor has a marker");
    let (position, rotation) = (this.position, this.rotation);
    place(world, marker, &position, &rotation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_stored_and_the_active_bit_is_bit_14() {
        let mut actor = Actor::default();
        actor.set_scale(2.5);
        assert_eq!(actor.scale, 2.5);
        actor.activity.0 = 0xFFFF_FFFF;
        actor.set_active(false);
        assert_eq!(actor.activity.0, !(1u32 << 14));
        actor.set_active(true);
        assert_eq!(actor.activity.0, 0xFFFF_FFFF);
        actor.activity.0 = 0;
        actor.set_active(true);
        assert_eq!(actor.activity.0, 0x4000);
    }

    #[test]
    fn the_marker_fixed_bit_is_bit_5_of_the_behaviour_word() {
        let mut actor = Actor::default();
        actor.behaviour.0 = 0xFFFF_FFFF;
        actor.set_marker_fixed(false);
        assert_eq!(actor.behaviour.0, !(1u32 << 5));
        actor.set_marker_fixed(true);
        assert_eq!(actor.behaviour.0, 0xFFFF_FFFF);
        actor.behaviour.0 = 0;
        actor.set_marker_fixed(true);
        assert_eq!(actor.behaviour.0, 0x20);
    }

    #[test]
    fn a_latch_is_taken_once_in_its_own_word() {
        let mut actor = Actor::default();
        assert!(!actor.take_behaviour_latch());
        assert_eq!((actor.behaviour.0, actor.presentation.0), (1 << 18, 0));
        assert!(actor.take_behaviour_latch());
        assert_eq!(actor.behaviour.0, 1 << 18);
        assert!(!actor.take_presentation_latch());
        assert_eq!(
            (actor.behaviour.0, actor.presentation.0),
            (1 << 18, 1 << 18)
        );
        assert!(actor.take_presentation_latch());
        actor.behaviour.0 = 0xFFFF_FFFF ^ (1 << 18);
        assert!(!actor.take_behaviour_latch());
        assert_eq!(actor.behaviour.0, 0xFFFF_FFFF);
    }

    use crate::actors::framework::array::Actors;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::framework::world::Framework;

    struct ShadowTestWorld {
        framework: Framework,
        kind_asked: usize,
    }

    impl ActorWorld for ShadowTestWorld {
        unreached_actor_world!("the unit tests of body");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            self.kind_asked += 1;
            // Leaks one descriptor per test world: fine for a unit test.
            Box::leak(Box::new(ActorInfo {
                shadow_scale: 4.0,
                ..ActorInfo::default()
            }))
        }
    }

    fn shadow_world(own: Actor, shadow: Option<Actor>) -> ShadowTestWorld {
        let mut framework = Framework::default();
        let mut actors = vec![own];
        if let Some(shadow) = shadow {
            actors.push(shadow);
            // Marker 0 belongs to the second actor.
            framework
                .markers
                .get_mut(MarkerId(0))
                .set_actor_index(ActorIndex(1));
            actors[0].link = Some(MarkerId(0));
        }
        framework.actors = Actors::from_actors(actors);
        ShadowTestWorld {
            framework,
            kind_asked: 0,
        }
    }

    fn with_shadow(drawn: bool) -> Actor {
        let mut actor = Actor {
            position: Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            scale: 0.5,
            kind: Some(KindRef(0)),
            ..Actor::default()
        };
        actor.behaviour.set_has_blob_shadow(true);
        actor.activity.set_drawn_this_frame(drawn);
        actor
    }

    #[test]
    fn the_shadow_is_asked_for_by_an_actor_that_was_drawn() {
        let mut world = shadow_world(with_shadow(true), None);
        let (position, scale) = shadow_request(&mut world, ActorIndex(0)).expect("a request");
        assert_eq!((position.y, scale), (2.0, 2.0));
        assert_eq!(world.kind_asked, 1);
        // Without the shadow bit nothing is asked, not even the kind.
        let mut plain = with_shadow(true);
        plain.behaviour.set_has_blob_shadow(false);
        let mut world = shadow_world(plain, None);
        assert!(shadow_request(&mut world, ActorIndex(0)).is_none());
        assert_eq!(world.kind_asked, 0);
    }

    #[test]
    fn an_undrawn_actor_follows_its_linked_actor() {
        // No link: no request.
        let mut world = shadow_world(with_shadow(false), None);
        assert!(shadow_request(&mut world, ActorIndex(0)).is_none());
        assert_eq!(world.kind_asked, 0);
        // The linked actor was drawn.
        let mut shadow = Actor::default();
        shadow.activity.set_drawn_this_frame(true);
        shadow.lifecycle.set_shadow_on_floor(true);
        let mut world = shadow_world(with_shadow(false), Some(shadow));
        assert!(shadow_request(&mut world, ActorIndex(0)).is_some());
        // Not drawn, but on a floor: nothing. Not on a floor: a request.
        let mut shadow = Actor::default();
        shadow.lifecycle.set_shadow_on_floor(true);
        let mut world = shadow_world(with_shadow(false), Some(shadow));
        assert!(shadow_request(&mut world, ActorIndex(0)).is_none());
        assert_eq!(world.kind_asked, 0);
        let mut world = shadow_world(with_shadow(false), Some(Actor::default()));
        assert!(shadow_request(&mut world, ActorIndex(0)).is_some());
        assert_eq!(world.kind_asked, 1);
    }

    mod territory {
        use super::*;
        use crate::actors::framework::kind::ActorId;
        use crate::actors::framework::props::{NodePropRef, PropRange};
        use crate::actors::framework::world::CubeRef;
        use crate::world::spatial::{SurfaceFlags, TriangleHit};
        use bt_core::math::vec3::IntVec3;

        /// A world whose zone query answers a fixed number and logs what it
        /// was asked.
        #[derive(Default)]
        struct ZoneWorld {
            framework: Framework,
            answer: i32,
            asked: Vec<(i32, i32)>,
        }

        impl ActorWorld for ZoneWorld {
            fn framework(&self) -> &Framework {
                &self.framework
            }
            fn framework_mut(&mut self) -> &mut Framework {
                &mut self.framework
            }
            fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
                unreachable!("the territory test asks no kind")
            }
            fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
                unreachable!("the territory test asks no kind")
            }
        }

        macro_rules! unreached {
            ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
                $(
                    #[allow(unused_variables)]
                    fn $name(&mut self $(, $arg: $ty)*) -> $ret {
                        unreachable!(concat!("in_territory does not call ", stringify!($name)))
                    }
                )*
            };
        }

        impl crate::actors::framework::world::GridWorld for ZoneWorld {
            k0d_prop_range_change_unreached!("the K0-D additions");
            k0d_grid_world_stubs!("the K0-D additions");

            unreached_spatial_extras_grid!("the territory test of body");

            fn node_range(&self, _: CubeRef) -> PropRange {
                unreachable!("in_territory does not call node_range")
            }

            fn prop_range(&self, _: CubeRef) -> PropRange {
                unreachable!("in_territory does not call prop_range")
            }

            unreached! {
                fn cube_id(&mut self, cube: CubeRef) -> i32;
                fn cube_by_id(&mut self, id: i32) -> CubeRef;
                fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
                fn cube_id_at(&mut self, position: &IntVec3) -> i32;
                fn outside_cube(&mut self) -> CubeRef;
                fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
                fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
                fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
                fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
                fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
                fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
                fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
            }
        }

        impl crate::actors::framework::world::GeometryWorld for ZoneWorld {
            k0d_geometry_world_stubs!("the K0-D additions");

            unreached_spatial_extras_geo!("the territory test of body");

            unreached! {
                fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
                fn last_hit_vertices(&mut self) -> [Vec3; 3];
                fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
            }
        }

        impl crate::actors::framework::world::ZoneWorld for ZoneWorld {
            k0d_zone_world_stubs!("the K0-D additions");

            unreached_spatial_extras_zone!("the territory test of body");

            fn territory_volume_at(&mut self, _: &Vec3, group: i32, first_try: i32) -> i32 {
                self.asked.push((group, first_try));
                self.answer
            }

            unreached! {
                fn territory_group_at(&mut self, position: &Vec3) -> i32;
            }
        }

        fn zone_world(territory: u32, answer: i32) -> ZoneWorld {
            let mut actor = Actor::default();
            actor.territory.0 = territory;
            let mut world = ZoneWorld {
                answer,
                ..ZoneWorld::default()
            };
            world.framework.actors = Actors::from_actors(vec![actor]);
            world
        }

        #[test]
        fn an_actor_without_a_territory_is_in_it_without_asking() {
            let mut world = zone_world(0x0000_03F0, -1);
            assert!(in_territory(&mut world, ActorIndex(0), &Vec3::ZERO));
            assert!(world.asked.is_empty());
        }

        #[test]
        fn a_territory_asks_its_group_and_volume_and_only_minus_one_is_outside() {
            // Group 5 and volume 2 are stored plus one.
            let territory = 6 << 25 | 3 << 4;
            for (answer, inside) in [(-1, false), (0, true), (2, true), (7, true), (-2, true)] {
                let mut world = zone_world(territory, answer);
                assert_eq!(
                    in_territory(&mut world, ActorIndex(0), &Vec3::ZERO),
                    inside,
                    "answer {answer}"
                );
                assert_eq!(world.asked, [(5, 2)]);
            }
        }
    }
}
