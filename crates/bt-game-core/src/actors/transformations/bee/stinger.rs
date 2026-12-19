//! The bee's stinger (`actors::transformations::bee::stinger`, TU `ch/stinger.c`, overlay
//! `chstinger`, actor 0x16F): a homing projectile that flies from the bee's muzzle, spins, hits
//! the map or a marker and, on maps where players hit players, the nearest other player in a cone
//! ahead of it; then it plays its impact effect and is removed.
//!
//! The kind's state is two blocks: the actor's local block ([`Motion`], the velocity at +0x28)
//! and the data block 0 ([`StingerLife`], 0x2C bytes), which the world keeps
//! ([`StingerWorld::stinger_life`]). The phase is the actor's kind state ([`StingerPhase`]).
//!
//! # Provenance
//!
//! - The kind's descriptor `D_80800870_chstinger` is initialised data of the overlay:
//!   [`stinger_info`] gives the actor id, the marker kind, the size of the data block and the
//!   hooks the code names; the rest of the descriptor is the content's.
//! - The three particle scripts are overlay data too: [`scripts`] names them by symbol (G10),
//!   places in the table the world loads.
//! - The phase change `func_80101FDC` stores the phase through the kind's table of animations;
//!   the stinger has no table, so the call is only the store of the kind state
//!   ([`StingerWorld::start_phase`]).
//! - `func_80800264_chstinger` returns the player's index and writes the direction through an
//!   out-parameter; the port returns the pair ([`find_target_player`], O6).
//! - The K&R callers pass the actor in a register where the original declares no parameter
//!   (`func_80800218_chstinger`, `func_8080025C_chstinger`); the port passes it (G5).
//!
//! # Glitch candidate
//!
//! A spawn that finds no actor ("stinger: the spawn finds no actor") reads and writes through the
//! NULL pointer in the original (Q-4dT2-10, DEVIATIONS row).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, ParticleScriptRef, ParticleWorld};
use crate::actors::player::PlayerSlot;
use crate::subsystems::combat::homing::Homing;
use crate::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::segment_cylinder_intersection_shared_output;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// N1. The stinger's actor id.
pub const STINGER_ACTOR: ActorId = ActorId(0x16F);

/// The stinger's marker kind (a literal of the descriptor).
const STINGER_MARKER_KIND: i16 = 0x27F;

/// The size of the stinger's data block 0 (a literal of the descriptor).
const LIFE_SIZE: u16 = 0x2C;

/// How far ahead of the muzzle the stinger appears (a literal of the code).
const SPAWN_REACH: f32 = 30.0;

/// The mask of the surfaces the spawn's wall test skips (a literal of the code).
const SPAWN_WALL_MASK: SurfaceFlags = SurfaceFlags(0x20020);

/// How far the stinger is pulled back from a wall (a literal of the code).
const PULL_BACK: f32 = 1.0;

/// The length and the radius of the homing search (literals of the code).
const SEARCH_LENGTH: f32 = 4500.0;
const SEARCH_RADIUS: f32 = 1200.0;

/// The move word of a flying stinger: the motion row and the wall row (a literal of the code).
const FLIGHT_STEPS: MoveSteps = MoveSteps(0x100004);

/// The move result that says a wall was hit.
const HIT_WALL: u32 = 0x20;

/// The spin, in degrees per second (a literal of the code).
const SPIN_RATE: f32 = 1200.0;

/// The radius of the sweep against the markers (a literal of the code).
const SWEEP_RADIUS: f32 = 80.0;

/// The distance after which the stinger bursts (a literal of the code).
const FLIGHT_LIMIT: f32 = 5000.0;

/// The radius of the impact's area hit and its contact kind (literals of the code).
const IMPACT_RADIUS: f32 = 120.0;
const IMPACT_KIND: i32 = 2;

/// The collision mode the stinger asks as (a literal of the code).
const QUERIER_MODE: i16 = 4;

/// The cone in front of the stinger that picks a player (literals of the code).
const CONE_RADIUS: f32 = 55.0;
const CONE_HEIGHT: f32 = 120.0;

/// The damage and the kind of a hit player (literals of the code).
const PLAYER_DAMAGE: i32 = 1;
const PLAYER_HIT_KIND: i32 = 3;

/// The hit source a stinger ignores once its owner's message arrives (a literal of the code).
const IGNORED_SOURCE: u32 = 16;

