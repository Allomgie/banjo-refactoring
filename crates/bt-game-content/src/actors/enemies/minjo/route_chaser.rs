//! What the kinds that chase the player along a route share: the services they reach the route kit,
//! the stick and the move steps through, and the two ways they follow their anchor, on their own
//! ([`steer_to_anchor`]) and by the stick of the player who drives them ([`follow_stick`]).
//!
//! A chaser's local block is its [`Motion`]. The anchor is the point it heads for, and the
//! velocity's second component holds the speed it tends to ([`target_speed`]).
//!
//! The module holds what the Minjo and the crystal baddie do alike, with the same numbers, and
//! [`RouteChaserServices`] what both of them call. It takes no parameter for another kind: a kind
//! whose numbers differ writes its own block.

use crate::kind::{Embeds, KindState, block_part, block_part_mut, local, local_mut};
use bt_core::math::scalar::approach;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};

/// How far a steering step looks ahead, and what it tests and avoids.
const STEER_DISTANCE: f32 = 200.0;
const STEER_OPTIONS: SteerOptions = SteerOptions(0x5800);
/// The turn after a steering step: the limit, the speed and the acceleration.
const ROUTE_TURN: (f32, f32, f32) = (0.15, 8.0, 200.0);
/// The turn of a driven chaser: the factor, the dead zone and the largest step.
const DRIVEN_TURN: (f32, f32, f32) = (0.2, 8.0, 500.0);
/// The speed a chaser gains or loses per second until it has its target speed.
const ACCELERATION: f32 = 400.0;
/// The steps of a chaser's move, driven and on its own.
pub const DRIVEN_STEPS: MoveSteps = MoveSteps(0x20_5015);
pub const CHASE_STEPS: MoveSteps = MoveSteps(0x30_5115);
/// The chance, on a turn frame, that a chaser thinks again about where it is going.
pub const RETHINK_CHANCE: f32 = 0.2;

/// What a chaser keeps of its steering: its data block 0, or the start of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steering {
    /// What the last steering step left.
    pub result: SteerResult,
    /// The result's block bits as they were on the last turn frame.
    pub block: SteerBlock,
}

impl KindState for Steering {}

/// What a chaser reaches of the rest of the game: one method per callee that leaves the content,
/// with the port item and its bound.
pub trait RouteChaserServices: ActorWorld {
    /// The frame's time, which the timers and the speeds read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800DC298`: a draw that holds with a probability (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80105230`: the footsteps of the actor's animation, at the times of a list or, without
    /// one, of the animation's own (`bt_audio::sfx::footsteps::play_footsteps`; bound
    /// `Environment + FootstepEnvironment`).
    fn play_footsteps(&mut self, actor: ActorIndex, times: Option<&[f32]>);
    /// `func_800DF744`: chooses what a part of the next model drawn shows
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_80107070`: moves the actor's respawn record to a state; whether it has one
    /// (`respawn::set_respawn_state`; bound `PhysicsWorld + AnimationWorld + EngineWorld +
    /// ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `_subaddierouteDll_entrypoint_1`: gives the actor its territory's route
    /// (`kit::route::acquire_route`; bound `ActorWorld + SpatialWorld`).
    fn acquire_route(&mut self, actor: ActorIndex);
    /// `_subaddierouteDll_entrypoint_4`: whether the actor steers in this frame
    /// (`kit::route::is_turn_frame`; bound `ActorWorld + EngineWorld`).
    fn is_turn_frame(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddierouteDll_entrypoint_7`: a steering step (`kit::route::steer`; bound `SteerWorld`).
    fn steer(
        &mut self,
        actor: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool;
    /// `_subaddierouteDll_entrypoint_5`: turns the actor after a steering step
    /// (`kit::route::turn_after_step`; bound `ActorWorld + EngineWorld`).
    fn turn_after_step(
        &mut self,
        actor: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    );
    /// `func_80102BF8`: turns the actor's yaw towards its target yaw, damped (`rotation::turn_yaw`;
    /// bound `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `_subaddiejoy_entrypoint_9`: the stick's strength, and by the options its heading in `yaw`
    /// (`kit::joy::stick_strength_or_yaw`; bound `JoyWorld`).
    fn stick_strength_or_yaw(
        &mut self,
        actor: ActorIndex,
        yaw: &mut f32,
        options: StickYawOptions,
    ) -> f32;
    /// `func_8010C3A8`: moves the actor by the steps of the word, its speed scaled
    /// (`physics::steps::move_actor_scaled`; bound `StepsEnv`).
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;
    /// `_suchase_entrypoint_1`: whether the actor may chase (`kit::chase::may_chase`; bound
    /// `ActorWorld + EngineWorld + SpatialWorld`).
    fn may_chase(&mut self, actor: ActorIndex) -> bool;
    /// `func_8010C500`: whether the main player is in the actor's territory
    /// (`player_sense::player_in_territory`; bound `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddieDll_entrypoint_3`: finds the actor's territory volume again; whether it has one
    /// (`kit::util::refresh_territory_volume`; bound `ActorWorld + SpatialWorld`).
    fn refresh_territory_volume(&mut self, actor: ActorIndex) -> bool;
}

/// The speed a chaser tends to.
pub fn target_speed(motion: &Motion) -> f32 {
    motion.velocity.y
}

/// Sets the speed a chaser tends to.
pub fn set_target_speed(motion: &mut Motion, speed: f32) {
    motion.velocity.y = speed;
}

/// Whether a player drives the actor.
pub fn is_driven<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.player_driven()
}

