//! The blocked wall at Jolly's in Jolly Roger's Lagoon and the rubble in front of it
//! (`overlays/ch/LagoonInnBlockedWall.c`, overlay `chLagoonInnBlockedWall`, 7 functions).
//!
//! The rubble is shot and breaks; its last act is to tell the wall ([`Message::TARGET_DETONATE`]),
//! which locks the main player's controls, blows up and starts a countdown. Outside the inn the
//! countdown ends with the wall's flag set; inside the inn ([`INN_MAP`]) the wall is loaded
//! already broken, plays a short scene and warps the player to the lagoon.
//!
//! | Original | Rust |
//! |---|---|
//! | `chLagoonInnBlockedWall_entrypoint_0` | [`info`] |
//! | `chLagoonInnBlockedWall_entrypoint_1` | [`rubble_info`] |
//! | `func_80800000_chLagoonInnBlockedWall` | [`update`] |
//! | `func_808000C0_chLagoonInnBlockedWall` | [`first_update`] |
//! | `func_808000E0_chLagoonInnBlockedWall` | [`on_message`] |
//! | `func_8080025C_chLagoonInnBlockedWall` | [`rubble_broken`] |
//! | `func_80800398_chLagoonInnBlockedWall` | [`rubble_on_message`] |
//!
//! - **\[D\] The services are one narrow trait.** [`LagoonInnBlockedWallServices`] adds, to the
//!   breakables' [`BreakServices`], the callees whose port items are bound by more than the
//!   framework.
//! - **\[D\] The rubble's debris column is a code literal** ([`rubble_column`]).

use super::breakables::{BreakServices, explode_ahead};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::KindDataRef;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::markers::set_prop_flag;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::ControlLock;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::DebrisColumn;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::particles::manager::EmitterId;

/// The overlay `chLagoonInnBlockedWall`'s place in the overlay table.
pub const OVERLAY: u16 = 513;
/// The descriptor of the wall (`D_80800480_chLagoonInnBlockedWall`).
pub const WALL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0480);
/// The descriptor of the rubble (`D_80800570_chLagoonInnBlockedWall`).
pub const RUBBLE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0570);
/// The wall's and the rubble's actor ids.
pub const WALL: ActorId = ActorId(0x488);
pub const RUBBLE: ActorId = ActorId(0x491);

/// The flag set when the wall is gone.
pub const WALL_GONE: GameFlag = GameFlag(0x3A9);
/// The map of the inn.
pub const INN_MAP: MapId = MapId(0xED);
/// The cutscene that has the wall already broken, and the one the scene ends with (a map and
/// a number).
const WALL_CUTSCENE: i32 = 0x32;
const END_CUTSCENE_MAP: MapId = MapId(0x1A7);
const END_CUTSCENE: i32 = 0x32;

/// The wall's states: counting down to the blast, and counting down to the warp.
const BLAST_COUNTDOWN: u32 = 3;
const WARP_COUNTDOWN: u32 = 2;
/// The seconds before the blast, and before the warp.
const BLAST_SECONDS: f32 = 0.4;
const WARP_SECONDS: f32 = 0.8;
/// The camera node and the pod's options of the scene that shows the wall break.
const SCENE_NODE: i32 = 0x1C;
const SCENE_OPTIONS: PodFlags = PodFlags(0x910);
/// The options of the wall's explosion.
const EXPLOSION: ExploderOptions = ExploderOptions(3);
/// How far in front of the wall (along its yaw) the explosion is: behind it when it blows up
/// at the end of the countdown, in front of it when the rubble tells it.
const BLAST_DISTANCE: f32 = -100.0;
const DETONATE_DISTANCE: f32 = 100.0;
/// The control lock the detonation holds the player with.
const DETONATE_LOCK: ControlLock = ControlLock(2);

/// The height above the rubble at which its dust and chunks burst, and the scale they get.
const BURST_RISE: f32 = 80.0;
const BURST_SCALE: f32 = 1.2;
/// The numbers of particles of the rubble's three bursts.
const DUST_COUNT: i32 = 8;
const CHUNK_COUNT: i32 = 0x10;
const SPARK_COUNT: i32 = 0xF;

