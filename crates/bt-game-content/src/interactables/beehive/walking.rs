//! The walking beehive (`overlays/ch/bad/beehive.c`, overlay `chbadbeehive`, 9 functions): a
//! hive that rests, walks after the player when it notices them, and walks back home when it has
//! lost them. A player may possess it ([`Message::POSSESSED`]); it is then steered by the stick.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbadbeehive_entrypoint_0` | [`info`] |
//! | `func_8080000C_chbadbeehive` | [`level_speed`] |
//! | `func_808000EC_chbadbeehive` | [`first_update`] |
//! | `func_80800158_chbadbeehive` | [`buzz`] |
//! | `func_80800298_chbadbeehive` | [`update`] |
//! | `func_8080070C_chbadbeehive` | [`on_message`] |
//! | `func_808008F0_chbadbeehive` | [`on_remove`] |
//! | `func_808008F8_chbadbeehive` | [`set_state`] |
//! | `func_80800990_chbadbeehive` | [`wakes`] |
//!
//! The hive's states are the animations it plays: [`RESTING`], [`WALKING`] and [`RETURNING`]; the
//! state is the territory's kind state, which [`play_animation`](BeehiveServices::play_animation)
//! sets.
//!
//! - **\[D\] The route is data block 0** ([`RouteBlock`], 0x1C bytes): the steering result, the
//!   hive's own copy of its block word (the original copies the halfword into the word after the
//!   result and passes the word on to the turn), and where the route began (home).
//! - **\[D\] The motion block.** The words 0 to 7 of the local block are the motion the move steps
//!   read ([`Motion`]: the anchor, the speed, the velocity, the vertical speed). The hive keeps
//!   its goal in the anchor and its target and level speeds in the velocity's words, so the state
//!   holds the words by their names and builds the motion for a move (`move_by`).
//! - **\[D\] The empty removal hook** `func_808008F0_chbadbeehive` is [`on_remove`], an empty
//!   function the descriptor names.

use super::{
    BUZZ, BUZZ_PITCH_OFFSET, BUZZ_POLICY, BUZZ_RANGE, BUZZ_VOLUME, BeehiveServices, drop_point,
    source_option,
};
use crate::interactables::breakables::destroyed_exploder;
use crate::interactables::kind_data;
use bt_audio::sfx::SourceId;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::scalar::approach;
use bt_core::math::vec3::{Vec3, copy};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, ActorInfo, MessageHook};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{
    KindBlock, KindEntry, KindState, block, block_mut, local, local_mut,
};
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::{Motion, MoveSteps};

/// The walking hive's actor id.
pub const WALKING_BEEHIVE: ActorId = ActorId(0x19A);

/// The state of a hive that rests (the animation it plays).
pub const RESTING: AnimationIndex = AnimationIndex(1);
/// The state of a hive that walks after the player.
pub const WALKING: AnimationIndex = AnimationIndex(2);
/// The state of a hive that walks home.
pub const RETURNING: AnimationIndex = AnimationIndex(3);
/// The states from this on are not the hive's: the players are not pushed out of it.
const FIRST_FOREIGN_STATE: u32 = 4;

/// The stick's strength above which a possessed resting hive starts walking.
const STICK_THRESHOLD: f32 = 0.1;
/// The number of frames a turn is damped over, and the turn's dead zone and largest step.
const POSSESSED_TURN: (f32, f32, f32) = (0.2, 8.0, 500.0);
/// The turn after a steering step: the limit, the speed and the acceleration.
const ROUTE_TURN: (f32, f32, f32) = (0.15, 8.0, 200.0);
/// The distance a steering step looks ahead.
const STEER_DISTANCE: f32 = 200.0;
/// What a steering step tests and avoids.
const STEER_OPTIONS: SteerOptions = SteerOptions(0x5800);
/// The speed the hive gains per second.
const ACCELERATION: f32 = 400.0;
/// The steps of a possessed hive's move, and of a hive that steers itself.
const POSSESSED_STEPS: MoveSteps = MoveSteps(0x20_5015);
const ROUTE_STEPS: MoveSteps = MoveSteps(0x30_5115);
/// The chance, on a turn frame, to re-think the walk.
const RETHINK_CHANCE: f32 = 0.2;
/// How far the player may be and still be noticed.
const NOTICE_RADIUS: i32 = 1000;
/// How close to its home a returning hive rests.
const HOME_RADIUS: f32 = 100.0;
/// The factor by which a hive that walks home slows down.
const RETURN_SLOWDOWN: f32 = 0.5;
/// The reply to the request for the ice chunks.
const ICE_CHUNKS_REPLY: i32 = 4;
/// The options of the explosion at the shooter's prop point.
const EXPLOSION: ExploderOptions = ExploderOptions(0x20);
/// The dust of the pieces and its scale, and the shown section of the pieces.
const PIECE_DUST: (DustKind, f32) = (DustKind(2), 1.0);
const PIECE_SECTION: (i32, i32) = (3, 2);
/// The part of the model that is shown while the hive is drawn.
const DRAWN_PART: (i32, i32) = (3, 2);
/// The animation the hive walks with: the times at which its step sounds.
const STEP_TIMES: [f32; 2] = [0.48, 0.98];
/// The ids of the animations the buzz restarts in.
const WALK_ANIMATION: i32 = 0x1C7;
const REST_ANIMATION: i32 = 0x54;

