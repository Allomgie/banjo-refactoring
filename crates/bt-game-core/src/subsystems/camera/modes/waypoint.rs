//! `subsystems::camera::modes::waypoint` (TUs `nc/ba/waypoint.c` and `ch/camwaypoint.c`): up to four waypoints
//! (a point and a plane) that the swim, pivot and string modes route their look point through, and the placed
//! actor that adds one each frame. Component 23 is [`WaypointList`]. Unit `l1/modes_placed` of wave 4d
//! (`l1/modes_placed.md`, C11, C12).
//!
//! Provenance: `ncbawaypoint_entrypoint_0` (the size) is dropped (D-20). The root clears the list after each
//! update when it holds waypoints ([`clear`]); the actor fills it ([`waypoint_update`]). The actor's descriptor
//! `D_80800130_chcamwaypoint` is initialised data of the build: [`waypoint_kind`] sets the actor id and the
//! update and first-update hooks, the framework's standard hooks of the descriptor are the world's \[D\].
//!
//! - **\[G\]** The actor reads the main camera's controller mode through the main player's camera: a world
//!   without one panics "camera waypoint: no main camera" (DEVIATIONS row V14, glitch candidate).

use super::{ModeWorld, dynamic_mut};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::api::main_player::main_player_camera;
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::effects::ambient_kit::{local_float, local_vec3, set_local_float};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::{self, Vec3};

/// The waypoint actor's id (the descriptor's second halfword).
pub const CAMERA_WAYPOINT: ActorId = ActorId(0x1DD);
/// The controller mode in which the actor feeds the list.
const FEEDING_MODE: ControllerMode = ControllerMode(2);
/// The radius of the actor's range per instance number.
const REACH_PER_INSTANCE: u32 = 10;
/// How many waypoints the list holds.
const CAPACITY: usize = 4;
/// The index of the word of the actor's local block that holds the plane's offset.
const OFFSET_WORD: usize = 3;

/// T11. A waypoint (0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waypoint {
    pub point: Vec3,
    pub normal: Vec3,
    /// The plane's offset along the normal.
    pub offset: f32,
    /// +0x1C: the distance to the look point of the last routing (F57's sort key; the add leaves it).
    pub key: f32,
}

/// T12. Component 23 (0x84 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointList {
    /// +0x00 \[O1: the C's `s32`, 0 to 4\].
    pub count: i32,
    pub entries: [Waypoint; CAPACITY],
}

impl WaypointList {
    /// F55. Empties the list.
    pub fn clear(&mut self) {
        self.count = 0;
    }

    /// F56. Adds a waypoint; `false` when four are held (the caller ignores it).
    pub fn add(&mut self, point: &Vec3, normal: &Vec3, offset: f32) -> bool {
        if self.count >= CAPACITY as i32 {
            return false;
        }
        let entry = &mut self.entries[self.count as usize];
        entry.point = *point;
        entry.normal = *normal;
        entry.offset = offset;
        self.count += 1;
        true
    }

    /// F57. Keys every waypoint by its distance to `look`, sorts by key (insertion, stable), then for each in
    /// order whose plane separates `look` and `position` strictly: adds the distance from `look` to its point
    /// and moves `look` there. The added distance.
    pub fn route(&mut self, look: &mut Vec3, position: &Vec3) -> f32 {
        let mut sum = 0.0;
        if self.count != 0 {
            let held = &mut self.entries[..self.count as usize];
            for waypoint in held.iter_mut() {
                waypoint.key = vec3::distance(&waypoint.point, look);
            }
            for next in 1..held.len() {
                let moving = held[next];
                let mut place = next;
                while place > 0 && moving.key < held[place - 1].key {
                    held[place] = held[place - 1];
                    place -= 1;
                }
                held[place] = moving;
            }
            for waypoint in held.iter() {
                let to = vec3::dot(position, &waypoint.normal) - waypoint.offset;
                let from = vec3::dot(look, &waypoint.normal) - waypoint.offset;
                if (from <= 0.0 && to <= 0.0) || (0.0 <= from && 0.0 <= to) {
                    continue;
                }
                sum += vec3::distance(look, &waypoint.point);
                *look = waypoint.point;
            }
        }
        sum
    }
}

