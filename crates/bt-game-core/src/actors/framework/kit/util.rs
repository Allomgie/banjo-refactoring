//! `su/baddie/Dll.c` (territory and ground helpers for kinds): wave 4a,
//! group 3 (`navigation.md`).
//!
//! **Step K0-g3 ports one of the thirteen:** [`assign_territory_at`]
//! (`subaddieDll_entrypoint_2`); step K1 ports [`assign_territory_here`]
//! (`subaddieDll_entrypoint_1`). The other eleven are the plan's rest.
//!
//! **Equivalence decisions.**
//!
//! - The territory group is stored plus one in seven bits of the actor's
//!   territory word, and **read back** before the next step: a group of 127
//!   stores 0 and counts as none, a group above 127 wraps, as the original's
//!   bit field does. The volume is stored plus one in six bits.
//! - The up-calls are `SpatialWorld`'s `territory_group_at` and
//!   `territory_volume_at` (the original's `func_800CBC3C` and
//!   `func_800CC338`). The first store lies before the second up-call, as in
//!   the original.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::{ActorWorld, SpatialWorld};
use bt_core::math::vec3::Vec3;

/// Gives the actor the territory group that holds `point` and the volume of
/// that group that holds it; false (the volume untouched) if no group does.
#[doc(alias = "subaddieDll_entrypoint_2")]
pub fn assign_territory_at<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
) -> bool {
    let group = world.territory_group_at(point);
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_territory_group(group);
    let territory = world.actors().get(actor).territory;
    if !territory.has_territory() {
        return false;
    }
    let volume = world.territory_volume_at(point, territory.territory_group(), 0);
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_territory_volume(volume);
    true
}

/// Assigns the actor the territory at its own position
/// ([`assign_territory_at`]).
#[doc(alias = "subaddieDll_entrypoint_1")]
pub fn assign_territory_here<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> bool {
    let position = world.actors().get(actor).position;
    assign_territory_at(world, actor, &position)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::props::{NodePropRef, PropRange};
    use crate::actors::framework::world::{CubeRef, Framework};
    use crate::world::spatial::{SurfaceFlags, TriangleHit};
    use bt_core::math::vec3::IntVec3;

    /// A world whose territory answers fixed numbers and logs its calls.
    #[derive(Default)]
    struct Territory {
        framework: Framework,
        group: i32,
        volume: i32,
        log: Vec<String>,
    }

    impl ActorWorld for Territory {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the territory asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the territory asks no kind")
        }
    }

    /// The methods of `SpatialWorld` the test never reaches.
    macro_rules! unreached {
        ($(fn $name:ident(&self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
            $(
                #[allow(unused_variables)]
                fn $name(&self $(, $arg: $ty)*) -> $ret {
                    unreachable!(concat!("the territory does not call ", stringify!($name)))
                }
            )*
        };
        ($(fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
            $(
                #[allow(unused_variables)]
                fn $name(&mut self $(, $arg: $ty)*) -> $ret {
                    unreachable!(concat!("the territory does not call ", stringify!($name)))
                }
            )*
        };
    }

    impl SpatialWorld for Territory {
        unreached_spatial_extras!("the territory test of kit::util");
        fn territory_group_at(&mut self, _: &Vec3) -> i32 {
            self.log.push("group".to_string());
            self.group
        }
        fn territory_volume_at(&mut self, _: &Vec3, group: i32, first_try: i32) -> i32 {
            self.log.push(format!("volume {group} {first_try}"));
            self.volume
        }
        unreached! {
            fn node_range(&self, cube: CubeRef) -> PropRange;
            fn prop_range(&self, cube: CubeRef) -> PropRange;
        }
        unreached! {
            fn cube_id(&mut self, cube: CubeRef) -> i32;
            fn cube_by_id(&mut self, id: i32) -> CubeRef;
            fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
            fn cube_id_at(&mut self, position: &IntVec3) -> i32;
            fn outside_cube(&mut self) -> CubeRef;
            fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
            fn last_hit_vertices(&mut self) -> [Vec3; 3];
            fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
            fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
            fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
            fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
        }
    }

    fn world(group: i32, volume: i32) -> Territory {
        let mut world = Territory {
            group,
            volume,
            ..Territory::default()
        };
        world.framework.actors = Actors::from_actors(vec![Actor::default()]);
        world
    }

    fn territory(world: &Territory) -> u32 {
        world.framework.actors.get(ActorIndex(0)).territory.0
    }

    #[test]
    fn a_group_and_a_volume_are_stored_plus_one() {
        let mut world = world(5, 2);
        assert!(assign_territory_at(
            &mut world,
            ActorIndex(0),
            &Vec3::default()
        ));
        assert_eq!(territory(&world), 6 << 25 | 3 << 4);
        assert_eq!(world.log, ["group", "volume 5 0"]);
    }

    #[test]
    fn no_group_leaves_the_volume_alone() {
        let mut world = world(-1, 2);
        world.framework.actors.get_mut(ActorIndex(0)).territory.0 = 0x0000_03F0;
        assert!(!assign_territory_at(
            &mut world,
            ActorIndex(0),
            &Vec3::default()
        ));
        assert_eq!(territory(&world), 0x0000_03F0);
        assert_eq!(world.log, ["group"]);
    }

    #[test]
    fn a_group_of_127_wraps_to_none_and_one_above_wraps_into_the_field() {
        let mut world = world(127, 0);
        assert!(!assign_territory_at(
            &mut world,
            ActorIndex(0),
            &Vec3::default()
        ));
        assert_eq!(territory(&world) >> 25, 0);
        // 200 + 1 = 201 = 0x49 in seven bits: group 72.
        let mut world = self::world(200, 0);
        assert!(assign_territory_at(
            &mut world,
            ActorIndex(0),
            &Vec3::default()
        ));
        assert_eq!(world.log[1], "volume 72 0");
    }

    #[test]
    fn a_volume_of_63_wraps_to_none() {
        let mut world = world(3, 63);
        assert!(assign_territory_at(
            &mut world,
            ActorIndex(0),
            &Vec3::default()
        ));
        assert_eq!((territory(&world) >> 4) & 0x3F, 0);
    }
}
