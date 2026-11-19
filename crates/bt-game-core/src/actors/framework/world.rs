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

use super::animation::ActorAnimations;
use super::animation::AnimationEntry;
use super::array::{Actor, ActorCursor, ActorIndex, Actors};
use super::components::BoneMatricesId;
use super::components::SurfaceAttachmentId;
use super::deferred::DeferredCalls;
use super::floor::FloorRecords;
use super::handlers::MarkerHandlers;
use super::kind::{ActorId, ActorInfo, AnimationTableRef, KindFlag, KindRef};
use super::kit::custom_hits::{CustomHits, CustomHitsRef};
use super::markers::{HandlersRef, MarkerId, Markers};
use super::messages::MessageReplies;
use super::player_sense::PlayerSense;
use super::population::Population;
use super::props::{CubeProp, CubePropRef, CubeProps, NodePropRef, PropRange};
use super::respawn::RespawnRecords;
use super::snapshot::PathFollowerState;
use super::state::{BodyState, KitState};
use crate::actors::player::PlayerSlot;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::{LevelId, MapId, MapOptions, MapRecordRef, WorldState};
use crate::world::spatial::{SurfaceFlags, TriangleHit};
use bt_assets::anim::AnimationSettings;
use bt_assets::model::Section;
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::color::IntRgb;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_core::time::{FrameCounter, FrameTime, TimedQueue};
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers};
use bt_render::camera::current::MatrixSlot;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::actor_lighting::ActorLighting;
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::model::points::ModelPoints;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;
use bt_render::particles::manager::EmitterId;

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
    /// The floor records (`D_80136E80`, `D_80136E88`; group 1).
    pub floors: FloorRecords,
    /// The respawn records (`D_80136F00`, `D_80136F10`; group 2).
    pub respawns: RespawnRecords,
    /// The two prop arrays and their tables (`D_80132DB0`, `D_80132DB4`;
    /// group 2).
    pub props: CubeProps,
    /// What the actors know of the players (`D_80136F50` to `D_80136F8C`;
    /// group 3). There is no `Framework::targets` (INTERFACE §15: the
    /// target class is the draw layer, whose lists are the scene's).
    pub player_sense: PlayerSense,
    /// The flags of `core2/1E7F4D0.c` that are not the deferred queue's
    /// (group 2).
    pub population: Population,
    /// Group 1's blocks: the shared animations, the shared point buffer,
    /// the draw offset and the property defaults.
    pub body: BodyState,
    /// The kit's globals: the stun sound and the three blocks group 3 adds.
    pub kit: KitState,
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

    /// The kind of an actor id, from the registry of kinds of `bt_game`
    /// (`gemarkersDll_entrypoint_0`, Q-4a-4); `None` where the registry has
    /// no kind. An up-call: the table's content is wave 5's.
    fn kind_of(&mut self, actor_id: ActorId) -> Option<KindRef>;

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

    /// The queue of timed calls (`bt_core::time`, `func_800C9DAC` and its
    /// siblings): a call scheduled here runs after its delay with the world
    /// (4b interface plan, row 24: the lower crate's queue reached through
    /// `EngineWorld`).
    fn timed_calls_mut(&mut self) -> &mut TimedQueue<Self>
    where
        Self: Sized;

    /// The frame's time (`bt_core::time`; `func_800D8FF8` and the timers
    /// read it).
    fn frame_time(&self) -> &FrameTime;

    /// The frame counter (`bt_core::time`; `func_8001210C`,
    /// `func_8001211C`).
    fn frame_counter(&self) -> &FrameCounter;

    /// The matrix stack of `bt_core` (`D_8007B4F0`), to change.
    fn matrix_stack_mut(&mut self) -> &mut MatrixStack;

    /// The pool of pose buffers of the animation controllers
    /// (`D_80126CC0`), to change.
    fn pose_cache_mut(&mut self) -> &mut PoseCache;

    /// The animation settings (`D_801275E0`).
    fn animation_settings(&self) -> &AnimationSettings;

    /// A point buffer of `bt_render::model::points`, to read.
    fn model_points(&self, points: ModelPointsHandle) -> &ModelPoints;

    /// Hands a new point buffer to the world (`func_800DBFF8`).
    fn add_model_points(&mut self, points: ModelPoints) -> ModelPointsHandle;

    /// Takes a point buffer back from the world to free it
    /// (`func_800DBFD8`).
    fn remove_model_points(&mut self, points: ModelPointsHandle) -> ModelPoints;
}

