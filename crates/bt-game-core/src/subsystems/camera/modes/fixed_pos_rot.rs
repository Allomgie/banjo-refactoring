//! `subsystems::camera::modes::fixed_pos_rot` (TU `nc/fixposrot.c`, overlay `ncfixposrot`; plan
//! `4d/l1/player_camera.md`, F18 to F31): the view of controller mode 3. A position and a rotation, set from a node, a
//! pose or a look-at and applied each frame; leaving the mode takes the letterbox's bars out again.
//!
//! | Original | Item |
//! |---|---|
//! | `ncfixposrot_entrypoint_0` | [`FixedView::new`] |
//! | `ncfixposrot_entrypoint_1` | dropped (D-20: the drop of `Camera::fixed` frees the block) |
//! | `ncfixposrot_entrypoint_2` to `_5` | [`FixedView::look_at`], [`FixedView::set_roll`], [`FixedView::set_rotation`], [`FixedView::set_position`] |
//! | `ncfixposrot_entrypoint_6` | [`apply_fixed_view`] |
//! | `ncfixposrot_entrypoint_7`, `_8` | [`fixed_view_from_node`], [`fix_camera_at_node`] |
//! | `ncfixposrot_entrypoint_9` | [`release_fixed_camera`] |
//! | `ncfixposrot_entrypoint_10`, `_11` | [`fix_camera`], [`fix_camera_looking_at`] |
//! | `ncfixposrot_entrypoint_12`, `_13` | [`FixedView::position`], [`FixedView::rotation`] |
//! | `ncfixposrot_entrypoint_14` | [`start_fixed_letterbox`] |
//!
//! - **\[D\]** The view is owned by the camera (`Camera::fixed`, Q-4dL1-39): the root's `set_mode` creates it
//!   ([`FixedView::new`]) and drops it, and the leaf functions find it through the camera ([`CameraState`]).
//! - **\[D\]** K&R: `_4` and `_5` copy the vector the caller's second argument holds, `_9` reads the view through the
//!   argument it got; the port passes the vector and the camera.
//! - **\[G\]** A camera without a fixed view is read through NULL by `_6`, `_7`, `_9`, `_10`, `_11`, `_14`: the port
//!   panics with "fixed view: none (`<original>`)" (row V11 of DEVIATIONS, glitch candidate; the facade
//!   `release_main_camera` outside mode 3 reaches it).
//! - One service method per original callee ([`FixedViewServices`]): the root's mode change, the node database, the
//!   pose and the letterbox.

use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::camera::{CameraRef, CameraState};
use bt_core::math::spatial::look_rotation;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The view the letterbox acts on (pane 0's bars).
const LETTERBOX_VIEW: i32 = 0;
/// The letterbox's step: the bars go in and out at once.
const LETTERBOX_STEP: i32 = 0;

/// T2. The fixed view (`heap_alloc(0x1C)`), held by the camera while its mode is 3 (`Camera::fixed`, R-field demand,
/// Q-4dL1-39).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedView {
    /// +0x00.
    pub position: Vec3,
    /// +0x0C: pitch, yaw, roll.
    pub rotation: Vec3,
    /// +0x18 (`s16`): the letterbox was started here \[O1: only 0 and 1 are stored, only tested\].
    pub letterbox: bool,
}

impl FixedView {
    /// F18. Zeroed \[D-20: the block is the box\].
    #[doc(alias = "ncfixposrot_entrypoint_0")]
    pub fn new() -> Self {
        FixedView {
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            letterbox: false,
        }
    }

    /// F19. The rotation of a look from `target` to the position (`look_rotation`, inline in the C: the pitch of the
    /// look negated and wrapped, the yaw, and the roll cleared).
    ///
    /// # Panics
    ///
    /// As [`look_rotation`].
    #[doc(alias = "ncfixposrot_entrypoint_2")]
    pub fn look_at(&mut self, target: &Vec3) {
        look_rotation(&mut self.rotation, target, &self.position);
    }

    /// F20. The roll, normalised. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_3")]
    pub fn set_roll(&mut self, roll: f32) {
        self.rotation.z = normalize_degrees(roll);
    }

