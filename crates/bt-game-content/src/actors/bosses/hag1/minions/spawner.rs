//! The spawner of Hag 1's ground minions (`ch/digger/groundgen.c`, overlay `chdiggergroundgen`, 7
//! functions): once its minion is gone, it picks a landing in its territory, away from the line to
//! the player, and throws the next one there in an arc. It is not to be seen.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggergroundgen_entrypoint_0` | [`info`] |
//! | `func_8080000C_chdiggergroundgen` | [`first_update`] |
//! | `func_80800034_chdiggergroundgen` | [`update`] |
//! | `func_808000AC_chdiggergroundgen` | [`on_message`] |
//! | `func_80800118_chdiggergroundgen` | [`choose_landing`] |
//! | `func_808002C4_chdiggergroundgen` | [`spawn_minion`] |
//! | `func_8080035C_chdiggergroundgen` | [`carry_minion`] |
//!
//! - **The minion comes after the actor loop**: the spawner defers a message to itself and spawns
//!   the minion when it arrives.
//! - The descriptor's standard slots (the path follower, the spawn) are not named here.

use super::set_landed;
use crate::actor_ids::GROUND_MINION;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::{angle_difference_magnitude, yaw_between_points};
use bt_core::math::color::Rgba8;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_radians;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::link::TrackedActor;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::effects::{DebrisBurst, DebrisKind};
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use std::f32::consts::PI;

/// The overlay `chdiggergroundgen`'s place in the overlay table.
pub const OVERLAY: u16 = 220;
/// The spawner's descriptor (`D_80800500_chdiggergroundgen`).
pub const MINION_SPAWNER_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0500);
/// The spawner's actor id.
pub const MINION_SPAWNER: ActorId = ActorId(0x132);

/// The spawner's states.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Waiting until its minion is gone.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// A minion is on its way.
    pub const THROW: AnimationIndex = AnimationIndex(2);
}

/// The least angle between the ways to the landing and to the player, and the distances of a landing.
const LEAST_ANGLE: f32 = 30.0;
const LANDING_DISTANCE: [f32; 2] = [300.0, 500.0];
/// How far above and below the spawner's height the floor of the landing is looked for.
const FLOOR_REACH: f32 = 200.0;
/// The seconds of a throw and the height of its arc.
const THROW_SECONDS: f32 = 0.85;
const THROW_HEIGHT: f32 = 250.0;
/// The sizes a minion may have.
const MINION_SCALE: [f32; 2] = [0.8, 1.2];
/// The cylinder a flying minion pushes the player out of: its top, and its radius at scale 1.
const PUSH_TOP: f32 = 90.0;
const PUSH_RADIUS: f32 = 100.0;
/// The dust of the landing: its lifetime, its size and how much that grows.
const DUST_LIFETIME: f32 = 0.8;
const DUST_SIZE: i32 = 100;
const DUST_GROWTH: i32 = 150;
/// The sound of the landing, its volume, and where it begins to fade and is gone.
const LANDING_SOUND: i32 = 0x419;
const LANDING_VOLUME: i32 = 28000;
const LANDING_SOUND_RANGE: [f32; 2] = [1250.0, 2500.0];

/// The spawner's data block 0 (0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MinionSpawner {
    /// +0x00: the minion it threw last.
    pub minion: TrackedActor,
    /// +0x08: where the minion lands.
    pub landing: Vec3,
}

impl KindState for MinionSpawner {}

/// The spawner's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MinionSpawnerData {
    /// `D_80800548_chdiggergroundgen`: the throw.
    pub throw_sound: SoundDesc,
    /// `D_80800554_chdiggergroundgen`: the colour of the dust of the landing.
    pub landing_dust: Rgba8,
}

/// What the spawner reaches of the rest of the game.
pub trait MinionSpawnerServices: ActorWorld + ContentWorld {
    /// `func_800DC0C0`: a random number from 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;

