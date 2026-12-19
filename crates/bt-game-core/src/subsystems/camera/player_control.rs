//! The player's camera control (the block at Player +0x38), the zoom
//! presets per level and the camera settings per map (`core2/1E7D460.c`,
//! `core2/1E7F220.c`, `core2/1E7F3A0.c`).
//!
//! The records `g3/player_control.md` T1 to T5. [`PlayerCameraControl`] is a
//! block of 4c's `Player` that 4b owns (R-component, INTERFACE 3.3); the
//! tables are ROM content held by [`Cameras`].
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
//! Step `rest_camera_player_control_a` (the plan's first rest part) ported the
//! player's camera frame: [`update_player_camera`] (`func_800A4B08`) with the
//! four mode updates ([`update_forced_mode`], [`update_state_mode`],
//! [`update_follow_mode`], [`update_spline_mode`]), the camera volume
//! ([`apply_camera_volume`], `func_800A4338`, with the helpers of its volume
//! kinds), the zoom and C-button inputs ([`zoom_input`], [`c_button_input`],
//! [`transformation_mode`]), the control block's setters ([`set_control_mode`],
//! [`set_preset`], [`set_slope_suppressed`], [`set_dynamic_mode`],
//! [`PlayerCameraControl::zoom`]), the resets ([`reset_player_camera`],
//! [`reset_player_camera_keep_view`], [`restart_player_camera`],
//! [`player_camera_hook`]) and [`player_view`]. The size function
//! `func_800A3B70` is dropped (the block is a typed field, D-20). The region
//! tracker's functions are in [`region_tracker`](super::region_tracker).
//!
//! Step `rest_camera_player_control_b` (the plan's second rest part) ported the
//! rest of the player's side of the camera: the lookups [`player_pane`]
//! (`func_800A4C68`), [`player_view_position`] (`func_800A4CE8`) and
//! [`player_view_vector`] (`func_800A4D14`); the transformation's scales
//! [`set_zoom_scales`] (`func_800A4D6C`); the state's cameras [`force_camera`],
//! [`set_state_camera`], [`clear_forced_camera`], [`enter_spline_mode`],
//! [`enter_first_person`] and [`leave_first_person`] (`func_800A4DA4` to
//! `func_800A4EC8`); the look view [`open_look_view`], [`close_look_view`] and
//! [`PlayerCameraControl::look_view`] (`func_800A5004`, `func_800A5044`,
//! `func_800A5090`); and, in [`map_settings`](super::map_settings),
//! [`select_map_camera_settings`](super::map_settings::select_map_camera_settings)
//! (`func_800A5AB0`). The functions of that part that the first part had already
//! ported ([`camera_is_dynamic`], [`zoom_preset_values`], [`find_zoom_preset`],
//! [`select_zoom_presets`], the seven map getters and [`current_map_settings`])
//! were reviewed against the C and got their own oracle entries there.
//!
//! Equivalence decisions of the second part:
//! - **The view the lookups hand on.** `func_800A4CE8` and `func_800A4D14` pass the
//!   player's view (`func_800A4C48`) to the view's reader without a test, so a
//!   player without a view makes the original read through NULL. The port panics
//!   with "player_view_position: the player has no view" and
//!   "player_view_vector: the player has no view" (DEVIATIONS row PC7, glitch
//!   candidate). The original's out-pointer is the returned vector (O6).
//! - **The first-person pair.** `func_800A4E94` and `func_800A4EC8` pass
//!   `func_800A4CA8`'s result to the dynamic camera's first-person functions
//!   without a test; the port panics with "enter_first_person: the player has no
//!   dynamic camera" and "leave_first_person: the player has no dynamic camera"
//!   (row PC1, glitch candidate), after the control mode changed, as the
//!   original's order is.
//! - **The forced type.** `func_800A4DA4` stores its argument as a byte and hands
//!   the whole word to the dynamic camera; the port's argument is the byte (the
//!   plan's signature), which is all the game's types fit in (0 to 26).
//! - **The look view** is `None` for the original's 0; the handle
//!   `func_800CA334` returns is never 0 in the game (a view that is a
//!   heap block).
//!
//! Functions of the plan's second part that those need, ported here so that the
//! first part is complete (the module calls its own functions directly, and
//! the part cannot be written without them): [`camera_is_dynamic`]
//! (`func_800A4D40`), [`zoom_preset_values`] with [`find_zoom_preset`] and
//! [`select_zoom_presets`] (`func_800A59B8`, `func_800A5930`, `func_800A5A4C`) and
//! the map settings' getters and [`current_map_settings`]
//! ([`map_settings`](super::map_settings)). The second part's porter gives them
//! their own entries and adds nothing else to them.
//!
//! Equivalence decisions:
//! - The original reaches the block through the player's pointer at
//!   Player+0x38 (`func_800A509C(player)`); the port's method is on the block,
//!   which 4c copies out and back (INTERFACE 3.3, 4c row 1204).
//! - **The player's queries** (`func_800F65D0`, `player_isStable`,
//!   `func_800F3ED0`, `func_800F40EC`, `bs_getCurrentState`, `func_8009CA70`,
//!   `func_8009CC68`, the step timer 7, the input's intents, `func_8009DB04`) are
//!   `PlayerWorld` methods that this step declared (D-4b-5); each is called where
//!   the original calls its function, in the original's order and number.
//! - **Words from map data and nodes.** The camera volume's preset, pitch range
//!   and flags are `int`s of the node database (O5): the port compares them as
//!   `i32` with the stored byte or halfword and stores the low bytes, as the
//!   original does ([`set_preset`] widens its arguments to the same private
//!   function). The parameter volume's zoom is the one narrowed domain: a zoom
//!   outside 0 to 255 panics with "camera volume: the zoom is outside 0 to 255"
//!   (DEVIATIONS row PC4).
//! - **The kind of the node -1** (the original reads a byte beside the node
//!   table when no volume holds the player) is not read; nothing uses it.
//! - **A local the leaf did not write.** `_cadbfunc_entrypoint_*` leave their
//!   out-parameter alone when the node's kind has no such field; the original's
//!   locals are then garbage (never written) or the last value written
//!   (`value`, `unk_4`). The port keeps the last value written and panics with
//!   "camera volume: the node has no ..." when there is none (rows PC6, glitch
//!   candidate).
//! - **No dynamic camera.** The original passes `func_800A4CA8`'s result to
//!   functions that read through it without a test; the port panics with
//!   "\<function\>: the player has no dynamic camera" (DEVIATIONS row PC1, glitch
//!   candidate). A missing node database or view and an unselected table entry
//!   panic likewise ("camera node database missing", "static camera volume: the
//!   player has no view", "zoom preset list not selected",
//!   "camera map settings not selected"; rows PC3, PC5, PC2).
//! - **The blocks across `report_distance`.** [`apply_camera_volume`] calls
//!   `dynamic::report_distance`, which takes the player's blocks from the world
//!   (`PlayerWorld::player_camera_blocks`, D-4b-8) while this function holds its
//!   own copies of them: the original has one block. The oracle cannot show it
//!   (its stub for the record hands out another object); 4c's world must lend
//!   the blocks of the update that runs (report, open question).

