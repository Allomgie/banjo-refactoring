//! The screen transition overlay: what one transition object does.
//!
//! Ported from `overlays/gc/transitionDll.c` (decomp `dd255b2`). The objects
//! themselves, their pool and the questions the rest of the game asks of the
//! main transition are in [`super::transition_objects`]; this module holds
//! the behaviour of one object: the start of a transition of some kind, the
//! per-frame update that advances it to the next kind, the descriptor lookups
//! and the state queries.
//!
//! # What a transition is
//!
//! A transition object ([`Transition`], 0x34 bytes in the original) is in one
//! of a few kinds ([`Kind`]): idle, a model held on the screen, a model that
//! zooms in or out (with an animation controller that drives its pose), a
//! full-screen fade to or from black, and a white flash. A kind is started
//! from a descriptor ([`TransitionDescriptor`], 0x14 bytes of the overlay's
//! data): the kind, the kind to go on with when the time is up, the duration,
//! the model, the animation and the scale of the zoom. The per-map table
//! ([`MapTransitions`]) names the descriptor that is the map's entry
//! transition and the one that is its exit transition.
//!
//! # Ported functions
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_gctransitionDll` | [`find_descriptor`] |
//! | `func_8080004C_gctransitionDll` | [`find_map_transitions`] |
//! | `func_808000D8_gctransitionDll` | [`Transition::start`] |
//! | `gctransitionDll_entrypoint_0` | [`Transition::draw`] |
//! | `func_80800098_gctransitionDll` | [`Transition::scale_for_pane`] |
//! | `gctransitionDll_entrypoint_1` | [`Transition::start_entry_transition`] |
//! | `gctransitionDll_entrypoint_2` | [`Transition::is_idle`] |
//! | `gctransitionDll_entrypoint_3` | [`Transition::is_active`] |
//! | `gctransitionDll_entrypoint_4` | [`Transition::covers_screen`] |
//! | `gctransitionDll_entrypoint_5` | [`Transition::start_idle`] |
//! | `gctransitionDll_entrypoint_6` | [`Transition::start_exit_transition`] |
//! | `gctransitionDll_entrypoint_7` | [`Transition::start_listed_transition`] |
//! | `gctransitionDll_entrypoint_8` | [`Transition::init`] |
//! | `gctransitionDll_entrypoint_9` | [`Transition::update`] |
//!
//! # Equivalence decisions
//!
//! - **The tables are arguments.** The descriptors, the list that
//!   `func_808000D8` indexes (the original's `D_80800EA4_gctransitionDll`) and
//!   the per-map table are initialised data of the overlay, that is ROM
//!   content (R-1.10): the functions take them as slices
//!   ([`TransitionData`]) and the repository holds none of their values.
//!   The descriptor table ends with an entry whose id is 0, the per-map table
//!   with an entry whose map is 0; the lookups need that entry in their slice.
//! - **A descriptor that is not found.** `entrypoint_1` and `entrypoint_6`
//!   read the kind of the descriptor they looked up without testing it. A
//!   table that lacks the descriptor makes the original read from address 1
//!   and stop; the port panics. The overlay's own tables name only
//!   descriptors that exist (category A, checked by the specification, whose
//!   per-map table names descriptors of its table).
//! - **The start frees the object.** Starting the idle kind on an object that
//!   is not new releases it from the pool (`func_800C9214`). The overlay
//!   function cannot do that for the pool that owns it, so [`Transition::start`]
//!   and its wrappers return [`Fate::Release`] and the caller (the pool, or
//!   the test) releases the object. In the original the release happens
//!   inside the call, before the update's last statement increments the
//!   object's counter of an object it has just released (a write into a freed
//!   block that no code reads); the port finishes the update first and the
//!   pool releases afterwards, which is the same for every observer.
//! - **Handles.** The animation controllers belong to the animation module
//!   (`bt_render::animation`, not ported yet). A controller is an opaque
//!   non-zero handle here ([`ControllerHandle`], the original's 0 is
//!   `None`), and everything that is done with one goes through
//!   [`TransitionEnvironment`].
//! - **The kind of a start** is an `int` in the original, compared as a
//!   whole word and stored as a byte: [`Transition::start`] takes the `i32`,
//!   compares through [`Kind::exact`] and stores the low byte, so a word
//!   such as 0x101 starts no kind's set-up but leaves [`Kind::IDLE`].
//! - **The environment.** The original calls into the animation controller,
//!   the music tracks, the world, the video interface and the clocks; those
//!   are unported or belong to `bt_platform`, so they are the methods of
//!   [`TransitionEnvironment`], called where and in the order the original
//!   calls them. The music functions of `bt_audio::music::tracks` are among
//!   them: running them for real needs a whole track manager that no case of
//!   this module sets up.
//! - **The 0x1D byte.** `Transition::init` stores the low byte of
//!   `func_800E6A00` (`bt_assets::anim::AnimationSettings::default_mode_flag`),
//!   which runs for real.
//!
//! # The draw
//!
//! [`Transition::draw`] shows one object into the frame's list (Wave 3 tail,
//! 2026-11-15). The kinds that show a model place a camera of their own for
//! it: the draw saves the current view, gives it a fixed place (the origin
//! looking at the model from 300 units, or 350 if an animation controller
//! drives the model) and the overlay's clip range, loads it as the
//! projection, draws and restores the saved view. The fades and the flash
//! draw a tinted rectangle over the active scissor instead.
//!
//! - **The environment of the draw.** What the draw calls is the camera of
//!   the view (`bt_render::camera`), the model settings and the model draw
//!   (`bt_render::model`), the animation controller (`bt_render::animation`),
//!   the asset cache, the screen tint ([`super::tint`]) and the split screen.
//!   They share the frame's matrix stack, pool, fog and list, which a single
//!   `&mut` cannot hand to the draw and to them at once, so the draw takes
//!   them as the methods of [`TransitionRenderer`], called where and in the
//!   order the original calls them. The list is the draw's own argument and
//!   is handed on to the methods that write to it. The original's draw
//!   calls the model draw (`func_800DE448`) without a list: that function
//!   asks `func_800A7180` for the frame's buffers, which are the buffers the
//!   draw was given, so [`TransitionRenderer::draw_model`] gets the list and
//!   an implementation draws into it. The oracle cannot show that the two
//!   are the same buffers (its stub for `func_800A7180` hands out an object
//!   of its own): the order of the model's commands among the draw's own is
//!   an assumption \[A\] there.
//! - **The overlay's data.** The camera's clip range and the two colours the
//!   fades use are initialised data of the overlay (ROM content, R-1.10):
//!   they are the argument [`TransitionDrawData`].
//! - **The raw other-mode words.** The original writes two pairs of words
//!   (`0xE3001201`/`0xE3001801`) that are `gDPSetTextureFilter` and
//!   `gDPSetColorDither`: point sampling and no dither before an animated
//!   model, bilinear sampling and the magic-square dither after it (the end
//!   of the draw after a model that is not held writes the filter only).
//! - **Divisions.** The progress is `time / duration`. A duration of 0 gives
//!   an infinity or a NaN, which the conversions of the fades trap on (the
//!   port panics there, `truncate_to_i32`); the zooms use it as a float. The
//!   game's durations come from its tables and none is 0 \[A\].
//! - **The phase test.** The zoom out's descriptor 0x11 draws nothing for
//!   its first three phases and resets the model settings instead (the
//!   model draw does that after a draw). The original compares the phase as
//!   a signed word; the port too.
//! - **Uninitialised locals.** The original sets `scale` in every path
//!   that reads it; the rotation's roll starts at 0 (the zeroed vector) and
//!   only the zooms change it.
//!
//! # Not ported here
//!
//! Nothing of the overlay is deferred.

use std::num::NonZeroU32;

use bt_assets::anim::AnimationSettings;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::sine_ease_quarter;
use bt_core::math::vec3::Vec3;

use crate::gfx::display_list::{Command, DisplayList};
use crate::gfx::modes::{ColorDither, TextureFilter};

use super::transition_objects::TransitionHandle;

/// The kind of a transition (the byte at +0x1C of the object, and the kind
/// bytes of a descriptor).
///
/// The names say what the draw shows. The tables are ROM content, so any
/// byte must survive: other values occur in no table of the build, and the
/// functions treat them like an unknown kind (the update advances them, the
/// draw shows nothing).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kind(pub u8);

impl Kind {
    /// A new object, before its first start.
    pub const NEW: Kind = Kind(0);
    /// Nothing is shown.
    pub const IDLE: Kind = Kind(1);
    /// A model is held on the screen (the first of two such kinds).
    pub const MODEL_HOLD: Kind = Kind(2);
    /// A full-screen fade from the fade colour (opaque to clear).
    pub const FADE_FROM_BLACK: Kind = Kind(3);
    /// A full-screen fade to the fade colour (clear to opaque).
    pub const FADE_TO_BLACK: Kind = Kind(4);
    /// A model that zooms in, driven by an animation controller.
    pub const ZOOM_IN: Kind = Kind(5);
    /// A model that zooms out, driven by an animation controller.
    pub const ZOOM_OUT: Kind = Kind(6);
    /// A model is held on the screen (the second of two such kinds).
    pub const MODEL_HOLD_AFTER_ZOOM: Kind = Kind(7);
    /// A white flash that holds for half the time and then fades.
    pub const FLASH: Kind = Kind(8);
    /// A fade to white.
    pub const FADE_TO_WHITE: Kind = Kind(9);

    /// The kind a word names, if it is a byte: the original compares the
    /// whole `int` it is given, so a word beyond a byte names no kind.
    pub fn exact(word: i32) -> Option<Kind> {
        u8::try_from(word).ok().map(Kind)
    }

    /// The kind as the `int` the original passes on.
    pub fn word(self) -> i32 {
        i32::from(self.0)
    }
}

/// The handle of an animation controller: an opaque non-zero word of the
/// animation module (`bt_render::animation`, not ported yet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControllerHandle(NonZeroU32);

impl ControllerHandle {
    /// The handle a word holds; `None` for 0.
    pub fn from_word(word: u32) -> Option<ControllerHandle> {
        NonZeroU32::new(word).map(ControllerHandle)
    }

    /// The word of the handle.
    pub fn word(self) -> u32 {
        self.0.get()
    }
}

/// The model the held kinds show: for [`Kind::MODEL_HOLD`].
pub const MODEL_HOLD_ASSET: i32 = 0xB45;
/// The model the held kinds show: for [`Kind::MODEL_HOLD_AFTER_ZOOM`].
pub const MODEL_HOLD_AFTER_ZOOM_ASSET: i32 = 0xB46;

/// The track the zoom in fades its music on.
const ZOOM_IN_TRACK: u32 = 0x1D;
/// The track the zoom out fades its music on.
const ZOOM_OUT_TRACK: u32 = 0x1E;
/// The descriptor id of the zoom out that plays a sound of the audio list
/// instead of a music track.
const SOUND_ZOOM_DESCRIPTOR: u8 = 0xA;
/// The index in the audio list of the sound that zoom plays.
const SOUND_ZOOM_SOUND: i32 = 1;
/// The step of the music fade, in the unit of `fade_track`.
const MUSIC_FADE_STEP: i32 = 0x3E8;
/// The delay of the zoom in's music fade (0x3ECCCCCD as a float).
const ZOOM_IN_FADE_DELAY: f32 = f32::from_bits(0x3ECC_CCCD);
/// The delay of the zoom out's music fade (0x3E4CCCCD as a float).
const ZOOM_OUT_FADE_DELAY: f32 = f32::from_bits(0x3E4C_CCCD);
/// Where in its animation a controller starts for the kinds that do not
/// hide the world (0x3E800000 as a float).
const CONTROLLER_START_TIMER: f32 = 0.25;
/// The playback type every transition's controller gets.
const CONTROLLER_PLAYBACK_TYPE: i32 = 1;
/// How far a zoom turns the model between two of its kinds, in degrees.
const ZOOM_TURN: f32 = 90.0;
/// The turn at which the rotation is wrapped.
const FULL_TURN: f32 = 360.0;
/// How far the draw's camera looks at the model from, without an animation
/// controller.
const CAMERA_DISTANCE: f32 = 300.0;
/// The same with an animation controller, which poses a larger model.
const CAMERA_DISTANCE_ANIMATED: f32 = 350.0;
/// The scale at which the held kinds show their model.
const HELD_MODEL_SCALE: f32 = 1.0;
/// The smallest size a zoom shows its model at (added to the scaled size).
const ZOOM_MIN_SCALE: f32 = 0.1;
/// The share of the pane's aspect ratio that a zoom's size is scaled by
/// (`func_80800098_gctransitionDll`).
const PANE_SCALE_FACTOR: f32 = 0.75;
/// The progress up to which the flash is fully opaque.
const FLASH_HOLD: f32 = 0.5;
/// The length of the progress over which the flash fades out after that.
const FLASH_FADE_LENGTH: f32 = 0.5;
/// What the progress is multiplied by to give the alpha of a fade.
const ALPHA_RANGE: f32 = 255.0;
/// What is added to the alpha of a fade before the conversion truncates it.
const ALPHA_ROUNDING: f32 = 0.5;
/// The descriptor of the zoom in that shows its model at the descriptor's
/// size from the start, without turning it.
const ZOOM_IN_FIXED_SIZE: u8 = 0x10;
/// The descriptors of the zoom in that grow the model without turning it.
const ZOOM_IN_FLAT: [u8; 2] = [0x16, 0x18];
/// The descriptor of the zoom out that shows its model at the descriptor's
/// size, without turning it.
const ZOOM_OUT_FIXED_SIZE: u8 = 0x11;
/// The descriptor of the zoom out that shrinks the model along an eased
/// curve, without turning it.
const ZOOM_OUT_EASED: u8 = 0xA;
/// The descriptors of the zoom out that shrink the model without turning it.
const ZOOM_OUT_FLAT: [u8; 2] = [0x17, 0x19];
/// How many phases of the fixed-size zoom out draw nothing.
const ZOOM_OUT_HIDDEN_PHASES: i32 = 3;

/// A descriptor of a transition: 0x14 bytes of the overlay's data, which
/// [`Transition::start`] copies into the object.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TransitionDescriptor {
    /// The id the descriptor is looked up by; 0 ends the table and, in an
    /// object, says there is no descriptor.
    pub id: u8,
    /// The kind it starts.
    pub kind: Kind,
    /// The kind it goes on with when its time is up.
    pub next_kind: Kind,
    /// The byte after the kinds, which the copy carries along.
    pub padding: u8,
    /// How long it lasts, in seconds.
    pub duration: f32,
    /// The model it shows (0 for none).
    pub model_asset: i32,
    /// The animation of its controller (0 for no controller).
    pub animation: i32,
    /// The size of the zoom's model (for the zoom kinds).
    pub scale: f32,
}

/// One entry of the per-map table: 4 bytes of the overlay's data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapTransitions {
    /// The map; 0 ends the table.
    pub map: u16,
    /// The id of the descriptor that is the map's entry transition.
    pub entry_id: u8,
    /// The id of the descriptor that is the map's exit transition.
    pub exit_id: u8,
}

/// The tables of the overlay, which are ROM content (R-1.10).
#[derive(Debug, Clone, Copy)]
pub struct TransitionData<'a> {
    /// The descriptors, ended by an entry with the id 0
    /// (`D_80800CB0_gctransitionDll`).
    pub descriptors: &'a [TransitionDescriptor],
    /// The descriptors that [`Transition::start_listed_transition`] indexes
    /// (`D_80800EA4_gctransitionDll`).
    pub listed: &'a [TransitionDescriptor],
    /// The per-map table, ended by an entry with the map 0
    /// (`D_8080105C_gctransitionDll`).
    pub maps: &'a [MapTransitions],
}

/// What the caller of a start or an update has to do with the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Fate {
    /// The object stays in the pool.
    Keep,
    /// The object asked to be released from the pool (`func_800C9214`).
    Release,
}

/// What the overlay asks of the rest of the game. The methods stand for
/// functions of other modules; they name the originals and, where those are
/// ported, the Rust item.
///
/// The set-up calls of a controller in [`Transition::start`] (reset,
/// animation, duration, playback type, flag, timer, start) take the handle
/// as [`TransitionEnvironment::new_animation_controller`] gave it, `None`
/// included: the original calls them with a 0 handle too.
pub trait TransitionEnvironment {
    /// The id of the current map: the original's `func_800EA05C`.
    fn current_map(&mut self) -> i32;

    /// The time step in seconds: the original's `func_800D8FF8`
    /// (`bt_core::time`).
    fn frame_delta(&mut self) -> f32;

    /// The time step of the intro's own clock: the original's
    /// `_glintrosyncDll_entrypoint_5`.
    fn intro_sync_delta(&mut self) -> f32;

    /// Makes an animation controller: the original's `func_8008AD80`.
    /// Returns its handle, `None` if there is none.
    fn new_animation_controller(&mut self, kind: i32) -> Option<ControllerHandle>;

    /// Frees a controller: the original's `func_8008ADBC`.
    fn free_animation_controller(&mut self, controller: ControllerHandle);

    /// The original's `anctrl_reset`.
    fn reset_animation_controller(&mut self, controller: Option<ControllerHandle>);

    /// Selects the animation: the original's `anctrl_setIndex`.
    fn set_controller_animation(&mut self, controller: Option<ControllerHandle>, animation: i32);

    /// Sets the duration of the animation in seconds: the original's
    /// `anctrl_setDuration`.
    fn set_controller_duration(&mut self, controller: Option<ControllerHandle>, duration: f32);

    /// Sets the playback type: the original's `anctrl_setPlaybackType`.
    fn set_controller_playback_type(
        &mut self,
        controller: Option<ControllerHandle>,
        playback_type: i32,
    );

    /// The original's `func_8008B188` (a flag of the controller whose
    /// meaning the callers do not show).
    fn set_controller_flag(&mut self, controller: Option<ControllerHandle>, flag: i32);

    /// Sets the position in the animation as a fraction of it: the
    /// original's `func_8008B10C`.
    fn set_controller_timer(&mut self, controller: Option<ControllerHandle>, timer: f32);

    /// The original's `anctrl_start`.
    fn start_controller(&mut self, controller: Option<ControllerHandle>);

    /// Steps the controller by a frame: the original's `func_8008ADE4`.
    fn update_controller(&mut self, controller: ControllerHandle);

    /// Whether the animation has stopped: the original's `anctrl_isStopped`.
    fn controller_is_stopped(&mut self, controller: ControllerHandle) -> bool;

    /// Locks or unlocks the player's control: the original's
    /// `func_80090684`.
    fn set_player_control_locked(&mut self, locked: bool);

    /// Switches the world's update on or off: the original's
    /// `func_800EA334`.
    fn set_world_update_enabled(&mut self, enabled: bool);

    /// Switches the world's drawing on or off: the original's
    /// `func_800EA34C`.
    fn set_world_draw_enabled(&mut self, enabled: bool);

    /// Runs one tick of the world: the original's `func_800EA170`. The only
    /// call is behind a branch of [`Transition::update`] that never runs (see
    /// there), as in the original; nothing relies on it.
    fn run_world_tick(&mut self);

    /// Blanks or unblanks the video output: the original's `osViBlack`.
    fn set_screen_blank(&mut self, blank: bool);

    /// Starts a music track if its slot is free: the original's
    /// `func_800FC6B0` (`bt_audio::music::tracks::TrackManager::start_track_if_free`).
    fn start_track_if_free(&mut self, track: u32);

    /// Fades a track: the original's `func_800FCB54`
    /// (`TrackManager::fade_track`).
    fn fade_track(&mut self, track: i32, volume: i32, step: i32, delay: f32);

    /// Stops a track when its volume is at zero: the original's
    /// `func_800FCA90` (`TrackManager::stop_track_at_zero`).
    fn stop_track_at_zero(&mut self, track: u32);

    /// Resets the track's pairs: the original's `func_800FC8EC`
    /// (`TrackManager::reset_pairs`).
    fn reset_track_pairs(&mut self, track: i32);

    /// Plays a sound of the audio list: the original's
    /// `_gcaudiolist_entrypoint_0`.
    fn play_listed_sound(&mut self, index: i32);

    /// The original's `heap_free` of an object's block, called when the pool
    /// releases it, with the object as the block last held it (the original
    /// does not change a freed block). A game has nothing to do here (the
    /// pool drops the object), so the method does nothing unless an observer
    /// overrides it: the verification records which blocks are freed, in
    /// what order and with what contents.
    fn free_block(&mut self, block: TransitionHandle, last_contents: &Transition) {
        let _ = (block, last_contents);
    }
}

/// The data of the overlay that the draw reads: ROM content (R-1.10), so the
/// draw takes it as an argument and the repository holds none of its
/// values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransitionDrawData {
    /// The near distance of the draw's camera (`D_808010E4_gctransitionDll`).
    pub clip_near: f32,
    /// The far distance of the draw's camera (`D_808010E8_gctransitionDll`).
    pub clip_far: f32,
    /// The colour of the fades from and to black (`D_808010D8_gctransitionDll`,
    /// three channels).
    pub fade_color: [i32; 3],
    /// The colour of the flash and the fade to white
    /// (`D_808010CC_gctransitionDll`, three channels).
    pub flash_color: [i32; 3],
}

/// The split screen as the pane scale sees it.
pub trait PaneAspect {
    /// The aspect ratio of a pane: the original's `func_800A8AF0`
    /// (`bt_render::gfx::split_screen::SplitScreen::aspect_ratio`).
    fn pane_aspect_ratio(&mut self, pane: i32) -> f32;
}

/// What the draw asks of the rest of the renderer: the camera, the model
/// settings and draw, the animation controller, the asset cache, the tint
/// and the split screen ([`PaneAspect`]). The methods stand for functions of other modules;
/// they name the originals and, where those are ported, the Rust item. The
/// frame's matrix stack, matrix pool and fog are the implementation's: the
/// draw only passes the list on to the methods that write into it.
pub trait TransitionRenderer: PaneAspect {
    /// A model of the asset cache, as `func_800D674C` returns it.
    type Model: Copy;

    /// Saves a copy of the current view: the original's `func_800E41CC`
    /// (`bt_render::camera::current::ViewContext::save`).
    fn save_camera(&mut self);

    /// Copies the saved view back into the current view: the original's
    /// `func_800E4208` (`ViewContext::restore`).
    fn restore_camera(&mut self);

    /// Sets the near and the far distance of the current view: the
    /// original's `func_800E3C8C` (`View::set_clip_range`).
    fn set_camera_clip_range(&mut self, near: f32, far: f32);

    /// Sets the position of the current view: the original's `func_800E3BAC`
    /// (`View::set_position_from`).
    fn set_camera_position(&mut self, position: &Vec3);

    /// Sets the rotation of the current view: the original's `func_800E3C30`
    /// (`View::set_rotation_from`).
    fn set_camera_rotation(&mut self, rotation: &Vec3);

    /// Derives everything that depends on the current view's position and
    /// rotation: the original's `func_800E3CE8` (`View::rebuild`).
    fn rebuild_camera(&mut self);

    /// Loads the current view as the projection into the list: the original's
    /// `func_800E44FC` (`ViewContext::load_perspective`).
    fn load_camera(&mut self, list: &mut DisplayList);

    /// Evaluates the animation of a controller into its pose: the original's
    /// `func_8008B304` (`AnimationController::evaluate`).
    fn evaluate_controller(&mut self, controller: ControllerHandle);

    /// The pose of a controller, as the word the model settings take for the
    /// pose variant: the original's `func_8008B4D4`
    /// (`AnimationController::current_pose`).
    fn controller_pose(&mut self, controller: ControllerHandle) -> i32;

    /// Sets the pose variant of the next model draw: the original's
    /// `func_800DF41C` (`DrawSettings::set_bone_matrix_variant`).
    fn set_bone_matrix_variant(&mut self, variant: i32);

    /// Sets the render mode of the next model draw: the original's
    /// `func_800DF830` (`DrawSettings::set_render_mode`).
    fn set_render_mode(&mut self, mode: i32);

    /// Resets the settings of the model draw, as a draw does after itself:
    /// the original's `func_800DE318` (`DrawSettings::reset`).
    fn reset_model_settings(&mut self);

    /// Loads (or finds) the model of an asset: the original's `func_800D674C`.
    fn load_model(&mut self, asset: i32) -> Self::Model;

    /// Draws a model into the list: the original's `func_800DE448`
    /// (`bt_render::model::draw::ModelDraw::draw`, with no extra transform).
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: Self::Model,
    );

    /// Tints the active scissor: the original's `func_800B99CC`
    /// ([`super::tint::tint_active_scissor`]).
    fn tint(&mut self, list: &mut DisplayList, alpha: i32, color: [i32; 3]);
}

/// The object of a transition (0x34 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transition {
    /// The id the pool finds it by (+0x00); id 4 is the main transition.
    pub id: i32,
    /// How many times it has been drawn since the last start (+0x04).
    pub frames: i32,
    /// The descriptor of the running kind (+0x08, 0x14 bytes). Its `id` is 0
    /// when the kind was started without a descriptor.
    pub descriptor: TransitionDescriptor,
    /// The running kind (+0x1C).
    pub kind: Kind,
    /// Whether the time step comes from the intro's clock (+0x1D).
    pub use_intro_clock: u8,
    /// The model the draw shows (+0x20).
    pub model_asset: i32,
    /// The turn of the zoom's model in degrees (+0x24).
    pub rotation: f32,
    /// The time since the start in seconds (+0x28).
    pub time: f32,
    /// The handle of the animation controller (+0x2C).
    pub controller: Option<ControllerHandle>,
    /// How many updates have run since the start (+0x30).
    pub phase: u32,
}

/// Finds the descriptor with the given id.
///
/// The table ends with an entry whose id is 0; an id that no entry has,
/// including 0, finds nothing.
#[doc(alias = "func_80800000_gctransitionDll")]
pub fn find_descriptor(
    descriptors: &[TransitionDescriptor],
    id: i32,
) -> Option<&TransitionDescriptor> {
    descriptors
        .iter()
        .take_while(|entry| entry.id != 0)
        .find(|entry| i32::from(entry.id) == id)
}

/// Finds the entry of the per-map table for a map. A map that the table does
/// not name gets the entry that ends the table, whose transitions are the
/// default.
///
/// # Panics
///
/// If the table has no entry that ends it.
#[doc(alias = "func_8080004C_gctransitionDll")]
pub fn find_map_transitions(maps: &[MapTransitions], map: u32) -> &MapTransitions {
    maps.iter()
        .find(|entry| entry.map == 0 || u32::from(entry.map) == map)
        .expect("the per-map table of the transitions has no entry that ends it")
}

impl Transition {
    /// Initialises a new object with its id and starts the idle kind.
    ///
    /// The original's `heap_alloc` and `bzero` come before it, in the pool
    /// (a new object is `Transition::default()`).
    #[doc(alias = "gctransitionDll_entrypoint_8")]
    pub fn init(
        &mut self,
        id: i32,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        self.descriptor.id = 0;
        self.model_asset = 0;
        self.id = id;
        self.kind = Kind::NEW;
        self.rotation = 0.0;
        self.use_intro_clock = settings.default_mode_flag() as u8;
        self.start(Kind::IDLE.word(), None, env)
    }

    /// Starts a transition of the given kind, from a descriptor or without
    /// one.
    ///
    /// Frees the controller of the transition that was running, takes the
    /// descriptor over, makes and starts a controller if the descriptor has
    /// an animation, fades the music of the zoom kinds, and sets the kind.
    /// Starting the idle kind on an object that is not new asks for its
    /// release and changes nothing more.
    ///
    /// `kind` is the original's `int`: it is compared as a whole word
    /// ([`Kind::exact`]) and stored as its low byte.
    #[doc(alias = "func_808000D8_gctransitionDll")]
    pub fn start(
        &mut self,
        kind: i32,
        entry: Option<&TransitionDescriptor>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let named = Kind::exact(kind);
        if let Some(controller) = self.controller.take() {
            env.free_animation_controller(controller);
        }
        self.frames = 0;
        self.time = 0.0;
        match entry {
            Some(entry) => self.descriptor = *entry,
            None => self.descriptor.id = 0,
        }
        match named {
            Some(Kind::MODEL_HOLD) => self.model_asset = MODEL_HOLD_ASSET,
            Some(Kind::MODEL_HOLD_AFTER_ZOOM) => self.model_asset = MODEL_HOLD_AFTER_ZOOM_ASSET,
            _ => {
                if let Some(entry) = entry
                    && entry.model_asset != 0
                {
                    self.model_asset = entry.model_asset;
                }
            }
        }
        if let Some(entry) = entry
            && entry.animation != 0
        {
            let controller = env.new_animation_controller(0);
            self.controller = controller;
            env.reset_animation_controller(controller);
            env.set_controller_animation(controller, entry.animation);
            env.set_controller_duration(controller, entry.duration);
            env.set_controller_playback_type(controller, CONTROLLER_PLAYBACK_TYPE);
            if named == Some(Kind::ZOOM_OUT) {
                env.set_controller_flag(controller, 0);
                env.set_player_control_locked(true);
                env.set_world_update_enabled(false);
            } else {
                env.set_screen_blank(true);
                env.set_controller_timer(controller, CONTROLLER_START_TIMER);
            }
            env.start_controller(controller);
        }
        match named {
            Some(Kind::ZOOM_IN) => Self::fade_music(env, ZOOM_IN_TRACK, ZOOM_IN_FADE_DELAY),
            Some(Kind::ZOOM_OUT) => {
                if self.descriptor.id == SOUND_ZOOM_DESCRIPTOR {
                    env.play_listed_sound(SOUND_ZOOM_SOUND);
                } else {
                    Self::fade_music(env, ZOOM_OUT_TRACK, ZOOM_OUT_FADE_DELAY);
                }
            }
            Some(Kind::IDLE) if self.kind != Kind::NEW => return Fate::Release,
            _ => {}
        }
        self.phase = 0;
        self.kind = Kind(kind as u8);
        Fate::Keep
    }

    /// The music of a zoom: the track starts if it is free, fades to
    /// nothing, stops when it is silent and gets its pairs reset.
    fn fade_music(env: &mut impl TransitionEnvironment, track: u32, delay: f32) {
        env.start_track_if_free(track);
        env.fade_track(track as i32, 0, MUSIC_FADE_STEP, delay);
        env.stop_track_at_zero(track);
        env.reset_track_pairs(track as i32);
    }

    /// Starts the entry transition of the current map.
    ///
    /// # Panics
    ///
    /// If the per-map table names a descriptor that the table lacks.
    #[doc(alias = "gctransitionDll_entrypoint_1")]
    pub fn start_entry_transition(
        &mut self,
        data: &TransitionData<'_>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let map = env.current_map() as u32;
        let id = find_map_transitions(data.maps, map).entry_id;
        self.start_by_id(id, data, env)
    }

    /// Starts the descriptor with the id, at its own kind (the common part of
    /// the entry and the exit transitions).
    fn start_by_id(
        &mut self,
        id: u8,
        data: &TransitionData<'_>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let entry = find_descriptor(data.descriptors, i32::from(id))
            .expect("the per-map table names a descriptor that exists");
        self.start(entry.kind.word(), Some(entry), env)
    }

    /// Whether the transition is idle.
    #[doc(alias = "gctransitionDll_entrypoint_2")]
    pub fn is_idle(&self) -> bool {
        self.kind == Kind::IDLE
    }

    /// Whether the transition is running something other than idle.
    #[doc(alias = "gctransitionDll_entrypoint_3")]
    pub fn is_active(&self) -> bool {
        self.kind != Kind::IDLE
    }

    /// Whether the transition hides the world: a fade to black, the zoom out
    /// and the fade to white always, the held models for their first two
    /// frames. The zoom in does not.
    #[doc(alias = "gctransitionDll_entrypoint_4")]
    pub fn covers_screen(&self) -> bool {
        match self.kind {
            Kind::FADE_TO_BLACK | Kind::ZOOM_OUT | Kind::FADE_TO_WHITE => true,
            Kind::MODEL_HOLD | Kind::MODEL_HOLD_AFTER_ZOOM => self.frames < 2,
            _ => false,
        }
    }

    /// Starts the idle kind.
    #[doc(alias = "gctransitionDll_entrypoint_5")]
    pub fn start_idle(&mut self, env: &mut impl TransitionEnvironment) -> Fate {
        self.start(Kind::IDLE.word(), None, env)
    }

    /// Starts the exit transition of the current map.
    ///
    /// # Panics
    ///
    /// If the per-map table names a descriptor that the table lacks.
    #[doc(alias = "gctransitionDll_entrypoint_6")]
    pub fn start_exit_transition(
        &mut self,
        data: &TransitionData<'_>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let map = env.current_map() as u32;
        let id = find_map_transitions(data.maps, map).exit_id;
        self.start_by_id(id, data, env)
    }

    /// Starts the transition that is `index` in the list of descriptors.
    ///
    /// # Panics
    ///
    /// If the list has no such descriptor.
    #[doc(alias = "gctransitionDll_entrypoint_7")]
    pub fn start_listed_transition(
        &mut self,
        data: &TransitionData<'_>,
        index: i32,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let entry = usize::try_from(index)
            .ok()
            .and_then(|index| data.listed.get(index))
            .expect("the index names a descriptor of the list");
        self.start(entry.kind.word(), Some(entry), env)
    }

    /// Advances the transition by a frame.
    ///
    /// A transition with a descriptor adds the time step to its time (a
    /// controller drives it instead during its first phases, see below) and,
    /// when the time is up or the controller has stopped, goes on to the
    /// descriptor's next kind. The zooms turn their model by a quarter turn
    /// at that point. With a controller, the phases of the first updates
    /// switch the world's update and drawing off and the video output on.
    #[doc(alias = "gctransitionDll_entrypoint_9")]
    pub fn update(&mut self, env: &mut impl TransitionEnvironment) -> Fate {
        let mut fate = Fate::Keep;
        let delta = if self.use_intro_clock != 0 {
            env.intro_sync_delta()
        } else {
            env.frame_delta()
        };
        if self.descriptor.id != 0 {
            if let Some(controller) = self.controller {
                env.update_controller(controller);
                if self.kind == Kind::ZOOM_IN {
                    match self.phase {
                        0 | 3 => {}
                        1 => {
                            env.set_player_control_locked(true);
                            env.set_world_update_enabled(false);
                        }
                        2 => env.set_world_draw_enabled(false),
                        4 => env.set_screen_blank(false),
                        _ => self.time += delta,
                    }
                } else {
                    match self.phase {
                        0 | 1 => {}
                        2 => env.set_world_draw_enabled(false),
                        _ => self.time += delta,
                    }
                }
            } else {
                self.time += delta;
            }
            if self.descriptor.duration < self.time
                || self
                    .controller
                    .is_some_and(|controller| env.controller_is_stopped(controller))
            {
                // The original sets the time to the duration here; the start
                // below sets it to 0 before anything reads it.
                if matches!(self.kind, Kind::ZOOM_IN | Kind::ZOOM_OUT) {
                    self.rotation -= ZOOM_TURN;
                    if self.rotation < -FULL_TURN {
                        self.rotation += FULL_TURN;
                    }
                    if self.rotation > FULL_TURN {
                        self.rotation -= FULL_TURN;
                    }
                }
                fate = self.start(self.descriptor.next_kind.word(), None, env);
                // The original's `if (self->anctrl) func_800EA170();`. A start
                // without a descriptor has just freed the controller, so the
                // tick never runs; the branch is kept as the original has it.
                if self.controller.is_some() {
                    env.run_world_tick();
                }
            }
            self.phase = self.phase.wrapping_add(1);
        }
        fate
    }

    /// Scales the size of a zoom by the aspect ratio of the pane the
    /// transition is drawn for (the object's id is the pane): the size times
    /// three quarters of the ratio.
    #[doc(alias = "func_80800098_gctransitionDll")]
    pub fn scale_for_pane(&self, scale: f32, panes: &mut impl PaneAspect) -> f32 {
        scale * (panes.pane_aspect_ratio(self.id) * PANE_SCALE_FACTOR)
    }

    /// Draws the transition into the list: counts the frame and, unless the
    /// transition is idle, shows what its kind shows.
    ///
    /// The model kinds put the draw's own camera in place of the current
    /// view for the model (see the module doc) and restore the view after
    /// it; the fades and the flash tint the active scissor.
    ///
    /// # Panics
    ///
    /// Where the console stops: the conversion of a fade's alpha when the
    /// progress is not finite or out of range, and as the methods of
    /// `renderer` and [`sine_ease_quarter`].
    #[doc(alias = "gctransitionDll_entrypoint_0")]
    pub fn draw<R: TransitionRenderer>(
        &mut self,
        data: &TransitionDrawData,
        list: &mut DisplayList,
        renderer: &mut R,
    ) {
        self.frames = self.frames.wrapping_add(1);
        if self.kind == Kind::IDLE {
            return;
        }

        renderer.save_camera();
        let distance = if self.controller.is_some() {
            CAMERA_DISTANCE_ANIMATED
        } else {
            CAMERA_DISTANCE
        };
        let camera_position = Vec3::new(0.0, 0.0, distance);
        let mut model_rotation = Vec3::ZERO;
        renderer.set_camera_clip_range(data.clip_near, data.clip_far);
        renderer.set_camera_position(&camera_position);
        renderer.set_camera_rotation(&model_rotation);
        renderer.rebuild_camera();
        renderer.load_camera(list);
        let model_position = Vec3::ZERO;

        if let Some(controller) = self.controller {
            list.push(Command::SetTextureFilter(TextureFilter::Point));
            list.push(Command::SetColorDither(ColorDither::Disabled));
            renderer.evaluate_controller(controller);
            let pose = renderer.controller_pose(controller);
            renderer.set_bone_matrix_variant(pose);
        }
        renderer.set_render_mode(0);

        if matches!(self.kind, Kind::MODEL_HOLD | Kind::MODEL_HOLD_AFTER_ZOOM) {
            let model = renderer.load_model(self.model_asset);
            renderer.draw_model(
                list,
                &model_position,
                &model_rotation,
                HELD_MODEL_SCALE,
                model,
            );
            if self.controller.is_some() {
                list.push(Command::SetTextureFilter(TextureFilter::Bilerp));
                list.push(Command::SetColorDither(ColorDither::MagicSquare));
            }
            renderer.restore_camera();
            return;
        }

        let mut progress = self.time / self.descriptor.duration;
        let id = self.descriptor.id;
        let size = self.descriptor.scale;
        match self.kind {
            Kind::ZOOM_IN => {
                let mut scale = match id {
                    ZOOM_IN_FIXED_SIZE => size,
                    id if ZOOM_IN_FLAT.contains(&id) => {
                        model_rotation.z = 0.0;
                        size * progress + ZOOM_MIN_SCALE
                    }
                    _ => {
                        model_rotation.z = self.rotation - ZOOM_TURN * progress;
                        size * progress + ZOOM_MIN_SCALE
                    }
                };
                scale = self.scale_for_pane(scale, renderer);
                let model = renderer.load_model(self.model_asset);
                renderer.draw_model(list, &model_position, &model_rotation, scale, model);
            }
            Kind::ZOOM_OUT => {
                let scale = match id {
                    ZOOM_OUT_FIXED_SIZE => size,
                    ZOOM_OUT_EASED => {
                        model_rotation.z = 0.0;
                        progress = sine_ease_quarter(progress);
                        (1.0 - progress) * size + ZOOM_MIN_SCALE
                    }
                    id if ZOOM_OUT_FLAT.contains(&id) => {
                        model_rotation.z = 0.0;
                        (1.0 - progress) * size + ZOOM_MIN_SCALE
                    }
                    _ => {
                        model_rotation.z = self.rotation - ZOOM_TURN * progress;
                        (1.0 - progress) * size + ZOOM_MIN_SCALE
                    }
                };
                // The original compares the phase as a signed word.
                if (self.phase as i32) >= ZOOM_OUT_HIDDEN_PHASES || id != ZOOM_OUT_FIXED_SIZE {
                    let scale = self.scale_for_pane(scale, renderer);
                    let model = renderer.load_model(self.model_asset);
                    renderer.draw_model(list, &model_position, &model_rotation, scale, model);
                } else {
                    renderer.reset_model_settings();
                }
            }
            Kind::FADE_FROM_BLACK => {
                let alpha = fade_alpha(1.0 - progress);
                renderer.tint(list, alpha, data.fade_color);
            }
            Kind::FADE_TO_BLACK => {
                let alpha = fade_alpha(progress);
                renderer.tint(list, alpha, data.fade_color);
            }
            Kind::FLASH => {
                progress = if progress <= FLASH_HOLD {
                    1.0
                } else {
                    1.0 - (progress - FLASH_HOLD) / FLASH_FADE_LENGTH
                };
                renderer.tint(list, fade_alpha(progress), data.flash_color);
            }
            Kind::FADE_TO_WHITE => {
                renderer.tint(list, fade_alpha(progress), data.flash_color);
            }
            _ => {}
        }
        if self.controller.is_some() {
            list.push(Command::SetTextureFilter(TextureFilter::Bilerp));
        }
        renderer.restore_camera();
    }
}

/// The alpha of a fade at a progress: the progress times 255, rounded half
/// up (the original adds 0.5 and truncates).
///
/// # Panics
///
/// Where the console stops on the conversion.
fn fade_alpha(progress: f32) -> i32 {
    truncate_to_i32(progress * ALPHA_RANGE + ALPHA_ROUNDING)
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// A renderer that records the calls the draw makes, in order.
    #[derive(Default)]
    pub struct Drawn {
        pub calls: Vec<String>,
        pub aspect: f32,
        pub pose: i32,
    }

    impl super::super::transition_objects::PaneStepper for Drawn {
        fn step_to_next_pane(&mut self, list: &mut DisplayList, start: Option<usize>) -> bool {
            self.calls.push(format!("step {start:?} at {}", list.len()));
            true
        }
        fn bind_full_screen_pane(&mut self, list: &mut DisplayList) {
            self.calls.push(format!("bind at {}", list.len()));
        }
    }

    impl PaneAspect for Drawn {
        fn pane_aspect_ratio(&mut self, pane: i32) -> f32 {
            self.calls.push(format!("aspect {pane}"));
            self.aspect
        }
    }

    impl TransitionRenderer for Drawn {
        type Model = i32;

        fn save_camera(&mut self) {
            self.calls.push("save".into());
        }
        fn restore_camera(&mut self) {
            self.calls.push("restore".into());
        }
        fn set_camera_clip_range(&mut self, near: f32, far: f32) {
            self.calls.push(format!("clip {near} {far}"));
        }
        fn set_camera_position(&mut self, position: &Vec3) {
            self.calls.push(format!(
                "position {} {} {}",
                position.x, position.y, position.z
            ));
        }
        fn set_camera_rotation(&mut self, rotation: &Vec3) {
            self.calls.push(format!(
                "rotation {} {} {}",
                rotation.x, rotation.y, rotation.z
            ));
        }
        fn rebuild_camera(&mut self) {
            self.calls.push("rebuild".into());
        }
        fn load_camera(&mut self, list: &mut DisplayList) {
            self.calls.push(format!("load camera at {}", list.len()));
        }
        fn evaluate_controller(&mut self, controller: ControllerHandle) {
            self.calls.push(format!("evaluate {}", controller.word()));
        }
        fn controller_pose(&mut self, controller: ControllerHandle) -> i32 {
            self.calls.push(format!("pose {}", controller.word()));
            self.pose
        }
        fn set_bone_matrix_variant(&mut self, variant: i32) {
            self.calls.push(format!("variant {variant}"));
        }
        fn set_render_mode(&mut self, mode: i32) {
            self.calls.push(format!("mode {mode}"));
        }
        fn reset_model_settings(&mut self) {
            self.calls.push("reset".into());
        }
        fn load_model(&mut self, asset: i32) -> i32 {
            self.calls.push(format!("load {asset}"));
            asset
        }
        fn draw_model(
            &mut self,
            list: &mut DisplayList,
            position: &Vec3,
            rotation: &Vec3,
            scale: f32,
            model: i32,
        ) {
            self.calls.push(format!(
                "draw at {} ({} {} {}) ({} {} {}) {scale} {model}",
                list.len(),
                position.x,
                position.y,
                position.z,
                rotation.x,
                rotation.y,
                rotation.z
            ));
        }
        fn tint(&mut self, list: &mut DisplayList, alpha: i32, color: [i32; 3]) {
            self.calls
                .push(format!("tint at {} {alpha} {color:?}", list.len()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::Drawn;
    use super::*;

    #[derive(Default)]
    struct Recorder {
        calls: Vec<String>,
        map: i32,
        controller: Option<ControllerHandle>,
        stopped: bool,
    }

    impl TransitionEnvironment for Recorder {
        fn current_map(&mut self) -> i32 {
            self.map
        }
        fn frame_delta(&mut self) -> f32 {
            0.5
        }
        fn intro_sync_delta(&mut self) -> f32 {
            0.25
        }
        fn new_animation_controller(&mut self, kind: i32) -> Option<ControllerHandle> {
            self.calls.push(format!("new {kind}"));
            self.controller
        }
        fn free_animation_controller(&mut self, controller: ControllerHandle) {
            self.calls.push(format!("free {}", controller.word()));
        }
        fn reset_animation_controller(&mut self, _: Option<ControllerHandle>) {
            self.calls.push("reset".into());
        }
        fn set_controller_animation(&mut self, _: Option<ControllerHandle>, animation: i32) {
            self.calls.push(format!("animation {animation}"));
        }
        fn set_controller_duration(&mut self, _: Option<ControllerHandle>, duration: f32) {
            self.calls.push(format!("duration {duration}"));
        }
        fn set_controller_playback_type(
            &mut self,
            _: Option<ControllerHandle>,
            playback_type: i32,
        ) {
            self.calls.push(format!("playback {playback_type}"));
        }
        fn set_controller_flag(&mut self, _: Option<ControllerHandle>, flag: i32) {
            self.calls.push(format!("flag {flag}"));
        }
        fn set_controller_timer(&mut self, _: Option<ControllerHandle>, timer: f32) {
            self.calls.push(format!("timer {timer}"));
        }
        fn start_controller(&mut self, _: Option<ControllerHandle>) {
            self.calls.push("start".into());
        }
        fn update_controller(&mut self, _: ControllerHandle) {
            self.calls.push("update".into());
        }
        fn controller_is_stopped(&mut self, _: ControllerHandle) -> bool {
            self.stopped
        }
        fn set_player_control_locked(&mut self, locked: bool) {
            self.calls.push(format!("lock {locked}"));
        }
        fn set_world_update_enabled(&mut self, enabled: bool) {
            self.calls.push(format!("world update {enabled}"));
        }
        fn set_world_draw_enabled(&mut self, enabled: bool) {
            self.calls.push(format!("world draw {enabled}"));
        }
        fn run_world_tick(&mut self) {
            self.calls.push("tick".into());
        }
        fn set_screen_blank(&mut self, blank: bool) {
            self.calls.push(format!("blank {blank}"));
        }
        fn start_track_if_free(&mut self, track: u32) {
            self.calls.push(format!("track {track}"));
        }
        fn fade_track(&mut self, track: i32, volume: i32, step: i32, _: f32) {
            self.calls.push(format!("fade {track} {volume} {step}"));
        }
        fn stop_track_at_zero(&mut self, track: u32) {
            self.calls.push(format!("stop {track}"));
        }
        fn reset_track_pairs(&mut self, track: i32) {
            self.calls.push(format!("pairs {track}"));
        }
        fn play_listed_sound(&mut self, index: i32) {
            self.calls.push(format!("sound {index}"));
        }
    }

    fn descriptor(id: u8, kind: Kind, next_kind: Kind, duration: f32) -> TransitionDescriptor {
        TransitionDescriptor {
            id,
            kind,
            next_kind,
            duration,
            ..TransitionDescriptor::default()
        }
    }

    #[test]
    fn descriptors_are_found_until_the_end_entry() {
        let table = [
            descriptor(3, Kind::ZOOM_IN, Kind::IDLE, 1.0),
            descriptor(7, Kind::ZOOM_OUT, Kind::IDLE, 1.0),
            descriptor(0, Kind::NEW, Kind::NEW, 0.0),
            descriptor(9, Kind::FADE_TO_WHITE, Kind::FADE_TO_WHITE, 9.0),
        ];
        assert_eq!(
            find_descriptor(&table, 7).map(|d| d.kind),
            Some(Kind::ZOOM_OUT)
        );
        assert_eq!(find_descriptor(&table, 9), None);
        assert_eq!(find_descriptor(&table, 0), None);
        assert_eq!(find_descriptor(&table, 0x103), None);
    }

    #[test]
    fn unknown_maps_get_the_ending_entry() {
        let maps = [
            MapTransitions {
                map: 4,
                entry_id: 1,
                exit_id: 2,
            },
            MapTransitions {
                map: 0,
                entry_id: 5,
                exit_id: 6,
            },
        ];
        assert_eq!(find_map_transitions(&maps, 4).entry_id, 1);
        assert_eq!(find_map_transitions(&maps, 9).exit_id, 6);
    }

    #[test]
    fn a_new_object_starts_idle_and_is_not_released() {
        let mut env = Recorder::default();
        let mut object = Transition::default();
        assert_eq!(
            object.init(4, &AnimationSettings::new(1), &mut env),
            Fate::Keep
        );
        assert_eq!(object.id, 4);
        assert_eq!(object.kind, Kind::IDLE);
        assert_eq!(object.use_intro_clock, 1);
        assert!(env.calls.is_empty());
        assert_eq!(object.start_idle(&mut env), Fate::Release);
        assert_eq!(object.kind, Kind::IDLE);
    }

    #[test]
    fn a_word_beyond_a_byte_starts_no_kind_but_stores_its_low_byte() {
        let mut env = Recorder::default();
        let mut object = Transition::default();
        let _ = object.init(4, &AnimationSettings::default(), &mut env);
        // 0x101 is not the idle kind, so the object is not released.
        assert_eq!(object.start(0x101, None, &mut env), Fate::Keep);
        assert_eq!(object.kind, Kind::IDLE);
        assert_eq!(object.start(0x105, None, &mut env), Fate::Keep);
        assert_eq!(object.kind, Kind::ZOOM_IN);
        assert!(env.calls.is_empty(), "no music for a word that is not 5");
    }

    #[test]
    fn the_zoom_in_does_not_cover_the_screen() {
        let mut object = Transition {
            kind: Kind::ZOOM_IN,
            ..Transition::default()
        };
        assert!(!object.covers_screen());
        object.kind = Kind::ZOOM_OUT;
        assert!(object.covers_screen());
        object.kind = Kind::MODEL_HOLD;
        object.frames = 2;
        assert!(!object.covers_screen());
    }

    #[test]
    fn a_zoom_in_with_an_animation_runs_its_phases() {
        let mut env = Recorder {
            controller: ControllerHandle::from_word(77),
            ..Recorder::default()
        };
        let mut object = Transition::default();
        let _ = object.init(4, &AnimationSettings::default(), &mut env);
        let mut zoom = descriptor(3, Kind::ZOOM_IN, Kind::IDLE, 1.0);
        zoom.animation = 5;
        let _ = object.start(zoom.kind.word(), Some(&zoom), &mut env);
        assert_eq!(object.controller, ControllerHandle::from_word(77));
        assert_eq!(
            env.calls,
            [
                "new 0",
                "reset",
                "animation 5",
                "duration 1",
                "playback 1",
                "blank true",
                "timer 0.25",
                "start",
                "track 29",
                "fade 29 0 1000",
                "stop 29",
                "pairs 29",
            ]
        );
        env.calls.clear();
        for _ in 0..5 {
            assert_eq!(object.update(&mut env), Fate::Keep);
        }
        assert_eq!(object.phase, 5);
        assert_eq!(object.time, 0.0);
        assert_eq!(object.update(&mut env), Fate::Keep);
        assert_eq!(object.time, 0.5);
        assert!(env.calls.contains(&"blank false".to_string()));
    }

    const DATA: TransitionDrawData = TransitionDrawData {
        clip_near: 10.0,
        clip_far: 900.0,
        fade_color: [1, 2, 3],
        flash_color: [4, 5, 6],
    };

    fn drawn(object: &mut Transition, renderer: &mut Drawn) -> DisplayList {
        let mut list = DisplayList::new();
        object.draw(&DATA, &mut list, renderer);
        list
    }

    fn zoom(kind: Kind, id: u8) -> Transition {
        let mut object = Transition {
            id: 2,
            kind,
            model_asset: 7,
            rotation: 100.0,
            time: 0.5,
            ..Transition::default()
        };
        object.descriptor = descriptor(id, kind, Kind::IDLE, 2.0);
        object.descriptor.scale = 4.0;
        object
    }

    #[test]
    fn an_idle_transition_only_counts_the_frame() {
        let mut renderer = Drawn::default();
        let mut object = Transition {
            kind: Kind::IDLE,
            frames: 4,
            ..Transition::default()
        };
        let list = drawn(&mut object, &mut renderer);
        assert_eq!(object.frames, 5);
        assert!(renderer.calls.is_empty());
        assert!(list.commands().is_empty());
    }

    #[test]
    fn the_frame_count_wraps() {
        let mut renderer = Drawn::default();
        let mut object = Transition {
            kind: Kind::IDLE,
            frames: i32::MAX,
            ..Transition::default()
        };
        let _ = drawn(&mut object, &mut renderer);
        assert_eq!(object.frames, i32::MIN);
    }

    #[test]
    fn a_held_model_is_drawn_from_300_units_at_scale_1() {
        let mut renderer = Drawn::default();
        let mut object = zoom(Kind::MODEL_HOLD, 0);
        let list = drawn(&mut object, &mut renderer);
        assert_eq!(
            renderer.calls,
            [
                "save",
                "clip 10 900",
                "position 0 0 300",
                "rotation 0 0 0",
                "rebuild",
                "load camera at 0",
                "mode 0",
                "load 7",
                "draw at 0 (0 0 0) (0 0 0) 1 7",
                "restore",
            ]
        );
        assert!(list.commands().is_empty());
        assert_eq!(object.frames, 1);
    }

    #[test]
    fn a_held_model_with_a_controller_is_posed_and_framed_by_the_filter_commands() {
        let mut renderer = Drawn {
            pose: 9,
            ..Drawn::default()
        };
        let mut object = zoom(Kind::MODEL_HOLD_AFTER_ZOOM, 0);
        object.controller = ControllerHandle::from_word(5);
        let list = drawn(&mut object, &mut renderer);
        assert_eq!(
            renderer.calls,
            [
                "save",
                "clip 10 900",
                "position 0 0 350",
                "rotation 0 0 0",
                "rebuild",
                "load camera at 0",
                "evaluate 5",
                "pose 5",
                "variant 9",
                "mode 0",
                "load 7",
                "draw at 2 (0 0 0) (0 0 0) 1 7",
                "restore",
            ]
        );
        assert_eq!(
            list.commands(),
            [
                Command::SetTextureFilter(TextureFilter::Point),
                Command::SetColorDither(ColorDither::Disabled),
                Command::SetTextureFilter(TextureFilter::Bilerp),
                Command::SetColorDither(ColorDither::MagicSquare),
            ]
        );
    }

    #[test]
    fn a_zoom_in_turns_and_scales_its_model_by_the_pane() {
        let mut renderer = Drawn {
            aspect: 2.0,
            ..Drawn::default()
        };
        let mut object = zoom(Kind::ZOOM_IN, 3);
        let list = drawn(&mut object, &mut renderer);
        // Progress 0.25: the turn is 100 - 22.5, the size 4 * 0.25 + 0.1
        // scaled by 2 * 0.75.
        let scale = (4.0f32 * 0.25 + 0.1) * (2.0 * 0.75);
        assert_eq!(
            &renderer.calls[6..],
            [
                "mode 0".to_string(),
                "aspect 2".to_string(),
                "load 7".to_string(),
                format!("draw at 0 (0 0 0) (0 0 77.5) {scale} 7"),
                "restore".to_string(),
            ]
        );
        assert!(list.commands().is_empty());
    }

    #[test]
    fn the_flat_and_fixed_zoom_ins_do_not_turn() {
        for (id, scale) in [
            (0x10, 4.0f32),
            (0x16, 4.0 * 0.25 + 0.1),
            (0x18, 4.0 * 0.25 + 0.1),
        ] {
            let mut renderer = Drawn {
                aspect: 1.0,
                ..Drawn::default()
            };
            let mut object = zoom(Kind::ZOOM_IN, id);
            let _ = drawn(&mut object, &mut renderer);
            let scale = scale * (1.0 * 0.75);
            assert!(
                renderer
                    .calls
                    .contains(&format!("draw at 0 (0 0 0) (0 0 0) {scale} 7")),
                "descriptor {id:#x}: {:?}",
                renderer.calls
            );
        }
    }

    #[test]
    fn a_zoom_out_shrinks_and_the_flat_ones_do_not_turn() {
        let size = 4.0f32;
        let shrunk = (1.0 - 0.25) * size + 0.1;
        for (id, rotation, scale) in [
            (3, "77.5", shrunk),
            (0x17, "0", shrunk),
            (0x19, "0", shrunk),
            // The fixed size keeps its roll at 0 and the descriptor's size.
            (0x11, "0", size),
        ] {
            let mut renderer = Drawn {
                aspect: 1.0,
                ..Drawn::default()
            };
            let mut object = zoom(Kind::ZOOM_OUT, id);
            object.phase = 3;
            let _ = drawn(&mut object, &mut renderer);
            let scale = scale * (1.0 * 0.75);
            assert!(
                renderer
                    .calls
                    .contains(&format!("draw at 0 (0 0 0) (0 0 {rotation}) {scale} 7")),
                "descriptor {id:#x}: {:?}",
                renderer.calls
            );
        }
    }

    #[test]
    fn the_fixed_size_zoom_out_draws_nothing_for_three_phases() {
        for phase in [0, 1, 2] {
            let mut renderer = Drawn::default();
            let mut object = zoom(Kind::ZOOM_OUT, 0x11);
            object.phase = phase;
            let _ = drawn(&mut object, &mut renderer);
            assert_eq!(
                &renderer.calls[6..],
                [
                    "mode 0".to_string(),
                    "reset".to_string(),
                    "restore".to_string()
                ]
            );
        }
        // Another descriptor draws at once, and a phase of a high bit is
        // negative as a signed word.
        for (id, phase, drawn_model) in [(3, 0, true), (0x11, 3, true), (0x11, 0x8000_0000, false)]
        {
            let mut renderer = Drawn::default();
            let mut object = zoom(Kind::ZOOM_OUT, id);
            object.phase = phase;
            let _ = drawn(&mut object, &mut renderer);
            assert_eq!(
                renderer.calls.iter().any(|call| call.starts_with("draw")),
                drawn_model,
                "descriptor {id:#x}, phase {phase:#x}"
            );
        }
    }

    #[test]
    fn the_fades_tint_with_the_rounded_alpha() {
        for (kind, time, alpha, color) in [
            (Kind::FADE_FROM_BLACK, 0.5, 191, [1, 2, 3]),
            (Kind::FADE_TO_BLACK, 0.5, 64, [1, 2, 3]),
            (Kind::FADE_TO_WHITE, 1.0, 128, [4, 5, 6]),
            // The flash holds until half the time and then fades out.
            (Kind::FLASH, 0.5, 255, [4, 5, 6]),
            (Kind::FLASH, 1.5, 128, [4, 5, 6]),
            (Kind::FLASH, 2.0, 0, [4, 5, 6]),
        ] {
            let mut renderer = Drawn::default();
            let mut object = zoom(kind, 1);
            object.time = time;
            let _ = drawn(&mut object, &mut renderer);
            assert_eq!(
                &renderer.calls[6..],
                [
                    "mode 0".to_string(),
                    format!("tint at 0 {alpha} {color:?}"),
                    "restore".to_string()
                ],
                "{kind:?}, time {time}"
            );
        }
    }

    #[test]
    fn a_fade_with_an_infinite_progress_stops_where_the_console_does() {
        let mut renderer = Drawn::default();
        let mut object = zoom(Kind::FADE_TO_BLACK, 1);
        object.descriptor.duration = 0.0;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = drawn(&mut object, &mut renderer);
        }));
        assert!(outcome.is_err());
    }

    #[test]
    fn kinds_without_a_picture_only_set_the_camera_up_and_restore_it() {
        for kind in [Kind::NEW, Kind(10), Kind(255)] {
            let mut renderer = Drawn::default();
            let mut object = zoom(kind, 1);
            object.controller = ControllerHandle::from_word(1);
            let list = drawn(&mut object, &mut renderer);
            assert!(!renderer.calls.iter().any(|call| call.starts_with("draw")));
            assert_eq!(renderer.calls.last().map(String::as_str), Some("restore"));
            assert_eq!(
                list.commands().last(),
                Some(&Command::SetTextureFilter(TextureFilter::Bilerp))
            );
        }
    }

    #[test]
    fn the_pane_scale_is_three_quarters_of_the_ratio_of_the_objects_pane() {
        let mut renderer = Drawn {
            aspect: 1.5,
            ..Drawn::default()
        };
        let object = Transition {
            id: 3,
            ..Transition::default()
        };
        assert_eq!(
            object.scale_for_pane(2.0, &mut renderer),
            2.0 * (1.5 * 0.75)
        );
        assert_eq!(renderer.calls, ["aspect 3"]);
    }
}
