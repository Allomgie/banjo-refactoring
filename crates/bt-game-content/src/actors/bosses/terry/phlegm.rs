//! The goo that [Terry](super) spits (TU `ch/phlegm.c`, overlay `chphlegm`, its first two kinds):
//! the ball that flies and splats, and the blob that hatches where one lands.
//!
//! A [ball](super::GOO_BALL) comes from Terry's mouth or, on the way up to her nest, out of the
//! sky ([`phlegm_spitter`](super::phlegm_spitter)). Only the balls of her volley all over the nest
//! hatch. A [blob](super::GOO_BLOB) lies still until she has flown off; then it crawls to the
//! player, at most [`MOST_CHASERS`] of them at once. A player's controller can drive one. The last
//! blob that is shot leaves a drop.
//!
//! | Original | Rust |
//! |---|---|
//! | `chphlegm_entrypoint_0` | [`ball_info`] (with the registration [`phlegm_kinds`]) |
//! | `chphlegm_entrypoint_1` | [`blob_info`] |
//! | `func_80800024_chphlegm` | [`ball_first_update`] |
//! | `func_808000C4_chphlegm` | [`ball_update`] |
//! | `func_8080026C_chphlegm` | [`ball_on_message`] |
//! | `func_80800354_chphlegm` | [`blob_first_update`] |
//! | `func_808003B4_chphlegm` | [`blob_update`] |
//! | `func_808005E4_chphlegm` | [`blob_on_message`] |
//! | `func_80800704_chphlegm` | [`draw`] |
//! | `func_80800748_chphlegm` | [`splat`] |
//! | `func_808007EC_chphlegm` | [`puff`] |
//!
//! - **The spawn hook** of the descriptors is the framework's own (`func_80107C2C`); the kinds set
//!   the others.
//! - **\[O3\] The ball's spin** lies in the actor's target pitch and target yaw, in degrees per
//!   second.
//! - **\[O6\]** [`puff`] and [`draw`] have no result: the original declares one and returns none.
//! - **\[A\] A blob that could not be spawned** stops the port (the original writes through the null
//!   pointer); it is never hit.

use super::{FLOWN_OFF, GOO_BALL, GOO_BLOB};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{ShortVec3, Vec3, add_assign_xz_direction, length};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{float_word, word_marker};
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::{actors_of_id, count_of_id};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::markers::{
    HandlersRef, MarkerId, prop_position, set_collidable,
};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The overlay `chphlegm`'s place in the overlay table.
pub(super) const OVERLAY: u16 = 271;
/// Where the descriptors lie: `D_80800B58_chphlegm` and `D_80800BA0_chphlegm`.
pub const BALL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0B58);
pub const BLOB_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0BA0);

/// The states of a ball: it flies, or it has splatted and fades.
const FLYING: AnimationIndex = AnimationIndex(1);
const SPLATTED: AnimationIndex = AnimationIndex(2);
/// The states of a blob: it hatches, or it lies in wait and crawls.
const HATCHING: AnimationIndex = AnimationIndex(1);
const CRAWLING: AnimationIndex = AnimationIndex(2);

/// How a ball moves: by its velocity and gravity, against walls.
const FLIGHT: MoveSteps = MoveSteps(0x40_4007);
/// How fast a ball turns, either way.
const PITCH_SPIN: f32 = 600.0;
const YAW_SPIN: f32 = 50.0;
/// How fast a splatted ball sinks in, for its scale.
const SINK_SPEED: f32 = 25.0;
/// Where a ball has missed the nest: below a height, or this far from the nest's middle.
const LOST_BELOW: f32 = -2000.0;
const LOST_BEYOND: f32 = 20000.0;
/// The ball's models: of one that hatches, and of the others.
const HATCHING_MODEL: u16 = 0x6DC;
const PLAIN_MODEL: u16 = 0x876;
/// The sprites of the drops: of goo that hatches, and of the other.
const HATCHING_DROPS: u16 = 0x95C;
const PLAIN_DROPS: u16 = 0x95D;
/// How far the drops of a splat fly up, for the goo's scale: a landed ball's and a shot blob's
/// (into the ground), and a shot ball's.
const LANDING_RISE: f32 = -20.0;
const BLOB_RISE: f32 = -10.0;
const SHOT_RISE: f32 = 0.0;
const SPLAT_PARTICLES: i32 = 10;
const PUFF_PARTICLES: i32 = 2;