use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::ControlLock;
use crate::actors::player::MediumClass;
use crate::actors::player::MovementClass;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::StateTraits;
use crate::actors::player::StepTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::effects::PlayerEffectsWorld;
use crate::actors::player::input::Intent;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::camera::dynamic::{
    DynamicMode, c_button_turn_if_allowed, dynamic_of_mut,
    enter_first_person as start_first_person, leave_first_person as end_first_person,
    report_distance, reset_from_camera, set_distances, switch_mode,
};
use crate::subsystems::camera::map_settings::current_map_settings;
use crate::subsystems::camera::region_tracker::{
    RegionTracker, reset_region_tracker, update_region_tracker,
};
use crate::subsystems::camera::{
    CameraRef, CameraState, CameraWorld, Cameras, NodeFlags, ViewWorld,
};
use crate::subsystems::collision::CollisionWorld;
use crate::world::manager::ManagerWorld;
use crate::world::spatial::SpatialWorld;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::Vec3;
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

    /// F25 \[fixed\]. The look view the control block holds, `None` when none is
    /// open (the original's word is 0).
    #[doc(alias = "func_800A5090")]
    pub fn look_view(&self) -> Option<ViewHandle> {
        self.look_view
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
#[doc(alias = "func_800F5EF8")]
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

// =================================================================== the player's mode of camera

/// The player's step timer that paces the zoom input (`_batimer_get`,
/// `_batimer_set` and `_batimer_decrement` of the timer 7).
const ZOOM_TIMER: StepTimerId = StepTimerId(7);

/// How long the zoom input is paused after a reset (seconds, 0x3F000000).
const RESET_PAUSE: f32 = 0.5;

/// How long the zoom input is paused after it changed the zoom (seconds,
/// 0x3ECCCCCD).
const ZOOM_PAUSE: f32 = 0.4;

/// The dynamic camera's modes the control modes ask for.
const MODE_FOLLOW_CAMERA: DynamicMode = DynamicMode::PIVOT;
const MODE_TORPEDO_CAMERA: DynamicMode = DynamicMode::KAZOOIE_TORPEDO;
const MODE_SUB_CAMERA: DynamicMode = DynamicMode::SUB;
const MODE_SWIM_CAMERA: DynamicMode = DynamicMode::SWIM;

/// The sound of a zoom step towards the far zoom and towards the near zoom
/// (`func_8009DB04`'s sound words), the pitch of the first of them (1.2, 0x3F99999A)
/// and the volume every zoom step is played at.
const ZOOM_OUT_SOUND: i32 = 0x488;
const ZOOM_IN_SOUND: i32 = 0x487;
const ZOOM_OUT_PITCH: f32 = 1.2;
const ZOOM_SOUND_PITCH: f32 = 1.0;
const ZOOM_SOUND_VOLUME: i32 = 0x2EE0;

/// The camera of the player's slot, which the caller needs: the original reads
/// through the camera's pointer without a test, so a player without a dynamic
/// camera makes it read through NULL.
///
/// # Panics
///
/// "`user`: the player has no dynamic camera" (row PC1, glitch candidate).
fn dynamic_camera_or_panic<W: CameraState>(
    world: &mut W,
    player: PlayerSlot,
    user: &str,
) -> CameraRef {
    dynamic_camera_of(world, player)
        .unwrap_or_else(|| panic!("{user}: the player has no dynamic camera"))
}

/// F5 \[fixed\]. The dynamic camera's mode of the player's camera, if it has a
/// dynamic camera ([`switch_mode`]).
///
/// # Panics
///
/// As [`switch_mode`].
#[doc(alias = "func_800A3B78")]
pub fn set_dynamic_mode<W: CameraState + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    mode: DynamicMode,
) {
    if let Some(camera) = dynamic_camera_of(world, player) {
        switch_mode(world, camera, mode);
    }
}

impl PlayerCameraControl {
    /// F25 \[fixed\]. The zoom (1 near, 2 middle, 3 far, 4 the torpedo's).
    #[doc(alias = "func_800A3DAC")]
    pub fn zoom(&self) -> u8 {
        self.zoom
    }
}

/// F8 \[fixed\]. A new preset, pitch range or far-zoom flag (nothing when all
/// three are the same): the preset's values ([`zoom_preset_values`]), then the
/// zoom is applied; the far zoom falls back to the middle one ([`set_zoom`]) when
/// it has no values or is not offered.
///
/// # Panics
///
/// As [`zoom_preset_values`] and [`set_zoom`].
#[doc(alias = "func_800A3DB8")]
pub fn set_preset<W: CameraState + ManagerWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    preset: u8,
    pitch_range: i16,
    no_far_zoom: u8,
    reset: bool,
) {
    set_preset_words(
        world,
        player,
        control,
        i32::from(preset),
        i32::from(pitch_range),
        i32::from(no_far_zoom),
        reset,
    );
}

/// [`set_preset`] with the words the original's callers pass: the camera volume's
/// preset and pitch range come from map data and the node database (O5), and
/// the original compares them as `int` with the stored byte and halfword and
/// stores their low bytes, which this does.
fn set_preset_words<W: CameraState + ManagerWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    preset: i32,
    pitch_range: i32,
    no_far_zoom: i32,
    reset: bool,
) {
    if preset == i32::from(control.preset)
        && pitch_range == i32::from(control.pitch_range)
        && no_far_zoom == i32::from(control.no_far_zoom)
    {
        return;
    }
    control.preset = preset as u8;
    control.presets = zoom_preset_values(world, i32::from(control.preset));
    control.pitch_range = pitch_range as i16;
    control.no_far_zoom = no_far_zoom as u8;
    if control.zoom() == 3 && (control.presets[2][0] == 0 || control.no_far_zoom != 0) {
        set_zoom(world, player, control, 2, reset);
        return;
    }
    apply_zoom(world, player, control, reset);
}

/// F9 \[fixed\]. A new slope suppression, handed to the pitch of the player's
/// dynamic camera.
///
/// # Panics
///
/// "set_slope_suppressed: the player has no dynamic camera" for a changed value
/// and no dynamic camera (row PC1, glitch candidate).
#[doc(alias = "func_800A3EC8")]
pub fn set_slope_suppressed<W: CameraState + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    value: u8,
) {
    if value != control.slope_suppressed {
        control.slope_suppressed = value;
        let camera = dynamic_camera_or_panic(world, player, "set_slope_suppressed");
        dynamic_of_mut(world, camera).set_slope_suppressed(i32::from(control.slope_suppressed));
    }
}

/// F10 \[fixed\]. A new mode (nothing when it is the current one): leaving 5
/// makes the tracker follow whatever it finds; leaving the torpedo (7) restores
/// the zoom saved before it; entering 2, 7, 8 or 6 sets the follow, the
/// torpedo's, the sub's or the swim's dynamic mode (the torpedo also saves the
/// zoom and takes the zoom 4). \[D: no return value.\]
///
/// # Panics
///
/// As [`set_zoom`] and [`switch_mode`].
#[doc(alias = "func_800A3F14")]
pub fn set_control_mode<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
    mode: ControlMode,
) {
    let old = control.mode;
    if mode == old {
        return;
    }
    match old {
        ControlMode::SPLINE => tracker.set_always_follow(1),
        ControlMode::TORPEDO => {
            let before = control.zoom_before_torpedo;
            set_zoom(world, player, control, before, true);
            control.zoom_before_torpedo = 0;
        }
        _ => {}
    }
    match mode {
        ControlMode::FOLLOW => set_dynamic_mode(world, player, MODE_FOLLOW_CAMERA),
        ControlMode::TORPEDO => {
            set_dynamic_mode(world, player, MODE_TORPEDO_CAMERA);
            control.zoom_before_torpedo = control.zoom();
            set_zoom(world, player, control, 4, true);
        }
        ControlMode::SUB => set_dynamic_mode(world, player, MODE_SUB_CAMERA),
        ControlMode::SWIM => set_dynamic_mode(world, player, MODE_SWIM_CAMERA),
        _ => {}
    }
    control.mode = mode;
}