/// The emitter slots of the impact (literals of the code).
const BURST_SLOT: u32 = 0x1B;
const SPARK_SLOT: u32 = 8;

/// How many particles the burst spawns, and the bounds of its random speed (literals).
const BURST_COUNT: i32 = 3;
const BURST_SPEED: (f32, f32) = (-200.0, -400.0);

/// How far behind the stinger the puff appears (a literal of the code).
const PUFF_BEHIND: f32 = -25.0;

/// The particle scripts of the impact, by symbol (G10): places in the table the world loads.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_808007D0_chstinger`.
    pub const BURST: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_808007FC_chstinger`.
    pub const SPARKS: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_80800844_chstinger`.
    pub const PUFF: ParticleScriptRef = ParticleScriptRef(2);
}

/// T4. The stinger's phase (the actor's kind state).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StingerPhase(pub u8);

impl StingerPhase {
    /// Flies and homes.
    pub const FLYING: StingerPhase = StingerPhase(2);
    /// Has hit: the effect played, the actor is removed on the next update.
    pub const IMPACT: StingerPhase = StingerPhase(3);
}

/// T5. The stinger's data block 0 (0x2C bytes): its homing, how long and how far it has flown, and
/// where it was.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StingerLife {
    /// +0x00: the homing; the searcher is the player who stung.
    pub homing: Homing,
    /// +0x14: the seconds flown (N4).
    pub age: f32,
    /// +0x18: where the stinger was at the end of the last update.
    pub last_position: Vec3,
    /// +0x24: the distance flown.
    pub distance: f32,
    /// +0x28: set on entering [`StingerPhase::FLYING`]: the next update does not move it
    /// \[O1: a `bool`; the writers store 0 or 1\].
    pub skip_move: bool,
}

/// What the stinger asks of the world besides the actors, the markers and the homing's services.
/// Each method is a service of another unit that the world answers with that unit's function; the
/// trait is narrow so that the adapters of the oracle implement only what the stinger asks.
pub trait StingerWorld: ActorWorld + ParticleWorld {
    /// `func_80100094(actor, 0)`: the actor's data block 0, read.
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn stinger_life(&mut self, actor: ActorIndex) -> StingerLife;

    /// The writes the original makes through the pointer `func_80100094` gave: the actor's data
    /// block 0, stored (no call of the original).
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn store_stinger_life(&mut self, actor: ActorIndex, life: &StingerLife);

    /// `func_80108474(0x16F, position, 0)` (`spawn::spawn_at_point`): spawns a stinger's actor
    /// at a point (truncated); `None` where the spawn fails.
    fn spawn_stinger_actor(&mut self, position: &Vec3) -> Option<ActorIndex>;

    /// `func_800EA068(0x20)`: whether the map is a split-screen map ([`MapOptions::SPLIT_SCREEN`](crate::world::manager::MapOptions::SPLIT_SCREEN)).
    fn split_screen(&mut self) -> bool;

    /// `func_800C6A7C`: a segment against the map; on a hit `to` is the hit point and `normal`
    /// the surface's normal.
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> bool;

    /// `func_80101FDC`: starts the phase of the actor's kind table (the kind state is the phase).
    fn start_phase(&mut self, actor: ActorIndex, phase: StingerPhase);

    /// `func_800CB840`: stores who asks the collision now.
    fn set_querier(&mut self, mode: i16, actor: ActorIndex);

    /// `func_800CB870`: nobody asks.
    fn clear_querier(&mut self);

    /// `func_80109BEC`: hits the markers within a radius of a point, with a contact kind, for an
    /// attacker.
    fn hit_markers_in_radius(
        &mut self,
        point: &Vec3,
        radius: f32,
        kind: i32,
        attacker: Option<MarkerId>,
    );

    /// `func_8010B990`: the steps of a move word on the actor. The original works on the actor's
    /// block in place: it reads the motion the caller has stored (so `motion` is stored before the
    /// call), and what it leaves in `motion` is stored again by the caller.
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;

    /// `func_8010AA78`: where the last wall test of a move step ended.
    fn last_step_end(&mut self) -> Vec3;

    /// `func_80103014`: puts the actor's marker where the actor is, with its rotation.
    fn sync_marker(&mut self, actor: ActorIndex);

    /// `func_800CD820`: the first marker on a sphere's sweep, for an asker.
    fn first_marker_on_sweep(
        &mut self,
        asker: MarkerId,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
    ) -> Option<MarkerId>;

