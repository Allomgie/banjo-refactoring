//! The animation object embedded in an animation controller: it evaluates
//! an animation at its timer into a pose buffer, cross-fades the previous
//! pose into the new one, and runs an optional post-process callback
//! (`core2/1E64F00.c`, the second part: 31 functions).
//!
//! # What the original does
//!
//! The object (0x20 bytes, at +0x1C of the controller) holds the animation's
//! asset id, its timer and a blend factor, and two or three *slots* of the
//! pose cache ([`PoseCache`]). Two slots are the double buffer: the current
//! pose and the other one, the previous pose, which a new animation fades
//! from. The third slot (mode [`PoseMode::Triple`], the one the controller
//! uses) holds the animation's own pose while the current slot receives the
//! blend of the previous pose and the new one.
//!
//! Once per frame the owner calls [`AnimationInstance::evaluate`]:
//!
//! 1. A pending command is carried out: [`PoseCommand::SwapPoses`] (a new
//!    animation starts and fades from the old one) makes the other slot the
//!    current one, [`PoseCommand::ResetPose`] (a new animation starts
//!    without a fade) sets the current pose to the identity.
//! 2. The animation asset is evaluated at the timer into a pose buffer.
//! 3. While the blend factor is below 1 (in the three-slot evaluation also
//!    for one more frame after it has reached 1,
//!    [`AnimationInstance::mark_transition_finished`]), the previous pose and
//!    the new pose are blended into the current slot.
//! 4. The callback, if there is one, post-processes the current pose.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8008BBF0` | [`AnimationInstance::reset_slot_pose`] |
//! | `func_8008BC2C` | [`AnimationInstance::reset_current_pose`] |
//! | `func_8008BC4C` | [`AnimationInstance::reset_third_pose`] |
//! | `func_8008BC6C` | [`AnimationInstance::slot_holds_pose`] |
//! | `func_8008BC94` | [`AnimationInstance::current_pose_held`] |
//! | `func_8008BCB4` | [`AnimationInstance::other_pose_held`] |
//! | `func_8008BCEC` | [`AnimationInstance::slot_pose`] |
//! | `func_8008BD1C` | [`AnimationInstance::current_pose`] |
//! | `func_8008BD3C` | [`AnimationInstance::other_pose`] |
//! | `func_8008BD74` | [`AnimationInstance::third_pose`] |
//! | `func_8008BD94` | [`AnimationInstance::evaluate_double_buffered`] |
//! | `func_8008BEB4` | [`AnimationInstance::evaluate_triple_buffered`] |
//! | `func_8008C038` | [`AnimationInstance::evaluate`] |
//! | `func_8008C0AC` | [`AnimationInstance::request_pose_swap`] |
//! | `func_8008C0B8` | [`AnimationInstance::byte_size`] |
//! | `func_8008C0C0` | [`AnimationInstance::animation_id`] |
//! | `func_8008C0C8` | [`AnimationInstance::timer`] |
//! | `func_8008C0D0` | [`AnimationInstance::blend`] |
//! | `func_8008C0D8` | [`AnimationInstance::release_slots`] |
//! | `func_8008C124` | [`AnimationInstance::new`] |
//! | `func_8008C1B8` | [`AnimationInstance::set_animation_id`] |
//! | `func_8008C1C0` | [`AnimationInstance::set_timer`] |
//! | `func_8008C1CC` | [`AnimationInstance::set_use_span`] |
//! | `func_8008C1D4` | [`AnimationInstance::set_callback`] |
//! | `func_8008C1DC` | [`AnimationInstance::set_callback_argument`] |
//! | `func_8008C1E4` | [`AnimationInstance::set_blend`] |
//! | `func_8008C1F0` | [`AnimationInstance::mark_transition_finished`] |
//! | `func_8008C200` | [`AnimationInstance::build_bone_matrices_with_overrides`] |
//! | `func_8008C238` | [`AnimationInstance::build_bone_matrices`] |
//! | `func_8008C270` | [`AnimationInstance::request_pose_reset`] |
//! | `func_8008C27C` | [`AnimationInstance::current_pose`] (the same function) |
//!
//! # Equivalence decisions
//!
//! * **The animation asset and its evaluation** are two calls on
//!   [`AnimationEvaluator`]: `func_800D674C` (the asset cache,
//!   `bt_assets::cache`) and `func_800E0170`
//!   (`bt_assets::anim::Animation::write_pose`, which needs the keyframe
//!   evaluator and the bone pose store of `core2/1EB9DB0` and
//!   `core2/1EB93C0`). The pose buffers are the pose buffer library's
//!   ([`PoseBuffers`]); a port of that library implements the traits.
//! * **The callback.** The original stores a function pointer and an
//!   argument. [`PostProcess`] is a Rust function over the environment, the
//!   pose and the argument; the oracle cannot take a function pointer from a
//!   case word, so the comparison covers the stores of the callback and
//!   keeps it empty on the paths that run the animation. Calling it is
//!   covered by unit tests \[A\].
//! * **The words of the object** that the original types as bytes are
//!   `bool`s and enums here ([`PoseCommand`], [`PoseMode`]): the first
//!   frame, the finished transition and the use-span flag are only ever
//!   written as 0 or 1; the command as 0, 1 or 2; the mode is only tested
//!   for 1.
//! * **Missing arguments.** `func_8008C1D4` and `func_8008C1DC` are
//!   declared with the callback and the argument, but their callers in
//!   `core2/anctrl.c` (`func_8008AEE4`, `func_8008AF04`) pass them on from
//!   their own second parameter, which the C declares without (a K&R
//!   artefact). The port takes the value as an explicit parameter.
//! * **The third slot** is a word of the object in both modes. In
//!   [`PoseMode::Double`] the original never sets it, and the third-slot
//!   functions (`func_8008BC4C`, `func_8008BD74`) read it whatever the mode,
//!   so the port keeps three slots next to the mode rather than an
//!   `Option` for the third.
//! * **Return values.** `func_8008C200`, `func_8008C238`, `func_8008BC2C`,
//!   `func_8008BC4C`, `func_8008BC6C` and the others declared `int` without
//!   a `return` hand on the result of their last call, or nothing. The
//!   port returns the pose or the flag where the callers read it
//!   (`func_8008BC6C` to `func_8008BD74`) and nothing for the two
//!   matrix builders, whose last call is `void`.