/// The walking hive's local state: the words 0 to 7 of its local block, which are also the motion
/// the move steps read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkingBeehive {
    /// Words 0 to 2 (the motion's anchor): the point the hive walks to.
    pub goal: Vec3,
    /// Word 3 (the motion's speed).
    pub speed: f32,
    /// Word 4 (the velocity's first component; unused by the hive).
    pub spare: f32,
    /// Word 5 (the velocity's second component): the speed the hive walks up to.
    pub target_speed: f32,
    /// Word 6 (the velocity's third component): the speed this level gives the hive.
    pub level_speed: f32,
    /// Word 7 (the motion's vertical speed).
    pub vertical: f32,
}

impl KindState for WalkingBeehive {}

impl WalkingBeehive {
    /// The motion the move steps read, of these words.
    fn motion(&self) -> Motion {
        Motion {
            anchor: self.goal,
            speed: self.speed,
            velocity: Vec3 {
                x: self.spare,
                y: self.target_speed,
                z: self.level_speed,
            },
            vertical: self.vertical,
        }
    }

    /// Takes the words a move changed back from the motion.
    fn take(&mut self, motion: &Motion) {
        self.goal = motion.anchor;
        self.speed = motion.speed;
        self.spare = motion.velocity.x;
        self.target_speed = motion.velocity.y;
        self.level_speed = motion.velocity.z;
        self.vertical = motion.vertical;
    }
}

/// The hive's data block 0 (0x1C bytes): the route.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RouteBlock {
    /// +0x00: what the steering step left.
    pub steer: SteerResult,
    /// +0x0C: the hive's copy of the result's block, as a word.
    pub last_block: SteerBlock,
    /// +0x10: where the route began (the hive's position at its first update).
    pub home: Vec3,
}

impl KindState for RouteBlock {}

/// The walking hive's ROM content.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkingBeehiveData {
    /// `D_80800AEC_chbadbeehive`: the sound of a step.
    pub step_sound: SoundScriptRef,
    /// `D_80800AFC_chbadbeehive`, `D_80800B0C_chbadbeehive`: the two sounds of the break.
    pub break_sounds: [SoundScriptRef; 2],
    /// `D_80800BE4_chbadbeehive`: the burst's particles.
    pub burst: ParticleScriptRef,
    /// `D_80800B64_chbadbeehive`: the times of the resting animation at which the buzz restarts.
    pub rest_windows: Vec<f32>,
    /// `D_80800B74_chbadbeehive`: the times of the walking animation at which the buzz restarts.
    pub walk_windows: Vec<f32>,
    /// `D_80800B90_chbadbeehive`: the factor of the hive's speed by the animation's timer (nine
    /// points).
    pub speed_curve: Vec<CurvePoint>,
    /// `D_80800BD8_chbadbeehive`: the animation's duration by the speed.
    pub speed_range: SpeedDuration,
    /// `D_80800ABC_chbadbeehive`: the reply to the request for the ice chunks.
    pub ice_chunks: IceChunksRef,
}

