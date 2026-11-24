//! The backpack and its pose (`Backpack`, `BackpackPose`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/backpack.md` fills it in
//! its own step. Wave 4c's step K0-G ports the four functions that K0-c deferred for want of a
//! constructible player: [`free_controller`] (`__babackpack_free`), [`create_controller`]
//! (`func_8080003C_babackpack`), [`backpack_asset`] (`babackpack_entrypoint_1`) and
//! [`vertex_block`] (`func_8080021C_babackpack`).
//!
//! Equivalence decisions:
//! - The controller of state 7 is the backpack's own field (`controller`, `None` for NULL); the
//!   pose cache is taken out of the world while the controller claims or gives back its slots
//!   (the world is the controller's evaluator too), as the animation pool does.
//! - `__babackpack_free` frees whatever the pointer holds; with no controller the original
//!   reads through NULL: the port panics (glitch candidate).
//! - `func_8080003C_babackpack` reads the player's own animation timer
//!   (`baanim_getTimer`, the timer of the player's animation controller); a player without one
//!   panics (the original reads through NULL).

use crate::actors::framework::world::{
    AssetRef, EngineWorld, ModelRenderWorld, ModelWorld, VertexBufferRef,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::controller::PlaybackType;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;

/// T1. The backpack (`BaBackpack`, 0x18 bytes). Generic over the world: it
/// holds an animation controller of its own (the interface's
/// `backpack: Backpack` becomes `Backpack<W>`; 4c §3.2 lets a block become
/// generic and asks the group to say so).
pub struct Backpack<W: AnimationEvaluator> {
    /// +0x00: the model's asset id; 0 none \[O4: kept as the id, the attach compares it with 0\].
    pub model_id: i32,
    pub points: Option<ModelPointsHandle>, // +0x04 [O4]
    pub instance: Option<InstanceId>,      // +0x08 (u8) [O4]
    /// +0x09: flips at every draw of a model with a variant \[O1: XOR with 1\].
    pub buffer_flip: u8,
    /// +0x0A: the model has the section of a vertex variant \[O1: 0 and 1\].
    pub has_variant: bool,
    pub state: BackpackState, // +0x0C [O2]
    pub scale: f32,           // +0x10
    /// +0x14: the controller of state 7 (`None` in every other state) \[O4\].
    pub controller: Option<AnimationController<W>>,
}

impl<W: AnimationEvaluator> Default for Backpack<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            model_id: Default::default(),
            points: Default::default(),
            instance: Default::default(),
            buffer_flip: Default::default(),
            has_variant: Default::default(),
            state: Default::default(),
            scale: Default::default(),
            controller: Default::default(),
        }
    }
}

/// T3. The backpack's pose (`packctrl`, 0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BackpackPose {
    /// +0x00 to +0x0C: the x rotations of the four strap bones (`BoneOverrides::set_angles`).
    pub angles: [f32; 4],
    /// +0x10: the translation of the backpack's bone (`BoneOverrides::set_translation`).
    pub offset: Vec3,
    pub mode: BackpackPoseMode, // +0x1C [O2]
}

/// T4. How the backpack hangs (+0x1C) \[O2: the low byte of the argument; the switch knows 0 to 5\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BackpackPoseMode(pub u8);
impl BackpackPoseMode {
    pub const OFF: Self = Self(0);
    pub const REST: Self = Self(1);
    /// 2: the straps swing (walking).
    pub const SWING: Self = Self(2);
    /// 3, 4: swinging and lowered (swimming, climbing); 4 with the smaller first angle.
    pub const SWING_LOW: Self = Self(3);
    pub const SWING_LOW_SOFT: Self = Self(4);
    /// 5: the angles 0, the offset cleared, both switches on.
    pub const STILL: Self = Self(5);
}

/// T2. What hangs on the back (+0x0C) \[O2: the setter stores any value; the switch knows 0 to 7\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BackpackState(pub i32);
impl BackpackState {
    /// 0: nothing; the model does not draw the backpack.
    pub const OFF: Self = Self(0);
    /// 1: the points and the instance released (the init's state).
    pub const EMPTY: Self = Self(1);
    /// 2 to 6: the fixed pack models (the pack whack, the taxi pack, the sack pack, the shack pack, the snooze pack).
    pub const OPEN: Self = Self(2);
    pub const TAXI: Self = Self(3);
    pub const SACK: Self = Self(4);
    pub const SHACK: Self = Self(5);
    pub const SNOOZE: Self = Self(6);
    /// 7: Kazooie's form model with its own animation (the Breegull bash).
    pub const BREEGULL: Self = Self(7);
}

/// The animation the backpack's controller plays in state 7 (the Breegull bash's pack).
const CONTROLLER_ANIMATION: i16 = 0x21;
/// How long the backpack's animation lasts: far longer than it plays (the playback is "once").
const CONTROLLER_DURATION: f32 = 1000.0;

/// Frees the backpack's controller (state 7's) and clears the field.
///
/// # Panics
///
/// "free_controller: the backpack has no controller" where the original reads through NULL
/// (glitch candidate).
#[doc(alias = "__babackpack_free")]
pub fn free_controller<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let controller = world
        .player_mut(player)
        .backpack
        .controller
        .take()
        .expect("free_controller: the backpack has no controller");
    let mut cache = std::mem::take(world.pose_cache_mut());
    controller.free(&mut cache, world);
    *world.pose_cache_mut() = cache;
}

/// Makes the backpack's controller: a new one that plays the animation 0x21 once, without a smooth
/// transition, from the player's animation timer, for 1000 seconds, started and evaluated once.
///
/// # Panics
///
/// "create_controller: the player has no animation controller" where the original reads the
/// player's timer through NULL (glitch candidate).
#[doc(alias = "func_8080003C_babackpack")]
pub fn create_controller<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let timer = world
        .player(player)
        .animation
        .controller
        .as_ref()
        .expect("create_controller: the player has no animation controller")
        .animation_timer();
    let settings = *world.animation_settings();
    let mut cache = std::mem::take(world.pose_cache_mut());
    let mut controller =
        bt_render::animation::controller::AnimationController::new(&mut cache, &settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(CONTROLLER_ANIMATION);
    controller.set_animation_timer(timer);
    controller.set_playback_type(PlaybackType::Once);
    controller.set_duration(CONTROLLER_DURATION);
    controller.start();
    controller.evaluate(&mut cache, world);
    *world.pose_cache_mut() = cache;
    world.player_mut(player).backpack.controller = Some(controller);
}

/// The backpack model's asset, loaded on a miss; `None` while the model id is 0 and when the cache
/// cannot give it.
#[doc(alias = "babackpack_entrypoint_1")]
pub fn backpack_asset<W: PlayersState + ModelWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<AssetRef> {
    let id = world.player(player).backpack.model_id;
    if id == 0 {
        return None;
    }
    // The original passes the word to a function of a 16-bit id.
    world.cached_asset(id as u16)
}

/// The vertex buffer of the backpack's instance for the current flip; `None` without an instance.
#[doc(alias = "func_8080021C_babackpack")]
pub fn vertex_block<W: PlayersState + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<VertexBufferRef> {
    let backpack = &world.player(player).backpack;
    let (instance, flip) = (backpack.instance, u32::from(backpack.buffer_flip));
    instance?;
    world.instance_buffer(instance, flip)
}
