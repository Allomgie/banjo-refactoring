//! The player's animation (`PlayerAnimation`, `core2/baanim.c`).
//!
//! Declared by wave 4c's step K0-D; the rest of `4c/g5/animation.md` is ported here: 35 of the 37
//! originals of the TU, 33 of them in this step. Not ported:
//! - `baanim_get_size` and `baanim_defrag`: the heap becomes Rust ownership (D-20; category A
//!   assumption of the report).
//!
//! `baanim_init` ([`init_animation`]) and `__baanim_applyBottlesBonus` ([`bottles_bonus_pose`]) were
//! deferred until the bone overrides' apply function (`func_80098218`, plan `g5/pose.md`) was on
//! main; they use `PoseAccess::bone_pose_mut` (Q-4c5-5) and [`GameTimer`] (Q-4c5-8). The init does
//! not write the block's `root_offset` (the original does not; the post-process saves it each
//! frame), and it leaves the state word of the original out: the update mode is set once, by
//! `func_8008CA4C`, right after.
//!
//! Where the original's globals went: the cheat word `D_80126CD0` is `AppearanceData::bottles_bonus`
//! (read by the post-process only).
//!
//! Equivalence decisions:
//! - A player's controllers live in its block as `Option`s. The functions that need the world (the
//!   evaluator, the pose cache, the frame time) take the controller out of the block for the call
//!   and put it back (`with_player_controller`, plan O8); the pose cache is taken out of the world
//!   the same way. During the call the block's controller is `None`.
//! - The original reads through NULL where the block has no controller (before the init, or a second
//!   controller that was never made); the port panics there, the domain being an initialised block
//!   (O5). After the free the original's handle dangles; the port leaves `None`.
//! - `baanim_update`'s dual mode updates the primary controller first, then the second, as the
//!   original does (the plan's text names the other order).

use crate::actors::framework::world::{EngineWorld, ModelRenderWorld};
use crate::actors::player::PlayerAnimUpdateMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::appearance::bone_overrides::{PoseAccess, apply_bone_overrides};
use crate::subsystems::camera::CameraWorld;
use bt_assets::anim::AnimationSettings;
use bt_core::math::scalar::{abs_f32, clamp_f32, fraction_of_period, remap};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::{AnimationController, PlaybackType};
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, ControllerTiming, PoseBuffers};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// T1. The animation block (`BaAnim`, 0x40 bytes).
pub struct PlayerAnimation<W: AnimationEvaluator> {
    /// +0x00. `None` only between the free and the next init; the accessors
    /// panic on `None` (the original reads through NULL) \[O4\].
    pub controller: Option<AnimationController<W>>,
    /// +0x04 \[O4: one test\].
    pub pose_hook: Option<PoseHook<W>>,
    /// +0x08 \[O2: the setter stores any value\].
    pub mode: PlayerAnimUpdateMode,
    /// +0x0C: the root bone is pinned at the origin \[O1: the setter stores its argument's low byte\].
    pub pins_root_bone: u8,
    /// +0x0E: the bone the pin and the root offset are about (the setter keeps the low half).
    pub root_bone: i16,
    /// +0x10: the root bone's translation, saved before the pin.
    pub root_offset: Vec3,
    /// +0x1C, +0x20: the clamp of the scaled duration.
    pub duration_min: f32,
    pub duration_max: f32,
    /// +0x24, +0x28: the speed range the duration is scaled over.
    pub speed_min: f32,
    pub speed_max: f32,
    /// +0x2C, +0x30: the durations at the two ends of the speed range.
    pub relative_duration_min: f32,
    pub relative_duration_max: f32,
    /// +0x34.
    pub duration_scale: f32,
    /// +0x38 \[O1: writers store 0 and 1, the reader tests\].
    pub scales_duration: bool,
    /// +0x3C: the second controller [O4: one test, `!= NULL`].
    pub secondary: Option<AnimationController<W>>,
}