    /// F21 \[D: K&R, the source passes through in the second register\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_4")]
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        vec3::copy(&mut self.rotation, rotation);
    }

    /// F22 \[D: as F21\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_5")]
    pub fn set_position(&mut self, position: &Vec3) {
        vec3::copy(&mut self.position, position);
    }

    /// F23. The position \[O6: the C copies it out through a pointer\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_12")]
    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// F24. The rotation \[O6: as F23\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_13")]
    pub fn rotation(&self) -> Vec3 {
        self.rotation
    }
}

/// What the fixed view asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach).
pub trait FixedViewServices: CameraState {
    /// `func_8010F9C0` (`controller::set_mode`). Changes the camera's controller mode; the mode 3 creates the camera's
    /// fixed view, the mode 2 drops it.
    fn set_controller_mode(&mut self, camera: CameraRef, mode: ControllerMode);
    /// `func_800A5800`. Selects a node of the camera database.
    fn select_camera_node(&mut self, node: i32);
    /// `_cadbfunc_entrypoint_0`. The selected node's position; `None` for a kind without one (the C leaves its
    /// out-parameter alone).
    fn selected_node_position(&mut self) -> Option<Vec3>;
    /// `_cadbfunc_entrypoint_2`. The selected node's rotation; `None` for a kind without one.
    fn selected_node_rotation(&mut self) -> Option<Vec3>;
    /// `func_8010FE14` (`controller::set_camera_pose`). Poses the camera's view.
    fn pose_fixed_camera(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// `func_800C52F4` (`Letterbox::start_opening`). Starts the bars of a view going in, `step` pixels a frame.
    fn start_letterbox_opening(&mut self, view: i32, step: i32);
    /// `func_800C53EC` (`Letterbox::start_closing`). Starts the bars of a view going out, `step` pixels a frame.
    fn start_letterbox_closing(&mut self, view: i32, step: i32);
}

/// The camera's fixed view; `site` names the original in the panic of a camera without one.
///
/// # Panics
///
/// "fixed view: none (`site`)" for a camera without a fixed view (row V11: the C reads through NULL).
fn fixed_view_mut<'w, W: CameraState>(
    world: &'w mut W,
    camera: CameraRef,
    site: &'static str,
) -> &'w mut FixedView {
    world
        .cameras_mut()
        .views
        .slots
        .get_mut(usize::from(camera.0))
        .and_then(|slot| slot.camera.as_deref_mut())
        .and_then(|camera| camera.fixed.as_deref_mut())
        .unwrap_or_else(|| panic!("fixed view: none ({site})"))
}

/// F25. The frame's update: the view's pose (`controller::set_camera_pose`).
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_6`).
#[doc(alias = "ncfixposrot_entrypoint_6")]
pub fn apply_fixed_view<W: FixedViewServices>(world: &mut W, camera: CameraRef) {
    let view = *fixed_view_mut(world, camera, "ncfixposrot_entrypoint_6");
    world.pose_fixed_camera(camera, &view.position, &view.rotation);
}

/// F26. Selects `node` and copies its position and rotation (each only if the node's kind has it).
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_7`).
#[doc(alias = "ncfixposrot_entrypoint_7")]
pub fn fixed_view_from_node<W: FixedViewServices>(world: &mut W, camera: CameraRef, node: i32) {
    const SITE: &str = "ncfixposrot_entrypoint_7";
    let _ = fixed_view_mut(world, camera, SITE);
    world.select_camera_node(node);
    if let Some(position) = world.selected_node_position() {
        fixed_view_mut(world, camera, SITE).position = position;
    }
    if let Some(rotation) = world.selected_node_rotation() {
        fixed_view_mut(world, camera, SITE).rotation = rotation;
    }
}

/// F27. Mode 3, then F26.
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_7`, which the C's `_8` reaches).
#[doc(alias = "ncfixposrot_entrypoint_8")]
pub fn fix_camera_at_node<W: FixedViewServices>(world: &mut W, camera: CameraRef, node: i32) {
    world.set_controller_mode(camera, ControllerMode::FIXED);
    fixed_view_from_node(world, camera, node);
}

/// F28. Leaves mode 3: the letterbox's bars out at once if they were put in here, then mode 2 \[D: K&R, the camera
/// passes through\].
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_9`).
#[doc(alias = "ncfixposrot_entrypoint_9")]
pub fn release_fixed_camera<W: FixedViewServices>(world: &mut W, camera: CameraRef) {
    if fixed_view_mut(world, camera, "ncfixposrot_entrypoint_9").letterbox {
        world.start_letterbox_closing(LETTERBOX_VIEW, LETTERBOX_STEP);
        fixed_view_mut(world, camera, "ncfixposrot_entrypoint_9").letterbox = false;
    }
    world.set_controller_mode(camera, ControllerMode::DYNAMIC);
}

