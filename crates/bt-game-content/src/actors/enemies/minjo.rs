//! The Minjo, a false Jinjo of nine colours (`overlays/ch/bad/jinjo.c`, overlay `chbadjinjo`, 16
//! functions). It fidgets at its place until it notices the player, chases the player along its
//! route and, close enough, blows a burst of spikes at them; then it walks home. The first one that
//! chases the player explains itself. A player can drive it: it then follows the stick.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbadjinjo_entrypoint_0` | [`info`] |
//! | `func_8080000C_chbadjinjo` | [`set_up_emitter`] |
//! | `func_8080010C_chbadjinjo` | [`emit_burst`] |
//! | `func_808001B0_chbadjinjo` | [`emit_puff`] |
//! | `func_80800278_chbadjinjo` | [`level_speed`] |
//! | `func_80800358_chbadjinjo` | [`first_update`] |
//! | `func_808003EC_chbadjinjo` | [`attack_tick`] |
//! | `func_8080059C_chbadjinjo` | [`update`] |
//! | `func_80800C90_chbadjinjo` | [`on_message`] |
//! | `func_80800DF0_chbadjinjo` | [`on_remove`] |
//! | `func_80800DF8_chbadjinjo` | [`dialog_argument`] |
//! | `func_80800E28_chbadjinjo` | [`enter_state`] |
//! | `func_80800F7C_chbadjinjo` | [`wants_to_chase`] |
//! | `func_80801054_chbadjinjo` | [`voice_at`] |
//! | `func_80801090_chbadjinjo` | [`play_voice`] |
//! | `func_80801118_chbadjinjo` | [`release_voice`] |
//!
//! The way to the anchor, by itself and by the stick, is [`route_chaser`]'s, which the crystal
//! baddie shares. The Minjo also keeps its level's speed in the motion's velocity
//! (its third component).
//!
//! - **\[D\] The emitter has no colour.** The original passes the Minjo's colour down to
//!   [`set_up_emitter`], which does not read it.

pub mod route_chaser;
#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, Embeds, KindBlock, KindDataRef, KindEntry, KindState, block, block_mut, local,
    local_mut,
};
use crate::state::ContentWorld;
use bt_audio::sfx::{ReleasePolicy, SourceId};
use bt_core::math::angle::{
    angle_difference_magnitude, signed_angle_difference, yaw_towards_point,
};
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::{Vec3, add_assign};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{ActorWorld, EmitterSetting, SoundScriptRef};
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::LevelId;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;
use route_chaser::{
    CHASE_STEPS, DRIVEN_STEPS, RETHINK_CHANCE, RouteChaserServices, Steering, finds_player,
    follow_stick, head_for_player, is_driven, loses_player, move_scaled, set_target_speed,
    state_of, steer_to_anchor, step_timer, target_speed,
};

/// The Minjo's descriptor (`D_80801288_chbadjinjo`).
pub const MINJO_DATA: KindDataRef = kind_data(401, 0x8080_1288);
/// The Minjo's actor id.
pub const MINJO: ActorId = ActorId(0x19C);

/// The Minjo's states, which are also the animations it plays.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const IDLE: AnimationIndex = AnimationIndex(1);
    pub const FIDGET: AnimationIndex = AnimationIndex(2);
    /// The fidget behind the player's back.
    pub const FIDGET_UNWATCHED: AnimationIndex = AnimationIndex(3);
    /// Turning on the spot to the player.
    pub const TURN: AnimationIndex = AnimationIndex(4);
    pub const CHASE: AnimationIndex = AnimationIndex(5);
    /// On the way home.
    pub const RETURN: AnimationIndex = AnimationIndex(6);
    pub const DEAD: AnimationIndex = AnimationIndex(7);
}
use state::{CHASE, DEAD, FIDGET, FIDGET_UNWATCHED, IDLE, RETURN, TURN};