/// F11 \[fixed\]. `func_800A4030`: the reset that keeps the first-person mode (any
/// other mode becomes the follow mode).
///
/// # Panics
///
/// As [`reset_player_camera`].
#[doc(alias = "func_800A4030")]
pub fn reset_player_camera_keep_view<
    W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + MovementWorld + StateMachineWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    let mode = if control.mode == ControlMode::FIRST_PERSON {
        ControlMode::FIRST_PERSON
    } else {
        ControlMode::FOLLOW
    };
    reset_player_camera(world, player, tracker, control, mode);
}

/// F11 \[fixed\]. `CameraWorld::reset_player_camera` (4c's lifecycle): the level's
/// zoom presets are selected, the tracker is reset, the control block is
/// cleared (no forced mode, mode 0, nothing saved or requested, no turn back,
/// both scales 1), the mode is set, then zoom 2, no preset (preset 0 is loaded),
/// no slope value, and the zoom input is paused for half a second.
///
/// # Panics
///
/// As [`set_control_mode`], [`set_preset`] and [`set_slope_suppressed`].
#[doc(alias = "func_800A4074")]
pub fn reset_player_camera<
    W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + MovementWorld + StateMachineWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
    mode: ControlMode,
) {
    select_zoom_presets(world);
    reset_region_tracker(world, player, tracker);
    control.forced_mode = 0;
    control.mode = ControlMode::OFF;
    control.saved_zoom = 0;
    control.requested_zoom = 0;
    control.auto_turn_back = 0;
    control.scale_height = 1.0;
    control.scale_flat = control.scale_height;
    set_control_mode(world, player, tracker, control, mode);
    control.zoom = 2;
    control.preset = 0xFF;
    set_preset(world, player, control, 0, 0, 0, true);
    control.slope_suppressed = 0xFF;
    set_slope_suppressed(world, player, control, 0);
    world.set_step_timer(player, ZOOM_TIMER, RESET_PAUSE);
    control.static_volume = -1;
}

/// F12 \[fixed\]. Empty \[D: the argument is not read\].
#[doc(alias = "func_800A4160")]
pub fn player_camera_hook(player: PlayerSlot) {
    let _ = player;
}

/// F11 \[fixed\]. `func_800A4168`: the look view is forgotten (without being
/// freed), then the follow-mode reset.
///
/// # Panics
///
/// As [`reset_player_camera`].
#[doc(alias = "func_800A4168")]
pub fn restart_player_camera<
    W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + MovementWorld + StateMachineWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    control.look_view = None;
    reset_player_camera(world, player, tracker, control, ControlMode::FOLLOW);
}

/// F22 \[fixed\]. The transformation's scales of the flat values and the height
/// are stored, then the zoom is applied with the distance's range reset.
///
/// # Panics
///
/// As [`apply_zoom`].
#[doc(alias = "func_800A4D6C")]
pub fn set_zoom_scales<W: CameraState + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    flat: f32,
    height: f32,
) {
    control.scale_flat = flat;
    control.scale_height = height;
    apply_zoom(world, player, control, true);
}

/// F23 \[fixed\]. The camera type the player's state forces: the byte is stored,
/// and unless a camera volume (4) or the spline (5) holds the camera, the
/// control mode becomes 1 and the dynamic camera takes the type.
///
/// # Panics
///
/// As [`set_control_mode`] and [`set_dynamic_mode`].
#[doc(alias = "func_800A4DA4")]
#[doc(alias = "func_800F4AF4")]
pub fn force_camera<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
    mode: u8,
) {
    control.forced_mode = mode;
    if control.mode != ControlMode::VOLUME && control.mode != ControlMode::SPLINE {
        set_control_mode(world, player, tracker, control, ControlMode::FORCED);
        set_dynamic_mode(world, player, DynamicMode(i32::from(mode)));
    }
}

/// F23 \[fixed\]. The camera type the player's state sets: the control mode
/// becomes 3 and the dynamic camera takes the type.
///
/// # Panics
///
/// As [`set_control_mode`] and [`set_dynamic_mode`].
#[doc(alias = "func_800A4DFC")]
pub fn set_state_camera<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
    mode: DynamicMode,
) {
    set_control_mode(world, player, tracker, control, ControlMode::STATE);
    set_dynamic_mode(world, player, mode);
}

/// F23 \[fixed\]. The forced type is cleared; unless a camera volume (4) or the
/// spline (5) holds the camera, the control mode becomes 2, the follow mode.
///
/// # Panics
///
/// As [`set_control_mode`].
#[doc(alias = "func_800A4E30")]
#[doc(alias = "func_800F4B20")]
pub fn clear_forced_camera<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    control.forced_mode = 0;
    if control.mode != ControlMode::VOLUME && control.mode != ControlMode::SPLINE {
        set_control_mode(world, player, tracker, control, ControlMode::FOLLOW);
    }
}

/// F23 \[fixed\]. The control mode becomes 5, the spline.
///
/// # Panics
///
/// As [`set_control_mode`].
#[doc(alias = "func_800A4E74")]
pub fn enter_spline_mode<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    set_control_mode(world, player, tracker, control, ControlMode::SPLINE);
}

/// F23 \[fixed\]. First person in: the control mode becomes 9, then the dynamic
/// camera's first-person view starts ([`start_first_person`]).
///
/// # Panics
///
/// "enter_first_person: the player has no dynamic camera" (row PC1, glitch
/// candidate), and as [`set_control_mode`] and [`start_first_person`].
#[doc(alias = "func_800A4E94")]
pub fn enter_first_person<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    set_control_mode(world, player, tracker, control, ControlMode::FIRST_PERSON);
    let camera = dynamic_camera_or_panic(world, player, "enter_first_person");
    start_first_person(world, camera);
}

/// F23 \[fixed\]. First person out: the control mode becomes 2, then the dynamic
/// camera's first-person view ends ([`end_first_person`]).
///
/// # Panics
///
/// "leave_first_person: the player has no dynamic camera" (row PC1, glitch
/// candidate), and as [`set_control_mode`] and [`end_first_person`].
#[doc(alias = "func_800A4EC8")]
pub fn leave_first_person<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    set_control_mode(world, player, tracker, control, ControlMode::FOLLOW);
    let camera = dynamic_camera_or_panic(world, player, "leave_first_person");
    end_first_person(world, camera);
}

/// F25 \[fixed\]. The look view opens once: a second view is created and kept
/// in the control block, and first person starts ([`enter_first_person`]). Nothing
/// when the view is already open.
///
/// # Panics
///
/// As [`enter_first_person`].
#[doc(alias = "func_800A5004")]
pub fn open_look_view<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    if control.look_view.is_none() {
        control.look_view = Some(world.create_view());
        enter_first_person(world, player, tracker, control);
    }
}