impl<W: AnimationEvaluator> Default for PlayerAnimation<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            controller: Default::default(),
            pose_hook: Default::default(),
            mode: Default::default(),
            pins_root_bone: Default::default(),
            root_bone: Default::default(),
            root_offset: Default::default(),
            duration_min: Default::default(),
            duration_max: Default::default(),
            speed_min: Default::default(),
            speed_max: Default::default(),
            relative_duration_min: Default::default(),
            relative_duration_max: Default::default(),
            duration_scale: Default::default(),
            scales_duration: Default::default(),
            secondary: Default::default(),
        }
    }
}

/// T2. The hook a state hangs onto the pose (`BaAnim.unk4`): the pose and
/// the player's slot (the original passes the slot as an `int`).
pub type PoseHook<W> = fn(&mut W, <W as PoseBuffers>::Buffer, PlayerSlot);

/// 4a-1's animation controller of a player (stand-in until 4a-1 fixes its handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimControllerRef(pub u32);

/// T4. Which of a player's two controllers a call is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerChoice {
    Primary,
    Secondary,
}

/// T5. What the world functions of the animation need.
pub trait AnimationBounds: PlayersState + EngineWorld + ControllerTiming {}
impl<W: PlayersState + EngineWorld + ControllerTiming> AnimationBounds for W {}

impl<W: AnimationEvaluator> PlayerAnimation<W> {
    /// Sets the bone the pin and the saved offset are about (`func_8008C984`); the original keeps the
    /// low half of its `int`.
    #[doc(alias = "func_8008C984")]
    pub fn set_root_bone(&mut self, bone: i32) {
        self.root_bone = bone as i16;
    }

    /// Sets the clamp of the scaled duration (`baanim_setDurationRange`).
    #[doc(alias = "baanim_setDurationRange")]
    pub fn set_duration_range(&mut self, min: f32, max: f32) {
        self.duration_min = min;
        self.duration_max = max;
    }

    /// Sets the hook the post-process calls last (`func_8008C9D8`).
    #[doc(alias = "func_8008C9D8")]
    pub fn set_pose_hook(&mut self, hook: Option<PoseHook<W>>) {
        self.pose_hook = hook;
    }

    /// Sets whether the root bone is pinned (`func_8008C9E4`); the original stores the low byte.
    #[doc(alias = "func_8008C9E4")]
    pub fn set_pins_root_bone(&mut self, pins: i32) {
        self.pins_root_bone = pins as u8;
    }

    /// Sets the speed range the duration is scaled over and the durations at its ends, and stops
    /// scaling by the factor (`func_8008C9F0`).
    #[doc(alias = "func_8008C9F0")]
    pub fn set_speed_range(
        &mut self,
        speed_min: f32,
        speed_max: f32,
        duration_min: f32,
        duration_max: f32,
    ) {
        self.speed_min = speed_min;
        self.speed_max = speed_max;
        self.relative_duration_min = duration_min;
        self.relative_duration_max = duration_max;
        self.scales_duration = false;
    }

    /// Sets the factor on the relative durations and turns it on (`func_8008CA30`).
    #[doc(alias = "func_8008CA30")]
    pub fn set_duration_scale(&mut self, scale: f32) {
        self.duration_scale = scale;
        self.scales_duration = true;
    }

    /// Sets the update mode; the normal mode becomes the dual mode while a second controller exists
    /// (`func_8008CA4C`).
    #[doc(alias = "func_8008CA4C")]
    pub fn set_update_mode(&mut self, mode: PlayerAnimUpdateMode) {
        self.mode = if self.secondary.is_some() && mode == PlayerAnimUpdateMode::NORMAL {
            PlayerAnimUpdateMode::DUAL
        } else {
            mode
        };
    }

    /// The root bone's saved translation (`func_8008C958`).
    #[doc(alias = "func_8008C958")]
    pub fn root_offset(&self) -> Vec3 {
        self.root_offset
    }

    /// The primary controller (`baanim_getAnimCtrlPtr`).
    ///
    /// # Panics
    ///
    /// Without a controller (before the init), where the original reads through NULL.
    #[doc(alias = "baanim_getAnimCtrlPtr")]
    #[doc(alias = "func_800F5378")]
    pub fn controller(&self) -> &AnimationController<W> {
        self.controller
            .as_ref()
            .expect("player animation: the block has no controller")
    }