/// Up-calls into `world::scene`.
pub trait SceneWorld {
    /// Whether the map has environment zones, which the update keeps up to
    /// date for each actor. The original's `func_800BEC1C`.
    fn map_has_zones(&mut self) -> bool;

    /// The environment zone of a point in the map's zone model, keeping
    /// the previous one while it still holds the point (`func_800BEC28`
    /// with `_glzone_entrypoint_5`; 4b's name).
    fn environment_zone_at(&mut self, position: &Vec3, previous: u8) -> u8;

    /// The flag of a zone in the frame's zone set (`func_800BEC1C` with
    /// `_glzone_entrypoint_4`).
    fn environment_zone_flag(&mut self, zone: u8) -> u8;
}

/// Up-calls into `subsystems::cutscene`.
pub trait CutsceneWorld {
    /// Whether a cutscene runs (the progress flag of the cutscene storage).
    /// The original's `func_800DB9B0`.
    fn in_cutscene(&mut self) -> bool;

    /// Whether a cutscene is playing (`_glcutDll_entrypoint_1`).
    fn cutscene_playing(&mut self) -> bool;

    /// The id of the cutscene that is playing (`_glcutDll_entrypoint_18`).
    fn cutscene_id(&mut self) -> i32;

    /// Whether the cutscene of an id runs (`_glcutDll_entrypoint_19`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

    /// Whether the ending cutscene runs (`_glcutDll_entrypoint_20`).
    fn ending_cutscene_runs(&mut self) -> bool;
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

    /// Makes the actor's mesh effect (`func_80105DFC`).
    fn acquire_mesh_fx(&mut self, actor: ActorIndex);

    /// Releases the actor's mesh effect (`func_80106138`).
    fn release_mesh_fx(&mut self, actor: ActorIndex);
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

    /// Finds the path from one point to another (`_glsplinefind_entrypoint_4`);
    /// the path's index, -1 for none (a `PathId` of 4b's `subsystems::paths`,
    /// T25, once it exists).
    fn find_path_through(&mut self, from: &IntVec3, to: &IntVec3) -> i32;

    /// Finds the path through a point (`_glsplinefind_entrypoint_2`).
    fn find_path_at(&mut self, position: &IntVec3) -> i32;

    /// Makes a path follower for an actor of the array (`func_8010556C`).
    fn acquire_path_follower(&mut self, actor: ActorIndex);

    /// The two stores of `func_80108DC0` into the actor's new follower: the
    /// path and the parameter along it (no call in the original).
    fn set_follower_path(&mut self, actor: ActorIndex, path: i32, parameter: f32);

    /// The parameter of a point along a path (`func_800D7520`, then
    /// `func_800C82CC` on its result).
    fn path_parameter(&mut self, path: i32, point: &Vec3) -> f32;

    /// The state of the actor's path follower as the snapshot keeps it
    /// (`func_80105494` and the copy of the follower's 0x48 bytes).
    fn path_follower_state(&mut self, actor: ActorIndex) -> PathFollowerState;

    /// Makes a path follower for a staged actor and copies the saved state
    /// into it (`func_8010556C`).
    fn restore_path_follower(&mut self, staged: &mut Actor, state: &PathFollowerState);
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

    /// The asset if the cache holds it, marked as used (`func_800D6B0C`).
    fn asset_if_cached(&mut self, id: u16) -> Option<AssetRef>;

    /// Adds (`true`) or removes a hold on the asset of an id
    /// (`func_800D70F8`).
    fn hold_asset(&mut self, id: u16, hold: bool);

    /// The animated-texture slot of the asset of an id, 0 for none
    /// (`func_800D731C`).
    fn texture_slot_of(&mut self, id: u16) -> u8;

    /// The type of an asset in the ROM's table, as it is (`func_800D58FC`;
    /// the constructor's `func_800D738C` is a wrapper of it).
    fn asset_type(&mut self, id: u16) -> u32;

    /// A section of a model, `None` where the model has none
    /// (`func_800B26F0`, `func_800B2768`, `func_800B27E0`, `func_800B2824`:
    /// one function in `bt_assets`).
    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;

