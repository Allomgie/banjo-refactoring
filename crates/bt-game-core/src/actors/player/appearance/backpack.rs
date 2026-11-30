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
use crate::actors::player::appearance::animation::{AnimationBounds, current_pose};
use crate::actors::player::appearance::face::apply_part_selectors;
use crate::actors::player::appearance::model::form_model;
use crate::actors::player::appearance::model_draw::ModelDrawServices;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{Player, Players};
use crate::session::SessionWorld;
use crate::subsystems::camera::CameraState;
use crate::world::manager::ManagerWorld;
use bt_assets::model::Section;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::controller::PlaybackType;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::points::ModelPoints;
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

/// Draws the backpack model at the player's model: its points, vertex block and packed vertices
/// are set; in state 7 its own controller follows the player's animation timer, is evaluated and
/// gives the pose (and the part selectors of the form model), in every other state the player's
/// pose is the one; the model is drawn at the position, rotation and pivot the player's draw
/// passes, at the backpack's scale; a model with a vertex variant flips its buffer afterwards
/// (`babackpack_entrypoint_3`). The original's fourth argument (the player's scale) is not read.
///
/// # Panics
///
/// "draw_backpack: the backpack has no vertex instance" (the original reads the packed
/// vertices of instance 0) and "draw_backpack: the backpack has no controller in state 7"
/// where the original reads through NULL (glitch candidates), and as
/// [`current_pose`] and
/// [`apply_part_selectors`].
#[doc(alias = "babackpack_entrypoint_3")]
#[doc(alias = "_babackpack_entrypoint_3")]
pub fn draw_backpack<W>(
    world: &mut W,
    player: PlayerSlot,
    list: &mut DisplayList,
    position: &Vec3,
    rotation: &Vec3,
    pivot: Option<&Vec3>,
) where
    W: AnimationBounds + ModelWorld + ModelRenderWorld + CameraState + ModelDrawServices,
{
    let backpack = &world.player(player).backpack;
    let (points, instance, state, model_id) = (
        backpack.points,
        backpack.instance,
        backpack.state,
        backpack.model_id,
    );
    world.set_point_buffer(points);
    let block = vertex_block(world, player);
    world.set_vertex_block(block);
    world.set_packed_vertices_of(
        instance.expect("draw_backpack: the backpack has no vertex instance"),
    );
    if state == BackpackState::BREEGULL {
        let timer = world.player(player).animation.timer();
        let mut controller = world
            .player_mut(player)
            .backpack
            .controller
            .take()
            .expect("draw_backpack: the backpack has no controller in state 7");
        let mut cache = std::mem::take(world.pose_cache_mut());
        controller.set_animation_timer(timer);
        controller.evaluate(&mut cache, world);
        let pose = controller.current_pose(&mut cache, world);
        *world.pose_cache_mut() = cache;
        world.player_mut(player).backpack.controller = Some(controller);
        world.set_bone_matrix_variant(pose);
        apply_part_selectors(world, player, model_id);
    } else {
        let pose = current_pose(world, player);
        world.set_bone_matrix_variant(pose);
    }
    let scale = world.player(player).backpack.scale;
    let asset = backpack_asset(world, player);
    world.draw_model_with_pivot(list, position, rotation, scale, pivot, asset);
    let backpack = &mut world.player_mut(player).backpack;
    if backpack.has_variant {
        backpack.buffer_flip ^= 1;
    }
}

impl<W: AnimationEvaluator> Players<W> {
    /// What rides in the backpack: the handover's word (`_bapackctrl_entrypoint_1`; the original has
    /// no `return` and hands out the register of the handover's getter, as its callers use it).
    #[doc(alias = "_bapackctrl_entrypoint_1")]
    #[doc(alias = "bapackctrl_entrypoint_1")]
    pub fn pack_passenger(&self) -> i32 {
        self.handover.backpack_occupied()
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Chooses how the backpack hangs (`_bapackctrl_entrypoint_5`): the mode's low byte is stored;
    /// modes 0 to 5 set the switches, the spring angles and the offset; any other mode changes
    /// nothing else; then the angles and the offset go to the bone overrides.
    #[doc(alias = "bapackctrl_entrypoint_5")]
    pub fn set_backpack_pose(&mut self, mode: u32) {
        let pose = &mut self.backpack_pose;
        let overrides = &mut self.bone_overrides;
        pose.mode = BackpackPoseMode(mode as u8);
        let swing = [80.0, 13.0, 50.0, 40.0];
        match mode {
            0 | 1 => overrides.set_switches(0, 0),
            2 => {
                overrides.set_switches(1, 0);
                pose.angles = swing;
            }
            3 => {
                overrides.set_switches(1, 1);
                pose.angles = swing;
                pose.offset = Vec3::new(0.0, -0.2, -0.4);
            }
            4 => {
                overrides.set_switches(1, 1);
                pose.angles = [50.0, 13.0, 50.0, 40.0];
                pose.offset = Vec3::new(0.0, -0.2, -0.4);
            }
            5 => {
                overrides.set_switches(1, 1);
                pose.angles = [0.0; 4];
                pose.offset = Vec3::ZERO;
            }
            _ => {}
        }
        overrides.set_angles(pose.angles);
        overrides.set_translation(&pose.offset);
    }
}

/// Attaches a backpack model to the player: the scale is stored and the model draws the backpack;
/// what is missing is made: the point buffer, the model id and the vertex instance (one copy more
/// for a model that has a variant section; the player's light query tells the variant's use;
/// `func_8080011C_babackpack`).
///
/// # Panics
///
/// "attach_model: the backpack's model is not in the cache" where the original reads the variant
/// section of a missing asset through NULL (glitch candidate: a model id of 0 or an asset the cache
/// cannot give).
#[doc(alias = "func_8080011C_babackpack")]
pub fn attach_model<W: PlayersState + EngineWorld + ModelWorld + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
    model_id: i32,
    scale: f32,
) {
    world.player_mut(player).backpack.scale = scale;
    world.player_mut(player).model.set_draws_backpack(1);
    if world.player(player).backpack.points.is_none() {
        let points = world.add_model_points(ModelPoints::new());
        world.player_mut(player).backpack.points = Some(points);
    }
    if world.player(player).backpack.model_id == 0 {
        world.player_mut(player).backpack.model_id = model_id;
    }
    if world.player(player).backpack.instance.is_none() {
        let asset = backpack_asset(world, player)
            .expect("attach_model: the backpack's model is not in the cache");
        let has_variant = world.model_section(asset, Section::AtOffset28).is_some();
        let id = world.player(player).backpack.model_id as u16;
        let with_variant = world.player(player).light_query.active_flag() != 0;
        let instance = world.create_vertex_instance(
            Some(asset),
            id,
            i32::from(has_variant) + 1,
            with_variant,
            0,
            None,
        );
        let backpack = &mut world.player_mut(player).backpack;
        backpack.has_variant = has_variant;
        backpack.instance = instance;
        backpack.buffer_flip = 0;
    }
}