/// How far away the Minjo notices the player, and within which it blows its burst.
const SIGHT_DISTANCE: i32 = 1000;
const BURST_REACH: i32 = 250;
/// The Minjo attacks a player who is within this angle of its yaw.
const FACING_ANGLE: f32 = 120.0;
/// The seconds between two attacks, and how long a burst hurts and keeps the Minjo from chasing.
const ATTACK_PERIOD: f32 = 0.5;
const BURST_TIME: f32 = 0.5;
/// The marker's kind while a burst hurts, and otherwise.
const ATTACK_MARKER: u32 = 0x232;
const CALM_MARKER: u32 = 0x231;
/// The Minjo turns on the spot when the player is farther than this off its yaw, by so much a
/// second.
const TURN_TRIGGER_ANGLE: f32 = 45.0;
const TURN_SPEED: f32 = 80.0;
/// How near its place a Minjo is home.
const HOME_REACH: f32 = 100.0;
/// The share of its speed it goes home with.
const RETURN_SPEED: f32 = 0.5;

/// The chance of a fidget in a frame, how far off the player's back still counts as unwatched, and
/// where in the animation the fidget's sound is and the fidget (as any one-time animation) ends.
const FIDGET_CHANCE: f32 = 0.015;
const UNWATCHED_TOLERANCE: f32 = 55.0;
const FIDGET_SOUND_TIME: f32 = 0.2;
const ANIMATION_END: f32 = 0.999;
/// The strength of the stick that wakes a driven Minjo, and below which it stops.
const WAKE_STICK: f32 = 0.1;
const REST_STICK: f32 = 0.05;
/// The animation whose footsteps are heard in any state.
const WALK_ANIMATION: i32 = 0x1AD;
/// The states from this on, which the Minjo does not have, do not push the players away.
const FIRST_FOREIGN_STATE: u32 = 8;

/// The colours, the model they share, and the first one's asset beside it, which the marker keeps as
/// its animation.
pub const COLOURS: usize = 9;
const MODEL: u16 = 0x643;
const FIRST_COLOUR: u16 = 0xC31;
/// The part of the model that shows one of its variants, and the variant.
const DRAWN_PART: (i32, i32) = (3, 2);
/// How many rows the list of ice chunks has.
const ICE_CHUNKS_REPLY: i32 = 5;

/// Set once a Minjo has explained itself, the dialog it does so with and the dialog's options.
const EXPLAINED: GameFlag = GameFlag(0x57);
const DIALOG: u32 = 0xCE8;
const DIALOG_OPTIONS: u32 = 3;

/// The volume of the Minjo's voice.
const VOICE_VOLUME: u32 = 0x55F0;
/// The wander sound is left out in the frames whose number has none of these bits.
const WANDER_SOUND_MASK: i32 = 7;

/// The particles' asset, their velocity cone about the yaw and its pitch.
const SPIKE_ASSET: u16 = 0x9EA;
const SPREAD: f32 = 60.0;
const SPIKE_PITCH: [i16; 2] = [-15, -5];
/// The particles of a burst and their speed; those of a puff, and the chance of its sound.
const BURST_COUNT: i32 = 10;
const BURST_SPEED: [i16; 2] = [350, 450];
const PUFF_COUNT: i32 = 4;
const PUFF_SPEED: [i16; 2] = [50, 150];
const PUFF_SOUND_CHANCE: f32 = 0.1;

/// The Minjo's data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Minjo {
    pub steering: Steering,
    /// Where it was placed.
    pub home: Vec3,
    /// The seconds to its next attack.
    pub attack_cooldown: f32,
    /// The seconds its burst still hurts.
    pub burst_timer: f32,
    /// Its colour, below [`COLOURS`].
    pub colour: u8,
}

impl KindState for Minjo {}

impl Embeds<Steering> for Minjo {
    fn part(&self) -> &Steering {
        &self.steering
    }

    fn part_mut(&mut self) -> &mut Steering {
        &mut self.steering
    }
}