    /// The vertex list of a model (`func_800B2840`).
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;

    /// Whether the model has hit volumes (`func_800B2824`).
    fn model_has_hit_volumes(&mut self, model: AssetRef) -> bool {
        self.model_section(model, Section::AtOffset14).is_some()
    }

    /// The two radii in the header of a vertex list (+0x12, +0x14): data of
    /// the list, not a call.
    fn vertex_radii(&self, vertices: VertexBufferRef) -> (u16, u16);

    /// The largest horizontal extent of the vertices (`func_800B2248`).
    fn max_horizontal_extent(&mut self, vertices: VertexBufferRef) -> i32;

    /// The bounds of the vertices (`func_800B2198`).
    fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3);

    /// The centre and radius of the vertices (`func_800B237C`).
    fn vertex_centre_and_radius(&mut self, vertices: VertexBufferRef) -> (Vec3, f32);
}

/// A list of vertices a model is drawn or posed from: a buffer of an
/// actor's vertex instance or the list of the model asset (the original's
/// pointer).
///
/// Provisional (as [`AssetRef`], Q-F13 of the stage F record): the unit that
/// implements [`ModelWorld`] over `bt_assets` gives it its form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertexBufferRef(pub u32);

/// A section of a model asset (the original's pointer); provisional as
/// [`VertexBufferRef`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModelSectionRef(pub u32);

/// A list of bone overrides of `bt_render::model::bone_overrides` (the
/// original's pointer); provisional as [`VertexBufferRef`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BoneOverridesRef(pub u32);

/// A sound script: ROM content (R-1.10), a place in the table of the sound
/// data the world loads at run time (O14). The interface plan's `SoundDesc`
/// is this type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SoundScriptRef(pub u16);

/// A particle script: ROM content, a place in the table the world loads (O14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ParticleScriptRef(pub u16);

/// What `func_800B25D8` recolours a vertex buffer from.
#[derive(Clone, Copy, Debug)]
pub enum RecolourSource<'a> {
    /// An asset of the cache (the marker's animation asset).
    Asset(AssetRef),
    /// The colours of an actor's palette.
    Colours(&'a [u32; 512]),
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

    /// The segment against the map's sections and layers; on a hit `to` is
    /// the hit point and `normal` the unit normal (`func_800BEF00`; 4b's
    /// name and types, `skip` is the mask of triangle flags the query
    /// ignores: the actors pass their collision filter).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// The volume of a territory group that holds a point, trying one volume
    /// first; -1 for none (`func_800CC338`; 4b's name).
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;

    /// The first territory group with a volume that holds a point; -1 for
    /// none (`func_800CBC3C`).
    fn territory_group_at(&mut self, position: &Vec3) -> i32;

    /// The three vertices of the triangle the last query hit
    /// (`func_800AAD28`).
    fn last_hit_vertices(&mut self) -> [Vec3; 3];

    /// The three vertex colours of that triangle, each float converted to a
    /// byte (`func_800AAAE0`).
    fn last_hit_colours(&mut self) -> [[u8; 4]; 3];

    /// The cubes with props among the 27 around a position (`func_800BE3F8`).
    fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;

    /// As [`cubes_around`](Self::cubes_around), then the outside cube if it
    /// has props (`func_800BE444`).
    fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;

    /// The range of a cube's node props (the cube's first two halfwords).
    fn node_range(&self, cube: CubeRef) -> PropRange;

    /// The range of a cube's node props, to change.
    fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;

    /// The range of a cube's props (the cube's last two halfwords).
    fn prop_range(&self, cube: CubeRef) -> PropRange;

    /// The range of a cube's props, to change.
    fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;

    /// The count of a cube's plain node props (`func_800BE5C4`; the grid's
    /// own byte for the outside cube).
    fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;

    /// The node prop with a placement number (`_gccubesearch_entrypoint_17`
    /// without a cube output).
    fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;

    /// The node prop with a placement number and its cube
    /// (`_gccubesearch_entrypoint_17` with the output).
    fn node_and_cube_by_placement(&mut self, placement: u32) -> Option<(NodePropRef, CubeRef)>;
}

/// Up-calls into `world::triggers`.
pub trait TriggerWorld {
    /// Lets a marker that has moved set off the triggers it touches. The
    /// original's `func_800CDFD0`.
    fn touch_triggers(&mut self, marker: MarkerId);
}