/// A blob's speed for its scale, and the seconds it still waits once Terry has flown off.
const CRAWL_SPEED: f32 = 150.0;
const WAIT_TIME: (f32, f32) = (0.8, 1.0);
/// The blobs that are looked at, and how many may chase the player without being the nearest.
const BLOB_ROOM: usize = 10;
pub const MOST_CHASERS: usize = 4;
/// The stick of a player who drives a blob gives its heading, and the resting one its own yaw.
const DRIVEN_YAW: StickYawOptions =
    StickYawOptions(StickYawOptions::HEADING.0 | StickYawOptions::OWN_YAW_AT_REST.0);
/// Where a crawling blob looks for the ground: from above its place to below it.
const GROUND_ABOVE: f32 = 100.0;
const GROUND_BELOW: f32 = 80.0;

/// What the last blob leaves.
const DROP: u32 = 3;
const BURST_OPTIONS: ExploderOptions = ExploderOptions(
    ExploderOptions::DETACH_SOURCE.0
        | ExploderOptions::REMOVE_SOURCE.0
        | ExploderOptions::NO_COLLIDE.0,
);
/// The parts of the blob's model: whole, it shows the first; its pieces show the second.
const WHOLE_PART: i32 = 3;
const PIECES_PART: i32 = 4;

/// The ROM content of the ball and the blob.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhlegmData {
    /// How fast a blob crawls over the time of its animation (`D_80800C30`).
    pub crawl_curve: [CurvePoint; 4],
    /// The bones whose pieces fly when a blob bursts (`D_80800C50`).
    pub burst_bones: Vec<i16>,
    /// Goo splats: its drops and its sound (`D_80800C5C`, `D_80800C88`).
    pub splat_script: ParticleScriptRef,
    pub splat_sound: SoundDesc,
    /// The trail of a flying ball (`D_80800C98`).
    pub puff_script: ParticleScriptRef,
}

/// What the goo and [its spitter](super::phlegm_spitter) ask of the world besides the actors and
/// the content: one method per original callee whose port item's bound lies outside `ActorWorld`
/// (rule 19a).
pub trait PhlegmServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9078`: counts a timer down; whether it has just run out (`FrameTime::step_timer`;
    /// bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800D90A4`: counts a timer down; whether it has run out
    /// (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;
    /// `func_800DC298`: a random choice (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_800DC178`: a random number (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8008FE68`: where the main player is (`main_player::player_position`; bound
    /// `PlayersState`).
    fn main_player_position(&mut self) -> Vec3;
    /// `func_80090150`: whether the actors may notice the main player
    /// (`main_player::main_player_noticeable`; bound `PartyWorld + PlayerWorld`).
    fn main_player_noticeable(&mut self) -> i32;
    /// `func_800F55FC`: the flags of the floor a player stands on (`PartyWorld::floor_flags_of`).
    fn floor_flags_of(&mut self, player: PlayerSlot) -> u32;
    /// `func_800C954C`: whether a transition of the screen runs
    /// (`ScreenEffectWorld::main_transition_active`).
    fn main_transition_active(&mut self) -> bool;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        argument: i16,
    ) -> u32;

    /// `func_8010B990`: moves the actor by the move steps (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_80102BF8`: turns the actor towards its target yaw (`rotation::turn_yaw`; bound
    /// `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `_subaddiejoy_entrypoint_9`: the strength of the stick that drives the actor, and its
    /// heading into `yaw` (`kit::joy::stick_strength_or_yaw`; bound `JoyWorld`).
    fn stick_strength_or_yaw(
        &mut self,
        actor: ActorIndex,
        yaw: &mut f32,
        options: StickYawOptions,
    ) -> f32;
    /// `_suchase_entrypoint_1`: whether the actor may chase the player (`kit::chase::may_chase`;
    /// bound `ActorWorld + EngineWorld + SpatialWorld`).
    fn may_chase(&mut self, actor: ActorIndex) -> bool;
    /// `func_800C6A7C`: the first triangle a segment hits; `to` ends at the hit
    /// (`collision::segment_hit`; bound `CollisionEnv`).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state
    /// (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101FDC`: starts an entry of the kind's animations without its flags
    /// (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101F24`: how far the actor's animation has run, 0 to 1 (`playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80103140`: gives the actor a model and an animation asset; the old model
    /// (`model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `func_80103DFC`: the centre of the actor's model (`metrics::model_centre`; bound
    /// `ActorWorld + ModelWorld`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_800DF744`: switches a part of the next model drawn
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA3FC`: sets the asset an emitter's particles show (`Emitter::set_asset`; bound
    /// `ParticleWorld`).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8`: runs a particle script (`ParticleWorld::run_particle_script`; bound
    /// `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
    /// `_chexploder_entrypoint_4`: starts an explosion of an actor at a prop's position
    /// (`exploder::explode_at`; bound `ExploderBounds`).
    fn explode_at(&mut self, source: ActorIndex, position: &ShortVec3, options: ExploderOptions);
    /// `_chexploder_entrypoint_9`: the shown state of a section of the exploded model
    /// (`exploder::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
    /// `_chexploder_entrypoint_10`: keeps the pieces of the listed bones moving and stops the
    /// others (`exploder::keep_exploder_bones`; bound `ExploderBounds`).
    fn keep_exploder_bones(&mut self, exploder: ActorIndex, bones: &[i16]);

    /// `_chbaddiesetup_entrypoint_5` with `_chbaddiesetup_entrypoint_10` as the hook: spawns a
    /// reward through the bounce after the actor loop. The words are the actor id and the
    /// position's and the yaw's floats (`HitWorld::queue_reward_spawn`; bound `HitWorld`).
    fn queue_reward_spawn(&mut self, words: [u32; 5]);
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
}