    /// `_sumissilehome_entrypoint_5` ([`search_target`](crate::subsystems::combat::homing::search_target)):
    /// the homing's search for a target along the velocity, in a cone of `length` and `radius`.
    fn search_target(
        &mut self,
        actor: ActorIndex,
        homing: &mut Homing,
        velocity: &Vec3,
        length: f32,
        radius: f32,
    );

    /// `_sumissilehome_entrypoint_6` ([`steer`](crate::subsystems::combat::homing::steer)): turns
    /// the velocity towards the target.
    fn steer(&mut self, actor: ActorIndex, homing: &mut Homing, velocity: &mut Vec3);

    /// `func_800EA068(0x4000)`: whether the map lets players hit players
    /// ([`MapOptions::PLAYERS_HIT_PLAYERS`](crate::world::manager::MapOptions::PLAYERS_HIT_PLAYERS)).
    fn players_hit_players(&mut self) -> bool;

    /// `func_800F5A00`: where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;

    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `func_800F5898`: how many player slots there are.
    fn player_count(&mut self) -> i32;

    /// `func_800F6438`: whether the slot's player is in play.
    fn player_present(&mut self, player: PlayerSlot) -> bool;

    /// `func_800F7A7C`: shoots a player.
    fn shoot_player(
        &mut self,
        player: PlayerSlot,
        shooter: PlayerSlot,
        damage: i32,
        kind: i32,
        direction: &Vec3,
    );

    /// `func_800DC178`: a random float between the bounds.
    fn random_in(&mut self, low: f32, high: f32) -> f32;
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the stinger has a marker")
}

/// The actor's local block as the [`Motion`] the move steps take (eight big-endian floats).
fn motion_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Motion {
    let local = &world.actors().get(actor).local_raw();
    let float = |index: usize| {
        f32::from_be_bytes(
            local[4 * index..4 * index + 4]
                .try_into()
                .expect("four bytes"),
        )
    };
    Motion {
        anchor: Vec3::new(float(0), float(1), float(2)),
        speed: float(3),
        velocity: Vec3::new(float(4), float(5), float(6)),
        vertical: float(7),
    }
}

/// Stores a [`Motion`] back into the actor's local block.
fn store_motion<W: ActorWorld>(world: &mut W, actor: ActorIndex, motion: &Motion) {
    let floats = [
        motion.anchor.x,
        motion.anchor.y,
        motion.anchor.z,
        motion.speed,
        motion.velocity.x,
        motion.velocity.y,
        motion.velocity.z,
        motion.vertical,
    ];
    let local = &mut world.actors_mut().get_mut(actor).local_raw_mut();
    for (index, value) in floats.into_iter().enumerate() {
        local[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// The actor's velocity (+0x28).
fn velocity_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    motion_of(world, actor).velocity
}

/// F9. The impact's effect (`func_80800000_chstinger`): when the actor was drawn this frame, a
/// burst of sparks against the flight direction, a puff behind the stinger and a second emitter.
///
/// # Panics
///
/// As [`truncate_to_i32`] for the burst's velocity (the console stops there).
#[doc(alias = "func_80800000_chstinger")]
pub fn spawn_impact_effect<W: StingerWorld>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    let position = world.actors().get(actor).position;
    let velocity = velocity_of(world, actor);
    let emitter = world.slot_emitter(BURST_SLOT);
    let emitter = world.run_particle_script(
        emitter,
        Some(&position),
        Some(&position),
        1.0,
        scripts::BURST,
    );
    let speed = world.random_in(BURST_SPEED.0, BURST_SPEED.1);
    let mut direction = Vec3::ZERO;
    vec3::set_length_into(&mut direction, &velocity, speed);
    let burst = [
        truncate_to_i32(direction.x) as i16,
        truncate_to_i32(direction.y) as i16,
        truncate_to_i32(direction.z) as i16,
    ];
    world.configure_emitter(
        emitter,
        crate::actors::framework::world::EmitterSetting::VelocityBox(burst, burst),
    );
    world.spawn_particles(emitter, BURST_COUNT);
    vec3::set_length_into(&mut direction, &velocity, PUFF_BEHIND);
    let mut puff = Vec3::ZERO;
    vec3::add(&mut puff, &position, &direction);
    world.create_from_script(&puff, None, 1.0, 1, scripts::PUFF);
    vec3::add_assign(&mut puff, &direction);
    let emitter = world.slot_emitter(SPARK_SLOT);
    world.run_particle_script(emitter, Some(&puff), None, 1.0, scripts::SPARKS);
}

/// F9. Changes the phase (`func_8080015C_chstinger`): when it differs from the one in force, the
/// kind's table starts it, and then entering [`StingerPhase::FLYING`] skips the next move, and
/// entering [`StingerPhase::IMPACT`] hits the markers around, then plays the effect. Returns
/// whether it has set the stored block's skip flag: a caller that holds the block must take that
/// over before it stores the block again (the original writes the flag in place).
#[doc(alias = "func_8080015C_chstinger")]
pub fn set_stinger_phase<W: StingerWorld>(
    world: &mut W,
    actor: ActorIndex,
    new_phase: StingerPhase,
) -> bool {
    let mut life = world.stinger_life(actor);
    if u32::from(new_phase.0) == world.actors().get(actor).territory.kind_state() {
        return false;
    }
    world.start_phase(actor, new_phase);
    match StingerPhase(world.actors().get(actor).territory.kind_state() as u8) {
        StingerPhase::FLYING => {
            life.skip_move = true;
            world.store_stinger_life(actor, &life);
            return true;
        }
        StingerPhase::IMPACT => {
            let attacker = world.actors().get(actor).marker;
            let position = world.actors().get(actor).position;
            world.set_querier(QUERIER_MODE, actor);
            world.hit_markers_in_radius(&position, IMPACT_RADIUS, IMPACT_KIND, attacker);
            world.clear_querier();
            spawn_impact_effect(world, actor);
        }
        _ => {}
    }
    false
}

/// F9. Turns the stinger along its flight (`func_80800218_chstinger`): pitch against the climb,
/// yaw with the heading.
#[doc(alias = "func_80800218_chstinger")]
pub fn face_velocity<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let velocity = velocity_of(world, actor);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&velocity, &mut angles);
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    rotation.x = -angles.x;
    rotation.y = angles.y;
}