/// F55. Empties the camera's list (the root, each frame after the update, when the count is not 0).
#[doc(alias = "ncbawaypoint_entrypoint_1")]
pub fn clear<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera).waypoint.clear();
}

/// F56. Adds a waypoint to the camera's list; `false` when four are held.
#[doc(alias = "ncbawaypoint_entrypoint_2")]
pub fn add<W: ModeWorld>(
    world: &mut W,
    camera: CameraRef,
    point: &Vec3,
    normal: &Vec3,
    offset: f32,
) -> bool {
    dynamic_mut(world, camera)
        .waypoint
        .add(point, normal, offset)
}

/// F57. Routes `look` through the camera's waypoints ([`WaypointList::route`]); the distance added.
#[doc(alias = "ncbawaypoint_entrypoint_3")]
pub fn route<W: ModeWorld>(
    world: &mut W,
    camera: CameraRef,
    look: &mut Vec3,
    position: &Vec3,
) -> f32 {
    dynamic_mut(world, camera).waypoint.route(look, position)
}

/// T13. The waypoint actor's words in its local block (R-4.8, one view): the plane's normal (words 0 to 2,
/// +0x18) and offset (word 3, +0x24).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointPlane {
    pub normal: Vec3,
    pub offset: f32,
}

impl WaypointPlane {
    /// The plane in the actor's words.
    pub fn read(actor: &crate::actors::framework::array::Actor) -> Self {
        Self {
            normal: local_vec3(actor, 0),
            offset: local_float(actor, OFFSET_WORD),
        }
    }

    /// Stores the plane into the actor's words.
    pub fn write(&self, actor: &mut crate::actors::framework::array::Actor) {
        set_local_float(actor, 0, self.normal.x);
        set_local_float(actor, 1, self.normal.y);
        set_local_float(actor, 2, self.normal.z);
        set_local_float(actor, OFFSET_WORD, self.offset);
    }
}

/// F58. The kind: the update F60, the first update F59.
#[doc(alias = "chcamwaypoint_entrypoint_0")]
pub fn waypoint_kind<W: ModeWorld + ActorWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: CAMERA_WAYPOINT,
        update: Some(waypoint_update::<W>),
        first_update: Some(waypoint_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F59. The normal from the actor's rotation (length 1), the offset its position along it.
#[doc(alias = "func_8080000C_chcamwaypoint")]
pub fn waypoint_first_update<W: ModeWorld + ActorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let mut normal = Vec3::ZERO;
    vec3::set_direction_from_angles(&mut normal, &this.rotation, 1.0);
    let offset = vec3::dot(&this.position, &normal);
    WaypointPlane { normal, offset }.write(this);
}

/// F60. With the main camera in controller mode 2: when the main player or else the camera lies within the
/// instance number times 10 of the actor, F56 with the actor's position and plane.
///
/// # Panics
///
/// "camera waypoint: no main camera" without a main camera (the original reads its mode through NULL; row
/// V14).
#[doc(alias = "func_8080005C_chcamwaypoint")]
pub fn waypoint_update<W: ModeWorld + ActorWorld>(world: &mut W, actor: ActorIndex) {
    let camera = main_player_camera(world).expect("camera waypoint: no main camera");
    let mode = world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_deref()
        .expect("camera waypoint: no main camera")
        .mode();
    if mode != FEEDING_MODE {
        return;
    }
    let this = world.actors().get(actor);
    let radius = (this.behaviour.instance_number() * REACH_PER_INSTANCE) as i32 as f32;
    let (position, plane) = (this.position, WaypointPlane::read(this));
    let player_position = world.player_position();
    if !is_point_in_sphere(&position, radius, &player_position) {
        let camera_position = dynamic_mut(world, camera).position();
        if !is_point_in_sphere(&position, radius, &camera_position) {
            return;
        }
    }
    add(world, camera, &position, &plane.normal, plane.offset);
}

