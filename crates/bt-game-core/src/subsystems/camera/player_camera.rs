//! `subsystems::camera::player_camera` (TU `pl/camera.c`, overlay `plcamera`; plan `4d/l1/player_camera.md`, F1 to F17):
//! the camera calls of a player. Each finds the player's camera (`func_800F5EF8`), usually its dynamic camera
//! (`func_80110014`), and calls the root's function on it: re-seat or place behind the player, the dynamic camera's
//! mode, active byte, position and rotation, the push out of a shape ([`deflect`](super::deflect)), the target
//! mode's point, a look at a point from a nearby probe prop, and the queued placement and turn.
//!
//! | Original | Item |
//! |---|---|
//! | `plcamera_entrypoint_0`, `_8` | [`reset_player_camera`], [`place_player_camera_behind`] |
//! | `plcamera_entrypoint_1` | [`check_first_person_interrupt`] |
//! | `plcamera_entrypoint_2` to `_5` | [`set_player_dynamic_mode`], [`set_player_dynamic_active`], [`set_player_dynamic_position`], [`set_player_dynamic_rotation`] |
//! | `plcamera_entrypoint_6`, `_7` | [`deflect_player_camera`], [`deflect_player_camera_from_sphere`] |
//! | `plcamera_entrypoint_9`, `_10` | [`set_player_camera_target`], [`player_dynamic_mode`] |
//! | `func_80800300_plcamera`, `plcamera_entrypoint_11` | [`nearby_probe_prop`], [`look_from_player_at`] |
//! | `plcamera_entrypoint_12`, `_13`, `_14` | [`queue_camera_placement`], [`queue_player_camera_turn`], [`player_camera_pose`] |
//!
//! - **\[D\]** One service method per original callee ([`PlayerCameraServices`]): the root's functions that the leaf
//!   calls (`func_801106A8`, `func_80110720`, `func_801108A0`, ...) stay behind the world, so the oracle compares each
//!   call. A dynamic camera is named by the [`CameraRef`] of the camera that holds it. The plan's stand-in bounds
//!   (`PlayerWorld::camera_of`, `LeafState`, ...) are not on main; the narrow traits take their place (R-leaf, rule 12).
//! - **\[D\]** The K&R functions `_0`, `_8`, `_9`, `_10`, `_12` to `_14` hand their argument on in the register they
//!   got it in; the port passes the player, and the results (`_9`, `_10`) are returned.
//! - **\[G\]** A player without a camera (or a camera without its dynamic camera) is read through NULL by every entry
//!   except `_1`, `_6` and `_7`: the port panics with the entry's own message (row V10 of DEVIATIONS, glitch
//!   candidate; every player gets a camera at its creation, so no path reaches it as the game plays).
//! - **\[D\]** The probe prop's ids (`D_80800510_plcamera`, ROM content) are the world's
//!   ([`PlayerCameraServices::probe_ids`]).

use super::CameraRef;
use super::deflect::{DeflectServices, push_out_of_cylinder, push_out_of_sphere};
use super::dynamic::DynamicMode;
use crate::actors::framework::props::NodePropRef;
use crate::actors::player::PlayerSlot;
use crate::world::manager::MapOptions;
use bt_core::math::spatial::look_rotation;
use bt_core::math::vec3::{self, Vec3};

/// The speed the deflect pushes of a player's camera are given.
const DEFLECT_SPEED: f32 = 1000.0;
/// The distance squared within which a probe prop counts as near (2000 squared).
const PROBE_REACH_SQUARED: f32 = 4_000_000.0;
/// The map option the first-person camera is applied for (bit 3).
const FIRST_PERSON_MAP_OPTION: MapOptions = MapOptions(8);
/// How much larger the pitch of the look-at's rotation is than the look from the prop to the point.
const LOOK_PITCH_BIAS: f32 = 10.0;

/// T1. ROM content (R-1.10): the prop ids the look-at's probe searches for (`D_80800510_plcamera`; the C's list ends
/// at -1, the port's list ends before it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraProbeIds(pub Vec<i32>);

