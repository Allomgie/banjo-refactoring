//! The services the forcefield, the leaving Klungo and the phial need of the game.

use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef, ParticleScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;
use bt_render::sprite::frame_animator::AnimationKey;

/// The callees of the three kinds that leave the content: one method each, named as the port item
/// it stands for, grouped by the parts that use them.
pub trait KlungoPartsServices: ActorWorld {
    // Used by all three.

    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);

    // Used by the forcefield and the phial and its trail.

    /// `func_800D8FF8`, `func_800D9078`, `func_800D90A4`: the time of the last frame and the
    /// timers it steps (`EngineWorld::frame_time`; bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;

    /// `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;

    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `_chlightfader_entrypoint_1`: fades a light out over a time (`lights::fader::fade_out_light`;
    /// bound `LightFadeBounds`).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;

    // Used by the leaving Klungo and the phial and its trail.

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    // Used by the forcefield.

    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;

    /// `_subaddieaudioloop_entrypoint_1`: the volume of the actor's loop sound
    /// (`kit::audio::set_loop_volume`; bound `ActorWorld + SoundWorld`).
    fn set_loop_volume(&mut self, actor: ActorIndex, volume: u32);

    /// `func_800E8B74`: a new animator for the frames of a sprite (`FrameAnimators::create`; the
    /// animators are the renderer's).
    fn create_animator(&mut self, sprite: i32) -> u8;

    /// `func_800E8C08`: frees an animator (`FrameAnimators::destroy`).
    fn destroy_animator(&mut self, animator: u8);

    /// `func_800E8DB0`: how many frames an animator counts (`FrameAnimators::set_frame_count`).
    fn set_animator_frame_count(&mut self, animator: u8, count: i32);

    /// `func_800E8D28`: the seconds an animator's round takes (`FrameAnimators::set_duration`).
    fn set_animator_duration(&mut self, animator: u8, seconds: f32);

    /// `func_800E8D5C`: the curve of an animator (`FrameAnimators::set_keys`).
    fn set_animator_keys(&mut self, animator: u8, keys: &[AnimationKey]);

    /// `func_800E8C58`: the frame an animator is at (`FrameAnimators::frame`).
    fn animator_frame(&mut self, animator: u8) -> i32;

    /// `func_800E3A58`: the rotation of the camera that draws (`View::rotation`; the view is the
    /// renderer's).
    fn camera_rotation(&mut self) -> Vec3;

    /// `func_80101970`: hands the renderer the actor's draw distance
    /// (`model_draw::set_draw_distance_of`; bound `DrawWorld + ManagerWorld`).
    fn set_draw_distance_of(&mut self, actor: ActorIndex);

    /// `func_800DF47C` with `func_801015D0`: the next draw is prepared as every actor's
    /// (`ModelRenderWorld::set_pre_draw_hook` with `model_draw::standard_pre_draw`; bound
    /// `ResourceWorld`).
    fn set_standard_pre_draw(&mut self, actor: ActorIndex);

    /// `func_8010347C`: hands the renderer the model of a marker's actor and its radii
    /// (`metrics::prepare_model_override`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
    fn prepare_model_override(&mut self, marker: MarkerId);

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

    // Used by the leaving Klungo.

    /// `func_80105230`: plays the actor's footsteps at the times of its animation
    /// (`bt_audio::sfx::footsteps::play_footsteps`; the bound is the audio's environment).
    fn play_footsteps(&mut self, actor: ActorIndex, times: &[f32]);

    /// `func_80105A9C`: the speed on the path (`paths::follower::set_path_speed`; bound
    /// `ActorWorld + PathState`).
    fn set_path_speed(&mut self, actor: ActorIndex, speed: f32);

    /// `func_80105BAC`: the path follower keeps the actor on the floor
    /// (`paths::follower::set_snap_to_floor`; bound `ActorWorld + PathState`).
    fn set_snap_to_floor(&mut self, actor: ActorIndex);

    /// `_glcutDll_entrypoint_19`: whether a cutscene runs (`director::cutscene_runs`; bound
    /// `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

    /// `_subaddiedialog_entrypoint_11`: starts a dialog of the actor (`kit::talk::start_dialog`;
    /// bound `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;

    /// `_capod_entrypoint_13`: puts the main camera into a pod with a node camera
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    // Used by the phial and its trail.

    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_8010D12C`: where an anchor of a player is going to be
    /// (`player_sense::predicted_anchor_position`; bound `PlayerWorld + EngineWorld`).
    fn predicted_anchor_position(&mut self, player: PlayerSlot, seconds: f32, anchor: i32) -> Vec3;

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);

    /// `func_80101FDC`: starts an animation, whose index is also the state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;

    /// `func_800C6A7C`: the first surface the segment `from` to `to` meets; `to` becomes the point
    /// of the hit and `normal` its normal (`collision::segment_hit`; bound `CollisionEnv`).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// `func_800BFA1C`: whether a point is inside the map's box (`map_query::in_map_bounds`; bound
    /// `SceneWorld`).
    fn in_map_bounds(&mut self, position: &Vec3) -> bool;

    /// `_subaddieskeleton_entrypoint_3`: a point of the drawn model, or the actor's position when
    /// it was not drawn (`kit::skeleton::drawn_point_or_position`; bound
    /// `ActorWorld + EngineWorld`).
    fn drawn_point_or_position(&mut self, marker: MarkerId, point: i32) -> Vec3;

    /// `func_80103DFC`: the middle of the actor's model (`metrics::model_centre`; bound
    /// `ActorWorld + ModelWorld`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// `func_80108A30`: spawns an actor after the frame (`spawn::defer_spawn`; bound
    /// `DeferredWorld`).
    fn defer_spawn(&mut self, id: ActorId, position: &Vec3, yaw: f32, placement: u32);

    /// `func_800BABB8`: runs a particle script (`particles::script::run_script`; bound
    /// `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// `func_800BBCB8`: runs a particle script at a position with a count
    /// (`particles::script::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );

    /// `func_800BA77C`: the rotation an emitter's particles start with
    /// (`Emitter::set_initial_rotation`; bound `ParticleWorld`).
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);

    /// `func_800BA22C`: an emitter emits particles (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);

    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;

    /// `func_800E2588`: the combine mode of the sprites (`SpriteRenderer::set_combine_mode`; the
    /// sprites are the renderer's).
    fn set_sprite_combine_mode(&mut self, mode: u32);

    /// `func_800E2594`: opens a batch of one sprite (`SpriteRenderer::begin_batch`).
    fn begin_sprite_batch(&mut self, list: &mut DisplayList, sprite: Option<AssetRef>);

    /// `func_800E24D8`: whether far, small sprites are drawn (`SpriteRenderer::set_keep_small`).
    fn set_keep_small(&mut self, keep: u32);

    /// `func_800E2530`: the roll of the next sprites in degrees (`SpriteRenderer::set_roll`).
    fn set_sprite_roll(&mut self, roll: f32);

    /// `func_800E2720`: draws a billboard of the batch's sprite, not flipped
    /// (`SpriteRenderer::draw_batched_billboard`).
    fn draw_batched_billboard(
        &mut self,
        list: &mut DisplayList,
        frame: i32,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    );

    /// `func_800E2A14`: closes the batch (`SpriteRenderer::end_batch`).
    fn end_sprite_batch(&mut self, list: &mut DisplayList);
}

/// What the functions of the three kinds need of the world.
pub trait KlungoPartsWorld: KlungoPartsServices + LightServices + ContentWorld {}

impl<W: KlungoPartsServices + LightServices + ContentWorld> KlungoPartsWorld for W {}

/// A light's id as the originals store it: 0 for none.
pub(super) fn light_or_none(id: i32) -> Option<LightId> {
    (id != 0).then_some(LightId(id))
}
