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
//! Step 4b-rest (unit `rest_camera_controller`) ported the near overrides
//! ([`Camera::set_near_override`], [`Camera::set_near_once`]: `func_8010FD38`,
//! `func_8010FD60`), the two queued requests ([`Camera::queue_place`],
//! [`Camera::queue_turn`]: `func_8010FDA8`, `func_8010FDEC`), the planes' read
//! ([`Camera::near_and_far`], `func_8010FF88`), the pod test ([`has_pod`],
//! `func_80110024`) and the copy for the two-player duo ([`copy_camera`],
//! `func_801100E4`); `func_8010FFA8` is the merged copy of [`Camera::mode`].
//!
//! Step K1b-b (unit `k1b_camera_b`) ported [`set_mode`], [`create_camera`],
//! [`free_camera`], [`update_camera`], [`update_camera_now`] (`func_8010FD08` and
//! `func_8010FD88`), [`start_camera`] and [`update_clip_planes`]
//! (`func_8010F9C0`, `func_8010FB34`, `func_8010FBD4`, `func_8010FC38`, `func_8010FE34`,
//! `func_80110164`). The fixed view is L1's provisional record, made with its default;
//! the player a mode change gives or takes the control of is the dynamic camera's own
//! (`func_80110B68` reads it from the dynamic camera).
//!
//! Equivalence decisions:
//! - `func_8010FFA8` is a copy of `func_8010FAE4` and is merged with it
//!   (PORTING_GUIDE 6.7): both aliases are on [`Camera::mode`].
//! - `func_8010FE14` and `func_8010FFB0` are K&R functions that read only the
//!   controller's first word (the view); the vectors pass through to the
//!   view's functions, the port hands them over by name. The camera is found
//!   in its slot again at each call (C1).
//! - `func_80110024` asks the pod's leaf (`_ncpod_entrypoint_2`) for the pod of a
//!   handle and answers what it answers, nothing for the handle 0. The leaf is
//!   4d's L1 and the pod is `Camera::pod` here (P2-44), so [`has_pod`] answers
//!   whether the camera has a pod; the oracle's stub for the leaf answers 1.
//! - `func_801100E4` passes the destination's and the source's controller to the
//!   view's copy and, when the destination has a dynamic camera, the source's
//!   pose (`func_8010FFB0`) and the components. It does nothing when both
//!   controllers are the same ([`copy_camera`] with equal `CameraRef`s).
//! - **\[A\]** A camera reference whose slot holds no camera panics
//!   ("camera without a controller"): the original would read through a NULL
//!   controller; every caller holds the camera it passes.
//!
//! [`ViewSlot::camera`]: super::views::ViewSlot::camera