/// The ROM content of the Minjo.
#[derive(Clone, Debug, PartialEq)]
pub struct MinjoData {
    /// `D_808012D0_chbadjinjo`: the burst's sound, which a puff has now and then.
    pub attack_sound: SoundScriptRef,
    /// `D_808012DC_chbadjinjo`: the sound of a chasing Minjo that is not near enough.
    pub wander_sound: SoundScriptRef,
    /// `D_808012E8_chbadjinjo`.
    pub death_sound: SoundScriptRef,
    /// `D_808012F8_chbadjinjo`.
    pub chase_sound: SoundScriptRef,
    /// `D_80801308_chbadjinjo`.
    pub fidget_sound: SoundScriptRef,
    /// `D_80801324_chbadjinjo`: the sound of the fidget behind the player's back.
    pub unwatched_fidget_sound: SoundScriptRef,
    /// `D_80801330_chbadjinjo`, `D_8080133C_chbadjinjo`: where the burst and the puff leave the
    /// Minjo, from its position.
    pub burst_offset: Vec3,
    pub puff_offset: Vec3,
    /// `D_80801348_chbadjinjo`: the factor of the speed by the animation's timer.
    pub speed_curve: Vec<CurvePoint>,
    /// `D_80801370_chbadjinjo`: the animation's duration by the speed.
    pub speed_duration: SpeedDuration,
    /// `D_8080137C_chbadjinjo`: the times of the steps in the turn's animation (the list without
    /// its end).
    pub turn_steps: Vec<f32>,
    /// `D_80801384_chbadjinjo`: the argument of the dialog by the colour.
    pub colour_dialog_arguments: [i16; COLOURS],
    /// `D_8080124C_chbadjinjo`: the reply to the request for the ice chunks.
    pub ice_chunks: IceChunksRef,
}

impl Default for MinjoData {
    fn default() -> Self {
        MinjoData {
            attack_sound: SoundScriptRef::default(),
            wander_sound: SoundScriptRef::default(),
            death_sound: SoundScriptRef::default(),
            chase_sound: SoundScriptRef::default(),
            fidget_sound: SoundScriptRef::default(),
            unwatched_fidget_sound: SoundScriptRef::default(),
            burst_offset: Vec3::ZERO,
            puff_offset: Vec3::ZERO,
            speed_curve: Vec::new(),
            speed_duration: SpeedDuration {
                base: 0.0,
                per_unit: 0.0,
                minimum: 0.0,
            },
            turn_steps: Vec::new(),
            colour_dialog_arguments: [0; COLOURS],
            ice_chunks: IceChunksRef { list: 0, count: 0 },
        }
    }
}