/// F25 \[fixed\]. The look view closes: first person ends
/// ([`leave_first_person`]), the second view is freed and forgotten. Nothing when
/// no view is open.
///
/// # Panics
///
/// As [`leave_first_person`].
#[doc(alias = "func_800A5044")]
pub fn close_look_view<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    if let Some(view) = control.look_view {
        leave_first_person(world, player, tracker, control);
        world.free_view(view);
        control.look_view = None;
    }
}

/// F13 \[fixed\]. The zoom input: when the camera is dynamic, the player is
/// controlled and under no control lock, does not have the movement class 4, the
/// zoom timer has run out and the input asks to leave first person, then
/// unless a zoom is requested or the input is blocked: the next zoom by the
/// current one (a sound each; the far zoom only with preset values for it and
/// when it is offered), and the timer is set to 0.4.
///
/// # Panics
///
/// As [`camera_is_dynamic`] and [`set_zoom`].
#[doc(alias = "func_800A4190")]
pub fn zoom_input<
    W: CameraState
        + PlayerWorld
        + PlayerInputWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerEffectsWorld
        + StateMachineWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
) {
    if !(camera_is_dynamic(world, player)
        && world.is_controlled(player)
        && world.control_lock_of(player) == ControlLock::NONE
        && world.movement_class(player) != MovementClass(4)
        && world.step_timer(player, ZOOM_TIMER) == 0.0
        && world.wants(player, Intent::ExitFirstPerson))
    {
        return;
    }
    if control.requested_zoom != 0 || control.input_blocked != 0 {
        return;
    }
    match control.zoom {
        1 => {
            world.play_sound(player, ZOOM_OUT_SOUND, ZOOM_SOUND_PITCH, ZOOM_SOUND_VOLUME);
            set_zoom(world, player, control, 2, true);
        }
        2 => {
            if control.presets[2][0] != 0 && control.no_far_zoom == 0 {
                world.play_sound(player, ZOOM_OUT_SOUND, ZOOM_OUT_PITCH, ZOOM_SOUND_VOLUME);
                set_zoom(world, player, control, 3, true);
            } else {
                world.play_sound(player, ZOOM_IN_SOUND, ZOOM_SOUND_PITCH, ZOOM_SOUND_VOLUME);
                set_zoom(world, player, control, 1, true);
            }
        }
        3 => {
            world.play_sound(player, ZOOM_IN_SOUND, ZOOM_SOUND_PITCH, ZOOM_SOUND_VOLUME);
            set_zoom(world, player, control, 1, true);
        }
        _ => {}
    }
    world.set_step_timer(player, ZOOM_TIMER, ZOOM_PAUSE);
}

/// The kinds of node a camera volume has (the node database's kind byte): the
/// fixed position (1), the static view (2), the dolly (3), the parameters (4)
/// and the spiral (7).
const VOLUME_FIXED_POSITION: u8 = 1;
const VOLUME_STATIC: u8 = 2;
const VOLUME_DOLLY: u8 = 3;
const VOLUME_PARAMETERS: u8 = 4;
const VOLUME_SPIRAL: u8 = 7;

/// The node flags a parameter volume's node tests: the zoom is saved (0x10), the
/// pitch's slope is suppressed (0x40), the turn goes back (0x20), the collision's
/// avoidance is off (0x80), and (for the dolly and the fixed position) the
/// start is left to the node (4).
const NODE_SAVES_ZOOM: NodeFlags = NodeFlags(0x10);
const NODE_SUPPRESSES_SLOPE: NodeFlags = NodeFlags(0x40);
const NODE_TURNS_BACK: NodeFlags = NodeFlags(0x20);
const NODE_DISABLES_AVOIDANCE: NodeFlags = NodeFlags(0x80);
const NODE_LEAVES_START: NodeFlags = NodeFlags(4);

/// The player state traits that make a dolly or fixed-position volume wait for
/// the node's flag (`func_8009CA70`'s mask).
const STATE_WAITS_FOR_NODE: StateTraits = StateTraits(0x4000);

/// A value of the node database's current node that the original reads through
/// an out-pointer into a local of its own: the leaf writes it or leaves the
/// local as it was (`None`), and a local never written is garbage.
fn node_word<T: Copy>(local: &mut Option<T>, answer: Option<T>, what: &str) -> T {
    if answer.is_some() {
        *local = answer;
    }
    local.unwrap_or_else(|| panic!("camera volume: the node has no {what}"))
}

/// The kind of a camera volume's node.
///
/// # Panics
///
/// "camera node database missing" without the database (row PC3), and as
/// [`NodeDatabase::kind_of`].
fn volume_kind<W: CameraState>(world: &W, volume: i32) -> u8 {
    world
        .cameras()
        .nodes
        .as_ref()
        .expect("camera node database missing")
        .kind_of(volume)
}

/// F14 \[fixed\]. The camera volume the player is in (the tracker's set, -1 for
/// none): returns whether a volume's camera mode was started.
///
/// - No volume, a node without a kind, or a loaded parameter volume left: the
///   map's settings (`apply_map_settings`); `false`.
/// - Kind 4, the parameters: the node's zoom, preset, pitch range, flags, sway
///   and roll are loaded (`apply_parameter_volume`); `false`.
/// - Kind 3, the dolly, kind 1, the fixed position and kind 7, the spiral: the
///   dynamic camera takes the mode, the leaf starts it, the control mode is the
///   volume's (4); `true` (the spiral also runs the zoom input).
/// - Kind 2, the static view: the player's view and the dynamic camera are put
///   where the node says; `false`.
///
/// # Panics
///
/// As `volume_kind`; "camera volume: the node has no …" where the original
/// reads a local that the leaf did not write; "static camera volume: the
/// player has no view" (row PC5); the dynamic camera as `dynamic_camera_or_panic`;
/// a zoom outside 0 to 255 of a parameter volume (row PC4, narrowed domain).
#[doc(alias = "func_800A4338")]
pub fn apply_camera_volume<
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + PlayerWorld
        + PlayerInputWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerEffectsWorld
        + StateMachineWorld
        + ViewWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) -> bool {
    let volume = tracker.region_set();
    let found_last_frame = tracker.found_last_frame() != 0;
    // The original reads the kind of the node -1 as well (a byte beside the
    // table) and ignores it.
    let kind = if volume == -1 {
        0
    } else {
        volume_kind(world, volume)
    };
    if volume == -1 || kind == 0 || (control.loaded_volume != 0 && kind != VOLUME_PARAMETERS) {
        apply_map_settings(world, player, control, found_last_frame);
        return false;
    }
    let state = world.current_state(player);
    match kind {
        VOLUME_PARAMETERS => {
            apply_parameter_volume(world, player, control, volume);
            false
        }
        VOLUME_DOLLY => start_volume_mode(
            world,
            player,
            tracker,
            control,
            (volume, state),
            DynamicMode::DOLLY,
            W::start_dolly,
        ),
        VOLUME_FIXED_POSITION => start_volume_mode(
            world,
            player,
            tracker,
            control,
            (volume, state),
            DynamicMode::FIXED_POSITION,
            W::start_fixed_position,
        ),
        VOLUME_STATIC => {
            apply_static_volume(world, player, control, volume);
            false
        }
        VOLUME_SPIRAL => {
            set_dynamic_mode(world, player, DynamicMode::SPIRAL);
            let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
            world.start_spiral(camera, volume);
            set_control_mode(world, player, tracker, control, ControlMode::VOLUME);
            zoom_input(world, player, control);
            true
        }
        _ => false,
    }
}

