//! The targets of the Mumbo pads' spells: the platform that Enlarge makes bigger
//! ([`enlarge_platform`]), the life force spell on a character of Hailfire Peaks
//! ([`life_force`]) and the sunlight that Oxygenate calls ([`oxygenate`]).
//!
//! All three keep a magic effect (`overlays/su/mumbofx.c`, wave 4d's L5) in the data block 1 of
//! their actor, and share what they ask of the game ([`SpellServices`]).

pub mod enlarge_platform;
pub mod life_force;
pub mod oxygenate;

use super::MumboPadWorld;
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, SoundScriptRef};
use bt_game_core::actors::transformations::mumbo::spells::heal::HealEffects;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::mumbo_magic::effect::{MagicBlocks, MagicEffect};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The data block of the actor that holds the spell's magic effect.
const EFFECT_BLOCK: u32 = 1;

/// What the spells ask of the game outside the content, one method per original callee that
/// leaves it (D-W5-41). The effect's own functions (`_sumumbofx_entrypoint_N`) are
/// [`HealEffects`]', which the heal spell uses already; the four it lacks are here.
pub trait SpellServices: ActorWorld + MagicBlocks + HealEffects {
    /// `_sumumbofx_entrypoint_20`: sets the effect's duration (`MagicEffect::set_duration`).
    fn set_magic_duration(&mut self, effect: &mut MagicEffect, duration: f32);

    /// `_sumumbofx_entrypoint_22`: the effect's intensity (`MagicEffect::intensity`).
    fn magic_intensity(&mut self, effect: &mut MagicEffect) -> f32;

    /// `_sumumbofx_entrypoint_26`: the share of the effect's duration that has run
    /// (`MagicEffect::progress`).
    fn magic_progress(&mut self, effect: &mut MagicEffect) -> f32;

    /// `_sumumbofx_entrypoint_27`: whether the effect's time has run out
    /// (`MagicEffect::is_finished`).
    fn magic_is_finished(&mut self, effect: &mut MagicEffect) -> bool;

    /// `_chglowbo_entrypoint_6`: queues the glowbo's reward (`HealServices::queue_glowbo_reward`;
    /// the glowbo is another unit's).
    fn queue_glowbo_reward(&mut self);

    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// `func_800DA524`: clears a progress flag (`ProgressWorld::clear_progress_flag`).
    fn clear_progress_flag(&mut self, flag: GameFlag);

    /// `func_800D9078`: steps a timer by the frame's time (`FrameTime::step_timer`); whether it
    /// ran out. The timer is written before the answer.
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// `func_80102424`: plays an animation, which is also the actor's state number
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_80101FDC`: starts a state of an actor (`animation::playback::start_animation`; bound
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// `func_80103EAC`: the radius of the actor's model at its scale
    /// (`metrics::scaled_model_radius`; bound `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// `func_80103EF4`: the height of the actor's model at its scale
    /// (`metrics::scaled_model_height`; bound `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// `func_80103DFC`: the centre of the actor's model (`metrics::model_centre`; bound
    /// `ActorWorld + ModelWorld`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// `func_800DF500`: sets the extra scale of the next draw
    /// (`ModelRenderWorld::set_extra_scale`).
    fn set_extra_scale(&mut self, x: f32, y: f32, z: f32);

    /// `_capod_entrypoint_13`: the camera shot of a node for the main player, held by a marker
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a position
    /// (`audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundScriptRef);

    /// `_subaddieskeleton_entrypoint_0`: where a bone of an actor's model is
    /// (`skeleton::bone_position`; bound `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;

    /// `func_800BFFB4`: a point of a sky layer (`sky_layers::sky_point`; bound
    /// `SceneState + EngineWorld`).
    fn sky_point(&mut self, layer: usize, index: i32) -> Option<Vec3>;

    /// `func_800E3980`: where the camera is (`CameraWorld::camera_position`).
    fn camera_position(&mut self) -> Vec3;

    /// `subaddieDll_entrypoint_0`: takes the actor out of the cube grid (`util::leave_cube_grid`;
    /// bound `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld`).
    fn leave_cube_grid(&mut self, actor: ActorIndex);

    /// `_subaddieaudioloop_entrypoint_1`: sets the volume of the actor's loop sound
    /// (`audio::set_loop_volume`; bound `ActorWorld + SoundWorld`).
    fn set_loop_volume(&mut self, actor: ActorIndex, volume: u32);

    /// `_subaddieaudioloop_entrypoint_2`: stops the actor's loop sound (`audio::stop_loop_sound`;
    /// bound `ActorWorld + SoundWorld`).
    fn stop_loop_sound(&mut self, actor: ActorIndex);

    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound at a
    /// position (`audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;

    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a
    /// point (the last argument is the voice).
    fn say(&mut self, owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);

    /// `_gccubesearch_entrypoint_10`: how many of the first 40 props with an id have a placement
    /// below a limit (`prop_search::count_props_with_id_below`; bound `SpatialState + ActorWorld`).
    fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32;
}

/// What the spells' functions need of the game: the services and the content's state.
pub trait SpellWorld: SpellServices + ContentWorld {}

impl<W: SpellServices + ContentWorld> SpellWorld for W {}

/// Runs `f` on the actor's effect after one fetch of its block (`func_80100094(actor, 1)`): the effect is
/// taken out of its block for the call and put back (the 5-0 §3.6 exception to R-local). The original
/// fetches the block once for the calls `f` makes.
///
/// # Panics
///
/// If the actor has no effect in its block (the original hands NULL to L5's function).
fn with_effect<W: SpellWorld, R>(
    world: &mut W,
    actor: ActorIndex,
    f: impl FnOnce(&mut W, &mut MagicEffect) -> R,
) -> R {
    assert!(
        world.magic_effect_mut(actor, EFFECT_BLOCK).is_some(),
        "the actor has an effect in its block"
    );
    let mut effect = world.detach_magic_effect(actor, EFFECT_BLOCK);
    let result = f(world, &mut effect);
    world.attach_magic_effect(actor, EFFECT_BLOCK, effect);
    result
}

/// Whether the actor has an effect in its block (`func_80100094(actor, 1)` is not NULL).
fn has_effect<W: SpellWorld>(world: &mut W, actor: ActorIndex) -> bool {
    world.magic_effect_mut(actor, EFFECT_BLOCK).is_some()
}

/// The pad whose spell's magic sprite a spell uses.
fn spell_sprite<W: SpellWorld>(world: &W, pad: u8) -> i16 {
    MumboPadWorld::spell_target(world, super::MumboPad(pad))
}