use super::pose_cache::{PoseCache, PoseSlot};
use super::{AnimationEvaluator, PoseBuffers, PosedModelDrawing};

/// The bytes of the object in the original (`func_8008C0B8`).
pub const ANIMATION_BYTE_SIZE: i32 = 0x20;

/// The pose slots the object has in mode [`PoseMode::Triple`].
const SLOT_COUNT: usize = 3;

/// The index of the third slot.
const THIRD_SLOT: usize = 2;

/// How many slots an animation uses (the mode byte at +0x1C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc(alias = "LocalObject")]
pub enum PoseMode {
    /// Two slots, the double buffer ([`AnimationInstance::evaluate_double_buffered`]).
    Double,
    /// Three slots ([`AnimationInstance::evaluate_triple_buffered`]); the
    /// mode the controller uses.
    Triple,
}

/// What the next evaluation does to the poses first (the byte at +0x1B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoseCommand {
    /// Nothing.
    None,
    /// A new animation fades in from the old one: the other slot becomes the
    /// current one (`func_8008C0AC`).
    SwapPoses,
    /// A new animation starts without a fade: the current pose is reset to
    /// the identity (`func_8008C270`).
    ResetPose,
}

/// The function that post-processes the current pose after the animation has
/// been evaluated: the environment, the pose and the argument set with
/// [`AnimationInstance::set_callback_argument`]. The player's bone scaling
/// is one.
pub type PostProcess<E> = fn(&mut E, <E as PoseBuffers>::Buffer, i32);

/// The animation object embedded in an animation controller (0x20 bytes).
#[derive(Debug)]
#[doc(alias = "LocalObject")]
#[doc(alias = "Animation")]
pub struct AnimationInstance<E: AnimationEvaluator> {
    callback: Option<PostProcess<E>>,
    callback_argument: i32,
    current_slot: usize,
    slots: [PoseSlot; SLOT_COUNT],
    timer: f32,
    blend: f32,
    animation_id: i16,
    transition_finished: bool,
    command: PoseCommand,
    mode: PoseMode,
    first_frame: bool,
    use_span: bool,
}

