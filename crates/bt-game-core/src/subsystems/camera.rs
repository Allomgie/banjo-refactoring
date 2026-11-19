//! The dynamic camera: its components, modes, presets and node database
//! (ARCHITECTURE §4.4).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::subsystems::camera` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// A camera, as the actors' kit and the player ask for it: the view slot
/// that holds the camera's controller, which is the player's slot (O14: the
/// original passes a pointer to the controller). T26 of the 4b interface
/// plan.
///
/// **Provisional declaration of wave 4a's step R-D.** The owner is 4b's
/// group 3 (`subsystems::camera`); 4a's `PlayerWorld::camera_of` and
/// `CameraWorld::fix_camera` (`g3/navigation.md`, `g3/talk_control.md`) need
/// the type. 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CameraRef(pub u8);
