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
//!
//! **Step R-D** (wave 4a, decision D-4a-5) declared here every method of the
//! service traits that the fourteen rests of 4a call and K0 and K1 had not
//! needed, so that no rest adds to this file: the cube grid's searches, the
//! territory getters, the draw lists, the player's roster and controls, the
//! pads, the carry slots and the three lower-crate traits [`SpriteWorld`],
//! [`LightingWorld`] and [`MusicWorld`]. Each new method's doc names its
//! original and the plan it comes from; 4b's interface plan gives the names
//! of what 4b's modules own (`world::scene`, `world::spatial`,
//! `subsystems::{camera, cheats, collision, dialog, physics}`, `session`).
//! The new traits of 4b's modules, [`DialogWorld`] and [`CheatWorld`], are in
//! the root files of those modules, with their provisional types. Every
//! method is required; the test worlds of the crate and the adapters of
//! `port_tests` get them from the stub macros (`test_stubs.rs`,
//! `framework_stubs.rs`), which a rest replaces with a real body where its
//! test needs one.
//!
//! [`DialogWorld`]: crate::subsystems::dialog::DialogWorld
//! [`CheatWorld`]: crate::subsystems::cheats::CheatWorld

use super::animation::ActorAnimations;
use super::animation::AnimationEntry;
use super::array::{ActorCursor, ActorIndex, Actors};
use super::components::BoneMatricesId;
use super::deferred::DeferredCalls;
use super::floor::FloorRecords;
use super::handlers::MarkerHandlers;
use super::kind::{ActorId, ActorInfo, AnimationTableRef, KindRef};
use super::kit::custom_hits::{CustomHits, CustomHitsRef};
use super::markers::{HandlersRef, MarkerId, Markers};
use super::messages::{Message, MessageReplies};
use super::player_sense::PlayerSense;
use super::population::Population;
use super::props::{CubePropRef, CubeProps};
use super::respawn::RespawnRecords;
use super::state::{BodyState, KitState};
use crate::actors::player::PlayerSlot;
use crate::world::manager::MapId;
use bt_assets::anim::AnimationSettings;
use bt_assets::model::{Section, VertexList};
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::color::IntRgb;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_core::time::{FrameCounter, FramePacing, FrameThrottle, FrameTime, TimedQueue};
use bt_input::controller::{InputState, Rumble};
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers};
use bt_render::camera::current::MatrixSlot;
use bt_render::effects::underwater::UnderwaterView;
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;
use bt_render::model::actor_lighting::ActorLighting;
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::model::points::ModelPoints;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;
use bt_render::occlusion::{ProbeMode, ProbeResult};
use bt_render::particles::manager::EmitterId;

// Re-exports of the service traits that wave 4b's step K0-D moved into the
// root files of the modules they call into (INTERFACE 5.2.3 row 1, Q-4b-2):
// 4a's imports keep compiling. `SpatialWorld` is the three traits of
// `world::spatial` together (Q-4b-4); `PhysicsWorld` is gone (the bridge:
// its one method is `PhysicsWorld::update_bounce`).
pub use crate::subsystems::camera::{CameraWorld, ViewWorld};
pub use crate::subsystems::collision::CollisionWorld;
pub use crate::subsystems::cutscene::CutsceneWorld;
pub use crate::subsystems::paths::PathWorld;
pub use crate::subsystems::physics::PhysicsWorld;
pub use crate::subsystems::progress::ProgressWorld;
pub use crate::subsystems::ui::UiWorld;
pub use crate::world::manager::ManagerWorld;
pub use crate::world::mesh_fx::MeshFxWorld;
pub use crate::world::scene::SceneWorld;
pub use crate::world::spatial::{CubeRef, GeometryWorld, GridWorld, SpatialWorld, ZoneWorld};
pub use crate::world::triggers::TriggerWorld;

/// Up-calls into `actors::framework` from the core's other modules (4b's
/// F40, R-reach, INTERFACE 5.2.2): the framework's functions that take the
/// world and have further bounds. The framework's state and the functions
/// whose only bound is [`ActorWorld`] are called directly. Each method has
/// the signature of the 4a function without the world; the five here are the
/// ones two 4b groups share, the others are added by the one group that calls
/// them (R-up).
pub trait FrameworkWorld {
    /// The model of a marker, when it is in the cache (`func_80103AA0`).
    fn cached_model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;

    /// The vertices an actor draws a model with (`func_80103CDC`).
    fn vertices_for(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
    ) -> Option<VertexBufferRef>;

    /// The centre of an actor's model (`func_80103DFC`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// The radius and the centre of a marker's bounds (`func_800EC75C`).
    fn marker_bounds(&mut self, marker: MarkerId) -> (f32, Vec3);

    /// Releases the stale resources of up to ten actors, or of all
    /// (`func_800FFD10`; `ten_at_most` is the original's argument).
    fn release_stale_resources(&mut self, ten_at_most: bool);

    /// Sends a message with an argument to every actor
    /// (`func_80101238`; `subsystems::progress`'s "ability learned"
    /// announcement, `g4/progress.md` F7).
    fn broadcast_message(&mut self, message: Message, argument: i32);

    /// The other vertex buffer an actor draws a model with (`func_80103D00`;
    /// `g4/mesh_fx.md` C2, step `rest_mesh_fx_a`, D-4b-5; owner: 4a group 1).
    fn other_vertices_for(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
    ) -> Option<VertexBufferRef>;

    /// Releases an actor's resources (`func_8010381C`; as
    /// [`FrameworkWorld::other_vertices_for`]).
    fn release_resources(&mut self, actor: ActorIndex);

    /// The points an actor offers as targets: the reply to message 0xA2
    /// (`func_8010108C` with the message, then `func_80101080`'s pointer
    /// register as a list of as many points as the reply counts); empty when
    /// the actor answers 0 or less (or takes no messages, answer -1). One
    /// method for both calls (INTERFACE 5.1, one method per callee: the second
    /// only fetches what the first prepared; the reply registers of 4a hold no
    /// list of points). `g2/collision_volumes.md` F22 and F23, step
    /// `rest_collision_volumes`, D-4b-5; owner: 4a group 1.
    fn target_points(&mut self, actor: ActorIndex) -> Vec<Vec3>;