/// What the Minjo reaches of the rest of the game beside a chaser's services: one method per callee
/// that leaves the content, with the port item and its bound.
pub trait MinjoServices: RouteChaserServices {
    /// `func_800DC0C0`: a random number from 0 up to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC128`: a random integer from the first bound up to, not including, the second
    /// (`Rng::next_int_in`; bound `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_8001210C`: the frame counter under a mask (`FrameCounter::masked`; bound
    /// `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// The level the game is in (`ManagerWorld::current_level`; bound `ManagerWorld`).
    fn current_level(&mut self) -> LevelId;
    /// `func_800D395C`: whether the game replays a finished one (`SessionWorld::in_replay_mode`;
    /// bound `SessionWorld`).
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800DA9E4`: stores a game flag; whether it was set
    /// (`ProgressWorld::replace_progress_flag`; bound `ProgressWorld`).
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101F24`: the timer of the actor's animation (`animation::playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_801022E4`: the asset of the animation the actor plays
    /// (`animation::playback::animation_id`; bound `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// `func_801026CC`: sets the duration of the actor's animation from a speed
    /// (`animation::playback::set_duration_by_speed`; bound `AnimationWorld + CheatWorld`).
    fn set_duration_by_speed(&mut self, actor: ActorIndex, duration: SpeedDuration, speed: f32);
    /// `func_80103140`: gives the actor a model and an animation (`model::set_model`; bound
    /// `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `func_801015D0`: the pre-draw step of the standard draw (`model_draw::standard_pre_draw`;
    /// bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800901CC`: whether the main player faces away from a point
    /// (`main_player::main_player_faces_away_from`; bound `PartyWorld + PlayerInputWorld`).
    fn main_player_faces_away_from(&mut self, target: &Vec3, tolerance: f32) -> bool;
    /// `func_8010D690`: pushes the players out of the actor's sphere
    /// (`physics::push_out::push_players_out_of_actor_sphere`; bound `PhysicsEnv`).
    fn push_players_out_of_actor_sphere(&mut self, actor: ActorIndex);
    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`kit::talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_subaddieaudioquick_entrypoint_1`: a new source for a sound of the actor
    /// (`kit::audio::new_one_shot`; bound `ActorWorld + SoundWorld`).
    fn new_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>) -> Option<SourceId>;
    /// `func_800C330C`: a source's release policy (`SoundWorld::set_source_release_policy`; bound
    /// `SoundWorld`).
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);
    /// `func_800C3058`: a source's volume (`SoundWorld::set_source_volume`; bound `SoundWorld`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    /// `func_800C31DC`: a source's pitch (`SoundWorld::set_source_pitch`; bound `SoundWorld`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C4350`: runs a sound script on a source, a new one for `None`
    /// (`SoundWorld::run_sound_script`; bound `SoundWorld`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;
    /// `func_800C3BDC`: plays a source (`SoundWorld::play_source`; bound `SoundWorld`).
    fn play_source(&mut self, source: Option<SourceId>);
    /// `func_800C3D78`: whether a source plays (`SoundSources::is_playing`, `bt_audio`'s).
    fn is_playing(&mut self, source: SourceId) -> bool;
    /// `func_800C2FDC`: finishes a source (`SoundWorld::finish_source`; bound `SoundWorld`).
    fn finish_source(&mut self, source: SourceId);
    /// `func_800B53A4`: a new emitter with room for `capacity` particles
    /// (`ParticleWorld::add_emitter`; bound `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA3FC`: the asset of an emitter's particles (`Emitter::set_asset`, `bt_render`'s).
    fn set_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BA450`: the bounds of the particles' acceleration
    /// (`Emitter::set_acceleration_range`, `bt_render`'s).
    fn set_acceleration_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA834`: the bounds of the particles' angular velocity
    /// (`Emitter::set_angular_velocity_range`, `bt_render`'s).
    fn set_angular_velocity_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// One of the emitter's other setters, each an original of its own
    /// (`ParticleWorld::configure_emitter`; bound `ParticleWorld`).
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);
    /// `func_800BA22C`: spawns particles of an emitter (`ParticleWorld::spawn_particles`; bound
    /// `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
}

/// What the Minjo's functions need of the world.
pub trait MinjoWorld: MinjoServices + ContentWorld {}

impl<W: MinjoServices + ContentWorld> MinjoWorld for W {}

/// The kinds of the module: the Minjo.
pub fn minjo_kinds<W: MinjoWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(MINJO, entry())]
}

/// The Minjo's entry for the registry.
pub fn entry<W: MinjoWorld>() -> KindEntry<W> {
    KindEntry {
        data: MINJO_DATA,
        info: info::<W>,
    }
}

/// The Minjo's descriptor: the hooks of this module and its data block.
#[doc(alias = "chbadjinjo_entrypoint_0")]
pub fn info<W: MinjoWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        data_blocks: [Some(minjo_block), None],
        ..ActorInfo::default()
    }
}

/// The Minjo's data block as the constructor makes it.
fn minjo_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Minjo::default());
    block
}

/// The speed of the Minjo's level, which it keeps in its motion.
fn full_speed(motion: &Motion) -> f32 {
    motion.velocity.z
}

fn position_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

/// Sets an emitter up for the spikes, which leave from `position`.
#[doc(alias = "func_8080000C_chbadjinjo")]
pub fn set_up_emitter<W: MinjoWorld>(world: &mut W, emitter: EmitterId, position: &Vec3) {
    const FALL: [i16; 3] = [0, -250, 0];
    world.set_asset(emitter, SPIKE_ASSET);
    world.set_acceleration_range(emitter, FALL, FALL);
    world.configure_emitter(emitter, EmitterSetting::Fade(0.4, 0.8));
    world.configure_emitter(emitter, EmitterSetting::Origin(*position));
    world.configure_emitter(emitter, EmitterSetting::EndSizeRange(0.03, 0.03));
    world.set_angular_velocity_range(emitter, [0, 0, 200], [0, 0, 240]);
    world.configure_emitter(emitter, EmitterSetting::LifetimeRange(0.7, 0.7));
    world.configure_emitter(emitter, EmitterSetting::Flags(0x1000));
    world.configure_emitter(emitter, EmitterSetting::StartSizeRange(0.5, 0.5));
}