    /// `func_800DC178`: a random number of a range (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `func_800D9078`: counts a timer down by the frame's time; whether it reaches 0
    /// (`FrameTime::step_timer`; bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// `func_800CC338`: the volume of a territory group that holds a point, trying one first; -1
    /// for none (`SpatialWorld::territory_volume_at`).
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;

    /// `func_800BEF00`: the first triangle of the map between two points; `to` becomes the hit
    /// point (`map_query::map_segment_hit`; bound `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// `func_80108B04`: sends the actor a message after the actor loop (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`;
    /// bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor at a point
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundDesc);

    /// `func_8008FB10`: pushes the main player out of a cylinder; whether it pushed
    /// (`main_player_push_out_of_cylinder`; bound `PartyWorld + PlayerWorld`).
    fn main_player_push_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;

    /// `func_800B4470`: a burst of debris (`effects::spawn_debris`; bound `ParticleWorld +
    /// EffectTablesQuery`).
    fn spawn_debris(&mut self, burst: DebrisBurst<'_>);

    /// `func_800C4104`: plays a sound at a point, muffled under water
    /// (`SoundWorld::play_positional_sound_muffled_underwater`).
    fn play_positional_sound_muffled_underwater(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );
}

/// What the spawner's functions need of the world.
pub trait MinionSpawnerWorld: MinionSpawnerServices {}

impl<W: MinionSpawnerServices> MinionSpawnerWorld for W {}

fn spawner_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut MinionSpawner {
    block_mut::<W, MinionSpawner>(world, actor, 0)
}

/// The minion of the spawner, while there is one; the link to one that is gone is cleared.
fn minion_of<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<ActorIndex> {
    let mut link = spawner_mut(world, actor).minion;
    let minion = link.actor(world.framework());
    spawner_mut(world, actor).minion = link;
    minion
}

fn spawner_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(MinionSpawner::default());
    block
}

/// The kind of the module.
pub fn minion_spawner_kinds<W: MinionSpawnerWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: MINION_SPAWNER_DATA,
        info: info::<W>,
    };
    vec![(MINION_SPAWNER, entry)]
}

/// The spawner's descriptor: it draws nothing and nothing hits it.
#[doc(alias = "chdiggergroundgen_entrypoint_0")]
pub fn info<W: MinionSpawnerWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw_nothing::<W>),
        data_blocks: [Some(spawner_block), None],
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The first update: no minion yet.
#[doc(alias = "func_8080000C_chdiggergroundgen")]
pub fn first_update<W: MinionSpawnerWorld>(world: &mut W, actor: ActorIndex) {
    spawner_mut(world, actor).minion.clear();
}

/// A frame: picks a landing once the minion is gone, or carries the thrown one on.
#[doc(alias = "func_80800034_chdiggergroundgen")]
pub fn update<W: MinionSpawnerWorld>(world: &mut W, actor: ActorIndex) {
    let kind_state = world.actors().get(actor).territory.kind_state();
    match AnimationIndex(kind_state) {
        state::WAIT if minion_of(world, actor).is_none() => choose_landing(world, actor),
        state::THROW => carry_minion(world, actor),
        _ => {}
    }
}

/// The message hook: the deferred message spawns the minion, and once the spawner becomes active
/// its link finds the minion again. 1 for these two, 0 for another.
#[doc(alias = "func_808000AC_chdiggergroundgen")]
pub fn on_message<W: MinionSpawnerWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => spawn_minion(world, actor),
        Message::ACTIVATED => {
            let mut link = spawner_mut(world, actor).minion;
            link.rebind(world.framework());
            spawner_mut(world, actor).minion = link;
        }
        _ => return 0,
    }
    1
}