/// F11. The kind's removal hook (`func_8080025C_chstinger`): the original's function is empty and
/// the descriptor still names it (G3).
#[doc(alias = "func_8080025C_chstinger")]
pub fn stinger_on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// F10. The nearest other player in the cone ahead of the stinger, with the direction to them
/// (`func_80800264_chstinger`; O6: the original writes the direction through an out-parameter).
/// Players are measured from where the stinger was at the end of the last update.
#[doc(alias = "func_80800264_chstinger")]
pub fn find_target_player<W: StingerWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<(PlayerSlot, Vec3)> {
    let life = world.stinger_life(actor);
    let origin = life.last_position;
    let owner = life.homing.searcher;
    let position = world.actors().get(actor).position;
    let mut best: Option<(PlayerSlot, Vec3)> = None;
    let mut best_distance = 0.0f32;
    let mut direction = Vec3::ZERO;
    let mut index = 0;
    while index < world.player_count() {
        let player = PlayerSlot(index);
        index += 1;
        if world.player_present(player) && player != owner {
            let player_position = world.player_position(player);
            let distance = vec3::distance_squared(&player_position, &origin);
            if (best.is_none() || distance < best_distance)
                && segment_cylinder_intersection_shared_output(
                    &origin,
                    &position,
                    &player_position,
                    CONE_RADIUS,
                    CONE_HEIGHT,
                    &mut direction,
                )
            {
                best = Some((player, direction));
                best_distance = distance;
            }
        }
    }
    best
}

/// F10. The multiplayer hit (`func_808003B0_chstinger`): on maps where players hit players, shoots
/// the player in the cone. Whether one was hit.
#[doc(alias = "func_808003B0_chstinger")]
pub fn hit_players<W: StingerWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if !world.players_hit_players() {
        return false;
    }
    let Some((target, direction)) = find_target_player(world, actor) else {
        return false;
    };
    let shooter = world.stinger_life(actor).homing.searcher;
    world.shoot_player(target, shooter, PLAYER_DAMAGE, PLAYER_HIT_KIND, &direction);
    true
}

