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
//! (`func_800A4C88`). Step K1b (unit `k1b_camera_a`) ported [`dynamic_camera_of`]
//! (`func_800A4CA8`) and [`apply_zoom`] (`func_800A3BA8`). The rest of that
//! plan's functions are ported by the rest of that plan.
//!
//! Step K1b-b (unit `k1b_camera_b`) ported [`set_zoom`] (`func_800A3D78`) and
//! [`set_zoom_from_distance`] (`func_800A4EFC`). The latter reads the tracker's
//! `found_last_frame` field, which is what `func_80090E30` (not yet ported) returns.
//!
//! Equivalence decisions:
//! - The original reaches the block through the player's pointer at
//!   Player+0x38 (`func_800A509C(player)`); the port's method is on the block,
//!   which 4c copies out and back (INTERFACE 3.3, 4c row 1204).

use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::dynamic::{dynamic_of_mut, set_distances};
use crate::subsystems::camera::region_tracker::RegionTracker;
use crate::subsystems::camera::{CameraRef, CameraState};
use bt_core::math::scalar::abs_f32;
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

/// F19 \[fixed\]. The player's camera if it has a dynamic camera (the dynamic
/// camera of the player's view slot, `func_80110014` of [`player_camera`]'s
/// result): `None` without a camera or without its dynamic camera, which the
/// original answers with 0 (the callers test it).
///
/// # Panics
///
/// As [`player_camera`].
#[doc(alias = "func_800A4CA8")]
pub fn dynamic_camera_of<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<CameraRef> {
    let camera = player_camera(world, player)?;
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()?
        .dynamic()
        .map(|_| camera)
}

/// The near and far flat distances and the height of the torpedo's zoom (4),
/// which have no preset (code literals).
const TORPEDO_ZOOM: (f32, f32, f32) = (250.0, 300.0, 50.0);

/// F6 \[fixed\]. Applies the zoom of the control block to the player's dynamic
/// camera (nothing without one): for the zoom 1 to 3 the preset's near, far and
/// height values (whole numbers) times the control's scales (the flat ones by the
/// first, the height by the second), for the zoom 4 the torpedo's literals, with
/// the pitch range in degrees ([`set_distances`]); any other zoom leaves the
/// distances. With `reset` the distance's frame range becomes the range
/// (`Distance::reset_current`).
///
/// # Panics
///
/// As [`player_camera`] and [`set_distances`].
#[doc(alias = "func_800A3BA8")]
pub fn apply_zoom<W: CameraState>(
    world: &mut W,
    player: PlayerSlot,
    control: &PlayerCameraControl,
    reset: bool,
) {
    let Some(camera) = dynamic_camera_of(world, player) else {
        return;
    };
    let pitch_range = f32::from(control.pitch_range);
    match control.zoom {
        zoom @ 1..=3 => {
            let preset = control.presets[usize::from(zoom) - 1];
            set_distances(
                world,
                camera,
                preset[0] as f32 * control.scale_flat,
                preset[1] as f32 * control.scale_flat,
                preset[2] as f32 * control.scale_height,
                pitch_range,
            );
        }
        4 => set_distances(
            world,
            camera,
            TORPEDO_ZOOM.0,
            TORPEDO_ZOOM.1,
            TORPEDO_ZOOM.2,
            pitch_range,
        ),
        _ => {}
    }
    if reset {
        dynamic_of_mut(world, camera).distance.reset_current();
    }
}

/// F7 \[fixed\]. A new zoom: nothing when it is the current one; else it is
/// stored and applied ([`apply_zoom`], with `reset`). \[D: K&R; `func_800A4EFC`
/// passes a fourth argument that is not read.\]
///
/// # Panics
///
/// As [`apply_zoom`].
#[doc(alias = "func_800A3D78")]
pub fn set_zoom<W: CameraState + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    zoom: u8,
    reset: bool,
) {
    if control.zoom != zoom {
        control.zoom = zoom;
        apply_zoom(world, player, control, reset);
    }
}

/// F24 \[fixed\]. The zoom nearest to a distance: unless a zoom is requested
/// (`requested_zoom` is not 0), the distances of the three presets' near values
/// (whole numbers) are compared with `distance` and the nearest, the first of
/// equal ones, becomes the zoom 1 to 3 ([`set_zoom`]; `reset` is whether the
/// tracker found a region in the last frame, `func_80090E30`, the field's value).
/// The original tests the player's record for NULL first; the port's caller
/// lends the blocks of a player that has them.
///
/// # Panics
///
/// As [`set_zoom`].
#[doc(alias = "func_800A4EFC")]
pub fn set_zoom_from_distance<W: CameraState + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &RegionTracker,
    control: &mut PlayerCameraControl,
    distance: f32,
) {
    if control.requested_zoom != 0 {
        return;
    }
    let distances = [0, 1, 2].map(|zoom| abs_f32(distance - control.presets[zoom][0] as f32));
    let mut best = 0;
    for zoom in 1..3 {
        if distances[zoom] < distances[best] {
            best = zoom;
        }
    }
    set_zoom(
        world,
        player,
        control,
        best as u8 + 1,
        tracker.found_last_frame != 0,
    );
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

    /// A world with a dynamic camera in the slot of player 2.
    fn world_with_dynamic_camera() -> Cameras {
        use crate::subsystems::camera::controller::{Camera, CameraRequest, ControllerMode};
        use crate::subsystems::camera::{clip_planes::ClipPlanes, dynamic::DynamicCamera};
        let mut world = Cameras::default();
        world.cameras.views.slots[2].camera = Some(Box::new(Camera {
            view: ViewHandle(0),
            dynamic: Some(Box::new(DynamicCamera::for_tests(
                CameraRef(2),
                PlayerSlot(2),
            ))),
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
        world
    }

    #[test]
    fn the_dynamic_camera_of_a_player_needs_a_camera_with_a_dynamic_camera() {
        let mut world = world_with_dynamic_camera();
        assert_eq!(
            dynamic_camera_of(&mut world, PlayerSlot(2)),
            Some(CameraRef(2))
        );
        assert_eq!(dynamic_camera_of(&mut world, PlayerSlot(3)), None);
        world.cameras.views.slots[2]
            .camera
            .as_mut()
            .expect("the camera")
            .dynamic = None;
        assert_eq!(dynamic_camera_of(&mut world, PlayerSlot(2)), None);
    }

    #[test]
    fn a_zoom_for_a_player_without_a_dynamic_camera_changes_nothing() {
        // (The zoom's distances need the arcsine table of the ROM, which a unit
        // test has not; the oracle test compares them.)
        let mut world = world_with_dynamic_camera();
        let control = PlayerCameraControl {
            zoom: 1,
            ..PlayerCameraControl::default()
        };
        apply_zoom(&mut world, PlayerSlot(5), &control, true);
        let distance = world.cameras.views.slots[2]
            .camera
            .as_ref()
            .and_then(|camera| camera.dynamic())
            .expect("the dynamic camera")
            .distance;
        assert_eq!(
            distance,
            crate::subsystems::camera::components::Distance::default()
        );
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