/// What the player's camera calls ask of the rest of the game, one method per original callee that the oracle replaces
/// by a stub (R-reach).
pub trait PlayerCameraServices {
    /// `func_800F5EF8`. The camera of a player's view slot; `None` for a slot without one.
    fn camera_of_player(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_80110014`. The dynamic camera a camera holds (named by the camera's own reference); `None` without one.
    fn dynamic_camera_of_camera(&mut self, camera: CameraRef) -> Option<CameraRef>;
    /// `func_801108A0` (`dynamic::reset_from_camera`). Re-seats the dynamic camera from its camera's view.
    fn reset_dynamic_from_camera(&mut self, dynamic: CameraRef);
    /// `func_80110928` (`dynamic::reset_from_player`). Places the dynamic camera behind its player.
    fn reset_dynamic_from_player(&mut self, dynamic: CameraRef);
    /// `func_8010FD88` (`controller::update_camera_now`). Updates the camera at once.
    fn update_camera_now(&mut self, camera: CameraRef);
    /// `func_801106A8` (`dynamic::switch_mode`).
    fn switch_dynamic_mode(&mut self, dynamic: CameraRef, mode: DynamicMode);
    /// `func_80110720` (`DynamicCamera::set_active`).
    fn set_dynamic_active(&mut self, dynamic: CameraRef, active: u8);
    /// `func_80110770` (`DynamicCamera::set_position`).
    fn set_dynamic_position(&mut self, dynamic: CameraRef, position: &Vec3);
    /// `func_80110790` (`DynamicCamera::set_rotation`).
    fn set_dynamic_rotation(&mut self, dynamic: CameraRef, rotation: &Vec3);
    /// `func_801106A0` (`DynamicCamera::mode`).
    fn dynamic_mode(&mut self, dynamic: CameraRef) -> DynamicMode;
    /// `func_801107F0` (`DynamicCamera::position`; the C writes it through an out-pointer).
    fn dynamic_position(&mut self, dynamic: CameraRef) -> Vec3;
    /// `func_80110848` (`DynamicCamera::pose`; two out-pointers): the position and the rotation.
    fn dynamic_pose(&mut self, dynamic: CameraRef) -> (Vec3, Vec3);
    /// `func_801110EC` (`dynamic::set_target_words`). `false` outside the target mode.
    fn set_dynamic_target_words(&mut self, dynamic: CameraRef, point: &Vec3, blend: f32) -> bool;
    /// `func_8010FE14` (`controller::set_camera_pose`).
    fn pose_camera(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// `func_8010FDA8` (`Camera::queue_place`).
    fn queue_place(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// `func_8010FDEC` (`Camera::queue_turn`).
    fn queue_turn(&mut self, camera: CameraRef, yaw: f32);
    /// `func_800F5A00`. Where the player is (the C writes it through an out-pointer).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `D_80800510_plcamera`. The prop ids of the probe search (ROM content).
    fn probe_ids(&mut self) -> CameraProbeIds;
    /// `_gccubesearch_entrypoint_6`. The nearest prop with one of the ids around `origin`; `None` without one.
    fn nearest_probe_prop(&mut self, ids: &[i32], origin: &Vec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. Where a prop stands (the C writes it through an out-pointer).
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// `func_800F53E4`. Whether the player's slot holds a player (the C answers its record).
    fn player_slot_in_use(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A3404`. The player's flag word: whether the first person was entered by an interrupt (as the byte).
    fn first_person_by_interrupt(&mut self, player: PlayerSlot) -> u8;
    /// `func_800F693C`. Whether the player's state is of the first-person class.
    fn in_first_person_class(&mut self, player: PlayerSlot) -> bool;
    /// `func_800EA068`. Whether the current map's record has the options.
    fn map_has_options(&mut self, options: MapOptions) -> bool;
    /// `_bsfirstp_entrypoint_2`. Places the player's first-person camera from the state.
    fn apply_first_person_camera(&mut self, player: PlayerSlot);
}

/// The world of the player's camera calls: the services, and the services of the deflect pushes they make.
pub trait PlayerCameraWorld: PlayerCameraServices + DeflectServices {}
impl<W: PlayerCameraServices + DeflectServices> PlayerCameraWorld for W {}

/// F1 (helper). The player's camera.
///
/// # Panics
///
/// "player camera: no camera (`site`)" for a player without one (row V10: the C reads through NULL).
fn camera_of_player<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    site: &'static str,
) -> CameraRef {
    world
        .camera_of_player(player)
        .unwrap_or_else(|| panic!("player camera: no camera ({site})"))
}

