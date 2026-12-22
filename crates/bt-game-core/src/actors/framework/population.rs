//! The map's population: the hooks of a map's start, frame end and end
//! (`core2/1E7F4D0.c`, `ch/bad/dieDll.c`): wave 4a, group 2
//! (`spawn_respawn.md`, §6.1). **Step K0-D declares [`Population`]**, a
//! field of `Framework`; **step K0-g2 ports** `func_800A5CFC`
//! ([`manager::update`]); **the rest (step spawn_b)
//! ports** the other lifecycle functions: `func_800A5BE0` with
//! `chbaddieDll_entrypoint_0` ([`init_population`]), `func_800A5C28`
//! ([`start_map`]) with `chbaddieDll_entrypoint_1` ([`start_population`]),
//! `func_800A5C94` ([`spawn_after_load`]), `func_800A5CC4`
//! ([`end_map`]) with `chbaddieDll_entrypoint_2` ([`free_population`]),
//! `func_800A5CF0` ([`Population::set_spawn_after_load`]) and
//! `func_800A5D1C` ([`end_frame`]). The queue of deferred calls (its block's
//! allocation `func_800A5C04`, the flush `chbaddieDll_entrypoint_3`) is
//! [`deferred`](super::deferred).
//!
//! **Step spawn_b-b compares the lifecycle functions** with the original
//! (`spawn_respawn_lifecycle.toml` and `spawn_respawn_lifecycle_end.toml`),
//! the actor manager's functions they call running for real on both sides,
//! and gives them unit tests for the order of their calls and their guards (the
//! queue's count, the population's suppression, the spawn flag).
//!
//! - **\[E\]** `func_800A5CFC` only calls the manager's update
//!   (`func_800FF62C`). The plan merges it (F54): the alias sits on
//!   [`manager::update`].
//! - **\[E\]** `func_800A5D60` (the address of the queue's state block) is
//!   `DeferredWorld::deferred_mut`; the state block's three words
//!   (`D_80127110` the block, `D_80127114` the count, `D_80127115` the spawn
//!   flag) are the queue and [`Population`]. The overlay's functions
//!   `chbaddieDll_entrypoint_0` to `_3` receive the address of the block as
//!   their state; here they act on the queue and the population of the world.
//! - **\[E\]** `func_800A5D6C` (the defragmentation of the queue's block) is
//!   not ported (PORTING_GUIDE §6.6, D-20): no other function reads the
//!   block's address, and the game's heap is Rust ownership. `\[A\]` the
//!   original's `defrag` only moves the block.
//! - **\[E\]** `func_800A5C28` and `func_800A5D1C` return an `int` without a
//!   `return`; no caller reads it.
//! - **\[D\]** `chbaddieDll_entrypoint_2` frees the block with `heap_free`
//!   and clears the pointer; the port drops the box (`calls` is `None`), and
//!   the count is 0 as the original sets it. `heap_free` of a block that is
//!   not there (the original's pointer is NULL) is not modelled: `\[A\]` the
//!   block is there when the map ends, as the set-up
//!   ([`DeferredCalls::allocate`](super::deferred::DeferredCalls::allocate))
//!   makes it at start-up.
//! - **\[D\]** The population's flag `D_80127115` is stored as the argument's
//!   low byte and tested for zero (O1, X6).

use super::auto_spawn::spawn_system_actors;
use super::deferred::flush_deferred;
use super::manager::{self, remove_marked, settle_actors};
use super::player_sense::refresh_player_sense;
use super::resources::ResourceWorld;
use super::spawn::delete_flagged_kinds;
use super::world::{
    AnimationWorld, CollectiblesWorld, CutsceneWorld, DeferredWorld, EngineWorld, HoneyDropsWorld,
    ManagerWorld, MeshFxWorld, MinigameWorld, PathWorld, PlayerWorld, ProgressWorld, SceneWorld,
    SoundWorld, SpatialWorld, UiWorld,
};
use crate::actors::player::abilities::AbilitiesWorld;
use crate::session::SessionWorld;
use bt_render::model::actor_lighting::ActorLightingEnvironment;

/// The flags of `core2/1E7F4D0.c` that are not the queue's
/// (`Framework::population`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Population {
    /// Whether the actors spawn after the map is loaded (`D_80127115`),
    /// stored as it comes (O1); starts 0, the set-up sets 1.
    pub spawn_after_load: u8,
}

impl Population {
    /// Sets whether the actors spawn after the map is loaded
    /// (`func_800A5CF0`): the argument's low byte is stored.
    #[doc(alias = "func_800A5CF0")]
    pub fn set_spawn_after_load(&mut self, value: i32) {
        self.spawn_after_load = value as u8;
    }

    /// Whether the actors spawn after the map is loaded: the stored byte is
    /// not 0.
    pub fn spawns_after_load(&self) -> bool {
        self.spawn_after_load != 0
    }
}

/// The boot's set-up of the population (`func_800A5BE0`, which calls
/// `chbaddieDll_entrypoint_0` with the state block): the queue's count is 0
/// and the actors spawn after the map is loaded. The queue's block is made by
/// [`DeferredCalls::allocate`](super::deferred::DeferredCalls::allocate).
#[doc(alias = "func_800A5BE0")]
#[doc(alias = "chbaddieDll_entrypoint_0")]
pub fn init_population<W: DeferredWorld>(world: &mut W) {
    world.deferred_mut().count = 0;
    world.framework_mut().population.set_spawn_after_load(1);
}

/// The map's start in the population (`chbaddieDll_entrypoint_1`): the
/// queue's count is 0, the zone bounds and the cubes' zones are made, the
/// actor system is set up ([`manager::init`]) and, unless the session
/// suppresses the population, the actors the map's nodes place and the
/// system actors spawn ([`spawn_system_actors`]).
#[doc(alias = "chbaddieDll_entrypoint_1")]
pub fn start_population<W>(world: &mut W)
where
    W: DeferredWorld
        + SpatialWorld
        + SessionWorld
        + AnimationWorld
        + PathWorld
        + MeshFxWorld
        + CutsceneWorld
        + ProgressWorld
        + UiWorld
        + ManagerWorld
        + CollectiblesWorld
        + MinigameWorld
        + SceneWorld
        + EngineWorld,
{
    world.deferred_mut().count = 0;
    world.init_zone_bounds();
    world.register_cube_zones();
    manager::init(world);
    if !world.population_suppressed() {
        world.spawn_placed_actors();
        spawn_system_actors(world);
    }
}

