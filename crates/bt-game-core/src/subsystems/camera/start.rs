//! `subsystems::camera::start` (TU `nc/start.c`, overlay `ncstart`; plan `4d/l1/player_camera.md`, F32 and F33): the
//! camera's start placement of an entrance, from the start prop of the map.
//!
//! | Original | Item |
//! |---|---|
//! | `ncstart_entrypoint_0` | [`find_camera_start`] (with the helper [`start_prop_id`]) |
//!
//! - **\[D\]** The C writes the placement through two out-pointers, which the root hands it as the addresses of its
//!   two globals (`D_80137320`, `D_80137330`; exception D7 of the plan); the port writes
//!   [`Cameras::start_position`](super::Cameras::start_position) and
//!   [`Cameras::start_rotation`](super::Cameras::start_rotation) itself, and only when a start prop is found.

use super::CameraState;
use crate::actors::framework::props::NodePropRef;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The start prop's id of an entrance outside the ranges below (and of entrance 0).
const DEFAULT_PROP_ID: i32 = 0x29;
/// The entrances in a special sequence that have a start prop of their own: 1 to 8.
const SEQUENCE_ENTRANCES: i32 = 9;
/// The first of their prop ids, minus one.
const SEQUENCE_ID_BASE: i32 = 0xAD;
/// The entrances outside a special sequence that have a start prop of their own: 1 to 40.
const ENTRANCES: i32 = 0x29;
/// The first of their prop ids, minus one.
const ID_BASE: i32 = 0x29;
/// The yaw the start rotation is turned by from the prop's.
const YAW_OFFSET: f32 = 180.0;

/// What the start asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach).
pub trait StartServices: CameraState {
    /// `func_800A9C98`. Whether a special sequence is running.
    fn in_special_sequence(&mut self) -> bool;
    /// `_gccubesearch_entrypoint_14` (second argument 0). The first prop with the id, anywhere in the map.
    fn first_prop_with_id(&mut self, id: i32) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. Where a prop stands (the C writes it through an out-pointer).
    fn start_prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// `_gspropctrl_entrypoint_12`. A prop's yaw, the high part of its parameter word (0 to 511; the C declares no
    /// return type and converts the integer).
    fn start_prop_yaw(&mut self, prop: NodePropRef) -> i32;
}

/// F32 (helper). The start prop's id of an entrance: in a special sequence entrances 1 to 8 have their own, else
/// entrances 1 to 40; any other the default \[O5: `entrance` is any `i32`, from the map's warp data\].
pub fn start_prop_id(entrance: i32, special_sequence: bool) -> i32 {
    if special_sequence {
        if entrance > 0 && entrance < SEQUENCE_ENTRANCES {
            return entrance + SEQUENCE_ID_BASE;
        }
    } else if entrance > 0 && entrance < ENTRANCES {
        return entrance + ID_BASE;
    }
    DEFAULT_PROP_ID
}

/// F33. Finds the start prop of `entrance` (anywhere in the map) and writes `Cameras::start_position` (the prop's
/// position) and `start_rotation` (pitch 0, the prop's yaw minus 180 normalised, roll 0); `false` and no write without
/// one.
///
/// # Panics
///
/// As [`normalize_degrees`].
#[doc(alias = "ncstart_entrypoint_0")]
pub fn find_camera_start<W: StartServices>(world: &mut W, entrance: i32) -> bool {
    let special = world.in_special_sequence();
    let id = start_prop_id(entrance, special);
    let Some(prop) = world.first_prop_with_id(id) else {
        return false;
    };
    let position = world.start_prop_position(prop);
    let yaw = normalize_degrees(world.start_prop_yaw(prop) as f32 - YAW_OFFSET);
    let cameras = world.cameras_mut();
    cameras.start_position = position;
    vec3::set(&mut cameras.start_rotation, 0.0, yaw, 0.0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::camera::Cameras;

    struct World {
        cameras: Cameras,
        special: bool,
        found: Option<NodePropRef>,
        asked: Vec<i32>,
        yaw: i32,
    }

    impl CameraState for World {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    impl StartServices for World {
        fn in_special_sequence(&mut self) -> bool {
            self.special
        }
        fn first_prop_with_id(&mut self, id: i32) -> Option<NodePropRef> {
            self.asked.push(id);
            self.found
        }
        fn start_prop_position(&mut self, _: NodePropRef) -> Vec3 {
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn start_prop_yaw(&mut self, _: NodePropRef) -> i32 {
            self.yaw
        }
    }

    fn world(special: bool, found: bool, yaw: i32) -> World {
        World {
            cameras: Cameras::default(),
            special,
            found: found.then_some(NodePropRef(1)),
            asked: Vec::new(),
            yaw,
        }
    }

    #[test]
    fn the_ids_follow_the_ranges_of_the_two_modes() {
        assert_eq!(start_prop_id(0, false), 0x29);
        assert_eq!(start_prop_id(1, false), 0x2A);
        assert_eq!(start_prop_id(40, false), 0x51);
        assert_eq!(start_prop_id(41, false), 0x29);
        assert_eq!(start_prop_id(-1, false), 0x29);
        assert_eq!(start_prop_id(0, true), 0x29);
        assert_eq!(start_prop_id(1, true), 0xAE);
        assert_eq!(start_prop_id(8, true), 0xB5);
        assert_eq!(start_prop_id(9, true), 0x29);
        assert_eq!(start_prop_id(-3, true), 0x29);
    }

    #[test]
    fn a_missing_prop_writes_nothing() {
        let mut world = world(false, false, 90);
        world.cameras.start_position = Vec3::new(9.0, 9.0, 9.0);
        assert!(!find_camera_start(&mut world, 3));
        assert_eq!(world.asked, [0x2C]);
        assert_eq!(world.cameras.start_position, Vec3::new(9.0, 9.0, 9.0));
    }

    #[test]
    fn a_found_prop_sets_the_position_and_the_turned_yaw() {
        let mut world = world(true, true, 270);
        assert!(find_camera_start(&mut world, 2));
        assert_eq!(world.asked, [0xAF]);
        assert_eq!(world.cameras.start_position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(world.cameras.start_rotation, Vec3::new(0.0, 90.0, 0.0));
    }
}
