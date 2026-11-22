//! The player's camera control (the block at Player +0x38), the zoom
//! presets per level and the camera settings per map (`core2/1E7D460.c`,
//! `core2/1E7F220.c`, `core2/1E7F3A0.c`).
//!
//! The records `g3/player_control.md` T1 to T5. [`PlayerCameraControl`] is a
//! block of 4c's `Player` that 4b owns (R-component, INTERFACE 3.3); the
//! tables are ROM content held by [`Cameras`](super::Cameras).
//!
//! Ported here (wave 4b, step K0-camera-b): the one function that only sets a
//! byte of the control block, [`PlayerCameraControl::block_input`]
//! (`func_800A509C`). Step K1a (unit `k1a_camera`) ported [`player_camera`]
//! (`func_800A4C88`). The rest of that plan's functions are ported by the rest of
//! that plan.
//!
//! Equivalence decisions:
//! - The original reaches the block through the player's pointer at
//!   Player+0x38 (`func_800A509C(player)`); the port's method is on the block,
//!   which 4c copies out and back (INTERFACE 3.3, 4c row 1204).

use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::{CameraRef, CameraState};
use bt_render::gfx::split_screen::ViewHandle;

// =================================================================== types

/// T1 \[fixed\]. The control's mode (`u8` at +0x06) [O2: a newtype; values 0
/// to 9 written by this unit and its callers in 4c (`set_control_mode`'s
/// callers pass literals)].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlMode(pub u8);

impl ControlMode {
    pub const OFF: Self = Self(0);
    /// 1: the camera type forced by the player's state.
    pub const FORCED: Self = Self(1);
    /// 2: the normal follow camera.
    pub const FOLLOW: Self = Self(2);
    /// 3: a type the state sets (`set_state_camera`).
    pub const STATE: Self = Self(3);
    /// 4: a camera volume's mode runs.
    pub const VOLUME: Self = Self(4);
    /// 5: the spline.
    pub const SPLINE: Self = Self(5);
    /// 6, 7, 8: the swim, the torpedo, the sub (by transformation).
    pub const SWIM: Self = Self(6);
    pub const TORPEDO: Self = Self(7);
    pub const SUB: Self = Self(8);
    /// 9: first person.
    pub const FIRST_PERSON: Self = Self(9);
}

/// T2 \[fixed\]. Player+0x38, 0x40 bytes: the player's camera control
/// \[L1: every byte is named; O1 notes per field\].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerCameraControl {
    /// +0x00: the dynamic mode the player's state forces (0 none) [O2: the
    /// raw byte, a `DynamicMode`'s low byte].
    pub forced_mode: u8,
    /// +0x01: the zoom preset (0xFF none).
    pub preset: u8,
    /// +0x02: the zoom (1 near, 2 middle, 3 far, 4 the torpedo's).
    pub zoom: u8,
    /// +0x03: the zoom before a parameter volume.
    pub saved_zoom: u8,
    /// +0x04: the zoom the map or the volume asks for (0 none; the player's
    /// zoom input is off while set).
    pub requested_zoom: u8,
    /// +0x05: the C-button turn goes back behind the player each frame
    /// \[O1: a byte from map data and the node's bits; tested\].
    pub auto_turn_back: u8,
    /// +0x06.
    pub mode: ControlMode,
    /// +0x07: handed to the pitch (`Pitch::set_slope_suppressed`); 0xFF none.
    pub slope_suppressed: u8,
    /// +0x08 to +0x2B: per zoom 1 to 3, the near, far and height
    /// (`preset_values`).
    pub presets: [[i32; 3]; 3],
    /// +0x2C, +0x30: the transformation's scales of the flat values and the
    /// height.
    pub scale_flat: f32,
    pub scale_height: f32,
    /// +0x34: the pitch's range of the preset (`s16`).
    pub pitch_range: i16,
    /// +0x36: the last static volume (-1 none).
    pub static_volume: i16,
    /// +0x38: the parameter volume loaded, plus one (0 none).
    pub loaded_volume: u8,
    /// +0x39: the far zoom is not offered \[O1\].
    pub no_far_zoom: u8,
    /// +0x3A: the zoom before the torpedo.
    pub zoom_before_torpedo: u8,
    /// +0x3B: the zoom and C-button input is off this frame \[O1\].
    pub input_blocked: u8,
    /// +0x3C: a second view of the first-person look (`open_look_view`)
    /// \[O4: 0 is none\].
    pub look_view: Option<ViewHandle>,
}