/// The registries of `bt_game` that hold hooks of markers (R-kinds; a look-up
/// like [`ActorWorld::kind_info`], logged by the adapters as the getter's
/// call). Group 3 of wave 4a registers the getters; 4c-4 registers the
/// player's (INTERFACE §15, F3, Q-g3-7).
pub trait HandlerWorld: ActorWorld {
    /// The table of collision handlers a getter hands out. The original
    /// calls the getter at the marker's +0x08.
    fn marker_handlers(&mut self, getter: HandlersRef) -> MarkerHandlers<Self>;

    /// The custom-hit table behind a marker's +0x0C.
    fn custom_hits(&mut self, table: CustomHitsRef) -> CustomHits<Self>;
}

/// The world of the units that animate actors (F2 of the interface plan):
/// the pool of controllers, which depends on the world's type and so is not
/// a field of [`Framework`] (R-generic).
pub trait AnimationWorld: ActorWorld + AnimationEvaluator {
    /// The pool of the actors' animation controllers.
    fn animations(&self) -> &ActorAnimations<Self>;

    /// The pool of the actors' animation controllers, to change.
    fn animations_mut(&mut self) -> &mut ActorAnimations<Self>;

    /// The actor array and the pool, to change both (the one combined
    /// accessor: the pool is not in [`Framework`]).
    fn actors_and_animations_mut(&mut self) -> (&mut Actors, &mut ActorAnimations<Self>);

    /// A kind's animation table (ROM content, loaded by `bt_game`).
    fn animation_table(&self, table: AnimationTableRef) -> &[AnimationEntry];
}

/// The queue of deferred calls, which holds hooks of the world's type
/// (R-generic): reached beside [`Framework`].
pub trait DeferredWorld: ActorWorld {
    /// The queue, to read.
    fn deferred(&self) -> &DeferredCalls<Self>;

    /// The queue, to change.
    #[doc(alias = "func_800A5D60")]
    fn deferred_mut(&mut self) -> &mut DeferredCalls<Self>;
}

/// Up-calls into `world::manager` (4b's `ManagerWorld`; 4b's names, INTERFACE
/// of 4b §5.2.3 rows 2 to 5).
pub trait ManagerWorld {
    /// The map of the world's block (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;

    /// Whether the current map's record has the options (the map table's
    /// test; `func_800EA068` with `_gcsectionDll_entrypoint_3`).
    fn map_has(&mut self, options: MapOptions) -> bool;

    /// The world's state (`func_800EA09C`).
    fn world_state(&mut self) -> WorldState;

    /// The level (`D_8012762C`).
    fn current_level(&mut self) -> LevelId;

    /// A map's record in the map table (`_gcsectionDll_entrypoint_2` and
    /// `_4`).
    fn map_record(&mut self, map: MapId) -> Option<MapRecordRef>;

    /// A map's level.
    fn map_level(&mut self, map: MapId) -> LevelId;

    /// Whether the current level has the features of `mask`: the level's
    /// feature word masked (`_gclevel_entrypoint_4`; 4b interface plan F39's
    /// `level_feature`).
    fn level_feature(&mut self, mask: i32) -> i32;

    /// Whether the current map has a lens flare (`_chlensflare_entrypoint_0`;
    /// `autospawn_snapshot.md` §5.3 puts it on the scene's trait, here it
    /// sits with the map's other queries).
    fn map_has_lens_flare(&mut self) -> bool;
}

/// Up-calls into `subsystems::collision`.
pub trait CollisionWorld {
    /// A segment against the geometry of the map's collision providers; on
    /// a hit `to` is the hit point and `normal` the normal
    /// (`func_800C6A7C`; 4b's name and types).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
}

/// Up-calls into `actors::player` (4c: `api`, `party`, `state_machine`,
/// `vitals`). `PlayerSlot` values travel as the original's `int` (O5).
/// The methods that only one unit's rest calls are that unit's to add.
pub trait PlayerWorld {
    /// The slot of the main player; [`PlayerSlot::NONE`] without one
    /// (`func_800F54E4`).
    fn main_player(&mut self) -> PlayerSlot;

    /// Where the main player is (`func_8008FE68`).
    fn player_position(&mut self) -> Vec3;