/// The map's start (`func_800A5C28`): the map's collectibles, the population
/// ([`start_population`]), the taxi pack, the state the map stored for itself,
/// the despawn of the kinds whose flag is set ([`delete_flagged_kinds`]), the
/// removal of the actors marked for deletion ([`remove_marked`]) and, unless
/// the session suppresses the population, the end of the cubes' set-up.
#[doc(alias = "func_800A5C28")]
pub fn start_map<W>(world: &mut W)
where
    W: DeferredWorld
        + SpatialWorld
        + SoundWorld
        + SessionWorld
        + AnimationWorld
        + PathWorld
        + MeshFxWorld
        + CutsceneWorld
        + ProgressWorld
        + UiWorld
        + ManagerWorld
        + CollectiblesWorld
        + MinigameWorld
        + SceneWorld
        + EngineWorld
        + PlayerWorld
        + AbilitiesWorld
        + ResourceWorld,
{
    world.register_map_collectibles();
    start_population(world);
    world.init_taxi_pack();
    let map = world.current_map();
    world.restore_map_state(map);
    delete_flagged_kinds(world);
    remove_marked(world);
    if !world.population_suppressed() {
        world.finish_cube_setup();
    }
}

/// After a map is loaded (`func_800A5C94`): when the flag is set, the actors
/// settle ([`settle_actors`]: `func_801002C0`).
#[doc(alias = "func_800A5C94")]
pub fn spawn_after_load<W>(world: &mut W)
where
    W: ResourceWorld + PathWorld + SpatialWorld + SoundWorld + PlayerWorld + CutsceneWorld,
{
    if world.framework().population.spawns_after_load() {
        settle_actors(world);
    }
}

/// The map's end (`func_800A5CC4`): the taxi pack is freed, then the
/// population ([`free_population`]).
#[doc(alias = "func_800A5CC4")]
pub fn end_map<W>(world: &mut W)
where
    W: DeferredWorld
        + ResourceWorld
        + SpatialWorld
        + SoundWorld
        + PathWorld
        + MeshFxWorld
        + EngineWorld
        + ActorLightingEnvironment
        + HoneyDropsWorld
        + PlayerWorld
        + AbilitiesWorld,
{
    world.free_taxi_pack();
    free_population(world);
}

/// Frees the population (`chbaddieDll_entrypoint_2`): the actor system
/// ([`manager::free`]), the zone bounds, and the queue's block, which is
/// gone with a count of 0.
#[doc(alias = "chbaddieDll_entrypoint_2")]
pub fn free_population<W>(world: &mut W)
where
    W: DeferredWorld
        + ResourceWorld
        + SpatialWorld
        + SoundWorld
        + PathWorld
        + MeshFxWorld
        + EngineWorld
        + HoneyDropsWorld
        + ActorLightingEnvironment,
{
    manager::free(world);
    world.free_zone_bounds();
    let queue = world.deferred_mut();
    queue.calls = None;
    queue.count = 0;
}