    /// Tells the handlers of a marker of a contact with another marker
    /// (`func_800EB210`, [`dispatch_contact`](super::handlers::dispatch_contact);
    /// the original's third argument is the slot). `g2/collision_volumes.md`
    /// F17 and F20, step `rest_collision_volumes`, D-4b-5; owner: 4a group 3.
    fn dispatch_contact(
        &mut self,
        marker: MarkerId,
        other: Option<MarkerId>,
        slot: super::handlers::ContactSlot,
    );

    /// A frame of the world's objects (`func_800E97C0`,
    /// `props::update_world_objects`; `g1/manager.md` F11, D-4b-5). Owner: 4a
    /// group 2.
    fn update_world_objects(&mut self);

    /// The end of a frame of the actor framework (`func_800FFBEC`,
    /// `manager::finish_frame`; `g1/manager.md` F11, D-4b-5). Owner: stage F.
    fn finish_frame(&mut self);

    /// Spawns what the map's population holds back until the map is loaded
    /// (`func_800A5C94`, `population::spawn_after_load`; `g1/manager.md` F20,
    /// D-4b-5). Owner: 4a group 2.
    fn spawn_after_load(&mut self);

    /// Sets the population's switch for the spawn after a load
    /// (`func_800A5CF0`, `Population::set_spawn_after_load`; `g1/manager.md`
    /// F20, D-4b-5). Owner: 4a group 2.
    fn set_spawn_after_load(&mut self, value: i32);

    /// Frees the world's objects of the map that ends (`func_800E96E0`,
    /// `props::reset_world_objects`; `g1/manager.md` F18, D-4b-5). Owner: 4a
    /// group 2.
    fn reset_world_objects(&mut self);

    /// Whether a marker is still in use (`func_801069A4`;
    /// `Actors::holds_marker` with the markers). Added by
    /// `subsystems::cutscene` (D-4b-5; `g4/progress.md` names it).
    fn marker_alive(&mut self, marker: MarkerId) -> bool;

    /// Sends a message with an argument to the actor of a marker
    /// (`func_8010114C`; `messages::send_to_marker`) and answers the reply.
    /// Added by `subsystems::cutscene` (D-4b-5; `g4/progress.md` names it).
    fn send_message(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;

    /// Fills the scene's draw lists with the props of the actors
    /// (`func_8010A874`, `draw::collect_actors_for_draw`; `g1/spatial_grid.md`
    /// F16 and `g1/manager.md` F22, D-4b-5). The port's function takes no
    /// list (the original's argument is a parameter its callee never reads,
    /// a \[D\] of the decompilation), so the concrete world drops the one
    /// it is given. Owner: 4a group 3.
    fn fill_draw_lists_with_actors(&mut self, list: &mut DisplayList);

    /// Measures an actor's model once: its radii, extents and centre
    /// (`func_80103328`, [`measure_model`](super::metrics::measure_model)).
    /// `g2/collision.md` C11 and C12 (the cube props' queries and the bounds
    /// test), step `rest_collision_core`, D-4b-5; owner: 4a group 1.
    fn measure_model(&mut self, actor: ActorIndex);

    /// Gives an actor the resources its kind needs: model, vertex instance,
    /// components (`func_80103508`,
    /// [`acquire_resources`](super::resources::acquire_resources)).
    /// `g2/collision.md` C11, as [`FrameworkWorld::measure_model`]; owner: 4a
    /// group 1.
    fn acquire_resources(&mut self, actor: ActorIndex);

    /// The model asset of a marker, loaded and made ready, with the actor's
    /// resources acquired (`func_801039E4`,
    /// [`model_of`](super::model::model_of)); `None` for a marker without a
    /// model. `g2/collision.md` C11, as [`FrameworkWorld::measure_model`];
    /// owner: 4a group 1.
    fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;

    /// The radius and the centre of the sphere a shot at an actor aims at
    /// (`_subaddiecustomhits_entrypoint_5`,
    /// [`target_sphere`](super::kit::custom_hits::target_sphere)): the
    /// marker's bounds for a prop that is not a model, else the actor's
    /// position and its model's radius times its scale times 1.15.
    /// `g2/collision.md` C14 and C15 (the marker searches), as
    /// [`FrameworkWorld::measure_model`]; owner: 4a group 3.
    fn custom_hit_bounds(&mut self, actor: ActorIndex) -> (f32, Vec3);

    /// Draws a marker's actor (`func_800EC7D4`, `markers::draw_actor`;
    /// `g1/scene_draw.md` F3, D-4b-5). Owner: stage F.
    fn draw_actor(&mut self, marker: MarkerId, list: &mut DisplayList);

    /// The vertex list an actor is drawn from (`func_80103C94`,
    /// [`vertices_of`](super::vertices::vertices_of)), as a copy of the list
    /// its handle names: the carry code reads three vertices of it while it
    /// holds the world's matrix stack and the physics state, which a borrow of
    /// the list would block. `None` without a model. `g2/physics.md` F14 and
    /// F15, step `rest_physics`, D-4b-5; owner: 4a group 1.
    fn vertex_list_of(&mut self, actor: ActorIndex) -> Option<VertexList>;
}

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

    /// The pads (`bt_input`; state of a lower crate, called directly: the
    /// pad's stick, hold counts and buttons that `kit::joy` and `kit::talk`
    /// read). Step R-D, `g3/damage_targets.md` §0.2 (F3, Q-g3-16).
    fn input(&self) -> &InputState;

    /// The rumble requests of the pads (`bt_input`), to change (`kit::joy`).
    /// Step R-D, `g3/damage_targets.md` §0.2.
    fn rumble_mut(&mut self) -> &mut Rumble;

    /// The frame-count throttle (`bt_core::time`, `func_800C718C` advances
    /// it; `g1/manager.md` F11, Q-4b1-3, D-4b-5).
    fn frame_throttle_mut(&mut self) -> &mut FrameThrottle;

    /// The frame pacing (`bt_core::time`, `func_80015178` sets its minimum;
    /// `g1/manager.md` F31a, D-4b-5).
    fn frame_pacing_mut(&mut self) -> &mut FramePacing;

    /// Ages the pose buffers of the animation controllers by a frame
    /// (`func_8008B850`, the pose cache's step; `g1/manager.md` F11, Q-4b1-3,
    /// D-4b-5).
    fn age_pose_buffers(&mut self);