    /// The primary controller, to change (`baanim_getAnimCtrlPtr`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_getAnimCtrlPtr")]
    #[doc(alias = "func_800F5378")]
    pub fn controller_mut(&mut self) -> &mut AnimationController<W> {
        self.controller
            .as_mut()
            .expect("player animation: the block has no controller")
    }

    /// The second controller, if there is one (`func_8008D04C`).
    #[doc(alias = "func_8008D04C")]
    pub fn secondary(&self) -> Option<&AnimationController<W>> {
        self.secondary.as_ref()
    }

    /// The second controller, to change (`func_8008D04C`).
    #[doc(alias = "func_8008D04C")]
    pub fn secondary_mut(&mut self) -> Option<&mut AnimationController<W>> {
        self.secondary.as_mut()
    }

    /// Sets the primary controller's animation timer (`func_8008C990`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "func_8008C990")]
    pub fn set_animation_timer(&mut self, timer: f32) {
        self.controller_mut().set_animation_timer(timer);
    }

    /// The primary controller's animation timer (`baanim_getTimer`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_getTimer")]
    pub fn timer(&self) -> f32 {
        self.controller().animation_timer()
    }

    /// Whether the primary controller has stopped (`baanim_isStopped`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_isStopped")]
    pub fn is_stopped(&self) -> bool {
        self.controller().is_stopped()
    }

    /// Whether the primary controller's timer has passed `time` (`baanim_isAt`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_isAt")]
    pub fn is_at(&self, time: f32) -> bool {
        self.controller().has_passed(time)
    }

    /// The head all play helpers share: resets the primary controller, optionally turns the smooth
    /// transition off, and sets the animation and the duration.
    fn restart(
        &mut self,
        settings: &AnimationSettings,
        smooth_off: bool,
        animation: i32,
        duration: f32,
    ) -> &mut AnimationController<W> {
        let controller = self.controller_mut();
        controller.reset(settings);
        if smooth_off {
            controller.set_smooth_transition(false);
        }
        controller.set_animation_index(animation as i16);
        controller.set_duration(duration);
        controller
    }

    /// Plays an animation in a loop over `duration`, with the smooth transition
    /// (`baanim_playForDuration_loopSmooth`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_loopSmooth")]
    pub fn play_loop_smooth(
        &mut self,
        settings: &AnimationSettings,
        animation: i32,
        duration: f32,
    ) {
        let controller = self.restart(settings, false, animation, duration);
        controller.set_playback_type(PlaybackType::Loop);
        controller.start();
    }

    /// Plays an animation in a loop over `duration`, without the smooth transition
    /// (`baanim_playForDuration_loop`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_loop")]
    pub fn play_loop(&mut self, settings: &AnimationSettings, animation: i32, duration: f32) {
        let controller = self.restart(settings, true, animation, duration);
        controller.set_playback_type(PlaybackType::Loop);
        controller.start();
    }

    /// Plays an animation in a loop from `start`, with the smooth transition
    /// (`baanim_playForDuration_loopStartingAt`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_loopStartingAt")]
    pub fn play_loop_smooth_from(
        &mut self,
        settings: &AnimationSettings,
        animation: i32,
        duration: f32,
        start: f32,
    ) {
        let controller = self.restart(settings, false, animation, duration);
        controller.set_start(start);
        controller.set_playback_type(PlaybackType::Loop);
        controller.start();
    }

    /// Plays an animation once over `duration`, with the smooth transition
    /// (`baanim_playForDuration_onceSmooth`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_onceSmooth")]
    pub fn play_once_smooth(
        &mut self,
        settings: &AnimationSettings,
        animation: i32,
        duration: f32,
    ) {
        let controller = self.restart(settings, false, animation, duration);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
    }

    /// Plays an animation once from `start`, with the smooth transition
    /// (`baanim_playForDuration_onceSmoothStartingAt`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_onceSmoothStartingAt")]
    pub fn play_once_smooth_from(
        &mut self,
        settings: &AnimationSettings,
        animation: i32,
        duration: f32,
        start: f32,
    ) {
        let controller = self.restart(settings, false, animation, duration);
        controller.set_start(start);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
    }