/// T3 \[fixed\]. ROM content (`D_80119BC0`, `D_80119BD8` and the lists they
/// point to): per level, its list of zoom presets (map, preset, nine values),
/// and the default list; loaded by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoomPresetTables {
    pub default: Vec<ZoomPreset>,
    pub by_level: Vec<(i32, Vec<ZoomPreset>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoomPreset {
    pub map: i16,
    pub preset: i16,
    pub values: [i16; 9],
}

/// T4 \[fixed\]. ROM content (`D_8011A1B0`, `D_8011A1BC` and the lists): per
/// level, the camera settings per map (12 bytes each).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapCameraTables {
    pub default: Vec<MapCameraSettings>,
    pub by_level: Vec<(i32, Vec<MapCameraSettings>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapCameraSettings {
    /// +0x00.
    pub map: i16,
    /// +0x02, +0x03 (`s8`): the sway amount, the pitch range.
    pub sway: i8,
    pub pitch_range: i8,
    /// +0x04.
    pub roll_factor: f32,
    /// +0x08 to +0x0B: the zoom, the turn back, the slope's suppression, the
    /// avoidance's switch.
    pub zoom: u8,
    pub auto_turn_back: u8,
    pub slope_suppressed: u8,
    pub avoidance_disabled: u8,
}

/// T5 \[fixed\]. Which list and entry the current level and map use
/// (`D_801270F0`, `D_80127100`) [O14: the list's index in the table and
/// the entry's index], fields of `Cameras`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraTableSelection {
    /// `None`: the default list.
    pub zoom_list: Option<usize>,
    pub map_list: Option<usize>,
    pub map_entry: usize,
}

impl PlayerCameraControl {
    /// F25 \[fixed\]. Turns the zoom and C-button input off for this frame
    /// (the update of the player's camera turns it on again).
    #[doc(alias = "func_800A509C")]
    pub fn block_input(&mut self) {
        self.input_blocked = 1;
    }
}

// =================================================================== the player's camera

/// F19 \[fixed\]. The camera of a player's view slot (the slot is the player's
/// number), `None` when the slot has no camera \[D: `func_800A4C88` has no
/// return statement; the lookup's result stays in `$v0`\].
///
/// # Panics
///
/// "view slot out of range" for a slot outside 0 to 7 (row V1, glitch
/// candidate).
#[doc(alias = "func_800A4C88")]
pub fn player_camera<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<CameraRef> {
    world.cameras().views.camera(player.0 as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world that is only the camera state.
    #[derive(Default)]
    struct Cameras {
        cameras: crate::subsystems::camera::Cameras,
    }

    impl CameraState for Cameras {
        fn cameras(&self) -> &crate::subsystems::camera::Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut crate::subsystems::camera::Cameras {
            &mut self.cameras
        }
    }

    #[test]
    fn the_players_camera_is_the_camera_of_the_players_slot() {
        use crate::subsystems::camera::controller::{Camera, CameraRequest, ControllerMode};
        use crate::subsystems::camera::{clip_planes::ClipPlanes, dynamic::DynamicCamera};
        let mut world = Cameras::default();
        assert_eq!(player_camera(&mut world, PlayerSlot(2)), None);
        world.cameras.views.slots[2].camera = Some(Box::new(Camera {
            view: ViewHandle(0),
            dynamic: None::<Box<DynamicCamera>>,
            fixed: None,
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode: ControllerMode::default(),
            runs: false,
            updating_now: 0,
            player: PlayerSlot(2),
            request: CameraRequest::default(),
        }));
        assert_eq!(player_camera(&mut world, PlayerSlot(2)), Some(CameraRef(2)));
        assert_eq!(player_camera(&mut world, PlayerSlot(3)), None);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_slot_beyond_the_eighth_panics() {
        player_camera(&mut Cameras::default(), PlayerSlot(8));
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_negative_slot_panics() {
        player_camera(&mut Cameras::default(), PlayerSlot(-1));
    }

    #[test]
    fn blocking_the_input_sets_the_flag_and_nothing_else() {
        let mut control = PlayerCameraControl::default();
        control.block_input();
        assert_eq!(control.input_blocked, 1);
        let blocked = PlayerCameraControl {
            input_blocked: 1,
            ..PlayerCameraControl::default()
        };
        assert_eq!(control, blocked);
    }
}