/// F1 (helper). The dynamic camera of a camera.
///
/// # Panics
///
/// "player camera: no dynamic camera (`site`)" for a camera without one (row V10: the C hands NULL on).
fn dynamic_of_camera<W: PlayerCameraServices>(
    world: &mut W,
    camera: CameraRef,
    site: &'static str,
) -> CameraRef {
    world
        .dynamic_camera_of_camera(camera)
        .unwrap_or_else(|| panic!("player camera: no dynamic camera ({site})"))
}

/// F1 (helper). The player's dynamic camera: its camera's, then that camera's.
fn dynamic_of_player<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    site: &'static str,
) -> CameraRef {
    let camera = camera_of_player(world, player, site);
    dynamic_of_camera(world, camera, site)
}

/// F2. Re-seats the player's dynamic camera from its view (`dynamic::reset_from_camera`), then updates the camera at
/// once \[D: K&R, the player passes through\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_0`).
#[doc(alias = "plcamera_entrypoint_0")]
pub fn reset_player_camera<W: PlayerCameraServices>(world: &mut W, player: PlayerSlot) {
    const SITE: &str = "plcamera_entrypoint_0";
    let camera = camera_of_player(world, player, SITE);
    let dynamic = dynamic_of_camera(world, camera, SITE);
    world.reset_dynamic_from_camera(dynamic);
    world.update_camera_now(camera);
}

/// F3. Whether the player is in first person by an interrupt; with the first-person class and the map's option 8 the
/// first-person camera is applied first (4c-6). `false` for a slot without a player. The interrupt is asked a second
/// time when the first branch fails \[O7: kept; a 4c call each\].
#[doc(alias = "plcamera_entrypoint_1")]
pub fn check_first_person_interrupt<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if !world.player_slot_in_use(player) {
        return false;
    }
    if world.first_person_by_interrupt(player) != 0
        && world.in_first_person_class(player)
        && world.map_has_options(FIRST_PERSON_MAP_OPTION)
    {
        world.apply_first_person_camera(player);
        return true;
    }
    world.first_person_by_interrupt(player) != 0
}

/// F4. The dynamic camera's mode (`dynamic::switch_mode`).
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_2`).
#[doc(alias = "plcamera_entrypoint_2")]
pub fn set_player_dynamic_mode<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    mode: DynamicMode,
) {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_2");
    world.switch_dynamic_mode(dynamic, mode);
}

/// F5. The dynamic camera's active byte \[the word is stored as a byte, the root's\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_3`).
#[doc(alias = "plcamera_entrypoint_3")]
pub fn set_player_dynamic_active<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    active: u8,
) {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_3");
    world.set_dynamic_active(dynamic, active);
}

/// F6. The dynamic camera's position.
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_4`).
#[doc(alias = "plcamera_entrypoint_4")]
pub fn set_player_dynamic_position<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
) {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_4");
    world.set_dynamic_position(dynamic, position);
}

/// F7. The dynamic camera's rotation.
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_5`).
#[doc(alias = "plcamera_entrypoint_5")]
pub fn set_player_dynamic_rotation<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    rotation: &Vec3,
) {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_5");
    world.set_dynamic_rotation(dynamic, rotation);
}

/// F8. Pushes the dynamic camera out of a cylinder (`top`, `bottom` above the centre), speed 1000; nothing without a
/// camera or a dynamic camera.
#[doc(alias = "plcamera_entrypoint_6")]
pub fn deflect_player_camera<W: PlayerCameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
) {
    if let Some(camera) = world.camera_of_player(player)
        && let Some(dynamic) = world.dynamic_camera_of_camera(camera)
    {
        push_out_of_cylinder(world, dynamic, centre, top, bottom, radius, DEFLECT_SPEED);
    }
}

