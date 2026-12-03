//! `actors::player::states::first_person::viewmodel` (TU `bs/firstp.c`): the blaster as the
//! player sees it, played by the player's second animation controller.
//!
//! Declared empty by wave 4d's step 4d-0; the plan `plans/4d/s5/viewmodel.md` fills it. Wave
//! 4d's step K-S5 ported the functions the cycle's other units call forward: the controller's
//! plays and holds ([`play_view_model_animation`], [`hold_view_model_animation`],
//! [`play_loop_at_current_time`]), the posing flag ([`set_posing`]), the script's start, step
//! and stop ([`start_view_model_script`], [`step_view_model_script`],
//! [`stop_view_model_script`]), the idle loop ([`play_idle_loop`]) and the two tables the
//! script and the idle loop read ([`FirstPersonTables::script`],
//! [`FirstPersonTables::idle_loop`]).
//!
//! Equivalence decisions:
//! - The five play helpers (`func_808002CC`, `_0340`, `_03B4`, `_0424`, `_0488`) differ only in
//!   an optional smooth-transition-off call, an optional start and the playback type; they are
//!   one function, [`play_view_model_animation`], that keeps the one order of their setters.
//!   Three of the five (`_02CC`, `_0340`, `_0488`) are called by later units of the cycle; their
//!   aliases are on this item.
//! - The script's state is three words of the player's scratch: +0x15C the phase
//!   (`ScriptPhase`: 0 holds, 1 runs a timer, 2 plays), +0x160 the index of the next step and
//!   +0x16C the timer (`StateScratch`).
//! - The playback types the original passes as the literals 1, 2 and 3 are
//!   [`PlaybackType::Once`], [`PlaybackType::Loop`] and [`PlaybackType::Stopped`].
//! - A character without a script (character 0's entry is null) reads through NULL in the
//!   original; the port panics.
//! - `func_80800290`'s third parameter is the duration passed as the float's bits; the port
//!   takes the `f32`.

use super::movement::{relative_angle, relative_speed, speed_fraction, turn_ratio};
use super::{
    FirstPersonCharacter, FirstPersonStateBounds, FirstPersonTables, character, memory, memory_mut,
    tables,
};
use crate::actors::framework::world::{BoneOverridesRef, EngineWorld};
use crate::actors::player::appearance::animation::current_pose;
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_core::math::angle::xz_sine_between;
use bt_core::math::color::{IntRgb, int_rgb_equal};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{abs_f32, clamp_f32, clamp_symmetric, lerp, smaller_magnitude};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed, sin_degrees};
use bt_core::math::vec3::{self, IntVec3, Vec3};
use bt_render::animation::PoseBuffers;
use bt_render::animation::controller::{AnimationController, PlaybackType};
use bt_render::animation::pose_cache::PoseCache;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// The script's timer when it starts (`func_80808C48`'s literal): a step without a timer of its
/// own never reads it before the first step stores it.
const SCRIPT_START_TIMER: f32 = 5.0;

/// The view model's ROM tables that the ported functions read (T1): the scripts and the idle
/// loops. The units that read more of the overlay's tables add their fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewModelTables {
    /// `D_8080A5B0`: the fade's rows (two rows of four floats).
    pub fade_rows: Vec<[f32; 4]>,
    /// `D_8080AFB4` and its rows: the script per character (`None` for the table's null).
    pub scripts: Vec<Option<Vec<ScriptStep>>>,
    /// `D_8080AFCC`: the idle loop per character.
    pub idle_loops: Vec<IdleLoop>,
    /// `D_8080AE44` and `D_8080ADF4`: per character 1 to 5 (rows 0 to 4) and pane, the player's
    /// model with its tint and the view model with its tint.
    pub models: Vec<Vec<(ModelPair, ModelPair)>>,
}

/// A model and the tint asset it is shown with (T4; 0 for none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelPair {
    pub model: i16,
    pub tint: i16,
}

/// A step of a view model script (T2; `FirstPersonScriptStep1612`). The step after the last
/// has animation 0; its `flags` is then the index the script starts again at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScriptStep {
    /// The animation to play (0 ends the script).
    pub animation: i16,
    /// Bit 0 holds the animation at its end, bit 1 (value 2) runs the timer.
    pub flags: i16,
    /// The animation's duration, also the timer's start.
    pub duration: f32,
}

impl ScriptStep {
    /// Whether the animation is held at its end (bit 0 of the flags).
    fn holds_at_end(self) -> bool {
        self.flags & 1 != 0
    }

    /// Whether the step runs the script's timer (bit 1 of the flags).
    fn runs_timer(self) -> bool {
        self.flags & 2 != 0
    }

    /// The phase the step leaves the script in: the original sets playing, then hold for a
    /// held step, then timed for a timed one; the last it set stays.
    fn phase(self) -> ScriptPhase {
        if self.runs_timer() {
            ScriptPhase::Timed
        } else if self.holds_at_end() {
            ScriptPhase::Hold
        } else {
            ScriptPhase::Playing
        }
    }
}

/// The idle loop of a character (T3): the animation and its duration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IdleLoop {
    pub animation: i16,
    pub duration: f32,
}

/// What the view model's script is doing (scratch word 0, +0x15C).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
enum ScriptPhase {
    /// The step's animation is held at its end.
    Hold = 0,
    /// The step runs a timer.
    Timed = 1,
    /// The step's animation plays.
    Playing = 2,
}

impl FirstPersonTables {
    /// The character's script (`func_808024DC`); `None` for character 0, whose entry is the
    /// table's null.
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_808024DC_bsfirstp")]
    pub fn script(&self, character: FirstPersonCharacter) -> Option<&[ScriptStep]> {
        let scripts = &self.view_model.scripts;
        scripts[character.row("script", scripts.len())].as_deref()
    }

    /// The character's idle loop (`func_80802508`).
    ///
    /// # Panics
    ///
    /// For a character outside 0 to 5 (G-2).
    #[must_use]
    #[doc(alias = "func_80802508_bsfirstp")]
    pub fn idle_loop(&self, character: FirstPersonCharacter) -> IdleLoop {
        let loops = &self.view_model.idle_loops;
        loops[character.row("idle loop", loops.len())]
    }
}

/// The view model's script ends and the posing stops (`func_808001D0`).
#[doc(alias = "func_808001D0_bsfirstp")]
pub fn stop_view_model_script<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    start_view_model_script(world, player);
    set_posing(world, player, false);
}

/// Holds the view model's animation where it is: the second controller stops
/// (`func_808001FC`).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[doc(alias = "func_808001FC_bsfirstp")]
pub fn hold_view_model_animation<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    secondary_controller(world, player).set_playback_type(PlaybackType::Stopped);
}

/// Plays the arms' loop from the timer they have, over a duration (`func_80800290`).
#[doc(alias = "func_80800290_bsfirstp")]
pub fn play_loop_at_current_time<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    let arms = &mut world.player_mut(player).animation;
    let start = arms.timer();
    arms.play_loop_smooth_from(&settings, animation, duration, start);
}

/// Plays an animation on the view model's controller: it resets, turns the smooth transition
/// off when asked, sets the animation, the duration, the start when given and the playback
/// type, and starts. The five original helpers are the parameters' combinations:
/// `func_808002CC` (a start, looping), `func_80800340` (a start, once), `func_808003B4` (no
/// smooth transition, once), `func_80800424` (once) and `func_80800488` (no smooth
/// transition, looping).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[doc(alias = "func_808002CC_bsfirstp")]
#[doc(alias = "func_80800340_bsfirstp")]
#[doc(alias = "func_808003B4_bsfirstp")]
#[doc(alias = "func_80800424_bsfirstp")]
#[doc(alias = "func_80800488_bsfirstp")]
pub fn play_view_model_animation<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
    start: Option<f32>,
    smooth_off: bool,
    playback: PlaybackType,
) {
    let settings = *world.animation_settings();
    let controller = secondary_controller(world, player);
    controller.reset(&settings);
    if smooth_off {
        controller.set_smooth_transition(false);
    }
    controller.set_animation_index(animation as i16);
    controller.set_duration(duration);
    if let Some(start) = start {
        controller.set_start(start);
    }
    controller.set_playback_type(playback);
    controller.start();
}

/// Sets whether the view model poses (`func_80800858`).
#[doc(alias = "func_80800858_bsfirstp")]
pub fn set_posing<W: PlayersState>(world: &mut W, player: PlayerSlot, posing: bool) {
    memory_mut(world, player).posing = i32::from(posing);
}

/// Starts the view model's script over: the first step plays without the smooth transition,
/// the idle loop plays on the arms and both controllers evaluate (`func_80808C48`).
#[doc(alias = "func_80808C48_bsfirstp")]
pub fn start_view_model_script<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[1] = 0;
    scratch.floats[0] = SCRIPT_START_TIMER;
    step_view_model_script(world, player, false);
    play_idle_loop(world, player);
    evaluate_primary(world, player);
    evaluate_secondary_controller(world, player);
}