impl Default for WalkingBeehiveData {
    fn default() -> Self {
        WalkingBeehiveData {
            step_sound: SoundScriptRef::default(),
            break_sounds: [SoundScriptRef::default(); 2],
            burst: ParticleScriptRef::default(),
            rest_windows: Vec::new(),
            walk_windows: Vec::new(),
            speed_curve: Vec::new(),
            speed_range: SpeedDuration {
                base: 0.0,
                per_unit: 0.0,
                minimum: 0.0,
            },
            ice_chunks: IceChunksRef { list: 0, count: 0 },
        }
    }
}

/// The walking hive's entry for the registry.
pub fn entry<W: BeehiveServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(447, 0x8080_0B1C),
        info: info::<W>,
    }
}

/// The walking hive's descriptor: the hooks of this module and the route block.
#[doc(alias = "chbadbeehive_entrypoint_0")]
pub fn info<W: BeehiveServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        data_blocks: [Some(route_block), None],
        local_data_sizes: [0x1C, 0],
        ..ActorInfo::default()
    }
}

/// The route block, made with the actor.
fn route_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(RouteBlock::default());
    block
}

/// The speed the level gives the hive: the levels that have walking hives, each with its own
/// (from the level's number); 0 anywhere else.
#[doc(alias = "func_8080000C_chbadbeehive")]
pub fn level_speed<W: BeehiveServices>(world: &mut W) -> f32 {
    match world.current_level().0 {
        19 => 420.0,
        16 => 440.0,
        15 => 460.0,
        18 => 480.0,
        20 => 500.0,
        21 => 550.0,
        22 => 600.0,
        23 => 650.0,
        24 => 700.0,
        25 => 630.0,
        26 => 700.0,
        _ => 0.0,
    }
}

/// The hive's route is cleared, it stands still, its home is where it is placed, and its walking
/// speed is its level's.
#[doc(alias = "func_808000EC_chbadbeehive")]
pub fn first_update<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let position = world.actors().get(actor).position;
    let route = block_mut::<W, RouteBlock>(world, actor, 0);
    route.steer.reset();
    copy(&mut route.home, &position);
    let state = local_mut::<W, WalkingBeehive>(world, actor);
    state.speed = 0.0;
    state.target_speed = 0.0;
    let speed = level_speed(world);
    local_mut::<W, WalkingBeehive>(world, actor).level_speed = speed;
}

/// The loop sound of the hive: while it walks or rests, at the times of the animation, the sound
/// restarts, tuned to the animation's timer; the hive's steps sound too.
#[doc(alias = "func_80800158_chbadbeehive")]
pub fn buzz<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    let data = world.content().interactables.walking_beehive.clone();
    let restart = match world.animation_id(actor) {
        WALK_ANIMATION => {
            if world.has_passed(actor, STEP_TIMES[0]) || world.has_passed(actor, STEP_TIMES[1]) {
                let position = world.actors().get(actor).position;
                world.play_one_shot(actor, &position, data.step_sound);
            }
            world.first_passed(actor, &data.walk_windows).is_some()
        }
        REST_ANIMATION => world.first_passed(actor, &data.rest_windows).is_some(),
        _ => false,
    };
    if restart {
        let source = world.actors().get(actor).loop_sound;
        let stored = source.unwrap_or(SourceId::NONE);
        world.stop_source(stored);
        world.set_source_sound(stored, BUZZ);
        world.set_source_volume(stored, BUZZ_VOLUME);
        let pitch = world.animation_timer(actor) + BUZZ_PITCH_OFFSET;
        world.set_source_pitch(stored, pitch);
        let position = world.actors().get(actor).position;
        world.set_source_position(stored, &position);
        world.set_source_audible_range(stored, BUZZ_RANGE.0, BUZZ_RANGE.1);
        world.set_source_release_policy(stored, BUZZ_POLICY);
        world.play_source(source);
    }
}

/// Moves the hive by the steps of a word, its speed scaled; the motion is the state's words.
fn move_by<W: BeehiveServices>(world: &mut W, actor: ActorIndex, steps: MoveSteps, scale: f32) {
    let mut motion = local::<W, WalkingBeehive>(world, actor).motion();
    world.move_actor_scaled(actor, &mut motion, steps, scale);
    local_mut::<W, WalkingBeehive>(world, actor).take(&motion);
}