/// C12, the map's settings (no volume): the zoom the map asks for (5 means no far
/// zoom), the preset 0 with the map's pitch range, the slope, the zoom (the
/// requested one, else the one saved before a parameter volume, else the
/// camera's own distance), then the turn back, the avoidance, the sway and the
/// roll of the map; the parameter volume is no longer loaded.
fn apply_map_settings<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    found_last_frame: bool,
) {
    let settings = current_map_settings(world);
    let mut no_far_zoom = 0;
    control.requested_zoom = settings.zoom_of() as u8;
    if control.requested_zoom == 5 {
        no_far_zoom = 1;
        control.requested_zoom = 0;
    }
    set_preset_words(
        world,
        player,
        control,
        0,
        settings.pitch_range_of(),
        no_far_zoom,
        found_last_frame,
    );
    set_slope_suppressed(world, player, control, settings.slope() as u8);
    if control.requested_zoom != 0 {
        let requested = control.requested_zoom;
        set_zoom(world, player, control, requested, found_last_frame);
    } else if control.loaded_volume != 0 {
        if control.saved_zoom != 0 {
            let saved = control.saved_zoom;
            set_zoom(world, player, control, saved, found_last_frame);
        } else {
            let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
            report_distance(world, camera);
        }
    }
    control.auto_turn_back = settings.turn_back() as u8;
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_avoidance_disabled(settings.avoidance());
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_sway_amount(i32::from(settings.sway_amount()));
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_roll_factor(settings.roll());
    control.loaded_volume = 0;
}

/// C12, a parameter volume (kind 4): loads the node's zoom, preset, pitch range,
/// slope, turn back, avoidance, sway and roll. The zoom the node leaves open
/// becomes the zoom saved before an earlier parameter volume, or 1 when the
/// torpedo's zoom is on; a node that asks for the saving remembers the zoom
/// of the first volume loaded. The control block's loaded volume becomes the
/// node's number plus one.
fn apply_parameter_volume<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    volume: i32,
) {
    let mut no_far_zoom = 0;
    let mut flag_word = None;
    let mut range_word = None;
    world.select_node(volume);
    let mut zoom_word = None;
    let mut zoom = node_word(&mut zoom_word, world.node_zoom_level(), "zoom level");
    let loaded = volume.wrapping_add(1);
    if zoom == 0
        && control.loaded_volume != 0
        && loaded != i32::from(control.loaded_volume)
        && control.saved_zoom != 0
    {
        zoom = i32::from(control.saved_zoom);
    }
    if zoom == 5 {
        no_far_zoom = 1;
        zoom = 0;
    }
    if zoom == 0 && control.zoom == 4 {
        zoom = 1;
    }
    if control.loaded_volume == 0 {
        let saves = node_word(
            &mut flag_word,
            world.node_has_flags(NODE_SAVES_ZOOM).map(i32::from),
            "flags",
        );
        control.saved_zoom = if saves != 0 { control.zoom() } else { 0 };
    }
    if zoom != 0 {
        let zoom = u8::try_from(zoom).expect("camera volume: the zoom is outside 0 to 255");
        set_zoom(world, player, control, zoom, false);
    }
    control.requested_zoom = zoom as u8;
    let pitch_range = node_word(&mut range_word, world.node_pitch_range(), "pitch range");
    let preset = node_word(&mut None, world.node_number(), "number");
    set_preset_words(
        world,
        player,
        control,
        preset,
        pitch_range,
        no_far_zoom,
        false,
    );
    let suppress = node_word(
        &mut flag_word,
        world.node_has_flags(NODE_SUPPRESSES_SLOPE).map(i32::from),
        "flags",
    );
    set_slope_suppressed(world, player, control, suppress as u8);
    control.auto_turn_back = node_word(
        &mut flag_word,
        world.node_has_flags(NODE_TURNS_BACK).map(i32::from),
        "flags",
    ) as u8;
    let avoidance = node_word(
        &mut flag_word,
        world.node_has_flags(NODE_DISABLES_AVOIDANCE).map(i32::from),
        "flags",
    );
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_avoidance_disabled(avoidance);
    let sway = node_word(&mut range_word, world.node_sway_amount(), "sway amount");
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_sway_amount(sway);
    let roll = node_word(&mut None, world.node_roll_factor(), "roll factor");
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    dynamic_of_mut(world, camera).set_roll_factor(roll);
    control.loaded_volume = loaded as u8;
}

/// C12, a dolly or fixed-position volume: unless the player's state waits for
/// the node (the state has the trait 0x4000) and the node does not leave the
/// start to it, the dynamic camera takes the mode, the leaf's start is run on
/// it, and the control mode is the volume's; `true`, else `false`.
fn start_volume_mode<W: CameraState + CameraWorld + PlayerWorld + StateMachineWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
    (volume, state): (i32, PlayerStateId),
    mode: DynamicMode,
    start: fn(&mut W, CameraRef, i32),
) -> bool {
    if world.state_has(player, state, STATE_WAITS_FOR_NODE) {
        world.select_node(volume);
        if !world.node_has_flags(NODE_LEAVES_START).unwrap_or(false) {
            return false;
        }
    }
    set_dynamic_mode(world, player, mode);
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    start(world, camera, volume);
    set_control_mode(world, player, tracker, control, ControlMode::VOLUME);
    true
}

/// C12, a static volume (kind 2): when it is not the one last applied, the
/// player's view takes the node's position and rotation, the dynamic camera is
/// re-seated from it ([`reset_from_camera`]) and the volume is remembered.
fn apply_static_volume<
    W: CameraState + CameraWorld + PlayerWorld + LifecycleWorld + PartyWorld + ViewWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
    volume: i32,
) {
    if volume == i32::from(control.static_volume) {
        return;
    }
    world.select_node(volume);
    let position = world
        .node_position()
        .expect("camera volume: the node has no position");
    let rotation = world
        .node_rotation()
        .expect("camera volume: the node has no rotation");
    let view = player_view(world, player).expect("static camera volume: the player has no view");
    world.set_view_pose(view, &position, &rotation);
    let camera = dynamic_camera_or_panic(world, player, "apply_camera_volume");
    reset_from_camera(world, camera);
    control.static_volume = volume as i16;
}

/// F15 \[fixed\]. The C-button input: the turn back, each frame, when the control
/// block asks for it, or the input's turn (back with R held, else left or right)
/// through [`c_button_turn_if_allowed`] when the camera is dynamic, the player
/// is controlled, under no control lock and the input is not blocked. Returns
/// the turn's answer, 0 for none.
///
/// # Panics
///
/// As [`camera_is_dynamic`]; "c_button_input: the player has no dynamic camera"
/// when a turn is asked for (row PC1).
#[doc(alias = "func_800A4878")]
pub fn c_button_input<
    W: CameraState + PlayerWorld + AppearanceWorld + PartyWorld + PlayerInputWorld + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    control: &PlayerCameraControl,
) -> i32 {
    const TURN_LEFT: i32 = 0;
    const TURN_RIGHT: i32 = 1;
    const TURN_BACK: i32 = 2;
    let turn = |world: &mut W, action: i32| {
        let camera = dynamic_camera_or_panic(world, player, "c_button_input");
        c_button_turn_if_allowed(world, camera, action)
    };
    if control.auto_turn_back != 0 {
        return turn(world, TURN_BACK);
    }
    if !camera_is_dynamic(world, player)
        || world.control_lock_of(player) != ControlLock::NONE
        || !world.is_controlled(player)
        || control.input_blocked != 0
    {
        return 0;
    }
    if world.holds_r(player) {
        return turn(world, TURN_BACK);
    }
    if world.wants(player, Intent::RotateCameraLeft) {
        return turn(world, TURN_LEFT);
    }
    if world.wants(player, Intent::RotateCameraRight) {
        return turn(world, TURN_RIGHT);
    }
    0
}

