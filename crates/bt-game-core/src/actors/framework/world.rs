//! The framework's state and what the framework needs from the rest of the
//! game (decision A3 of stage F, ARCHITECTURE D-27; the form of the
//! interface plan of wave 4a, §5.1).
//!
//! Everything the framework owns is a public field of [`Framework`]. A
//! function that needs several parts at once destructures it:
//! `let Framework { actors, markers, .. } = world.framework_mut();`.
//!
//! The framework's functions take `world: &mut W` with `W: ActorWorld`.
//! The trait gives the framework's state, in pairs of accessors (the noun
//! takes `&self`, the `_mut` twin `&mut self`), and the registry of kinds,
//! an **up-call**: a call into a module later in the order, documented with
//! the original's name. Up-calls always take `&mut self`. The up-calls into
//! other modules are the service traits (one per called module). No borrow
//! from an accessor is held across another call through the world: a
//! kind's hook gets the whole world.
//!
//! The concrete `World` of the game implements these traits once the
//! modules behind the up-calls are ported; the oracle adapters implement
//! them with stubs.

use super::array::{ActorCursor, ActorIndex, Actors};
use super::kind::{ActorInfo, KindFlag, KindRef};
use super::markers::{HandlersRef, HandlersTable, MarkerId, Markers};
use super::messages::MessageReplies;
use super::props::{CubeProp, CubePropRef};
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::actor_lighting::ActorLighting;

/// The framework's state: the original's globals of the actor framework.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Framework {
    /// The actor array (`D_80136EE0`).
    pub actors: Actors,
    /// The marker pool (`D_80132ED0`).
    pub markers: Markers,
    /// The reply registers of messages (`D_80135A70`, `D_80135A7C`,
    /// `D_80135A80`).
    pub replies: MessageReplies,
    /// The number of actors marked for deletion since the last removal
    /// (`D_80135A50`).
    pub pending_deletes: i32,
    /// Where the release of stale resources goes on in the next frame
    /// (`D_80124390`, a round-robin cursor).
    pub release_cursor: ActorCursor,
    /// The number of live honey drops (`D_80127194`): a counter of the honey
    /// kind (`ch/honey`, wave 5) that the framework resets when it frees all
    /// actors (Q-F9 of the stage F record: where it lives).
    pub honey_drops: i32,
}

/// The rest of the game, as the actor framework sees it: the framework's
/// own state and the registry of kinds.
pub trait ActorWorld: Sized {
    /// The framework's state, to read.
    fn framework(&self) -> &Framework;

    /// The framework's state, to change.
    fn framework_mut(&mut self) -> &mut Framework;

    /// The descriptor of a kind, from the registry of `bt_game`. The
    /// original calls the kind's getter, whose address the actor holds.
    fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self>;

    /// The actor array, to read.
    fn actors(&self) -> &Actors {
        &self.framework().actors
    }

    /// The actor array, to change.
    fn actors_mut(&mut self) -> &mut Actors {
        &mut self.framework_mut().actors
    }

    /// The marker pool, to read.
    fn markers(&self) -> &Markers {
        &self.framework().markers
    }

    /// The marker pool, to change.
    fn markers_mut(&mut self) -> &mut Markers {
        &mut self.framework_mut().markers
    }

    /// The reply registers of messages, to read.
    fn replies(&self) -> &MessageReplies {
        &self.framework().replies
    }

    /// The reply registers of messages, to change.
    fn replies_mut(&mut self) -> &mut MessageReplies {
        &mut self.framework_mut().replies
    }
}

/// State of the crates below the game core that the world owns (F3 of the
/// interface plan of wave 4a); only what the framework uses so far.
pub trait EngineWorld {
    /// The lighting of the actors' models (`bt_render`).
    fn actor_lighting(&self) -> &ActorLighting;

    /// The lighting of the actors' models, to change.
    fn actor_lighting_mut(&mut self) -> &mut ActorLighting;

    /// The game's random numbers (`bt_core`).
    fn rng_mut(&mut self) -> &mut Rng;
}

/// Up-calls into `world::scene`.
pub trait SceneWorld {
    /// Whether the map has environment zones, which the update keeps up to
    /// date for each actor. The original's `func_800BEC1C`.
    fn map_has_zones(&mut self) -> bool;
}

/// Up-calls into `subsystems::cutscene`.
pub trait CutsceneWorld {
    /// Whether a cutscene runs (the progress flag of the cutscene storage).
    /// The original's `func_800DB9B0`.
    fn in_cutscene(&mut self) -> bool;
}

/// Up-calls into `subsystems::camera` and the view of `bt_render::camera`.
pub trait CameraWorld {
    /// Where the camera is. The original's `func_800E3980`.
    fn camera_position(&mut self) -> Vec3;
}

/// Up-calls into `world::mesh_fx`.
pub trait MeshFxWorld {
    /// Makes the pool of mesh effects. The original's `func_80105C20`.
    fn init_mesh_fx(&mut self);