/// The state the actor is in, the animation it plays.
pub fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Counts the actor's timer down.
pub fn step_timer<W: RouteChaserServices>(world: &mut W, actor: ActorIndex) {
    let mut timer = world.actors().get(actor).timer;
    world.frame_time().step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
}

/// Makes the place the main player is at the chaser's anchor.
pub fn head_for_player<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.framework().player_sense.position();
    local_mut::<W, Motion>(world, actor).anchor = player;
}

/// Whether the main player can be noticed within `distance` of the actor.
pub fn notices_player<W: ActorWorld>(world: &W, actor: ActorIndex, distance: i32) -> bool {
    let framework = world.framework();
    let position = framework.actors.get(actor).position;
    framework
        .player_sense
        .noticeable_player_within(&position, distance)
}

/// Whether a chaser sets out for the main player: on a turn frame, a player it notices within
/// `distance`, may chase and has in its territory.
pub fn finds_player<W: RouteChaserServices>(
    world: &mut W,
    actor: ActorIndex,
    distance: i32,
) -> bool {
    world.is_turn_frame(actor)
        && notices_player(world, actor, distance)
        && world.may_chase(actor)
        && world.player_in_territory(actor)
}

/// Whether a chaser gives the main player up: sometimes, on a turn frame, when the player is not
/// noticed within `distance` or has left its territory.
pub fn loses_player<W: RouteChaserServices>(
    world: &mut W,
    actor: ActorIndex,
    distance: i32,
) -> bool {
    world.is_turn_frame(actor)
        && world.chance(RETHINK_CHANCE)
        && (!notices_player(world, actor, distance) || !world.player_in_territory(actor))
}

/// A frame of a chaser's way to its anchor, without the move: on a turn frame it picks a free
/// heading; it turns, and its speed approaches the target speed.
///
/// `B` is the kind's data block 0, which holds the steering.
pub fn steer_to_anchor<W: RouteChaserServices, B: Embeds<Steering>>(
    world: &mut W,
    actor: ActorIndex,
) {
    if world.is_turn_frame(actor) {
        let anchor = local::<W, Motion>(world, actor).anchor;
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw = yaw_towards(this, &anchor);
        let headings = Headings {
            wanted: this.rotation.y,
            goal: this.target_yaw,
        };
        let mut result = block_part::<W, B, Steering>(world, actor, 0).result;
        world.steer(
            actor,
            &mut result,
            headings,
            STEER_DISTANCE,
            STEER_OPTIONS,
            None,
        );
        *block_part_mut::<W, B, Steering>(world, actor, 0) = Steering {
            result,
            block: result.block,
        };
    }
    let Steering { result, block } = *block_part::<W, B, Steering>(world, actor, 0);
    let (limit, speed, acceleration) = ROUTE_TURN;
    world.turn_after_step(
        actor,
        &result.obstacle_position,
        block,
        limit,
        speed,
        acceleration,
    );
    let step = world.frame_time().delta() * ACCELERATION;
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = approach(motion.speed, target_speed(motion), step);
}

/// A frame of a driven chaser's way, without the move: it turns to the stick's heading and has its
/// target speed at once. The stick's strength.
pub fn follow_stick<W: RouteChaserServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let mut yaw = world.actors().get(actor).target_yaw;
    let options = StickYawOptions(StickYawOptions::HEADING.0 | StickYawOptions::OWN_YAW_AT_REST.0);
    let strength = world.stick_strength_or_yaw(actor, &mut yaw, options);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = target_speed(motion);
    let (factor, dead_zone, max_step) = DRIVEN_TURN;
    world.turn_yaw(actor, factor, dead_zone, max_step);
    strength
}

/// Moves a chaser by the steps of the word, its speed scaled.
pub fn move_scaled<W: RouteChaserServices>(
    world: &mut W,
    actor: ActorIndex,
    steps: MoveSteps,
    scale: f32,
) {
    let mut motion = *local::<W, Motion>(world, actor);
    world.move_actor_scaled(actor, &mut motion, steps, scale);
    *local_mut::<W, Motion>(world, actor) = motion;
}
