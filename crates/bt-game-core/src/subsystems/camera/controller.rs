//! The camera of a view slot: its mode, its queued request and the blocks it
//! owns (`core2/1EE92B0.c`).
//!
//! The records `g3/controller.md` T1 to T4. [`Camera`] is the controller of a
//! view slot ([`ViewSlot::camera`]); it holds the dynamic camera, the
//! underwater state and the clip planes.
//!
//! Ported here (wave 4b, step K0-camera-b): the controller's accessors
//! ([`Camera::mode`], [`Camera::view`], [`Camera::updating_now`],
//! [`Camera::dynamic`], [`Camera::fixed`], [`Camera::clip_planes_mut`]:
//! `func_8010FAE4` with its copy `func_8010FFA8`, `func_8010FF80`,
//! `func_8010FFD0`, `func_80110014`, `func_8011001C`, `func_80110060`), the
//! broadcast of the world's state ([`Camera::set_runs`], `func_8010FE00`) and
//! the two functions that pass the view's pose through ([`set_camera_pose`],
//! [`camera_pose`]: `func_8010FE14`, `func_8010FFB0`). Step K1a (unit
//! `k1a_camera`) ported [`Camera::is_submerged`] (`func_8010FFD8`) and
//! [`draw_camera_effect`] (`func_8010FAEC`). The rest of that plan's functions are
//! ported by the rest of that plan.
//!
//! Equivalence decisions:
//! - `func_8010FFA8` is a copy of `func_8010FAE4` and is merged with it
//!   (PORTING_GUIDE 6.7): both aliases are on [`Camera::mode`].
//! - `func_8010FE14` and `func_8010FFB0` are K&R functions that read only the
//!   controller's first word (the view); the vectors pass through to the
//!   view's functions, the port hands them over by name. The camera is found
//!   in its slot again at each call (C1).
//! - **\[A\]** A camera reference whose slot holds no camera panics
//!   ("camera without a controller"): the original would read through a NULL
//!   controller; every caller holds the camera it passes.
//!
//! [`ViewSlot::camera`]: super::views::ViewSlot::camera

use crate::actors::framework::world::{GfxWorld, UnderwaterWorld};
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::clip_planes::ClipPlanes;
use crate::subsystems::camera::dynamic::DynamicCamera;
use crate::subsystems::camera::underwater::underwater_submerged;
use crate::subsystems::camera::views::view_is_shown;
use crate::subsystems::camera::{CameraRef, CameraState, ViewWorld};
use crate::world::manager::WorldState;
use bt_core::math::vec3::Vec3;
use bt_render::effects::underwater::UnderwaterView;
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;

/// L1's fixed view (`player_camera.md`, `Camera::fixed`, P4-06: Q-4dL1-39).
/// **Provisional declaration of wave 4b's step K0-D**: the owner is 4d's L1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FixedView {}

/// L1's pod (`pod.md`, `Camera::pod`, P2-44: Q-4dL1-20). **Provisional
/// declaration of wave 4b's step K0-D**: the owner is 4d's L1.
#[derive(Debug, Default)]
pub struct Pod {}

// =================================================================== types

/// T1 \[fixed\]. The controller's mode (`s16` at +0x16) [O2: a newtype, because
/// Terry's `func_80801F44` stores 6, which has no case; 0 is the value before
/// the first `set_mode` and the "not running" value of the update].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControllerMode(pub i16);

impl ControllerMode {
    pub const UNSET: Self = Self(0);
    pub const NONE: Self = Self(1);
    pub const DYNAMIC: Self = Self(2);
    pub const FIXED: Self = Self(3);
    /// Terry's value (no case in the switch; behaves as `NONE`).
    pub const TERRY: Self = Self(6);
    pub const POD: Self = Self(8);
}

/// T2 \[fixed\]. The request byte at +0x20 [O2: an enum; stored only by the
/// two queues and the start, compared only].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RequestCode {
    #[default]
    None = 0,
    /// 0x28: place the camera (`func_8010FDA8`).
    Place = 0x28,
    /// 0x29: turn the camera (`func_8010FDEC`).
    Turn = 0x29,
}