    /// Frees the pool of mesh effects. The original's `func_80105C48`.
    fn free_mesh_fx(&mut self);

    /// Runs the actor's mesh effect for a frame. The original's
    /// `func_801061D8`.
    fn update_mesh_fx(&mut self, actor: ActorIndex);
}

/// Up-calls into `subsystems::paths`.
pub trait PathWorld {
    /// Makes the pool of path followers. The original's `func_80105410`.
    fn init_path_followers(&mut self);

    /// Frees the pool of path followers. The original's `func_80105438`.
    fn free_path_followers(&mut self);

    /// The focus entry (1 to 7, 0 for none) of the actor's path follower:
    /// the original's `func_80105494`, which hands out the follower, and
    /// bits 8 to 6 of the follower's word at +0x24, which the caller reads.
    fn path_focus(&mut self, actor: ActorIndex) -> u32;

    /// Releases a focus entry of the path registry. The original's
    /// `func_800D8808`.
    fn release_path_focus(&mut self, focus: u32);

    /// Releases the actor's path follower. The original's `func_80105634`.
    fn release_path_follower(&mut self, actor: ActorIndex);
}

/// The framework's own functions that wave 4a ports after stage F (Q-F6 of
/// the stage F record). Each method stands for one function of the
/// framework's other units, named in its documentation; when that function
/// is ported, the method goes, its call sites call the port, and the
/// specifications of stage F run it under `allow` instead of the stub.
pub trait PendingFramework {
    /// Makes the pool of animation controllers. The original's
    /// `func_80104170`.
    fn init_animations(&mut self);

    /// Frees the pool of animation controllers. The original's
    /// `func_801041A0`.
    fn free_animations(&mut self);

    /// Makes the pool of floor records. The original's `func_80104350`.
    fn init_floors(&mut self);

    /// Frees the pool of floor records. The original's `func_80104378`.
    fn free_floors(&mut self);

    /// Makes the pool of respawn records. The original's `func_80106DF0`.
    fn init_respawns(&mut self);

    /// Frees the pool of respawn records. The original's `func_80106E18`.
    fn free_respawns(&mut self);

    /// Reads the map's respawn delay. The original's `func_80107BB0`.
    fn init_respawn_delay(&mut self);

    /// Frees the shared animations. The original's `func_8010DF98`.
    fn free_shared_animations(&mut self);

    /// Resets the shared animations at a frame's end. The original's
    /// `func_8010DEFC`.
    fn reset_shared_animations(&mut self);

    /// Runs the shared animations for a frame. The original's
    /// `func_8010DF3C`.
    fn update_shared_animations(&mut self);

    /// Refreshes what the actors know of the players. The original's
    /// `func_8010D1E8`.
    fn refresh_player_sense(&mut self);

    /// The main player's position as the actors know it. The original's
    /// `func_8010D254`.
    fn player_sense_position(&mut self) -> Vec3;

    /// Runs the actor's animation controller for a frame: the original's
    /// `func_80104248` (the controller of the actor) and `func_8008ADE4`
    /// (`bt_render`'s controller update) on it.
    fn update_animation(&mut self, actor: ActorIndex);

    /// Runs the actor's fade. The original's `_subaddiefade_entrypoint_7`.
    fn update_fade(&mut self, actor: ActorIndex);

    /// Runs the actor's respawn record. The original's `func_80106F70`.
    fn update_respawn(&mut self, actor: ActorIndex);

    /// Tints the actor by its floor. The original's `func_80104780`.
    fn update_floor_tint(&mut self, actor: ActorIndex);

    /// Runs the actor's bounce. The original's `_chbounce_entrypoint_8`.
    fn update_bounce(&mut self, actor: ActorIndex);

    /// Moves the actor's marker to the actor (position and rotation). The
    /// original's `func_80103014`.
    fn sync_marker(&mut self, actor: ActorIndex);

    /// Refreshes the actor's environment zone. The original's
    /// `_subaddiezone_entrypoint_0`.
    fn refresh_environment_zone(&mut self, actor: ActorIndex);

    /// Draws the actor's blob shadow. The original's `func_80103040`.
    fn update_shadow(&mut self, actor: ActorIndex);

    /// Whether the actor's kind has a flag. The original's `func_80102F74`.
    fn kind_has(&mut self, actor: ActorIndex, flag: KindFlag) -> bool;

    /// Releases the actor's resources. The original's `func_8010381C`.
    fn release_resources(&mut self, actor: ActorIndex);

    /// Whether the asset cache still holds the model of the actor's marker.
    /// The original's `func_80103AC0`.
    fn model_cached(&mut self, actor: ActorIndex) -> bool;

    /// Releases the actor's floor record if it has one. The original's
    /// `func_80103938`.
    fn release_floor_record(&mut self, actor: ActorIndex);

    /// Releases the actor's animation controller. The original's
    /// `func_80104328`.
    fn release_animation(&mut self, actor: ActorIndex);