    /// Where the player of a slot is (`func_800F5A00`).
    fn player_position_of(&mut self, slot: PlayerSlot) -> Vec3;

    /// Whether the main player is in play, as the word the original hands
    /// out (`func_80090128`).
    fn main_player_present(&mut self) -> i32;

    /// Whether the actors may notice the main player, as the word the
    /// original hands out (`func_80090150`).
    fn main_player_noticeable(&mut self) -> i32;

    /// The main player's transformation (`func_8008FD48`).
    fn main_player_transformation(&mut self) -> i32;

    /// The main player's movement class, 0 to 0x10 (`func_8008FF6C`).
    fn main_player_movement_class(&mut self) -> i32;
}

/// Up-calls into `subsystems::progress`.
pub trait ProgressWorld {
    /// Whether a game flag is set (`func_800DA298`; false outside the six
    /// blocks).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// Sets a game flag (`func_800DA544`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// Clears a game flag (`func_800DA524`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
}

/// Up-calls into `subsystems::physics`.
pub trait PhysicsWorld {
    /// Makes a surface attachment (`func_800D88F8`).
    fn acquire_surface_attachment(&mut self) -> Option<SurfaceAttachmentId>;

    /// Releases a surface attachment (`func_800D8954`).
    fn release_surface_attachment(&mut self, attachment: SurfaceAttachmentId);

    /// Sets the bounce's spawn angle (`_chbounce_entrypoint_2`; P2-09).
    fn set_bounce_angle(&mut self, angle: f32);

    /// Whether the bounce is flying and younger than 1.2 seconds
    /// (`_chbounce_entrypoint_10`).
    fn bounce_is_fresh(&mut self) -> bool;

    /// Spawns an actor through the bounce (`_chbounce_entrypoint_6`).
    fn spawn_with_bounce(&mut self, actor_id: ActorId, position: &Vec3);
}

/// Up-calls into `collectibles`.
pub trait CollectiblesWorld {
    /// Registers the map's collectibles (`_gccollectDll_entrypoint_4`).
    fn register_map_collectibles(&mut self);

    /// How many of a category the player has collected (`func_800D035C`,
    /// `func_800D1A04`, `func_800D1864`).
    fn collected_count(&mut self, category: i32) -> i32;

    /// How many of an item the player has.
    fn item_count(&mut self, item: i32) -> i32;

    /// Sets the count of an item, showing it or not.
    fn set_item_count(&mut self, item: i32, count: u32, show: bool);
}

/// Up-calls into `subsystems::ui`.
pub trait UiWorld {
    /// Whether the intro text has been seen (`_gcintrotext_entrypoint_1`,
    /// `_chintrotext_entrypoint_2`).
    fn intro_text_seen(&mut self) -> bool;

    /// Spawns the intro text; whether it did.
    fn spawn_intro_text(&mut self, always: bool) -> bool;
}

/// Up-calls into `subsystems::minigame`.
pub trait MinigameWorld: Sized {
    /// Resumes the quiz (`_suquiz_entrypoint_27`).
    fn resume_quiz(&mut self);

    /// The deferred hook that starts the jiggy challenge
    /// (`_chjiggygamenew_entrypoint_1`, as a hook value: R-kinds).
    fn jiggy_challenge_hook(&self) -> super::deferred::DeferredHook<Self>;
}

/// Up-calls into `bt_audio::sfx` (R-lower, form 2; owner: group 1).
pub trait SoundWorld {
    /// Runs a script on a source (a new one for `None`), positional with a
    /// position; without a script the source is played (`func_800C4350`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;

    /// Plays a source (`func_800C3BDC`).
    fn play_source(&mut self, source: Option<SourceId>);

    /// Finishes a source (`func_800C2FDC`).
    fn finish_source(&mut self, source: SourceId);

    /// Sets a source's volume (`func_800C3058`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);

    /// Sets a source's pitch (`func_800C31DC`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);

    /// Sets a source's reverb (`func_800C32C4`).
    fn set_source_reverb(&mut self, source: Option<SourceId>, reverb: i32);

    /// Sets how a source is heard by the listener (`func_800C3418`).
    fn set_listener_mode(&mut self, source: Option<SourceId>, mode: ListenerMode);
}

