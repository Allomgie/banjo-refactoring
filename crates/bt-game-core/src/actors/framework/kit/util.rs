//! `su/baddie/Dll.c` (territory and ground helpers for kinds): wave 4a,
//! group 3 (`navigation.md`).
//!
//! The thirteen entry points of the overlay and its one static helper. Step
//! K0-g3 ported [`assign_territory_at`] (`subaddieDll_entrypoint_2`), step K1
//! [`assign_territory_here`] (`subaddieDll_entrypoint_1`); step "rest
//! navigation_util" ports the other eleven and the static helper
//! `func_80800260_subaddieDll` ([`shake_point`]): [`leave_cube_grid`] (0),
//! [`refresh_territory_volume`] (3), [`reset_activity_radius`] (4),
//! [`is_drilled_by`] (5), [`shake_if_drilled`] (6), [`shake`] (7),
//! [`make_marker_passable`] (8), [`flag_and_make_passable`] (9),
//! [`GroundRect::between_props`] (10), [`stays_in_territory_after`] (11) and
//! [`GroundRect::random_point`] (12).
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
//! - [`refresh_territory_volume`] and [`stays_in_territory_after`] pass the
//!   territory word's group and volume on **as the fields hold them**, less
//!   one: [`refresh_territory_volume`] tests the volume field for 0 first,
//!   [`stays_in_territory_after`] does not (an actor with a group and no
//!   volume asks for the volume -1).
//! - `subaddieDll_entrypoint_7` is a thunk: its body calls the static helper
//!   with the registers it was entered with, so its two arguments are the
//!   helper's (the decompilation shows none; D). [`shake`] takes them
//!   explicitly. `subaddieDll_entrypoint_8` likewise passes its marker on to
//!   the lookup of the marker's actor, and its result is that actor
//!   (the decompilation declares no argument; D).
//! - The original's `rect` of `subaddieDll_entrypoint_6` and `_7` is the
//!   *actor*: its first word is the actor's marker and the two floats the
//!   helper moves are the actor's x and z (+0x04 and +0x0C).
//! - The shake adds the same amount, as a float, to x and z: the sign comes
//!   from the lowest bit of the frame counter, and the negation wraps for the
//!   smallest integer.
//! - [`leave_cube_grid`] reads the solid bit of the marker's prop first, sets
//!   the marker's out-of-grid bit, lets the marker follow the actor
//!   ([`sync_marker_rotation`]: the marker's prop moves to the cube outside
//!   the grid) and writes the solid bit back, in the original's order.
//! - [`GroundRect::between_props`] asks the cube search for the first two
//!   node props with the id and takes the x and z of both; with fewer than
//!   two props the original reads an unset local (glitch candidate, the port
//!   panics).
//!
//! - [`flag_and_make_passable`] takes the flag as the port's `GameFlag` (a
//!   `u16`); the original's `int` flag is far below 0x10000 in the game, and
//!   the function has no caller (the oracle keeps the flag inside the range).
//!   [`make_marker_passable`] is called by it only, and the function that
//!   calls it has no caller either (decomp `dd255b2`).
//! - The solid-bit round trip of [`leave_cube_grid`] has no observable
//!   effect (the sync keeps all bits of the prop's flags); it stays, in the
//!   original's order.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::body::sync_marker_rotation;
use crate::actors::framework::kind::actor_info;
use crate::actors::framework::markers::{MarkerId, prop_flag, replace_prop_flag, set_collidable};
use crate::actors::framework::world::{
    ActorWorld, EngineWorld, PhysicsWorld, PlayerWorld, ProgressWorld, SpatialWorld, TriggerWorld,
};
use crate::actors::player::AttackKind;
use crate::actors::player::PlayerSlot;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction};
use bt_core::time::FrameCounter;

/// The player attack that [`is_drilled_by`] and [`shake_if_drilled`] look
/// for: the number `PlayerWorld::attack_on` answers while the player drills
/// (the Bill Drill; the callers are the drill plates and boulders, Q-g3-30).
pub const DRILL_ATTACK: AttackKind = AttackKind(0xB);

/// A rectangle in the ground plane, in whole units: four `s16` in the
/// original, in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroundRect {
    /// The smaller x (+0x00).
    pub min_x: i16,
    /// The smaller z (+0x02).
    pub min_z: i16,
    /// The larger x (+0x04).
    pub max_x: i16,
    /// The larger z (+0x06).
    pub max_z: i16,
}

impl GroundRect {
    /// The rectangle spanned by the x and z of the first two node props
    /// with an id: the node props are asked from the cube search, at most
    /// two, and each coordinate's smaller value is the minimum.
    ///
    /// # Panics
    ///
    /// If the search finds fewer than two node props (the original reads
    /// pointers it never wrote; glitch candidate).
    #[doc(alias = "subaddieDll_entrypoint_10")]
    pub fn between_props<W: ActorWorld + SpatialWorld>(world: &mut W, id: i32) -> GroundRect {
        let found = world.props_with_ids(&[id], 2);
        assert!(
            found.len() >= 2,
            "ground rectangle: the search for the node props with id {id} found {} \
             (the original reads two pointers it never wrote when it finds fewer than two)",
            found.len()
        );
        let props = &world.framework().props;
        let (a, b) = (props.node(found[0]).position, props.node(found[1]).position);
        GroundRect {
            min_x: a.x.min(b.x),
            min_z: a.z.min(b.z),
            max_x: a.x.max(b.x),
            max_z: a.z.max(b.z),
        }
    }