/// The player transformations whose camera mode is the torpedo's (11) and the
/// sub's (12).
const TRANSFORMATION_TORPEDO: TransformationId = TransformationId(11);
const TRANSFORMATION_SUB: TransformationId = TransformationId(12);

/// The medium class (4c's `MediumClass`) in which the transformation modes run.
const MEDIUM_UNDER_WATER: MediumClass = MediumClass(2);

/// F16 \[fixed\]. The transformation's mode (only under water: the medium class
/// 2): the torpedo's (control mode 7; a saved zoom becomes 4), the sub's (8),
/// else the swim (6); then the C-button and zoom inputs; `true`. `false` when
/// the player is not under water.
///
/// # Panics
///
/// As [`set_control_mode`], [`c_button_input`] and [`zoom_input`].
#[doc(alias = "func_800A4978")]
pub fn transformation_mode<
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + AppearanceWorld
        + PartyWorld
        + PlayerEffectsWorld
        + PlayerInputWorld
        + StateMachineWorld
        + LifecycleWorld
        + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) -> bool {
    if world.medium_class(player) != MEDIUM_UNDER_WATER {
        return false;
    }
    let mode = match world.transformation_of(player) {
        TRANSFORMATION_TORPEDO => {
            if control.saved_zoom != 0 {
                control.saved_zoom = 4;
            }
            ControlMode::TORPEDO
        }
        TRANSFORMATION_SUB => ControlMode::SUB,
        _ => ControlMode::SWIM,
    };
    set_control_mode(world, player, tracker, control, mode);
    c_button_input(world, player, control);
    zoom_input(world, player, control);
    true
}

/// F17 \[fixed\]. The forced mode's frame: unless a camera volume took the
/// camera, the zoom and C-button inputs.
///
/// # Panics
///
/// As [`apply_camera_volume`], [`zoom_input`] and [`c_button_input`].
#[doc(alias = "func_800A4A14")]
pub fn update_forced_mode<
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + PlayerWorld
        + AppearanceWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerEffectsWorld
        + PlayerInputWorld
        + StateMachineWorld
        + ViewWorld
        + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    if !apply_camera_volume(world, player, tracker, control) {
        zoom_input(world, player, control);
        c_button_input(world, player, control);
    }
}

/// F17 \[fixed\]. The state mode's frame: the zoom and C-button inputs \[D: K&R,
/// the player passes through to `zoom_input`\].
///
/// # Panics
///
/// As [`zoom_input`] and [`c_button_input`].
#[doc(alias = "func_800A4A4C")]
pub fn update_state_mode<
    W: CameraState
        + PlayerWorld
        + AppearanceWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerEffectsWorld
        + PlayerInputWorld
        + StateMachineWorld
        + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    control: &mut PlayerCameraControl,
) {
    zoom_input(world, player, control);
    c_button_input(world, player, control);
}

/// F17 \[fixed\]. The follow mode's frame: unless a camera volume or the
/// transformation's mode took the camera, the zoom and C-button inputs and the
/// follow mode.
///
/// # Panics
///
/// As [`apply_camera_volume`], [`transformation_mode`], [`zoom_input`],
/// [`c_button_input`] and [`set_control_mode`].
#[doc(alias = "func_800A4A74")]
pub fn update_follow_mode<
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + PlayerWorld
        + AppearanceWorld
        + LifecycleWorld
        + PartyWorld
        + PlayerEffectsWorld
        + PlayerInputWorld
        + StateMachineWorld
        + ViewWorld
        + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    if !apply_camera_volume(world, player, tracker, control)
        && !transformation_mode(world, player, tracker, control)
    {
        zoom_input(world, player, control);
        c_button_input(world, player, control);
        set_control_mode(world, player, tracker, control, ControlMode::FOLLOW);
    }
}

/// F17 \[fixed\]. The spline mode's frame: when the spline leaf has finished, the
/// follow mode.
///
/// # Panics
///
/// "update_spline_mode: the player has no dynamic camera" (row PC1); as
/// [`set_control_mode`].
#[doc(alias = "func_800A4AD0")]
pub fn update_spline_mode<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    let camera = dynamic_camera_or_panic(world, player, "update_spline_mode");
    if world.spline_finished(camera) {
        set_control_mode(world, player, tracker, control, ControlMode::FOLLOW);
    }
}

/// F18 \[fixed\]. `CameraWorld::update_player_camera` (4c's lifecycle), a frame:
/// the zoom timer steps, the tracker updates when the player is controlled, the
/// tracker's follow switch is off, then the control mode's update runs (4 the
/// camera volume's, which keeps the volume's camera while it holds; 1 the
/// forced, 3 the state's, 5 the spline's, 0 and 9 nothing, any other the forced
/// type or the follow update) and the input is unblocked (not after a held
/// volume).
///
/// # Panics
///
/// As the updates it runs.
#[doc(alias = "func_800A4B08")]
pub fn update_player_camera<
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + PlayerWorld
        + AppearanceWorld
        + PlayerEffectsWorld
        + PlayerInputWorld
        + LifecycleWorld
        + MovementWorld
        + PartyWorld
        + StateMachineWorld
        + ViewWorld
        + SpatialWorld
        + CollisionWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    tracker: &mut RegionTracker,
    control: &mut PlayerCameraControl,
) {
    world.decrement_step_timer(player, ZOOM_TIMER);
    if world.is_controlled(player) {
        update_region_tracker(world, player, tracker);
    }
    tracker.set_always_follow(0);
    match control.mode {
        ControlMode::VOLUME => {
            if apply_camera_volume(world, player, tracker, control) {
                return;
            }
            if control.forced_mode != 0 {
                set_control_mode(world, player, tracker, control, ControlMode::FORCED);
                set_dynamic_mode(world, player, forced_dynamic_mode(control));
            } else {
                set_control_mode(world, player, tracker, control, ControlMode::FOLLOW);
            }
        }
        ControlMode::FORCED => update_forced_mode(world, player, tracker, control),
        ControlMode::STATE => update_state_mode(world, player, control),
        ControlMode::SPLINE => update_spline_mode(world, player, tracker, control),
        ControlMode::OFF | ControlMode::FIRST_PERSON => {}
        _ => {
            if control.forced_mode != 0 {
                set_control_mode(world, player, tracker, control, ControlMode::FORCED);
                set_dynamic_mode(world, player, forced_dynamic_mode(control));
            } else {
                update_follow_mode(world, player, tracker, control);
            }
        }
    }
    control.input_blocked = 0;
}

/// The dynamic mode the player's state forces (the control block's byte).
fn forced_dynamic_mode(control: &PlayerCameraControl) -> DynamicMode {
    DynamicMode(i32::from(control.forced_mode))
}