    /// Releases the pose buffers that no controller uses (`func_8008B768`,
    /// the pose cache's step; `g1/manager.md` F19, Q-4b1-3, D-4b-5).
    fn release_pose_buffers(&mut self);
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

    /// Whether the cache holds the asset of an id: the model's test
    /// (`func_800D6C34`; the original's `func_800D73CC` is
    /// [`asset_in_cache`](Self::asset_in_cache), a second function with the
    /// same meaning that the oracle tells apart by name). Step R-D,
    /// `g1/animation.md` §5.1, `g1/model_draw.md` C12.
    fn asset_cached(&mut self, id: u16) -> bool;

    /// The format flags of a sprite asset (`func_800AF5A8`). Step R-D,
    /// `g1/presentation.md` C39.
    fn sprite_format_flags(&mut self, sprite: Option<AssetRef>) -> u32;

    /// The position of a joint in the model's bind pose
    /// (`_dbskeleton_entrypoint_2`). Step R-D, `g1/presentation.md` C41.
    fn joint_position(&mut self, skeleton: ModelSectionRef, bone: i32) -> Option<Vec3>;

    /// The 0x800 bytes of a palette asset as 512 colours: data of the asset,
    /// not a call. Step R-D, `g1/animation.md` §5.1, `g1/presentation.md`
    /// F53.
    fn palette_colours(&self, palette: AssetRef) -> [u32; 512];

    /// Carries out every queued release of the cache (`func_800D58CC`,
    /// `bt_assets::cache::SlotTable::flush_all_deferred`). Added by
    /// `subsystems::ui` (D-4b-5).
    fn release_deferred_assets(&mut self);

    /// The cache's collection of the assets nothing uses, by age
    /// (`func_800D6E54`, `bt_assets::cache::AssetCache::collect_garbage`);
    /// `pass` is the original's argument. Added by `subsystems::ui`
    /// (D-4b-5).
    fn collect_unused_assets(&mut self, pass: i32);

    /// The hit volumes of a model: the typed view of the hit section that
    /// `func_800B2824` finds ([`model_has_hit_volumes`](Self::model_has_hit_volumes)),
    /// data of the asset, not a call. Panics for a model without the section
    /// (the original reads through its NULL pointer). `g2/collision_volumes.md`
    /// F8 (T3), step `rest_collision_volumes`, D-4b-5; owner: `bt_assets::model`
    /// (P3-24).
    fn hit_volumes(
        &self,
        model: AssetRef,
    ) -> crate::subsystems::collision::hit_volumes::ModelHitVolumes;

    /// Empties the asset cache but for the resident assets (`func_800D6C64`;
    /// `g1/manager.md` F19, D-4b-5).
    fn evict_assets(&mut self);

    /// Whether a vertex-effect section holds a record of an id
    /// (`_dbvpl_entrypoint_0`, `bt_assets::model`'s vertex-effect section;
    /// `g1/scene_map.md` C26, `g1/manager.md` §5, D-4b-5). The section is the
    /// layer's own word as it is: the original is given NULL only in a state
    /// the game does not make (a layer with vertex effects has the section
    /// they were made from).
    fn vertex_effect_record_exists(&mut self, section: Option<ModelSectionRef>, id: i32) -> bool;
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

/// A set of mesh groups of `bt_render::model::mesh_groups` (the original's
/// pointer): the key of a model's mesh effects. Provisional as
/// [`VertexBufferRef`] (wave 4b's step K0-D; `g1/scene_map.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshGroupsRef(pub u32);

/// A grid of the map's point lights over a layer, of
/// `bt_render::lighting::map_point_lights` (the original's pointer).
/// Provisional as [`VertexBufferRef`] (wave 4b's step K0-D).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointLightGridRef(pub u32);

/// A model's texture block as the draw settings take it (the original's
/// pointer). Provisional as [`VertexBufferRef`] (wave 4b's step K0-D).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureBlockRef(pub u32);

/// A zone set of `bt_render::model::zones` (the original's pointer).
/// Provisional as [`VertexBufferRef`] (wave 4b's step K0-D).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ZoneSetRef(pub u32);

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

/// What a pool function of the props is about to do to a cube's range of
/// props: [`GridWorld::prop_range_change`] tells the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropChange {
    /// A prop is pushed onto the range ([`new_marker_prop`](super::props::storage::new_marker_prop)).
    Push,
    /// The prop is taken out of the range ([`remove_prop`](super::props::storage::remove_prop)).
    Take(CubePropRef),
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

// The player's service traits live in the root files of the modules they call into (Q-4b-2,
// 4c INTERFACE §5.2.1); the framework's bounds keep naming them from here.
pub use crate::actors::player::abilities::AbilitiesWorld;
pub use crate::actors::player::api::PlayerWorld;
pub use crate::actors::player::appearance::AppearanceWorld;
pub use crate::actors::player::collision::PlayerCollisionWorld;
pub use crate::actors::player::effects::PlayerEffectsWorld;
pub use crate::actors::player::input::PlayerInputWorld;
pub use crate::actors::player::lifecycle::LifecycleWorld;
pub use crate::actors::player::movement::MovementWorld;
pub use crate::actors::player::party::PartyWorld;
pub use crate::actors::player::state_machine::StateMachineWorld;
pub use crate::actors::player::vitals::VitalsWorld;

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

    /// The counter an item id is counted in (`func_800D1B34`). Step R-D,
    /// `g3/talk_control.md` C19.
    fn item_counter(&mut self, item: i32) -> i32;

    /// Adds to a counter (`func_800D175C`). Step R-D, `g3/talk_control.md`
    /// C19.
    fn add_to_counter(&mut self, counter: i32, amount: i32);

    /// Switches an item's infinite flag (`func_800D192C`). `g4/cheats.md`
    /// C4, step `rest_cheats`, D-4b-5; owner: `bt_game::collectibles`.
    fn set_infinite(&mut self, item: i32, on: i32);

    /// Sets an item's capacity (`-2`: unlimited) and whether it is on
    /// (`func_800D1960`). Same step; same owner.
    fn set_capacity(&mut self, item: i32, capacity: i32, on: i32);

    /// An item's base capacity (`func_800D1ACC`). Same step; same owner.
    fn base_capacity(&mut self, item: i32) -> i32;
}