/// T3 \[fixed\]. The queued request (+0x20 to +0x3F) [O3: the code and the
/// two payloads keep their storage; the place's vectors and the turn's yaw
/// do not overlap].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraRequest {
    /// +0x20.
    pub code: RequestCode,
    /// +0x24, +0x30: the place's position and rotation.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x3C: the turn's yaw.
    pub yaw: f32,
}

/// T4 \[fixed\]. The camera of a view slot (`heap_alloc(0x40)` by
/// `func_8010FB34`) [D-20: the box in `ViewSlot::camera`].
#[derive(Debug)]
pub struct Camera {
    /// +0x00: the slot's view.
    pub view: ViewHandle,
    /// +0x04: the dynamic camera [O4: tested by `set_mode`, `free_camera`,
    /// `copy_camera`; created with the camera, so `None` only while it is
    /// created (C4)].
    pub dynamic: Option<Box<DynamicCamera>>,
    /// +0x08: the fixed view while the mode is `FIXED` [O4; L1's
    /// `FixedView`, created by `set_mode` with `FixedView::new` and dropped
    /// on leaving the mode (R-object; P4-06: Q-4dL1-39)].
    pub fixed: Option<Box<FixedView>>,
    /// +0x0C: the underwater state, present when the game flag
    /// `GameFlag::START_UNDERWATER` (P; 0x6B5, P1-08) was set at the
    /// creation [O4; `bt_render`'s struct; the slot as `camera`, P2-20].
    pub underwater: Option<UnderwaterView>,
    /// +0x10: the clip planes (always present) \[D-20: the block is inline\].
    pub clip: ClipPlanes,
    /// +0x14: the pod while the mode is `POD` [R-object, P2-44: L1's `Pod`,
    /// created by `CameraWorld::create_pod`, freed by `free_pod`; `None`
    /// is the original's 0].
    pub pod: Option<Box<Pod>>,
    /// +0x16.
    pub mode: ControllerMode,
    /// +0x18: the world plays \[O1: stored as a comparison's 0/1, only tested\].
    pub runs: bool,
    /// +0x19: an update of the moment runs [O1: `func_8010FFD0` returns the
    /// byte as a number, so it stays an integer; predicate `is_updating_now`].
    pub updating_now: u8,
    /// +0x1C: the player (the slot's index).
    pub player: PlayerSlot,
    /// +0x20 to +0x3F.
    pub request: CameraRequest,
}

// =================================================================== camera: state methods

impl Camera {
    /// F11 \[fixed\]. The mode. `func_8010FFA8` is a copy \[merged\].
    #[doc(alias = "func_8010FAE4")]
    #[doc(alias = "func_8010FFA8")]
    pub fn mode(&self) -> ControllerMode {
        self.mode
    }

    /// F16 \[fixed\]. `runs` = `next` is `WorldState::PLAYING` \[D: the first
    /// argument passes through unread\].
    #[doc(alias = "func_8010FE00")]
    pub fn set_runs(&mut self, next: WorldState) {
        self.runs = next == WorldState::PLAYING;
    }

    /// F17 \[fixed\]. The view.
    #[doc(alias = "func_8010FF80")]
    pub fn view(&self) -> ViewHandle {
        self.view
    }

    /// F19 \[fixed\]. `updating_now` as the byte.
    #[doc(alias = "func_8010FFD0")]
    pub fn updating_now(&self) -> u8 {
        self.updating_now
    }

    /// F19. Whether an update of the moment runs.
    pub fn is_updating_now(&self) -> bool {
        self.updating_now != 0
    }

    /// F20 \[fixed\]. Whether the camera is under water: the underwater state's
    /// flag, `false` without the state.
    #[doc(alias = "func_8010FFD8")]
    pub fn is_submerged(&self) -> bool {
        self.underwater.as_ref().is_some_and(underwater_submerged)
    }

    /// F21 \[fixed\]. The dynamic camera \[O4\].
    #[doc(alias = "func_80110014")]
    pub fn dynamic(&self) -> Option<&DynamicCamera> {
        self.dynamic.as_deref()
    }

    /// F21. The dynamic camera, to change.
    pub fn dynamic_mut(&mut self) -> Option<&mut DynamicCamera> {
        self.dynamic.as_deref_mut()
    }

    /// F22 \[fixed\]. The fixed view \[O4; P4-06\].
    #[doc(alias = "func_8011001C")]
    pub fn fixed(&self) -> Option<&FixedView> {
        self.fixed.as_deref()
    }