/// F10. The kind's update (`func_80800420_chstinger`). A flying stinger homes (but not on its
/// first frame), moves, spins and sweeps for markers; a wall, a marker or a long flight ends it
/// with an impact, so does a player in its cone. An impact is removed. Then the age, the distance
/// and the last position are brought up.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800420_chstinger")]
pub fn stinger_update<W: StingerWorld>(world: &mut W, actor: ActorIndex) {
    let mut life = world.stinger_life(actor);
    let age = life.age;
    let frame_time = world.frame_delta();
    match StingerPhase(world.actors().get(actor).territory.kind_state() as u8) {
        StingerPhase::FLYING => {
            let mut motion = motion_of(world, actor);
            let moved = if life.skip_move {
                life.skip_move = false;
                world.store_stinger_life(actor, &life);
                MoveResult::NONE
            } else {
                world.steer(actor, &mut life.homing, &mut motion.velocity);
                world.store_stinger_life(actor, &life);
                store_motion(world, actor, &motion);
                let moved = world.move_actor(actor, &mut motion, FLIGHT_STEPS);
                store_motion(world, actor, &motion);
                moved
            };
            if moved.0 == HIT_WALL {
                let end = world.last_step_end();
                world.actors_mut().get_mut(actor).position = end;
            }
            face_velocity(world, actor);
            let rotation = &mut world.actors_mut().get_mut(actor).rotation;
            rotation.z = normalize_degrees(rotation.z + frame_time * SPIN_RATE);
            world.sync_marker(actor);
            set_collidable(world, actor, true);
            world.set_querier(QUERIER_MODE, actor);
            let position = world.actors().get(actor).position;
            let marker = marker_of(world, actor);
            let hit_marker =
                world.first_marker_on_sweep(marker, &life.last_position, &position, SWEEP_RADIUS);
            world.clear_querier();
            set_collidable(world, actor, false);
            if moved.0 == HIT_WALL || hit_marker.is_some() || life.distance > FLIGHT_LIMIT {
                life.skip_move |= set_stinger_phase(world, actor, StingerPhase::IMPACT);
            }
            if hit_players(world, actor) {
                life.skip_move |= set_stinger_phase(world, actor, StingerPhase::IMPACT);
            }
        }
        StingerPhase::IMPACT => world.framework_mut().mark_for_deletion(actor),
        _ => {}
    }
    let position = world.actors().get(actor).position;
    life.age = age + frame_time;
    life.distance += vec3::distance(&position, &life.last_position);
    life.last_position = position;
    world.store_stinger_life(actor, &life);
}

/// F8. Spawns a stinger (`chstinger_entrypoint_0`): 30 ahead of the muzzle along the direction,
/// pulled back by 1 from a wall between `origin` and there; flying along `direction`, homing
/// for the player `slot` on the markers of any kind (or, on a split-screen map, on the players).
/// Returns the stinger's marker. The original's range is not read.
///
/// # Panics
///
/// "stinger: the spawn finds no actor" if the actor array is full (the original writes through a
/// NULL pointer; a glitch candidate, Q-4dT2-10), and as the spawn for a position that does not fit
/// an `i32`.
#[doc(alias = "chstinger_entrypoint_0")]
pub fn spawn_stinger<W: StingerWorld>(
    world: &mut W,
    muzzle: &Vec3,
    origin: &Vec3,
    direction: &Vec3,
    _range: f32,
    slot: PlayerSlot,
) -> MarkerId {
    let mut offset = Vec3::ZERO;
    vec3::set_length_into(&mut offset, direction, SPAWN_REACH);
    let mut position = *muzzle;
    vec3::add_assign(&mut position, &offset);
    let mut normal = Vec3::ZERO;
    if world.segment_hit(origin, &mut position, &mut normal, SPAWN_WALL_MASK) {
        let mut push = Vec3::ZERO;
        vec3::subtract(&mut push, origin, &position);
        vec3::set_length(&mut push, PULL_BACK);
        vec3::add_assign(&mut position, &push);
    }
    let actor = world
        .spawn_stinger_actor(&position)
        .expect("stinger: the spawn finds no actor");
    let mut life = world.stinger_life(actor);
    let mut motion = motion_of(world, actor);
    motion.vertical = 0.0;
    motion.velocity = *direction;
    store_motion(world, actor, &motion);
    face_velocity(world, actor);
    life.distance = 0.0;
    life.last_position = position;
    life.age = 0.0;
    set_collidable(world, actor, false);
    life.homing.reset();
    life.homing.set_searcher(slot);
    if world.split_screen() {
        life.homing.set_track_player(1);
    } else {
        life.homing.track_actors(-1);
    }
    world.search_target(
        actor,
        &mut life.homing,
        &motion.velocity,
        SEARCH_LENGTH,
        SEARCH_RADIUS,
    );
    world.store_stinger_life(actor, &life);
    let _ = set_stinger_phase(world, actor, StingerPhase::FLYING);
    marker_of(world, actor)
}