/// The kinds of this module, with the actor id each is registered under.
pub fn phlegm_kinds<W: PhlegmServices>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = |data, info| KindEntry { data, info };
    vec![
        (GOO_BALL, entry(BALL_DATA, ball_info::<W>)),
        (GOO_BLOB, entry(BLOB_DATA, blob_info::<W>)),
    ]
}

/// The ball's descriptor.
#[doc(alias = "chphlegm_entrypoint_0")]
pub fn ball_info<W: PhlegmServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: GOO_BALL,
        update: Some(ball_update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(|world, actor, list| world.set_standard_draw(actor, list)),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(ball_first_update::<W>),
        on_message: Some(ball_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The blob's descriptor.
#[doc(alias = "chphlegm_entrypoint_1")]
pub fn blob_info<W: PhlegmServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: GOO_BLOB,
        update: Some(blob_update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(blob_first_update::<W>),
        on_message: Some(blob_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The ROM content of the goo.
fn data<W: ContentWorld>(world: &W) -> &PhlegmData {
    &world.content().bosses.terry.phlegm
}

/// The state of a kind of this family: its animation entry.
pub(super) fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Whether a blob hatches where the ball lands (the lifecycle's first latch of the kind).
fn hatches<W: ActorWorld>(world: &W, ball: ActorIndex) -> bool {
    world.actors().get(ball).lifecycle.kind_latch()
}

/// The marker a message names.
///
/// # Panics
///
/// If it names none (the original reads through the null pointer).
fn attacker(argument: i32) -> MarkerId {
    word_marker(argument.cast_unsigned()).expect("goo is shot by an attacker")
}

// ---- the ball ----

/// Gives the ball its spin. One that hatches cannot be hit.
///
/// # Panics
///
/// If the ball hatches and has no marker.
#[doc(alias = "func_80800024_chphlegm")]
pub fn ball_first_update<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    let pitch_spin = either_way(world, PITCH_SPIN);
    let yaw_spin = either_way(world, YAW_SPIN);
    let ball = world.actors_mut().get_mut(actor);
    ball.target_pitch = pitch_spin;
    ball.target_yaw = yaw_spin;
    if hatches(world, actor) {
        set_collidable(world, actor, false);
    }
}

/// A speed forwards or backwards, as likely as not.
fn either_way<W: PhlegmServices>(world: &mut W, speed: f32) -> f32 {
    if world.chance(0.5) { speed } else { -speed }
}

/// A frame of the ball.
///
/// # Panics
///
/// If the ball lands and has no marker.
#[doc(alias = "func_808000C4_chphlegm")]
pub fn ball_update<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    match state(world, actor) {
        FLYING => fly(world, actor),
        SPLATTED => {
            let delta = world.frame_delta();
            let ball = world.actors_mut().get_mut(actor);
            ball.position.y -= ball.scale * delta * SINK_SPEED;
        }
        _ => {}
    }
}

/// The ball flies on, spinning, until it lands or is lost. A ball out of the sky is never lost.
fn fly<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    let mut motion = *local::<W, Motion>(world, actor);
    let result = world.move_actor(actor, &mut motion, FLIGHT);
    *local_mut(world, actor) = motion;

    let delta = world.frame_delta();
    let hatches = hatches(world, actor);
    let drops = if hatches { HATCHING_DROPS } else { PLAIN_DROPS };
    puff(world, actor, drops);
    let ball = world.actors_mut().get_mut(actor);
    ball.rotation.x = normalize_degrees(ball.rotation.x + delta * ball.target_pitch);
    ball.rotation.y = normalize_degrees(ball.rotation.y + delta * ball.target_yaw);

    if result.any(MoveResult::LANDED) || result.any(MoveResult::HIT_WALL) {
        splat(world, actor, LANDING_RISE, drops);
        set_collidable(world, actor, false);
        world.start_animation(actor, SPLATTED);
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
        if hatches {
            world.defer_message(actor, 0);
        }
    }
    let ball = world.actors().get(actor);
    let is_lost = ball.position.y < LOST_BELOW || length(&ball.position) > LOST_BEYOND;
    if !ball.lifecycle.kind_latch_2() && is_lost {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The ball's messages: it hatches, it is shot, it gets its model again.
///
/// # Panics
///
/// If the blob could not be spawned (the original writes through the null pointer), or if the ball
/// is shot without an attacker or has no marker.
#[doc(alias = "func_8080026C_chphlegm")]
pub fn ball_on_message<W: PhlegmServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => {
            let blob =
                spawn_at_actor(world, GOO_BLOB, actor).expect("phlegm ball: blob spawn failed");
            let scale = world.actors().get(actor).scale;
            world.actors_mut().get_mut(blob).set_scale(scale);
        }
        Message::SHOT => {
            set_collidable(world, actor, false);
            splat(world, actor, SHOT_RISE, PLAIN_DROPS);
            let is_player = world.markers().get(attacker(argument)).packed.kind() == 0;
            if !is_player {
                world.framework_mut().mark_for_deletion(actor);
            }
        }
        Message::ACTIVATED => {
            let model = if hatches(world, actor) {
                HATCHING_MODEL
            } else {
                PLAIN_MODEL
            };
            world.set_model(actor, model, 0);
        }
        _ => return 0,
    }
    1
}

// ---- the blob ----

/// The blob looks at the player and gets its speed and its wait.
#[doc(alias = "func_80800354_chphlegm")]
pub fn blob_first_update<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    let yaw = yaw_to_player(world.framework(), actor);
    let blob = world.actors_mut().get_mut(actor);
    blob.target_yaw = yaw;
    blob.rotation.y = yaw;
    let speed = blob.scale * CRAWL_SPEED;
    local_mut::<W, Motion>(world, actor).speed = speed;
    let (shortest, longest) = WAIT_TIME;
    world.actors_mut().get_mut(actor).timer = world.next_float_in(shortest, longest);
}

/// A frame of the blob: once hatched it can be hit and turns to the player.
///
/// # Panics
///
/// If the blob has hatched and has no marker.
#[doc(alias = "func_808003B4_chphlegm")]
pub fn blob_update<W: PhlegmServices>(world: &mut W, actor: ActorIndex) {
    match state(world, actor) {
        HATCHING => {
            if world.is_stopped(actor) {
                set_collidable(world, actor, true);
                world.play_animation(actor, CRAWLING);
            }
        }
        CRAWLING if world.framework().player_sense.noticeable() != 0 => {
            let pace = aim(world, actor);
            world.turn_yaw(actor, 0.15, 120.0, 360.0);
            if world.progress_flag(FLOWN_OFF) && waited(world, actor) && may_crawl(world, actor) {
                crawl(world, actor, pace);
            }
        }
        _ => {}
    }
}

/// Heads for the player, or where the player who drives the blob steers it; how much of its speed
/// the blob uses.
fn aim<W: PhlegmServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let blob = world.actors().get(actor);
    let mut yaw = blob.target_yaw;
    let pace = if blob.lifecycle.player_driven() {
        world.stick_strength_or_yaw(actor, &mut yaw, DRIVEN_YAW)
    } else {
        yaw = yaw_to_player(world.framework(), actor);
        1.0
    };
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    pace
}