    /// F23 \[fixed\]. The clip planes.
    #[doc(alias = "func_80110060")]
    pub fn clip_planes_mut(&mut self) -> &mut ClipPlanes {
        &mut self.clip
    }
}

// =================================================================== camera: the view's pose

/// The camera's view, found in its slot.
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
fn view_of<W: CameraState>(world: &W, camera: CameraRef) -> ViewHandle {
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .view
}

/// F6 \[fixed\]. The underwater tint of a camera's frame: when the camera has the
/// underwater state and the view of its player's slot is the one its pane shows
/// ([`view_is_shown`]), the tint is drawn into `list`.
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as
/// [`view_is_shown`] for a player slot outside 0 to 7.
#[doc(alias = "func_8010FAEC")]
pub fn draw_camera_effect<W: CameraState + GfxWorld + UnderwaterWorld>(
    world: &mut W,
    list: &mut DisplayList,
    camera: CameraRef,
) {
    let controller = world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller");
    let (underwater, player) = (controller.underwater, controller.player);
    if let Some(underwater) = underwater
        && view_is_shown(world, player.0 as usize)
    {
        world.draw_underwater_tint(list, &underwater);
    }
}

/// F24 \[fixed\]. Sets the view's pose (`ViewWorld::set_view_pose`) \[D: K&R,
/// the two vectors pass through\].
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
#[doc(alias = "func_8010FE14")]
pub fn set_camera_pose<W: CameraState + ViewWorld>(
    world: &mut W,
    camera: CameraRef,
    position: &Vec3,
    rotation: &Vec3,
) {
    let view = view_of(world, camera);
    world.set_view_pose(view, position, rotation);
}

/// F25 \[fixed\]. The view's pose \[D: K&R, the out-pointers pass through;
/// O6: returned\].
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
#[doc(alias = "func_8010FFB0")]
pub fn camera_pose<W: CameraState + ViewWorld>(world: &mut W, camera: CameraRef) -> (Vec3, Vec3) {
    let view = view_of(world, camera);
    world.view_pose(view)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_controller_modes_have_the_plans_values() {
        assert_eq!(ControllerMode::UNSET.0, 0);
        assert_eq!(ControllerMode::NONE.0, 1);
        assert_eq!(ControllerMode::DYNAMIC.0, 2);
        assert_eq!(ControllerMode::FIXED.0, 3);
        assert_eq!(ControllerMode::TERRY.0, 6);
        assert_eq!(ControllerMode::POD.0, 8);
    }

    fn camera() -> Camera {
        Camera {
            view: ViewHandle(0x8000_1230),
            dynamic: None,
            fixed: None,
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode: ControllerMode::FIXED,
            runs: false,
            updating_now: 0,
            player: PlayerSlot(0),
            request: CameraRequest::default(),
        }
    }

    #[test]
    fn the_accessors_read_the_cameras_fields() {
        let mut camera = camera();
        assert_eq!(camera.mode(), ControllerMode::FIXED);
        assert_eq!(camera.view(), ViewHandle(0x8000_1230));
        assert!(camera.dynamic().is_none());
        assert!(camera.fixed().is_none());
        camera.fixed = Some(Box::new(FixedView {}));
        assert!(camera.fixed().is_some());
        camera.updating_now = 7;
        assert_eq!(camera.updating_now(), 7);
        assert!(camera.is_updating_now());
        camera.clip_planes_mut().near_override = 3.0;
        assert_eq!(camera.clip.near_override, 3.0);
    }

    #[test]
    fn the_camera_runs_only_while_the_world_plays() {
        let mut camera = camera();
        camera.set_runs(WorldState::PLAYING);
        assert!(camera.runs);
        camera.set_runs(WorldState::HELD);
        assert!(!camera.runs);
        camera.set_runs(WorldState::PLAYING);
        camera.set_runs(WorldState::LOADING);
        assert!(!camera.runs);
    }

    #[test]
    fn the_update_predicate_is_true_for_any_nonzero_byte() {
        let mut camera = camera();
        assert!(!camera.is_updating_now());
        camera.updating_now = 2;
        assert!(camera.is_updating_now());
        camera.updating_now = 1;
        assert!(camera.is_updating_now());
    }
}