/// The stick's strength of the possessed hive, asking for no yaw.
fn stick_strength<W: BeehiveServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let mut yaw = 0.0;
    world.stick_strength_or_yaw(actor, &mut yaw, StickYawOptions(0))
}

/// On a turn frame the hive looks for the way to its goal: the yaw to the goal is its target yaw,
/// and the steering step picks a heading that is free, leaving the result and its block in the
/// route.
fn steer_to_goal<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    if !world.is_turn_frame(actor) {
        return;
    }
    let goal = local::<W, WalkingBeehive>(world, actor).goal;
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = yaw_towards(this, &goal);
    let headings = Headings {
        wanted: this.rotation.y,
        goal: this.target_yaw,
    };
    let mut result = block::<W, RouteBlock>(world, actor, 0).steer;
    world.steer(
        actor,
        &mut result,
        headings,
        STEER_DISTANCE,
        STEER_OPTIONS,
        None,
    );
    let route = block_mut::<W, RouteBlock>(world, actor, 0);
    route.steer = result;
    route.last_block = result.block;
}

/// One step of the walk along the route: the turn after the steering step, the speed up to the
/// target, and the move by the factor of the animation.
fn walk_along_route<W: BeehiveServices>(world: &mut W, actor: ActorIndex, factor: f32) {
    let route = *block::<W, RouteBlock>(world, actor, 0);
    world.turn_after_step(
        actor,
        &route.steer.obstacle_position,
        route.last_block,
        ROUTE_TURN.0,
        ROUTE_TURN.1,
        ROUTE_TURN.2,
    );
    let delta = world.frame_delta();
    let state = local_mut::<W, WalkingBeehive>(world, actor);
    state.speed = approach(state.speed, state.target_speed, delta * ACCELERATION);
    move_by(world, actor, ROUTE_STEPS, factor);
}

/// The hive's state, the animation it plays.
fn kind_state<W: BeehiveServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The hive rests, walks or returns: it times, buzzes, walks by its state, pushes the players out
/// of itself and buzzes.
#[doc(alias = "func_80800298_chbadbeehive")]
pub fn update<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let data = world.content().interactables.walking_beehive.clone();
    let time = world.animation_timer(actor);
    let factor = evaluate(&data.speed_curve, time);
    if world.actors().get(actor).presentation.presentation_bit_2() {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let possessed = world.actors().get(actor).lifecycle.player_driven();
    match kind_state(world, actor) {
        1 => {
            if possessed {
                if stick_strength(world, actor) > STICK_THRESHOLD {
                    set_state(world, actor, WALKING);
                }
            } else if wakes(world, actor) {
                set_state(world, actor, WALKING);
            }
        }
        2 => {
            let speed = local::<W, WalkingBeehive>(world, actor).speed;
            world.set_duration_by_speed(actor, data.speed_range, speed);
            let player = world.framework().player_sense.position();
            local_mut::<W, WalkingBeehive>(world, actor).goal = player;
            if possessed {
                let mut yaw = world.actors().get(actor).target_yaw;
                let strength = world.stick_strength_or_yaw(actor, &mut yaw, StickYawOptions(3));
                world.actors_mut().get_mut(actor).target_yaw = yaw;
                let state = local_mut::<W, WalkingBeehive>(world, actor);
                state.speed = state.target_speed;
                world.turn_yaw(actor, POSSESSED_TURN.0, POSSESSED_TURN.1, POSSESSED_TURN.2);
                move_by(world, actor, POSSESSED_STEPS, strength * factor);
                if stick_strength(world, actor) == 0.0 {
                    set_state(world, actor, RESTING);
                }
            } else {
                steer_to_goal(world, actor);
                walk_along_route(world, actor, factor);
                if world.is_turn_frame(actor)
                    && world.chance(RETHINK_CHANCE)
                    && (!world
                        .framework()
                        .player_sense
                        .noticeable_player_within(&position_of(world, actor), NOTICE_RADIUS)
                        || !world.player_in_territory(actor))
                {
                    set_state(world, actor, RETURNING);
                }
            }
        }
        3 => {
            let speed = local::<W, WalkingBeehive>(world, actor).speed;
            world.set_duration_by_speed(actor, data.speed_range, speed);
            if wakes(world, actor) {
                set_state(world, actor, WALKING);
            }
            steer_to_goal(world, actor);
            walk_along_route(world, actor, factor);
            let position = position_of(world, actor);
            let home = block::<W, RouteBlock>(world, actor, 0).home;
            if world.is_turn_frame(actor)
                && world.chance(RETHINK_CHANCE)
                && is_point_in_sphere(&position, HOME_RADIUS, &home)
            {
                set_state(world, actor, RESTING);
            }
        }
        _ => {}
    }
    if kind_state(world, actor) < FIRST_FOREIGN_STATE {
        let position = position_of(world, actor);
        world.push_players_out_of_actor_scaled(actor, &position);
    }
    buzz(world, actor);
}

