//! The camera of a view slot: its mode, its queued request and the blocks it
//! owns (`core2/1EE92B0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/controller.md` T1 to T4.
//! [`Camera`] is the controller of a view slot ([`ViewSlot::camera`]); it holds
//! the dynamic camera, the underwater state and the clip planes. The functions
//! (`func_8010FB34` and its neighbours) are ported by the rest of that plan.
//!
//! [`ViewSlot::camera`]: super::views::ViewSlot::camera

use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::clip_planes::ClipPlanes;
use crate::subsystems::camera::dynamic::DynamicCamera;
use bt_core::math::vec3::Vec3;
use bt_render::effects::underwater::UnderwaterView;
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
}