/// F9. Pushes the dynamic camera out of a sphere (`height` above the centre), speed 1000; nothing without a camera or
/// a dynamic camera.
#[doc(alias = "plcamera_entrypoint_7")]
pub fn deflect_player_camera_from_sphere<W: PlayerCameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    height: f32,
    radius: f32,
) {
    if let Some(camera) = world.camera_of_player(player)
        && let Some(dynamic) = world.dynamic_camera_of_camera(camera)
    {
        push_out_of_sphere(world, dynamic, centre, height, radius, DEFLECT_SPEED);
    }
}

/// F10. Places the dynamic camera behind the player (`dynamic::reset_from_player`), then updates the camera at once
/// \[D: K&R, the player passes through\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_8`).
#[doc(alias = "plcamera_entrypoint_8")]
pub fn place_player_camera_behind<W: PlayerCameraServices>(world: &mut W, player: PlayerSlot) {
    const SITE: &str = "plcamera_entrypoint_8";
    let camera = camera_of_player(world, player, SITE);
    let dynamic = dynamic_of_camera(world, camera, SITE);
    world.reset_dynamic_from_player(dynamic);
    world.update_camera_now(camera);
}

/// F11. The target mode's point and blend (`dynamic::set_target_words`); `false` outside mode 20 \[D: the result passes
/// through\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_9`).
#[doc(alias = "plcamera_entrypoint_9")]
pub fn set_player_camera_target<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    target: &Vec3,
    blend: f32,
) -> bool {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_9");
    world.set_dynamic_target_words(dynamic, target, blend)
}

/// F12. The dynamic camera's mode \[D: K&R, the player passes through; the result passes through\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_10`).
#[doc(alias = "plcamera_entrypoint_10")]
pub fn player_dynamic_mode<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
) -> DynamicMode {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_10");
    world.dynamic_mode(dynamic)
}

/// F13. The position of the nearest probe prop around `origin` when it lies within 2000 of it \[O6: the C writes the
/// position through its second argument also when the prop is too far, and returns the test\].
#[doc(alias = "func_80800300_plcamera")]
pub fn nearby_probe_prop<W: PlayerCameraServices>(
    world: &mut W,
    ids: &CameraProbeIds,
    origin: &Vec3,
) -> Option<Vec3> {
    let prop = world.nearest_probe_prop(&ids.0, origin)?;
    let position = world.prop_position(prop);
    (vec3::distance_squared(origin, &position) < PROBE_REACH_SQUARED).then_some(position)
}