    /// Stops the actor's loop sound. The original's
    /// `_subaddieaudioloop_entrypoint_2`.
    fn stop_loop_sound(&mut self, actor: ActorIndex);

    /// Releases the actor's floor record. The original's `func_80104504`.
    fn release_floor(&mut self, actor: ActorIndex);

    /// Releases the actor's respawn record. The original's `func_80106EE0`.
    fn release_respawn(&mut self, actor: ActorIndex);

    /// Spawns the actors of the map that appear on their own. The
    /// original's `_suautobaddies_entrypoint_1`.
    fn auto_spawn(&mut self);

    /// Makes a prop in a cube and hands it out; the caller fills it in.
    /// The original's `func_800E99E0`.
    fn new_cube_prop(&mut self, cube: CubeRef) -> CubePropRef;

    /// Removes a prop from its cube; returns whether it was a model (its
    /// bit 1). The original's `func_800E9AC0`.
    fn remove_cube_prop(&mut self, cube: CubeRef, prop: CubePropRef) -> bool;

    /// A prop of the cube grid (the array `D_80132DB4`).
    fn cube_prop(&self, prop: CubePropRef) -> &CubeProp;

    /// A prop of the cube grid, to change.
    fn cube_prop_mut(&mut self, prop: CubePropRef) -> &mut CubeProp;

    /// The table of collision handlers a getter other than the framework's
    /// own hands out (wave 4a, group 3, registers the getters). The
    /// original calls the getter at the marker's +0x08.
    fn marker_handlers(&mut self, handlers: HandlersRef) -> HandlersTable;

    /// The model of a marker's actor, loaded for the actor's hit set-up;
    /// `None` without one. The original's `func_801039E4` (wave 4a, group
    /// 1: `model_of`).
    fn actor_model(&mut self, marker: MarkerId) -> Option<AssetRef>;

    /// Draws an actor through its kind's draw hook, if the actor's flags
    /// let it. The original's `func_8010A79C` (wave 4a, group 3).
    fn draw_actor(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// An asset of the cache, as `bt_assets::cache` hands it out (the
/// original's pointer to the asset's data). The framework only passes it
/// back to the asset services.
///
/// Provisional (stage F, C4c; as [`CubeRef`], Q-F13 of the stage F record):
/// the unit that implements [`ModelWorld`] over `bt_assets` gives it its
/// form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetRef(pub u32);

/// Up-calls into `bt_assets`: the asset cache (`core2/1EAF950.c`) and the
/// queries of a model's and a sprite's data.
pub trait ModelWorld {
    /// The asset of an id, loaded on a miss; `None` when the cache cannot
    /// give it. The original's `func_800D674C` (`AssetCache::get`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;

    /// Whether the cache holds the asset of an id. The original's
    /// `func_800D73CC` (`contains`).
    fn asset_in_cache(&mut self, id: u16) -> bool;

    /// Ends a use of the asset of an id. The original's `func_800D62E4`
    /// (`end_use`).
    fn end_asset_use(&mut self, id: u16);

    /// Frees the cache's entry of an id. The original's `func_800D6CEC`
    /// (`free_entry`).
    fn free_asset(&mut self, id: u16);

    /// The centre and the radius of a model's vertices. The original's
    /// `func_800B237C` over the vertex list of `func_800B2840`
    /// (`bt_assets::model`).
    fn model_bounds(&mut self, model: AssetRef) -> (Vec3, f32);

    /// The extent of a sprite in units, 0 without one. The original's
    /// `func_800B0CFC` (`bt_assets::texture::billboard_extent`).
    fn billboard_extent(&mut self, sprite: Option<AssetRef>) -> i32;
}

/// A cube of the grid, as `world::spatial` (4b) hands it out. The framework
/// only passes it back to `world::spatial`; 4b gives it its form (the
/// original passes a pointer to the cube).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubeRef(pub u32);

/// Up-calls into `world::spatial`: the cube grid.
pub trait SpatialWorld {
    /// The id of a cube. The original's `func_800BD948`.
    fn cube_id(&mut self, cube: CubeRef) -> i32;

    /// The cube of an id. The original's `func_800BDB9C`.
    fn cube_by_id(&mut self, id: i32) -> CubeRef;

    /// The cube a position lies in. The original's `func_800BDBC4`.
    fn cube_at(&mut self, position: &IntVec3) -> CubeRef;

    /// The id of the cube a position lies in. The original's
    /// `func_800BD97C`.
    fn cube_id_at(&mut self, position: &IntVec3) -> i32;

    /// The cube that holds the markers kept out of the grid. The
    /// original's `func_800BDC44`.
    fn outside_cube(&mut self) -> CubeRef;
}

/// Up-calls into `world::triggers`.
pub trait TriggerWorld {
    /// Lets a marker that has moved set off the triggers it touches. The
    /// original's `func_800CDFD0`.
    fn touch_triggers(&mut self, marker: MarkerId);
}
