//! The crystal baddie (`overlays/ch/crystalbaddie.c`, overlay `chcrystalbaddie`, 11 functions). It
//! rests on its route until it notices the player, chases and rams them, gives up after a while and
//! shatters when it is shot. A player can drive it: it then follows the stick.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcrystalbaddie_entrypoint_0` | [`info`] |
//! | `func_8080000C_chcrystalbaddie` | [`first_update`] |
//! | `func_80800054_chcrystalbaddie` | [`update`] |
//! | `func_808002E0_chcrystalbaddie` | [`on_message`] |
//! | `func_80800384_chcrystalbaddie` | [`on_remove`] |
//! | `func_8080038C_chcrystalbaddie` | [`draw`] |
//! | `func_808003C4_chcrystalbaddie` | [`enter_state`] |
//! | `func_80800424_chcrystalbaddie` | [`wants_to_chase`] |
//! | `func_808004B4_chcrystalbaddie` | [`footsteps`] |
//! | `func_808004D4_chcrystalbaddie` | [`on_shot`] |
//! | `func_8080052C_chcrystalbaddie` | [`shatter`] |
//!
//! The way to the player, by itself and by the stick, is the Minjo's
//! ([`route_chaser`](super::minjo::route_chaser)).

#[cfg(test)]
mod tests;

use super::minjo::route_chaser::{
    CHASE_STEPS, DRIVEN_STEPS, RouteChaserServices, Steering, finds_player, follow_stick,
    head_for_player, is_driven, loses_player, move_scaled, set_target_speed, state_of,
    steer_to_anchor, step_timer,
};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindDataRef, KindEntry, block_mut, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::prop_position;
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderLocal, ExploderOptions};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The crystal baddie's descriptor (`D_80800664_chcrystalbaddie`).
pub const CRYSTAL_BADDIE_DATA: KindDataRef = kind_data(352, 0x8080_0664);
/// The crystal baddie's actor id.
pub const CRYSTAL_BADDIE: ActorId = ActorId(0x426);

/// The crystal baddie's states, which are also the animations it plays.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// It has noticed the player.
    pub const NOTICE: AnimationIndex = AnimationIndex(2);
    pub const CHASE: AnimationIndex = AnimationIndex(3);
    pub const GIVE_UP: AnimationIndex = AnimationIndex(4);
}
use state::{CHASE, GIVE_UP, IDLE, NOTICE};

/// How far away it notices the player.
const SIGHT_DISTANCE: i32 = 1200;
/// The seconds after a chase in which it notices nobody.
const COOLDOWN: f32 = 1.4;
/// The bounds of the speed of a chase.
const CHASE_SPEED: (f32, f32) = (400.0, 450.0);
/// The part of the model that shows one of its variants, and the variant.
const DRAWN_PART: (i32, i32) = (3, 1);

/// The rumble of a shot, for a player who drives it: the intensity and the seconds.
const SHOT_RUMBLE: (f32, f32) = (1.0, 0.3);
/// The pieces: the radius they collide with, how often they bounce, and their dust and its scale.
const PIECE_RADIUS: i32 = 20;
const PIECE_BOUNCES: i32 = 3;
const PIECE_DUST: (DustKind, f32) = (DustKind(2), 0.5);
/// What sections of the exploded model show.
const PIECE_SECTIONS: [(i32, i32); 2] = [(2, 0), (3, 2)];
/// How many particles the shattering has.
const SPLINTERS: i32 = 4;

/// The ROM content of the crystal baddie.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrystalBaddieData {
    /// `D_808006AC_chcrystalbaddie`.
    pub notice_sound: SoundScriptRef,
    /// `D_808006BC_chcrystalbaddie`.
    pub shatter_sound: SoundScriptRef,
    /// `D_808006CC_chcrystalbaddie`.
    pub splinters: ParticleScriptRef,
}