/// The form whose model the state 7 shows (Kazooie: `_bapreload_entrypoint_0`'s argument 0xB).
const BREEGULL_FORM: i32 = 0xB;

/// Gives the backpack's point buffer back and releases its instance, clearing the model id (the
/// "no model" of a pack that is let go).
fn release_model<W: PlayersState + EngineWorld + ModelRenderWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    if let Some(instance) = world.player_mut(player).backpack.instance.take() {
        world.release_vertex_instance(instance);
    }
    world.player_mut(player).backpack.model_id = 0;
}

/// Changes what hangs on the player's back (`babackpack_set_state`): the form model's controller of
/// the old state 7 is freed; between two pack states the instance is released and the model id
/// cleared; then by the new state: 0 the model stops drawing the pack; 1 (unless it is already 1)
/// the same, the points and the instance given back; 2 to 6 attach the pack's model and scale; 7 the
/// form model with its own controller. A state beyond 7 is stored and nothing else \[O2\].
///
/// # Panics
///
/// As [`free_controller`], [`create_controller`] and [`attach_model`].
#[doc(alias = "babackpack_set_state")]
pub fn set_backpack_state<
    W: PlayersState
        + EngineWorld
        + ModelWorld
        + ModelRenderWorld
        + ManagerWorld
        + CameraState
        + SessionWorld
        + LifecycleWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    state: BackpackState,
) {
    let old = world.player(player).backpack.state;
    if old == BackpackState::BREEGULL {
        free_controller(world, player);
    }
    let is_pack = |s: BackpackState| s != BackpackState::OFF && s != BackpackState::EMPTY;
    if is_pack(old) && is_pack(state) {
        release_model(world, player);
    }
    match state {
        BackpackState::OFF => world.player_mut(player).model.set_draws_backpack(0),
        BackpackState::EMPTY => {
            if old != BackpackState::EMPTY {
                world.player_mut(player).model.set_draws_backpack(0);
                if let Some(points) = world.player_mut(player).backpack.points.take() {
                    world.remove_model_points(points);
                }
                release_model(world, player);
            }
        }
        BackpackState::OPEN => attach_model(world, player, 0x621, 1.0),
        BackpackState::TAXI => attach_model(world, player, 0x625, 0.1),
        BackpackState::SACK => attach_model(world, player, 0x60A, 0.1),
        BackpackState::SHACK => attach_model(world, player, 0x61B, 0.1),
        BackpackState::SNOOZE => attach_model(world, player, 0x831, 0.1),
        BackpackState::BREEGULL => {
            let (model, _tint) = form_model(world, player, BREEGULL_FORM);
            create_controller(world, player);
            attach_model(world, player, i32::from(model), 1.0);
        }
        _ => {}
    }
    world.player_mut(player).backpack.state = state;
}

/// Frees the backpack (`babackpack_entrypoint_8`): the state 0.
#[doc(alias = "babackpack_entrypoint_8")]
pub fn free_backpack<
    W: PlayersState
        + EngineWorld
        + ModelWorld
        + ModelRenderWorld
        + ManagerWorld
        + CameraState
        + SessionWorld
        + LifecycleWorld,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    set_backpack_state(world, player, BackpackState::OFF);
}

/// Starts the backpack (`babackpack_entrypoint_9`): the fields cleared, the scale 1, then the state 1.
#[doc(alias = "babackpack_entrypoint_9")]
pub fn init_backpack<
    W: PlayersState
        + EngineWorld
        + ModelWorld
        + ModelRenderWorld
        + ManagerWorld
        + CameraState
        + SessionWorld
        + LifecycleWorld,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    world.player_mut(player).backpack = Backpack {
        scale: 1.0,
        ..Backpack::default()
    };
    set_backpack_state(world, player, BackpackState::EMPTY);
}