    /// A random point (x, z) of the rectangle: two draws of the primary
    /// stream, x first. Each result is stored as an `s16`.
    #[doc(alias = "subaddieDll_entrypoint_12")]
    pub fn random_point(&self, rng: &mut Rng) -> [i16; 2] {
        let x = rng.next_int_in(i32::from(self.min_x), i32::from(self.max_x));
        let z = rng.next_int_in(i32::from(self.min_z), i32::from(self.max_z));
        [x as i16, z as i16]
    }
}

/// Moves the actor's marker out of the cube grid, once: if the marker is not
/// out of it yet, its prop keeps its solid bit, the marker is marked as out of
/// the grid, follows the actor (its prop moves to the cube outside the grid)
/// and the solid bit is written back. Does nothing for a marker that is out
/// of the grid.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer;
/// glitch candidate), and as [`prop_flag`] and [`sync_marker_rotation`].
#[doc(alias = "subaddieDll_entrypoint_0")]
pub fn leave_cube_grid<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("leave_cube_grid: the actor has no marker (the original reads through NULL)");
    if world.markers().get(marker).stamp.outside_cubes() {
        return;
    }
    let solid = prop_flag(world, actor);
    world
        .markers_mut()
        .get_mut(marker)
        .stamp
        .set_outside_cubes(true);
    sync_marker_rotation(world, actor);
    replace_prop_flag(world, actor, solid);
}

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