/// The end of each frame, after the draw (`func_800A5D1C`): when calls are
/// queued, what the actors know of the player is refreshed and the calls run
/// ([`flush_deferred`]); then the actors marked for deletion are removed
/// ([`remove_marked`]).
#[doc(alias = "func_800A5D1C")]
pub fn end_frame<W>(world: &mut W)
where
    W: DeferredWorld + PlayerWorld + ResourceWorld + PathWorld + SpatialWorld + SoundWorld,
{
    if world.deferred().count != 0 {
        refresh_player_sense(world);
        flush_deferred(world);
    }
    remove_marked(world);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::ActorIndex;
    use crate::actors::framework::animation::{ActorAnimations, AnimationEntry};
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::deferred::DeferredCalls;
    use crate::actors::framework::kind::{ActorInfo, AnimationTableRef, KindRef};
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::framework::props::{NodePropRef, PropRange};
    #[allow(unused_imports)]
    use crate::actors::framework::world::SceneWorld;
    use crate::actors::framework::world::{
        ActorWorld, CubeRef, Framework, ManagerWorld, PlayerWorld, ProgressWorld, PropChange,
    };
    use crate::actors::player::PlayerSlot;
    use crate::subsystems::progress::GameFlag;
    use crate::world::manager::{LevelId, MapId, MapOptions, MapRecordRef, WorldState};
    use bt_core::math::vec3::{IntVec3, Vec3};
    use bt_render::model::actor_lighting::{ActorLighting, ActorLightingState, LightCollector};
    use bt_render::model::settings::ModelAddress;

    /// The flag of the one kind that is despawned on a map's start.
    const REMOVAL_FLAG: GameFlag = GameFlag(0x77);

    /// A world that logs every up-call the lifecycle functions reach, with
    /// the actor system real. It answers the auto-spawn rules' questions so
    /// that none of them does anything (a cutscene runs).
    #[derive(Default)]
    struct World {
        framework: Framework,
        queue: DeferredCalls<World>,
        animations: ActorAnimations<World>,
        lighting: ActorLighting,
        rng: bt_core::math::rng::Rng,
        info: ActorInfo<World>,
        /// The range of the one cube's props.
        range: PropRange,
        log: Vec<String>,
        /// Whether the session suppresses the population.
        suppressed: bool,
        /// Whether the placed actors (`spawn_placed_actors`) are one actor
        /// whose kind is despawned.
        places_actor: bool,
    }

    impl World {
        fn new() -> World {
            let mut world = World::default();
            world.info.removal_flag = Some(REMOVAL_FLAG);
            world.info.on_remove = Some(|world, actor| {
                world.log.push(format!("on_remove {}", actor.0));
            });
            world.queue = DeferredCalls {
                calls: Some(Box::new(std::array::from_fn(|_| Default::default()))),
                count: 0,
            };
            world.framework.actors.init();
            world
        }

        /// One actor of the kind, with a marker.
        fn add_actor(&mut self) {
            let index = self.framework.actors.push();
            *self.framework.actors.get_mut(index) = Actor {
                marker: Some(MarkerId(0)),
                kind: Some(KindRef(0)),
                ..Actor::default()
            };
            let marker = self.framework.markers.get_mut(MarkerId(0));
            marker.set_actor_index(index);
            self.framework.props.init();
            let Framework { markers, props, .. } = &mut self.framework;
            let prop = props.push_marker_prop(markers, &mut self.range);
            props.update_prop(prop, |entry| entry.set_marker(Some(MarkerId(0))));
            markers.get_mut(MarkerId(0)).prop = Some(prop);
        }

        fn logged(&self) -> Vec<&str> {
            self.log.iter().map(String::as_str).collect()
        }

        fn clear_log(&mut self) {
            self.log.clear();
        }
    }

    impl ActorWorld for World {
        unreached_actor_world!("the unit-test world of population");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            &self.info
        }
    }

    impl DeferredWorld for World {
        fn deferred(&self) -> &DeferredCalls<Self> {
            &self.queue
        }
        fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
            &mut self.queue
        }
    }

    macro_rules! logged {
        ($($name:ident),*) => {
            $(fn $name(&mut self) {
                self.log.push(stringify!($name).to_string());
            })*
        };
    }

    macro_rules! logged_actor {
        ($($name:ident),*) => {
            $(fn $name(&mut self, actor: ActorIndex) {
                self.log.push(format!("{} {}", stringify!($name), actor.0));
            })*
        };
    }

    impl crate::actors::framework::world::GridWorld for World {
        k0d_grid_world_stubs!("the K0-D additions");

        unreached_spatial_world_rest_but_props_with_id_grid!("the unit-test world of population");

        /// The set-up's search for the map's respawn delay.
        fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef> {
            self.log.push(format!("props_with_id {id} {limit}"));
            Vec::new()
        }

        fn prop_range(&self, _: CubeRef) -> PropRange {
            self.range
        }

        fn prop_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            &mut self.range
        }

        /// The marker's free: the removal of an actor.
        fn prop_range_change(&mut self, _: CubeRef, change: PropChange) {
            match change {
                PropChange::Take(prop) => self.log.push(format!("free_marker {}", prop.0)),
                PropChange::Push => unreachable!("no marker is made"),
            }
        }

        logged!(register_cube_zones, finish_cube_setup);

        fn spawn_placed_actors(&mut self) {
            self.log.push("spawn_placed_actors".to_string());
            if self.places_actor {
                self.add_actor();
            }
        }

        fn cube_id(&mut self, _: CubeRef) -> i32 {
            0
        }

        fn cube_by_id(&mut self, id: i32) -> CubeRef {
            CubeRef(id)
        }

        fn cube_at(&mut self, _: &IntVec3) -> CubeRef {
            unreachable!("no actor is made")
        }

        fn cube_id_at(&mut self, _: &IntVec3) -> i32 {
            0
        }

        fn outside_cube(&mut self) -> CubeRef {
            unreachable!("no actor is made")
        }
    }

    impl crate::actors::framework::world::GeometryWorld for World {
        k0d_geometry_world_stubs!("the K0-D additions");

        unreached_spatial_world_rest_but_props_with_id_geo!("the unit-test world of population");
    }

    impl crate::actors::framework::world::ZoneWorld for World {
        k0d_zone_world_stubs!("the K0-D additions");

        unreached_spatial_world_rest_but_props_with_id_zone!("the unit-test world of population");

        logged!(init_zone_bounds, free_zone_bounds);
    }

    impl SessionWorld for World {
        fn game_timer(&mut self) -> f32 {
            unreachable!("SessionWorld::game_timer is not called by this test world")
        }
        fn flush_saved_game(&mut self) {
            unreachable!("SessionWorld::flush_saved_game is not called by this test world")
        }
        fn session_start_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!(
                "SessionWorld::session_start_transformation is not called by this test world"
            )
        }
        fn current_replay_entry(&mut self) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::current_replay_entry is not called by this test world")
        }
        fn player_controller(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::player_controller is not called by this test world")
        }
        fn joined_player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::joined_player_count is not called by this test world")
        }
        fn character_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::character_of is not called by this test world")
        }
        fn game_kind(&mut self) -> i32 {
            unreachable!("SessionWorld::game_kind is not called by this test world")
        }
        fn designated_player(&mut self) -> i32 {
            unreachable!("SessionWorld::designated_player is not called by this test world")
        }
        fn team_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::team_of is not called by this test world")
        }
        fn time_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::time_limit is not called by this test world")
        }
        fn score_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::score_limit is not called by this test world")
        }
        fn weapon_set(&mut self) -> i32 {
            unreachable!("SessionWorld::weapon_set is not called by this test world")
        }
        fn match_mode(&mut self) -> i32 {
            unreachable!("SessionWorld::match_mode is not called by this test world")
        }
        fn first_replay_entry(&mut self, _: i32) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::first_replay_entry is not called by this test world")
        }
        fn start_replay_entry(&mut self, _: crate::session::ReplayEntry, _: i32) {
            unreachable!("SessionWorld::start_replay_entry is not called by this test world")
        }
        fn leave_replay_entry(&mut self) {
            unreachable!("SessionWorld::leave_replay_entry is not called by this test world")
        }
        fn restart_replay_entry(&mut self) {
            unreachable!("SessionWorld::restart_replay_entry is not called by this test world")
        }
        fn quit_to_title(&mut self) {
            unreachable!("SessionWorld::quit_to_title is not called by this test world")
        }
        fn prepare_special_sequence(&mut self) {
            unreachable!("SessionWorld::prepare_special_sequence is not called by this test world")
        }
        fn set_special_sequence_return(&mut self, _: crate::world::manager::MapId, _: i32) {
            unreachable!(
                "SessionWorld::set_special_sequence_return is not called by this test world"
            )
        }
        fn start_special_sequence(
            &mut self,
            _: crate::session::SequenceKind,
            _: crate::world::manager::MapId,
            _: i32,
        ) {
            unreachable!("SessionWorld::start_special_sequence is not called by this test world")
        }
        fn return_from_special_sequence(&mut self) {
            unreachable!(
                "SessionWorld::return_from_special_sequence is not called by this test world"
            )
        }
        fn start_attract_mode(&mut self, _: i32) {
            unreachable!("SessionWorld::start_attract_mode is not called by this test world")
        }
        fn show_attract_banner(&mut self, _: i32) {
            unreachable!("SessionWorld::show_attract_banner is not called by this test world")
        }
        fn return_to_replay_menu(&mut self) {
            unreachable!("SessionWorld::return_to_replay_menu is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_status_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!("SessionWorld::set_status_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn game_running(&mut self) -> bool {
            unreachable!("SessionWorld::game_running is not called by this test world")
        }
        fn end_special_sequence(&mut self) {
            unreachable!("SessionWorld::end_special_sequence is not called by this test world")
        }

        #[allow(unused_variables)]
        fn game_mode(&mut self) -> i16 {
            unreachable!("SessionWorld::game_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::player_count is not called by this test world")
        }
        #[allow(unused_variables)]
        fn memory_purged(&mut self) -> i16 {
            unreachable!("SessionWorld::memory_purged is not called by this test world")
        }
        fn in_special_sequence(&mut self) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
        fn special_sequence(&mut self) -> u8 {
            self.log.push("special_sequence".to_string());
            0
        }
        fn in_bottles_revenge(&mut self) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
        fn in_replay_mode(&mut self) -> bool {
            self.log.push("in_replay_mode".to_string());
            false
        }
        fn replay_entry_unlocked(&mut self, _: crate::session::ReplayEntry) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
        fn population_suppressed(&mut self) -> bool {
            self.log.push("population_suppressed".to_string());
            self.suppressed
        }
        fn in_multiplayer(&mut self) -> bool {
            unreachable!("the lifecycle asks no multiplayer")
        }

        #[allow(unused_variables)]
        fn set_game_mode(&mut self, mode: i16, fade_in: i32) {
            unreachable!("SessionWorld::set_game_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_game(&mut self) {
            unreachable!("SessionWorld::free_game is not called by this test world")
        }
        #[allow(unused_variables)]
        fn init_game(&mut self, with_fixups: bool) {
            unreachable!("SessionWorld::init_game is not called by this test world")
        }
        fn unlock_frontend_entry(&mut self, _: i32) {
            unreachable!("SessionWorld::unlock_frontend_entry is not called by this test world")
        }
    }

    impl ProgressWorld for World {
        k0d_progress_world_stubs!("the K0-D additions");
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.log.push(format!("progress_flag {:#x}", flag.0));
            flag == REMOVAL_FLAG
        }
        fn set_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the rules stop at the cutscene")
        }
        fn clear_progress_flag(&mut self, _: GameFlag) {
            unreachable!("the rules stop at the cutscene")
        }
    }

    impl CutsceneWorld for World {
        k0d_cutscene_world_stubs!("the K0-D additions");
        unreached_cutscene_extras!("the unit-test world of population");
        fn in_cutscene(&mut self) -> bool {
            self.log.push("in_cutscene".to_string());
            true
        }
        fn cutscene_playing(&mut self) -> bool {
            self.log.push("cutscene_playing".to_string());
            true
        }
        fn cutscene_id(&mut self) -> i32 {
            self.log.push("cutscene_id".to_string());
            0
        }
        fn cutscene_runs(&mut self, _: i32) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
        fn ending_cutscene_runs(&mut self) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
    }

    impl crate::actors::framework::world::SceneWorld for World {
        #[allow(unused_variables)]
        fn map_has_zones(&mut self) -> bool {
            unreachable!("SceneWorld::map_has_zones is not called by this test world")
        }
        #[allow(unused_variables)]
        fn environment_zone_at(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            previous: u8,
        ) -> u8 {
            unreachable!("SceneWorld::environment_zone_at is not called by this test world")
        }
        #[allow(unused_variables)]
        fn environment_zone_flag(&mut self, zone: u8) -> u8 {
            unreachable!("SceneWorld::environment_zone_flag is not called by this test world")
        }
        #[allow(unused_variables)]
        fn map_light_state(&mut self) -> i32 {
            unreachable!("SceneWorld::map_light_state is not called by this test world")
        }
        #[allow(unused_variables)]
        fn far_distance(&mut self) -> i32 {
            unreachable!("SceneWorld::far_distance is not called by this test world")
        }
        #[allow(unused_variables)]
        fn init_draw_lists(&mut self) {
            unreachable!("SceneWorld::init_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_draw_lists(&mut self) {
            unreachable!("SceneWorld::free_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn clear_draw_lists(&mut self) {
            unreachable!("SceneWorld::clear_draw_lists is not called by this test world")
        }
        #[allow(unused_variables)]
        fn add_to_draw_list(
            &mut self,
            prop: crate::actors::framework::props::CubePropRef,
            layer: crate::world::scene::DrawLayer,
            reference: &bt_core::math::vec3::ShortVec3,
        ) {
            unreachable!("SceneWorld::add_to_draw_list is not called by this test world")
        }
        k0d_scene_world_stubs!("the K0-D additions");
        fn map_has_lens_flare(&mut self) -> bool {
            self.log.push("map_has_lens_flare".to_string());
            false
        }
    }

    impl ManagerWorld for World {
        k0d_manager_world_stubs!("the K0-D additions");
        fn current_map(&mut self) -> MapId {
            self.log.push("current_map".to_string());
            MapId(3)
        }
        fn map_has(&mut self, _: MapOptions) -> bool {
            self.log.push("map_has".to_string());
            false
        }
        fn world_state(&mut self) -> WorldState {
            unreachable!("the lifecycle asks no world state")
        }
        fn current_level(&self) -> LevelId {
            unreachable!("the lifecycle asks no level")
        }
        fn map_record(&mut self, _: MapId) -> Option<MapRecordRef> {
            unreachable!("the lifecycle asks no map record")
        }
        fn map_level(&mut self, _: MapId) -> LevelId {
            unreachable!("the rules stop at the cutscene")
        }
        fn level_feature(&mut self, _: i32) -> i32 {
            unreachable!("the rules stop at the cutscene")
        }

        fn restore_map_state(&mut self, map: MapId) {
            self.log.push(format!("restore_map_state {}", map.0));
        }
    }

    impl UiWorld for World {
        k0d_ui_world_stubs!("the K0-D additions");
        fn intro_text_seen(&mut self) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
        fn spawn_intro_text(&mut self, _: bool) -> bool {
            unreachable!("the rules stop at the cutscene")
        }
    }

    impl HoneyDropsWorld for World {
        fn reset_honey_drops(&mut self) {
            self.log.push("reset_honey_drops".to_string());
        }
    }

    impl CollectiblesWorld for World {
        logged!(register_map_collectibles);
        fn collected_count(&mut self, _: i32) -> i32 {
            unreachable!("the rules stop at the cutscene")
        }
        fn item_count(&mut self, _: i32) -> i32 {
            unreachable!("the rules stop at the cutscene")
        }
        fn set_item_count(&mut self, _: i32, _: u32, _: bool) {
            unreachable!("the rules stop at the cutscene")
        }
        fn item_for_actor(&mut self, _: i32) -> i32 {
            unreachable!("the lifecycle counts no item")
        }
        fn add_to_counter(&mut self, _: i32, _: i32) {
            unreachable!("the lifecycle counts no item")
        }
        fn refresh_item(&mut self, _: i32, _: i32) {
            unreachable!("the lifecycle sets no capacity")
        }
        fn set_capacity(&mut self, _: i32, _: i32, _: i32) {
            unreachable!("the lifecycle sets no capacity")
        }
        fn base_capacity(&mut self, _: i32) -> i32 {
            unreachable!("the lifecycle sets no capacity")
        }
        #[allow(unused_variables)]
        fn is_spawned(&mut self, item: crate::collectibles::CollectibleRef) -> bool {
            unreachable!("CollectiblesWorld::is_spawned is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collected_state(&mut self, item: crate::collectibles::CollectibleRef) -> i32 {
            unreachable!("CollectiblesWorld::collected_state is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn mark_collected(&mut self, item: crate::collectibles::CollectibleRef) {
            unreachable!("CollectiblesWorld::mark_collected is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collect_jiggy(&mut self, jiggy: crate::collectibles::CollectibleRef, silent: bool) {
            unreachable!("CollectiblesWorld::collect_jiggy is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collected_in_world(
            &mut self,
            category: crate::collectibles::CollectibleCategory,
            world: i32,
        ) -> i32 {
            unreachable!("CollectiblesWorld::collected_in_world is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn located_in_world(
            &mut self,
            category: crate::collectibles::CollectibleCategory,
            world: i32,
        ) -> i32 {
            unreachable!("CollectiblesWorld::located_in_world is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn spawn_collectible(
            &mut self,
            item: crate::collectibles::CollectibleRef,
            position: Option<&bt_core::math::vec3::Vec3>,
            mode: u32,
            parent: Option<crate::actors::framework::markers::MarkerId>,
        ) {
            unreachable!("CollectiblesWorld::spawn_collectible is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn spawn_collectible_now(
            &mut self,
            item: crate::collectibles::CollectibleRef,
            position: Option<&bt_core::math::vec3::Vec3>,
            mode: u32,
            parent: Option<crate::actors::framework::markers::MarkerId>,
        ) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!("CollectiblesWorld::spawn_collectible_now is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn despawn_collectible(&mut self, item: crate::collectibles::CollectibleRef) {
            unreachable!("CollectiblesWorld::despawn_collectible is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collectible_marker(
            &mut self,
            item: crate::collectibles::CollectibleRef,
        ) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!("CollectiblesWorld::collectible_marker is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collectible_position(
            &mut self,
            item: crate::collectibles::CollectibleRef,
        ) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!("CollectiblesWorld::collectible_position is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn move_collectible(
            &mut self,
            item: crate::collectibles::CollectibleRef,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!("CollectiblesWorld::move_collectible is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn jinjo_family(&mut self, jinjo: u32) -> u32 {
            unreachable!("CollectiblesWorld::jinjo_family is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn jinjos_total(&mut self, family: u32) -> i32 {
            unreachable!("CollectiblesWorld::jinjos_total is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn jinjos_found(&mut self, family: u32) -> i32 {
            unreachable!("CollectiblesWorld::jinjos_found is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn notes_before_world(
            &mut self,
            category: crate::collectibles::CollectibleCategory,
            world: i32,
        ) -> i32 {
            unreachable!("CollectiblesWorld::notes_before_world is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn set_jiggy_marker(
            &mut self,
            jiggy: u32,
            marker: Option<crate::actors::framework::markers::MarkerId>,
        ) {
            unreachable!("CollectiblesWorld::set_jiggy_marker is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn set_jiggy_position(&mut self, jiggy: u32, position: &bt_core::math::vec3::Vec3) {
            unreachable!("CollectiblesWorld::set_jiggy_position is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn light_row(&mut self, item: crate::collectibles::CollectibleRef) -> Option<u8> {
            unreachable!("CollectiblesWorld::light_row is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn set_up_light(
            &mut self,
            item: crate::collectibles::CollectibleRef,
            light: bt_render::lighting::light_list::LightId,
        ) {
            unreachable!("CollectiblesWorld::set_up_light is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn collected_in_save(
            &mut self,
            save: &[u8],
            item: crate::collectibles::CollectibleRef,
        ) -> Option<bool> {
            unreachable!("CollectiblesWorld::collected_in_save is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn count_in_save(
            &mut self,
            save: &[u8],
            category: crate::collectibles::CollectibleCategory,
        ) -> i32 {
            unreachable!("CollectiblesWorld::count_in_save is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn capacity(&mut self, item: i32) -> i32 {
            unreachable!("CollectiblesWorld::capacity is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn has_no_items(&mut self, item: i32) -> bool {
            unreachable!("CollectiblesWorld::has_no_items is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn hud_item(&mut self, item: i32) -> crate::subsystems::ui::HudItem {
            unreachable!("CollectiblesWorld::hud_item is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn refresh_all_items(&mut self) {
            unreachable!("CollectiblesWorld::refresh_all_items is not called by the lifecycle")
        }

        #[allow(unused_variables)]
        fn reset_items(&mut self) {
            unreachable!("CollectiblesWorld::reset_items is not called by the lifecycle")
        }
    }

    impl MinigameWorld for World {
        fn resume_quiz(&mut self) {
            unreachable!("the quiz's flag is not set")
        }
        fn jiggy_challenge_hook(&self) -> crate::actors::framework::deferred::DeferredHook<Self> {
            unreachable!("no jiggy challenge starts")
        }
        fn pot_o_gold_lamp_touched(
            &mut self,
            _: crate::actors::framework::props::NodePropRef,
            _: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!("no trigger touches the lamp")
        }
    }

    impl PlayerWorld for World {
        #[allow(unused_variables)]
        fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(
                "PlayerWorld::set_main_player_control_lock is not called by this test world"
            )
        }
        unreached_player_volumes!("the unit-test world of population");
        unreached_player_effects!("the unit-test world of population");
        unreached_player_gates!("this unit-test world");
        unreached_player_triggers!("this unit-test world");
        unreached_player_slope!("this unit-test world");
        unreached_player_main_camera!("this unit-test world");
        #[allow(unused_variables)]
        fn transformation_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::player_transformation is not called by this test world")
        }
        unreached_player_rest!("the unit-test world of population");
        unreached_player_health!("the unit-test world of population");
        fn player_position(&mut self) -> Vec3 {
            self.log.push("player_position".to_string());
            Vec3::default()
        }
        fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!("the lifecycle asks no slot")
        }
        fn main_player_present(&mut self) -> i32 {
            self.log.push("main_player_present".to_string());
            1
        }
        fn main_player_noticeable(&mut self) -> i32 {
            self.log.push("main_player_noticeable".to_string());
            1
        }
        fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId {
            self.log.push("main_player_transformation".to_string());
            crate::actors::player::TransformationId(1)
        }
        fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass {
            self.log.push("main_player_movement_class".to_string());
            crate::actors::player::MovementClass(1)
        }
        k0d_player_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::state_machine::StateTableWorld for World {
        k0d_state_table_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::party::PartyWorld for World {
        #[allow(unused_variables)]
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::controlled_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::follower_transformation is not called by this test world")
        }
        #[allow(unused_variables)]
        fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerWorld::park_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
            unreachable!("PlayerWorld::parked_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_member_controlled(
            &mut self,
            member: crate::actors::player::TransformationId,
            controlled: i32,
        ) {
            unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
            unreachable!("PlayerWorld::unpark_member is not called by this test world")
        }
        unreached_player_volumes__party_world!("the unit-test world of population");
        #[allow(unused_variables)]
        fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::slot_in_use is not called by this test world")
        }
        #[allow(unused_variables)]
        fn party_mode(&mut self) -> crate::actors::player::PartyMode {
            unreachable!("PlayerWorld::party_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn member_is_parked(&mut self, character: crate::actors::player::TransformationId) -> bool {
            unreachable!("PlayerWorld::character_is_parked is not called by this test world")
        }
        unreached_player_rest__party_world!("the unit-test world of population");
        unreached_player_health__party_world!("the unit-test world of population");
        fn main_player(&mut self) -> PlayerSlot {
            unreachable!("the lifecycle asks no slot")
        }
        k0d_party_world_stubs!("the unit-test world of population");
        k0d_party_world_committed_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::input::PlayerInputWorld for World {
        unreached_player_rest__player_input_world!("the unit-test world of population");
        k0d_player_input_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::vitals::VitalsWorld for World {
        unreached_player_health__vitals_world!("the unit-test world of population");
        k0d_vitals_world_stubs!("the unit-test world of population");
        k0d_vitals_world_committed_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for World {
        unreached_player_volumes__lifecycle_world!("the unit-test world of population");
        unreached_player_rest__lifecycle_world!("the unit-test world of population");
        unreached_player_health__lifecycle_world!("the unit-test world of population");
        k0d_lifecycle_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::state_machine::StateMachineWorld for World {
        #[allow(unused_variables)]
        fn send_interrupt_with_word(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::send_interrupt_with_word is not called by this test world")
        }
        unreached_player_volumes__state_machine_world!("the unit-test world of population");
        #[allow(unused_variables)]
        fn send_interrupt(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::interrupt_player is not called by this test world")
        }
        unreached_player_rest__state_machine_world!("the unit-test world of population");
        k0d_state_machine_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::movement::MovementWorld for World {
        unreached_player_effects__movement_world!("the unit-test world of population");
        #[allow(unused_variables)]
        fn player_own_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("PlayerWorld::player_own_position is not called by this test world")
        }
        unreached_player_rest__movement_world!("the unit-test world of population");
        k0d_movement_world_stubs!("the unit-test world of population");
        k0d_movement_world_committed_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for World {
        unreached_player_volumes__player_collision_world!("the unit-test world of population");
        unreached_player_effects__player_collision_world!("the unit-test world of population");
        k0d_player_collision_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::appearance::AppearanceWorld for World {
        unreached_player_effects__appearance_world!("the unit-test world of population");
        unreached_player_rest__appearance_world!("the unit-test world of population");
        k0d_appearance_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for World {
        unreached_player_rest__player_effects_world!("the unit-test world of population");
        k0d_player_effects_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::abilities::AbilitiesWorld for World {
        unreached_player_rest__abilities_world!("the unit-test world of population");
        logged!(init_taxi_pack, free_taxi_pack);
        k0d_abilities_world_stubs!("the unit-test world of population");
    }

    impl crate::actors::player::states::PlayerStatesWorld for World {
        k0d_player_states_world_stubs!("the unit-test world of population");
    }

    impl MeshFxWorld for World {
        k0d_mesh_fx_world_stubs!("the K0-D additions");
        unreached_mesh_fx_world!("the unit-test world of population");
        logged!(init_mesh_fx, free_mesh_fx);
        logged_actor!(update_mesh_fx);
    }

    impl PathWorld for World {
        k0d_path_world_stubs!("the K0-D additions");
        unreached_path_world!("the unit-test world of population");
        logged!(init_path_followers, free_path_followers);
        logged_actor!(release_path_follower);
        fn path_focus(&mut self, _: ActorIndex) -> u32 {
            5
        }
        fn release_path_focus(&mut self, focus: u32) {
            self.log.push(format!("release_path_focus {focus}"));
        }
    }

    /// Only the stop of a loop sound is reached (`finish_source`).
    impl SoundWorld for World {
        #[allow(unused_variables)]
        fn play_positional_sound(
            &mut self,
            sound: i32,
            pitch: f32,
            volume: i32,
            position: &bt_core::math::vec3::Vec3,
            near: f32,
            far: f32,
        ) {
            unreachable!("SoundWorld::play_positional_sound is not called by this test world")
        }
        #[allow(unused_variables)]
        fn play_sound_with_value(&mut self, sound: i32, value: f32, volume: i32) {
            unreachable!("SoundWorld::play_sound_with_value is not called by this test world")
        }
        fn run_sound_script(
            &mut self,
            _: Option<bt_audio::sfx::SourceId>,
            _: Option<&bt_core::math::vec3::Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) -> Option<bt_audio::sfx::SourceId> {
            unreachable!("no sound is played")
        }
        fn play_source(&mut self, _: Option<bt_audio::sfx::SourceId>) {
            unreachable!("no sound is played")
        }
        fn finish_source(&mut self, source: bt_audio::sfx::SourceId) {
            self.log.push(format!("finish_source {}", source.0));
        }
        fn set_source_volume(&mut self, _: bt_audio::sfx::SourceId, _: u32) {
            unreachable!("no sound is played")
        }
        fn set_source_pitch(&mut self, _: bt_audio::sfx::SourceId, _: f32) {
            unreachable!("no sound is played")
        }
        fn set_source_reverb(&mut self, _: Option<bt_audio::sfx::SourceId>, _: i32) {
            unreachable!("no sound is played")
        }
        fn set_listener_mode(
            &mut self,
            _: Option<bt_audio::sfx::SourceId>,
            _: bt_audio::sfx::ListenerMode,
        ) {
            unreachable!("no sound is played")
        }

        #[allow(unused_variables)]
        fn free_finished_channels(&mut self) {
            unreachable!("SoundWorld::free_finished_channels is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_finished_sources(&mut self) {
            unreachable!("SoundWorld::free_finished_sources is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_reverb_settings(&mut self, offset: f32, scale: f32) {
            unreachable!("SoundWorld::set_reverb_settings is not called by this test world")
        }
        fn allocate_source(&mut self) -> bt_audio::sfx::SourceId {
            unreachable!("no sound is played")
        }
        fn set_source_sound(&mut self, _: bt_audio::sfx::SourceId, _: i32) {
            unreachable!("no sound is played")
        }
        fn set_source_release_policy(&mut self, _: bt_audio::sfx::SourceId, _: i32) {
            unreachable!("no sound is played")
        }
        fn source_volume(&mut self, _: bt_audio::sfx::SourceId) -> i16 {
            unreachable!("no sound is played")
        }
        fn source_pitch(&mut self, _: bt_audio::sfx::SourceId) -> f32 {
            unreachable!("no sound is played")
        }
        fn set_default_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::set_default_sound is not called by this test world")
        }
        fn set_default_volume(&mut self, _: i32) {
            unreachable!("SoundWorld::set_default_volume is not called by this test world")
        }
        fn set_default_pitch(&mut self, _: f32) {
            unreachable!("SoundWorld::set_default_pitch is not called by this test world")
        }
        fn play_sound_list(&mut self, _: i32) {
            unreachable!("SoundWorld::play_sound_list is not called by this test world")
        }
        fn play_sound_with_pitch_and_volume(&mut self, _: i32, _: f32, _: i32) {
            unreachable!(
                "SoundWorld::play_sound_with_pitch_and_volume is not called by this test world"
            )
        }
        fn play_packed_sound(&mut self, _: u32) {
            unreachable!("SoundWorld::play_packed_sound is not called by this test world")
        }
        fn play_packed_positional_sound(&mut self, _: i32, _: &bt_core::math::vec3::Vec3, _: i32) {
            unreachable!(
                "SoundWorld::play_packed_positional_sound is not called by this test world"
            )
        }
        fn play_sound_script(
            &mut self,
            _: Option<&bt_core::math::vec3::Vec3>,
            _: Option<crate::actors::framework::world::SoundScriptRef>,
        ) {
            unreachable!("SoundWorld::play_sound_script is not called by this test world")
        }
        fn play_positional_sound_muffled(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled is not called by this test world"
            )
        }
        fn play_positional_sound_muffled_underwater(
            &mut self,
            _: i32,
            _: f32,
            _: i32,
            _: &bt_core::math::vec3::Vec3,
            _: f32,
            _: f32,
        ) {
            unreachable!(
                "SoundWorld::play_positional_sound_muffled_underwater is not called by this test world"
            )
        }
        fn set_source_position(
            &mut self,
            _: bt_audio::sfx::SourceId,
            _: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!("SoundWorld::set_source_position is not called by this test world")
        }
        fn set_source_audible_range(&mut self, _: bt_audio::sfx::SourceId, _: f32, _: f32) {
            unreachable!("SoundWorld::set_source_audible_range is not called by this test world")
        }
        fn stop_source(&mut self, _: bt_audio::sfx::SourceId) {
            unreachable!("SoundWorld::stop_source is not called by this test world")
        }
    }

    impl bt_render::animation::PoseBuffers for World {
        type Buffer = ();
        fn allocate_pose(&mut self) -> bt_render::animation::PoseHandle {
            unreachable!("no controller is made")
        }
        fn release_pose(&mut self, _: bt_render::animation::PoseHandle) {
            unreachable!("no controller is released")
        }
        fn pose_buffer(&mut self, _: bt_render::animation::PoseHandle) -> Self::Buffer {
            unreachable!("no pose is read")
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!("no pose is reset")
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!("no pose is blended")
        }
    }

    impl bt_render::animation::AnimationEvaluator for World {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!("no animation is loaded")
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!("no animation is evaluated")
        }
    }

    impl crate::actors::framework::world::AnimationWorld for World {
        fn animations(&self) -> &ActorAnimations<Self> {
            &self.animations
        }
        fn animations_mut(&mut self) -> &mut ActorAnimations<Self> {
            &mut self.animations
        }
        fn actors_and_animations_mut(&mut self) -> (&mut Actors, &mut ActorAnimations<Self>) {
            (&mut self.framework.actors, &mut self.animations)
        }
        fn animation_table(&self, _: AnimationTableRef) -> &[AnimationEntry] {
            unreachable!("no animation table is read")
        }
    }

    unreached_model_render_world!(World, "the unit-test world of population");
    unreached_physics_world!(World, "the unit-test world of population");

    impl crate::actors::framework::world::ModelWorld for World {
        unreached_model_core!("the unit-test world of population");
        unreached_model_world!("the unit-test world of population");

        #[allow(unused_variables)]
        fn evict_assets(&mut self) {
            unreachable!("ModelWorld::evict_assets is not called by this test world")
        }

        #[allow(unused_variables)]
        fn vertex_effect_record_exists(
            &mut self,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
        ) -> bool {
            unreachable!("ModelWorld::vertex_effect_record_exists is not called by this test world")
        }
    }

    impl EngineWorld for World {
        unreached_engine_world!("the unit-test world of population");
        fn actor_lighting(&self) -> &ActorLighting {
            &self.lighting
        }
        fn actor_lighting_mut(&mut self) -> &mut ActorLighting {
            &mut self.lighting
        }
        fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
            &mut self.rng
        }
    }

    impl ActorLightingEnvironment for World {
        fn packed_vertices(&mut self, _: i16) -> Option<ModelAddress> {
            unreachable!("only the collector is freed")
        }
        fn fade_tint(&mut self, _: &ActorLightingState) -> [i32; 3] {
            unreachable!("only the collector is freed")
        }
        fn create_collector(&mut self, _: i32) -> LightCollector {
            unreachable!("only the collector is freed")
        }
        fn free_collector(&mut self, collector: LightCollector) {
            self.log.push(format!("free_collector {}", collector.0));
        }
        fn floor_ambient(&mut self) -> [i32; 3] {
            unreachable!("only the collector is freed")
        }
        fn set_collector_ambient(&mut self, _: LightCollector, _: &[i32; 3]) {
            unreachable!("only the collector is freed")
        }
        fn model_centre_and_radius(&mut self, _: &ActorLightingState) -> ([f32; 3], f32) {
            unreachable!("only the collector is freed")
        }
        fn gather_point_lights(&mut self, _: LightCollector, _: &[f32; 3], _: f32) -> i32 {
            unreachable!("only the collector is freed")
        }
        fn first_light_radius(&mut self, _: LightCollector) -> f32 {
            unreachable!("only the collector is freed")
        }
        fn ambient_light(&mut self) -> ([i32; 3], [i32; 3]) {
            unreachable!("only the collector is freed")
        }
        fn add_light(&mut self, _: LightCollector, _: &[i32; 3], _: &[i32; 3], _: f32) {
            unreachable!("only the collector is freed")
        }
    }

    /// The up-calls of the actor system's set-up, in the manager's order.
    const SET_UP: [&str; 3] = [
        "init_path_followers",
        "init_mesh_fx",
        "props_with_id 1264 4",
    ];

    /// The up-calls of the five questions the players' sense asks.
    const SENSE: [&str; 5] = [
        "player_position",
        "main_player_present",
        "main_player_noticeable",
        "main_player_transformation",
        "main_player_movement_class",
    ];

    /// The auto-spawn rules' questions while a cutscene runs: none of them
    /// does anything.
    const RULES: [&str; 12] = [
        "cutscene_playing",
        "current_map",
        "in_cutscene",
        "progress_flag 0x6b6",
        "progress_flag 0x650",
        "current_map",
        "in_cutscene",
        "map_has_lens_flare",
        "in_replay_mode",
        "in_cutscene",
        "map_has",
        "special_sequence",
    ];

    /// The position of an entry in the log.
    fn at(log: &[&str], entry: &str) -> usize {
        log.iter()
            .position(|e| *e == entry)
            .unwrap_or_else(|| panic!("{entry} is logged in {log:?}"))
    }

    #[test]
    fn the_flag_is_stored_as_its_low_byte_and_tested_for_zero() {
        let mut population = Population::default();
        assert!(!population.spawns_after_load());
        for (value, stored) in [
            (1, 1),
            (2, 2),
            (0xFF, 0xFF),
            (0x100, 0),
            (0x1FF, 0xFF),
            (-1, 0xFF),
            (0, 0),
        ] {
            population.set_spawn_after_load(value);
            assert_eq!(population.spawn_after_load, stored, "{value:#x}");
            assert_eq!(population.spawns_after_load(), stored != 0, "{value:#x}");
        }
    }

    #[test]
    fn the_population_starts_with_the_zones_then_the_actor_system_then_the_actors() {
        let mut world = World::new();
        world.queue.count = 5;
        start_population(&mut world);
        let mut expected = vec!["init_zone_bounds", "register_cube_zones"];
        expected.extend(SET_UP);
        expected.push("population_suppressed");
        expected.push("spawn_placed_actors");
        expected.extend(RULES);
        assert_eq!(world.logged(), expected);
        assert_eq!(world.queue.count, 0, "the queue starts empty");
        assert!(world.queue.calls.is_some(), "the queue keeps its block");
        assert!(world.animations.pool.is_some(), "the system has its pool");
        assert!(
            world.framework.floors.pool.is_some(),
            "the set-up makes the floor pool itself"
        );
    }

    #[test]
    fn a_suppressed_population_has_no_placed_actors_and_no_rules() {
        let mut world = World::new();
        world.suppressed = true;
        world.queue.count = 5;
        start_population(&mut world);
        let mut expected = vec!["init_zone_bounds", "register_cube_zones"];
        expected.extend(SET_UP);
        expected.push("population_suppressed");
        assert_eq!(world.logged(), expected);
        assert_eq!(world.queue.count, 0);
    }

    #[test]
    fn the_map_starts_with_the_collectibles_and_ends_with_the_cubes() {
        let mut world = World::new();
        world.places_actor = true;
        start_map(&mut world);
        let log = world.logged();
        let key = [
            at(&log, "register_map_collectibles"),
            at(&log, "init_zone_bounds"),
            at(&log, "spawn_placed_actors"),
            at(&log, "init_taxi_pack"),
            at(&log, "restore_map_state 3"),
            at(&log, "progress_flag 0x77"),
            at(&log, "free_marker 1"),
            at(&log, "finish_cube_setup"),
        ];
        assert!(key.windows(2).all(|w| w[0] < w[1]), "{key:?} in {log:?}");
        assert_eq!(log[0], "register_map_collectibles");
        assert_eq!(log.last(), Some(&"finish_cube_setup"));
        assert_eq!(
            log.iter()
                .filter(|e| **e == "population_suppressed")
                .count(),
            2,
            "the population and the map's start ask"
        );
        assert!(
            log.contains(&"on_remove 0"),
            "the actor of the despawned kind is removed: {log:?}"
        );
        assert_eq!(world.framework.actors.count(), 0);
    }

    #[test]
    fn a_suppressed_map_start_does_not_finish_the_cubes() {
        let mut world = World::new();
        world.suppressed = true;
        start_map(&mut world);
        let log = world.logged();
        assert!(!log.contains(&"finish_cube_setup"), "{log:?}");
        assert!(!log.contains(&"spawn_placed_actors"), "{log:?}");
        assert_eq!(
            &log[log.len() - 4..],
            [
                "init_taxi_pack",
                "current_map",
                "restore_map_state 3",
                "population_suppressed"
            ],
            "the taxi pack and the stored state come last: {log:?}"
        );
    }

    #[test]
    fn the_map_ends_with_the_taxi_pack_then_the_actor_system_then_the_zones() {
        let mut world = World::new();
        world.queue.count = 7;
        world.animations.init();
        world.lighting.collector = Some(LightCollector(9));
        end_map(&mut world);
        let log = world.logged();
        let key = [
            at(&log, "free_taxi_pack"),
            at(&log, "reset_honey_drops"),
            at(&log, "free_path_followers"),
            at(&log, "free_mesh_fx"),
            at(&log, "free_collector 9"),
            at(&log, "free_zone_bounds"),
        ];
        assert!(key.windows(2).all(|w| w[0] < w[1]), "{key:?} in {log:?}");
        assert_eq!(log.len(), key.len(), "nothing else is called: {log:?}");
        assert!(world.animations.pool.is_none(), "the pool is freed");
        assert!(
            world.framework.floors.pool.is_none(),
            "the floor pool is freed by the manager itself"
        );
        assert!(world.queue.calls.is_none(), "the queue's block is freed");
        assert_eq!(world.queue.count, 0);
    }

    #[test]
    fn the_actors_settle_only_when_the_flag_is_not_zero() {
        for (flag, settles) in [
            (0, false),
            (1, true),
            (2, true),
            (0xFF, true),
            (0x100, false),
        ] {
            let mut world = World::new();
            world.framework.population.set_spawn_after_load(flag);
            spawn_after_load(&mut world);
            let mut expected: Vec<&str> = Vec::new();
            if settles {
                expected.extend(SENSE);
                // The settling's cutscene broadcast (`auto_spawn`) asks the
                // cutscene's id once; the test world has no actor to tell.
                expected.push("cutscene_id");
            }
            assert_eq!(world.logged(), expected, "flag {flag:#x}");
        }
    }

    #[test]
    fn the_removal_stops_the_loop_sound_of_a_removed_actor() {
        let mut world = World::new();
        world.add_actor();
        world.framework.actors.get_mut(ActorIndex(0)).loop_sound = Some(bt_audio::sfx::SourceId(7));
        world.framework.mark_for_deletion(ActorIndex(0));
        end_frame(&mut world);
        assert_eq!(
            world.logged(),
            ["on_remove 0", "finish_source 7", "free_marker 1"]
        );
    }

    #[test]
    fn the_frame_ends_with_the_removal_and_senses_and_flushes_only_when_calls_are_queued() {
        fn hook(world: &mut World, words: &[u32]) {
            world.log.push(format!("hook {words:?}"));
        }
        // No call: only the removal.
        let mut world = World::new();
        world.add_actor();
        world.framework.mark_for_deletion(ActorIndex(0));
        end_frame(&mut world);
        assert_eq!(world.logged(), ["on_remove 0", "free_marker 1"]);
        assert_eq!(world.framework.actors.count(), 0);
        // Two calls: the sense, the hooks in order, then the removal.
        let mut world = World::new();
        world.add_actor();
        world.framework.mark_for_deletion(ActorIndex(0));
        world.queue.push(hook, &[1, 2]);
        world.queue.push(hook, &[]);
        world.clear_log();
        end_frame(&mut world);
        let mut expected: Vec<&str> = SENSE.to_vec();
        expected.extend(["hook [1, 2]", "hook []", "on_remove 0", "free_marker 1"]);
        assert_eq!(world.logged(), expected);
        assert_eq!(world.queue.count, 0, "the flush empties the queue");
    }

    #[test]
    fn a_frame_end_without_calls_and_without_marked_actors_does_nothing() {
        let mut world = World::new();
        end_frame(&mut world);
        assert!(world.log.is_empty(), "{:?}", world.log);
    }
}
