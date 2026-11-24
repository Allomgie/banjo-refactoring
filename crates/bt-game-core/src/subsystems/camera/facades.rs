//! The main player's camera facades: the functions of the camera that act on
//! the main player's camera (`core2/1E7E9A0.c`, `core2/1E7EAB0.c`,
//! `core2/1E7EC10.c`, `core2/1E7EDB0.c`; plan `g3/views.md` F25 to F32).
//!
//! Ported here (wave 4b, step `rest_camera_views_a`): `func_800A50B0`
//! ([`set_main_camera_mode`]), `func_800A50DC` ([`main_camera_mode`]),
//! `func_800A5144` ([`update_main_camera_now`]), `func_800A5490`
//! ([`main_camera_submerged`]), `func_800A51C0` ([`reset_main_camera`]),
//! `func_800A51E8` to `func_800A52E0` ([`set_main_dynamic_mode`] and its five
//! neighbours), `func_800A54C0` ([`set_main_fixed_camera_place`]),
//! `func_800A54F8` ([`fix_main_camera`]) and `func_800A5524`
//! ([`release_main_camera`]). `func_800A5104` and `func_800A5124` of the same
//! TU are the broadcasts of the view slots
//! ([`world_state_changed`](super::views::world_state_changed),
//! [`start_cameras`](super::views::start_cameras)); `func_800A516C`,
//! `func_800A5320` and `func_800A5430` belong to other modules
//! (`bt_core::math::spatial`, `bt_render::camera`).
//!
//! Every function here is a one-line forward to the camera of the current
//! player: either to the controller's functions of this module (`set_mode`,
//! `update_camera_now`, `Camera::mode`, `Camera::is_submerged`), called
//! directly, or to a leaf (the `pl/camera` and `nc/fixposrot` overlays), which
//! the root reaches through [`CameraWorld`] (R-leaf).
//!
//! Equivalence decisions:
//! - The original's `func_8008FFE8` answers the controller of the main
//!   player's camera, or NULL; the facades ask [`PlayerWorld::main_player_camera`]
//!   (declared by this step, D-4b-5) and find the camera in its slot again at
//!   each call (C1). **\[G\]** A facade that reads through the controller
//!   (`func_8010F9C0`, `func_8010FAE4`, `func_8010FD88`, `func_8010FFD8`,
//!   `func_8011001C`), or hands it to a leaf that does (`func_800A5524`: the
//!   fixed camera's entry point 9), reads through NULL when the main player
//!   has no camera; the port panics ("main player without a camera",
//!   DEVIATIONS row V2, glitch candidate). [`fix_main_camera`] hands the answer
//!   to the leaf as it is (`_ncfixposrot_entrypoint_8` takes a camera or none),
//!   so it does not panic.
//! - **\[D\]** `func_800A50DC` is declared `void` in the decomp, but its callee's
//!   result stays in `$v0`; [`main_camera_mode`] returns it.
//! - **\[D\]** `func_800A5298` and `func_800A52E0` are declared with `s32`
//!   words (and one `f32`) for the volume they pass on; they hand their words
//!   on in the registers they got them in, and the leaves read them as the
//!   floats of L9's volumes (plan P2-47): the cylinder's top and bottom and
//!   the sphere's height are floats here.
//! - **\[D\]** `func_800A5240` and `func_800A526C` hand on the pointer to the
//!   caller's vector; the port passes the vector.
//! - **\[A\]** `func_800A5214`'s word reaches the leaf as an `s32`; the leaf's
//!   entry point is read as storing a byte (plan P2-105: L1's `u8`), so the
//!   port narrows to `u8`. No caller in the game; the oracle domain is 0 to
//!   255.
//! - `_ncfixposrot_entrypoint_2` (L1's `FixedView::look_at`, which the plan
//!   calls on the camera's `fixed` field) is a [`CameraWorld`] method here,
//!   [`CameraWorld::fixed_view_look_at`] (declared by this step, D-4b-5): the
//!   fixed view of `Camera::fixed` is a provisional empty record on main
//!   (4d's L1 owns its state).

use crate::actors::framework::world::{EngineWorld, OcclusionWorld, PlayerWorld, UnderwaterWorld};
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::controller::{Camera, ControllerMode, set_mode, update_camera_now};
use crate::subsystems::camera::dynamic::DynamicMode;
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, ViewWorld};
use crate::world::scene::SceneWorld;
use crate::world::spatial::GeometryWorld;
use bt_core::math::vec3::Vec3;