/// Looks the actor's territory up again at its position: with a group and a
/// volume stored, asks `world::spatial` for the volume that holds the point
/// (trying the stored volume first) and stores it; false (the volume
/// untouched) without a group or a volume, or when no volume holds the
/// position.
#[doc(alias = "subaddieDll_entrypoint_3")]
pub fn refresh_territory_volume<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> bool {
    let this = world.actors().get(actor);
    let (position, territory) = (this.position, this.territory);
    if !territory.has_territory() || territory.territory_volume() == -1 {
        return false;
    }
    let volume = world.territory_volume_at(
        &position,
        territory.territory_group(),
        territory.territory_volume(),
    );
    if volume == -1 {
        return false;
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_territory_volume(volume);
    true
}

/// Sets the radius within which the actor is active: 0 (everywhere) if
/// `everywhere`, else the radius of the actor's kind.
///
/// # Panics
///
/// If `everywhere` is false and the actor has no kind (see [`actor_info`]).
#[doc(alias = "subaddieDll_entrypoint_4")]
pub fn reset_activity_radius<W: ActorWorld>(world: &mut W, actor: ActorIndex, everywhere: bool) {
    let radius = if everywhere {
        0
    } else {
        actor_info(world, actor).activity_radius
    };
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_radius(radius);
}

/// Whether the marker `other` (a player's: its kind is 0) belongs to the
/// player who drills the actor ([`DRILL_ATTACK`]) and stands on it. The
/// player's slot is the actor index the marker holds.
///
/// # Panics
///
/// If the actor has no marker (the original passes the NULL pointer on;
/// glitch candidate).
#[doc(alias = "subaddieDll_entrypoint_5")]
pub fn is_drilled_by<W: ActorWorld + PlayerWorld>(
    world: &mut W,
    actor: ActorIndex,
    other: MarkerId,
) -> bool {
    let other = world.markers().get(other);
    if other.packed.kind() != 0 {
        return false;
    }
    let slot = PlayerSlot(other.actor_index().0 as i32);
    let own = world
        .actors()
        .get(actor)
        .marker
        .expect("is_drilled_by: the actor has no marker (the original passes NULL on)");
    if world.attack_on(slot, Some(own)) != DRILL_ATTACK {
        return false;
    }
    world.standing_on(slot) == Some(own)
}

/// False, after shaking the actor ([`shake_point`]), if the main player drills
/// it ([`DRILL_ATTACK`]); else true and nothing happens.
///
/// # Panics
///
/// If the actor has no marker (the original passes the NULL pointer on;
/// glitch candidate).
#[doc(alias = "subaddieDll_entrypoint_6")]
pub fn shake_if_drilled<W>(world: &mut W, actor: ActorIndex, amount: i32) -> bool
where
    W: ActorWorld + PlayerWorld + PartyWorld + EngineWorld,
{
    let slot = world.main_player();
    let own = world
        .actors()
        .get(actor)
        .marker
        .expect("shake_if_drilled: the actor has no marker (the original passes NULL on)");
    if world.attack_on(slot, Some(own)) != DRILL_ATTACK {
        return true;
    }
    shake(world, actor, amount);
    false
}

/// Shakes the actor: [`shake_point`] on its position with the frame counter.
#[doc(alias = "subaddieDll_entrypoint_7")]
pub fn shake<W: ActorWorld + EngineWorld>(world: &mut W, actor: ActorIndex, amount: i32) {
    let counter = *world.frame_counter();
    shake_point(
        &mut world.actors_mut().get_mut(actor).position,
        &counter,
        amount,
    );
}

/// Moves a point by `amount` along x and z, forwards in a frame with the
/// counter's lowest bit set and backwards in the others (the negation of the
/// smallest integer wraps). The amount is converted to a float once and added
/// to both.
#[doc(alias = "func_80800260_subaddieDll")]
pub fn shake_point(point: &mut Vec3, counter: &FrameCounter, amount: i32) {
    let offset = if counter.masked(1) != 0 {
        amount
    } else {
        amount.wrapping_neg()
    };
    let offset = offset as f32;
    point.x += offset;
    point.z += offset;
}

/// Makes the marker's actor passable (its marker stops being collidable) and
/// returns the actor.
///
/// # Panics
///
/// As [`set_collidable`] (the marker's actor has no marker), and if the
/// marker's actor index lies outside the actor array. No caller in the game
/// but [`flag_and_make_passable`] (decomp `dd255b2`).
#[doc(alias = "subaddieDll_entrypoint_8")]
pub fn make_marker_passable<W: ActorWorld>(world: &mut W, marker: MarkerId) -> ActorIndex {
    let actor = world.actors().of_marker(world.markers(), marker);
    set_collidable(world, actor, false);
    actor
}

/// Sets the progress flag, then makes the marker's actor passable
/// ([`make_marker_passable`]) and returns it.
///
/// # Panics
///
/// As [`make_marker_passable`]. No caller in the game (decomp `dd255b2`).
#[doc(alias = "subaddieDll_entrypoint_9")]
pub fn flag_and_make_passable<W: ActorWorld + ProgressWorld>(
    world: &mut W,
    marker: MarkerId,
    flag: GameFlag,
) -> ActorIndex {
    world.set_progress_flag(flag);
    make_marker_passable(world, marker)
}

/// Whether the actor, moved by `distance` along `heading` (degrees; both the
/// original's integers), still lies in its territory volume: true without a
/// group, false if `world::spatial` finds no volume holding the moved point.
/// The volume is asked with the stored volume less one, also -1 for an actor
/// with a group and no volume.
///
/// # Panics
///
/// As `add_assign_xz_direction` for a heading the sine of which the console
/// stops on.
#[doc(alias = "subaddieDll_entrypoint_11")]
pub fn stays_in_territory_after<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    heading: i32,
    distance: i32,
) -> bool {
    let this = world.actors().get(actor);
    if !this.territory.has_territory() {
        return true;
    }
    let mut point = this.position;
    add_assign_xz_direction(&mut point, heading as f32, distance as f32);
    let territory = world.actors().get(actor).territory;
    world.territory_volume_at(
        &point,
        territory.territory_group(),
        territory.territory_volume(),
    ) != -1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::props::{CubePropRef, NodePropRef, PropRange};
    use crate::actors::framework::world::{CubeRef, Framework};
    use crate::world::spatial::{SurfaceFlags, TriangleHit, ZoneVolume};
    use bt_core::collections::RunPool;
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

    impl crate::actors::framework::world::GridWorld for Territory {
        k0d_prop_range_change_unreached!("the K0-D additions");
        k0d_grid_world_stubs!("the K0-D additions");

        unreached_spatial_extras_grid!("the territory test of kit::util");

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
            fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
            fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
            fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
        }
    }

    impl crate::actors::framework::world::GeometryWorld for Territory {
        k0d_geometry_world_stubs!("the K0-D additions");

        unreached_spatial_extras_geo!("the territory test of kit::util");

        unreached! {
            fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
            fn last_hit_vertices(&mut self) -> [Vec3; 3];
            fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
        }
    }

    impl crate::actors::framework::world::ZoneWorld for Territory {
        k0d_zone_world_stubs!("the K0-D additions");

        unreached_spatial_extras_zone!("the territory test of kit::util");

        fn territory_group_at(&mut self, _: &Vec3) -> i32 {
            self.log.push("group".to_string());
            self.group
        }

        fn territory_volume_at(&mut self, _: &Vec3, group: i32, first_try: i32) -> i32 {
            self.log.push(format!("volume {group} {first_try}"));
            self.volume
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

    // ---- the rest of the overlay (step "navigation_util") ----

    /// A compact `unreachable!` body for every method a test world does not
    /// reach (`&self` and `&mut self` alike).
    macro_rules! never_reached {
        () => {};
        (fn $name:ident(&self $(, $arg:ident: $ty:ty)*) $(-> $ret:ty)?; $($rest:tt)*) => {
            #[allow(unused_variables)]
            fn $name(&self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!("the util test does not call ", stringify!($name)))
            }
            never_reached! { $($rest)* }
        };
        (fn $name:ident(&mut self $(, $arg:ident: $ty:ty)*) $(-> $ret:ty)?; $($rest:tt)*) => {
            #[allow(unused_variables)]
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!("the util test does not call ", stringify!($name)))
            }
            never_reached! { $($rest)* }
        };
    }

    /// A world with a node pool, a territory that answers fixed numbers, a
    /// player who has an attack and stands on a marker, and a log of the
    /// flags set.
    #[derive(Default)]
    struct Scene {
        framework: Framework,
        volume: i32,
        attack: i32,
        standing: Option<MarkerId>,
        log: Vec<String>,
        nodes_found: usize,
    }

    impl ActorWorld for Scene {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            self.log.push("kind_info".to_string());
            // A leaked descriptor keeps the test world simple.
            Box::leak(Box::new(ActorInfo {
                activity_radius: 0x1234,
                ..ActorInfo::default()
            }))
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the util test asks no kind id")
        }
    }

    impl crate::actors::framework::world::GridWorld for Scene {
        k0d_prop_range_change_unreached!("the K0-D additions");
        k0d_grid_world_stubs!("the K0-D additions");

        fn props_with_ids(&mut self, ids: &[i32], limit: usize) -> Vec<NodePropRef> {
            self.log.push(format!("props {ids:?} {limit}"));
            (1..=self.nodes_found.min(limit))
                .map(|n| NodePropRef(n as u16))
                .collect()
        }

        never_reached! {
            fn cube_id(&mut self, cube: CubeRef) -> i32;
            fn cube_by_id(&mut self, id: i32) -> CubeRef;
            fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
            fn cube_id_at(&mut self, position: &IntVec3) -> i32;
            fn outside_cube(&mut self) -> CubeRef;
            fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
            fn node_range(&self, cube: CubeRef) -> PropRange;
            fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn prop_range(&self, cube: CubeRef) -> PropRange;
            fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
            fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
            fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
            fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
            fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;
            fn first_prop_with_id(&mut self, id: i32, near: Option<&IntVec3>) -> Option<NodePropRef>;
            fn nearest_prop(&mut self, position: &IntVec3, kind: i32, radius: i32) -> Option<(CubeRef, CubePropRef)>;
            fn register_cube_zones(&mut self);
            fn spawn_placed_actors(&mut self);
            fn finish_cube_setup(&mut self);
        }
    }

    impl crate::actors::framework::world::GeometryWorld for Scene {
        k0d_geometry_world_stubs!("the K0-D additions");

        never_reached! {
            fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
            fn last_hit_vertices(&mut self) -> [Vec3; 3];
            fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
            fn section_holds_point(&mut self, section: i32) -> bool;
            fn section_at(&mut self, position: &Vec3) -> i32;
            fn section_segment_hit(&mut self, section: i32, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
        }
    }

    impl crate::actors::framework::world::ZoneWorld for Scene {
        k0d_zone_world_stubs!("the K0-D additions");

        fn territory_group_at(&mut self, _: &Vec3) -> i32 {
            unreachable!("the util test asks no group")
        }

        fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32 {
            self.log.push(format!(
                "volume ({}, {}, {}) {group} {first_try}",
                position.x, position.y, position.z
            ));
            self.volume
        }

        never_reached! {
            fn territory_group_count(&mut self) -> i32;
            fn territory_volume_count(&mut self, group: i32) -> u32;
            fn territory_blocker_count(&mut self, group: i32) -> u8;
            fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume;
            fn territory_blocker(&mut self, group: i32, blocker: i32) -> ZoneVolume;
            fn territory_volume_has_walls(&mut self, group: i32, volume: i32) -> bool;
            fn init_zone_bounds(&mut self);
            fn free_zone_bounds(&mut self);
        }
    }

    impl PlayerWorld for Scene {
        #[allow(unused_variables)]
        fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(
                "PlayerWorld::set_main_player_control_lock is not called by this test world"
            )
        }
        unreached_player_health!("the unit-test world of kit util");
        unreached_player_volumes!("the unit-test world of util");
        unreached_player_effects!("the unit-test world of util");
        unreached_player_gates!("this unit-test world");
        unreached_player_triggers!("this unit-test world");
        unreached_player_slope!("this unit-test world");
        unreached_player_main_camera!("this unit-test world");
        #[allow(unused_variables)]
        fn transformation_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::player_transformation is not called by this test world")
        }
        fn attack_on(&mut self, slot: PlayerSlot, target: Option<MarkerId>) -> AttackKind {
            let target = target.expect("the unit test passes the actor's marker");
            self.log.push(format!("attack_on {} {}", slot.0, target.0));
            AttackKind(self.attack)
        }
        fn standing_on(&mut self, slot: PlayerSlot) -> Option<MarkerId> {
            self.log.push(format!("standing_on {}", slot.0));
            self.standing
        }
        never_reached! {
        fn player_position(&mut self) -> bt_core::math::vec3::Vec3;
        fn player_position_of(&mut self, player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        fn main_player_present(&mut self) -> i32;
        fn main_player_noticeable(&mut self) -> i32;
        fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId;
        fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass;
        fn main_player_anchor(&mut self, anchor: crate::actors::player::AnchorId) -> bt_core::math::vec3::Vec3;
        fn is_present(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        fn hit_sphere_count(&mut self, player: crate::actors::player::PlayerSlot) -> i32;
        fn hit_sphere(&mut self, player: crate::actors::player::PlayerSlot, index: i32) -> (bt_core::math::vec3::Vec3, f32);
        fn main_player_hit_sphere(&mut self) -> (bt_core::math::vec3::Vec3, f32);
        fn anchor_position(&mut self, player: crate::actors::player::PlayerSlot, anchor: crate::actors::player::AnchorId) -> bt_core::math::vec3::Vec3;
        fn has_transformation_in(&mut self, player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask) -> bool;
        fn add_aim_offset(&mut self, player: crate::actors::player::PlayerSlot, point: &mut bt_core::math::vec3::Vec3) -> f32;
        fn can_interact(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        fn can_talk(&mut self, player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask, classes: u32) -> bool;
        fn can_talk_on_button(&mut self, player: crate::actors::player::PlayerSlot, transformations: crate::actors::player::TransformationMask, classes: u32) -> bool;
        fn yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn cancel_talk(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        fn set_control_lock(&mut self, player: crate::actors::player::PlayerSlot, lock: crate::actors::player::ControlLock);
        fn set_control_lock_at(&mut self, player: crate::actors::player::PlayerSlot, lock: crate::actors::player::ControlLock, target: Option<&bt_core::math::vec3::Vec3>);
        fn place(&mut self, player: crate::actors::player::PlayerSlot, position: &bt_core::math::vec3::Vec3);
        fn set_rotation(&mut self, player: crate::actors::player::PlayerSlot, rotation: &bt_core::math::vec3::Vec3);
        fn move_to(&mut self, player: crate::actors::player::PlayerSlot, position: &bt_core::math::vec3::Vec3);
        fn camera_of(&mut self, player: crate::actors::player::PlayerSlot) -> Option<crate::subsystems::camera::CameraRef>;
        fn offers_item(&mut self, position: &bt_core::math::vec3::Vec3, radius: f32, item: i32, receiver: crate::actors::framework::markers::MarkerId) -> bool;
        fn held_item(&mut self) -> i32;
        fn held_item_marker(&mut self) -> Option<crate::actors::framework::markers::MarkerId>;
        fn held_item_ready(&mut self) -> bool;
        fn hand_over_to(&mut self, position: &bt_core::math::vec3::Vec3);
        fn set_input_frozen(&mut self, frozen: bool);
        fn aim_offset(&mut self, player: crate::actors::player::PlayerSlot) -> (bt_core::math::vec3::Vec3, f32);
        fn pitch_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn stick_angle_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn stick_distance_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn control_lock_of(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::ControlLock;
        fn ideal_yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn climb_bottom_of(&mut self, player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        fn model_to_world(&mut self, player: crate::actors::player::PlayerSlot, vector: &bt_core::math::vec3::Vec3) -> bt_core::math::vec3::Vec3;
        fn player_facing_of(&mut self, slot: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        fn is_drawn(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        fn model_shown_in_own_view(&mut self, player: crate::actors::player::PlayerSlot) -> i32;
        fn player_camera_blocks(&mut self, slot: crate::actors::player::PlayerSlot) -> (crate::subsystems::camera::region_tracker::RegionTracker, crate::subsystems::camera::player_control::PlayerCameraControl);
        fn store_player_camera_control(&mut self, slot: crate::actors::player::PlayerSlot, control: crate::subsystems::camera::player_control::PlayerCameraControl);
        fn water_byte_of(&mut self, player: crate::actors::player::PlayerSlot) -> u8;
        }
        k0d_player_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::state_machine::StateTableWorld for Scene {
        k0d_state_table_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::party::PartyWorld for Scene {
        #[allow(unused_variables)]
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::controlled_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::follower_transformation is not called by this test world")
        }
        #[allow(unused_variables)]
        fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerWorld::park_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
            unreachable!("PlayerWorld::parked_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_member_controlled(
            &mut self,
            member: crate::actors::player::TransformationId,
            controlled: i32,
        ) {
            unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
            unreachable!("PlayerWorld::unpark_member is not called by this test world")
        }
        unreached_player_health__party_world!("the unit-test world of kit util");
        unreached_player_volumes__party_world!("the unit-test world of util");
        #[allow(unused_variables)]
        fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::slot_in_use is not called by this test world")
        }
        #[allow(unused_variables)]
        fn party_mode(&mut self) -> crate::actors::player::PartyMode {
            unreachable!("PlayerWorld::party_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn member_is_parked(&mut self, character: crate::actors::player::TransformationId) -> bool {
            unreachable!("PlayerWorld::character_is_parked is not called by this test world")
        }
        fn main_player(&mut self) -> PlayerSlot {
            self.log.push("main_player".to_string());
            PlayerSlot(2)
        }
        never_reached! {
        fn slot_count(&mut self) -> i32;
        fn velocity_of(&mut self, player: crate::actors::player::PlayerSlot) -> bt_core::math::vec3::Vec3;
        fn is_controlled(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        }
        k0d_party_world_stubs!("the unit-test world of kit util");
        k0d_party_world_committed_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::input::PlayerInputWorld for Scene {
        never_reached! {
        fn holds_r(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
        fn wants(&mut self, player: crate::actors::player::PlayerSlot, intent: crate::actors::player::input::Intent) -> bool;
        }
        k0d_player_input_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::vitals::VitalsWorld for Scene {
        unreached_player_health__vitals_world!("the unit-test world of kit util");
        k0d_vitals_world_stubs!("the unit-test world of kit util");
        k0d_vitals_world_committed_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for Scene {
        unreached_player_health__lifecycle_world!("the unit-test world of kit util");
        unreached_player_volumes__lifecycle_world!("the unit-test world of util");
        never_reached! {
        fn size_factor(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
        fn movement_class(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::MovementClass;
        fn medium_class(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::MediumClass;
        }
        k0d_lifecycle_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::state_machine::StateMachineWorld for Scene {
        #[allow(unused_variables)]
        fn send_interrupt_with_word(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::send_interrupt_with_word is not called by this test world")
        }
        unreached_player_volumes__state_machine_world!("the unit-test world of util");
        #[allow(unused_variables)]
        fn send_interrupt(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::interrupt_player is not called by this test world")
        }
        never_reached! {
        fn force_state(&mut self, player: crate::actors::player::PlayerSlot, way: i32);
        fn current_state(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::PlayerStateId;
        fn state_has(&mut self, player: crate::actors::player::PlayerSlot, state: crate::actors::player::PlayerStateId, traits: crate::actors::player::StateTraits) -> bool;
        fn step_timer(&mut self, player: crate::actors::player::PlayerSlot, timer: crate::actors::player::StepTimerId) -> f32;
        fn set_step_timer(&mut self, player: crate::actors::player::PlayerSlot, timer: crate::actors::player::StepTimerId, value: f32);
        fn decrement_step_timer(&mut self, player: crate::actors::player::PlayerSlot, timer: crate::actors::player::StepTimerId);
        }
        k0d_state_machine_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::movement::MovementWorld for Scene {
        unreached_player_effects__movement_world!("the unit-test world of util");
        #[allow(unused_variables)]
        fn player_own_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("PlayerWorld::player_own_position is not called by this test world")
        }
        never_reached! {
        fn turn_mode(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::TurnMode;
        fn physics_mode(&mut self, player: crate::actors::player::PlayerSlot) -> crate::actors::player::PlayerPhysicsMode;
        }
        k0d_movement_world_stubs!("the unit-test world of kit util");
        k0d_movement_world_committed_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for Scene {
        unreached_player_volumes__player_collision_world!("the unit-test world of util");
        unreached_player_effects__player_collision_world!("the unit-test world of util");
        k0d_player_collision_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::appearance::AppearanceWorld for Scene {
        unreached_player_effects__appearance_world!("the unit-test world of util");
        never_reached! {
        fn set_appearance_camera_switch(&mut self, slot: crate::actors::player::PlayerSlot, on: bool);
        fn appearance_heading(&mut self, slot: crate::actors::player::PlayerSlot) -> Option<f32>;
        }
        k0d_appearance_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for Scene {
        never_reached! {
        fn play_sound(&mut self, player: crate::actors::player::PlayerSlot, sound: i32, pitch: f32, volume: i32);
        }
        k0d_player_effects_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::abilities::AbilitiesWorld for Scene {
        never_reached! {
        fn is_egg(&mut self, marker: crate::actors::framework::markers::MarkerId) -> bool;
        fn egg_owner(&mut self, egg: crate::actors::framework::markers::MarkerId) -> crate::actors::player::PlayerSlot;
        fn init_taxi_pack(&mut self);
        fn free_taxi_pack(&mut self);
        }
        k0d_abilities_world_stubs!("the unit-test world of kit util");
    }

    impl crate::actors::player::states::PlayerStatesWorld for Scene {
        k0d_player_states_world_stubs!("the unit-test world of kit util");
    }

    impl ProgressWorld for Scene {
        k0d_progress_world_stubs!("the K0-D additions");
        fn progress_flag(&mut self, _: GameFlag) -> bool {
            unreachable!("the util test reads no flag")
        }
        fn set_progress_flag(&mut self, flag: GameFlag) {
            self.log.push(format!("set_progress_flag {}", flag.0));
        }
        fn clear_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the util test clears no flag")
        }
    }

    /// A scene of `actors` actors, actor `i` with marker `i`, marker `i`
    /// holding the actor index `i`.
    fn scene(actors: usize) -> Scene {
        let mut scene = Scene::default();
        scene.framework.actors = Actors::from_actors(
            (0..actors)
                .map(|i| Actor {
                    marker: Some(MarkerId(i as u8)),
                    ..Actor::default()
                })
                .collect(),
        );
        for i in 0..actors {
            scene
                .framework
                .markers
                .get_mut(MarkerId(i as u8))
                .set_actor_index(ActorIndex(i));
        }
        scene
    }

    #[test]
    fn the_shake_goes_forwards_in_odd_frames_and_backwards_in_even_ones() {
        let mut point = Vec3::new(1.0, 2.0, 3.0);
        shake_point(&mut point, &FrameCounter::from_frames(5), 10);
        assert_eq!(point, Vec3::new(11.0, 2.0, 13.0));
        shake_point(&mut point, &FrameCounter::from_frames(6), 10);
        assert_eq!(point, Vec3::new(1.0, 2.0, 3.0));
        // Only the lowest bit counts.
        shake_point(&mut point, &FrameCounter::from_frames(0x7FFF_FFFE), 1);
        assert_eq!(point, Vec3::new(0.0, 2.0, 2.0));
    }

    #[test]
    fn the_shake_negates_the_smallest_integer_with_a_wrap() {
        let mut point = Vec3::default();
        shake_point(&mut point, &FrameCounter::from_frames(0), i32::MIN);
        // -(-2^31) wraps to -2^31, and both coordinates get the same sum.
        assert_eq!(point, Vec3::new(-2147483648.0, 0.0, -2147483648.0));
    }

    #[test]
    fn a_random_point_stays_inside_the_rectangle_and_draws_x_then_z() {
        let rect = GroundRect {
            min_x: -30,
            min_z: 100,
            max_x: -20,
            max_z: 105,
        };
        let mut rng = Rng::default();
        rng.primary.seed = 12345;
        let mut twin = Rng::default();
        twin.primary.seed = 12345;
        for _ in 0..200 {
            let [x, z] = rect.random_point(&mut rng);
            assert_eq!(x, twin.next_int_in(-30, -20) as i16);
            assert_eq!(z, twin.next_int_in(100, 105) as i16);
            assert!((-30..=-20).contains(&x) && (100..=105).contains(&z));
        }
    }

    #[test]
    fn a_random_point_stores_the_results_as_halfwords() {
        // A rectangle wider than the halfword range cannot arise from node
        // props, but the stores wrap as the original's `sh` does.
        let rect = GroundRect {
            min_x: i16::MIN,
            min_z: 0,
            max_x: i16::MAX,
            max_z: 0,
        };
        let mut rng = Rng::default();
        rng.primary.seed = 7;
        let mut twin = Rng::default();
        twin.primary.seed = 7;
        let [x, z] = rect.random_point(&mut rng);
        assert_eq!(i32::from(x), twin.next_int_in(-32768, 32767));
        assert_eq!(z, 0);
    }

    /// A node pool whose element `n` holds the position `positions[n - 1]`.
    fn with_nodes(scene: &mut Scene, positions: &[[i16; 3]]) {
        let mut elements = vec![0u8; 0x14];
        for position in positions {
            let mut node = [0u8; 0x14];
            for (k, value) in position.iter().enumerate() {
                node[2 * k..2 * k + 2].copy_from_slice(&value.to_be_bytes());
            }
            elements.extend_from_slice(&node);
        }
        scene.framework.props.nodes = Some(RunPool {
            element_size: 0x14,
            capacity: positions.len() as i16 + 1,
            elements,
        });
    }

    #[test]
    fn the_rectangle_between_two_props_orders_each_coordinate() {
        let mut scene = Scene {
            nodes_found: 2,
            ..Scene::default()
        };
        with_nodes(&mut scene, &[[10, 99, -5], [-20, -99, 7]]);
        let rect = GroundRect::between_props(&mut scene, 0x154);
        assert_eq!(
            rect,
            GroundRect {
                min_x: -20,
                min_z: -5,
                max_x: 10,
                max_z: 7
            }
        );
        assert_eq!(scene.log, ["props [340] 2"]);
        // Equal coordinates.
        with_nodes(&mut scene, &[[3, 0, 4], [3, 0, 4]]);
        let rect = GroundRect::between_props(&mut scene, 1);
        assert_eq!(
            (rect.min_x, rect.max_x, rect.min_z, rect.max_z),
            (3, 3, 4, 4)
        );
    }

    #[test]
    #[should_panic(expected = "found 1")]
    fn the_rectangle_between_props_panics_with_one_prop() {
        let mut scene = Scene {
            nodes_found: 1,
            ..Scene::default()
        };
        with_nodes(&mut scene, &[[1, 2, 3], [4, 5, 6]]);
        GroundRect::between_props(&mut scene, 7);
    }

    #[test]
    fn the_volume_is_refreshed_only_with_a_group_and_a_volume() {
        let mut scene = scene(1);
        scene.volume = 4;
        let actor = ActorIndex(0);
        scene.framework.actors.get_mut(actor).position = Vec3::new(1.0, 2.0, 3.0);
        // No group, a volume field: nothing.
        scene.framework.actors.get_mut(actor).territory.0 = 3 << 4;
        assert!(!refresh_territory_volume(&mut scene, actor));
        // A group, no volume: nothing asked.
        scene.framework.actors.get_mut(actor).territory.0 = 6 << 25;
        assert!(!refresh_territory_volume(&mut scene, actor));
        assert!(scene.log.is_empty());
        // Both: asked with the group and volume less one, trying that volume.
        scene.framework.actors.get_mut(actor).territory.0 = 6 << 25 | 3 << 4 | 1;
        assert!(refresh_territory_volume(&mut scene, actor));
        assert_eq!(scene.log, ["volume (1, 2, 3) 5 2"]);
        let territory = scene.framework.actors.get(actor).territory;
        assert_eq!(territory.0, 6 << 25 | 5 << 4 | 1);
        // No volume holds the point: the word stays.
        scene.volume = -1;
        assert!(!refresh_territory_volume(&mut scene, actor));
        assert_eq!(scene.framework.actors.get(actor).territory, territory);
    }

    #[test]
    fn a_volume_of_63_wraps_to_none_in_the_refresh() {
        let mut scene = scene(1);
        scene.volume = 63;
        scene.framework.actors.get_mut(ActorIndex(0)).territory.0 = 1 << 25 | 1 << 4;
        assert!(refresh_territory_volume(&mut scene, ActorIndex(0)));
        assert_eq!(
            scene.framework.actors.get(ActorIndex(0)).territory.0 >> 4 & 0x3F,
            0
        );
    }

    #[test]
    fn the_activity_radius_is_the_kinds_or_zero() {
        let mut scene = scene(1);
        let actor = ActorIndex(0);
        scene.framework.actors.get_mut(actor).kind = Some(KindRef(1));
        scene.framework.actors.get_mut(actor).activity.0 = 0xFFFF_FFFF;
        reset_activity_radius(&mut scene, actor, false);
        assert_eq!(scene.framework.actors.get(actor).activity.0, 0x1234_FFFF);
        reset_activity_radius(&mut scene, actor, true);
        assert_eq!(scene.framework.actors.get(actor).activity.0, 0x0000_FFFF);
        // "Everywhere" asks no kind.
        assert_eq!(scene.log, ["kind_info"]);
    }

    #[test]
    fn a_marker_that_is_not_a_players_is_never_drilled_by() {
        let mut scene = scene(2);
        scene.attack = DRILL_ATTACK.0;
        scene
            .framework
            .markers
            .get_mut(MarkerId(1))
            .packed
            .set_kind(1);
        assert!(!is_drilled_by(&mut scene, ActorIndex(0), MarkerId(1)));
        assert!(scene.log.is_empty());
    }

    #[test]
    fn the_drill_needs_the_attack_and_the_marker_under_the_player() {
        let mut scene = scene(4);
        // The player's marker (kind 0) holds the player's slot 3 in its index.
        scene
            .framework
            .markers
            .get_mut(MarkerId(3))
            .set_actor_index(ActorIndex(3));
        scene.attack = DRILL_ATTACK.0;
        scene.standing = Some(MarkerId(1));
        assert!(is_drilled_by(&mut scene, ActorIndex(1), MarkerId(3)));
        assert_eq!(scene.log, ["attack_on 3 1", "standing_on 3"]);
        // Standing on another marker, or on nothing.
        scene.standing = Some(MarkerId(2));
        assert!(!is_drilled_by(&mut scene, ActorIndex(1), MarkerId(3)));
        scene.standing = None;
        assert!(!is_drilled_by(&mut scene, ActorIndex(1), MarkerId(3)));
        // Another attack: the stand is not asked.
        scene.attack = DRILL_ATTACK.0 + 1;
        scene.log.clear();
        assert!(!is_drilled_by(&mut scene, ActorIndex(1), MarkerId(3)));
        assert_eq!(scene.log, ["attack_on 3 1"]);
    }

    #[test]
    fn passable_marks_the_markers_actor_and_the_flag_comes_first() {
        let mut scene = scene(3);
        for i in 0..3 {
            scene
                .framework
                .markers
                .get_mut(MarkerId(i))
                .packed
                .set_collidable(true);
        }
        let actor = make_marker_passable(&mut scene, MarkerId(2));
        assert_eq!(actor, ActorIndex(2));
        let collidable: Vec<bool> = (0..3)
            .map(|i| scene.framework.markers.get(MarkerId(i)).packed.collidable())
            .collect();
        assert_eq!(collidable, [true, true, false]);
        let actor = flag_and_make_passable(&mut scene, MarkerId(0), GameFlag(0x2C3));
        assert_eq!(actor, ActorIndex(0));
        assert!(!scene.framework.markers.get(MarkerId(0)).packed.collidable());
        assert_eq!(scene.log, ["set_progress_flag 707"]);
    }

    #[test]
    fn the_distance_test_is_true_without_a_group_and_asks_nothing() {
        // The moved point needs the sine table (ROM content, D-18), which a
        // unit test cannot install; the oracle compares the rest.
        let mut scene = scene(1);
        let actor = ActorIndex(0);
        scene.framework.actors.get_mut(actor).position = Vec3::new(10.0, 5.0, 20.0);
        scene.framework.actors.get_mut(actor).territory.0 = 0x3F0;
        assert!(stays_in_territory_after(&mut scene, actor, 90, 100));
        assert!(scene.log.is_empty());
    }
}