/// The wall's and the rubble's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockedWallData {
    /// `D_80800400_chLagoonInnBlockedWall`: the particles of the wall's explosion.
    pub wall_particles: ParticleScriptRef,
    /// `D_8080046C_chLagoonInnBlockedWall`: the sound of the wall's explosion.
    pub wall_sound: SoundScriptRef,
    /// `D_80800528_chLagoonInnBlockedWall`: the rubble's dust.
    pub rubble_dust: ParticleScriptRef,
    /// `D_808004C8_chLagoonInnBlockedWall`: the rubble's chunks.
    pub rubble_chunks: ParticleScriptRef,
    /// `D_8080054C_chLagoonInnBlockedWall`: the rubble's sparks.
    pub rubble_sparks: ParticleScriptRef,
    /// `D_80800514_chLagoonInnBlockedWall`: the sound of the rubble's break.
    pub rubble_sound: SoundScriptRef,
}

/// What the wall and the rubble reach of the rest of the game besides the breakables' services:
/// one method per callee that leaves the content, with the original's name and the port item in
/// its documentation.
pub trait LagoonInnBlockedWallServices: BreakServices {
    /// Starts the animation of a state (`func_80101FDC`; `playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Counts a timer down by the frame's time; true when it runs out (`func_800D9078`;
    /// `FrameTime::step_timer`, behind `EngineWorld::frame_time`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// Pushes a control lock on a player, or lets the top one go for none (`func_800F82D4`;
    /// `Player::set_control_lock`, `PlayerWorld`).
    fn set_control_lock(
        &mut self,
        player: bt_game_core::actors::player::PlayerSlot,
        lock: ControlLock,
    );

    /// Starts a cutscene (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`,
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);

    /// Whether the cutscene of an id runs (`_glcutDll_entrypoint_19`;
    /// `cutscene::director::cutscene_runs`, `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

    /// A column of debris at the actor's position (`func_80109704`;
    /// `effects::spawn_debris_column_at`, `EngineWorld + ParticleWorld + EffectTablesQuery +
    /// ActorPositionQuery`).
    fn spawn_debris_column_at(&mut self, actor: ActorIndex, column: DebrisColumn);
}

/// The kinds of the unit with the actor id each is registered under: the wall and the rubble.
pub fn lagoon_inn_blocked_wall_kinds<W: LagoonInnBlockedWallServices>()
-> Vec<(ActorId, KindEntry<W>)> {
    vec![(WALL, entry()), (RUBBLE, rubble_entry())]
}

/// The wall's entry for the registry.
pub fn entry<W: LagoonInnBlockedWallServices>() -> KindEntry<W> {
    KindEntry {
        data: WALL_DATA,
        info: info::<W>,
    }
}

/// The rubble's entry for the registry.
pub fn rubble_entry<W: LagoonInnBlockedWallServices>() -> KindEntry<W> {
    KindEntry {
        data: RUBBLE_DATA,
        info: rubble_info::<W>,
    }
}

/// The wall's descriptor: the hooks of this module.
#[doc(alias = "chLagoonInnBlockedWall_entrypoint_0")]
pub fn info<W: LagoonInnBlockedWallServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The rubble's descriptor: its message hook.
#[doc(alias = "chLagoonInnBlockedWall_entrypoint_1")]
pub fn rubble_info<W: LagoonInnBlockedWallServices>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(rubble_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The wall's state number.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// Steps the actor's timer by the frame's time; whether it ran out.
fn step_timer_of<W: LagoonInnBlockedWallServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let ran_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    ran_out
}

/// The countdowns: the first ends with the blast and the wall's flag, the second (inside the
/// inn) lets the player go, starts the cutscene that warps to the lagoon and removes the wall.
#[doc(alias = "func_80800000_chLagoonInnBlockedWall")]
pub fn update<W: LagoonInnBlockedWallServices>(world: &mut W, wall: ActorIndex) {
    match kind_state(world, wall) {
        BLAST_COUNTDOWN => {
            if step_timer_of(world, wall) {
                explode_ahead(world, wall, BLAST_DISTANCE, None, EXPLOSION);
                world.set_progress_flag(WALL_GONE);
            }
        }
        WARP_COUNTDOWN if step_timer_of(world, wall) => {
            let player = world.main_player();
            world.set_control_lock(player, ControlLock::NONE);
            world.start_cutscene(END_CUTSCENE_MAP, END_CUTSCENE);
            world.mark_for_deletion(wall);
        }
        _ => {}
    }
}

/// The wall is solid.
#[doc(alias = "func_808000C0_chLagoonInnBlockedWall")]
pub fn first_update<W: LagoonInnBlockedWallServices>(world: &mut W, wall: ActorIndex) {
    set_prop_flag(world, wall);
}