/// Plays the script's next step (`func_80808CAC`): the animation (with the smooth transition
/// when `smooth`), then the phase the step's flags ask for, then the wrap to the script's start
/// when the next step ends it.
///
/// # Panics
///
/// For a character without a script, and where the index is beyond the script (the original
/// reads past the table).
#[doc(alias = "func_80808CAC_bsfirstp")]
pub fn step_view_model_script<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    smooth: bool,
) {
    let character = character(world, player);
    let script = tables(world)
        .script(character)
        .unwrap_or_else(|| panic!("first_person: character {} has no script", character.0));
    let index = world.player(player).scratch.words[1] as usize;
    let step = script[index];
    let next = script[index + 1];
    let scratch = &mut world.player_mut(player).scratch;
    scratch.words[1] = scratch.words[1].wrapping_add(1);
    play_view_model_animation(
        world,
        player,
        i32::from(step.animation),
        step.duration,
        None,
        !smooth,
        PlaybackType::Once,
    );
    if step.holds_at_end() {
        hold_view_model_animation(world, player);
    }
    if step.runs_timer() {
        world.player_mut(player).scratch.floats[0] = step.duration;
    }
    set_phase(world, player, step.phase());
    if next.animation == 0 {
        world.player_mut(player).scratch.words[1] = i32::from(next.flags) as u32;
    }
}

/// Plays the character's idle loop on the arms, with the smooth transition (`func_80808D80`).
#[doc(alias = "func_80808D80_bsfirstp")]
pub fn play_idle_loop<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let idle = tables(world).idle_loop(character(world, player));
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        i32::from(idle.animation),
        idle.duration,
    );
}

fn set_phase<W: PlayersState>(world: &mut W, player: PlayerSlot, phase: ScriptPhase) {
    world.player_mut(player).scratch.words[0] = phase as u32;
}

/// The view model's controller.
///
/// # Panics
///
/// Without a second controller.
fn secondary_controller<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
) -> &mut AnimationController<W> {
    world
        .player_mut(player)
        .animation
        .secondary_mut()
        .expect("first_person: the player has no second animation controller")
}

/// Evaluates the primary controller (`func_8008B304` on `baanim_getAnimCtrlPtr`).
fn evaluate_primary<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    crate::actors::player::appearance::animation::evaluate_animation(world, player);
}

/// Runs `step` with the second controller taken out of the player's block, the pose cache
/// taken out of the world and both put back, also when `step` panics.
///
/// # Panics
///
/// Without a second controller.
fn with_secondary_controller<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    step: impl FnOnce(&mut AnimationController<W>, &mut PoseCache, &mut W),
) {
    let mut controller = world
        .player_mut(player)
        .animation
        .secondary
        .take()
        .expect("first_person: the player has no second animation controller");
    let mut cache = std::mem::take(EngineWorld::pose_cache_mut(world));
    // As the animation module's own helper: the controller goes back into its block when the
    // step panics.
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        step(&mut controller, &mut cache, world);
    }));
    *EngineWorld::pose_cache_mut(world) = cache;
    world.player_mut(player).animation.secondary = Some(controller);
    if let Err(panic) = outcome {
        resume_unwind(panic);
    }
}

/// Evaluates the second controller (`func_8008B304` on `func_8008D04C`), without making its
/// pose the variant of the next model's bones, as `evaluate_animation`'s mode 1 does.
///
/// # Panics
///
/// Without a second controller.
fn evaluate_secondary_controller<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    with_secondary_controller(world, player, |controller, cache, world| {
        controller.evaluate(cache, world);
    });
}

/// Evaluates the second controller and makes its pose the variant of the next model's bone
/// matrices (`func_8008B304`, `func_8008B4D4` and `func_800DF41C` on `func_8008D04C`).
///
/// # Panics
///
/// Without a second controller.
fn evaluate_secondary_with_variant<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    with_secondary_controller(world, player, |controller, cache, world| {
        controller.evaluate(cache, world);
        let pose = controller.current_pose(cache, world);
        world.set_arms_bone_variant(pose);
    });
}

// ============================================================ bounds, tables and helpers