use crate::actors::framework::world::{
    ActorWorld, EngineWorld, GfxWorld, ModelWorld, OcclusionWorld, PlayerWorld, ScreenEffectWorld,
    UnderwaterWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::clip_planes::{ClipPlanes, update_planes};
use crate::subsystems::camera::dynamic::{
    DynamicCamera, copy_components, create_dynamic_camera, dynamic_of, free_dynamic_camera,
    place_behind, reset_from_camera, reset_from_player, set_player_control_of,
    update_dynamic_camera,
};
use crate::subsystems::camera::shakes::apply_shakes;
use crate::subsystems::camera::underwater::{
    create_underwater, underwater_submerged, update_underwater,
};
use crate::subsystems::camera::views::view_is_shown;
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{ManagerWorld, WorldState};
use crate::world::scene::SceneWorld;
use crate::world::spatial::{GeometryWorld, GridWorld};
use bt_core::math::vec3::{self, Vec3};
use bt_render::effects::underwater::UnderwaterView;
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;

/// L1's fixed view (`player_camera.md`, `Camera::fixed`, P4-06: Q-4dL1-39): declared by L1's unit `player_camera` in
/// [`crate::subsystems::camera::modes::fixed_pos_rot`].
pub use crate::subsystems::camera::modes::fixed_pos_rot::FixedView;

/// L1's pod (`pod.md`, `Camera::pod`, P2-44: Q-4dL1-20): declared by L1's step K-pod in
/// [`crate::subsystems::camera::pod`].
pub use crate::subsystems::camera::pod::Pod;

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

    /// F12 \[fixed\]. The clip planes' lasting near override
    /// ([`ClipPlanes::set_near_override`]).
    #[doc(alias = "func_8010FD38")]
    pub fn set_near_override(&mut self, near: f32) {
        self.clip.set_near_override(near);
    }

    /// F13 \[fixed\]. The clip planes' near override for one frame
    /// ([`ClipPlanes::set_near_once`]).
    #[doc(alias = "func_8010FD60")]
    pub fn set_near_once(&mut self, near: f32) {
        self.clip.set_near_once(near);
    }

    /// F14 \[fixed\]. Queues a placement: the code [`RequestCode::Place`] and the
    /// two vectors.
    #[doc(alias = "func_8010FDA8")]
    pub fn queue_place(&mut self, position: &Vec3, rotation: &Vec3) {
        self.request.code = RequestCode::Place;
        vec3::copy(&mut self.request.position, position);
        vec3::copy(&mut self.request.rotation, rotation);
    }

    /// F15 \[fixed\]. Queues a turn: the code [`RequestCode::Turn`] and the yaw.
    #[doc(alias = "func_8010FDEC")]
    pub fn queue_turn(&mut self, yaw: f32) {
        self.request.code = RequestCode::Turn;
        self.request.yaw = yaw;
    }

    /// F18 \[fixed\]. The clip planes' near and far plane \[D: K&R, the two
    /// out-pointers pass through; O6: returned\].
    #[doc(alias = "func_8010FF88")]
    pub fn near_and_far(&self) -> (f32, f32) {
        self.clip.near_and_far()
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

// =================================================================== camera: the mode and the life of a camera

/// F1 \[fixed\]. Changes the controller's mode: nothing when it is the current
/// one. The old mode is left (the fixed view is dropped; the pod is freed
/// ([`CameraWorld::free_pod`]) and the field cleared; the dynamic camera, if any,
/// gives back the player's control), the mode is stored, and the new one is
/// entered (a new fixed view; the dynamic camera takes the player's control, or is
/// created when there is none ([`create_dynamic_camera`]); a new pod
/// ([`CameraWorld::create_pod`])). The modes 0, 1 and 6 have no case either way.
/// The fixed view is L1's provisional record here, made with its default.
/// \[O5: `mode` is any `i16`; callers pass literals 1, 2, 3, 6, 8; Q-4b3-6.\]
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as
/// [`create_dynamic_camera`].
#[doc(alias = "func_8010F9C0")]
pub fn set_mode<W>(world: &mut W, camera: CameraRef, mode: ControllerMode)
where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld,
{
    let controller = controller_mut(world, camera);
    let old = controller.mode;
    if mode == old {
        return;
    }
    match old {
        ControllerMode::FIXED => controller.fixed = None,
        ControllerMode::POD => {
            world.free_pod(camera);
            controller_mut(world, camera).pod = None;
        }
        ControllerMode::DYNAMIC => {
            if let Some(dynamic) = &controller.dynamic {
                // The dynamic camera's own player (`func_80110B68` reads it).
                let player = dynamic.player;
                set_player_control_of(world, player, false);
            }
        }
        _ => {}
    }
    let controller = controller_mut(world, camera);
    controller.mode = mode;
    match mode {
        ControllerMode::FIXED => controller.fixed = Some(Box::new(FixedView::default())),
        ControllerMode::DYNAMIC => {
            if let Some(dynamic) = &controller.dynamic {
                let player = dynamic.player;
                set_player_control_of(world, player, true);
            } else {
                let player = controller.player;
                create_dynamic_camera(world, camera, player);
            }
        }
        ControllerMode::POD => {
            let player = controller.player;
            let pod = world.create_pod(player);
            controller_mut(world, camera).pod = Some(pod);
        }
        _ => {}
    }
}

/// F2 \[fixed\]. Creates the camera of a view slot for `player` and `view`: the
/// clip planes ([`ClipPlanes::new`]); the underwater state when the game flag
/// `GameFlag::START_UNDERWATER` is set ([`create_underwater`]); the dynamic camera
/// ([`create_dynamic_camera`]); no fixed view, no pod, the mode `UNSET`, then
/// [`set_mode`] with `NONE`. \[C4: the box is stored in the slot before the
/// underwater state and the dynamic camera are made; the original stores the
/// pointer last, and nothing reads it between, checked against the leaves'
/// entry points.\]
///
/// # Panics
///
/// As [`set_mode`] and [`create_underwater`].
#[doc(alias = "func_8010FB34")]
pub fn create_camera<W>(world: &mut W, camera: CameraRef, view: ViewHandle, player: PlayerSlot)
where
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + ProgressWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld,
{
    world.cameras_mut().views.slots[usize::from(camera.0)].camera = Some(Box::new(Camera {
        view,
        dynamic: None,
        fixed: None,
        underwater: None,
        clip: ClipPlanes::new(),
        pod: None,
        mode: ControllerMode::UNSET,
        runs: false,
        updating_now: 0,
        player,
        request: CameraRequest::default(),
    }));
    if world.progress_flag(GameFlag::START_UNDERWATER) {
        let underwater = create_underwater(world, camera);
        controller_mut(world, camera).underwater = Some(underwater);
    }
    create_dynamic_camera(world, camera, player);
    set_mode(world, camera, ControllerMode::NONE);
}

/// F3 \[fixed\]. Frees the camera of a slot: [`set_mode`] with `NONE` (the mode's
/// exit), the dynamic camera's free ([`free_dynamic_camera`], when it has one),
/// the underwater state, the clip planes and the box (the slot holds no camera
/// afterwards).
///
/// # Panics
///
/// As [`set_mode`] and [`free_dynamic_camera`].
#[doc(alias = "func_8010FBD4")]
pub fn free_camera<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld,
{
    set_mode(world, camera, ControllerMode::NONE);
    if controller_mut(world, camera).dynamic.is_some() {
        free_dynamic_camera(world, camera);
    }
    world.cameras_mut().views.slots[usize::from(camera.0)].camera = None;
}

/// F4 \[fixed\]. A frame of the camera. The mode's update runs only when the
/// world plays (`runs`) or an update of the moment does (`updating_now`): the
/// dynamic mode's ([`update_dynamic_camera`]), the fixed view's
/// ([`CameraWorld::apply_fixed_view`]) or the pod's
/// ([`CameraWorld::update_pod`]); the other modes have none. Then, always, the
/// view's pose goes through the shakes ([`apply_shakes`]: the position only) and
/// back into the view, and the underwater state, if any, updates
/// ([`update_underwater`]).
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as the
/// updates it calls.
#[doc(alias = "func_8010FC38")]
pub fn update_camera<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + MovementWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + UnderwaterWorld,
{
    let controller = controller_mut(world, camera);
    let mode = if !controller.runs && controller.updating_now == 0 {
        ControllerMode::UNSET
    } else {
        controller.mode
    };
    match mode {
        ControllerMode::DYNAMIC => update_dynamic_camera(world, camera),
        ControllerMode::FIXED => world.apply_fixed_view(camera),
        ControllerMode::POD => world.update_pod(camera),
        _ => {}
    }
    let view = view_of(world, camera);
    let (mut position, rotation) = world.view_pose(view);
    apply_shakes(&world.cameras().shakes, &mut position, &rotation);
    world.set_view_pose(view, &position, &rotation);
    if controller_mut(world, camera).underwater.is_some() {
        update_underwater(world, camera);
    }
}

/// F5 \[fixed\]. [`update_camera`] with `updating_now` set around it (the byte is
/// 1 during the update and 0 after it). `func_8010FD88` is the same call \[D: K&R,
/// the camera passes through; merged, PORTING_GUIDE 6.7\].
///
/// # Panics
///
/// As [`update_camera`]; the byte stays 1 then (the original does not come
/// back either).
#[doc(alias = "func_8010FD08")]
#[doc(alias = "func_8010FD88")]
pub fn update_camera_now<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + MovementWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + UnderwaterWorld,
{
    controller_mut(world, camera).updating_now = 1;
    update_camera(world, camera);
    controller_mut(world, camera).updating_now = 0;
}

/// F7 \[fixed\]. Applies the queued request, or the start placement of the
/// entrance, and updates the camera at once. A request (the code is cleared
/// whatever happens) in the dynamic mode places the camera (`Place`: the queued
/// pose into the view, then the dynamic camera re-seated from it) or turns it
/// (`Turn`: [`place_behind`] at the queued yaw), then [`update_camera_now`]; a
/// request in another mode falls through to the start. The start asks the leaf
/// ([`CameraWorld::find_camera_start`], which writes `Cameras::start_position` and
/// `start_rotation`): with none, the dynamic mode re-seats the dynamic camera
/// behind the player ([`reset_from_player`]) and updates now; with one, the dynamic
/// mode first takes the rotation from the target's focus to the start position
/// (the leaf's rotation is replaced), the view gets the position and rotation and
/// is rebuilt, and the dynamic mode re-seats the dynamic camera from the view and
/// updates now. \[D: the turn's yaw is handed on as the word it is stored as; the
/// same register.\]
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as the
/// functions it calls.
#[doc(alias = "func_8010FE34")]
pub fn start_camera<W>(world: &mut W, camera: CameraRef, entrance: i32)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + MovementWorld
        + LifecycleWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + UnderwaterWorld,
{
    let controller = controller_mut(world, camera);
    let request = controller.request;
    if request.code != RequestCode::None {
        controller.request.code = RequestCode::None;
        if controller.mode == ControllerMode::DYNAMIC {
            match request.code {
                RequestCode::Place => {
                    set_camera_pose(world, camera, &request.position, &request.rotation);
                    reset_from_camera(world, camera);
                }
                RequestCode::Turn => place_behind(world, camera, request.yaw),
                RequestCode::None => {}
            }
            update_camera_now(world, camera);
            return;
        }
    }
    let dynamic_mode = controller_mut(world, camera).mode == ControllerMode::DYNAMIC;
    if !world.find_camera_start(entrance) {
        if dynamic_mode {
            reset_from_player(world, camera);
        }
        update_camera_now(world, camera);
        return;
    }
    if dynamic_mode {
        let start = world.cameras().start_position;
        let rotation = dynamic_of(world, camera).rotation_from_focus_to(&start);
        world.cameras_mut().start_rotation = rotation;
    }
    let view = view_of(world, camera);
    let (position, rotation) = {
        let cameras = world.cameras();
        (cameras.start_position, cameras.start_rotation)
    };
    world.set_view_position(view, &position);
    world.set_view_rotation(view, &rotation);
    world.rebuild_view(view);
    if dynamic_mode {
        reset_from_camera(world, camera);
        update_camera_now(world, camera);
    }
}

/// F8 \[fixed\]. The clip planes of a frame ([`update_planes`]), then the view's
/// clip range from them (`near_and_far`).
///
/// # Panics
///
/// As [`update_planes`].
#[doc(alias = "func_80110164")]
pub fn update_clip_planes<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + ViewWorld
        + SceneWorld
        + CollisionWorld
        + PlayerWorld
        + PartyWorld
        + GridWorld
        + ActorWorld
        + ModelWorld
        + ScreenEffectWorld,
{
    update_planes(world, camera);
    let (near, far) = controller_mut(world, camera).clip.near_and_far();
    let view = view_of(world, camera);
    world.set_view_clip_range(view, near, far);
}

/// F10 \[fixed; P2-44, Q-4dL1-20\]. Whether the camera has a pod. The original
/// asks the pod's leaf (`_ncpod_entrypoint_2`) for the pod of the controller's
/// handle (nothing for the handle 0), which is dropped here (D-20): the pod is
/// [`Camera::pod`]. \[D: the second parameter is overwritten before it is
/// read; not a parameter.\]
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
#[doc(alias = "func_80110024")]
pub fn has_pod<W: CameraState>(world: &W, camera: CameraRef) -> bool {
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .pod
        .is_some()
}

/// F9 \[fixed\]. Copies a camera into another (the 2-player duo): the view
/// ([`ViewWorld::copy_view`]) and, when the target has a dynamic camera, the
/// source's pose ([`camera_pose`]) and the components ([`copy_components`]).
/// Nothing when both are the same camera. The plan's bounds name no
/// [`CameraWorld`] and [`OcclusionWorld`]: [`copy_components`] needs them.
///
/// # Panics
///
/// "camera without a controller" when a slot holds no camera, and as
/// [`copy_components`] (the source has no dynamic camera).
#[doc(alias = "func_801100E4")]
pub fn copy_camera<W>(world: &mut W, to: CameraRef, from: CameraRef)
where
    W: CameraState + CameraWorld + OcclusionWorld + ViewWorld,
{
    if to == from {
        return;
    }
    let (to_view, from_view) = (view_of(world, to), view_of(world, from));
    world.copy_view(to_view, from_view);
    if controller_mut(world, to).dynamic.is_some() {
        let (position, rotation) = camera_pose(world, from);
        let dynamic = controller_mut(world, to)
            .dynamic_mut()
            .expect("the target's dynamic camera");
        dynamic.set_position(&position);
        dynamic.set_rotation(&rotation);
        copy_components(world, to, from);
    }
}

// =================================================================== camera: the view's pose

/// The camera's view, found in its slot.
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
pub(super) fn view_of<W: CameraState>(world: &W, camera: CameraRef) -> ViewHandle {
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .view
}

/// The camera of a slot, to change.
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera.
fn controller_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut Camera {
    world.cameras_mut().views.slots[usize::from(camera.0)]
        .camera
        .as_deref_mut()
        .expect("camera without a controller")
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
    use crate::subsystems::camera::Cameras;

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
        camera.fixed = Some(Box::new(FixedView::default()));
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
    #[test]
    fn the_near_overrides_reach_the_clip_planes() {
        let mut camera = camera();
        camera.clip.override_once = true;
        camera.set_near_override(12.5);
        assert_eq!(camera.clip.near_override, 12.5);
        assert!(!camera.clip.override_once);
        camera.set_near_once(3.0);
        assert_eq!(camera.clip.near_override, 3.0);
        assert!(camera.clip.override_once);
    }

    #[test]
    fn the_queues_store_the_code_and_their_payload_only() {
        let mut camera = camera();
        let position = Vec3::new(1.0, 2.0, 3.0);
        let rotation = Vec3::new(4.0, 5.0, 6.0);
        camera.request.yaw = 9.0;
        camera.queue_place(&position, &rotation);
        assert_eq!(camera.request.code, RequestCode::Place);
        assert_eq!(camera.request.position, position);
        assert_eq!(camera.request.rotation, rotation);
        assert_eq!(camera.request.yaw, 9.0);
        camera.queue_turn(-45.0);
        assert_eq!(camera.request.code, RequestCode::Turn);
        assert_eq!(camera.request.yaw, -45.0);
        assert_eq!(camera.request.position, position);
        assert_eq!(camera.request.rotation, rotation);
    }

    #[test]
    fn the_planes_are_read_as_near_then_far() {
        let mut camera = camera();
        camera.clip.near = 5.0;
        camera.clip.far = 7000.0;
        assert_eq!(camera.near_and_far(), (5.0, 7000.0));
    }

    /// A world that holds only the cameras.
    struct Holder(Cameras);

    impl CameraState for Holder {
        fn cameras(&self) -> &Cameras {
            &self.0
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.0
        }
    }

    #[test]
    fn a_camera_has_a_pod_while_it_holds_one() {
        let mut holder = Holder(Cameras::default());
        holder.0.views.slots[2].camera = Some(Box::new(camera()));
        assert!(!has_pod(&holder, CameraRef(2)));
        holder.0.views.slots[2].camera.as_mut().unwrap().pod = Some(Box::new(Pod::default()));
        assert!(has_pod(&holder, CameraRef(2)));
    }

    #[test]
    #[should_panic(expected = "camera without a controller")]
    fn the_pod_test_of_a_slot_without_a_camera_panics() {
        has_pod(&Holder(Cameras::default()), CameraRef(0));
    }
}