/// Up-calls into `bt_render::particles` (R-lower, form 2; owner: group 1).
pub trait ParticleWorld {
    /// The emitter of a slot of the move group (`func_800B5BE4`).
    fn slot_emitter(&mut self, slot: u32) -> EmitterId;

    /// Sets the asset an emitter draws (`func_800BA3FC`).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);

    /// Runs a particle script (`func_800BABB8`; P2-06: the emitter's id).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
}

/// Up-calls into `bt_render::gfx` (R-lower, form 2; owner: group 1).
pub trait GfxWorld {
    /// Where the next matrix of the frame's pool goes (`func_800A7180` and
    /// the cursor of its matrix buffer).
    fn matrix_cursor(&mut self) -> MatrixSlot;
}

/// Up-calls into `bt_render::model` (all of it but `points`): the draw
/// entry's settings, bone matrices, bone overrides, vertex instances,
/// skinning, morphs and recolouring (R-lower, form 2; owner: group 1).
///
/// The mesh groups' kernels and visitors (`_glid_entrypoint_0` to `_2`,
/// P2-07) and the leaves' draw are 4d's and are added with their types.
pub trait ModelRenderWorld: PoseBuffers + Sized {
    /// Sets the draw's environment alpha (`func_800DF410`).
    fn set_env_alpha(&mut self, alpha: i32);

    /// Sets the pose variant of the next draw from the controller's current
    /// pose (`func_800DF41C`, `func_8008C27C`).
    fn set_bone_matrix_variant(&mut self, pose: Self::Buffer);

    /// Sets the draw distance (`func_800DF428`).
    fn set_draw_distance(&mut self, distance: f32);

    /// Turns the frustum test on or off (`func_800DF440`).
    fn set_frustum_test(&mut self, on: bool);

    /// Turns the distance fade on or off (`func_800DF470`).
    fn set_distance_fade(&mut self, on: bool);

    /// Sets the hook the draw calls before it draws, with an actor
    /// (`func_800DF47C`).
    fn set_pre_draw_hook(&mut self, hook: super::kind::ActorHook<Self>, actor: ActorIndex);

    /// Sets the hook the draw calls before it draws, with a player (P2-04;
    /// `func_800DF47C`).
    fn set_player_pre_draw_hook(&mut self, hook: fn(&mut Self, PlayerSlot), player: PlayerSlot);

    /// Sets the skin matrices (`func_800DF714`).
    fn set_skin_matrices(&mut self, matrices: Option<MatrixSlot>);

    /// Sets the packed vertices of an instance (`func_800DF720` with
    /// `func_80100AC4`).
    fn set_packed_vertices_of(&mut self, instance: InstanceId);

    /// Sets the bone matrices (`func_800DF72C` with `func_800AE080`).
    fn set_bone_matrices(&mut self, matrices: Option<BoneMatricesId>);

    /// Sets the point buffer (`func_800DF738`).
    fn set_point_buffer(&mut self, points: Option<ModelPointsHandle>);

    /// Sets a part selector (`func_800DF744`).
    fn set_part_selector(&mut self, part: i32, value: i32);

    /// Sets the animated-texture slot (`func_800DF7E8`).
    fn set_anim_texture_slot(&mut self, slot: u8);

    /// Overrides the model and its two radii (`func_800DF7F8`).
    fn set_model_override(&mut self, model: u16, first_radius: f32, second_radius: f32);

    /// Sets the vertex block (`func_800DF818`).
    fn set_vertex_block(&mut self, vertices: Option<VertexBufferRef>);

    /// Sets the render mode (`func_800DF830`).
    fn set_render_mode(&mut self, mode: u32);