/// The wall's messages: the map's loading starts the scene when its cutscene runs, the rubble's
/// word blows the wall up, and the explosion's answer starts the countdown to the warp inside
/// the inn (elsewhere it removes the wall).
#[doc(alias = "func_808000E0_chLagoonInnBlockedWall")]
pub fn on_message<W: LagoonInnBlockedWallServices>(
    world: &mut W,
    wall: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::MAP_LOADED => {
            if !world.cutscene_runs(WALL_CUTSCENE) {
                return 0;
            }
            {
                let this = world.actors_mut().get_mut(wall);
                this.timer = BLAST_SECONDS;
                this.set_active(true);
            }
            world.start_animation(wall, AnimationIndex(BLAST_COUNTDOWN));
            let marker = world.actors().get(wall).marker;
            world.enter_pod_with_node_camera(marker, None, SCENE_NODE, SCENE_OPTIONS);
            1
        }
        Message::TARGET_DETONATE => {
            set_collidable(world, wall, false);
            explode_ahead(world, wall, DETONATE_DISTANCE, None, EXPLOSION);
            let player = world.main_player();
            let position = world.actors().get(wall).position;
            world.set_control_lock_at(player, DETONATE_LOCK, Some(&position));
            1
        }
        Message::EXPLODED => {
            if world.current_map() == INN_MAP {
                world.start_animation(wall, AnimationIndex(WARP_COUNTDOWN));
                let this = world.actors_mut().get_mut(wall);
                this.set_active(true);
                this.timer = WARP_SECONDS;
            } else {
                world.mark_for_deletion(wall);
            }
            let (position, scale) = {
                let this = world.actors().get(wall);
                (this.position, this.scale)
            };
            let data = world
                .content()
                .interactables
                .lagoon_inn_blocked_wall
                .clone();
            world.run_particle_script(
                EmitterId::default(),
                Some(&position),
                Some(&position),
                scale,
                data.wall_particles,
            );
            world.play_sound_script(&position, data.wall_sound);
            1
        }
        _ => 0,
    }
}

/// The debris the rubble's break throws up.
pub fn rubble_column() -> DebrisColumn {
    DebrisColumn {
        count: 8,
        height_min: -0x28,
        height_max: 0xC8,
        lifetime: 1.85,
        size: 0xB4,
        growth_min: 0x3C,
        growth_max: 0x50,
    }
}

/// The rubble breaks: dust, chunks and sparks, a column of debris and a sound, then it is gone
/// and the wall is told.
#[doc(alias = "func_8080025C_chLagoonInnBlockedWall")]
pub fn rubble_broken<W: LagoonInnBlockedWallServices>(world: &mut W, rubble: ActorIndex) {
    let (mut point, scale) = {
        let this = world.actors().get(rubble);
        (this.position, this.scale)
    };
    point.y += BURST_RISE;
    let data = world
        .content()
        .interactables
        .lagoon_inn_blocked_wall
        .clone();
    let burst_scale = scale * BURST_SCALE;
    world.create_from_script(&point, None, burst_scale, DUST_COUNT, data.rubble_dust);
    world.create_from_script(&point, None, burst_scale, CHUNK_COUNT, data.rubble_chunks);
    let same: Vec3 = point;
    world.create_from_script(&point, Some(&same), scale, SPARK_COUNT, data.rubble_sparks);
    world.spawn_debris_column_at(rubble, rubble_column());
    world.play_one_shot(rubble, &point, data.rubble_sound);
    world.mark_for_deletion(rubble);
    send_to_actor_id(world, i32::from(WALL.0), Message::TARGET_DETONATE, 0);
}

/// A shot breaks the rubble.
#[doc(alias = "func_80800398_chLagoonInnBlockedWall")]
pub fn rubble_on_message<W: LagoonInnBlockedWallServices>(
    world: &mut W,
    rubble: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    rubble_broken(world, rubble);
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The descriptors are the overlay's data at the original's addresses; the countdown numbers are the original's.
    #[test]
    fn the_descriptors_and_the_numbers_are_the_originals() {
        assert_eq!(OVERLAY, 513);
        assert_eq!(WALL_DATA, kind_data(513, 0x8080_0480));
        assert_eq!(RUBBLE_DATA, kind_data(513, 0x8080_0570));
        assert_eq!((BLAST_COUNTDOWN, WARP_COUNTDOWN), (3, 2));
        assert_eq!((BLAST_SECONDS, WARP_SECONDS), (0.4, 0.8));
    }
}