/// What the crystal baddie reaches of the rest of the game beside a chaser's services: one method
/// per callee that leaves the content, with the port item and its bound.
pub trait CrystalBaddieServices: RouteChaserServices {
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `_subaddieaudioquick_entrypoint_3`: as [`play_one_shot`](Self::play_one_shot), when the
    /// actor's animation passes a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld +
    /// SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;
    /// `func_8010B990`: moves the actor by the steps of the word (`physics::steps::move_actor`;
    /// bound `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_80101870`: draws the actor's model in the standard way
    /// (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `_subaddiejoy_entrypoint_10`: rumbles the pad of the player who drives the actor
    /// (`kit::joy::rumble`; bound `JoyWorld`).
    fn rumble(&mut self, actor: ActorIndex, intensity: f32, duration: f32);
    /// `_chexploder_entrypoint_4`: explodes an actor away from a point
    /// (`exploder::api::explode_at`; bound `ExploderBounds`).
    fn explode_at(&mut self, source: ActorIndex, position: &ShortVec3, options: ExploderOptions);
    /// `_chexploder_entrypoint_12`: the radius the pieces collide with
    /// (`exploder::api::set_exploder_radius`; bound `ExploderBounds`).
    fn set_exploder_radius(&mut self, exploder: ActorIndex, radius: i32);
    /// `_chexploder_entrypoint_14`: how often a piece bounces
    /// (`exploder::api::set_exploder_max_bounces`; bound `ExploderBounds`).
    fn set_exploder_max_bounces(&mut self, exploder: ActorIndex, bounces: i32);
    /// `_chexploder_entrypoint_9`: what a section of the exploded model shows
    /// (`exploder::api::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
    /// `_chexploder_entrypoint_15`: the dust where a piece lands, and its scale
    /// (`exploder::api::set_exploder_dust`; bound `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);
    /// `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles
    /// (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;
}

/// What the crystal baddie's functions need of the world.
pub trait CrystalBaddieWorld: CrystalBaddieServices + ContentWorld {}

impl<W: CrystalBaddieServices + ContentWorld> CrystalBaddieWorld for W {}

/// The kinds of the module: the crystal baddie.
pub fn crystal_baddie_kinds<W: CrystalBaddieWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(CRYSTAL_BADDIE, entry())]
}

/// The crystal baddie's entry for the registry.
pub fn entry<W: CrystalBaddieWorld>() -> KindEntry<W> {
    KindEntry {
        data: CRYSTAL_BADDIE_DATA,
        info: info::<W>,
    }
}

/// The crystal baddie's descriptor: the hooks of this module and its data block.
#[doc(alias = "chcrystalbaddie_entrypoint_0")]
pub fn info<W: CrystalBaddieWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        data_blocks: [Some(steering_block), None],
        ..ActorInfo::default()
    }
}

/// The crystal baddie's data block, the steering, as the constructor makes it.
fn steering_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Steering::default());
    block
}

/// The crystal baddie stands still at first.
#[doc(alias = "func_8080000C_chcrystalbaddie")]
pub fn first_update<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex) {
    block_mut::<W, Steering>(world, actor, 0).result.reset();
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = 0.0;
    set_target_speed(motion, 0.0);
}

/// A frame of the crystal baddie's state.
#[doc(alias = "func_80800054_chcrystalbaddie")]
pub fn update<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex) {
    head_for_player(world, actor);
    step_timer(world, actor);
    match state_of(world, actor) {
        IDLE => {
            if is_driven(world, actor) || wants_to_chase(world, actor) {
                enter_state(world, actor, NOTICE);
            }
        }
        NOTICE => {
            let position = world.actors().get(actor).position;
            let sound = world.content().enemies.crystal_baddie.notice_sound;
            world.play_one_shot_at(actor, Some(&position), sound, 0.0);
            if world.is_stopped(actor) {
                enter_state(world, actor, CHASE);
            }
        }
        CHASE => {
            if is_driven(world, actor) {
                let strength = follow_stick(world, actor);
                move_scaled(world, actor, DRIVEN_STEPS, strength);
            } else {
                steer_to_anchor::<W, Steering>(world, actor);
                let mut motion = *local::<W, Motion>(world, actor);
                world.move_actor(actor, &mut motion, CHASE_STEPS);
                *local_mut::<W, Motion>(world, actor) = motion;
                if loses_player(world, actor, SIGHT_DISTANCE) {
                    enter_state(world, actor, GIVE_UP);
                }
            }
            footsteps(world, actor);
        }
        GIVE_UP if world.is_stopped(actor) => {
            enter_state(world, actor, IDLE);
            world.actors_mut().get_mut(actor).timer = COOLDOWN;
        }
        _ => {}
    }
}