/// What the view model asks of the rest of the game, one method per original callee (each a
/// stub of the oracle): the lists of bone overrides, the player's models and their setters,
/// the floor under the player, the panes and the draw of the arms.
pub trait ViewModelServices: PoseBuffers {
    /// `func_80092AD8`: the bone overrides of the player's own model.
    fn arms_bone_overrides(&mut self, player: PlayerSlot) -> Option<BoneOverridesRef>;
    /// `func_8009370C`: the bone overrides of the view model.
    fn view_model_bone_overrides(&mut self, player: PlayerSlot) -> Option<BoneOverridesRef>;
    /// `func_800E0ACC`: resets a list of bone overrides.
    fn reset_override_list(&mut self, overrides: BoneOverridesRef);
    /// `func_800E0AF0`: sets the weight of a list.
    fn weigh_override_list(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`: adds the rotation of a bone to a list (angles in degrees).
    fn rotate_override_bone(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        angles: [f32; 3],
    );
    /// `func_800DF41C`: makes a pose the variant of the next model's bone matrices.
    fn set_arms_bone_variant(&mut self, pose: Self::Buffer);
    /// `func_800D9004`: the frame's time step, not clamped.
    fn unclamped_delta(&mut self) -> f32;
    /// `func_800D8FEC`: the frame's retrace count.
    fn vi_frames(&mut self) -> u32;
    /// `func_800D3948`: whether the game runs in multiplayer.
    fn multiplayer_game(&mut self) -> bool;
    /// `func_8009EA2C`: whether Kazooie is a dragon.
    fn dragon_kazooie(&mut self) -> bool;
    /// `func_800A940C`: the pane of a player's slot.
    fn pane_of_slot(&mut self, slot: usize) -> i32;
    /// `func_800A4C68`: the pane of the player's view.
    fn pane_of_player(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A89F8`: the pane that is drawn now (-1 for none).
    fn drawn_pane(&mut self) -> i32;
    /// `_bapreload_entrypoint_0`: the model and the tint of a form.
    fn form_model_of(&mut self, player: PlayerSlot, form: i32) -> (i16, i16);
    /// `func_80092EC8`: sets the player's model.
    fn set_player_model(&mut self, player: PlayerSlot, model: i32);
    /// `func_8009312C`: sets the tint asset of the player's model.
    fn set_player_tint_asset(&mut self, player: PlayerSlot, tint: i32);
    /// `func_80093230`: sets the scale of the player's model.
    fn set_player_scale(&mut self, player: PlayerSlot, scale: f32);
    /// `func_800936CC`: sets which models the draw draws.
    fn set_draw_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_8009359C`: sets the view model's model.
    fn set_view_model(&mut self, player: PlayerSlot, model: i32);
    /// `func_8009316C`: sets the tint asset of the view model.
    fn set_view_model_tint_asset(&mut self, player: PlayerSlot, tint: i32);
    /// `func_800936D8`: sets the scale of the view model (the argument is the float's bits).
    fn set_view_model_scale(&mut self, player: PlayerSlot, scale: f32);
    /// `func_800936E8`: sets whether the view model is shown.
    fn set_view_model_shown(&mut self, player: PlayerSlot, shown: i32);
    /// `func_80093370`: sets whether the player's model is shown.
    fn set_player_shown(&mut self, player: PlayerSlot, shown: i32);
    /// `func_8009337C`: sets whether the player's model is shown in the player's own view.
    fn set_shown_in_own_view(&mut self, player: PlayerSlot, shown: i32);
    /// `func_8008CF7C`: makes the second controller.
    fn add_view_model_controller(&mut self, player: PlayerSlot);
    /// `func_8008CFF0`: frees the second controller.
    fn remove_view_model_controller(&mut self, player: PlayerSlot);
    /// `func_800A34E4`: sets whether the player casts a shadow.
    fn set_casts_shadow(&mut self, player: PlayerSlot, casts: i32);
    /// `func_800A3404`: whether the first person was entered by an interrupt.
    fn first_person_by_interrupt(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A3544`: sets whether the first person was entered by an interrupt.
    fn set_first_person_by_interrupt(&mut self, player: PlayerSlot, by_interrupt: i32);
    /// `func_8009E55C`: sets the radius of a hit sphere.
    fn set_sphere_radius(&mut self, player: PlayerSlot, sphere: i32, radius: f32);
    /// `func_8009B4FC`: resets the player's physics.
    fn reset_player_physics(&mut self, player: PlayerSlot);
    /// `func_80807D70`: the session's reset of the view.
    fn reset_view(&mut self, player: PlayerSlot);
    /// `func_80092744`: sets whether the player's model is tinted.
    fn set_tint_enabled(&mut self, player: PlayerSlot, enabled: i32);
    /// `func_80092750`: sets the tint of the player's model.
    fn set_tint(&mut self, player: PlayerSlot, red: i32, green: i32, blue: i32, alpha: i32);
    /// `func_80096628`: the surface flags of the floor.
    fn floor_flags(&mut self, player: PlayerSlot) -> u32;
    /// `func_80096604`: the three corners of the floor's triangle.
    fn floor_corners(&mut self, player: PlayerSlot) -> [Vec3; 3];
    /// `func_800965E0`: the colours of the floor's three corners.
    fn floor_colours(&mut self, player: PlayerSlot) -> [[u8; 4]; 3];
    /// `func_80093DF4`: whether the draw's mode is `mode`.
    fn draws_as(&mut self, player: PlayerSlot, mode: i32) -> bool;
    /// `func_800936F4`: whether the view model is shown.
    fn view_model_shown(&mut self, player: PlayerSlot) -> i32;
    /// `func_8009239C`: the view mode of the draw.
    fn view_mode(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A7180` and `func_80093E18`: draws the first person's arms into the frame's
    /// display list.
    fn draw_arms_into_frame(&mut self, player: PlayerSlot);
}

/// The bound of the view model's functions: the family's bundle and the services.
pub trait ViewModelBounds: FirstPersonStateBounds + ViewModelServices {}

impl<W> ViewModelBounds for W where W: FirstPersonStateBounds + ViewModelServices {}

impl FirstPersonTables {
    /// The fade's row of a kind (`D_8080A5B0`).
    ///
    /// # Panics
    ///
    /// For a kind beyond the table's two rows (the original reads on into the next data).
    fn fade_row(&self, kind: i32) -> [f32; 4] {
        let rows = &self.view_model.fade_rows;
        usize::try_from(kind)
            .ok()
            .and_then(|row| rows.get(row))
            .copied()
            .unwrap_or_else(|| {
                panic!(
                    "first_person: fade kind {kind} is outside the fade table of {} rows",
                    rows.len()
                )
            })
    }

    /// The player's model and the view model of a character on a pane, each with its tint
    /// (`func_80802AA8`).
    ///
    /// # Panics
    ///
    /// For character 0, which reads before both tables (G-2), and for a character or a pane
    /// beyond them.
    #[must_use]
    #[doc(alias = "func_80802AA8_bsfirstp")]
    pub fn form_models(
        &self,
        character: FirstPersonCharacter,
        pane: i16,
    ) -> (ModelPair, ModelPair) {
        let models = &self.view_model.models;
        let row = character
            .0
            .checked_sub(1)
            .and_then(|row| usize::try_from(row).ok())
            .and_then(|row| models.get(row))
            .unwrap_or_else(|| {
                panic!(
                    "first_person: character {} is outside the model tables of {} rows",
                    character.0,
                    models.len()
                )
            });
        usize::try_from(pane)
            .ok()
            .and_then(|pane| row.get(pane))
            .copied()
            .unwrap_or_else(|| {
                panic!(
                    "first_person: pane {pane} is outside the model tables of {} panes",
                    row.len()
                )
            })
    }
}

/// A word of the character's view data row (`func_80802484`).
fn view_data_word<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, index: usize) -> u32 {
    tables(world).view_data(character(world, player)).words[index]
}

/// A float of the character's view data row.
fn view_data_float<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, index: usize) -> f32 {
    f32::from_bits(view_data_word(world, player, index))
}

/// A float of the character's profile row (`func_80802458`).
fn profile_word<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot, index: usize) -> f32 {
    f32::from_bits(tables(world).profile(character(world, player)).words[index])
}

/// The bone override list of the player's own model (`func_80092AD8`).
///
/// # Panics
///
/// When the model has none (the original resets through NULL).
fn arms_overrides<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> BoneOverridesRef {
    world
        .arms_bone_overrides(player)
        .expect("first_person: the player's model has no bone overrides")
}

/// The bone override list of the view model (`func_8009370C`).
///
/// # Panics
///
/// When the view model has none (the original resets through NULL).
fn view_model_overrides<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> BoneOverridesRef {
    world
        .view_model_bone_overrides(player)
        .expect("first_person: the view model has no bone overrides")
}

/// Resets a list of bone overrides and sets its weight to 1 (`func_800E0ACC`, `func_800E0AF0`).
fn start_overrides<W: ViewModelBounds>(world: &mut W, overrides: BoneOverridesRef) {
    world.reset_override_list(overrides);
    world.weigh_override_list(overrides, 1.0);
}

/// Adds a rotation of a bone to a list (`func_800E0AFC`).
fn rotate_bone<W: ViewModelBounds>(
    world: &mut W,
    overrides: BoneOverridesRef,
    bone: u8,
    weight: f32,
    angles: [f32; 3],
) {
    world.rotate_override_bone(overrides, bone, weight, angles);
}

// ============================================================ the view model's animation

/// Resets the view model's motion: it does not pose, its expected velocity is 0 and the arms'
/// pitch follows from 0 (`func_80800190`).
#[doc(alias = "func_80800190_bsfirstp")]
pub fn reset_view_model_motion<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    set_posing(world, player, false);
    let memory = memory_mut(world, player);
    vec3::clear(&mut memory.expected_velocity);
    memory.follow_pitch = 0.0;
}

/// Whether the view model's animation is held (`func_80800228`): its controller is stopped.
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[must_use]
#[doc(alias = "func_80800228_bsfirstp")]
pub fn view_model_animation_held<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    secondary_controller(world, player).playback_type() == PlaybackType::Stopped
}

/// Sets the timer of the view model's animation (`func_80800264`).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL).
#[doc(alias = "func_80800264_bsfirstp")]
pub fn set_view_model_timer<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    timer: f32,
) {
    secondary_controller(world, player).set_animation_timer(timer);
}

// ============================================================ the sway and the bob

/// The velocity the player is expected to have: 150 units along the pitch and the yaw
/// (`func_808004F8`).
#[doc(alias = "func_808004F8_bsfirstp")]
pub fn update_expected_velocity<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let yaw = world.player(player).yaw.get();
    let memory = memory_mut(world, player);
    let pitch = memory.pitch;
    vec3::set_horizontal_direction(&mut memory.expected_velocity, pitch, yaw, 150.0);
}

/// Restarts the velocity smoothing: the expected velocity is the one of now and the smoothed
/// velocity is 0 (`func_8080053C`).
#[doc(alias = "func_8080053C_bsfirstp")]
pub fn reset_velocity_smoothing<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    update_expected_velocity(world, player);
    vec3::clear(&mut memory_mut(world, player).smoothed_velocity);
}

/// The cosine that belongs to a sine of at most 1 in magnitude (the original's square root of one
/// less the square). A sine beyond 1 makes it NaN there; the port panics.
fn cosine_of_sine(sine: f32) -> f32 {
    let remainder = 1.0 - sine * sine;
    assert!(
        remainder >= 0.0,
        "update_sway: the sine between the velocities is beyond 1"
    );
    remainder.sqrt()
}

/// The sway of the view model: how far the velocity of the frame is from the expected one, the
/// smoothed velocity follows it by a fifth, and the sway is its part along the view, its part
/// across and the turn's rate (`func_8080056C`; the original's second parameter is overwritten
/// before it is read, and dropped).
///
/// # Panics
///
/// "update_sway: the sine between the velocities is beyond 1" where the original takes the
/// square root of a negative number (the console stops; glitch candidate).
#[doc(alias = "func_8080056C_bsfirstp")]
pub fn update_sway<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.unclamped_delta();
    let mut change = world.player(player).physics.step();
    vec3::subtract_assign(&mut change, &memory(world, player).expected_velocity);
    update_expected_velocity(world, player);
    vec3::add_assign(&mut change, &memory(world, player).expected_velocity);
    vec3::scale_assign(&mut change, 1.0 / delta);
    let memory = memory_mut(world, player);
    memory.smoothed_velocity.x += (change.x - memory.smoothed_velocity.x) * 0.2;
    memory.smoothed_velocity.z += (change.z - memory.smoothed_velocity.z) * 0.2;
    let smoothed = memory.smoothed_velocity;
    let expected = memory.expected_velocity;
    let speed = speed_fraction(world, player, vec3::length_xz(&smoothed));
    let along = xz_sine_between(&smoothed, &expected);
    let across = cosine_of_sine(along);
    let turn = turn_ratio(world, player);
    let memory = memory_mut(world, player);
    memory.sway[0] = clamp_symmetric(speed * along, 1.0);
    memory.sway[1] = clamp_symmetric(speed * across, 1.0);
    memory.sway[2] += (clamp_symmetric(turn, 1.0) - memory.sway[2]) * 0.2;
}

/// The bob of the view model: the phase of the forward bob and of the side bob advance by the
/// larger of their own sway and three quarters of the other's, the bob is the sine of the phase
/// times that amount, and both rest at 0 without a sway (`func_808006DC`). Character 3's sway
/// counts a third more.
#[doc(alias = "func_808006DC_bsfirstp")]
pub fn update_bob<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let memory = memory_mut(world, player);
    let mut forward = abs_f32(memory.sway[0]);
    let mut side = memory.sway[1];
    if memory.character.0 == 3 {
        forward *= 1.333;
        side *= 1.333;
    }
    let scaled = side * 0.75;
    let amount = if scaled < forward { forward } else { scaled };
    if amount != 0.0 {
        memory.bob[0] = normalize_degrees(memory.bob[0] + amount * 12.5);
        memory.bob[1] = sin_degrees(memory.bob[0]) * amount;
    } else {
        memory.bob[0] = 0.0;
        memory.bob[1] = 0.0;
    }
    let scaled = forward * 0.75;
    let amount = if scaled < side { side } else { scaled };
    if amount != 0.0 {
        memory.bob[2] = normalize_degrees(memory.bob[2] + amount * 25.0);
        memory.bob[3] = sin_degrees(memory.bob[2]) * amount;
    } else {
        memory.bob[2] = 0.0;
        memory.bob[3] = 0.0;
    }
}

/// A frame of the view model's motion: the sway, then the bob (`func_80800830`).
#[doc(alias = "func_80800830_bsfirstp")]
pub fn update_view_model_motion<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    update_sway(world, player);
    update_bob(world, player);
}

// ============================================================ the fade

/// Whether the view model poses (`func_80800864`).
#[must_use]
#[doc(alias = "func_80800864_bsfirstp")]
pub fn is_posing<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    memory(world, player).posing != 0
}

/// Starts a fade of a kind at full strength (`func_80800888`).
///
/// # Panics
///
/// For a kind beyond the fade table.
#[doc(alias = "func_80800888_bsfirstp")]
pub fn start_fade<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot, kind: i32) {
    memory_mut(world, player).fade_kind = kind;
    set_fade_strength(world, player, 1.0);
}

/// Steps the fade: its strength falls by 5.5 a second; whether it is still on
/// (`func_808008B0`).
///
/// # Panics
///
/// For a kind beyond the fade table.
#[doc(alias = "func_808008B0_bsfirstp")]
pub fn step_fade<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let strength = memory(world, player).fade_strength - world.unclamped_delta() * 5.5;
    set_fade_strength(world, player, strength)
}

/// Sets the strength of the fade (not below 0) and the view's offset to the kind's row times it;
/// whether the fade is on, that is above 0 (`func_80800900`).
///
/// # Panics
///
/// For a kind beyond the fade table.
#[doc(alias = "func_80800900_bsfirstp")]
pub fn set_fade_strength<W: FirstPersonStateBounds>(
    world: &mut W,
    player: PlayerSlot,
    strength: f32,
) -> bool {
    let (active, strength) = if strength <= 0.0 {
        (false, 0.0)
    } else {
        (true, strength)
    };
    let row = tables(world).fade_row(memory(world, player).fade_kind);
    let memory = memory_mut(world, player);
    memory.fade_strength = strength;
    memory.view_offset = row.map(|component| component * strength);
    active
}

// ============================================================ the bone tweaks

/// The cursor's angles as the two bones' parts: the vertical angle goes on the upper or the
/// lower bound, the horizontal one on the right or the left, and the first bone has the
/// fraction of each, the second the rest (`func_80800978`; the original's view data is always
/// the character's own, which the port reads itself). Returns the x parts and the y parts.
#[doc(alias = "func_80800978_bsfirstp")]
pub fn aim_split<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot) -> ([f32; 2], [f32; 2]) {
    let angles = memory(world, player).cursor_angles;
    let fraction = view_data_float(world, player, 12);
    let upper = view_data_float(world, player, 13);
    let lower = view_data_float(world, player, 14);
    let right = view_data_float(world, player, 15);
    let left = view_data_float(world, player, 16);
    let mut x = angles[0] * 0.02712968;
    let mut y = angles[1] * 0.017686592;
    let bound = if x > 0.0 { -upper } else { lower };
    x *= bound;
    let bound = if y > 0.0 { -right } else { left };
    y *= bound;
    let first = [fraction * x, fraction * y];
    ([first[0], x - first[0]], [first[1], y - first[1]])
}

/// The bones of the view data: the byte at +0x2B and the one at +0x2F.
fn view_data_bones<W: FirstPersonStateBounds>(world: &W, player: PlayerSlot) -> (u8, u8) {
    (
        view_data_word(world, player, 10) as u8,
        view_data_word(world, player, 11) as u8,
    )
}

/// The sway and the bob of the view model scaled for the bones: the sway times a factor and the
/// bob times -15.
fn sway_and_bob<W: FirstPersonStateBounds>(
    world: &W,
    player: PlayerSlot,
    factor: f32,
) -> (f32, f32) {
    let memory = memory(world, player);
    (memory.sway[0] * factor, memory.bob[3] * -15.0)
}

/// The view model's bones for characters 1 and 6 (`func_80800A18`).
#[doc(alias = "func_80800A18_bsfirstp")]
pub fn pose_view_model_1_6<W: ViewModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    pose: BoneOverridesRef,
) {
    let (bone_a, bone_b) = view_data_bones(world, player);
    let (part_x, part_y) = aim_split(world, player);
    rotate_bone(world, pose, bone_a, 1.0, [part_x[0], part_y[0], 0.0]);
    rotate_bone(world, pose, bone_b, 1.0, [0.0, part_y[1], -part_x[1]]);
    let (sway, bob) = sway_and_bob(world, player, 20.0);
    for bone in [0x2D, 0x2E, 0x2F] {
        rotate_bone(world, pose, bone, 1.0, [0.0, sway, bob]);
    }
}

/// The view model's bones for character 4 (`func_80800B44`).
#[doc(alias = "func_80800B44_bsfirstp")]
pub fn pose_view_model_4<W: ViewModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    pose: BoneOverridesRef,
) {
    let (bone_a, bone_b) = view_data_bones(world, player);
    let (part_x, part_y) = aim_split(world, player);
    rotate_bone(world, pose, bone_a, 1.0, [part_x[0], part_y[0], 0.0]);
    rotate_bone(world, pose, bone_b, 1.0, [part_x[1], part_y[1], 0.0]);
    let (sway, bob) = sway_and_bob(world, player, 20.0);
    for bone in [0x2B, 0x2C, 0x2D, 0x2E] {
        rotate_bone(world, pose, bone, 0.5, [0.0, sway, bob]);
    }
}

/// The view model's bones for character 5 (`func_80800C88`).
#[doc(alias = "func_80800C88_bsfirstp")]
pub fn pose_view_model_5<W: ViewModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    pose: BoneOverridesRef,
) {
    let (bone_a, bone_b) = view_data_bones(world, player);
    let (part_x, part_y) = aim_split(world, player);
    rotate_bone(world, pose, bone_a, 1.0, [part_x[0], part_y[0], 0.0]);
    rotate_bone(world, pose, bone_b, 1.0, [0.0, part_y[1], -part_x[1]]);
}

/// The view model's bones for characters 2 and 3 (`func_80800D18`).
#[doc(alias = "func_80800D18_bsfirstp")]
pub fn pose_view_model_2_3<W: ViewModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    pose: BoneOverridesRef,
) {
    let (bone_a, bone_b) = view_data_bones(world, player);
    let (part_x, part_y) = aim_split(world, player);
    rotate_bone(world, pose, bone_a, 1.0, [-part_x[0], part_y[0], 0.0]);
    rotate_bone(world, pose, bone_b, 1.0, [-part_x[1], part_y[1], 0.0]);
    let (sway, bob) = sway_and_bob(world, player, -20.0);
    let bob_negated = -bob;
    rotate_bone(world, pose, 0x3C, 0.5, [0.0, sway, bob_negated]);
    rotate_bone(world, pose, 0x3E, 0.5, [0.0, sway, bob_negated]);
    rotate_bone(world, pose, 0x3F, 0.5, [0.0, sway, bob]);
    rotate_bone(world, pose, 0x40, 0.5, [0.0, sway, bob]);
    for bone in [0x54, 0x5A, 0x5B, 0x5C, 0x5D] {
        rotate_bone(world, pose, bone, 0.5, [bob, sway, 0.0]);
    }
}

/// Poses the view model: the overrides start over, the view's offset takes the bob, and the
/// character's bones are tweaked (`func_80800F14`).
#[doc(alias = "func_80800F14_bsfirstp")]
pub fn pose_view_model<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let pose = view_model_overrides(world, player);
    start_overrides(world, pose);
    let memory = memory_mut(world, player);
    memory.view_offset[0] = memory.bob[1] * 0.02;
    memory.view_offset[1] = memory.bob[3] * 0.03;
    match character(world, player).0 {
        1 | 6 => pose_view_model_1_6(world, player, pose),
        4 => pose_view_model_4(world, player, pose),
        5 => pose_view_model_5(world, player, pose),
        2 | 3 => pose_view_model_2_3(world, player, pose),
        _ => {}
    }
}

/// The arms' angles: the vertical and the horizontal pair, each the angle of the pitch and that
/// plus the cursor's (`func_80801000`, its first half). The vertical angle follows the relative
/// velocity's angle at a rate that grows with the relative speed.
fn arms_angles<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> ([f32; 2], [f32; 2]) {
    let target = clamp_symmetric(relative_angle(world, player), 80.0);
    let rate = lerp(relative_speed(world, player), 360.0, 720.0);
    let steps = world.vi_frames();
    let memory = memory_mut(world, player);
    memory.follow_pitch = approach_angle(
        memory.follow_pitch,
        target,
        rate,
        rate * (1.0 / 24.0),
        steps,
    );
    let vertical = memory.follow_pitch;
    let angles = memory.cursor_angles;
    let pitch = memory.pitch;
    (
        [vertical, normalize_degrees_signed(angles[1] + vertical)],
        [pitch, normalize_degrees_signed(angles[0] + pitch)],
    )
}

/// The arms' bones for characters 1 and 5 (`func_80801000`).
fn pose_arms_1_5<W: ViewModelBounds>(
    world: &mut W,
    pose: BoneOverridesRef,
    first: u8,
    vertical: [f32; 2],
    horizontal: [f32; 2],
) {
    let eighth = 0.125;
    let mut offset = vertical[0];
    rotate_bone(world, pose, first, 1.0, [0.0, offset, 0.0]);
    let across = -horizontal[0] * 0.4;
    offset *= -0.5;
    rotate_bone(world, pose, 1, 1.0, [across, offset, 0.0]);
    let across = -horizontal[0] * 0.6;
    rotate_bone(world, pose, 0x12, 1.0, [across, offset, 0.0]);
    let offset = -0.25 * vertical[0] + vertical[1] * eighth;
    rotate_bone(world, pose, 0x49, 1.0, [-horizontal[1] * 0.1, offset, 0.0]);
    rotate_bone(world, pose, 0x4B, 1.0, [-horizontal[1] * 0.5, offset, 0.0]);
    let offset = vertical[1] * eighth;
    let roll = vertical[1] * 0.0625;
    rotate_bone(world, pose, 8, 1.0, [0.0, offset, roll]);
    let offset = -horizontal[1] * 0.0625;
    let roll = horizontal[1] * eighth;
    rotate_bone(world, pose, 0xE, 1.0, [0.0, offset, roll]);
}

/// The arms' bones for character 4 (`func_80801000`).
fn pose_arms_4<W: ViewModelBounds>(
    world: &mut W,
    pose: BoneOverridesRef,
    vertical: [f32; 2],
    horizontal: [f32; 2],
) {
    let quarter = 0.25;
    let half = vertical[0] * 0.5;
    if half != 0.0 {
        for bone in [3, 6, 0x14] {
            rotate_bone(world, pose, bone, 1.0, [0.0, half, 0.0]);
        }
    }
    let across = -horizontal[0] * 0.4;
    let offset = -vertical[0] * 0.25;
    rotate_bone(world, pose, 1, 1.0, [across, offset, 0.0]);
    let across = -horizontal[0] * 0.6;
    rotate_bone(world, pose, 0x12, 1.0, [across, offset, 0.0]);
    let turn = horizontal[1] * quarter;
    let offset = quarter * vertical[1] - vertical[0] * 0.5;
    rotate_bone(world, pose, 0x1E, 1.0, [0.0, turn, offset]);
    rotate_bone(world, pose, 0x3A, 1.0, [0.0, -turn, offset]);
}

/// The arms' bones for characters 2 and 3 (`func_80801000`).
fn pose_arms_2_3<W: ViewModelBounds>(
    world: &mut W,
    pose: BoneOverridesRef,
    vertical: [f32; 2],
    horizontal: [f32; 2],
) {
    let quarter = 0.25;
    rotate_bone(world, pose, 3, 1.0, [0.0, vertical[0], 0.0]);
    rotate_bone(
        world,
        pose,
        1,
        1.0,
        [-horizontal[0] * 0.4, -vertical[0] * 0.67, 0.0],
    );
    rotate_bone(
        world,
        pose,
        0x12,
        1.0,
        [-horizontal[0] * 0.6, -vertical[0] * 0.33, 0.0],
    );
    let turn = horizontal[1] * quarter;
    let offset = quarter * vertical[1] - vertical[0] * 0.33;
    rotate_bone(world, pose, 0x1E, 1.0, [0.0, turn, offset]);
    rotate_bone(world, pose, 0x3A, 1.0, [-turn, offset, 0.0]);
}

/// The arms' bones for character 0 (`func_80801000`).
fn pose_arms_0<W: ViewModelBounds>(
    world: &mut W,
    pose: BoneOverridesRef,
    vertical: [f32; 2],
    horizontal: [f32; 2],
) {
    rotate_bone(world, pose, 3, 1.0, [0.0, vertical[0], 0.0]);
    rotate_bone(world, pose, 0x6C, 1.0, [-horizontal[0], -vertical[0], 0.0]);
}

/// Poses the arms: the overrides of the player's model start over and the character's bones
/// follow the relative motion and the cursor (`func_80801000`; the original is 89 lines, one
/// helper per character's branch).
///
/// # Panics
///
/// When the player's model has no bone overrides.
#[doc(alias = "func_80801000_bsfirstp")]
pub fn pose_arms<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let pose = arms_overrides(world, player);
    start_overrides(world, pose);
    let (vertical, horizontal) = arms_angles(world, player);
    match memory(world, player).character.0 {
        character @ (1 | 5) => {
            let first = if character == 1 { 0x2B } else { 3 };
            pose_arms_1_5(world, pose, first, vertical, horizontal);
        }
        4 => pose_arms_4(world, pose, vertical, horizontal),
        2 | 3 => pose_arms_2_3(world, pose, vertical, horizontal),
        0 => pose_arms_0(world, pose, vertical, horizontal),
        _ => {}
    }
}

/// Moves an angle towards a target: for each frame of the retrace count the step is the
/// difference (the shorter way round) times the gain, kept between 3 and the maximum speed in
/// its direction, and a sixtieth of it, but not more than the difference; the angle wraps at
/// the end (`func_80805380`; `steps` is the retrace count the caller reads, O7).
#[must_use]
#[doc(alias = "func_80805380_bsfirstp")]
pub fn approach_angle(angle: f32, target: f32, max_speed: f32, gain: f32, steps: u32) -> f32 {
    let mut angle = angle;
    for _ in 0..steps {
        let delta = normalize_degrees_signed(target - angle);
        let mut speed = delta * gain;
        if speed != 0.0 {
            speed = if speed < 0.0 {
                clamp_f32(speed, -max_speed, -3.0)
            } else {
                clamp_f32(speed, 3.0, max_speed)
            };
        }
        angle += smaller_magnitude(speed * (1.0 / 60.0), delta);
    }
    normalize_degrees_signed(angle)
}

// ============================================================ the model swap

/// Raises the view model: the player's model and the view model of the character are set with
/// their tints, the view model gets the second controller and its scale, and the hit spheres
/// 0 and 1 take the profile's first two radii (`func_808078F4`).
///
/// # Panics
///
/// For a character or a pane beyond the model tables (as [`FirstPersonTables::form_models`]).
#[doc(alias = "func_808078F4_bsfirstp")]
pub fn raise_view_model<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let multiplayer = world.multiplayer_game();
    let (first, second) = if !multiplayer {
        if world.dragon_kazooie() {
            (
                ModelPair {
                    model: 0x726,
                    tint: 0,
                },
                ModelPair {
                    model: 0x725,
                    tint: 0,
                },
            )
        } else {
            tables(world).form_models(character(world, player), 0)
        }
    } else {
        let pane = world.pane_of_slot(player.0 as usize) as i16;
        tables(world).form_models(character(world, player), pane)
    };
    // The original asks the game's kind again here.
    let scale = if world.multiplayer_game() {
        view_data_float(world, player, 17)
    } else {
        1.0
    };
    world.set_player_model(player, i32::from(first.model));
    if first.tint != 0 {
        world.set_player_tint_asset(player, i32::from(first.tint));
    }
    world.set_player_scale(player, scale);
    world.add_view_model_controller(player);
    world.set_draw_mode(player, 2);
    world.set_view_model(player, i32::from(second.model));
    if second.tint != 0 {
        world.set_view_model_tint_asset(player, i32::from(second.tint));
    }
    let secondary_scale = f32::from_bits(view_data_word(world, player, 3));
    let radii = [
        profile_word(world, player, 0),
        profile_word(world, player, 1),
    ];
    world.set_view_model_scale(player, secondary_scale);
    world.set_sphere_radius(player, 0, radii[0]);
    world.set_sphere_radius(player, 1, radii[1]);
}

/// Puts the player's own model back, when the view model was raised: the view model goes, the
/// scale is 1, the player is shown and the memory's character is none (`func_80807A70`).
#[doc(alias = "func_80807A70_bsfirstp")]
pub fn restore_player_model<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if memory(world, player).character == FirstPersonCharacter::NONE {
        return;
    }
    world.set_draw_mode(player, 0);
    world.set_view_model(player, 0);
    world.set_player_scale(player, 1.0);
    world.remove_view_model_controller(player);
    world.set_player_shown(player, 1);
    world.set_shown_in_own_view(player, 1);
    memory_mut(world, player).character = FirstPersonCharacter::NONE;
}

/// Switches the player into or out of the view model: entered by an interrupt the view model is
/// raised and the view's state, the velocity smoothing and the physics start over; else the
/// player's forms 10 and 11 are the models of the player and the view model and the view model
/// plays its first animation (`func_80807DD4`; the original calls `func_800A3404` without an
/// argument, and the player stays in `$a0`).
///
/// # Panics
///
/// As [`raise_view_model`], and without a second controller.
#[doc(alias = "func_80807DD4_bsfirstp")]
pub fn switch_view_model<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if world.first_person_by_interrupt(player) != 0 {
        raise_view_model(world, player);
        world.reset_view(player);
        reset_velocity_smoothing(world, player);
        world.reset_player_physics(player);
        world.set_view_model_shown(player, 1);
        world.set_shown_in_own_view(player, 0);
        world.set_player_shown(player, 1);
        return;
    }
    let (own, _) = world.form_model_of(player, 0xA);
    let (viewed, _) = world.form_model_of(player, 0xB);
    world.set_draw_mode(player, 1);
    world.set_player_model(player, i32::from(own));
    world.set_player_scale(player, 1.0);
    world.set_shown_in_own_view(player, 1);
    world.set_view_model(player, i32::from(viewed));
    world.set_view_model_scale(player, 1.0);
    world.set_view_model_shown(player, 1);
    world.set_casts_shadow(player, 1);
    world.add_view_model_controller(player);
    play_view_model_animation(world, player, 0x310, 2.0, None, true, PlaybackType::Once);
}

/// The first person is entered by an interrupt: the view model is switched in, unless it
/// already is (`func_80807EEC`).
///
/// # Panics
///
/// As [`switch_view_model`].
#[doc(alias = "func_80807EEC_bsfirstp")]
pub fn enter_view_by_interrupt<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if world.first_person_by_interrupt(player) == 0 {
        world.set_first_person_by_interrupt(player, 1);
        switch_view_model(world, player);
    }
}

/// The first person is left by an interrupt: the view model is switched out, if it was switched
/// in (`func_80807F24`).
///
/// # Panics
///
/// As [`switch_view_model`].
#[doc(alias = "func_80807F24_bsfirstp")]
pub fn leave_view_by_interrupt<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if world.first_person_by_interrupt(player) != 0 {
        world.set_first_person_by_interrupt(player, 0);
        switch_view_model(world, player);
    }
}

// ============================================================ the floor's tint

/// Starts the tint: the floor's colour, a full alpha, and the tint applied (`func_80807F9C`,
/// which only calls `func_80807FBC`).
#[doc(alias = "func_80807F9C_bsfirstp")]
#[doc(alias = "func_80807FBC_bsfirstp")]
pub fn init_tint<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let colour = floor_tint(world, player);
    memory_mut(world, player).tint = colour;
    set_tint_alpha(world, player, 0xFF);
    let alpha = memory(world, player).tint_alpha;
    apply_tint(world, player, colour, alpha);
}

/// A frame of the tint: it moves by a quarter towards the floor's colour and is applied
/// (`func_8080800C`).
#[doc(alias = "func_8080800C_bsfirstp")]
pub fn update_tint<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let target = floor_tint(world, player);
    let memory = memory_mut(world, player);
    for (current, target) in memory.tint.iter_mut().zip(target) {
        *current = ((i32::from(*current) * 3 + i32::from(target)) >> 2) as i16;
    }
    let (colour, alpha) = (memory.tint, memory.tint_alpha);
    apply_tint(world, player, colour, alpha);
}

/// Switches the player's tint off (`func_80808084`).
#[doc(alias = "func_80808084_bsfirstp")]
pub fn disable_tint<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    world.set_tint_enabled(player, 0);
}

/// Sets the tint's alpha (`func_808080A4`).
#[doc(alias = "func_808080A4_bsfirstp")]
pub fn set_tint_alpha<W: PlayersState>(world: &mut W, player: PlayerSlot, alpha: u8) {
    memory_mut(world, player).tint_alpha = alpha;
}

/// Switches the player's tint on with a colour and an alpha (`func_808080B4`).
#[doc(alias = "func_808080B4_bsfirstp")]
pub fn apply_tint<W: ViewModelBounds>(
    world: &mut W,
    player: PlayerSlot,
    colour: [i16; 3],
    alpha: u8,
) {
    world.set_tint_enabled(player, 1);
    world.set_tint(
        player,
        i32::from(colour[0]),
        i32::from(colour[1]),
        i32::from(colour[2]),
        i32::from(alpha),
    );
}

/// The colour of the light on the floor as a tint, 0 to 255 for each channel
/// (`func_80808100`): the floor's light, brightened by 20 and halfway to grey.
#[must_use]
#[doc(alias = "func_80808100_bsfirstp")]
pub fn floor_tint<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> [i16; 3] {
    let light = floor_light(world, player);
    let light = brighten(light, 20.0);
    let light = desaturate(light, 0.5);
    to_tint(light)
}

/// The surface flag of a floor that has no light of its own.
const UNLIT_FLOOR: u32 = 0x20_0000;

/// The colour of the floor under the player: the colours of the floor triangle's corners
/// interpolated at the player's place (all 255 on a floor without light; the corner's colour
/// where the three are equal) (`func_80808148`).
#[must_use]
#[doc(alias = "func_80808148_bsfirstp")]
pub fn floor_light<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> [f32; 3] {
    let position = world.player(player).position.get();
    let colour = [255.0; 3];
    if world.floor_flags(player) & UNLIT_FLOOR != 0 {
        return colour;
    }
    let mut corners = world.floor_corners(player);
    let rgba = world.floor_colours(player);
    let mut rgb = [IntRgb::default(); 3];
    for (corner, (vertex, channels)) in corners.iter_mut().zip(rgba).enumerate() {
        vertex.y = 0.0;
        rgb[corner] = IntRgb {
            r: i32::from(channels[0]),
            g: i32::from(channels[1]),
            b: i32::from(channels[2]),
        };
    }
    if int_rgb_equal(&rgb[0], &rgb[1]) && int_rgb_equal(&rgb[0], &rgb[2]) {
        let mut equal = Vec3::ZERO;
        vec3::int_to_float(
            &mut equal,
            &IntVec3 {
                x: rgb[0].r,
                y: rgb[0].g,
                z: rgb[0].b,
            },
        );
        return [equal.x, equal.y, equal.z];
    }
    blend_floor(position, &corners, &rgb)
}

/// The floor colour at a position inside the triangle whose corners have different colours
/// (`func_80808148`'s second half): the second and third corner's colours by the distance of the
/// position's projection, then the first corner's.
fn blend_floor(mut position: Vec3, corners: &[Vec3; 3], rgb: &[IntRgb; 3]) -> [f32; 3] {
    let mut colour = [255.0; 3];
    let channels = |rgb: &IntRgb| [rgb.r, rgb.g, rgb.b];
    position.y = 0.0;
    let mut to_first = Vec3::ZERO;
    vec3::subtract(&mut to_first, &position, &corners[0]);
    to_first.y = 0.0;
    let mut edge = Vec3::ZERO;
    vec3::subtract(&mut edge, &corners[0], &corners[1]);
    edge.y = 0.0;
    let mut across = Vec3::ZERO;
    vec3::subtract(&mut across, &corners[2], &corners[1]);
    let swap = across.x;
    across.y = 0.0;
    across.x = -across.z;
    across.z = swap;
    let mut denominator = vec3::dot(&to_first, &across);
    if denominator == 0.0 {
        denominator = 0.1;
    }
    let along = -((across.z * edge.z) + ((edge.x * across.x) + (edge.y * across.y)));
    let mut hit = Vec3::ZERO;
    vec3::set(
        &mut hit,
        corners[0].x + (along / denominator) * to_first.x,
        0.0,
        corners[0].z
            + ((-((edge.z * across.z) + ((edge.x * across.x) + (edge.y * across.y))))
                / denominator)
                * to_first.z,
    );
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &hit, &corners[1]);
    let distance = vec3::length(&offset);
    let weight = distance / (vec3::length(&across) + 0.01);
    let (second, third) = (channels(&rgb[1]), channels(&rgb[2]));
    for i in 0..3 {
        colour[i] = second[i] as f32 + (third[i] - second[i]) as f32 * weight;
    }
    vec3::subtract(&mut offset, &hit, &corners[0]);
    let distance = vec3::length(&to_first);
    let weight = 1.0 - distance / (vec3::length(&offset) + 0.01);
    let first = channels(&rgb[0]);
    for i in 0..3 {
        colour[i] += (first[i] as f32 - colour[i]) * weight;
    }
    colour
}

/// Moves every channel to the average of the three by the share `1 - amount`
/// (`func_808084AC`).
#[must_use]
#[doc(alias = "func_808084AC_bsfirstp")]
pub fn desaturate(colour: [f32; 3], amount: f32) -> [f32; 3] {
    let average = ((colour[0] + colour[1]) + colour[2]) * 0.33333334;
    colour.map(|channel| lerp(amount, average, channel))
}

/// Raises every channel by `amount`, scaled down so that 255 stays 255 (`func_8080853C`).
#[must_use]
#[doc(alias = "func_8080853C_bsfirstp")]
pub fn brighten(colour: [f32; 3], amount: f32) -> [f32; 3] {
    let scale = 1.0 - amount * 0.00390625;
    colour.map(|channel| channel * scale + amount)
}

/// Rounds every channel into 0 to 255 (`func_808085A8`).
///
/// # Panics
///
/// For a NaN channel (the original's conversion stops the game; as
/// [`bt_core::math::float::truncate_to_i32`]).
#[must_use]
#[doc(alias = "func_808085A8_bsfirstp")]
pub fn to_tint(colour: [f32; 3]) -> [i16; 3] {
    colour.map(|channel| {
        if channel < 0.0 {
            0
        } else if channel > 255.0 {
            0xFF
        } else {
            let rounded = truncate_to_i32(channel + 0.5);
            i16::try_from(rounded).unwrap_or(0xFF)
        }
    })
}

// ============================================================ the script's frame

/// A frame of the view model's script (`func_80808B8C`): while the cursor aims, a script that
/// is playing (phase 2) starts over; else a timed step counts its timer down, and a played step
/// goes on when its animation is held; either goes on with the next step.
///
/// # Panics
///
/// As [`step_view_model_script`].
#[doc(alias = "func_80808B8C_bsfirstp")]
pub fn update_view_model_script<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    let phase = world.player(player).scratch.words[0];
    if super::aim::cursor_aim(world, player) {
        if phase >= 2 {
            world.player_mut(player).scratch.words[1] = 0;
            step_view_model_script(world, player, true);
        }
        return;
    }
    match phase {
        0 => {}
        1 => {
            let delta = world.unclamped_delta();
            let timer = &mut world.player_mut(player).scratch.floats[0];
            *timer -= delta;
            if *timer < 0.0 {
                step_view_model_script(world, player, true);
            }
        }
        _ => {
            if view_model_animation_held(world, player) {
                step_view_model_script(world, player, true);
            }
        }
    }
}

// ============================================================ the interface

/// Where the view model is (E0, `bsfirstp_entrypoint_0`): the position is the view data's with
/// the memory's offset added on the first two axes, and the second vector is the view data's;
/// the tint is updated. The original writes both through pointers (O6).
#[doc(alias = "bsfirstp_entrypoint_0")]
pub fn view_model_placement<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) {
    let vector = Vec3::new(
        view_data_float(world, player, 7),
        view_data_float(world, player, 8),
        view_data_float(world, player, 9),
    );
    let offset = memory(world, player).view_offset;
    let position = Vec3::new(
        view_data_float(world, player, 4) + offset[0],
        view_data_float(world, player, 5) + offset[1],
        view_data_float(world, player, 6),
    );
    update_tint(world, player);
    (position, vector)
}

/// Evaluates the first person's animation (E1, `bsfirstp_entrypoint_1`): `which` 0 poses the
/// arms and evaluates the player's controller, 1 poses the view model (when it poses) and
/// evaluates the view model's; either makes the pose the variant of the bone matrices. Any
/// other `which` does nothing.
///
/// # Panics
///
/// Without the controller the mode evaluates.
#[doc(alias = "bsfirstp_entrypoint_1")]
pub fn evaluate_animation<W: ViewModelBounds>(world: &mut W, player: PlayerSlot, which: i32) {
    match which {
        0 => {
            pose_arms(world, player);
            crate::actors::player::appearance::animation::evaluate_animation(world, player);
            let pose = current_pose(world, player);
            world.set_arms_bone_variant(pose);
        }
        1 => {
            if is_posing(world, player) {
                pose_view_model(world, player);
            }
            evaluate_secondary_with_variant(world, player);
        }
        _ => {}
    }
}

/// Draws the first person's overlay (E37, `bsfirstp_entrypoint_37`): the arms, when the pane
/// that is drawn is the player's.
#[doc(alias = "bsfirstp_entrypoint_37")]
pub fn draw_first_person_overlay<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if world.drawn_pane() == world.pane_of_player(player) {
        draw_arms(world, player);
    }
}

/// Draws the arms when the view model is drawn in the mode 2, is shown and the view is on
/// (`func_80809C30`); the display list is the frame's (`func_800A7180`).
#[doc(alias = "func_80809C30_bsfirstp")]
pub fn draw_arms<W: ViewModelBounds>(world: &mut W, player: PlayerSlot) {
    if world.draws_as(player, 2)
        && world.view_model_shown(player) != 0
        && world.view_mode(player) != 0
    {
        world.draw_arms_into_frame(player);
    }
}

#[cfg(test)]
mod tests {
    use super::super::ViewModelData;
    use super::super::testing::{Probe, SLOT};
    use super::*;

    fn tables() -> FirstPersonTables {
        let step = |animation, flags, duration| ScriptStep {
            animation,
            flags,
            duration,
        };
        FirstPersonTables {
            view_model: ViewModelTables {
                scripts: vec![
                    None,
                    Some(vec![step(1, 0, 1.0), step(0, 0, 0.0)]),
                    Some(vec![step(2, 1, 2.0), step(0, 0, 0.0)]),
                ],
                idle_loops: vec![
                    IdleLoop::default(),
                    IdleLoop {
                        animation: 7,
                        duration: 3.0,
                    },
                    IdleLoop {
                        animation: 8,
                        duration: 4.0,
                    },
                ],
                ..ViewModelTables::default()
            },
            ..FirstPersonTables::default()
        }
    }

    #[test]
    fn the_scripts_and_idle_loops_are_the_characters() {
        let tables = tables();
        assert_eq!(tables.script(FirstPersonCharacter(0)), None);
        assert_eq!(
            tables
                .script(FirstPersonCharacter(2))
                .map(|script| script[0].animation),
            Some(2)
        );
        assert_eq!(tables.idle_loop(FirstPersonCharacter(1)).animation, 7);
    }

    #[test]
    #[should_panic(expected = "outside the idle loop table")]
    fn an_idle_loop_beyond_the_table_panics() {
        let _ = tables().idle_loop(FirstPersonCharacter(3));
    }

    #[test]
    fn a_steps_flags_pick_the_phase_that_was_set_last() {
        let step = |flags| ScriptStep {
            flags,
            ..ScriptStep::default()
        };
        assert_eq!(step(0).phase(), ScriptPhase::Playing);
        assert_eq!(step(1).phase(), ScriptPhase::Hold);
        assert_eq!(step(2).phase(), ScriptPhase::Timed);
        assert_eq!(step(3).phase(), ScriptPhase::Timed);
        assert_eq!(
            [step(0), step(1), step(2), step(3)].map(ScriptStep::holds_at_end),
            [false, true, false, true]
        );
        assert_eq!(
            [step(0), step(1), step(2), step(3)].map(ScriptStep::runs_timer),
            [false, false, true, true]
        );
        // The other bits of the flags are not the step's.
        assert_eq!(step(4).phase(), ScriptPhase::Playing);
    }

    /// A world whose player (character 1) has a second controller and plays `script`.
    fn world_with_script(script: Vec<ScriptStep>) -> Probe {
        let mut world = Probe::new();
        world.tables.view_model.scripts = vec![None, Some(script)];
        let settings = world.settings;
        let player = world.player_mut(SLOT);
        player.common.set_first_person_character(1);
        player.animation.secondary = Some(AnimationController::new(
            &mut bt_render::animation::pose_cache::PoseCache::default(),
            &settings,
        ));
        world
    }

    #[test]
    fn a_step_plays_its_animation_and_leaves_the_phase_its_flags_ask_for() {
        let script = |flags| {
            vec![
                ScriptStep {
                    animation: 5,
                    flags,
                    duration: 2.5,
                },
                ScriptStep {
                    animation: 6,
                    flags: 0,
                    duration: 1.0,
                },
                ScriptStep {
                    animation: 0,
                    flags: 7,
                    duration: 0.0,
                },
            ]
        };
        for flags in 0..4 {
            let mut world = world_with_script(script(flags));
            world.player_mut(SLOT).scratch.floats[0] = 9.0;
            step_view_model_script(&mut world, SLOT, true);
            let player = world.player(SLOT);
            let controller = player.animation.secondary.as_ref().expect("the controller");
            assert_eq!(controller.animation_index(), 5, "flags {flags}");
            assert_eq!(
                controller.playback_type() == PlaybackType::Stopped,
                flags & 1 != 0,
                "flags {flags}"
            );
            assert_eq!(
                player.scratch.floats[0],
                if flags & 2 != 0 { 2.5 } else { 9.0 },
                "flags {flags}"
            );
            let phase = match flags {
                0 => ScriptPhase::Playing,
                1 => ScriptPhase::Hold,
                _ => ScriptPhase::Timed,
            };
            assert_eq!(player.scratch.words[0], phase as u32, "flags {flags}");
            assert_eq!(player.scratch.words[1], 1, "flags {flags}");
        }
    }

    #[test]
    fn the_step_before_the_end_wraps_to_the_index_the_end_names() {
        let mut world = world_with_script(vec![
            ScriptStep {
                animation: 5,
                flags: 0,
                duration: 1.0,
            },
            ScriptStep {
                animation: 0,
                flags: 7,
                duration: 0.0,
            },
        ]);
        step_view_model_script(&mut world, SLOT, false);
        assert_eq!(world.player(SLOT).scratch.words[1], 7);
    }

    #[test]
    #[should_panic(expected = "character 0 has no script")]
    fn a_character_without_a_script_panics() {
        let mut world = world_with_script(Vec::new());
        world.player_mut(SLOT).common.set_first_person_character(0);
        step_view_model_script(&mut world, SLOT, false);
    }

    #[test]
    fn the_posing_flag_is_stored_as_a_word() {
        let mut world = Probe::new();
        set_posing(&mut world, SLOT, true);
        assert_eq!(memory(&world, SLOT).posing, 1);
        set_posing(&mut world, SLOT, false);
        assert_eq!(memory(&world, SLOT).posing, 0);
    }

    // ------------------------------------------------------------ the numeric helpers

    #[test]
    fn approach_angle_wraps_and_steps_by_the_retrace_count() {
        // No frame: only the wrap of the angle.
        assert_eq!(approach_angle(190.0, 0.0, 100.0, 1.0, 0), -170.0);
        // One frame: a sixtieth of the difference times the gain, at least a sixtieth of 3.
        let moved = approach_angle(0.0, 60.0, 1000.0, 1.0, 1);
        assert!((moved - 1.0).abs() < 1e-5, "{moved}");
        let moved_twice = approach_angle(0.0, 60.0, 1000.0, 1.0, 2);
        assert!(moved_twice > moved);
        // A small difference moves by the difference itself, not past the target.
        let near = approach_angle(0.0, 0.02, 1000.0, 1.0, 1);
        assert_eq!(near, 0.02);
    }

    #[test]
    fn approach_angle_keeps_the_speed_between_three_and_the_maximum() {
        // The difference 30 with the gain 0.01 asks for 0.3: raised to 3, a sixtieth is 0.05.
        let slow = approach_angle(0.0, 30.0, 100.0, 0.01, 1);
        assert!((slow - 0.05).abs() < 1e-6, "{slow}");
        // The same towards the negative side.
        let slow_down = approach_angle(0.0, -30.0, 100.0, 0.01, 1);
        assert!((slow_down + 0.05).abs() < 1e-6, "{slow_down}");
        // A large difference is held to the maximum: 6 a second, a tenth a frame.
        let fast = approach_angle(0.0, 90.0, 6.0, 10.0, 1);
        assert!((fast - 0.1).abs() < 1e-6, "{fast}");
    }

    #[test]
    fn the_tint_rounds_and_clamps_each_channel() {
        assert_eq!(to_tint([-0.1, 0.0, 0.49]), [0, 0, 0]);
        assert_eq!(to_tint([0.5, 1.4, 254.4]), [1, 1, 254]);
        assert_eq!(to_tint([254.5, 255.0, 255.1]), [255, 255, 255]);
        assert_eq!(to_tint([1000.0, f32::INFINITY, 255.4]), [255, 255, 255]);
    }

    #[test]
    #[should_panic]
    fn a_nan_channel_stops_the_tint() {
        let _ = to_tint([f32::NAN, 0.0, 0.0]);
    }

    #[test]
    fn brighten_and_desaturate_follow_their_formulas() {
        let lit = brighten([0.0, 128.0, 256.0], 64.0);
        assert_eq!(lit, [64.0, 128.0 * 0.75 + 64.0, 256.0 * 0.75 + 64.0]);
        let grey = desaturate([30.0, 60.0, 90.0], 0.0);
        for channel in grey {
            assert!((channel - 60.0).abs() < 1e-4, "{channel}");
        }
        let same = desaturate([30.0, 60.0, 90.0], 1.0);
        assert_eq!(same, [30.0, 60.0, 90.0]);
        let half = desaturate([30.0, 60.0, 90.0], 0.5);
        assert!((half[0] - 45.0).abs() < 1e-4 && (half[2] - 75.0).abs() < 1e-4);
    }

    // ------------------------------------------------------------ the bob and the fade

    #[test]
    fn the_bob_rests_at_zero_without_a_sway() {
        // The bob's sine is the ROM's table, which the unit tests do not have: the oracle
        // compares the bob while it swings.
        let mut world = Probe::new();
        {
            let block = memory_mut(&mut world, SLOT);
            block.sway = [0.0; 3];
            block.bob = [10.0, 7.0, 20.0, 9.0];
        }
        update_bob(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).bob, [0.0; 4]);
    }

    fn fade_world() -> Probe {
        let mut world = Probe::new();
        world.tables.view_model.fade_rows = vec![[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
        world
    }

    #[test]
    fn the_fade_sets_the_offset_to_its_row_times_the_strength() {
        let mut world = fade_world();
        start_fade(&mut world, SLOT, 1);
        assert_eq!(memory(&world, SLOT).view_offset, [5.0, 6.0, 7.0, 8.0]);
        assert_eq!(memory(&world, SLOT).fade_kind, 1);
        assert!(set_fade_strength(&mut world, SLOT, 0.5));
        assert_eq!(memory(&world, SLOT).fade_strength, 0.5);
        assert_eq!(memory(&world, SLOT).view_offset, [2.5, 3.0, 3.5, 4.0]);
        // A strength of 0 or less ends the fade and is 0.
        assert!(!set_fade_strength(&mut world, SLOT, 0.0));
        assert!(!set_fade_strength(&mut world, SLOT, -3.0));
        assert_eq!(memory(&world, SLOT).fade_strength, 0.0);
        assert_eq!(memory(&world, SLOT).view_offset, [0.0; 4]);
        assert!(set_fade_strength(&mut world, SLOT, f32::MIN_POSITIVE));
    }

    #[test]
    #[should_panic(expected = "fade kind 2 is outside the fade table")]
    fn a_fade_kind_beyond_the_table_panics() {
        let mut world = fade_world();
        start_fade(&mut world, SLOT, 2);
    }

    #[test]
    fn posing_is_the_memorys_word() {
        let mut world = Probe::new();
        assert!(!is_posing(&world, SLOT));
        memory_mut(&mut world, SLOT).posing = 5;
        assert!(is_posing(&world, SLOT));
    }

    #[test]
    fn the_motion_resets_to_rest() {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.posing = 1;
        block.follow_pitch = 4.0;
        block.expected_velocity = Vec3::new(1.0, 2.0, 3.0);
        reset_view_model_motion(&mut world, SLOT);
        let block = memory(&world, SLOT);
        assert_eq!(block.posing, 0);
        assert_eq!(block.follow_pitch, 0.0);
        assert_eq!(block.expected_velocity, Vec3::ZERO);
    }

    // ------------------------------------------------------------ the tables and the view data

    #[test]
    fn the_form_models_of_a_character_and_a_pane() {
        let pair = |model, tint| ModelPair { model, tint };
        let row = |base: i16| {
            (0..4)
                .map(|pane| (pair(base + pane, 1), pair(base + 10 + pane, 2)))
                .collect::<Vec<_>>()
        };
        let mut tables = FirstPersonTables::default();
        tables.view_model.models = (0..6).map(|c| row(100 * (c + 1))).collect();
        // The row of the character 1 is the table's first; the pane picks the pair.
        assert_eq!(
            tables.form_models(FirstPersonCharacter(1), 2),
            (pair(102, 1), pair(112, 2))
        );
        assert_eq!(
            tables.form_models(FirstPersonCharacter(6), 0),
            (pair(600, 1), pair(610, 2))
        );
    }

    #[test]
    #[should_panic(expected = "character 0 is outside the model tables")]
    fn character_0_reads_before_the_model_tables() {
        let mut tables = FirstPersonTables::default();
        tables.view_model.models = vec![vec![(ModelPair::default(), ModelPair::default())]; 6];
        let _ = tables.form_models(FirstPersonCharacter(0), 0);
    }

    #[test]
    #[should_panic(expected = "pane 1 is outside the model tables")]
    fn a_pane_beyond_the_model_row_panics() {
        let mut tables = FirstPersonTables::default();
        tables.view_model.models = vec![vec![(ModelPair::default(), ModelPair::default())]; 6];
        let _ = tables.form_models(FirstPersonCharacter(1), 1);
    }

    /// A world whose character 1 has a view data row of 19 words: word `i` is the float
    /// `i` (a bone id for the words 10 and 11).
    fn view_world() -> Probe {
        let mut world = Probe::new();
        world.player_mut(SLOT).common.set_first_person_character(1);
        let words = (0..19u32)
            .map(|i| {
                if matches!(i, 10 | 11) {
                    0x1234_5600 + i
                } else {
                    (i as f32).to_bits()
                }
            })
            .collect();
        world.tables.view_data = vec![ViewModelData::default(), ViewModelData { words }];
        world
    }

    #[test]
    fn the_view_data_gives_the_bones_by_their_low_bytes() {
        let world = view_world();
        assert_eq!(view_data_bones(&world, SLOT), (10, 11));
    }

    #[test]
    fn the_aim_split_shares_the_cursors_angles_between_the_two_bones() {
        let mut world = view_world();
        // The view data's floats: fraction 12, upper 13, lower 14, right 15, left 16.
        memory_mut(&mut world, SLOT).cursor_angles = [100.0, -50.0];
        let (x, y) = aim_split(&world, SLOT);
        let whole_x = 100.0 * 0.02712968 * -13.0;
        let whole_y = -50.0 * 0.017686592 * 16.0;
        assert!((x[0] - 12.0 * whole_x).abs() < 1e-3, "{x:?}");
        assert!((x[1] - (whole_x - x[0])).abs() < 1e-3);
        assert!((y[0] - 12.0 * whole_y).abs() < 1e-3, "{y:?}");
        assert!((y[1] - (whole_y - y[0])).abs() < 1e-3);
        // The other signs take the other bounds: lower for the vertical, right for the horizontal.
        memory_mut(&mut world, SLOT).cursor_angles = [-100.0, 50.0];
        let (x, y) = aim_split(&world, SLOT);
        assert!(
            (x[0] - 12.0 * (-100.0 * 0.02712968 * 14.0)).abs() < 1e-3,
            "{x:?}"
        );
        assert!(
            (y[0] - 12.0 * (50.0 * 0.017686592 * -15.0)).abs() < 1e-3,
            "{y:?}"
        );
        // A cursor at rest is no angle for either bone, whichever bound it takes.
        memory_mut(&mut world, SLOT).cursor_angles = [0.0, 0.0];
        let (x, y) = aim_split(&world, SLOT);
        assert_eq!((x, y), ([0.0, 0.0], [0.0, 0.0]));
    }

    #[test]
    fn the_cosine_of_a_sine_of_one_is_zero() {
        assert_eq!(cosine_of_sine(1.0), 0.0);
        assert_eq!(cosine_of_sine(-1.0), 0.0);
        assert_eq!(cosine_of_sine(0.0), 1.0);
    }

    #[test]
    #[should_panic(expected = "the sine between the velocities is beyond 1")]
    fn a_sine_beyond_one_panics() {
        let _ = cosine_of_sine(1.5);
    }

    #[test]
    fn a_position_at_right_angles_to_the_edge_uses_the_stand_in_denominator() {
        // The position's offset from the first corner is perpendicular to the rotated
        // third-corner edge, so the dot product is 0 and the denominator is the literal 0.1.
        let corners = [
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3 {
                x: 10.0,
                y: 0.0,
                z: 10.0,
            },
        ];
        let grey = IntRgb {
            r: 100,
            g: 100,
            b: 100,
        };
        let rgb = [IntRgb { r: 0, g: 0, b: 0 }, grey, grey];
        let position = Vec3 {
            x: 0.0,
            y: 3.0,
            z: 5.0,
        };
        let colour = blend_floor(position, &corners, &rgb);
        for channel in colour {
            assert!((channel - 100.0 * 5.0 / 5000.01).abs() < 1e-3, "{channel}");
        }
    }
}