/// Up-calls into `subsystems::minigame`.
pub trait MinigameWorld: Sized {
    /// Resumes the quiz (`_suquiz_entrypoint_27`).
    fn resume_quiz(&mut self);

    /// The deferred hook that starts the jiggy challenge
    /// (`_chjiggygamenew_entrypoint_1`, as a hook value: R-kinds).
    fn jiggy_challenge_hook(&self) -> super::deferred::DeferredHook<Self>;

    /// The Pot o' Gold lamp was touched by a marker
    /// (`_chpotogoldgame_entrypoint_2`, an enter handler of the trigger
    /// tables; owner: wave 5's minigame). `g1/triggers.md` (the enter trigger
    /// `PotOGoldLamp`), step `rest_triggers`, D-4b-5.
    fn pot_o_gold_lamp_touched(&mut self, node: super::props::NodePropRef, marker: MarkerId);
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

    /// Frees the sound channels that finished (`func_8010D7EC`;
    /// `g1/manager.md` F11, D-4b-5). Owner: `bt_audio::sfx`.
    fn free_finished_channels(&mut self);

    /// Frees the sound sources that finished (`func_800C2AB8`;
    /// `g1/manager.md` F19, D-4b-5). Owner: `bt_audio::sfx`.
    fn free_finished_sources(&mut self);

    /// Sets the sound effects' reverb: an offset and a scale
    /// (`func_800C4308`; `g1/manager.md` F26 and F31c, D-4b-5). Owner:
    /// `bt_audio::sfx`.
    fn set_reverb_settings(&mut self, offset: f32, scale: f32);
    /// Allocates a source; [`SourceId::NONE`] when the pool is full
    /// (`func_800C2E04`; `g4/mesh_fx.md` C5, step `rest_mesh_fx_b`, D-4b-5; owner:
    /// group 1 of 4a).
    fn allocate_source(&mut self) -> SourceId;

    /// Sets a source's sound (`func_800C301C`; as
    /// [`SoundWorld::allocate_source`]).
    fn set_source_sound(&mut self, source: SourceId, sound: i32);

    /// Sets a source's release policy, by the bits of
    /// `bt_audio::sfx::ReleasePolicy` (`func_800C330C`; as
    /// [`SoundWorld::allocate_source`]).
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);

    /// A source's volume (`func_800C3920`; 0 for none; as
    /// [`SoundWorld::allocate_source`]).
    fn source_volume(&mut self, source: SourceId) -> i16;

    /// A source's pitch (`func_800C395C`; 1 for none; as
    /// [`SoundWorld::allocate_source`]).
    fn source_pitch(&mut self, source: SourceId) -> f32;

    /// Plays a sound at a pitch and volume, whatever the listener
    /// (`func_800C3FF0`, `bt_audio::sfx`'s
    /// `Sfx::play_with_pitch_and_volume_unaffected`; `sound`, `pitch`,
    /// `volume` are its arguments, in its order). Added by
    /// `subsystems::cutscene` (D-4b-5; `g4/progress.md` names it).
    fn play_sound_with_value(&mut self, sound: i32, value: f32, volume: i32);

    /// Plays a positional sound unless the listener is `far` or more away
    /// (`func_800C4244`, `bt_audio::sfx`'s `Sfx::play_positional` with the
    /// listener mode 0). Added by `subsystems::cutscene` (D-4b-5;
    /// `g4/progress.md` names it).
    fn play_positional_sound(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );

    /// Sets the sound the next script plays by default
    /// (`func_800C4B7C`, `bt_audio::sfx`'s `SoundSources::set_default_sound`).
    /// Added by the wave-5 pre-step PS-2 (D-W5-19) with the methods below, up
    /// to [`SoundWorld::stop_source`].
    fn set_default_sound(&mut self, sound: u32);

    /// Sets the volume the next script plays at by default (`func_800C4B70`,
    /// `SoundSources::set_default_volume`).
    fn set_default_volume(&mut self, volume: i32);

    /// Sets the pitch the next script plays at by default (`func_800C4B64`,
    /// `SoundSources::set_default_pitch`).
    fn set_default_pitch(&mut self, pitch: f32);

    /// Plays sound `index` of the sound list (`gcaudiolist_entrypoint_0`,
    /// `bt_audio::sfx::sound_list::SoundList::play`).
    fn play_sound_list(&mut self, index: i32);

    /// Plays a sound at a pitch and volume, muffled underwater
    /// (`func_800C3FC0`, `SoundSources::play_with_pitch_and_volume`; the
    /// listener mode 2). [`SoundWorld::play_sound_with_value`] is the same
    /// call whatever the listener.
    fn play_sound_with_pitch_and_volume(&mut self, sound: i32, pitch: f32, volume: i32);

    /// Plays the sound of a packed word, muffled underwater (`func_800C3F48`,
    /// `SoundSources::play_packed`): the sound in bits 0 to 10, the volume
    /// in bits 11 to 20, the pitch in 1/1024 in bits 21 to 31.
    fn play_packed_sound(&mut self, packed: u32);

    /// Plays a packed sound at a position, muffled underwater, unless the
    /// listener is farther than the far distance (`func_800C4140`,
    /// `SoundSources::play_packed_positional`): `packed_distances` holds the
    /// near distance in its low 16 bits and the far one in its high 16.
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );

    /// Runs a script on a new source and plays it, positional with a position
    /// (`func_800C4AF0`, `SoundSources::play_script`).
    fn play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>);

    /// Plays a positional sound unless the listener is `far` or more away,
    /// with the listener mode 1: muffled above water (`func_800C4208`,
    /// `SoundSources::play_positional`; [`SoundWorld::play_positional_sound`]
    /// is mode 0).
    fn play_positional_sound_muffled(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );

    /// [`SoundWorld::play_positional_sound_muffled`] with the listener mode 2:
    /// muffled underwater (`func_800C4104`).
    fn play_positional_sound_muffled_underwater(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );

    /// Sets a source's position, makes it positional and records the map it is
    /// on (`func_800C35E8`, `SoundSources::set_position`).
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);

    /// Sets the distances of full volume and of silence of a source and makes
    /// it positional (`func_800C3584`, `SoundSources::set_audible_range`).
    fn set_source_audible_range(&mut self, source: SourceId, near: f32, far: f32);

    /// Stops a source's voice and runs its stop callback (`func_800C3CE8`,
    /// `SoundSources::stop`).
    fn stop_source(&mut self, source: SourceId);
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

    /// A frame of the weather's particles (`func_800B7E38`; `g1/manager.md`
    /// F11, D-4b-5). Owner: `bt_render::particles`.
    fn update_weather(&mut self);

    /// A frame of the shared emitters (`func_800B592C`; `g1/manager.md` F11,
    /// D-4b-5).
    fn update_shared_emitters(&mut self);

    /// A frame of the emitters (`func_800B50F0`; `g1/manager.md` F11,
    /// D-4b-5).
    fn update_emitters(&mut self);
    /// A new emitter with room for `capacity` particles (`func_800B53A4`,
    /// `EmitterManager::add`). The original's second argument, which two
    /// callers pass, is not read. `g4/effects.md` F148, F150, D-4b-5.
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;

    /// The emitter of the debris slot of a kind, 0 to 2 (`func_800B56D0` of
    /// `D_80127F00[kind]`, `SharedEmitterCache::emitter`). `g4/effects.md`
    /// F145, D-4b-5.
    fn debris_emitter(&mut self, kind: u8) -> EmitterId;

    /// A particle script run at a point with a count (`func_800BBCB8`,
    /// `create_from_script`). `g4/effects.md` F143, F146, D-4b-5.
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Spawns particles of an emitter (`func_800BA22C`, `Emitter::spawn`).
    /// `g4/effects.md` F144, F145, D-4b-5.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);

    /// One setter of an emitter (the `Emitter` setters `func_800BA594` and
    /// the others of [`EmitterSetting`]). `g4/effects.md` F144, F145, D-4b-5.
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);

    /// Draws the emitters of the second pass (`func_800B525C`;
    /// `g1/scene_draw.md` F1, D-4b-5).
    fn draw_emitters_second_pass(&mut self, list: &mut DisplayList);

    /// Draws the emitters of the first pass (`func_800B52EC`;
    /// `g1/scene_draw.md` F1, D-4b-5).
    fn draw_emitters_first_pass(&mut self, list: &mut DisplayList);

    /// Draws the weather (`func_800B7BB0`; the display list is the frame's,
    /// which the original asks for itself; `g1/scene_draw.md` F1, D-4b-5).
    fn draw_weather(&mut self);
}