// =================================================================== the main camera

/// The main player's camera.
///
/// # Panics
///
/// "main player without a camera" when it has none (row V2).
fn main_camera<W: PlayerWorld>(world: &mut W) -> CameraRef {
    existing(world.main_player_camera())
}

/// The camera the main player has.
///
/// # Panics
///
/// "main player without a camera" for `None` (row V2).
fn existing(camera: Option<CameraRef>) -> CameraRef {
    camera.expect("main player without a camera")
}

/// A camera, found in its slot.
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera (as the
/// controller's functions).
fn controller<W: CameraState>(world: &W, camera: CameraRef) -> &Camera {
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_deref()
        .expect("camera without a controller")
}

// =================================================================== the controller's facades

/// F25 \[fixed\]. Sets the main camera's controller mode ([`set_mode`]).
/// \[O5: the callers pass the literals 1 and 2 (4c); the mode is any `i16`, as
/// the controller's.\]
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2), and
/// as [`set_mode`].
#[doc(alias = "func_800A50B0")]
pub fn set_main_camera_mode<W>(world: &mut W, mode: ControllerMode)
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
    let camera = main_camera(world);
    set_mode(world, camera, mode);
}

/// F26 \[fixed\]. The main camera's controller mode ([`Camera::mode`]) \[D:
/// declared `void`; the callee's result stays in `$v0`, so it is returned\].
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2).
#[doc(alias = "func_800A50DC")]
pub fn main_camera_mode<W: CameraState + PlayerWorld>(world: &mut W) -> ControllerMode {
    let camera = main_camera(world);
    controller(world, camera).mode()
}

/// F27 \[fixed\]. A frame of the main camera now
/// ([`update_camera_now`]).
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2), and
/// as [`update_camera_now`].
#[doc(alias = "func_800A5144")]
pub fn update_main_camera_now<W>(world: &mut W)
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
    let camera = main_camera(world);
    update_camera_now(world, camera);
}

/// F28 \[fixed\]. Whether the main camera is under water
/// ([`Camera::is_submerged`]).
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2).
#[doc(alias = "func_800A5490")]
pub fn main_camera_submerged<W: CameraState + PlayerWorld>(world: &mut W) -> bool {
    let camera = main_camera(world);
    controller(world, camera).is_submerged()
}

// =================================================================== the player camera's facades

/// F29 \[fixed\]. `CameraWorld::reset_main_camera` (4b F29): the player
/// camera's entry point 0 for the main player (L1's
/// [`CameraWorld::reset_player_camera_from_view`]).
#[doc(alias = "func_800A51C0")]
pub fn reset_main_camera<W: CameraWorld + PlayerWorld + PartyWorld>(world: &mut W) {
    let player = world.main_player();
    world.reset_player_camera_from_view(player);
}

/// F30 \[fixed\]. The player camera's entry point 2 for the main player: the
/// dynamic camera's mode ([`CameraWorld::set_player_dynamic_mode`]). No caller
/// in the game (decomp `dd255b2`).
#[doc(alias = "func_800A51E8")]
pub fn set_main_dynamic_mode<W: CameraWorld + PlayerWorld + PartyWorld>(world: &mut W, mode: i32) {
    let player = world.main_player();
    world.set_player_dynamic_mode(player, DynamicMode(mode));
}

/// F30 \[fixed\]. The player camera's entry point 3 for the main player: the
/// dynamic camera's active byte ([`CameraWorld::set_player_dynamic_active`];
/// \[A\] the leaf's word is a byte, plan P2-105, so the value narrows to `u8`).
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800A5214")]
pub fn set_main_dynamic_active<W: CameraWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    active: i32,
) {
    let player = world.main_player();
    world.set_player_dynamic_active(player, active as u8);
}

/// F30 \[fixed\]. The player camera's entry point 4 for the main player: the
/// dynamic camera's position ([`CameraWorld::set_player_dynamic_position`]).
#[doc(alias = "func_800A5240")]
pub fn set_main_dynamic_position<W: CameraWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    position: &Vec3,
) {
    let player = world.main_player();
    world.set_player_dynamic_position(player, position);
}