    /// Plays an animation once over `duration`, without the smooth transition
    /// (`baanim_playForDuration_once`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_once")]
    pub fn play_once(&mut self, settings: &AnimationSettings, animation: i32, duration: f32) {
        let controller = self.restart(settings, true, animation, duration);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
    }

    /// Plays an animation once from `start`, without the smooth transition
    /// (`baanim_playForDuration_onceStartingAt`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_playForDuration_onceStartingAt")]
    pub fn play_once_from(
        &mut self,
        settings: &AnimationSettings,
        animation: i32,
        duration: f32,
        start: f32,
    ) {
        let controller = self.restart(settings, true, animation, duration);
        controller.set_start(start);
        controller.set_playback_type(PlaybackType::Once);
        controller.start();
    }

    /// Limits the primary controller's play to the start of the animation up to `end`, once
    /// (`baanim_setEnd`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_setEnd")]
    pub fn set_end(&mut self, end: f32) {
        let controller = self.controller_mut();
        controller.set_subrange(0.0, end);
        controller.set_playback_type(PlaybackType::Once);
    }

    /// As [`PlayerAnimation::set_end`], and sets the duration too
    /// (`baanim_setEndAndDuration`).
    ///
    /// # Panics
    ///
    /// As [`PlayerAnimation::controller`].
    #[doc(alias = "baanim_setEndAndDuration")]
    pub fn set_end_and_duration(&mut self, end: f32, duration: f32) {
        let controller = self.controller_mut();
        controller.set_subrange(0.0, end);
        controller.set_duration(duration);
        controller.set_playback_type(PlaybackType::Once);
    }
}

/// Calls `call` with one of a player's controllers taken out of its block, the world's pose cache
/// taken out of the world, and the world; puts both back afterwards (plan O8).
///
/// # Panics
///
/// If the player has no such controller (the original reads through NULL).
fn with_player_controller<W, R>(
    world: &mut W,
    slot: PlayerSlot,
    which: ControllerChoice,
    call: impl FnOnce(&mut AnimationController<W>, &mut PoseCache, &mut W) -> R,
) -> R
where
    W: AnimationBounds,
{
    let block = &mut world.player_mut(slot).animation;
    let mut controller = match which {
        ControllerChoice::Primary => block.controller.take(),
        ControllerChoice::Secondary => block.secondary.take(),
    }
    .unwrap_or_else(|| panic!("player animation: the player has no {which:?} controller"));
    let mut cache = std::mem::take(world.pose_cache_mut());
    // The original's controller stays in its block, with the words it has stored when a float
    // trap stops the call; the port puts it back on a panic too.
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        call(&mut controller, &mut cache, world)
    }));
    *world.pose_cache_mut() = cache;
    let block = &mut world.player_mut(slot).animation;
    match which {
        ControllerChoice::Primary => block.controller = Some(controller),
        ControllerChoice::Secondary => block.secondary = Some(controller),
    }
    outcome.unwrap_or_else(|panic| resume_unwind(panic))
}

/// Frees the player's animation (`baanim_free`): the primary controller, then the second.
///
/// # Panics
///
/// Without a primary controller.
#[doc(alias = "baanim_free")]
pub fn free_animation<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    let controller = world
        .player_mut(slot)
        .animation
        .controller
        .take()
        .expect("player animation: the block has no controller");
    let mut cache = std::mem::take(world.pose_cache_mut());
    controller.free(&mut cache, world);
    *world.pose_cache_mut() = cache;
    remove_secondary(world, slot);
}