/// Counts the blob's wait down; whether it is over.
fn waited<W: PhlegmServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let is_over = world.step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    is_over
}

/// Whether the blob may go: it is driven, or few enough chase the player, or it is the nearest.
fn may_crawl<W: PhlegmServices>(world: &mut W, actor: ActorIndex) -> bool {
    let blobs = actors_of_id(world.framework(), GOO_BLOB.0.into(), BLOB_ROOM);
    let chasers = blobs
        .into_iter()
        .filter(|&blob| world.actors().get(blob).lifecycle.chases())
        .count();
    world.actors().get(actor).lifecycle.player_driven()
        || chasers < MOST_CHASERS
        || world.may_chase(actor)
}

/// Crawls on over the ground, in the rhythm of its animation; it stays where it finds none.
fn crawl<W: PhlegmServices>(world: &mut W, actor: ActorIndex, pace: f32) {
    let delta = world.frame_delta();
    let speed = local::<W, Motion>(world, actor).speed * pace;
    let time = world.animation_timer(actor);
    let distance = delta * speed * evaluate(&data(world).crawl_curve, time);

    let blob = world.actors().get(actor);
    let skip = SurfaceFlags(blob.collision_filter);
    let mut ground = blob.position;
    add_assign_xz_direction(&mut ground, blob.rotation.y, distance);
    let above = Vec3::new(ground.x, blob.position.y + GROUND_ABOVE, ground.z);
    ground.y -= GROUND_BELOW;
    let hit = world.segment_hit(&above, &mut ground, &mut Vec3::default(), skip);
    if hit.is_some() {
        world.actors_mut().get_mut(actor).position = ground;
    }
}