/// The crystal baddie's messages: a shot explodes it, and the exploder's answer shatters it.
///
/// # Panics
///
/// As [`on_shot`] and [`shatter`].
#[doc(alias = "func_808002E0_chcrystalbaddie")]
pub fn on_message<W: CrystalBaddieWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::EXPLODED => shatter(world, actor),
        Message::SHOT => on_shot(world, actor, argument),
        Message::RELEASED => {
            if !world.refresh_territory_volume(actor) {
                world.set_respawn_state(actor, RespawnState::RELOCATING);
            }
        }
        Message::ACTIVATED => world.acquire_route(actor),
        _ => return 0,
    }
    1
}

/// The crystal baddie's removal needs nothing.
#[doc(alias = "func_80800384_chcrystalbaddie")]
pub fn on_remove<W: CrystalBaddieWorld>(_world: &mut W, _actor: ActorIndex) {}

/// Draws the crystal baddie with one variant of its model.
#[doc(alias = "func_8080038C_chcrystalbaddie")]
pub fn draw<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let (part, variant) = DRAWN_PART;
    world.set_part_selector(part, variant);
    world.set_standard_draw(actor, list);
}

/// Starts a state with its animation. A chase begins from rest, with a speed of its own.
#[doc(alias = "func_808003C4_chcrystalbaddie")]
pub fn enter_state<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    world.play_animation(actor, state);
    if state == CHASE {
        let (slowest, fastest) = CHASE_SPEED;
        let speed = world.next_float_in(slowest, fastest);
        let motion = local_mut::<W, Motion>(world, actor);
        set_target_speed(motion, speed);
        motion.speed = 0.0;
    }
}

/// Whether the crystal baddie sets out for the player; not while its timer runs.
#[doc(alias = "func_80800424_chcrystalbaddie")]
pub fn wants_to_chase<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).timer > 0.0 {
        return false;
    }
    finds_player(world, actor, SIGHT_DISTANCE)
}

/// The footsteps of the crystal baddie's animation.
#[doc(alias = "func_808004B4_chcrystalbaddie")]
pub fn footsteps<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex) {
    world.play_footsteps(actor, None);
}

/// A shot explodes the crystal baddie away from the shooter, whose marker the argument names.
///
/// # Panics
///
/// If the argument names no marker, or the marker has no prop (the original reads through the null
/// pointer).
#[doc(alias = "func_808004D4_chcrystalbaddie")]
pub fn on_shot<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex, argument: i32) {
    let (intensity, duration) = SHOT_RUMBLE;
    world.rumble(actor, intensity, duration);
    let attacker = word_marker(argument as u32).expect("the crystal baddie is shot by no marker");
    let position = prop_position(world, attacker);
    world.explode_at(actor, &position, ExploderOptions::DETACH_SOURCE);
    set_alert(world, actor, false);
}

/// Whether the crystal baddie is still to be reckoned with.
fn set_alert<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex, alert: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_lifecycle_bit_24(alert);
}

/// The exploder has made the pieces: they get their looks, and the crystal baddie leaves until it
/// respawns, for good without a respawn record.
///
/// # Panics
///
/// If the message in flight names no exploder.
#[doc(alias = "func_8080052C_chcrystalbaddie")]
pub fn shatter<W: CrystalBaddieWorld>(world: &mut W, actor: ActorIndex) {
    let Some(ReplyRef::Marker(marker)) = world.replies().pointer() else {
        panic!("the crystal baddie was exploded by no exploder");
    };
    let framework = world.framework();
    let exploder = framework.actors.of_marker(&framework.markers, marker);
    world.set_exploder_radius(exploder, PIECE_RADIUS);
    world.set_exploder_max_bounces(exploder, PIECE_BOUNCES);
    for (section, shown) in PIECE_SECTIONS {
        world.set_exploder_section(exploder, section, shown);
    }
    let (dust, scale) = PIECE_DUST;
    world.set_exploder_dust(exploder, dust, scale);

    let data = world.content().enemies.crystal_baddie;
    let centre = ExploderLocal::read(world.actors().get(exploder)).centre;
    world.create_from_script(&centre, Some(&centre), 1.0, SPLINTERS, data.splinters);
    let position = world.actors().get(actor).position;
    world.play_one_shot(actor, &position, data.shatter_sound);
    if !world.set_respawn_state(actor, RespawnState::WAITING) {
        world.framework_mut().mark_for_deletion(actor);
    }
}