/// F14. Clears the active byte; when `point` lies on the camera's side of the player and a probe prop is near the
/// player, sets the camera's pose: the prop's position, and `look_rotation` from `point` to it with the pitch 10
/// larger (I2: the player's position, the camera's, the two offsets, the dot, then the active byte cleared whatever
/// follows; then the dot `> 0` strictly and the probe, only when the dot passes).
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_11`).
#[doc(alias = "plcamera_entrypoint_11")]
pub fn look_from_player_at<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    point: &Vec3,
) {
    const SITE: &str = "plcamera_entrypoint_11";
    let camera = camera_of_player(world, player, SITE);
    let dynamic = dynamic_of_camera(world, camera, SITE);
    let player_position = world.player_position(player);
    let camera_position = world.dynamic_position(dynamic);
    let mut camera_offset = Vec3::ZERO;
    vec3::subtract(&mut camera_offset, &camera_position, &player_position);
    let mut point_offset = Vec3::ZERO;
    vec3::subtract(&mut point_offset, point, &player_position);
    let dot = vec3::dot(&camera_offset, &point_offset);
    world.set_dynamic_active(dynamic, 0);
    if dot > 0.0 {
        let ids = world.probe_ids();
        if let Some(prop) = nearby_probe_prop(world, &ids, &player_position) {
            let mut rotation = Vec3::ZERO;
            look_rotation(&mut rotation, point, &prop);
            rotation.x += LOOK_PITCH_BIAS;
            world.pose_camera(camera, &prop, &rotation);
        }
    }
}

/// F15. Queues a placement of the player's camera \[D: K&R, the player passes through\].
///
/// # Panics
///
/// As `camera_of_player` (`plcamera_entrypoint_12`).
#[doc(alias = "plcamera_entrypoint_12")]
pub fn queue_camera_placement<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    rotation: &Vec3,
) {
    let camera = camera_of_player(world, player, "plcamera_entrypoint_12");
    world.queue_place(camera, position, rotation);
}

/// F16. Queues a turn of the player's camera.
///
/// # Panics
///
/// As `camera_of_player` (`plcamera_entrypoint_13`).
#[doc(alias = "plcamera_entrypoint_13")]
pub fn queue_player_camera_turn<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
    yaw: f32,
) {
    let camera = camera_of_player(world, player, "plcamera_entrypoint_13");
    world.queue_turn(camera, yaw);
}

/// F17. The dynamic camera's position and rotation \[O6: out-pointers\].
///
/// # Panics
///
/// As `camera_of_player` and `dynamic_of_camera` (`plcamera_entrypoint_14`).
#[doc(alias = "plcamera_entrypoint_14")]
pub fn player_camera_pose<W: PlayerCameraServices>(
    world: &mut W,
    player: PlayerSlot,
) -> (Vec3, Vec3) {
    let dynamic = dynamic_of_player(world, player, "plcamera_entrypoint_14");
    world.dynamic_pose(dynamic)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world that logs every service call; the answers are fields.
    struct World {
        log: Vec<String>,
        camera: Option<CameraRef>,
        dynamic: Option<CameraRef>,
        in_use: bool,
        by_interrupt: Vec<u8>,
        first_person_class: bool,
        map_option: bool,
        player_at: Vec3,
        camera_at: Vec3,
        prop: Option<Vec3>,
        next_position: Vec3,
        delta: f32,
    }

    impl World {
        fn new() -> Self {
            World {
                log: Vec::new(),
                camera: Some(CameraRef(2)),
                dynamic: Some(CameraRef(2)),
                in_use: true,
                by_interrupt: vec![1, 1],
                first_person_class: true,
                map_option: true,
                player_at: Vec3::ZERO,
                camera_at: Vec3::new(10.0, 0.0, 0.0),
                prop: None,
                next_position: Vec3::new(0.0, 0.0, 50.0),
                delta: 0.5,
            }
        }

        fn note(&mut self, text: impl Into<String>) {
            self.log.push(text.into());
        }
    }

    impl PlayerCameraServices for World {
        fn camera_of_player(&mut self, player: PlayerSlot) -> Option<CameraRef> {
            self.note(format!("camera {}", player.0));
            self.camera
        }
        fn dynamic_camera_of_camera(&mut self, camera: CameraRef) -> Option<CameraRef> {
            self.note(format!("dynamic {}", camera.0));
            self.dynamic
        }
        fn reset_dynamic_from_camera(&mut self, dynamic: CameraRef) {
            self.note(format!("reset view {}", dynamic.0));
        }
        fn reset_dynamic_from_player(&mut self, dynamic: CameraRef) {
            self.note(format!("reset player {}", dynamic.0));
        }
        fn update_camera_now(&mut self, camera: CameraRef) {
            self.note(format!("update {}", camera.0));
        }
        fn switch_dynamic_mode(&mut self, dynamic: CameraRef, mode: DynamicMode) {
            self.note(format!("mode {} {}", dynamic.0, mode.0));
        }
        fn set_dynamic_active(&mut self, dynamic: CameraRef, active: u8) {
            self.note(format!("active {} {active}", dynamic.0));
        }
        fn set_dynamic_position(&mut self, dynamic: CameraRef, position: &Vec3) {
            self.note(format!("position {} {}", dynamic.0, position.x));
        }
        fn set_dynamic_rotation(&mut self, dynamic: CameraRef, rotation: &Vec3) {
            self.note(format!("rotation {} {}", dynamic.0, rotation.y));
        }
        fn dynamic_mode(&mut self, dynamic: CameraRef) -> DynamicMode {
            self.note(format!("get mode {}", dynamic.0));
            DynamicMode(20)
        }
        fn dynamic_position(&mut self, _: CameraRef) -> Vec3 {
            self.note("get position");
            self.camera_at
        }
        fn dynamic_pose(&mut self, _: CameraRef) -> (Vec3, Vec3) {
            self.note("get pose");
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0))
        }
        fn set_dynamic_target_words(&mut self, _: CameraRef, point: &Vec3, blend: f32) -> bool {
            self.note(format!("target {} {blend}", point.x));
            true
        }
        fn pose_camera(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3) {
            self.note(format!(
                "pose {} {} {} {}",
                camera.0, position.x, rotation.x, rotation.y
            ));
        }
        fn queue_place(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3) {
            self.note(format!("place {} {} {}", camera.0, position.x, rotation.x));
        }
        fn queue_turn(&mut self, camera: CameraRef, yaw: f32) {
            self.note(format!("turn {} {yaw}", camera.0));
        }
        fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
            self.note("player position");
            self.player_at
        }
        fn probe_ids(&mut self) -> CameraProbeIds {
            CameraProbeIds(vec![7, 8])
        }
        fn nearest_probe_prop(&mut self, ids: &[i32], origin: &Vec3) -> Option<NodePropRef> {
            self.note(format!("search {ids:?} {}", origin.x));
            self.prop.map(|_| NodePropRef(3))
        }
        fn prop_position(&mut self, prop: NodePropRef) -> Vec3 {
            self.note(format!("prop {}", prop.0));
            self.prop.expect("a prop")
        }
        fn player_slot_in_use(&mut self, _: PlayerSlot) -> bool {
            self.note("in use");
            self.in_use
        }
        fn first_person_by_interrupt(&mut self, _: PlayerSlot) -> u8 {
            self.note("interrupt");
            self.by_interrupt.remove(0)
        }
        fn in_first_person_class(&mut self, _: PlayerSlot) -> bool {
            self.note("class");
            self.first_person_class
        }
        fn map_has_options(&mut self, options: MapOptions) -> bool {
            self.note(format!("map {}", options.0));
            self.map_option
        }
        fn apply_first_person_camera(&mut self, _: PlayerSlot) {
            self.note("apply first person");
        }
    }

    impl DeflectServices for World {
        fn next_position(&mut self, camera: CameraRef) -> Vec3 {
            self.note(format!("next position {}", camera.0));
            self.next_position
        }
        fn set_velocity_towards(&mut self, camera: CameraRef, target: &Vec3) {
            self.note(format!("velocity {} {} {}", camera.0, target.x, target.z));
        }
        fn frame_delta(&mut self) -> f32 {
            self.delta
        }
        fn next_unit(&mut self) -> f32 {
            0.25
        }
    }

    const PLAYER: PlayerSlot = PlayerSlot(1);

    #[test]
    fn the_re_seat_and_the_placement_update_the_camera_after_the_root_call() {
        let mut world = World::new();
        reset_player_camera(&mut world, PLAYER);
        place_player_camera_behind(&mut world, PLAYER);
        assert_eq!(
            world.log,
            [
                "camera 1",
                "dynamic 2",
                "reset view 2",
                "update 2",
                "camera 1",
                "dynamic 2",
                "reset player 2",
                "update 2"
            ]
        );
    }

    #[test]
    fn the_setters_and_getters_hand_the_dynamic_camera_on() {
        let mut world = World::new();
        set_player_dynamic_mode(&mut world, PLAYER, DynamicMode(5));
        set_player_dynamic_active(&mut world, PLAYER, 9);
        set_player_dynamic_position(&mut world, PLAYER, &Vec3::new(7.0, 0.0, 0.0));
        set_player_dynamic_rotation(&mut world, PLAYER, &Vec3::new(0.0, 8.0, 0.0));
        assert_eq!(player_dynamic_mode(&mut world, PLAYER), DynamicMode(20));
        assert!(set_player_camera_target(
            &mut world,
            PLAYER,
            &Vec3::new(3.0, 0.0, 0.0),
            0.25
        ));
        assert_eq!(player_camera_pose(&mut world, PLAYER).1.z, 6.0);
        let calls: Vec<&str> = world
            .log
            .iter()
            .map(String::as_str)
            .filter(|line| !line.starts_with("camera") && !line.starts_with("dynamic"))
            .collect();
        assert_eq!(
            calls,
            [
                "mode 2 5",
                "active 2 9",
                "position 2 7",
                "rotation 2 8",
                "get mode 2",
                "target 3 0.25",
                "get pose"
            ]
        );
    }

    #[test]
    fn the_queued_requests_go_to_the_camera_and_not_to_the_dynamic_camera() {
        let mut world = World::new();
        queue_camera_placement(
            &mut world,
            PLAYER,
            &Vec3::new(1.0, 0.0, 0.0),
            &Vec3::new(2.0, 0.0, 0.0),
        );
        queue_player_camera_turn(&mut world, PLAYER, 90.0);
        assert_eq!(
            world.log,
            ["camera 1", "place 2 1 2", "camera 1", "turn 2 90"]
        );
    }

    #[test]
    #[should_panic(expected = "player camera: no camera (plcamera_entrypoint_2)")]
    fn a_player_without_a_camera_panics_with_the_entry() {
        let mut world = World::new();
        world.camera = None;
        set_player_dynamic_mode(&mut world, PLAYER, DynamicMode(1));
    }

    #[test]
    #[should_panic(expected = "player camera: no camera (plcamera_entrypoint_12)")]
    fn the_queue_names_its_own_entry() {
        let mut world = World::new();
        world.camera = None;
        queue_camera_placement(&mut world, PLAYER, &Vec3::ZERO, &Vec3::ZERO);
    }

    #[test]
    #[should_panic(expected = "player camera: no dynamic camera (plcamera_entrypoint_10)")]
    fn a_camera_without_a_dynamic_camera_panics_with_the_entry() {
        let mut world = World::new();
        world.dynamic = None;
        player_dynamic_mode(&mut world, PLAYER);
    }

    #[test]
    fn the_first_person_check_follows_the_original_s_branches() {
        let mut world = World::new();
        world.in_use = false;
        assert!(!check_first_person_interrupt(&mut world, PLAYER));
        assert_eq!(world.log, ["in use"]);

        let mut world = World::new();
        assert!(check_first_person_interrupt(&mut world, PLAYER));
        assert_eq!(
            world.log,
            [
                "in use",
                "interrupt",
                "class",
                "map 8",
                "apply first person"
            ]
        );

        // The class fails: the interrupt is asked a second time and answers.
        let mut world = World::new();
        world.first_person_class = false;
        assert!(check_first_person_interrupt(&mut world, PLAYER));
        assert_eq!(world.log, ["in use", "interrupt", "class", "interrupt"]);

        // The map option fails, the second answer is 0.
        let mut world = World::new();
        world.map_option = false;
        world.by_interrupt = vec![1, 0];
        assert!(!check_first_person_interrupt(&mut world, PLAYER));
        assert_eq!(
            world.log,
            ["in use", "interrupt", "class", "map 8", "interrupt"]
        );

        // The first answer 0 stops the chain.
        let mut world = World::new();
        world.by_interrupt = vec![0, 0];
        assert!(!check_first_person_interrupt(&mut world, PLAYER));
        assert_eq!(world.log, ["in use", "interrupt", "interrupt"]);
    }

    #[test]
    fn the_deflect_calls_do_nothing_without_a_camera_or_a_dynamic_camera() {
        let mut world = World::new();
        world.camera = None;
        deflect_player_camera(&mut world, PLAYER, &Vec3::ZERO, 10.0, 0.0, 10.0);
        assert_eq!(world.log, ["camera 1"]);

        let mut world = World::new();
        world.dynamic = None;
        deflect_player_camera_from_sphere(&mut world, PLAYER, &Vec3::ZERO, 0.0, 10.0);
        assert_eq!(world.log, ["camera 1", "dynamic 2"]);
    }

    #[test]
    fn the_deflect_calls_push_with_the_speed_1000() {
        // The cylinder: the camera 50 from the axis, the reach 10 + 80: the push is min(0.5 * 1000, 90 - 50) = 40.
        let mut world = World::new();
        deflect_player_camera(&mut world, PLAYER, &Vec3::ZERO, 100.0, -100.0, 10.0);
        assert_eq!(world.log.last().unwrap(), "velocity 2 0 90");
        // The sphere: the same distance, the same push.
        let mut world = World::new();
        deflect_player_camera_from_sphere(&mut world, PLAYER, &Vec3::ZERO, 0.0, 10.0);
        assert_eq!(world.log.last().unwrap(), "velocity 2 0 90");
    }

    #[test]
    fn the_probe_prop_counts_only_within_2000() {
        let ids = CameraProbeIds(vec![4]);
        let mut world = World::new();
        world.prop = Some(Vec3::new(2000.0, 0.0, 0.0));
        assert_eq!(nearby_probe_prop(&mut world, &ids, &Vec3::ZERO), None);
        assert_eq!(world.log, ["search [4] 0", "prop 3"]);
        world.prop = Some(Vec3::new(1999.0, 0.0, 0.0));
        assert_eq!(
            nearby_probe_prop(&mut world, &ids, &Vec3::ZERO),
            Some(Vec3::new(1999.0, 0.0, 0.0))
        );
        // Without a prop the position is not asked.
        let mut world = World::new();
        assert_eq!(nearby_probe_prop(&mut world, &ids, &Vec3::ZERO), None);
        assert_eq!(world.log, ["search [4] 0"]);
    }

    #[test]
    fn the_look_clears_the_active_byte_and_poses_only_for_a_point_on_the_cameras_side() {
        // The camera at +x of the player, the point at +x: the dot is positive.
        let mut world = World::new();
        world.prop = Some(Vec3::new(5.0, 0.0, 100.0));
        look_from_player_at(&mut world, PLAYER, &Vec3::new(5.0, 0.0, 0.0));
        let mut rotation = Vec3::ZERO;
        look_rotation(
            &mut rotation,
            &Vec3::new(5.0, 0.0, 0.0),
            &Vec3::new(5.0, 0.0, 100.0),
        );
        assert_eq!(
            world.log,
            [
                "camera 1".to_string(),
                "dynamic 2".into(),
                "player position".into(),
                "get position".into(),
                "active 2 0".into(),
                "search [7, 8] 0".into(),
                "prop 3".into(),
                format!("pose 2 5 {} {}", rotation.x + 10.0, rotation.y),
            ]
        );
        // The point on the other side: the active byte is cleared, nothing else.
        let mut world = World::new();
        look_from_player_at(&mut world, PLAYER, &Vec3::new(-5.0, 0.0, 0.0));
        assert_eq!(world.log.last().unwrap(), "active 2 0");
        // A dot of 0 does not count either.
        let mut world = World::new();
        look_from_player_at(&mut world, PLAYER, &Vec3::new(0.0, 0.0, 5.0));
        assert_eq!(world.log.last().unwrap(), "active 2 0");
        // No prop near: no pose.
        let mut world = World::new();
        look_from_player_at(&mut world, PLAYER, &Vec3::new(5.0, 0.0, 0.0));
        assert_eq!(world.log.last().unwrap(), "search [7, 8] 0");
    }

    #[test]
    fn a_dot_just_above_zero_counts() {
        // Camera offset (0.1, 0, 0), point offset (0.05, 0, 0): the dot is 0.005.
        let mut world = World::new();
        world.camera_at = Vec3::new(0.1, 0.0, 0.0);
        world.prop = Some(Vec3::new(0.05, 0.0, 100.0));
        look_from_player_at(&mut world, PLAYER, &Vec3::new(0.05, 0.0, 0.0));
        assert!(world.log.last().unwrap().starts_with("pose 2 "));
    }
}