#[cfg(test)]
mod tests {
    use super::{Waypoint, WaypointList};
    use bt_core::math::vec3::Vec3;

    fn point(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    /// A list of waypoints at x = `xs` on the x axis, each with the plane x = its own x.
    fn along_x(xs: &[f32]) -> WaypointList {
        let mut list = WaypointList::default();
        for &x in xs {
            assert!(list.add(&point(x, 0.0, 0.0), &point(1.0, 0.0, 0.0), x));
        }
        list
    }

    #[test]
    fn the_fifth_waypoint_is_refused() {
        let mut list = along_x(&[1.0, 2.0, 3.0, 4.0]);
        assert_eq!(list.count, 4);
        assert!(!list.add(&point(9.0, 9.0, 9.0), &point(0.0, 1.0, 0.0), 9.0));
        assert_eq!(list.count, 4);
        assert_eq!(list.entries[3].point, point(4.0, 0.0, 0.0));
        list.clear();
        assert!(list.add(&point(9.0, 9.0, 9.0), &point(0.0, 1.0, 0.0), 9.0));
        assert_eq!(list.entries[0].offset, 9.0);
    }

    #[test]
    fn a_plane_between_look_and_position_routes_the_look_point_through_its_point() {
        let mut list = along_x(&[10.0]);
        let mut look = point(0.0, 0.0, 0.0);
        let sum = list.route(&mut look, &point(20.0, 0.0, 0.0));
        assert_eq!(sum, 10.0);
        assert_eq!(look, point(10.0, 0.0, 0.0));
    }

    #[test]
    fn a_plane_with_both_on_one_side_or_on_the_plane_is_skipped() {
        for (look, position) in [
            (0.0, 5.0),
            (20.0, 30.0),
            (10.0, 20.0),
            (0.0, 10.0),
            (10.0, 10.0),
        ] {
            let mut list = along_x(&[10.0]);
            let mut moved = point(look, 0.0, 0.0);
            assert_eq!(list.route(&mut moved, &point(position, 0.0, 0.0)), 0.0);
            assert_eq!(moved, point(look, 0.0, 0.0));
        }
    }

    #[test]
    fn the_waypoints_are_taken_by_their_distance_to_the_look_point() {
        // Look at x = 0, camera at x = 100; planes at 70, 30 and 50 all separate them. By distance
        // from the look point the order is 30, 50, 70, and each routing moves the look point on.
        let mut list = along_x(&[70.0, 30.0, 50.0]);
        let mut look = point(0.0, 0.0, 0.0);
        let sum = list.route(&mut look, &point(100.0, 0.0, 0.0));
        let keys: Vec<f32> = list.entries[..3].iter().map(|w| w.key).collect();
        assert_eq!(keys, [30.0, 50.0, 70.0]);
        // From 0 to 30: the plane at 30 separates them; then from 30 the plane at 50 (only look has
        // moved: the plane tests the new look point), and so on: 30 + 20 + 20.
        assert_eq!(sum, 70.0);
        assert_eq!(look, point(70.0, 0.0, 0.0));
    }

    #[test]
    fn equal_keys_keep_their_order() {
        let mut list = WaypointList::default();
        for offset in [1.0, 2.0, 3.0] {
            list.add(&point(5.0, 0.0, 0.0), &point(0.0, 1.0, 0.0), offset);
        }
        list.route(&mut point(0.0, 0.0, 0.0), &point(0.0, 0.0, 0.0));
        let offsets: Vec<f32> = list.entries[..3].iter().map(|w| w.offset).collect();
        assert_eq!(offsets, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn routing_an_empty_list_adds_nothing() {
        let mut list = WaypointList::default();
        let mut look = point(1.0, 2.0, 3.0);
        assert_eq!(list.route(&mut look, &point(4.0, 5.0, 6.0)), 0.0);
        assert_eq!(look, point(1.0, 2.0, 3.0));
        let _ = Waypoint::default();
    }
}
