//! The player's animation (`PlayerAnimation`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/animation.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerAnimUpdateMode;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::PoseBuffers;
use bt_render::animation::controller::AnimationController;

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
