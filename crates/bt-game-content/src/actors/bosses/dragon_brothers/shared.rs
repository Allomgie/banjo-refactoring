//! What the dragon's four parts share: the services they need beyond the dragon's own, their way
//! to the [dragon](super), and the spin of what is thrown.

use super::arena_pod::{self, ARENA_POD};
use super::egg_shot::{self, EGG_SHOT};
use super::platform::{self, PLATFORM};
use super::{Brother, DRAGON, DragonBrothersServices, FIRE_ARENA, FIREBALL, brother, fireball};
use crate::kind::KindEntry;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// What the pods, the fireballs, the egg shots and the platform ask of the world beyond the
/// dragon's [`DragonBrothersServices`]: one method per original callee whose port item's bound
/// lies outside `ActorWorld` (rule 19a).
pub trait DragonPartsServices: DragonBrothersServices {
    /// `func_800DC0C0`: a float in 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_80101FDC`: starts an entry of the kind's animations, which becomes the actor's state
    /// (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_800C6A7C`: looks for the triangle a segment hits, and shortens the segment to it
    /// (`collision::segment_hit`; bound `CollisionEnv`).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `_subaddiecustomhits_entrypoint_2`: the custom hit of a marker's model that a sphere
    /// touches, 0 for none (`kit::custom_hits::sphere_hits_model`; bound `ActorWorld + EngineWorld
    /// + ModelWorld + ModelRenderWorld + CollisionWorld`).
    fn sphere_hits_model(
        &mut self,
        marker: MarkerId,
        centre: &Vec3,
        radius: f32,
        hit_point: &mut Vec3,
        filter: u32,
    ) -> i32;

    /// `func_800EC3E8` with `func_800AF5A0`: the frame count of a marker's sprite
    /// (`markers::model_asset` with the sprite's `frame_count`; bound `ActorWorld + ModelWorld`).
    fn sprite_frame_count(&mut self, marker: MarkerId) -> i32;
    /// `func_800E24D8`: whether the sprite renderer keeps small far sprites
    /// (`SpriteRenderer::set_keep_small`; bound `SpriteWorld`).
    fn set_keep_small(&mut self, keep: u32);
    /// `_subaddiedraw25d_entrypoint_2`: draws the actor's sprite as a billboard
    /// (`kit::draw_2_5d::draw_billboard`; bound `SpriteDrawWorld`).
    fn draw_billboard(&mut self, actor: ActorIndex, list: &mut DisplayList);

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
    /// `func_800BA5A8`: sets an emitter's flags (`Emitter::set_flags`; bound `ParticleWorld`).
    fn set_emitter_flags(&mut self, emitter: EmitterId, flags: u32);
    /// `_fxegg_entrypoint_0`: the burst of an egg (`egg_effects::spawn_egg_burst`; bound
    /// `EggBounds`).
    fn spawn_egg_burst(&mut self, kind: i32, position: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_1`: a puff of the plain eggs' trail
    /// (`egg_effects::spawn_egg_trail_slot12`; bound `EggBounds`).
    fn spawn_egg_trail_slot12(&mut self, position: &Vec3, scale: f32) -> EmitterId;
    /// `_fxegg_entrypoint_2`: the other puff of the plain eggs' trail
    /// (`egg_effects::spawn_egg_trail_slot11`; bound `EggBounds`).
    fn spawn_egg_trail_slot11(&mut self, position: &Vec3, scale: f32) -> EmitterId;
    /// `_fxegg_entrypoint_3`: the fire egg's flame (`egg_effects::spawn_fire_egg_flame`; bound
    /// `EggBounds`).
    fn spawn_fire_egg_flame(&mut self, position: &Vec3, scale: f32) -> EmitterId;
    /// `_fxegg_entrypoint_5`: a smoke puff that takes on part of a velocity
    /// (`egg_effects::spawn_egg_smoke`; bound `EggBounds`).
    fn spawn_egg_smoke(
        &mut self,
        position: &Vec3,
        velocity: Option<&Vec3>,
        scale: f32,
    ) -> EmitterId;
    /// `_fxegg_entrypoint_6`: the golden egg's trail (`egg_effects::spawn_golden_egg_trail`; bound
    /// `EggBounds`).
    fn spawn_golden_egg_trail(&mut self, position: &Vec3, scale: f32, velocity: &Vec3)
    -> EmitterId;

    /// `func_8010D930`: plays a sound in a category's channel (`ChannelPool::play`; bound
    /// `SoundWorld`, as `HitWorld::play_in_channel`).
    fn play_in_channel(
        &mut self,
        category: usize,
        pan_mode: i32,
        position: &Vec3,
        script: SoundDesc,
    );

    /// `_chexploder_entrypoint_3`: starts an explosion of an actor (`exploder::explode`; bound
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);
    /// `_chexploder_entrypoint_9`: the shown state of a section of the exploded model
    /// (`exploder::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
    /// `_chexploder_entrypoint_13`: the pieces' impact sound
    /// (`exploder::set_exploder_impact_sound`; bound `ExploderBounds`).
    fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);
    /// `_chexploder_entrypoint_15`: the dust of an impact and its scale
    /// (`exploder::set_exploder_dust`; bound `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);
}

/// The kinds of the four parts, with the actor id each is registered under.
pub fn part_kinds<W: DragonPartsServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (ARENA_POD, arena_pod::entry()),
        (FIREBALL, fireball::entry()),
        (EGG_SHOT, egg_shot::entry()),
        (PLATFORM, platform::entry()),
    ]
}

/// The dragon a part belongs to: its partner.
///
/// # Panics
///
/// If the part has no partner (the original reads through the null pointer).
pub(super) fn dragon_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> ActorIndex {
    let partner = partner(world, actor);
    world.actors().of_marker(world.markers(), partner)
}

/// The dragon's marker, which a part keeps as its partner.
///
/// # Panics
///
/// As [`dragon_of`].
pub(super) fn partner<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let partner = world.actors().get(actor).partner;
    partner.expect("a part of the arena has its dragon as the partner")
}

/// Looks for the dragon and makes it the part's partner.
///
/// # Panics
///
/// If there is no dragon (the original reads through the null pointer).
pub(super) fn join_dragon<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> ActorIndex {
    let (dragon, _) = first_of_id(world.framework(), i32::from(DRAGON.0))
        .expect("the dragon is there before the parts of its arena");
    let partner = super::marker(world, dragon);
    world.actors_mut().get_mut(actor).partner = Some(partner);
    dragon
}

/// Takes the brother from the map, as the dragon does.
pub(super) fn take_brother_from_map<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let is_ice = world.current_map() != FIRE_ARENA;
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_presentation_bit_8(is_ice);
}

/// Whether the part's brother has been beaten.
pub(super) fn brother_beaten<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> bool {
    let &Brother { beaten, .. } = brother(world, actor);
    world.progress_flag(beaten)
}

/// The turn of a fireball or an egg shot: the anchor of its [`Motion`], which no move step of
/// theirs reads.
pub(super) fn spin(motion: &mut Motion) -> &mut Vec3 {
    &mut motion.anchor
}

/// A random spin: head over heels above all.
pub(super) fn random_spin<W: DragonPartsServices>(world: &mut W) -> Vec3 {
    let x = world.next_float_in(50.0, 100.0);
    let y = world.next_float_in(5.0, 10.0);
    let z = world.next_float_in(5.0, 10.0);
    Vec3::new(x, y, z)
}
