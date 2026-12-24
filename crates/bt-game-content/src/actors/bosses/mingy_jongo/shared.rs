//! What the three kinds that [Mingy Jongo](super) spawns share: the services they need beyond the
//! boss's own, and the way to their boss.

use super::{MingyServices, MingyWorld};
use bt_core::math::quaternion::Quat;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

/// The handle of the model pose that every kind may change for its next draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedPose(pub i32);

/// The callees of the spell, the arena prop and the flash that leave the content, beyond the
/// boss's [`MingyServices`]: one method each, named as the port item it stands for.
pub trait MingyPartsServices: MingyServices {
    /// `_chlightfader_entrypoint_1`: fades a light out over a time
    /// (`EffectsWorld::fade_out_light`; bound `EffectsWorld`).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`FrameTime::step_timer`; bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_80101970`: hands the renderer the actor's draw distance
    /// (`model_draw::set_draw_distance_of`; bound `DrawWorld + ManagerWorld`).
    fn set_draw_distance_of(&mut self, actor: ActorIndex);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800DF47C` with `func_801017D0`: the next draw asks the actor's kind to prepare it
    /// (`ModelRenderWorld::set_pre_draw_hook` with `model_draw::pre_draw_by_message`; bound
    /// `ResourceWorld`).
    fn set_pre_draw_by_message(&mut self, actor: ActorIndex);
    /// `func_801039E4`: the model of a marker's actor (`model::model_of`; bound `ResourceWorld`).
    fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`;
    /// bound `ModelRenderWorld`).
    fn set_render_mode(&mut self, mode: u32);
    /// `func_800DF410`: the alpha of the next draw's environment colour
    /// (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800DE448`: draws a model; whether it was drawn (`ModelRenderWorld::draw_model`; bound
    /// `ModelRenderWorld`).
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        offset: Option<[f32; 2]>,
        model: Option<AssetRef>,
    ) -> bool;
    /// `func_801040D0`: the shared model pose, every bone back to the identity
    /// (`BonePose::identity`; the buffer is the renderer's).
    fn identity_pose(&mut self) -> SharedPose;
    /// `func_800DF41C`: the next draw takes its bones from the pose
    /// (`ModelRenderWorld::set_bone_matrix_variant`; bound `ModelRenderWorld`).
    fn set_bone_matrix_variant(&mut self, pose: SharedPose);
    /// `func_800DFF2C`: sets a bone's rotation in the pose (`BonePose::set_rotation`; the buffer is
    /// the renderer's).
    fn set_pose_rotation(&mut self, pose: SharedPose, bone: usize, rotation: &Quat);
}

/// What the functions of the three kinds need of the world.
pub trait MingyPartsWorld: MingyWorld + MingyPartsServices + LightServices {}

impl<W: MingyWorld + MingyPartsServices + LightServices> MingyPartsWorld for W {}

/// The boss who spawned the actor: its partner.
///
/// # Panics
///
/// "a part of mingy jongo has its boss" without a partner; the boss sets it when he spawns one
/// (the original reads through NULL).
pub(super) fn boss_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> ActorIndex {
    let boss = world.actors().get(actor).partner;
    let boss = boss.expect("a part of mingy jongo has its boss");
    world.actors().of_marker(world.markers(), boss)
}