/// F19 \[fixed\]. The player's view (`func_800A93F8` of the player's slot),
/// `None` when the slot has none.
///
/// # Panics
///
/// "view slot out of range" for a slot outside 0 to 7 (row V1, glitch candidate).
#[doc(alias = "func_800A4C48")]
pub fn player_view<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<ViewHandle> {
    world.cameras().views.view(player.0 as usize)
}

/// F19 \[fixed\]. The pane of the player's view slot (`func_800A940C` of the
/// player's slot) \[D: `func_800A4C68` has no return statement; the lookup's
/// result stays in `$v0`\].
///
/// # Panics
///
/// "view slot out of range" for a slot outside 0 to 7 (row V1, glitch candidate).
#[doc(alias = "func_800A4C68")]
#[doc(alias = "func_800F5ECC")]
pub fn player_pane<W: CameraState>(world: &mut W, player: PlayerSlot) -> i32 {
    world.cameras().views.pane(player.0 as usize)
}

/// F20 \[fixed\]. The position of the player's view (`func_800CA7E4`, the
/// original's out-pointer returned, O6).
///
/// # Panics
///
/// "player_view_position: the player has no view" for a slot without a view
/// (row PC7, glitch candidate), and as [`player_view`].
#[doc(alias = "func_800A4CE8")]
pub fn player_view_position<W: CameraState + ViewWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let view = player_view(world, player).expect("player_view_position: the player has no view");
    world.view_position(view)
}

/// F20 \[fixed\]. The rotation of the player's view (`func_800CA9D8`, the
/// original's out-pointer returned, O6; no caller in the game).
///
/// # Panics
///
/// "player_view_vector: the player has no view" for a slot without a view (row
/// PC7, glitch candidate), and as [`player_view`].
#[doc(alias = "func_800A4D14")]
pub fn player_view_vector<W: CameraState + ViewWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let view = player_view(world, player).expect("player_view_vector: the player has no view");
    world.view_rotation(view)
}

/// F21 \[fixed\]. Whether the player's camera is in the dynamic mode \[D: declared
/// without parameters, the player passes through to `player_camera`\]. Second
/// part of the plan; ported by `rest_camera_player_control_a`, whose zoom and
/// C-button inputs ask it.
///
/// # Panics
///
/// "camera_is_dynamic: the player has no camera" for a slot without a camera (row
/// PC1, glitch candidate), and as [`player_camera`].
#[doc(alias = "func_800A4D40")]
pub fn camera_is_dynamic<W: CameraState>(world: &mut W, player: PlayerSlot) -> bool {
    let camera = player_camera(world, player).expect("camera_is_dynamic: the player has no camera");
    world.cameras().views.slots[usize::from(camera.0)]
        .camera
        .as_ref()
        .expect("camera_is_dynamic: the player has no camera")
        .mode()
        == ControllerMode::DYNAMIC
}

// =================================================================== the zoom presets (1E7F220)

/// The zoom presets of the selected list (`D_801270F0`): the level's list or the
/// default one.
///
/// # Panics
///
/// "zoom preset list not selected" when the selection names no list (row PC2).
fn selected_zoom_presets(cameras: &Cameras) -> &[ZoomPreset] {
    match cameras.selection.zoom_list {
        None => Some(&cameras.zoom_presets.default),
        Some(index) => cameras
            .zoom_presets
            .by_level
            .get(index)
            .map(|(_, list)| list),
    }
    .expect("zoom preset list not selected")
}

/// F26 \[fixed\]. The index of the preset of the current map with the number, or of
/// the list's terminator (the first entry without a map) \[O14: the entry's
/// index\].
///
/// # Panics
///
/// "zoom preset list without a terminator" for a list that ends without one (the
/// original reads on beside the list), and as `selected_zoom_presets`.
#[doc(alias = "func_800A5930")]
pub fn find_zoom_preset<W: CameraState + ManagerWorld>(world: &mut W, preset: i32) -> usize {
    let map = i32::from(world.current_map().0);
    let list = selected_zoom_presets(world.cameras());
    list.iter()
        .position(|entry| {
            entry.map == 0 || (map == i32::from(entry.map) && preset == i32::from(entry.preset))
        })
        .expect("zoom preset list without a terminator")
}

/// F27 \[fixed\]. The preset's nine values widened to words, three zooms of
/// three (near, far, height) \[O6: nine out-pointers, returned\]. A preset
/// the list does not have gives the terminator's values.
///
/// # Panics
///
/// As [`find_zoom_preset`].
#[doc(alias = "func_800A59B8")]
pub fn zoom_preset_values<W: CameraState + ManagerWorld>(
    world: &mut W,
    preset: i32,
) -> [[i32; 3]; 3] {
    let index = find_zoom_preset(world, preset);
    let values = selected_zoom_presets(world.cameras())[index].values;
    let word = |i: usize| i32::from(values[i]);
    [
        [word(0), word(1), word(2)],
        [word(3), word(4), word(5)],
        [word(6), word(7), word(8)],
    ]
}