/// One setter call of `bt_render::particles::emitter::Emitter`, named after
/// the setter it forwards to (`g4/effects.md`, D-4b-5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EmitterSetting {
    /// `func_800BA594`, `set_fade`.
    Fade(f32, f32),
    /// `func_800BA75C`, `set_origin`.
    Origin(Vec3),
    /// `func_800BA930`, `set_velocity_box`.
    VelocityBox([i16; 3], [i16; 3]),
    /// `func_800BA994`, `set_velocity_cone`.
    VelocityCone(bt_render::particles::emitter::VelocityCone),
    /// `func_800BAB80`, `set_color`.
    Color(bt_core::math::color::Rgba8),
    /// `func_800BA5A8`, `set_flags`.
    Flags(u32),
    /// `func_800BA8F8`, `set_lifetime_range`.
    LifetimeRange(f32, f32),
    /// `func_800BA7C4`, `set_start_size_range`.
    StartSizeRange(f32, f32),
    /// `func_800BA7FC`, `set_end_size_range`.
    EndSizeRange(f32, f32),
    /// `func_800BA5BC`, `set_frame_rate_range`.
    FrameRateRange(f32, f32),
    /// `func_800BA5B0`, `set_initial_frame_range`.
    InitialFrameRange(i32, i32),
}

/// Up-calls into `bt_render::gfx` (R-lower, form 2; owner: group 1).
pub trait GfxWorld {
    /// Where the next matrix of the frame's pool goes (`func_800A7180` and
    /// the cursor of its matrix buffer).
    fn matrix_cursor(&mut self) -> MatrixSlot;

    /// The view bound to a pane of the split screen, `None` for a pane
    /// without one (`func_800A8984`, `SplitScreen::view`). Step K0-D-b,
    /// `g3/views.md` F22 (`view_is_shown`).
    fn pane_view(&mut self, pane: i32) -> Option<ViewHandle>;

    /// Puts a pane into use (`func_800A877C`, `SplitScreen::add_pane`; the
    /// original's result, always 1, is read by no caller). Step
    /// `rest_camera_views_b` (D-4b-5), `g3/views.md` F11, F15.
    fn open_pane(&mut self, pane: i32);

    /// Takes a pane out of use (`func_800A87FC`, `SplitScreen::remove_pane`;
    /// the original's result is read by no caller). Step
    /// `rest_camera_views_b` (D-4b-5), `g3/views.md` F14.
    fn close_pane(&mut self, pane: i32);

    /// Binds a view to a pane (`func_800A88C4`, `SplitScreen::bind_view`; the
    /// view that was bound before is read by no caller). Step
    /// `rest_camera_views_b` (D-4b-5), `g3/views.md` F16, F17.
    fn bind_pane_view(&mut self, pane: i32, view: ViewHandle);

    /// Unbinds the view of a pane (`func_800A8948`, `SplitScreen::unbind_view`;
    /// the view that was bound is read by no caller). Step
    /// `rest_camera_views_b` (D-4b-5), `g3/views.md` F18.
    fn unbind_pane_view(&mut self, pane: i32);
}

/// Up-calls into `bt_render::occlusion` (R-lower, form 2; the owner is 4b's
/// group 3, whose camera collision registers four probes). Step K0-D-b
/// (D-4b-4): the five methods the camera's collision component calls
/// (`g3/collision.md` F5, F6, F15). A probe is named by the handle the
/// registration hands out.
pub trait OcclusionWorld {
    /// Registers a probe and gives its handle (`func_800E8714`,
    /// `OcclusionProbes::register`). `g3/collision.md` F5.
    fn register_probe(&mut self, mode: ProbeMode) -> u8;

    /// Sets the tolerance of a probe (`func_800E8870`,
    /// `OcclusionProbes::set_tolerance`). `g3/collision.md` F5.
    fn set_probe_tolerance(&mut self, handle: u8, tolerance: f32);