/// F30 \[fixed\]. The player camera's entry point 5 for the main player: the
/// dynamic camera's rotation ([`CameraWorld::set_player_dynamic_rotation`]).
#[doc(alias = "func_800A526C")]
pub fn set_main_dynamic_rotation<W: CameraWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    rotation: &Vec3,
) {
    let player = world.main_player();
    world.set_player_dynamic_rotation(player, rotation);
}

/// F30 \[fixed\]. The player camera's entry point 6 for the main player: the
/// camera is pushed out of a cylinder (`centre`, between `bottom` and `top`,
/// of `radius`; L9's volume, P2-47;
/// [`CameraWorld::deflect_player_camera`]).
#[doc(alias = "func_800A5298")]
pub fn deflect_main_camera<W: CameraWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
) {
    let player = world.main_player();
    world.deflect_player_camera(player, centre, top, bottom, radius);
}

/// F30 \[fixed\]. The player camera's entry point 7 for the main player: the
/// camera is pushed out of a sphere (`centre`, `height`, `radius`; L9's
/// volume, P2-47; [`CameraWorld::deflect_player_camera_from_sphere`]).
#[doc(alias = "func_800A52E0")]
pub fn deflect_main_camera_briefly<W: CameraWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    centre: &Vec3,
    height: f32,
    radius: f32,
) {
    let player = world.main_player();
    world.deflect_player_camera_from_sphere(player, centre, height, radius);
}

// =================================================================== the fixed camera's facades

/// F31 \[fixed\]. The fixed view's entry point 2 for the main camera, if it
/// has a fixed view: it looks at `point` ([`CameraWorld::fixed_view_look_at`]);
/// nothing without one.
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2).
#[doc(alias = "func_800A54C0")]
pub fn set_main_fixed_camera_place<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    point: &Vec3,
) {
    let camera = main_camera(world);
    if controller(world, camera).fixed().is_some() {
        world.fixed_view_look_at(camera, point);
    }
}

/// F32 \[fixed\]. `CameraWorld::fix_main_camera` (4b F29): the fixed camera's
/// entry point 8 for the main camera ([`CameraWorld::fix_camera`]), which
/// takes the main player's camera as it is, none included.
#[doc(alias = "func_800A54F8")]
pub fn fix_main_camera<W: CameraWorld + PlayerWorld>(world: &mut W, place: i32) {
    let camera = world.main_player_camera();
    world.fix_camera(camera, place);
}

/// F32 \[fixed\]. `CameraWorld::release_main_camera` (4b F29): the fixed
/// camera's entry point 9 for the main camera
/// ([`CameraWorld::release_fixed_camera`]).
///
/// # Panics
///
/// "main player without a camera" when the main player has none (row V2).
#[doc(alias = "func_800A5524")]
pub fn release_main_camera<W: CameraWorld + PlayerWorld>(world: &mut W) {
    let camera = main_camera(world);
    world.release_fixed_camera(camera);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::PlayerSlot;
    use crate::subsystems::camera::Cameras;
    use crate::subsystems::camera::clip_planes::ClipPlanes;
    use crate::subsystems::camera::controller::CameraRequest;
    use bt_render::gfx::split_screen::ViewHandle;

    /// A world that holds only the camera state.
    #[derive(Default)]
    struct Views {
        cameras: Cameras,
    }

    impl CameraState for Views {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    fn camera(mode: ControllerMode) -> Camera {
        Camera {
            view: ViewHandle(0),
            dynamic: None,
            fixed: None,
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode,
            runs: false,
            updating_now: 0,
            player: PlayerSlot(0),
            request: CameraRequest::default(),
        }
    }

    #[test]
    fn a_camera_is_found_in_its_slot() {
        let mut views = Views::default();
        views.cameras.views.slots[2].camera = Some(Box::new(camera(ControllerMode::FIXED)));
        assert_eq!(
            controller(&views, CameraRef(2)).mode(),
            ControllerMode::FIXED
        );
    }

    #[test]
    #[should_panic(expected = "camera without a controller")]
    fn a_slot_without_a_camera_panics() {
        controller(&Views::default(), CameraRef(2));
    }

    #[test]
    fn the_main_players_camera_is_the_one_asked_for() {
        assert_eq!(existing(Some(CameraRef(3))), CameraRef(3));
    }

    #[test]
    #[should_panic(expected = "main player without a camera")]
    fn a_main_player_without_a_camera_panics() {
        existing(None);
    }
}