/// Updates the player's animation by its mode (`baanim_update`). A mode beyond the five does
/// nothing.
///
/// # Panics
///
/// Where the mode needs a controller the player has not got.
#[doc(alias = "baanim_update")]
pub fn update_animation<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    match world.player(slot).animation.mode {
        PlayerAnimUpdateMode::NORMAL => update_controller(world, slot, ControllerChoice::Primary),
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED => scale_to_horizontal_speed(world, slot),
        PlayerAnimUpdateMode::SCALE_TO_VERTICAL_SPEED => scale_to_vertical_speed(world, slot),
        PlayerAnimUpdateMode::DUAL => {
            update_controller(world, slot, ControllerChoice::Primary);
            update_controller(world, slot, ControllerChoice::Secondary);
        }
        _ => {}
    }
}

fn update_controller<W: AnimationBounds>(world: &mut W, slot: PlayerSlot, which: ControllerChoice) {
    with_player_controller(world, slot, which, |controller, _, world| {
        controller.update(world);
    });
}

/// Scales the primary controller's duration to the horizontal speed, then updates it
/// (`__baanim_update_scaleToHorizontalVelocity`).
#[doc(alias = "__baanim_update_scaleToHorizontalVelocity")]
pub fn scale_to_horizontal_speed<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    let player = world.player(slot);
    let block = &player.animation;
    let scale = if block.scales_duration {
        block.duration_scale
    } else {
        1.0
    };
    let velocity = player.physics.velocity();
    let speed = (velocity.x * velocity.x + velocity.z * velocity.z).sqrt();
    let relative = remap(
        speed,
        block.speed_min,
        block.speed_max,
        block.relative_duration_min * scale,
        block.relative_duration_max * scale,
    );
    let duration = clamp_f32(relative, block.duration_min, block.duration_max);
    set_duration_and_update(world, slot, duration);
}

/// Scales the primary controller's duration to the vertical speed, then updates it
/// (`__baanim_update_scaleToVerticalVelocity`).
#[doc(alias = "__baanim_update_scaleToVerticalVelocity")]
pub fn scale_to_vertical_speed<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    let player = world.player(slot);
    let block = &player.animation;
    let speed = abs_f32(player.physics.vertical_velocity());
    let relative = remap(
        speed,
        block.speed_min,
        block.speed_max,
        block.relative_duration_min,
        block.relative_duration_max,
    );
    let duration = clamp_f32(relative, block.duration_min, block.duration_max);
    set_duration_and_update(world, slot, duration);
}

fn set_duration_and_update<W: AnimationBounds>(world: &mut W, slot: PlayerSlot, duration: f32) {
    with_player_controller(
        world,
        slot,
        ControllerChoice::Primary,
        |controller, _, world| {
            controller.set_duration(duration);
            controller.update(world);
        },
    );
}

/// The per-axis oscillating scale of the cheat bones (`__baanim_oscillateScale`): each axis is
/// `min + size * (0.5 + 0.5 * sin)` of a phase a third of the period apart.
#[doc(alias = "__baanim_oscillateScale")]
pub fn oscillating_scale(phase: f32, min: f32, size: f32) -> Vec3 {
    let axis = |index: i32| {
        let turn = fraction_of_period(phase + 2.0 * (index as f32 / 3.0), 2.0);
        min + size * (0.5 + 0.5 * sin_degrees(360.0 * turn))
    };
    Vec3::new(axis(0), axis(1), axis(2))
}

/// Evaluates the primary controller (`func_8008CA98`).
///
/// # Panics
///
/// Without a primary controller.
#[doc(alias = "func_8008CA98")]
pub fn evaluate_animation<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    with_player_controller(
        world,
        slot,
        ControllerChoice::Primary,
        |controller, cache, world| {
            controller.evaluate(cache, world);
        },
    );
}

/// The primary controller's current pose (`func_8008CA74`).
///
/// # Panics
///
/// Without a primary controller.
#[doc(alias = "func_8008CA74")]
pub fn current_pose<W: AnimationBounds>(
    world: &mut W,
    slot: PlayerSlot,
) -> <W as PoseBuffers>::Buffer {
    with_player_controller(
        world,
        slot,
        ControllerChoice::Primary,
        |controller, cache, world| controller.current_pose(cache, world),
    )
}