/// Blows `count` spikes from `position` around a yaw.
///
/// # Panics
///
/// If the yaw does not fit an `i32` (the original stops at the conversion).
fn emit_spikes<W: MinjoWorld>(
    world: &mut W,
    position: &Vec3,
    yaw: f32,
    count: i32,
    speed: [i16; 2],
) {
    let emitter = world.add_emitter(count);
    set_up_emitter(world, emitter, position);
    let cone = VelocityCone {
        pitch: SPIKE_PITCH,
        yaw: [yaw - SPREAD, yaw + SPREAD].map(|bound| truncate_to_i32(bound) as i16),
        speed,
    };
    world.configure_emitter(emitter, EmitterSetting::VelocityCone(cone));
    world.spawn_particles(emitter, count);
}

/// The burst that hurts the player.
///
/// # Panics
///
/// As [`emit_puff`].
#[doc(alias = "func_8080010C_chbadjinjo")]
pub fn emit_burst<W: MinjoWorld>(world: &mut W, position: &Vec3, yaw: f32) {
    emit_spikes(world, position, yaw, BURST_COUNT, BURST_SPEED);
}

/// The puff of a Minjo that is not near enough, now and then with the burst's sound.
///
/// # Panics
///
/// If the yaw does not fit an `i32` (the original stops at the conversion).
#[doc(alias = "func_808001B0_chbadjinjo")]
pub fn emit_puff<W: MinjoWorld>(world: &mut W, actor: ActorIndex, position: &Vec3, yaw: f32) {
    emit_spikes(world, position, yaw, PUFF_COUNT, PUFF_SPEED);
    if world.chance(PUFF_SOUND_CHANCE) {
        let sound = world.content().enemies.minjo.attack_sound;
        play_voice(world, actor, sound);
    }
}

/// The speed of a Minjo by the level; it stands still in a level that should have none.
#[doc(alias = "func_80800278_chbadjinjo")]
pub fn level_speed<W: MinjoWorld>(world: &mut W) -> f32 {
    match world.current_level() {
        LevelId(15) => 460.0,
        LevelId(16) => 440.0,
        LevelId(18) => 450.0,
        LevelId(19) => 420.0,
        LevelId(20) => 500.0,
        LevelId(21) => 550.0,
        LevelId(22 | 26) => 600.0,
        LevelId(23) => 650.0,
        LevelId(24) => 700.0,
        LevelId(25) => 630.0,
        _ => 0.0,
    }
}

/// The Minjo gets its colour and its level's speed and remembers its place. In a replayed game it
/// is removed.
#[doc(alias = "func_80800358_chbadjinjo")]
pub fn first_update<W: MinjoWorld>(world: &mut W, actor: ActorIndex) {
    if world.in_replay_mode() {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    let home = position_of(world, actor);
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = 0.0;
    set_target_speed(motion, 0.0);
    let colour = world.next_int_in(0, COLOURS as i32) as u8;
    let minjo = block_mut::<W, Minjo>(world, actor, 0);
    minjo.steering.result.reset();
    minjo.home = home;
    minjo.colour = colour;
    let speed = level_speed(world);
    local_mut::<W, Motion>(world, actor).velocity.z = speed;
}

/// Twice a second, an attack at a player before the Minjo: the burst within reach, after which it
/// goes home, else a puff.
///
/// # Panics
///
/// As [`emit_puff`].
#[doc(alias = "func_808003EC_chbadjinjo")]
pub fn attack_tick<W: MinjoWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    let minjo = block_mut::<W, Minjo>(world, actor, 0);
    if minjo.attack_cooldown > 0.0 {
        minjo.attack_cooldown -= delta;
        return;
    }
    minjo.attack_cooldown = ATTACK_PERIOD;
    let yaw = world.actors().get(actor).rotation.y;
    let player_yaw = yaw_to_player(world.framework(), actor);
    if angle_difference_magnitude(yaw, player_yaw) > FACING_ANGLE {
        return;
    }
    let data = &world.content().enemies.minjo;
    if route_chaser::notices_player(world, actor, BURST_REACH) {
        let (mut origin, sound) = (data.burst_offset, data.attack_sound);
        add_assign(&mut origin, &position_of(world, actor));
        emit_burst(world, &origin, player_yaw);
        play_voice(world, actor, sound);
        world.actors_mut().get_mut(actor).timer = BURST_TIME;
        block_mut::<W, Minjo>(world, actor, 0).burst_timer = BURST_TIME;
        enter_state(world, actor, RETURN);
    } else {
        let (mut origin, sound) = (data.puff_offset, data.wander_sound);
        add_assign(&mut origin, &position_of(world, actor));
        emit_puff(world, actor, &origin, yaw);
        if world.frame_masked(WANDER_SOUND_MASK) != 0 {
            play_voice(world, actor, sound);
        }
    }
}