    /// Removes a probe (`func_800E87E0`, `OcclusionProbes::unregister`).
    /// `g3/collision.md` F6.
    fn unregister_probe(&mut self, handle: u8);

    /// Sets the position of a probe (`func_800E8830`,
    /// `OcclusionProbes::set_position`). `g3/collision.md` F15.
    fn set_probe_position(&mut self, handle: u8, position: &Vec3);

    /// The visibility of a probe on the screen of a pane, with the screen
    /// position and the hit position (`func_800E8918`,
    /// `OcclusionProbes::visibility`). `g3/collision.md` F15.
    fn probe_visibility(&mut self, handle: u8, pane: i32) -> ProbeResult;
}

/// Up-calls into `bt_render::effects::underwater` (R-lower, form 2; the
/// owner is 4b's group 3). Step K0-D-b (D-4b-4): the two functions the
/// camera's controller calls on the underwater state of a camera
/// (`g3/controller.md` F6, F28).
pub trait UnderwaterWorld {
    /// Covers the screen with the tint of the map while the camera is under
    /// the water (`func_80114FA4`, `UnderwaterView::draw_tint`).
    fn draw_underwater_tint(&mut self, list: &mut DisplayList, view: &UnderwaterView);

    /// Shakes the camera's view by the water's wobble (`func_80114EEC`,
    /// `UnderwaterView::wobble`).
    fn wobble_underwater(&mut self, view: &mut UnderwaterView);
}

/// Up-calls into `bt_render::effects` that the camera's clip planes ask:
/// the mirror and the screen transition (R-lower, form 2; INTERFACE §5.2.2
/// fixes the name `ScreenEffectWorld`, so that it is not taken for
/// `subsystems::effects`' `EffectsWorld`). Step K0-D-b (D-4b-4): the three
/// stateful calls of `g3/controller.md` F42, F43. `func_800C9588` (the
/// transition's distance) is a constant function of `bt_render` and is called
/// directly.
pub trait ScreenEffectWorld {
    /// Whether a mirror is on (`func_800BCC58`, `Mirror::is_reflecting`).
    fn mirror_is_reflecting(&mut self) -> bool;

    /// A point reflected in the mirror (`func_800BCC28`, `Mirror::reflect`).
    fn mirror_reflect(&mut self, point: &Vec3) -> Vec3;

    /// Whether the main screen transition is on (`func_800C954C`,
    /// `TransitionObjects::main_is_active`).
    fn main_transition_active(&mut self) -> bool;

    /// Whether the transition has covered the screen (`func_800C9510`).
    /// Added by 4b's `world::transit` (`g1/transit.md` F20, D-4b-5, D-4b-9).
    fn transition_covers_screen(&mut self) -> bool;

    /// Starts the exit transition (`func_800C9610`). Added by
    /// `world::transit` (F20).
    fn start_exit_transition(&mut self);

    /// Starts the transition of an entry of the transition list
    /// (`func_800C964C`; `Transition::start_listed_transition`): the entry as
    /// the `int` the warp request's setter got. Added by `world::transit` (F21).
    fn start_listed_transition(&mut self, entry: i32);

    /// Whether the main transition has ended, no effect is running
    /// (`func_800C95D4`, `TransitionPool::main_is_idle`). Added by
    /// `subsystems::ui` (`g4/ui.md`, D-4b-5, D-4b-9).
    fn transition_finished(&mut self) -> bool;

    /// Emits the frame's fog (`func_800D2A44`; `g1/scene_draw.md` F1, D-4b-5,
    /// D-4b-9).
    fn emit_fog(&mut self, list: &mut DisplayList);

    /// Sets the reflection up before the map is drawn (`func_800BC8F8`;
    /// `g1/scene_draw.md` F1, D-4b-5).
    fn set_up_reflection(&mut self, list: &mut DisplayList);

    /// Draws the reflection (`func_800BC948`; `g1/scene_draw.md` F1,
    /// D-4b-5).
    fn draw_reflection(&mut self, list: &mut DisplayList);

    /// Whether screen flashes are on: state, not a call (`D_80127EF4` is
    /// not 0; `g1/scene_draw.md` F1, D-4b-5).
    fn has_screen_flashes(&self) -> bool;

    /// Draws the screen flashes (`_sufade_entrypoint_1`; `g1/scene_draw.md`
    /// F1, D-4b-5).
    fn draw_screen_flashes(&mut self, list: &mut DisplayList);
}

/// Up-calls into `bt_render::sprite` (R-lower, form 2; owner: group 1). A
/// new trait of step R-D (`g1/animation.md` §5.1, `g1/presentation.md`
/// F59 to F61).
pub trait SpriteWorld: Sized {
    /// Sets the distance beyond which sprites are not drawn
    /// (`func_800E249C`).
    fn set_sprite_draw_distance(&mut self, distance: i32);

    /// Turns the sprites' distance fade on or off (`func_800E24C0`).
    fn set_sprite_distance_fade(&mut self, on: bool);

    /// Sets the hook the sprite draw calls when it draws, with an actor
    /// (`func_800E24E4`).
    fn set_sprite_hook(&mut self, hook: super::kind::ActorHook<Self>, actor: ActorIndex);

    /// Sets the sprite's colour (`func_800E24F8`).
    fn set_sprite_colour(&mut self, r: u8, g: u8, b: u8);

    /// Sets the sprite's alpha (`func_800E257C`).
    fn set_sprite_alpha(&mut self, alpha: u8);

    /// Sets the sprite's combine mode (`func_800E2588`).
    fn set_sprite_combine_mode(&mut self, mode: u32);

    /// Draws a billboard (`func_800E2AA4`).
    fn draw_billboard(
        &mut self,
        list: &mut DisplayList,
        sprite: Option<AssetRef>,
        frame: u32,
        flip: bool,
        position: &Vec3,
        scale: &Vec3,
    );

    /// Draws a rotated sprite (`func_800E2C54`).
    #[allow(clippy::too_many_arguments)]
    fn draw_rotated_sprite(
        &mut self,
        list: &mut DisplayList,
        sprite: Option<AssetRef>,
        frame: u32,
        flip: bool,
        position: &Vec3,
        rotation: &Vec3,
        scale: &Vec3,
    );