/// Makes the second controller, unless there is one; the normal mode becomes the dual mode
/// (`func_8008CF7C`).
#[doc(alias = "func_8008CF7C")]
pub fn add_secondary<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    if world.player(slot).animation.secondary.is_some() {
        return;
    }
    let settings = *world.animation_settings();
    let mut cache = std::mem::take(world.pose_cache_mut());
    let mut controller = AnimationController::new(&mut cache, &settings);
    *world.pose_cache_mut() = cache;
    controller.set_smooth_transition(false);
    let block = &mut world.player_mut(slot).animation;
    block.secondary = Some(controller);
    if block.mode == PlayerAnimUpdateMode::NORMAL {
        block.mode = PlayerAnimUpdateMode::DUAL;
    }
}

/// Frees the second controller if there is one; the dual mode becomes the normal mode
/// (`func_8008CFF0`).
#[doc(alias = "func_8008CFF0")]
pub fn remove_secondary<W: AnimationBounds>(world: &mut W, slot: PlayerSlot) {
    if let Some(controller) = world.player_mut(slot).animation.secondary.take() {
        let mut cache = std::mem::take(world.pose_cache_mut());
        controller.free(&mut cache, world);
        *world.pose_cache_mut() = cache;
    }
    let block = &mut world.player_mut(slot).animation;
    if block.mode == PlayerAnimUpdateMode::DUAL {
        block.mode = PlayerAnimUpdateMode::NORMAL;
    }
}

/// Evaluates the second controller and makes its pose the variant of the next model's bone
/// matrices (`func_8008D058`).
///
/// # Panics
///
/// Without a second controller (the original reads through NULL; its one caller tests first).
#[doc(alias = "func_8008D058")]
pub fn evaluate_secondary<W: AnimationBounds + ModelRenderWorld>(world: &mut W, slot: PlayerSlot) {
    with_player_controller(
        world,
        slot,
        ControllerChoice::Secondary,
        |controller, cache, world| {
            controller.evaluate(cache, world);
            let pose = controller.current_pose(cache, world);
            world.set_bone_matrix_variant(pose);
        },
    );
}

/// Q-4c5-8. The game timer the cheat bones' oscillation runs on (`func_800A8258`), as seconds.
pub trait GameTimer {
    #[doc(alias = "func_800A8258")]
    fn game_timer(&mut self) -> f32;
}

/// What the post-process of the player's pose needs.
pub trait BottlesBonusBounds: AnimationBounds + PoseAccess + GameTimer + CameraWorld {}
impl<W: AnimationBounds + PoseAccess + GameTimer + CameraWorld> BottlesBonusBounds for W {}

/// `D_80117C70`: where the long body's bone 1 is put (ROM content, never written).
const LONG_BODY_OFFSET: Vec3 = Vec3::new(0.0, 5.0, 0.0);

/// The bits of the cheat word `D_80126CD0` (`AppearanceData::bottles_bonus`).
mod bonus {
    pub const BIG_HANDS: i32 = 0x1;
    pub const BIG_FEET: i32 = 0x2;
    pub const BIG_HEAD: i32 = 0x4;
    pub const SMALL_HEAD: i32 = 0x8;
    pub const LONG_BODY: i32 = 0x10;
    pub const BIG_KAZOOIE_HEAD: i32 = 0x20;
    pub const BIG_WINGS: i32 = 0x40;
}