/// Picks a point of the territory around the spawner that is off the way to the player, puts the
/// landing on the floor there, and has the minion spawned after the actor loop.
///
/// It draws until a point fits, as the original does: a territory without such a point stops the
/// game.
#[doc(alias = "func_80800118_chdiggergroundgen")]
pub fn choose_landing<W: MinionSpawnerWorld>(world: &mut W, actor: ActorIndex) {
    let to_player = yaw_to_player(world.framework(), actor);
    let mut landing = loop {
        let yaw = world.next_unit() * 360.0;
        if angle_difference_magnitude(yaw, to_player) < LEAST_ANGLE {
            continue;
        }
        let distance = world.next_float_in(LANDING_DISTANCE[0], LANDING_DISTANCE[1]);
        let body = world.actors().get(actor);
        let (mut point, group) = (body.position, body.territory.territory_group());
        add_assign_xz_direction(&mut point, yaw, distance);
        if world.territory_volume_at(&point, group, 0) != -1 {
            break point;
        }
    };
    let (mut above, mut floor) = (landing, landing);
    above.y += FLOOR_REACH;
    floor.y -= FLOOR_REACH;
    let skip = SurfaceFlags(world.actors().get(actor).collision_filter);
    world.map_segment_hit(&above, &mut floor, &mut Vec3::default(), skip);
    landing.y = floor.y;
    spawner_mut(world, actor).landing = landing;
    world.defer_message(actor, 0);
    world.start_animation(actor, state::THROW);
    world.actors_mut().get_mut(actor).timer = THROW_SECONDS;
}

/// Spawns the minion, in one of the sizes and facing its landing.
///
/// # Panics
///
/// If the minion cannot be spawned (the console writes through the null pointer).
#[doc(alias = "func_808002C4_chdiggergroundgen")]
pub fn spawn_minion<W: MinionSpawnerWorld>(world: &mut W, actor: ActorIndex) {
    let minion = spawn_at_actor(world, GROUND_MINION, actor).expect("the minion spawns");
    let scale = world.next_float_in(MINION_SCALE[0], MINION_SCALE[1]);
    let position = world.actors().get(actor).position;
    let mut spawner = *spawner_mut(world, actor);
    let body = world.actors_mut().get_mut(minion);
    body.set_scale(scale);
    body.rotation.y = yaw_between_points(&position, &spawner.landing);
    let marker = body.marker;
    spawner.minion.track(world.framework(), marker);
    *spawner_mut(world, actor) = spawner;
    let sound = world.content().bosses.hag1_minions.spawner.throw_sound;
    world.play_one_shot(actor, &position, sound);
}

/// Carries the minion on along its arc; at the end it lands with dust and a thud and is let go.
///
/// # Panics
///
/// If the minion is gone (the console writes through the null pointer).
#[doc(alias = "func_8080035C_chdiggergroundgen")]
pub fn carry_minion<W: MinionSpawnerWorld>(world: &mut W, actor: ActorIndex) {
    let minion = minion_of(world, actor).expect("the thrown minion is there");
    let mut timer = world.actors().get(actor).timer;
    let landed = world.step_timer(&mut timer);
    let landing = spawner_mut(world, actor).landing;
    let body = world.actors_mut().get_mut(actor);
    body.timer = timer;
    let start = body.position;

    let way = remap_clamped(timer, 0.0, THROW_SECONDS, 1.0, 0.0);
    let body = world.actors_mut().get_mut(minion);
    lerp(&mut body.position, &start, &landing, way);
    body.position.y += sin_radians(way * PI) * THROW_HEIGHT;
    let (position, scale) = (body.position, body.scale);
    let to_start = start.y - position.y;
    world.main_player_push_out_of_cylinder(&position, PUSH_TOP, to_start, scale * PUSH_RADIUS);
    if !landed {
        return;
    }
    let dust = world.content().bosses.hag1_minions.spawner.landing_dust;
    world.spawn_debris(DebrisBurst {
        position: &position,
        direction: None,
        color: Some(&dust),
        without_flag_10: 1,
        lifetime: DUST_LIFETIME,
        lift: 0.0,
        size: DUST_SIZE,
        growth: DUST_GROWTH,
        kind: DebrisKind::FIRST,
    });
    let [near, far] = LANDING_SOUND_RANGE;
    world.play_positional_sound_muffled_underwater(
        LANDING_SOUND,
        1.0,
        LANDING_VOLUME,
        &position,
        near,
        far,
    );
    set_landed(world.actors_mut().get_mut(minion), true);
    world.start_animation(actor, state::WAIT);
}