/// F29. Mode 3 with a pose. No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_10`).
#[doc(alias = "ncfixposrot_entrypoint_10")]
pub fn fix_camera<W: FixedViewServices>(
    world: &mut W,
    camera: CameraRef,
    position: &Vec3,
    rotation: &Vec3,
) {
    world.set_controller_mode(camera, ControllerMode::FIXED);
    let view = fixed_view_mut(world, camera, "ncfixposrot_entrypoint_10");
    view.set_position(position);
    view.set_rotation(rotation);
}

/// F30. Mode 3 with a position and a look at `target`. No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_11`) and [`FixedView::look_at`].
#[doc(alias = "ncfixposrot_entrypoint_11")]
pub fn fix_camera_looking_at<W: FixedViewServices>(
    world: &mut W,
    camera: CameraRef,
    position: &Vec3,
    target: &Vec3,
) {
    world.set_controller_mode(camera, ControllerMode::FIXED);
    let view = fixed_view_mut(world, camera, "ncfixposrot_entrypoint_11");
    view.set_position(position);
    view.look_at(target);
}

/// F31. The letterbox's bars in at once, remembered for F28. No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As `fixed_view_mut` (`ncfixposrot_entrypoint_14`).
#[doc(alias = "ncfixposrot_entrypoint_14")]
pub fn start_fixed_letterbox<W: FixedViewServices>(world: &mut W, camera: CameraRef) {
    let _ = fixed_view_mut(world, camera, "ncfixposrot_entrypoint_14");
    world.start_letterbox_opening(LETTERBOX_VIEW, LETTERBOX_STEP);
    fixed_view_mut(world, camera, "ncfixposrot_entrypoint_14").letterbox = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::PlayerSlot;
    use crate::subsystems::camera::Cameras;
    use crate::subsystems::camera::clip_planes::ClipPlanes;
    use crate::subsystems::camera::controller::{Camera, CameraRequest};
    use bt_render::gfx::split_screen::ViewHandle;

    #[derive(Default)]
    struct World {
        cameras: Cameras,
        log: Vec<String>,
        position: Option<Vec3>,
        rotation: Option<Vec3>,
    }

    impl CameraState for World {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    impl FixedViewServices for World {
        fn set_controller_mode(&mut self, camera: CameraRef, mode: ControllerMode) {
            self.log.push(format!("mode {} {}", camera.0, mode.0));
        }
        fn select_camera_node(&mut self, node: i32) {
            self.log.push(format!("node {node}"));
        }
        fn selected_node_position(&mut self) -> Option<Vec3> {
            self.position
        }
        fn selected_node_rotation(&mut self) -> Option<Vec3> {
            self.rotation
        }
        fn pose_fixed_camera(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3) {
            self.log
                .push(format!("pose {} {} {}", camera.0, position.x, rotation.y));
        }
        fn start_letterbox_opening(&mut self, view: i32, step: i32) {
            self.log.push(format!("open {view} {step}"));
        }
        fn start_letterbox_closing(&mut self, view: i32, step: i32) {
            self.log.push(format!("close {view} {step}"));
        }
    }

    const CAMERA: CameraRef = CameraRef(1);

    /// A world whose camera 1 holds a fixed view.
    fn world_with(view: Option<FixedView>) -> World {
        let mut world = World::default();
        world.cameras.views.slots[1].camera = Some(Box::new(Camera {
            view: ViewHandle(0),
            dynamic: None,
            fixed: view.map(Box::new),
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode: ControllerMode::FIXED,
            runs: false,
            updating_now: 0,
            player: PlayerSlot(1),
            request: CameraRequest::default(),
        }));
        world
    }

    fn view(world: &mut World) -> FixedView {
        *fixed_view_mut(world, CAMERA, "test")
    }

    fn sample() -> FixedView {
        FixedView {
            position: Vec3::new(1.0, 2.0, 3.0),
            rotation: Vec3::new(4.0, 5.0, 6.0),
            letterbox: false,
        }
    }

    #[test]
    fn the_view_is_zeroed_and_its_setters_and_getters_copy() {
        let mut view = FixedView::new();
        assert_eq!(view, FixedView::default());
        view.set_position(&Vec3::new(1.0, 2.0, 3.0));
        view.set_rotation(&Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(view.position(), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(view.rotation(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(view.position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(view.rotation, Vec3::new(4.0, 5.0, 6.0));
    }

    #[test]
    fn the_roll_is_normalised() {
        let mut view = FixedView::new();
        view.set_roll(450.0);
        assert_eq!(view.rotation, Vec3::new(0.0, 0.0, 90.0));
    }

    #[test]
    fn the_frame_update_poses_the_camera() {
        let mut world = world_with(Some(sample()));
        apply_fixed_view(&mut world, CAMERA);
        assert_eq!(world.log, ["pose 1 1 5"]);
    }

    #[test]
    fn a_node_copies_the_parts_it_has() {
        let mut world = world_with(Some(sample()));
        world.position = Some(Vec3::new(7.0, 8.0, 9.0));
        fixed_view_from_node(&mut world, CAMERA, 12);
        assert_eq!(world.log, ["node 12"]);
        let got = view(&mut world);
        assert_eq!(got.position, Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(got.rotation, Vec3::new(4.0, 5.0, 6.0));

        let mut world = world_with_rotation();
        fixed_view_from_node(&mut world, CAMERA, 3);
        let got = view(&mut world);
        assert_eq!(got.position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(got.rotation, Vec3::new(0.0, 10.0, 0.0));
    }

    fn world_with_rotation() -> World {
        let mut world = world_with(Some(sample()));
        world.rotation = Some(Vec3::new(0.0, 10.0, 0.0));
        world
    }

    #[test]
    fn fixing_at_a_node_sets_the_mode_first() {
        let mut world = world_with(Some(sample()));
        fix_camera_at_node(&mut world, CAMERA, 4);
        assert_eq!(world.log, ["mode 1 3", "node 4"]);
    }

    #[test]
    fn leaving_closes_the_letterbox_only_when_it_was_opened_here() {
        let mut world = world_with(Some(sample()));
        release_fixed_camera(&mut world, CAMERA);
        assert_eq!(world.log, ["mode 1 2"]);

        let mut world = world_with(Some(FixedView {
            letterbox: true,
            ..sample()
        }));
        release_fixed_camera(&mut world, CAMERA);
        assert_eq!(world.log, ["close 0 0", "mode 1 2"]);
        assert!(!view(&mut world).letterbox);
    }

    #[test]
    fn opening_the_letterbox_is_remembered() {
        let mut world = world_with(Some(sample()));
        start_fixed_letterbox(&mut world, CAMERA);
        assert_eq!(world.log, ["open 0 0"]);
        assert!(view(&mut world).letterbox);
    }

    #[test]
    fn fixing_with_a_pose_sets_the_mode_and_copies() {
        let mut world = world_with(Some(FixedView::new()));
        fix_camera(
            &mut world,
            CAMERA,
            &Vec3::new(1.0, 2.0, 3.0),
            &Vec3::new(4.0, 5.0, 6.0),
        );
        assert_eq!(world.log, ["mode 1 3"]);
        let got = view(&mut world);
        assert_eq!(got.position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(got.rotation, Vec3::new(4.0, 5.0, 6.0));
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_6)")]
    fn a_camera_without_a_view_panics_in_the_update() {
        apply_fixed_view(&mut world_with(None), CAMERA);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_7)")]
    fn a_camera_without_a_view_panics_at_a_node() {
        fixed_view_from_node(&mut world_with(None), CAMERA, 1);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_9)")]
    fn a_camera_without_a_view_panics_on_release() {
        release_fixed_camera(&mut world_with(None), CAMERA);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_10)")]
    fn a_camera_without_a_view_panics_in_fix_camera() {
        fix_camera(&mut world_with(None), CAMERA, &Vec3::ZERO, &Vec3::ZERO);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_11)")]
    fn a_camera_without_a_view_panics_in_fix_camera_looking_at() {
        fix_camera_looking_at(&mut world_with(None), CAMERA, &Vec3::ZERO, &Vec3::ZERO);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (ncfixposrot_entrypoint_14)")]
    fn a_camera_without_a_view_panics_in_the_letterbox() {
        start_fixed_letterbox(&mut world_with(None), CAMERA);
    }

    #[test]
    #[should_panic(expected = "fixed view: none (test)")]
    fn a_missing_camera_panics_too() {
        view(&mut World::default());
    }
}