/// Lets the marker hurt while the burst lasts.
fn mark_attack<W: MinjoWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    let minjo = block_mut::<W, Minjo>(world, actor, 0);
    let kind = if minjo.burst_timer > 0.0 {
        minjo.burst_timer -= delta;
        ATTACK_MARKER
    } else {
        CALM_MARKER
    };
    let marker = world.actors().get(actor).marker.expect("a Minjo's marker");
    world.markers_mut().get_mut(marker).packed.set_kind(kind);
}

/// A frame of the Minjo's way along its route.
fn walk<W: MinjoWorld>(world: &mut W, actor: ActorIndex, speed_scale: f32) {
    steer_to_anchor::<W, Minjo>(world, actor);
    let duration = world.content().enemies.minjo.speed_duration;
    let speed = local::<W, Motion>(world, actor).speed;
    world.set_duration_by_speed(actor, duration, speed);
    move_scaled(world, actor, CHASE_STEPS, speed_scale);
}

/// The strength of the stick that drives the actor.
fn stick_strength<W: MinjoWorld>(world: &mut W, actor: ActorIndex) -> f32 {
    // Without options nothing is written.
    world.stick_strength_or_yaw(actor, &mut 0.0, StickYawOptions(0))
}

/// A frame of the Minjo's state.
///
/// # Panics
///
/// As [`emit_puff`], and if the actor has no marker.
#[doc(alias = "func_8080059C_chbadjinjo")]
pub fn update<W: MinjoWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).presentation.presentation_bit_2() {
        release_voice(world, actor);
        return;
    }
    mark_attack(world, actor);
    step_timer(world, actor);

    let this = world.actors().get(actor);
    let animated = this.animation.is_some();
    let player = world.framework().player_sense.position();
    let player_yaw = yaw_towards_point(&this.position, &player).unwrap_or(0.0);
    let turn = signed_angle_difference(this.rotation.y, player_yaw);
    let speed_scale = if animated {
        let time = world.animation_timer(actor);
        evaluate(&world.content().enemies.minjo.speed_curve, time)
    } else {
        1.0
    };

    match state_of(world, actor) {
        IDLE => {
            if world.next_unit() < FIDGET_CHANCE {
                let position = position_of(world, actor);
                let unwatched = world.main_player_faces_away_from(&position, UNWATCHED_TOLERANCE);
                world.play_animation(actor, if unwatched { FIDGET_UNWATCHED } else { FIDGET });
            }
            if wants_to_chase(world, actor) {
                enter_state(world, actor, CHASE);
            }
        }
        FIDGET => {
            let sound = world.content().enemies.minjo.fidget_sound;
            fidget(world, actor, sound);
        }
        FIDGET_UNWATCHED => {
            let sound = world.content().enemies.minjo.unwatched_fidget_sound;
            fidget(world, actor, sound);
        }
        TURN => {
            let steps = world.content().enemies.minjo.turn_steps.clone();
            world.play_footsteps(actor, Some(&steps));
            if world.has_passed(actor, ANIMATION_END) {
                enter_state(world, actor, IDLE);
            } else {
                let step = TURN_SPEED * world.frame_time().delta();
                let yaw = &mut world.actors_mut().get_mut(actor).rotation.y;
                *yaw += if turn >= 0.0 { -step } else { step };
            }
        }
        CHASE => {
            head_for_player(world, actor);
            if is_driven(world, actor) {
                let strength = follow_stick(world, actor);
                move_scaled(world, actor, DRIVEN_STEPS, strength * speed_scale);
                if stick_strength(world, actor) < REST_STICK {
                    enter_state(world, actor, IDLE);
                }
                attack_tick(world, actor);
            } else {
                walk(world, actor, speed_scale);
                attack_tick(world, actor);
                if loses_player(world, actor, SIGHT_DISTANCE) {
                    enter_state(world, actor, RETURN);
                }
            }
        }
        RETURN => {
            if wants_to_chase(world, actor) {
                enter_state(world, actor, CHASE);
            }
            walk(world, actor, speed_scale);
            if world.is_turn_frame(actor) && world.chance(RETHINK_CHANCE) {
                let home = block::<W, Minjo>(world, actor, 0).home;
                if is_point_in_sphere(&position_of(world, actor), HOME_REACH, &home) {
                    enter_state(world, actor, IDLE);
                }
            }
        }
        DEAD if world.is_stopped(actor) => {
            reset_activity_radius(world, actor, false);
            vanish(world, actor, RespawnState::VANISHING);
        }
        _ => {}
    }

    if world.animation_id(actor) == WALK_ANIMATION {
        world.play_footsteps(actor, None);
    }
    if !is_driven(world, actor)
        && state_of(world, actor).0 < TURN.0
        && turn.abs() > TURN_TRIGGER_ANGLE
    {
        world.play_animation(actor, TURN);
    }
    if state_of(world, actor).0 < FIRST_FOREIGN_STATE {
        world.push_players_out_of_actor_sphere(actor);
    }
    release_voice(world, actor);
}