/// Where the hive is.
fn position_of<W: BeehiveServices>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

/// The hive's messages. The player wakes it (its activation gives it a sound source and a place
/// on the route), possesses or releases it; a shot or the exploder's answer breaks it.
///
/// # Panics
///
/// If the shot names no marker (the original reads through the null pointer).
#[doc(alias = "func_8080070C_chbadbeehive")]
pub fn on_message<W: BeehiveServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            let source = world.allocate_source();
            world.actors_mut().get_mut(actor).loop_sound = source_option(source);
            world.acquire_route(actor);
        }
        Message::SHOT => {
            let attacker = word_marker(argument as u32).expect("the hive is shot by no marker");
            let point = drop_point(world, actor, attacker);
            world.explode(actor, &point, EXPLOSION);
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            let data = world.content().interactables.walking_beehive.clone();
            let (position, scale) = {
                let this = world.actors().get(actor);
                (this.position, this.scale)
            };
            world.play_one_shot(actor, &position, data.break_sounds[0]);
            world.play_one_shot(actor, &position, data.break_sounds[1]);
            world.create_from_script(&position, None, scale, 1, data.burst);
            if !world.set_respawn_state(actor, RespawnState::WAITING) {
                world.mark_for_deletion(actor);
            }
            world.set_exploder_dust(exploder, PIECE_DUST.0, PIECE_DUST.1);
            world.set_exploder_section(exploder, PIECE_SECTION.0, PIECE_SECTION.1);
        }
        Message::POSSESSED => set_state(world, actor, WALKING),
        Message::RELEASED => {
            if world.refresh_territory_volume(actor) {
                set_state(world, actor, RETURNING);
            } else if !world.set_respawn_state(actor, RespawnState::RELOCATING) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
            }
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            world.set_part_selector(DRAWN_PART.0, DRAWN_PART.1);
        }
        Message::ICE_CHUNKS => {
            let chunks = world.content().interactables.walking_beehive.ice_chunks;
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            return ICE_CHUNKS_REPLY;
        }
        _ => return 0,
    }
    1
}

/// The hive's removal needs nothing.
#[doc(alias = "func_808008F0_chbadbeehive")]
pub fn on_remove<W: BeehiveServices>(_world: &mut W, _actor: ActorIndex) {}

/// The hive takes a state: it plays the animation of the state; a hive that walks aims for its
/// level's speed, one that returns for the route's home at half of it.
#[doc(alias = "func_808008F8_chbadbeehive")]
pub fn set_state<W: BeehiveServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    world.fetch_data_block(actor, 0);
    world.play_animation(actor, state);
    match state {
        WALKING => {
            let state = local_mut::<W, WalkingBeehive>(world, actor);
            state.target_speed = state.level_speed;
        }
        RETURNING => {
            let home = block::<W, RouteBlock>(world, actor, 0).home;
            let state = local_mut::<W, WalkingBeehive>(world, actor);
            copy(&mut state.goal, &home);
            state.target_speed *= RETURN_SLOWDOWN;
        }
        _ => {}
    }
}

/// Whether a resting or returning hive sets out for the player: its timer has run out, and it is a
/// turn frame, and the player is noticed within reach, and the hive may chase, and the player is
/// in its territory.
#[doc(alias = "func_80800990_chbadbeehive")]
pub fn wakes<W: BeehiveServices>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).timer > 0.0 {
        return false;
    }
    let position = position_of(world, actor);
    world.is_turn_frame(actor)
        && world
            .framework()
            .player_sense
            .noticeable_player_within(&position, NOTICE_RADIUS)
        && world.may_chase(actor)
        && world.player_in_territory(actor)
}