    /// Draws a model (`func_800DE448`); whether it was drawn (not culled).
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        offset: Option<[f32; 2]>,
        model: Option<AssetRef>,
    ) -> bool;

    /// The lighting of the actor's model (`func_80106A98`).
    fn light_actor(&mut self, actor: ActorIndex, model: Option<AssetRef>);

    /// Makes a block of bone matrices (`func_800AE020`).
    fn new_bone_matrices(&mut self) -> Option<BoneMatricesId>;

    /// Frees a block of bone matrices (`func_800ADFE0`).
    fn free_bone_matrices(&mut self, matrices: BoneMatricesId);

    /// Resizes a block of bone matrices to a skeleton (`func_800ADD80`).
    fn resize_bone_matrices(&mut self, matrices: BoneMatricesId, skeleton: ModelSectionRef);

    /// The number of matrices of a block, 1 without one (`func_800AE0E8`:
    /// no block counts as one matrix). The pointer form `func_800AE0D0`,
    /// which answers 0 for no block, is not this method.
    fn bone_matrix_count(&mut self, matrices: Option<BoneMatricesId>) -> i32;

    /// The matrices of the draw settings' slot from a pose (`func_800AE160`,
    /// `func_800DF330`).
    fn update_settings_matrices(&mut self, skeleton: Option<ModelSectionRef>, pose: Self::Buffer);

    /// Copies the matrices into the frame's matrix pool (`func_800AE598`).
    fn copy_bone_matrices_to_pool(&mut self, matrices: BoneMatricesId);

    /// A bone's position (`func_800AE630`).
    fn bone_position(
        &mut self,
        matrices: Option<BoneMatricesId>,
        skeleton: Option<ModelSectionRef>,
        bone: i32,
    ) -> Option<Vec3>;

    /// A bone's matrix, pushed on the matrix stack (`func_800ADE2C`;
    /// `func_80019AA0` runs in the port).
    fn bone_matrix(&mut self, matrices: Option<BoneMatricesId>, bone: i32) -> Mat4;

    /// The block's list of bone overrides (`func_800AE6BC`).
    fn bone_overrides(&mut self, matrices: Option<BoneMatricesId>) -> Option<BoneOverridesRef>;

    /// A new list of bone overrides of a capacity, set on the matrices
    /// (`func_800E09B8`, then `func_800AE6FC`).
    fn new_bone_overrides(&mut self, matrices: BoneMatricesId, capacity: i32) -> BoneOverridesRef;

    /// Resets a list of bone overrides (`func_800E0ACC`).
    fn reset_bone_overrides(&mut self, overrides: BoneOverridesRef);

    /// Sets a list's weight (`func_800E0AF0`).
    fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32);

    /// Adds an override of a bone (`func_800E0AFC` for a rotation,
    /// `func_800E0B8C` for a scale, `func_800E0C20` for a translation).
    fn add_bone_override(
        &mut self,
        overrides: Option<BoneOverridesRef>,
        kind: OverrideKind,
        bone: u8,
        weight: f32,
        value: Vec3,
    );

    /// Makes a vertex instance (`func_80100D24`).
    fn create_vertex_instance(
        &mut self,
        model: Option<AssetRef>,
        model_id: u16,
        copies: i32,
        with_variant: bool,
        animation_id: u16,
        tint: Option<&IntRgb>,
    ) -> Option<InstanceId>;

    /// Releases a vertex instance (`func_80100E18`).
    fn release_vertex_instance(&mut self, instance: InstanceId);

    /// A buffer of an instance (`func_80100A74`).
    fn instance_buffer(
        &mut self,
        instance: Option<InstanceId>,
        buffer: u32,
    ) -> Option<VertexBufferRef>;

    /// Regenerates the instance's variant from the colours
    /// (`func_80100F0C`).
    fn regenerate_variant(&mut self, instance: InstanceId, colours: &[u32; 512]);

    /// Poses a vertex buffer by the settings' matrices
    /// (`_dbanim_entrypoint_0`).
    fn pose_vertices(
        &mut self,
        skinning: Option<ModelSectionRef>,
        vertices: Option<VertexBufferRef>,
    );

    /// Applies the morph weights (`_dbmorph_entrypoint_3`).
    fn apply_morph_weights(
        &mut self,
        morphs: Option<ModelSectionRef>,
        vertices: VertexBufferRef,
        source: VertexBufferRef,
        enabled: u8,
        weights: &[f32],
    );

    /// Transforms the morphed vertices by the bone matrices
    /// (`_dbmorph_entrypoint_4`).
    fn transform_morphed_vertices(
        &mut self,
        morphs: Option<ModelSectionRef>,
        vertices: VertexBufferRef,
        source: VertexBufferRef,
        enabled: u8,
        matrices: Option<BoneMatricesId>,
    );

    /// Recolours a vertex buffer from a palette or an animation asset
    /// (`func_800B25D8`).
    fn recolour_vertices(
        &mut self,
        vertices: Option<VertexBufferRef>,
        source: VertexBufferRef,
        colours: RecolourSource<'_>,
    );
}