/// A frame of a fidget, with its sound.
fn fidget<W: MinjoWorld>(world: &mut W, actor: ActorIndex, sound: SoundScriptRef) {
    voice_at(world, actor, sound, FIDGET_SOUND_TIME);
    if world.has_passed(actor, ANIMATION_END) {
        enter_state(world, actor, IDLE);
    }
}

/// Leaves the Minjo to its respawn record; without one it fades out for good.
fn vanish<W: MinjoWorld>(world: &mut W, actor: ActorIndex, state: RespawnState) {
    if !world.set_respawn_state(actor, state) {
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
    }
}

/// The Minjo's messages: a shot kills it, and Bottles' revenge possesses and releases it.
#[doc(alias = "func_80800C90_chbadjinjo")]
pub fn on_message<W: MinjoWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            world.acquire_route(actor);
            let colour = block::<W, Minjo>(world, actor, 0).colour;
            world.set_model(actor, MODEL, FIRST_COLOUR + u16::from(colour));
        }
        Message::SHOT => {
            let sound = world.content().enemies.minjo.death_sound;
            play_voice(world, actor, sound);
            enter_state(world, actor, DEAD);
        }
        Message::POSSESSED => enter_state(world, actor, CHASE),
        Message::RELEASED => {
            if world.refresh_territory_volume(actor) {
                enter_state(world, actor, RETURN);
            } else {
                vanish(world, actor, RespawnState::RELOCATING);
            }
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let (part, variant) = DRAWN_PART;
            world.set_part_selector(part, variant);
        }
        Message::ICE_CHUNKS => {
            let chunks = world.content().enemies.minjo.ice_chunks;
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            return ICE_CHUNKS_REPLY;
        }
        Message::FELL_OUT => {
            return i32::from(world.set_respawn_state(actor, RespawnState::WAITING));
        }
        _ => return 0,
    }
    1
}