    /// Advances the sprites' animations by a frame (`func_800E8A68`;
    /// `g1/manager.md` F11, D-4b-5). Owner: `bt_render::sprite`.
    fn advance_sprite_animations(&mut self);
}

/// Up-calls into `bt_render::lighting` (R-lower, form 2; owner: group 1). A
/// new trait of step R-D (`g1/presentation.md` F52).
pub trait LightingWorld {
    /// The map's ambient colour (`func_800C87DC`).
    fn ambient_colour(&mut self) -> IntRgb;

    /// Whether the lights have tweens running (`D_80127EF0`: state, not a
    /// call; `g1/manager.md` F11, D-4b-5). Owner: `bt_render::lighting`.
    fn has_light_tweens(&self) -> bool;

    /// A frame of the lights' tweens (`_sulights_entrypoint_9`;
    /// `g1/manager.md` F11, D-4b-5).
    fn update_light_tweens(&mut self);

    /// The end of the frame's lights (`func_800C8A08`; `g1/manager.md` F11,
    /// D-4b-5).
    fn end_light_frame(&mut self);

    /// A frame of a layer's map point lights: rewrites the vertex colours of
    /// the cells that changed (`_rtlight_entrypoint_2`,
    /// `bt_render::lighting::map_point_lights`; `g1/scene_map.md` C24,
    /// `g1/manager.md` §5, D-4b-5). `frames` is the layer's number of vertex
    /// sets.
    fn update_map_point_lights(
        &mut self,
        grid: PointLightGridRef,
        vertices: Option<VertexBufferRef>,
        section: Option<ModelSectionRef>,
        frames: i32,
    );
}

/// Up-calls into `bt_audio::music` (R-lower, form 2; the owner is 4b's group
/// 2, who names `func_800FC6B0`). A new trait of step R-D with the one
/// method the kit's item exchange calls (`g3/talk_control.md` C19); 4b's
/// `start_track_at` and `start_track_if_free` are its neighbours.
pub trait MusicWorld {
    /// Starts a track with its own volume (`func_800FC660`).
    fn start_track(&mut self, track: i32);

    /// Starts a track unless the music slot is taken (`func_800FC6B0`; the
    /// first-use jingle of `subsystems::progress`, `g4/progress.md` F1).
    fn start_track_if_free(&mut self, track: i32);

    /// Stops the theme (`func_800FE4E4`; `bt_audio::music`'s
    /// `Music::stop_theme`, whose result the callers do not read). Added by
    /// 4b's `world::transit` (`g1/transit.md` F16, D-4b-5; 4c's
    /// `g3/machine.md` names it too).
    fn stop_theme(&mut self);

    /// The game changes the map to `new_map`: the level theme keeps or
    /// stops the music (`func_800FE8EC`; `bt_audio::music`'s
    /// `Music::switch_level_theme`). Added by 4b's `world::transit`
    /// (`g1/transit.md` F14, F15, F17, D-4b-5). The original's callers pass
    /// the map as the `int` they hold.
    fn switch_level_theme(&mut self, new_map: i32);

    /// A frame of the music (`func_800FB968`; `g1/manager.md` F19 and F20,
    /// D-4b-5). Owner: `bt_audio::music`.
    fn update_music(&mut self);

    /// Turns the theme's volume control on or off (`func_800FF000`;
    /// `g1/manager.md` F31a, D-4b-5).
    fn set_theme_volume_enabled(&mut self, on: bool);

    /// Sets the theme's volume scale (`func_800FF01C`; `g1/manager.md` F24,
    /// D-4b-5).
    fn set_theme_volume(&mut self, volume: f32);

    /// Switches the music's default pair of tracks and sets its volume
    /// (`func_800FC9B4`; `g1/manager.md` F26 and F31a, D-4b-5).
    fn set_default_pair(&mut self, on: bool, value: f32);

    /// Preloads the theme of the map that loads (`_cothemedll_entrypoint_0`;
    /// the original is a K&R declaration, the map stays in its argument
    /// register; `g1/manager.md` F8, D-4b-5).
    fn preload_level_theme(&mut self, map: MapId);
    /// Takes a request off the music's duck (`func_800FECB8`;
    /// `bt_audio::music`'s `Music::remove_duck`). Added by `subsystems::dialog`
    /// (D-4b-5; `g4/progress.md` names it): the dialog gives back the request
    /// it took when it ends.
    fn remove_duck(&mut self, request: u32);

    /// Stops a track if it plays (`func_800FC74C`; `bt_audio::music`'s
    /// `Music::stop_track`). `g2/timers.md` F8 and F26 (the tick loop), step
    /// `rest_timers`, D-4b-5; 4d's `t1/snowball.md` names it too.
    fn stop_track(&mut self, track: i32);

    /// Sets the tempo of the track's player (`func_800FCD14`;
    /// `bt_audio::music`'s `Music::set_track_tempo`). `g2/timers.md` F26 (the
    /// tick loop's pitch), step `rest_timers`, D-4b-5.
    fn set_track_tempo(&mut self, track: i32, tempo: i32);
    /// Starts a track with a volume of its own and takes the music slot of
    /// the track, whether it is taken or not (`func_800FC63C`; the
    /// `force` form of `bt_audio::music`'s `Music::start_track_at`).
    /// Added by `subsystems::cutscene` (D-4b-5; `g4/progress.md` names it).
    fn start_track_at(&mut self, track: i32, volume: i32);

    /// Fades a track to a volume (`func_800FCAE0`; `bt_audio::music`'s
    /// `Music::fade_track`; the arguments are the original's: the track,
    /// the volume to fade to and the step). Added by `subsystems::cutscene`
    /// (D-4b-5; `g4/progress.md` names it).
    fn fade_track(&mut self, track: i32, volume: i32, step: i32);
}

/// Up-calls into the talk kit's dialog entry (`_subaddiedialog_entrypoint_11`,
/// the overlay `su/dialog`; wave 5's actors and 4d own it). A new trait of
/// `subsystems::cutscene` (D-4b-5): the delayed line of its queue says it.
pub trait TalkWorld {
    /// Says a line: starts the dialog `text` with `options`, spoken by the
    /// marker the word names, at a position or at none, with a voice
    /// (`_subaddiedialog_entrypoint_11`). The marker is the word as the
    /// original's caller stored it. The result is the word of the dialog
    /// start (`func_800C0534`); the cutscene's callback does not read it.
    fn say(
        &mut self,
        marker: u32,
        text: u32,
        options: u32,
        position: Option<&Vec3>,
        voice: i32,
    ) -> u32;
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