impl<E: AnimationEvaluator> Clone for AnimationInstance<E> {
    fn clone(&self) -> Self {
        AnimationInstance {
            callback: self.callback,
            callback_argument: self.callback_argument,
            current_slot: self.current_slot,
            slots: self.slots,
            timer: self.timer,
            blend: self.blend,
            animation_id: self.animation_id,
            transition_finished: self.transition_finished,
            command: self.command,
            mode: self.mode,
            first_frame: self.first_frame,
            use_span: self.use_span,
        }
    }
}

impl<E: AnimationEvaluator> AnimationInstance<E> {
    /// Rebuilds the object from its words, for the harness and the tests:
    /// the callback and its argument, the current slot (0 or 1), the three
    /// slots, the timer and blend, the animation id, the transition flag, the
    /// command, the mode, the first-frame flag and the use-span flag.
    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        callback: Option<PostProcess<E>>,
        callback_argument: i32,
        current_slot: usize,
        slots: [PoseSlot; 3],
        timer: f32,
        blend: f32,
        animation_id: i16,
        transition_finished: bool,
        command: PoseCommand,
        mode: PoseMode,
        first_frame: bool,
        use_span: bool,
    ) -> Self {
        AnimationInstance {
            callback,
            callback_argument,
            current_slot,
            slots,
            timer,
            blend,
            animation_id,
            transition_finished,
            command,
            mode,
            first_frame,
            use_span,
        }
    }

    /// Creates the object in `mode`: animation 0, timer 0, blend 1, no
    /// callback, no command, first frame, and two slots claimed from the
    /// pose cache, three in [`PoseMode::Triple`] (`func_8008C124`). The
    /// original does not set the callback's argument, the use-span flag and,
    /// in [`PoseMode::Double`], the third slot; they are zero here, as in a
    /// new block of the heap.
    #[doc(alias = "func_8008C124")]
    pub fn new(mode: PoseMode, cache: &mut PoseCache) -> Self {
        let mut instance = AnimationInstance {
            callback: None,
            // The original leaves the argument as it was in the new block.
            callback_argument: 0,
            current_slot: 0,
            slots: [PoseSlot::NONE; SLOT_COUNT],
            timer: 0.0,
            blend: 1.0,
            animation_id: 0,
            transition_finished: false,
            command: PoseCommand::None,
            mode,
            first_frame: true,
            use_span: false,
        };
        instance.slots[0] = cache.claim_slot();
        instance.slots[1] = cache.claim_slot();
        if instance.mode == PoseMode::Triple {
            instance.slots[THIRD_SLOT] = cache.claim_slot();
        }
        instance
    }

    /// The slot with index 0, 1 or 2.
    pub fn slot(&self, index: usize) -> PoseSlot {
        self.slots[index]
    }

    /// The index of the current slot (0 or 1).
    pub fn current_slot_index(&self) -> usize {
        self.current_slot
    }

    /// The slots the object has claimed.
    pub fn mode(&self) -> PoseMode {
        self.mode
    }

    /// The pending command.
    pub fn command(&self) -> PoseCommand {
        self.command
    }

    /// Whether the next evaluation is the animation's first (the flag at
    /// +0x1D).
    pub fn first_frame(&self) -> bool {
        self.first_frame
    }

    /// Whether the transition has just finished and the blend runs once more
    /// (the byte at +0x1A).
    pub fn transition_finished(&self) -> bool {
        self.transition_finished
    }

    /// Whether the evaluation passes the animation's frame span to the
    /// keyframe evaluator (the byte at +0x1E).
    pub fn use_span(&self) -> bool {
        self.use_span
    }

    /// The post-process callback.
    pub fn callback(&self) -> Option<PostProcess<E>> {
        self.callback
    }

    /// The argument the callback gets.
    pub fn callback_argument(&self) -> i32 {
        self.callback_argument
    }

    /// The index of the other slot: 0 when the current one is not 0, else 1.
    fn other_slot_index(&self) -> usize {
        if self.current_slot != 0 { 0 } else { 1 }
    }

    /// Makes the slot's pose the identity pose, allocating its buffer first
    /// if it has none (`func_8008BBF0`). A buffer the cache has just
    /// allocated is the identity already.
    #[doc(alias = "func_8008BBF0")]
    pub fn reset_slot_pose(&self, index: usize, cache: &mut PoseCache, env: &mut E) {
        let lease = cache.refresh_slot(self.slots[index], env);
        if !lease.newly_allocated {
            env.reset_pose_to_identity(lease.buffer);
        }
    }

    /// Resets the current slot's pose to the identity (`func_8008BC2C`).
    #[doc(alias = "func_8008BC2C")]
    pub fn reset_current_pose(&self, cache: &mut PoseCache, env: &mut E) {
        self.reset_slot_pose(self.current_slot, cache, env);
    }

    /// Resets the third slot's pose to the identity (`func_8008BC4C`).
    #[doc(alias = "func_8008BC4C")]
    pub fn reset_third_pose(&self, cache: &mut PoseCache, env: &mut E) {
        self.reset_slot_pose(THIRD_SLOT, cache, env);
    }

    /// Whether the slot holds a pose buffer (`func_8008BC6C`).
    #[doc(alias = "func_8008BC6C")]
    pub fn slot_holds_pose(&self, index: usize, cache: &PoseCache) -> bool {
        cache.slot_holds_buffer(self.slots[index])
    }

    /// Whether the current slot holds a pose buffer (`func_8008BC94`).
    #[doc(alias = "func_8008BC94")]
    pub fn current_pose_held(&self, cache: &PoseCache) -> bool {
        self.slot_holds_pose(self.current_slot, cache)
    }

    /// Whether the other slot holds a pose buffer (`func_8008BCB4`).
    #[doc(alias = "func_8008BCB4")]
    pub fn other_pose_held(&self, cache: &PoseCache) -> bool {
        self.slot_holds_pose(self.other_slot_index(), cache)
    }

    /// The pose buffer of the slot; the cache allocates one if it has none
    /// (`func_8008BCEC`).
    #[doc(alias = "func_8008BCEC")]
    pub fn slot_pose(&self, index: usize, cache: &mut PoseCache, env: &mut E) -> E::Buffer {
        cache.refresh_slot(self.slots[index], env).buffer
    }

    /// The current pose (`func_8008BD1C`; `func_8008C27C` is the same call).
    #[doc(alias = "func_8008BD1C")]
    #[doc(alias = "func_8008C27C")]
    pub fn current_pose(&self, cache: &mut PoseCache, env: &mut E) -> E::Buffer {
        self.slot_pose(self.current_slot, cache, env)
    }

    /// The other pose, the previous one (`func_8008BD3C`).
    #[doc(alias = "func_8008BD3C")]
    pub fn other_pose(&self, cache: &mut PoseCache, env: &mut E) -> E::Buffer {
        self.slot_pose(self.other_slot_index(), cache, env)
    }

    /// The third pose (`func_8008BD74`).
    #[doc(alias = "func_8008BD74")]
    pub fn third_pose(&self, cache: &mut PoseCache, env: &mut E) -> E::Buffer {
        self.slot_pose(THIRD_SLOT, cache, env)
    }

    /// Evaluates the animation into the current pose, blended with the other
    /// pose while the blend factor is below 1 (`func_8008BD94`). The
    /// two-slot version.
    #[doc(alias = "func_8008BD94")]
    pub fn evaluate_double_buffered(&mut self, cache: &mut PoseCache, env: &mut E) {
        if self.command == PoseCommand::SwapPoses && self.current_pose_held(cache) {
            self.current_slot = self.other_slot_index();
        }
        self.command = PoseCommand::None;
        // The evaluation below touches only the current slot's entry, so the
        // other slot holds a buffer after it as before.
        let blending = self.blend < 1.0 && self.other_pose_held(cache);
        let asset = env.animation_asset(self.animation_id);
        let pose = self.current_pose(cache, env);
        env.evaluate_animation(asset, self.timer, self.use_span, pose);
        if blending {
            let destination = self.current_pose(cache, env);
            let from = self.other_pose(cache, env);
            let to = self.current_pose(cache, env);
            env.blend_poses(destination, from, to, self.blend);
        }
    }

    /// Evaluates the animation into the third pose and blends the other pose
    /// and the third into the current one while the blend factor is below 1
    /// or the transition has just finished (`func_8008BEB4`). The
    /// three-slot version; without a blend the animation goes straight into
    /// the current pose.
    #[doc(alias = "func_8008BEB4")]
    pub fn evaluate_triple_buffered(&mut self, cache: &mut PoseCache, env: &mut E) {
        let command = self.command;
        if command == PoseCommand::SwapPoses && !self.first_frame {
            if self.current_pose_held(cache) {
                self.current_slot = self.other_slot_index();
                self.reset_third_pose(cache, env);
            }
        } else if command == PoseCommand::ResetPose {
            self.reset_current_pose(cache, env);
        }
        self.command = PoseCommand::None;
        if (self.blend < 1.0 || self.transition_finished)
            && self.other_pose_held(cache)
            && !self.first_frame
        {
            self.transition_finished = false;
            let asset = env.animation_asset(self.animation_id);
            let third = self.third_pose(cache, env);
            env.evaluate_animation(asset, self.timer, self.use_span, third);
            let destination = self.current_pose(cache, env);
            let from = self.other_pose(cache, env);
            let to = self.third_pose(cache, env);
            env.blend_poses(destination, from, to, self.blend);
            return;
        }
        let asset = env.animation_asset(self.animation_id);
        let pose = self.current_pose(cache, env);
        env.evaluate_animation(asset, self.timer, self.use_span, pose);
        if self.first_frame && self.animation_id != 0 {
            self.first_frame = false;
        }
    }

    /// The per-frame evaluation: the animation into the pose, then the
    /// callback if there is one (`func_8008C038`).
    #[doc(alias = "func_8008C038")]
    pub fn evaluate(&mut self, cache: &mut PoseCache, env: &mut E) {
        if self.mode == PoseMode::Triple {
            self.evaluate_triple_buffered(cache, env);
        } else {
            self.evaluate_double_buffered(cache, env);
        }
        if let Some(callback) = self.callback {
            let pose = self.current_pose(cache, env);
            callback(env, pose, self.callback_argument);
        }
    }

    /// Orders the poses swapped at the next evaluation: a new animation fades
    /// in from the old one (`func_8008C0AC`).
    #[doc(alias = "func_8008C0AC")]
    pub fn request_pose_swap(&mut self) {
        self.command = PoseCommand::SwapPoses;
    }

    /// The bytes the object takes in the original (`func_8008C0B8`): 0x20.
    /// The Rust object has no size the callers could use; the number stays
    /// for the code that sizes the controller's block.
    #[doc(alias = "func_8008C0B8")]
    pub const fn byte_size() -> i32 {
        ANIMATION_BYTE_SIZE
    }

    /// The animation's asset id (`func_8008C0C0`).
    #[doc(alias = "func_8008C0C0")]
    pub fn animation_id(&self) -> i32 {
        i32::from(self.animation_id)
    }

    /// The animation's timer, from 0 to just under 1 (`func_8008C0C8`).
    #[doc(alias = "func_8008C0C8")]
    pub fn timer(&self) -> f32 {
        self.timer
    }

    /// The blend factor: 0 is the previous pose, 1 the new one
    /// (`func_8008C0D0`).
    #[doc(alias = "func_8008C0D0")]
    pub fn blend(&self) -> f32 {
        self.blend
    }

    /// Gives the pose slots back to the cache (`func_8008C0D8`): two, and the
    /// third in [`PoseMode::Triple`].
    #[doc(alias = "func_8008C0D8")]
    pub fn release_slots(&self, cache: &mut PoseCache, env: &mut E) {
        cache.release_slot(self.slots[0], env);
        cache.release_slot(self.slots[1], env);
        if self.mode == PoseMode::Triple {
            cache.release_slot(self.slots[THIRD_SLOT], env);
        }
    }

    /// Sets the animation's asset id (`func_8008C1B8`).
    #[doc(alias = "func_8008C1B8")]
    pub fn set_animation_id(&mut self, animation_id: i16) {
        self.animation_id = animation_id;
    }

    /// Sets the animation's timer (`func_8008C1C0`).
    #[doc(alias = "func_8008C1C0")]
    pub fn set_timer(&mut self, timer: f32) {
        self.timer = timer;
    }

    /// Sets whether the evaluation passes the frame span on
    /// (`func_8008C1CC`).
    #[doc(alias = "func_8008C1CC")]
    pub fn set_use_span(&mut self, use_span: bool) {
        self.use_span = use_span;
    }

    /// Sets the post-process callback (`func_8008C1D4`).
    #[doc(alias = "func_8008C1D4")]
    pub fn set_callback(&mut self, callback: Option<PostProcess<E>>) {
        self.callback = callback;
    }

    /// Sets the argument the callback gets (`func_8008C1DC`).
    #[doc(alias = "func_8008C1DC")]
    pub fn set_callback_argument(&mut self, argument: i32) {
        self.callback_argument = argument;
    }

    /// Sets the blend factor (`func_8008C1E4`).
    #[doc(alias = "func_8008C1E4")]
    pub fn set_blend(&mut self, blend: f32) {
        self.blend = blend;
    }

    /// Notes that the transition has reached its end, so the next
    /// three-slot evaluation blends once more (`func_8008C1F0`).
    #[doc(alias = "func_8008C1F0")]
    pub fn mark_transition_finished(&mut self) {
        self.transition_finished = true;
    }

    /// Builds the bone matrices of a model from the current pose, with the
    /// model's transform overrides (`func_8008C200`).
    #[doc(alias = "func_8008C200")]
    pub fn build_bone_matrices_with_overrides(
        &self,
        matrix_list: i16,
        skeleton: <E as PosedModelDrawing>::Skeleton,
        cache: &mut PoseCache,
        env: &mut E,
    ) where
        E: PosedModelDrawing,
    {
        let pose = self.current_pose(cache, env);
        env.build_bone_matrices_with_overrides(matrix_list, skeleton, pose);
    }

    /// Builds the bone matrices of a model from the current pose
    /// (`func_8008C238`).
    #[doc(alias = "func_8008C238")]
    pub fn build_bone_matrices(
        &self,
        matrix_list: i16,
        skeleton: <E as PosedModelDrawing>::Skeleton,
        cache: &mut PoseCache,
        env: &mut E,
    ) where
        E: PosedModelDrawing,
    {
        let pose = self.current_pose(cache, env);
        env.build_bone_matrices(matrix_list, skeleton, pose);
    }

    /// Orders the current pose reset to the identity at the next evaluation:
    /// a new animation starts without a fade (`func_8008C270`).
    #[doc(alias = "func_8008C270")]
    pub fn request_pose_reset(&mut self) {
        self.command = PoseCommand::ResetPose;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::fake::{Call, Fake};

    fn instance(mode: PoseMode) -> (AnimationInstance<Fake>, PoseCache) {
        let mut cache = PoseCache::new();
        cache.initialise();
        let instance = AnimationInstance::new(mode, &mut cache);
        (instance, cache)
    }

    #[test]
    fn a_new_object_claims_two_slots_and_three_in_triple_mode() {
        let (double, cache) = instance(PoseMode::Double);
        assert_eq!(double.slot(0), PoseSlot(1));
        assert_eq!(double.slot(1), PoseSlot(2));
        assert_eq!(double.slot(2), PoseSlot::NONE);
        assert_eq!(cache.entries().iter().filter(|e| e.used).count(), 2);
        let (triple, cache) = instance(PoseMode::Triple);
        assert_eq!(triple.slot(2), PoseSlot(3));
        assert_eq!(cache.entries().iter().filter(|e| e.used).count(), 3);
        assert_eq!(triple.blend(), 1.0);
        assert!(triple.first_frame());
        assert_eq!(triple.command(), PoseCommand::None);
    }

    #[test]
    fn the_first_triple_evaluation_goes_into_the_current_pose_and_ends_the_first_frame_with_an_id()
    {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(7);
        instance.set_timer(0.25);
        instance.set_use_span(true);
        instance.evaluate(&mut cache, &mut env);
        // The current slot's buffer is allocated (handle 1) by the request.
        assert_eq!(
            env.calls,
            vec![
                Call::Asset(7),
                Call::Allocate(1),
                Call::Buffer(1),
                Call::Evaluate(7, 0.25, true, 1),
            ]
        );
        assert!(!instance.first_frame());
    }

    #[test]
    fn the_first_frame_stays_while_the_animation_id_is_zero() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.evaluate(&mut cache, &mut env);
        assert!(instance.first_frame());
    }

    #[test]
    fn a_swap_exchanges_the_slots_and_a_fade_blends_the_other_pose_with_the_third() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(5);
        instance.evaluate(&mut cache, &mut env);
        // A second animation starts and fades in from the first.
        instance.request_pose_swap();
        instance.set_blend(0.5);
        instance.set_timer(0.5);
        env.calls.clear();
        instance.evaluate(&mut cache, &mut env);
        assert_eq!(instance.current_slot_index(), 1);
        assert_eq!(instance.command(), PoseCommand::None);
        // Slot 0 (handle 1) holds the old pose; the third slot gets a buffer
        // (handle 2) when it is reset, and slot 1, the new current one, gets
        // handle 3 when the blend asks for it.
        let blends: Vec<&Call> = env
            .calls
            .iter()
            .filter(|call| matches!(call, Call::Blend(..)))
            .collect();
        assert_eq!(blends, vec![&Call::Blend(3, 1, 2, 0.5)]);
    }

    #[test]
    fn a_finished_transition_blends_one_more_time() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(5);
        instance.evaluate(&mut cache, &mut env);
        instance.request_pose_swap();
        instance.set_blend(0.0);
        instance.evaluate(&mut cache, &mut env);
        instance.set_blend(1.0);
        instance.mark_transition_finished();
        env.calls.clear();
        instance.evaluate(&mut cache, &mut env);
        assert!(env.calls.iter().any(|call| matches!(call, Call::Blend(..))));
        assert!(!instance.transition_finished());
        env.calls.clear();
        instance.evaluate(&mut cache, &mut env);
        assert!(!env.calls.iter().any(|call| matches!(call, Call::Blend(..))));
    }

    #[test]
    fn a_reset_command_clears_the_current_pose_to_the_identity() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(5);
        instance.evaluate(&mut cache, &mut env);
        instance.request_pose_reset();
        env.calls.clear();
        instance.evaluate(&mut cache, &mut env);
        assert!(env.calls.contains(&Call::Identity(1)));
        assert_eq!(instance.command(), PoseCommand::None);
    }

    #[test]
    fn the_double_buffered_evaluation_swaps_and_blends_in_place() {
        let (mut instance, mut cache) = instance(PoseMode::Double);
        let mut env = Fake::default();
        instance.set_animation_id(4);
        instance.evaluate(&mut cache, &mut env);
        instance.request_pose_swap();
        instance.set_blend(0.25);
        env.calls.clear();
        instance.evaluate(&mut cache, &mut env);
        assert_eq!(instance.current_slot_index(), 1);
        let blends: Vec<&Call> = env
            .calls
            .iter()
            .filter(|call| matches!(call, Call::Blend(..)))
            .collect();
        // The pose is blended with itself as its second source.
        assert_eq!(blends, vec![&Call::Blend(2, 1, 2, 0.25)]);
    }

    thread_local! {
        static SEEN: std::cell::RefCell<Vec<(i16, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    fn record(_env: &mut Fake, pose: i16, argument: i32) {
        SEEN.with(|seen| seen.borrow_mut().push((pose, argument)));
    }

    #[test]
    fn the_callback_gets_the_current_pose_and_its_argument_after_the_evaluation() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(3);
        instance.set_callback(Some(record));
        instance.set_callback_argument(42);
        instance.evaluate(&mut cache, &mut env);
        assert_eq!(SEEN.with(|seen| seen.borrow().clone()), vec![(1, 42)]);
        instance.set_callback(None);
        instance.evaluate(&mut cache, &mut env);
        assert_eq!(SEEN.with(|seen| seen.borrow().len()), 1);
    }

    #[test]
    fn the_matrix_builders_get_the_current_pose() {
        let (instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.build_bone_matrices(9, 0x1234, &mut cache, &mut env);
        instance.build_bone_matrices_with_overrides(8, 0x4321, &mut cache, &mut env);
        assert!(env.calls.contains(&Call::Matrices(9, 0x1234, 1)));
        assert!(
            env.calls
                .contains(&Call::MatricesWithOverrides(8, 0x4321, 1))
        );
    }

    #[test]
    fn releasing_the_slots_gives_the_buffers_back() {
        let (mut instance, mut cache) = instance(PoseMode::Triple);
        let mut env = Fake::default();
        instance.set_animation_id(3);
        instance.evaluate(&mut cache, &mut env);
        env.calls.clear();
        instance.release_slots(&mut cache, &mut env);
        assert_eq!(env.calls, vec![Call::Release(1)]);
        assert!(cache.entries().iter().all(|entry| !entry.used));
    }
}