/// The Minjo's removal needs nothing.
#[doc(alias = "func_80800DF0_chbadjinjo")]
pub fn on_remove<W: MinjoWorld>(_world: &mut W, _actor: ActorIndex) {}

/// The argument of the dialog for the Minjo's colour.
///
/// # Panics
///
/// If the colour is none of the nine (the original reads past its table).
#[doc(alias = "func_80800DF8_chbadjinjo")]
pub fn dialog_argument<W: MinjoWorld>(world: &W, actor: ActorIndex) -> i16 {
    let colour = block::<W, Minjo>(world, actor, 0).colour;
    world.content().enemies.minjo.colour_dialog_arguments[usize::from(colour)]
}

/// Starts a state with its animation.
#[doc(alias = "func_80800E28_chbadjinjo")]
pub fn enter_state<W: MinjoWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    world.play_animation(actor, state);
    match state {
        CHASE => {
            if !world.replace_progress_flag(EXPLAINED, true) {
                let argument = dialog_argument(world, actor);
                let this = world.actors().get(actor);
                let (marker, position) = (this.marker, this.position);
                world.start_dialog(marker, DIALOG, DIALOG_OPTIONS, &position, argument);
            }
            let sound = world.content().enemies.minjo.chase_sound;
            play_voice(world, actor, sound);
            let motion = local_mut::<W, Motion>(world, actor);
            set_target_speed(motion, full_speed(motion));
        }
        RETURN => {
            let home = block::<W, Minjo>(world, actor, 0).home;
            let motion = local_mut::<W, Motion>(world, actor);
            motion.anchor = home;
            set_target_speed(motion, target_speed(motion) * RETURN_SPEED);
        }
        DEAD => {
            let this = world.actors_mut().get_mut(actor);
            this.territory.set_territory_group(-1);
            this.territory.set_territory_volume(-1);
            this.lifecycle.set_blocks_routes(false);
            this.lifecycle.set_chases(false);
            set_collidable(world, actor, false);
            reset_activity_radius(world, actor, true);
        }
        _ => {}
    }
}

/// Whether the Minjo sets out for the player; a driven one when the stick is moved. Not while its
/// timer runs.
#[doc(alias = "func_80800F7C_chbadjinjo")]
pub fn wants_to_chase<W: MinjoWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).timer > 0.0 {
        return false;
    }
    if is_driven(world, actor) {
        return stick_strength(world, actor) > WAKE_STICK;
    }
    finds_player(world, actor, SIGHT_DISTANCE)
}

/// Plays a sound of the Minjo when its animation passes a time.
#[doc(alias = "func_80801054_chbadjinjo")]
pub fn voice_at<W: MinjoWorld>(world: &mut W, actor: ActorIndex, sound: SoundScriptRef, time: f32) {
    if world.has_passed(actor, time) {
        play_voice(world, actor, sound);
    }
}

/// Plays a sound of the Minjo on the one source it keeps for all of them, made on first use.
#[doc(alias = "func_80801090_chbadjinjo")]
pub fn play_voice<W: MinjoWorld>(world: &mut W, actor: ActorIndex, sound: SoundScriptRef) {
    let this = world.actors().get(actor);
    let (position, mut voice) = (this.position, this.loop_sound);
    if voice.is_none() {
        voice = world.new_one_shot(actor, Some(&position));
        world.actors_mut().get_mut(actor).loop_sound = voice;
        let held = i32::from(ReleasePolicy::HELD.0);
        world.set_source_release_policy(voice.unwrap_or(SourceId::NONE), held);
    }
    let source = voice.unwrap_or(SourceId::NONE);
    world.set_source_volume(source, VOICE_VOLUME);
    world.set_source_pitch(source, 1.0);
    world.run_sound_script(voice, Some(&position), Some(sound));
    world.play_source(voice);
}

/// Gives the Minjo's source back once its sound has ended.
#[doc(alias = "func_80801118_chbadjinjo")]
pub fn release_voice<W: MinjoWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(voice) = world.actors().get(actor).loop_sound
        && !world.is_playing(voice)
    {
        world.finish_source(voice);
        world.actors_mut().get_mut(actor).loop_sound = None;
    }
}