/// The post-process of every player's pose (`__baanim_applyBottlesBonus`; the pose callback
/// argument is the player's slot): writes the bone overrides, saves the root bone's translation
/// into the block's `root_offset`, pins the root bone at the origin if the block says so, applies
/// the cheat word's bone scalings, scales the root bone while the player's camera is submerged,
/// and runs the state's hook last.
///
/// # Panics
///
/// Where the player's slot is empty or the root bone is not a bone of the pose (the original
/// reads and writes beside the pose; the root bone is a state's choice, 0 to 108 for the player's
/// models).
#[doc(alias = "__baanim_applyBottlesBonus")]
pub fn bottles_bonus_pose<W: BottlesBonusBounds>(world: &mut W, pose: W::Buffer, slot: i32) {
    let slot = PlayerSlot(slot);
    apply_bone_overrides(world, slot, pose);
    let block = &world.player(slot).animation;
    let root_bone = usize::try_from(block.root_bone)
        .expect("player animation: the root bone is not a bone of the pose");
    let pins_root_bone = block.pins_root_bone != 0;
    let root_offset = world.bone_pose_mut(pose).translation(root_bone);
    world.player_mut(slot).animation.root_offset = root_offset;
    if pins_root_bone {
        world
            .bone_pose_mut(pose)
            .set_translation(root_bone, &Vec3::ZERO);
    }
    let time = world.game_timer();
    let cheats = world.players().appearance.bottles_bonus;
    let scale_bones = |world: &mut W, bones: &[usize], min: f32, size: f32| {
        let scale = oscillating_scale(time, min, size);
        for &bone in bones {
            world.bone_pose_mut(pose).set_scale(bone, &scale);
        }
    };
    if cheats & bonus::BIG_HANDS != 0 {
        scale_bones(world, &[0x6, 0x14], 2.0, 1.0);
    }
    if cheats & bonus::BIG_FEET != 0 {
        scale_bones(world, &[0x10, 0x1E], 2.0, 1.0);
    }
    if cheats & bonus::BIG_HEAD != 0 {
        scale_bones(world, &[0x12], 2.0, 1.0);
    }
    if cheats & bonus::SMALL_HEAD != 0 {
        scale_bones(world, &[0x12], 0.2, 0.5);
    }
    if cheats & bonus::LONG_BODY != 0 {
        world
            .bone_pose_mut(pose)
            .set_translation(1, &LONG_BODY_OFFSET);
    }
    if cheats & bonus::BIG_KAZOOIE_HEAD != 0 {
        scale_bones(world, &[0x6C], 2.0, 1.0);
    }
    if cheats & bonus::BIG_WINGS != 0 {
        scale_bones(world, &[0x64, 0x67], 2.0, 1.0);
    }
    if world.player_camera_submerged(slot) {
        scale_bones(world, &[root_bone], 0.9, 0.2);
    }
    if let Some(hook) = world.player(slot).animation.pose_hook {
        hook(world, pose, slot);
    }
}