/// F11. The kind's message hook (`func_80800774_chstinger`): the activation makes the stinger
/// ignore hit source 16; the reply is 1 for it and 0 for any other message.
#[doc(alias = "func_80800774_chstinger")]
pub fn stinger_on_message<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == Message::ACTIVATED {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_ignored_hit_sources(IGNORED_SOURCE);
        1
    } else {
        0
    }
}

/// F11. The kind's descriptor (`D_80800870_chstinger`): the actor id, the marker kind, the size
/// of the data block and the hooks the code names; the rest is the content's.
#[doc(alias = "D_80800870_chstinger")]
pub fn stinger_info<W: StingerWorld>() -> ActorInfo<W> {
    ActorInfo {
        marker_kind: STINGER_MARKER_KIND,
        actor_id: STINGER_ACTOR,
        update: Some(stinger_update::<W>),
        on_remove: Some(stinger_on_remove::<W>),
        on_message: Some(stinger_on_message::<W>),
        local_data_sizes: [LIFE_SIZE, 0],
        ..ActorInfo::default()
    }
}

/// F11. The getter of the kind's descriptor (`chstinger_entrypoint_1`).
#[doc(alias = "chstinger_entrypoint_1")]
pub fn stinger_entry<W: StingerWorld>() -> ActorInfo<W> {
    stinger_info()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::world::Framework;
    use crate::world::manager::MapOptions;

    #[test]
    fn the_phases_are_two_and_three() {
        assert_eq!(StingerPhase::FLYING, StingerPhase(2));
        assert_eq!(StingerPhase::IMPACT, StingerPhase(3));
    }

    #[test]
    fn the_map_options_are_the_catalogue_s() {
        assert_eq!(MapOptions::SPLIT_SCREEN, MapOptions(0x20));
        assert_eq!(MapOptions::PLAYERS_HIT_PLAYERS, MapOptions(0x4000));
    }

    /// A world of one stinger that does what the real services do where the update can see it:
    /// the start of a phase writes the phase into the kind state, the move works on the stored
    /// motion, the sweep is asked while the marker is collidable. It records what the update asked.
    struct Sim {
        framework: Framework,
        actor: ActorIndex,
        life: StingerLife,
        stores: u32,
        /// What the steering writes into the velocity.
        steered: Vec3,
        /// What the move does: the result, the new motion, and the motion it found stored.
        move_result: u32,
        moved_to: Option<Motion>,
        found_motion: Option<Motion>,
        wall_end: Vec3,
        /// The sweep's answer and the marker's collidable bit when it was asked.
        sweep_hit: Option<MarkerId>,
        collidable_at_sweep: Option<bool>,
        /// The players (slot 0 is the owner) and the shots.
        players: Vec<Vec3>,
        players_hit: bool,
        shots: Vec<PlayerSlot>,
    }

    impl Sim {
        fn new() -> Self {
            let mut framework = Framework::default();
            framework.actors.init();
            let actor = framework.actors.push();
            let marker = framework.markers.alloc().expect("a free marker");
            let stinger = framework.actors.get_mut(actor);
            stinger.marker = Some(marker);
            stinger
                .territory
                .set_kind_state(u32::from(StingerPhase::FLYING.0));
            Sim {
                framework,
                actor,
                life: StingerLife::default(),
                stores: 0,
                // Along an axis: the facing needs no angle table.
                steered: Vec3::new(0.0, 0.0, 9.0),
                move_result: 0,
                moved_to: None,
                found_motion: None,
                wall_end: Vec3::ZERO,
                sweep_hit: None,
                collidable_at_sweep: None,
                players: Vec::new(),
                players_hit: false,
                shots: Vec::new(),
            }
        }

        fn phase(&self) -> u32 {
            self.framework.actors.get(self.actor).territory.kind_state()
        }
    }

    impl ActorWorld for Sim {
        fn kind_of(&mut self, _: ActorId) -> Option<crate::actors::framework::kind::KindRef> {
            unreachable!("the update asks no kind")
        }
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: crate::actors::framework::kind::KindRef) -> &ActorInfo<Self> {
            unreachable!("the update asks no kind")
        }
    }

    impl ParticleWorld for Sim {
        fn slot_emitter(&mut self, _: u32) -> bt_render::particles::manager::EmitterId {
            unreachable!("nothing is drawn")
        }
        fn set_emitter_asset(&mut self, _: bt_render::particles::manager::EmitterId, _: u16) {
            unreachable!("nothing is drawn")
        }
        fn run_particle_script(
            &mut self,
            _: bt_render::particles::manager::EmitterId,
            _: Option<&Vec3>,
            _: Option<&Vec3>,
            _: f32,
            _: ParticleScriptRef,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!("nothing is drawn")
        }
        fn update_weather(&mut self) {
            unreachable!("nothing is drawn")
        }
        fn update_shared_emitters(&mut self) {
            unreachable!("nothing is drawn")
        }
        fn update_emitters(&mut self) {
            unreachable!("nothing is drawn")
        }
        fn add_emitter(&mut self, _: i32) -> bt_render::particles::manager::EmitterId {
            unreachable!("nothing is drawn")
        }
        fn debris_emitter(&mut self, _: u8) -> bt_render::particles::manager::EmitterId {
            unreachable!("nothing is drawn")
        }
        fn create_from_script(
            &mut self,
            _: &Vec3,
            _: Option<&Vec3>,
            _: f32,
            _: i32,
            _: ParticleScriptRef,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!("nothing is drawn")
        }
        fn spawn_particles(&mut self, _: bt_render::particles::manager::EmitterId, _: i32) {
            unreachable!("nothing is drawn")
        }
        fn configure_emitter(
            &mut self,
            _: bt_render::particles::manager::EmitterId,
            _: crate::actors::framework::world::EmitterSetting,
        ) {
            unreachable!("nothing is drawn")
        }
        fn draw_emitters_second_pass(&mut self, _: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!("nothing is drawn")
        }
        fn draw_emitters_first_pass(&mut self, _: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!("nothing is drawn")
        }
        fn draw_weather(&mut self) {
            unreachable!("nothing is drawn")
        }
    }

    impl StingerWorld for Sim {
        fn stinger_life(&mut self, _: ActorIndex) -> StingerLife {
            self.life
        }
        fn store_stinger_life(&mut self, _: ActorIndex, life: &StingerLife) {
            self.life = *life;
            self.stores += 1;
        }
        fn spawn_stinger_actor(&mut self, _: &Vec3) -> Option<ActorIndex> {
            unreachable!("the update spawns nothing")
        }
        fn split_screen(&mut self) -> bool {
            unreachable!("the update asks no map option but the players'")
        }
        fn segment_hit(&mut self, _: &Vec3, _: &mut Vec3, _: &mut Vec3, _: SurfaceFlags) -> bool {
            unreachable!("the update casts no ray")
        }
        fn start_phase(&mut self, actor: ActorIndex, phase: StingerPhase) {
            self.actors_mut()
                .get_mut(actor)
                .territory
                .set_kind_state(u32::from(phase.0));
        }
        fn set_querier(&mut self, _: i16, _: ActorIndex) {}
        fn clear_querier(&mut self) {}
        fn hit_markers_in_radius(&mut self, _: &Vec3, _: f32, _: i32, _: Option<MarkerId>) {}
        fn move_actor(
            &mut self,
            actor: ActorIndex,
            motion: &mut Motion,
            _: MoveSteps,
        ) -> MoveResult {
            // The original's move works on the block in place: it finds what was stored.
            self.found_motion = Some(motion_of(self, actor));
            if let Some(moved) = self.moved_to {
                *motion = moved;
            }
            MoveResult(self.move_result)
        }
        fn last_step_end(&mut self) -> Vec3 {
            self.wall_end
        }
        fn sync_marker(&mut self, _: ActorIndex) {}
        fn first_marker_on_sweep(
            &mut self,
            _: MarkerId,
            _: &Vec3,
            _: &Vec3,
            _: f32,
        ) -> Option<MarkerId> {
            let actor = self.actor;
            self.collidable_at_sweep = Some(crate::actors::framework::markers::is_collidable(
                &self.framework,
                actor,
            ));
            self.sweep_hit
        }
        fn search_target(&mut self, _: ActorIndex, _: &mut Homing, _: &Vec3, _: f32, _: f32) {
            unreachable!("the update searches no target")
        }
        fn steer(&mut self, _: ActorIndex, _: &mut Homing, velocity: &mut Vec3) {
            *velocity = self.steered;
        }
        fn players_hit_players(&mut self) -> bool {
            self.players_hit
        }
        fn player_position(&mut self, player: PlayerSlot) -> Vec3 {
            self.players[player.0 as usize]
        }
        fn frame_delta(&mut self) -> f32 {
            0.5
        }
        fn player_count(&mut self) -> i32 {
            self.players.len() as i32
        }
        fn player_present(&mut self, _: PlayerSlot) -> bool {
            true
        }
        fn shoot_player(&mut self, player: PlayerSlot, _: PlayerSlot, _: i32, _: i32, _: &Vec3) {
            self.shots.push(player);
        }
        fn random_in(&mut self, _: f32, _: f32) -> f32 {
            unreachable!("nothing is drawn")
        }
    }

    /// A stinger that ran into a wall: the move reports it and the actor ends at the wall.
    fn at_a_wall() -> Sim {
        let mut sim = Sim::new();
        sim.move_result = HIT_WALL;
        sim.wall_end = Vec3::new(0.0, 60.0, 1000.0);
        sim
    }

    /// The owner and a second player standing in the stinger's way.
    fn with_a_player_in_the_way(sim: &mut Sim) {
        sim.players = vec![Vec3::new(500.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1000.0)];
        sim.players_hit = true;
    }

    #[test]
    fn a_wall_and_a_player_in_one_frame_start_the_impact_twice_and_keep_the_flag_clear() {
        let mut sim = at_a_wall();
        with_a_player_in_the_way(&mut sim);
        let actor = sim.actor;
        stinger_update(&mut sim, actor);
        assert_eq!(
            sim.shots,
            vec![PlayerSlot(1)],
            "the player in the cone is shot"
        );
        assert_eq!(sim.phase(), u32::from(StingerPhase::IMPACT.0));
        // The second ask finds the impact in force and changes nothing, so it must not report a
        // skip: the stored block's flag stays clear.
        assert!(!sim.life.skip_move);
    }

    #[test]
    fn entering_the_impact_leaves_the_skip_flag_clear() {
        let mut sim = at_a_wall();
        let actor = sim.actor;
        stinger_update(&mut sim, actor);
        assert_eq!(sim.phase(), u32::from(StingerPhase::IMPACT.0));
        assert!(!sim.life.skip_move);
    }

    #[test]
    fn the_phase_that_enters_flying_asks_for_a_skip() {
        let mut sim = Sim::new();
        sim.framework
            .actors
            .get_mut(sim.actor)
            .territory
            .set_kind_state(0);
        let actor = sim.actor;
        assert!(set_stinger_phase(&mut sim, actor, StingerPhase::FLYING));
        assert!(sim.life.skip_move);
    }

    #[test]
    fn the_motion_after_the_move_is_stored() {
        let mut sim = Sim::new();
        let moved = Motion {
            velocity: Vec3::new(0.0, 0.0, 3.0),
            vertical: 4.0,
            ..Motion::default()
        };
        sim.moved_to = Some(moved);
        let actor = sim.actor;
        stinger_update(&mut sim, actor);
        let stored = motion_of(&sim, actor);
        assert_eq!(stored.velocity, moved.velocity);
        assert_eq!(stored.vertical, moved.vertical);
    }

    #[test]
    fn the_move_finds_the_steered_velocity_stored_in_the_block() {
        // func_8010B990 works on the actor's block in place: the steering's velocity must be
        // stored before the call.
        let mut sim = Sim::new();
        let actor = sim.actor;
        stinger_update(&mut sim, actor);
        let found = sim.found_motion.expect("the move was asked");
        assert_eq!(found.velocity, sim.steered);
    }

    #[test]
    fn the_sweep_is_asked_while_the_marker_is_collidable_and_the_bit_ends_clear() {
        let mut sim = Sim::new();
        let actor = sim.actor;
        stinger_update(&mut sim, actor);
        assert_eq!(sim.collidable_at_sweep, Some(true));
        assert!(!crate::actors::framework::markers::is_collidable(
            &sim.framework,
            actor
        ));
    }
}