/// F28 \[fixed\]. The level's list of presets: the last list the table gives the
/// level, or the default list when it gives none.
#[doc(alias = "func_800A5A4C")]
pub fn select_zoom_presets<W: CameraState + ManagerWorld>(world: &mut W) {
    let level = i32::from(world.current_level().0);
    let cameras = world.cameras_mut();
    cameras.selection.zoom_list = cameras
        .zoom_presets
        .by_level
        .iter()
        .rposition(|(table_level, _)| *table_level == level);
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

    /// A world with a controller in the slot of player 2 whose mode is `mode`.
    fn world_with_controller(mode: i16) -> Cameras {
        use crate::subsystems::camera::clip_planes::ClipPlanes;
        use crate::subsystems::camera::controller::{Camera, CameraRequest, ControllerMode};
        let mut world = Cameras::default();
        world.cameras.views.slots[2].camera = Some(Box::new(Camera {
            view: ViewHandle(0),
            dynamic: None,
            fixed: None,
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode: ControllerMode(mode),
            runs: false,
            updating_now: 0,
            player: PlayerSlot(2),
            request: CameraRequest::default(),
        }));
        world
    }

    #[test]
    fn the_camera_is_dynamic_in_the_controller_mode_2() {
        assert!(camera_is_dynamic(
            &mut world_with_controller(2),
            PlayerSlot(2)
        ));
        assert!(!camera_is_dynamic(
            &mut world_with_controller(3),
            PlayerSlot(2)
        ));
        assert!(!camera_is_dynamic(
            &mut world_with_controller(0),
            PlayerSlot(2)
        ));
    }

    #[test]
    #[should_panic(expected = "camera_is_dynamic: the player has no camera")]
    fn a_player_without_a_camera_has_no_mode_to_test() {
        camera_is_dynamic(&mut Cameras::default(), PlayerSlot(2));
    }

    #[test]
    fn the_players_view_is_the_view_of_its_slot() {
        let mut world = Cameras::default();
        assert_eq!(player_view(&mut world, PlayerSlot(1)), None);
        world.cameras.views.slots[1].view = Some(ViewHandle(7));
        assert_eq!(player_view(&mut world, PlayerSlot(1)), Some(ViewHandle(7)));
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn the_view_of_a_slot_beyond_the_eighth_panics() {
        player_view(&mut Cameras::default(), PlayerSlot(8));
    }

    /// Defines the methods of `ViewWorld` that the tests never reach.
    macro_rules! never {
        ($(fn $name:ident($($args:tt)*) $(-> $ret:ty)?;)*) => {
            $(
                #[allow(unused_variables)]
                fn $name($($args)*) $(-> $ret)? {
                    unreachable!(concat!(stringify!($name), " is not called by these tests"))
                }
            )*
        };
    }

    /// A world that has the camera state and a view that answers its own handle
    /// as the position and the rotation (x of the vector).
    #[derive(Default)]
    struct ViewsOnly(Cameras);

    impl CameraState for ViewsOnly {
        fn cameras(&self) -> &crate::subsystems::camera::Cameras {
            &self.0.cameras
        }
        fn cameras_mut(&mut self) -> &mut crate::subsystems::camera::Cameras {
            &mut self.0.cameras
        }
    }

    impl ViewWorld for ViewsOnly {
        fn view_position(&mut self, view: ViewHandle) -> Vec3 {
            Vec3::new(view.0 as f32, 1.0, 2.0)
        }
        fn view_rotation(&mut self, view: ViewHandle) -> Vec3 {
            Vec3::new(view.0 as f32, 3.0, 4.0)
        }
        never! {
        fn camera_grid_position(&mut self) -> bt_core::math::vec3::ShortVec3;
        fn camera_yaw(&mut self) -> f32;
        fn camera_position(&mut self) -> Vec3;
        fn camera_forward(&mut self) -> Vec3;
        fn clip_range(&mut self) -> (f32, f32);
        fn set_clip_range(&mut self, near: f32, far: f32);
        fn view_scale(&mut self) -> f32;
        fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool;
        fn load_perspective(&mut self, list: &mut bt_render::gfx::display_list::DisplayList);
        fn set_camera_position(&mut self, x: f32, y: f32, z: f32);
        fn set_camera_rotation(&mut self, pitch: f32, yaw: f32, roll: f32);
        fn advance_camera(&mut self, distance: f32);
        fn rebuild_camera(&mut self);
        fn create_view(&mut self) -> ViewHandle;
        fn free_view(&mut self, view: ViewHandle);
        fn advance_view(&mut self, view: ViewHandle, amount: f32);
        fn set_view_position(&mut self, view: ViewHandle, position: &Vec3);
        fn set_view_rotation(&mut self, view: ViewHandle, rotation: &Vec3);
        fn set_view_pose(&mut self, view: ViewHandle, position: &Vec3, rotation: &Vec3);
        fn set_view_clip_range(&mut self, view: ViewHandle, near: f32, far: f32);
        fn view_pose(&mut self, view: ViewHandle) -> (Vec3, Vec3);
        fn view_position_and_forward(&mut self, view: ViewHandle) -> (Vec3, Vec3);
        fn view_forward(&mut self, view: ViewHandle) -> Vec3;
        fn view_edge_ray(&mut self, view: ViewHandle, edge: i32) -> Vec3;
        fn view_sphere_visible(&mut self, view: ViewHandle, centre: &Vec3, radius: f32) -> bool;
        fn rebuild_view(&mut self, view: ViewHandle);
        fn copy_view(&mut self, to: ViewHandle, from: ViewHandle);
        fn pane_zoom(&mut self, pane: i32) -> f32;
        fn add_lens_shake(&mut self, pane: i32, first: f32, second: f32);
        fn view_camera_to_world(&mut self, view: ViewHandle) -> bt_core::math::matrix::Mat4;
        }
        fn current_view_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::current_view_rotation is not called by this test world")
        }
        fn current_view_sees_sphere(&mut self, _: &bt_core::math::vec3::Vec3, _: f32) -> bool {
            unreachable!("ViewWorld::current_view_sees_sphere is not called by this test world")
        }
    }

    #[test]
    fn the_players_pane_is_the_pane_of_its_slot() {
        let mut world = Cameras::default();
        world.cameras.views.slots[3].pane = 2;
        assert_eq!(player_pane(&mut world, PlayerSlot(3)), 2);
        assert_eq!(player_pane(&mut world, PlayerSlot(4)), 0);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn the_pane_of_a_slot_beyond_the_eighth_panics() {
        player_pane(&mut Cameras::default(), PlayerSlot(8));
    }

    #[test]
    fn the_views_vectors_are_the_view_readers_answers() {
        let mut world = ViewsOnly::default();
        world.0.cameras.views.slots[1].view = Some(ViewHandle(7));
        assert_eq!(
            player_view_position(&mut world, PlayerSlot(1)),
            Vec3::new(7.0, 1.0, 2.0)
        );
        assert_eq!(
            player_view_vector(&mut world, PlayerSlot(1)),
            Vec3::new(7.0, 3.0, 4.0)
        );
    }

    #[test]
    #[should_panic(expected = "player_view_position: the player has no view")]
    fn the_position_of_a_player_without_a_view_panics() {
        player_view_position(&mut ViewsOnly::default(), PlayerSlot(1));
    }

    #[test]
    #[should_panic(expected = "player_view_vector: the player has no view")]
    fn the_vector_of_a_player_without_a_view_panics() {
        player_view_vector(&mut ViewsOnly::default(), PlayerSlot(1));
    }

    #[test]
    fn the_look_view_is_the_blocks_handle() {
        let mut control = PlayerCameraControl::default();
        assert_eq!(control.look_view(), None);
        control.look_view = Some(ViewHandle(9));
        assert_eq!(control.look_view(), Some(ViewHandle(9)));
    }

    #[test]
    fn the_zoom_is_the_blocks_zoom_byte() {
        let control = PlayerCameraControl {
            zoom: 3,
            ..PlayerCameraControl::default()
        };
        assert_eq!(control.zoom(), 3);
    }

    #[test]
    fn a_node_word_keeps_the_last_value_the_leaf_wrote() {
        let mut local = None;
        assert_eq!(node_word(&mut local, Some(5), "x"), 5);
        assert_eq!(node_word(&mut local, None, "x"), 5);
        assert_eq!(node_word(&mut local, Some(-1), "x"), -1);
    }

    #[test]
    #[should_panic(expected = "camera volume: the node has no zoom level")]
    fn a_node_word_never_written_panics() {
        node_word::<i32>(&mut None, None, "zoom level");
    }

    #[test]
    fn the_forced_dynamic_mode_is_the_blocks_byte() {
        let control = PlayerCameraControl {
            forced_mode: 26,
            ..PlayerCameraControl::default()
        };
        assert_eq!(forced_dynamic_mode(&control), DynamicMode::KAZOOIE_TORPEDO);
    }

    #[test]
    fn the_selected_zoom_list_is_the_levels_or_the_default() {
        let entry = |map| ZoomPreset {
            map,
            ..ZoomPreset::default()
        };
        let mut cameras = crate::subsystems::camera::Cameras::default();
        cameras.zoom_presets.default = vec![entry(0)];
        cameras.zoom_presets.by_level =
            vec![(3, vec![entry(5), entry(0)]), (4, vec![entry(6), entry(0)])];
        assert_eq!(selected_zoom_presets(&cameras)[0].map, 0);
        cameras.selection.zoom_list = Some(1);
        assert_eq!(selected_zoom_presets(&cameras)[0].map, 6);
    }

    #[test]
    #[should_panic(expected = "zoom preset list not selected")]
    fn a_zoom_list_beyond_the_table_panics() {
        let mut cameras = crate::subsystems::camera::Cameras::default();
        cameras.selection.zoom_list = Some(0);
        selected_zoom_presets(&cameras);
    }
}