    /// Clears every part selector (`func_800DF3E0`; `g1/scene_draw.md` F12,
    /// D-4b-5; `DrawSettings::clear_part_selectors`).
    fn clear_part_selectors(&mut self);

    /// Sets the animated-texture slot (`func_800DF7E8`).
    fn set_anim_texture_slot(&mut self, slot: u8);

    /// Overrides the model and its two radii (`func_800DF7F8`).
    fn set_model_override(&mut self, model: u16, first_radius: f32, second_radius: f32);

    /// Sets the vertex block (`func_800DF818`).
    fn set_vertex_block(&mut self, vertices: Option<VertexBufferRef>);

    /// Sets the render mode (`func_800DF830`).
    fn set_render_mode(&mut self, mode: u32);

    /// Sets the zone set the draw lights the model with (`func_800DF83C`;
    /// D-4b-7, `world::scene`'s plan `g1/scene_map.md` H1: the opaque layer
    /// of the map passes the map's zone set, or none).
    fn set_zone_state(&mut self, zones: Option<ZoneSetRef>);

    /// Sets the extra transform of the next draw to a scale along the three
    /// axes (`func_800DF500`, `bt_render::model::settings::ModelSettings::set_extra_scale`).
    /// Added by the wave-5 pre-step PS-2 (D-W5-19).
    fn set_extra_scale(&mut self, x: f32, y: f32, z: f32);

    /// Sets the primitive colour to one value (at most 255) in all four
    /// channels and the fade alpha (`func_800DF6BC`,
    /// `bt_render::model::settings::ModelSettings::set_fade_color`). Added by
    /// the wave-5 pre-step PS-2 (D-W5-19).
    fn set_fade_color(&mut self, value: i32, env_alpha: i32);

    /// Sets the draw's environment colour and alpha (`func_800DF5D8`; D-4b-7,
    /// the map's layers pass the map's tint with alpha 255).
    fn set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32);

    /// Sets the block of textures the draw binds (`func_800DF7DC`; D-4b-7).
    fn set_texture_block(&mut self, textures: Option<TextureBlockRef>);

    /// Selects the table of geometry-command handlers of the draw
    /// (`func_800DF4B0`; D-4b-7).
    fn select_geometry_table(&mut self, table: bt_render::model::settings::GeometryTable);

    /// Draws a model (`func_800DE448`); whether it was drawn (not culled).
    /// The position and the rotation are optional (Q-4b1-19, `world::scene`'s
    /// plan `g1/scene_map.md`): the map's layers pass NULL for both, every
    /// other caller passes `Some`.
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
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

    /// The block of bone matrices as a list, to look bones up in (the block
    /// `func_800ADE2C` indexes): data of the block, not a call. A copy, so
    /// that the matrix stack can be borrowed while the hit tests run.
    /// `g2/collision_volumes.md` F8, step `rest_collision_volumes`, D-4b-5;
    /// owner: group 1 of 4a.
    fn bone_matrix_list(
        &self,
        matrices: BoneMatricesId,
    ) -> bt_render::model::bone_matrices::BoneMatrixList;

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

    /// Binds a set of mesh groups to a vertex buffer (`_glid_entrypoint_5`;
    /// `g4/mesh_fx.md` C2, step `rest_mesh_fx_a`, D-4b-5; owner: group 1 of 4b).
    fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>);

    /// Binds a set of mesh groups to the second vertex buffer
    /// (`_glid_entrypoint_6`; as [`ModelRenderWorld::set_mesh_group_vertices`]).
    fn set_mesh_group_other_vertices(
        &mut self,
        groups: MeshGroupsRef,
        vertices: Option<VertexBufferRef>,
    );

    /// Makes the mesh groups of a model (`_glidmake_entrypoint_5`, called with
    /// no translation); `None` for a model without groups.
    fn new_mesh_groups(&mut self, model_asset: u16) -> Option<MeshGroupsRef>;

    /// Frees a set of mesh groups (`_glidmake_entrypoint_4`).
    fn free_mesh_groups(&mut self, groups: MeshGroupsRef);

    /// The mesh ids of a set of mesh groups, in the list's order
    /// (`_glidmake_entrypoint_1`; the original's list of ids with a skip count
    /// per id is the lower crate's).
    fn mesh_group_ids(&mut self, groups: MeshGroupsRef) -> Vec<i16>;

    /// The bounds of one mesh of a set of mesh groups
    /// (`_glidmake_entrypoint_2`).
    fn mesh_group_bounds(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
    ) -> crate::world::mesh_fx::MeshBounds;

    /// Resets the animated textures (`func_800DBB5C`, empty in the game;
    /// `g1/manager.md` F8, D-4b-5). Owner: `bt_render::model`.
    fn reset_animated_textures(&mut self);

    /// Advances the animated textures by a frame (`func_800DBC68`;
    /// `g1/manager.md` F11, D-4b-5).
    fn advance_animated_textures(&mut self);

    /// Releases the vertex instances whose release was left pending
    /// (`func_80100C74`; `g1/manager.md` F11, D-4b-5).
    fn release_pending_vertex_instances(&mut self);

    /// Runs a kernel of `bt_render::model::mesh_kernels` over every run of the
    /// vertices of one mesh of a set of mesh groups (`_glid_entrypoint_0` with
    /// the kernel's function and the controller's state as its argument;
    /// `g4/mesh_fx.md` C6, step `rest_mesh_fx_b`, D-4b-5; owner: group 1 of 4b).
    fn run_mesh_kernel(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
        kernel: crate::world::mesh_fx::MeshKernel,
    );
}

/// Up-calls into the platform (`bt_platform`, R-lower, form 2): the two
/// hardware steps of a map change. A new trait of `g1/manager.md` (F19, F20;
/// D-4b-5).
pub trait PlatformWorld {
    /// Waits until the graphics task has finished (`func_8001A2B0`).
    fn wait_for_graphics(&mut self);

    /// Sets the platform's byte for a map that is loaded (`func_80015768`,
    /// `D_80078F62`).
    fn note_map_loaded(&mut self);
}