/// Starts a player's animation block (`baanim_init`): a fresh controller without the smooth
/// transition, evaluated once, with [`bottles_bonus_pose`] as the pose callback and the player's
/// slot as its argument; no second controller and no hook; the normal update mode, the duration
/// range 0.01 to 100, the speed range 0 to 1000 over the durations 0.1 to 10 (scaling off, the
/// factor 1), the root bone 3, not pinned. The root offset is left as it was.
///
/// The original overwrites the block's handles without freeing: a controller that was there
/// stays in the pool, as does the second one.
#[doc(alias = "baanim_init")]
pub fn init_animation<W: BottlesBonusBounds>(world: &mut W, slot: PlayerSlot) {
    let settings = *world.animation_settings();
    let mut cache = std::mem::take(world.pose_cache_mut());
    let mut controller = AnimationController::new(&mut cache, &settings);
    controller.set_smooth_transition(false);
    let outcome = catch_unwind(AssertUnwindSafe(|| controller.evaluate(&mut cache, world)));
    *world.pose_cache_mut() = cache;
    controller.set_pose_callback(Some(bottles_bonus_pose::<W>));
    let player = world.player_mut(slot);
    controller.set_pose_callback_argument(player.slot.0);
    let block = &mut player.animation;
    block.secondary = None;
    block.controller = Some(controller);
    block.pose_hook = None;
    block.set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.set_duration_range(0.01, 100.0);
    block.set_speed_range(0.0, 1000.0, 0.1, 10.0);
    block.set_pins_root_bone(0);
    block.set_root_bone(3);
    block.scales_duration = false;
    block.duration_scale = 1.0;
    outcome.unwrap_or_else(|panic| resume_unwind(panic));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::test_world::TestWorld;
    use bt_render::animation::controller::Direction;

    fn primed() -> PlayerAnimation<TestWorld> {
        PlayerAnimation {
            controller: Some(AnimationController::new(
                &mut PoseCache::new(),
                &AnimationSettings::new(0),
            )),
            ..Default::default()
        }
    }

    #[test]
    fn the_setters_keep_the_parts_the_original_keeps() {
        let mut block = PlayerAnimation::<TestWorld>::default();
        block.set_root_bone(0x1_0003);
        block.set_pins_root_bone(0x1FF);
        assert_eq!((block.root_bone, block.pins_root_bone), (3, 0xFF));
        block.set_duration_range(0.01, 100.0);
        assert_eq!((block.duration_min, block.duration_max), (0.01, 100.0));
    }

    #[test]
    fn the_speed_range_turns_the_scale_off_and_the_scale_turns_it_on() {
        let mut block = PlayerAnimation::<TestWorld>::default();
        block.set_duration_scale(2.0);
        assert!(block.scales_duration);
        block.set_speed_range(0.0, 1000.0, 0.1, 10.0);
        assert!(!block.scales_duration);
        assert_eq!(block.duration_scale, 2.0);
        assert_eq!(block.relative_duration_max, 10.0);
        block.set_duration_scale(0.5);
        assert!(block.scales_duration);
    }

    #[test]
    fn the_normal_mode_becomes_the_dual_mode_with_a_second_controller_only() {
        let mut block = PlayerAnimation::<TestWorld>::default();
        block.set_update_mode(PlayerAnimUpdateMode::NORMAL);
        assert_eq!(block.mode, PlayerAnimUpdateMode::NORMAL);
        block.secondary = primed().controller;
        block.set_update_mode(PlayerAnimUpdateMode::NORMAL);
        assert_eq!(block.mode, PlayerAnimUpdateMode::DUAL);
        block.set_update_mode(PlayerAnimUpdateMode::SCALE_TO_VERTICAL_SPEED);
        assert_eq!(block.mode, PlayerAnimUpdateMode::SCALE_TO_VERTICAL_SPEED);
    }

    #[test]
    #[should_panic(expected = "the block has no controller")]
    fn a_reader_before_the_init_panics() {
        let _ = PlayerAnimation::<TestWorld>::default().timer();
    }

    #[test]
    fn the_second_controller_may_be_missing() {
        let mut block = PlayerAnimation::<TestWorld>::default();
        assert!(block.secondary().is_none());
        assert!(block.secondary_mut().is_none());
    }

    #[test]
    fn the_play_helpers_set_what_the_original_sets() {
        let settings = AnimationSettings::new(0);
        let mut block = primed();
        block.play_once_from(&settings, 0x1_0021, 2.5, 0.25);
        let controller = block.controller();
        assert_eq!(controller.animation_index(), 0x21);
        assert_eq!(controller.duration(), 2.5);
        assert_eq!(controller.start_position(), 0.25);
        assert_eq!(controller.playback_type(), PlaybackType::Once);
        assert!(!controller.smooth_transition());
        assert_eq!(controller.direction(), Direction::Forward);

        block.play_loop_smooth(&settings, 7, 1.0);
        let controller = block.controller();
        assert_eq!(controller.playback_type(), PlaybackType::Loop);
        assert!(controller.smooth_transition());
        assert_eq!(controller.start_position(), 0.0);
    }

    #[test]
    fn the_end_is_a_subrange_from_the_start_played_once() {
        let mut block = primed();
        block.set_end(0.75);
        assert_eq!(block.controller().subrange(), (0.0, 0.75));
        assert_eq!(block.controller().playback_type(), PlaybackType::Once);
        block.set_end_and_duration(0.5, 3.0);
        assert_eq!(block.controller().subrange(), (0.0, 0.5));
        assert_eq!(block.controller().duration(), 3.0);
    }

    #[test]
    fn the_readers_ask_the_primary_controller() {
        let mut block = primed();
        block.set_animation_timer(0.5);
        assert_eq!(block.timer(), 0.5);
        assert!(!block.is_stopped() || block.controller().is_stopped());
        assert!(block.is_at(0.25));
        assert!(!block.is_at(0.75));
        block.root_offset = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(block.root_offset(), Vec3::new(1.0, 2.0, 3.0));
    }
}