/// The blob's messages: it is shot and bursts, and its pieces are dressed.
///
/// # Panics
///
/// If the blob is shot without an attacker, or the reply register does not name the exploder.
#[doc(alias = "func_808005E4_chphlegm")]
pub fn blob_on_message<W: PhlegmServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            let blob = world.actors().get(actor);
            let (id, yaw) = (blob.ids.actor_id(), blob.rotation.y);
            if count_of_id(world.framework(), id.0.into()) == 1 {
                let centre = world.model_centre(actor);
                let [x, y, z, yaw] = [centre.x, centre.y, centre.z, yaw].map(float_word);
                world.queue_reward_spawn([DROP, x, y, z, yaw]);
            }
            splat(world, actor, BLOB_RISE, HATCHING_DROPS);
            let hit = prop_position(world, attacker(argument));
            world.explode_at(actor, &hit, BURST_OPTIONS);
        }
        Message::EXPLODED => dress_pieces(world),
        _ => return 0,
    }
    1
}

/// Lets the drops of the burst blob fly, the rest of its pieces lie, and all of them fade.
fn dress_pieces<W: PhlegmServices>(world: &mut W) {
    let Some(ReplyRef::Marker(exploder)) = world.replies().pointer() else {
        panic!("the reply register names the blob's exploder");
    };
    let exploder = world.actors().of_marker(world.markers(), exploder);
    world.set_exploder_section(exploder, WHOLE_PART, 0);
    world.set_exploder_section(exploder, PIECES_PART, 1);
    let bones = data(world).burst_bones.clone();
    world.keep_exploder_bones(exploder, &bones);
    world
        .actors_mut()
        .get_mut(exploder)
        .start_fade_out_and_delete();
}

/// Draws the whole blob.
#[doc(alias = "func_80800704_chphlegm")]
pub fn draw<W: PhlegmServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_part_selector(WHOLE_PART, 1);
    world.set_part_selector(PIECES_PART, 0);
    world.set_standard_draw(actor, list);
}

// ---- the particles of both ----

/// Goo splats: drops of a sprite that fly up by `rise` for the goo's scale, and the sound.
#[doc(alias = "func_80800748_chphlegm")]
pub fn splat<W: PhlegmServices>(world: &mut W, actor: ActorIndex, rise: f32, drops: u16) {
    let goo = world.actors().get(actor);
    let (position, scale) = (goo.position, goo.scale);
    let mut end = position;
    end.y += scale * rise;
    let emitter = world.add_emitter(SPLAT_PARTICLES);
    world.set_emitter_asset(emitter, drops);
    let &PhlegmData {
        splat_script,
        splat_sound,
        ..
    } = data(world);
    world.run_particle_script(emitter, Some(&position), Some(&end), scale, splat_script);
    world.play_one_shot(actor, Some(&position), splat_sound);
}

/// The trail of a flying ball: a few drops of a sprite.
#[doc(alias = "func_808007EC_chphlegm")]
pub fn puff<W: PhlegmServices>(world: &mut W, actor: ActorIndex, drops: u16) {
    let ball = world.actors().get(actor);
    let (position, scale) = (ball.position, ball.scale);
    let emitter = world.add_emitter(PUFF_PARTICLES);
    world.set_emitter_asset(emitter, drops);
    let script = data(world).puff_script;
    world.run_particle_script(emitter, Some(&position), None, scale, script);
}

#[cfg(test)]
mod tests;
