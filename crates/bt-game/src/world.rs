//! The game's one concrete world (`bt_game::world`, 6-0 T15, D-27).
//!
//! [`World`] holds every state of the game as one field and answers every state
//! trait of the lower crates by naming that field (C1: a state is exactly one
//! field, reached one way). It has no original function: no translation unit
//! stands behind it.
//!
//! This is the first cut of the unit (the erratum at the top of
//! `docs/plans/6-W/world.md`): the struct without the ROM tables and the
//! kinds, the blank constructor, the state traits, [`ActorWorld`], the
//! platform side ([`PlatformWorld`](crate::session::PlatformWorld), [`SessionDraw`]) and the quiet host
//! ([`host::QuietHost`]). What later units add:
//!
//! - W2a: the field `tables`, `World::new`, the load steps;
//! - W3a: the forwarding of the service traits (`forward`: generated files, one
//!   per owner, with stand-ins for what is not ported), [`World::step`] and
//!   [`bundles_hold`]; W3b to W3e replace the stand-ins;
//! - W4: the field `kinds`, the real [`ActorWorld::kind_info`] and
//!   [`ActorWorld::kind_of`].

pub mod forward;
pub mod host;
pub mod load;

pub use self::forward::bundles_hold;
pub use self::host::Device;
use crate::session::{Session, SessionDraw, SessionState, run_frame};
use bt_assets::anim::AnimationSettings;
use bt_assets::cache::AssetCache;
use bt_audio::sfx::channel_pool::{CATEGORY_COUNT, ChannelPool};
use bt_audio::sfx::sound_list::SoundList;
use bt_audio::sfx::{InitialSettings, SoundSources};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;
use bt_core::time::{FrameCounter, FramePacing, FrameThrottle, FrameTime, TimedQueue};
use bt_game_content::state::{Content, ContentWorld};
use bt_game_core::actors::framework::animation::pool::ActorAnimations;
use bt_game_core::actors::framework::deferred::DeferredCalls;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::world::{
    ActorWorld, AnimationWorld, DeferredWorld, Framework,
};
use bt_game_core::actors::player::{Players, PlayersState};
use bt_game_core::collectibles::inventory::{Inventory, InventoryState};
use bt_game_core::collectibles::{Collectibles, CollectiblesState};
use bt_game_core::subsystems::camera::{CameraState, Cameras};
use bt_game_core::subsystems::collision::{Collision, CollisionState};
use bt_game_core::subsystems::combat::{Combat, CombatState};
use bt_game_core::subsystems::cutscene::{CutsceneState, Cutscenes};
use bt_game_core::subsystems::dialog::{Dialog, DialogState};
use bt_game_core::subsystems::effects::{Effects, EffectsState};
use bt_game_core::subsystems::paths::{PathState, Paths};
use bt_game_core::subsystems::physics::{Physics, PhysicsState};
use bt_game_core::subsystems::progress::{Progress, ProgressState};
use bt_game_core::subsystems::timers::{TimerState, Timers};
use bt_game_core::subsystems::ui::{Hud, UiState};
use bt_game_core::world::manager::{ManagerState, WorldManager};
use bt_game_core::world::mesh_fx::{MeshFx, MeshFxState};
use bt_game_core::world::scene::{Scene, SceneState};
use bt_game_core::world::spatial::{Spatial, SpatialState};
use bt_game_core::world::transit::{Transit, TransitState};
use bt_game_core::world::triggers::{TriggerState, Triggers};
use bt_input::controller::{InputState, PadData, Rumble};
use bt_render::animation::pose_cache::PoseCache;
use bt_render::camera::aspect::WidescreenSetting;
use bt_render::camera::current::ViewContext;
use bt_render::camera::lens::ViewLenses;
use bt_render::effects::fog::FogState;
use bt_render::effects::mirror::MirrorState;
use bt_render::effects::transition_objects::TransitionPool;
use bt_render::effects::underwater::UnderwaterView;
use bt_render::gfx::arena::FrameArenas;
use bt_render::gfx::screen::Screen;
use bt_render::lighting::directional::DirectionalLighting;
use bt_render::lighting::light_list::LightList;
use bt_render::model::actor_lighting::ActorLighting;
use bt_render::model::anim_textures::AnimTextures;
use bt_render::model::points::ModelPoints;
use bt_render::model::settings::DrawSettings;
use bt_render::model::vertex_instances::VertexInstances;
use bt_render::occlusion::OcclusionProbes;
use bt_render::particles::manager::EmitterManager;
use bt_render::particles::shared_emitters::SharedEmitterCache;
use bt_render::particles::weather::WeatherEffects;
use bt_render::sprite::frame_animator::FrameAnimators;
use bt_render::sprite::renderer::SpriteRenderer;
use bt_rom::read::RomSource;

/// What the driver hands the game for one frame (T-W5, B-4): the retraces the
/// last frame took, the four pads and the processor's cycle counter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput {
    /// The vertical retraces since the last frame.
    pub retraces: u32,
    /// The four controllers as read for this frame.
    pub pads: [PadData; 4],
    /// The processor's cycle counter (`osGetCount`): the frame's input, not
    /// the host's (Q-6-15).
    pub real_time_count: u32,
}

/// The engine's state: what [`EngineWorld`](bt_game_core::actors::framework::world::EngineWorld)'s
/// accessors reach, one field each and named as the accessor (T-W2).
pub struct EngineState {
    /// The random sequences (`rng_mut`).
    pub rng: Rng,
    /// The frame's time (`frame_time`).
    pub frame_time: FrameTime,
    /// The frame counter (`frame_counter`).
    pub frame_counter: FrameCounter,
    /// The matrix stack (`matrix_stack_mut`).
    pub matrix_stack: MatrixStack,
    /// The cache of the posed models (`pose_cache_mut`).
    pub pose_cache: PoseCache,
    /// The input (`input`).
    pub input: InputState,
    /// The rumble of the four ports (`rumble_mut`).
    pub rumble: Rumble,
    /// The actors' lighting (`actor_lighting`).
    pub actor_lighting: ActorLighting,
    /// The animation settings (`animation_settings`).
    pub animation_settings: AnimationSettings,
    /// The model point buffers, by handle (`model_points`).
    pub model_points: Vec<Option<ModelPoints>>,
    /// The frame pacing (`frame_pacing_mut`).
    pub frame_pacing: FramePacing,
    /// The frame throttle (`frame_throttle_mut`).
    pub frame_throttle: FrameThrottle,
    /// The calls that wait for a time (`timed_calls_mut`).
    pub timed_calls: TimedQueue<World>,
}

impl EngineState {
    /// The engine as the game finds it before the ROM's content is read: every
    /// state at its start value. The rumble's replace threshold is ROM content
    /// (`D_80041730`), which the loader sets; it is zero until then.
    pub fn blank() -> EngineState {
        EngineState {
            rng: Rng::default(),
            frame_time: FrameTime::default(),
            frame_counter: FrameCounter::default(),
            matrix_stack: MatrixStack::default(),
            pose_cache: PoseCache::default(),
            input: InputState::default(),
            rumble: Rumble::new(0.0),
            actor_lighting: ActorLighting::default(),
            animation_settings: AnimationSettings::default(),
            model_points: Vec::new(),
            frame_pacing: FramePacing::default(),
            frame_throttle: FrameThrottle::default(),
            timed_calls: TimedQueue::default(),
        }
    }
}

/// The singletons of `bt_render` that the service traits reach (T-W3): one field per
/// type of the render crate's `[accessor]` table (`world/forward/config.toml`). The
/// states that the ROM's content shapes (the screen's pane layouts) start empty; the
/// loader sets them.
#[derive(Debug)]
pub struct RenderState {
    /// The occlusion probes (`OcclusionWorld`).
    pub occlusion: OcclusionProbes,
    /// The screen transitions' objects.
    pub transitions: TransitionPool,
    /// The particle emitters.
    pub emitters: EmitterManager,
    /// The emitters the maps share.
    pub shared_emitters: SharedEmitterCache,
    /// The frame's arenas.
    pub arenas: FrameArenas,
    /// The weather's effects.
    pub weather: WeatherEffects,
    /// The underwater view.
    pub underwater: UnderwaterView,
    /// The mirror.
    pub mirror: MirrorState,
    /// The fog.
    pub fog: FogState,
    /// The sprites' frame animators.
    pub frame_animators: FrameAnimators,
    /// The animated textures of the model renderer.
    pub anim_textures: AnimTextures,
    /// The vertex instances.
    pub vertex_instances: VertexInstances,
    /// The map's lights.
    pub lights: LightList,
    /// The directional lighting.
    pub directional: DirectionalLighting,
    /// The view the frame draws in.
    pub view_context: ViewContext,
    /// The views' lenses.
    pub lenses: ViewLenses,
    /// The widescreen setting.
    pub widescreen: WidescreenSetting,
    /// The model draw's settings.
    pub draw_settings: DrawSettings,
    /// The sprite renderer's settings.
    pub sprites: SpriteRenderer,
    /// The screen: the frame set-up, the render target, the viewports and the split screen.
    pub screen: Screen,
}

impl RenderState {
    /// The render crate's states before the ROM's content is read.
    pub fn blank() -> RenderState {
        RenderState {
            occlusion: OcclusionProbes::new(),
            transitions: TransitionPool::new(),
            emitters: EmitterManager::new(),
            shared_emitters: SharedEmitterCache::new(),
            arenas: FrameArenas::new(),
            weather: WeatherEffects::default(),
            underwater: UnderwaterView::default(),
            mirror: MirrorState::default(),
            fog: FogState::new(),
            frame_animators: FrameAnimators::new(),
            anim_textures: AnimTextures::default(),
            vertex_instances: VertexInstances::default(),
            lights: LightList::new(),
            directional: DirectionalLighting::new(),
            view_context: ViewContext::new(),
            lenses: ViewLenses::new(),
            widescreen: WidescreenSetting::new(),
            draw_settings: DrawSettings::default(),
            sprites: SpriteRenderer::zeroed(),
            screen: Screen::new(Vec::new()),
        }
    }
}

impl Default for RenderState {
    fn default() -> RenderState {
        RenderState::blank()
    }
}

/// The singletons of `bt_audio` that the service traits reach (T-W3). The music
/// and the sound player are not here: both start from the ROM (`Music::start_up`,
/// `SoundPlayer::new` with the synthesizer), so W2a's load adds them.
#[derive(Debug)]
pub struct AudioState {
    /// The sound sources and their voices.
    pub sources: SoundSources,
    /// The channel pool of the sound effects.
    pub channels: ChannelPool,
    /// The sound effects' scripts.
    pub sound_list: SoundList,
}

impl AudioState {
    /// The audio crate's states before the ROM's content is read: no script, no
    /// channel, the sources' initial settings zero (the loader reads them).
    pub fn blank() -> AudioState {
        AudioState {
            sources: SoundSources::new(&InitialSettings {
                reverb_offset: 0.0,
                reverb_scale: 0.0,
                duck_factor: 0.0,
            }),
            channels: ChannelPool::new([0; CATEGORY_COUNT]),
            sound_list: SoundList::new(Vec::new()),
        }
    }
}

impl Default for AudioState {
    fn default() -> AudioState {
        AudioState::blank()
    }
}

/// The singletons of `bt_assets` that the service traits reach (T-W3).
#[derive(Default)]
pub struct AssetState {
    /// The asset cache: its slots, the aged entries and the streams.
    pub cache: AssetCache,
}

/// The game's one world: every state as a field (T-W1).
///
/// Not `Default` and not `Clone`: the host is a device. A test that needs a
/// copy copies the states it compares. The field `kinds` (W4) is not here yet.
pub struct World {
    /// The actor framework's state (`ActorWorld`).
    pub framework: Framework,
    /// The actors' animations (`AnimationWorld`).
    pub animations: ActorAnimations<World>,
    /// The deferred calls (`DeferredWorld`).
    pub deferred: DeferredCalls<World>,
    /// The world manager, with the game's core (`ManagerState`, Q-4b-5).
    pub manager: WorldManager,
    /// The players (`PlayersState`).
    pub players: Players<World>,
    /// The cameras (`CameraState`).
    pub cameras: Cameras,
    /// The collision state (`CollisionState`).
    pub collision: Collision<World>,
    /// The combat state (`CombatState`).
    pub combat: Combat,
    /// The cutscenes (`CutsceneState`).
    pub cutscenes: Cutscenes,
    /// The dialog (`DialogState`).
    pub dialog: Dialog<World>,
    /// The effects (`EffectsState`).
    pub effects: Effects,
    /// The mesh effects (`MeshFxState`).
    pub mesh_fx: MeshFx,
    /// The paths (`PathState`).
    pub paths: Paths,
    /// The physics state (`PhysicsState`).
    pub physics: Physics,
    /// The progress: flags, items, saves (`ProgressState`).
    pub progress: Progress,
    /// The scene (`SceneState`).
    pub scene: Scene,
    /// The spatial state: cubes and nodes (`SpatialState`).
    pub spatial: Spatial<World>,
    /// The timers (`TimerState`).
    pub timers: Timers,
    /// The transitions (`TransitState`).
    pub transit: Transit,
    /// The triggers (`TriggerState`).
    pub triggers: Triggers,
    /// The heads-up display (`UiState`).
    pub hud: Hud,
    /// The collectibles' registry (`CollectiblesState`).
    pub collectibles: Collectibles,
    /// The inventory (`InventoryState`).
    pub inventory: Inventory,
    /// The engine's state (T-W2).
    pub engine: EngineState,
    /// The render crate's singletons (T-W3).
    pub render: RenderState,
    /// The audio crate's singletons (T-W3).
    pub audio: AudioState,
    /// The assets crate's singletons (T-W3).
    pub assets: AssetState,
    /// The ROM content the world's services hand out, read by the loader;
    /// `None` in a blank world (see [`World::tables`]).
    pub tables: Option<load::CoreTables>,
    /// The content's state (`ContentWorld`).
    pub content: Content,
    /// The session (`SessionState`).
    pub session: Session,
    /// The platform: the driver that runs the game, or [`host::QuietHost`].
    pub host: Box<dyn Device>,
    /// What the driver handed the current frame (T-W5).
    pub frame_input: FrameInput,
}

/// Why a world could not be built from the ROM (T-W6).
///
/// The registry's variant (`Registry`) is W4's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldError {
    /// A table of the ROM did not load: the ROM is not the game's, or a byte
    /// is outside what the game stores (the user's, R-1.2).
    Load(load::LoadError),
}

impl From<load::LoadError> for WorldError {
    fn from(error: load::LoadError) -> WorldError {
        WorldError::Load(error)
    }
}

impl World {
    /// The game's world at power-on: every state at its start value, the
    /// ROM's content filled in (F-W1, C2).
    ///
    /// The steps are the segments inflated once ([`load::RomData::read`]), the
    /// tables ([`load::CoreTables`]) and the tables inside the states
    /// ([`load::load_embedded`]). The kinds (W4's `Kinds::build`) and the
    /// first `main_loop::boot` follow them where those units land; an error of
    /// a step is returned, never a panic.
    ///
    /// # Errors
    ///
    /// The first table that does not load.
    pub fn new(rom: &impl RomSource, host: Box<dyn Device>) -> Result<World, WorldError> {
        let data = load::RomData::read(rom, load::OVERLAYS)?;
        let mut world = World::blank(host);
        world.tables = Some(<load::CoreTables as load::LoadTable>::load(&data)?);
        load::load_embedded(&mut world, &data)?;
        Ok(world)
    }

    /// The tables the loader read.
    ///
    /// # Panics
    ///
    /// "the world holds no ROM content" on a [`World::blank`] world: the
    /// game builds its world from the ROM, only the adapters and the tests
    /// do not.
    pub fn tables(&self) -> &load::CoreTables {
        self.tables
            .as_ref()
            .expect("the world holds no ROM content")
    }

    /// A world with every state at its start value, no ROM content and no
    /// kinds, over `host`.
    ///
    /// The rumble's replace threshold is ROM content (`D_80041730`): it is zero
    /// here, and W2a's loader sets it.
    ///
    /// For the adapters and the tests only: the game builds its world from the
    /// ROM (`World::new`, W2a/W3a), never from this (C5).
    pub fn blank(host: Box<dyn Device>) -> World {
        World {
            framework: Framework::default(),
            animations: ActorAnimations::default(),
            deferred: DeferredCalls::default(),
            manager: WorldManager::default(),
            players: Players::default(),
            cameras: Cameras::default(),
            collision: Collision::default(),
            combat: Combat::default(),
            cutscenes: Cutscenes::default(),
            dialog: Dialog::default(),
            effects: Effects::default(),
            mesh_fx: MeshFx::default(),
            paths: Paths::default(),
            physics: Physics::default(),
            progress: Progress::default(),
            scene: Scene::default(),
            spatial: Spatial::default(),
            timers: Timers::default(),
            transit: Transit::default(),
            triggers: Triggers::default(),
            hud: Hud::default(),
            collectibles: Collectibles::default(),
            inventory: Inventory::default(),
            engine: EngineState::blank(),
            render: RenderState::default(),
            audio: AudioState::default(),
            assets: AssetState::default(),
            tables: None,
            content: Content::default(),
            session: Session::default(),
            host,
            frame_input: FrameInput::default(),
        }
    }
}

impl World {
    /// One frame of the game (C3, 6-0 F8): stores what the driver hands the
    /// frame and runs the main loop's frame once; nothing else.
    pub fn step(&mut self, input: FrameInput) {
        self.frame_input = input;
        run_frame(self);
    }
}

/// Implements a state trait by naming the field: the accessor and nothing
/// else (T-W1).
macro_rules! state_accessors {
    ($($trait_:ident { $field:ident, $field_mut:ident: $ty:ty })*) => {$(
        impl $trait_ for World {
            fn $field(&self) -> &$ty {
                &self.$field
            }

            fn $field_mut(&mut self) -> &mut $ty {
                &mut self.$field
            }
        }
    )*};
}

state_accessors! {
    CameraState { cameras, cameras_mut: Cameras }
    CollectiblesState { collectibles, collectibles_mut: Collectibles }
    CollisionState { collision, collision_mut: Collision<World> }
    CombatState { combat, combat_mut: Combat }
    ContentWorld { content, content_mut: Content }
    CutsceneState { cutscenes, cutscenes_mut: Cutscenes }
    DialogState { dialog, dialog_mut: Dialog<World> }
    EffectsState { effects, effects_mut: Effects }
    InventoryState { inventory, inventory_mut: Inventory }
    ManagerState { manager, manager_mut: WorldManager }
    MeshFxState { mesh_fx, mesh_fx_mut: MeshFx }
    PathState { paths, paths_mut: Paths }
    PhysicsState { physics, physics_mut: Physics }
    PlayersState { players, players_mut: Players<World> }
    ProgressState { progress, progress_mut: Progress }
    SceneState { scene, scene_mut: Scene }
    SessionState { session, session_mut: Session }
    SpatialState { spatial, spatial_mut: Spatial<World> }
    TimerState { timers, timers_mut: Timers }
    TransitState { transit, transit_mut: Transit }
    TriggerState { triggers, triggers_mut: Triggers }
    UiState { hud, hud_mut: Hud }
}

impl AnimationWorld for World {
    fn animations(&self) -> &ActorAnimations<World> {
        &self.animations
    }

    fn animations_mut(&mut self) -> &mut ActorAnimations<World> {
        &mut self.animations
    }

    fn actors_and_animations_mut(
        &mut self,
    ) -> (
        &mut bt_game_core::actors::framework::array::Actors,
        &mut ActorAnimations<World>,
    ) {
        (&mut self.framework.actors, &mut self.animations)
    }

    fn animation_table(
        &self,
        _table: bt_game_core::actors::framework::kind::AnimationTableRef,
    ) -> &[bt_game_core::actors::framework::animation::AnimationEntry] {
        unimplemented!(
            "a kind's animation table is named by a ref the kind registry (W4) hands out"
        )
    }
}

impl DeferredWorld for World {
    fn deferred(&self) -> &DeferredCalls<World> {
        &self.deferred
    }

    fn deferred_mut(&mut self) -> &mut DeferredCalls<World> {
        &mut self.deferred
    }
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }

    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }

    fn kind_info(&mut self, _kind: KindRef) -> &ActorInfo<World> {
        unimplemented!("the kind table is W4's field `kinds`")
    }

    fn kind_of(&mut self, _actor_id: ActorId) -> Option<KindRef> {
        unimplemented!("the kind table is W4's field `kinds`")
    }
}

impl SessionDraw for World {
    /// Draws nothing until the `bt_render::gfx` follow-up ports the frame's
    /// draw (`func_800A7840`, Q-6-13).
    fn draw_frame(&mut self, _mode: i32) {}
}

#[cfg(test)]
mod tests {
    use super::host::QuietHost;
    use super::*;
    use crate::session::PlatformWorld;
    use std::cell::RefCell;
    use std::ptr::eq;
    use std::rc::Rc;

    fn blank() -> World {
        World::blank(Box::new(QuietHost))
    }

    /// Each state trait reaches its own field, for reading and for changing.
    macro_rules! reaches {
        ($($name:ident: $trait_:ident::$get:ident / $get_mut:ident -> $field:ident;)*) => {$(
            #[test]
            fn $name() {
                let mut world = blank();
                assert!(eq($trait_::$get(&world), &world.$field));
                let reached: *const _ = $trait_::$get_mut(&mut world);
                assert!(eq(reached, &world.$field));
            }
        )*};
    }

    reaches! {
        cameras_are_the_cameras: CameraState::cameras / cameras_mut -> cameras;
        collectibles_are_the_collectibles: CollectiblesState::collectibles / collectibles_mut -> collectibles;
        collision_is_the_collision: CollisionState::collision / collision_mut -> collision;
        combat_is_the_combat: CombatState::combat / combat_mut -> combat;
        content_is_the_content: ContentWorld::content / content_mut -> content;
        cutscenes_are_the_cutscenes: CutsceneState::cutscenes / cutscenes_mut -> cutscenes;
        dialog_is_the_dialog: DialogState::dialog / dialog_mut -> dialog;
        effects_are_the_effects: EffectsState::effects / effects_mut -> effects;
        inventory_is_the_inventory: InventoryState::inventory / inventory_mut -> inventory;
        manager_is_the_manager: ManagerState::manager / manager_mut -> manager;
        mesh_fx_is_the_mesh_fx: MeshFxState::mesh_fx / mesh_fx_mut -> mesh_fx;
        paths_are_the_paths: PathState::paths / paths_mut -> paths;
        physics_is_the_physics: PhysicsState::physics / physics_mut -> physics;
        players_are_the_players: PlayersState::players / players_mut -> players;
        progress_is_the_progress: ProgressState::progress / progress_mut -> progress;
        scene_is_the_scene: SceneState::scene / scene_mut -> scene;
        session_is_the_session: SessionState::session / session_mut -> session;
        spatial_is_the_spatial: SpatialState::spatial / spatial_mut -> spatial;
        timers_are_the_timers: TimerState::timers / timers_mut -> timers;
        transit_is_the_transit: TransitState::transit / transit_mut -> transit;
        triggers_are_the_triggers: TriggerState::triggers / triggers_mut -> triggers;
        hud_is_the_hud: UiState::hud / hud_mut -> hud;
        animations_are_the_animations: AnimationWorld::animations / animations_mut -> animations;
        deferred_calls_are_the_deferred_calls: DeferredWorld::deferred / deferred_mut -> deferred;
        framework_is_the_framework: ActorWorld::framework / framework_mut -> framework;
    }

    #[test]
    fn the_actors_and_their_animations_come_together() {
        let mut world = blank();
        let (actors, animations) = world.actors_and_animations_mut();
        let (actors, animations): (*const _, *const _) = (actors, animations);
        assert!(eq(actors, &world.framework.actors));
        assert!(eq(animations, &world.animations));
    }

    #[test]
    fn the_blank_world_is_at_its_start() {
        let world = blank();
        assert_eq!(world.frame_input, FrameInput::default());
        assert_eq!(world.session, Session::default());
        assert_eq!(world.engine.rumble.replace_threshold, 0.0);
        assert!(world.engine.model_points.is_empty());
    }

    #[test]
    #[should_panic(expected = "W4")]
    fn the_kind_table_is_w4s() {
        blank().kind_of(ActorId(0));
    }

    #[test]
    fn drawing_the_frame_changes_nothing() {
        let mut world = blank();
        let session = world.session.clone();
        world.draw_frame(0);
        assert_eq!(world.session, session);
    }

    #[test]
    fn every_bundle_holds() {
        bundles_hold();
    }

    /// A step keeps what the driver hands it and runs the main loop's frame: the frame stops at the first
    /// original that is not ported yet, which the stand-in names.
    #[test]
    fn a_step_stores_the_input_and_runs_the_frame() {
        let mut world = blank();
        let input = FrameInput {
            retraces: 2,
            real_time_count: 7,
            ..FrameInput::default()
        };
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| world.step(input)));
        assert_eq!(world.frame_input, input);
        let message = stopped.expect_err("the frame reaches a stand-in");
        let message = message
            .downcast_ref::<&str>()
            .map(|text| text.to_string())
            .or_else(|| message.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        assert!(message.starts_with("not ported: "), "{message}");
    }

    /// A host that writes down each call it gets.
    struct Recorder(Rc<RefCell<Vec<&'static str>>>);

    impl bt_game_core::actors::framework::world::PlatformWorld for Recorder {
        fn wait_for_graphics(&mut self) {
            self.0.borrow_mut().push("wait_for_graphics");
        }

        fn note_map_loaded(&mut self) {
            self.0.borrow_mut().push("note_map_loaded");
        }
    }

    /// The synthesizer of the recorder is the quiet one.
    impl bt_audio::engine::Synthesizer for Recorder {
        fn add_client(&mut self) -> bt_audio::engine::ClientId {
            QuietHost.add_client()
        }

        fn fx_bus_count(&self) -> i32 {
            QuietHost.fx_bus_count()
        }

        fn allocate_voice(
            &mut self,
            voice: bt_audio::engine::VoiceId,
            config: bt_audio::engine::VoiceConfig,
        ) -> bool {
            QuietHost.allocate_voice(voice, config)
        }

        fn start_voice(&mut self, _: bt_audio::engine::VoiceId, _: bt_audio::engine::VoiceStart) {}

        fn set_volume(&mut self, _: bt_audio::engine::VoiceId, _: i16, _: i32) {}

        fn set_pan(&mut self, _: bt_audio::engine::VoiceId, _: u8) {}

        fn set_pitch(&mut self, _: bt_audio::engine::VoiceId, _: f32) {}

        fn set_fx_mix(&mut self, _: bt_audio::engine::VoiceId, _: u8) {}

        fn set_fx_bus(&mut self, _: bt_audio::engine::VoiceId, _: i16) {}

        fn stop_voice(&mut self, _: bt_audio::engine::VoiceId) {}

        fn free_voice(&mut self, _: bt_audio::engine::VoiceId) {}

        fn set_priority(&mut self, _: bt_audio::engine::VoiceId, _: i16) {}

        fn set_filter_enabled(&mut self, _: bt_audio::engine::VoiceId, _: u8) {}

        fn set_filter_frequency(&mut self, _: bt_audio::engine::VoiceId, _: f32) {}

        fn set_delay(&mut self, _: bt_audio::engine::VoiceId, _: u8) {}

        fn set_fx_parameter(&mut self, _: u8, _: i16, _: i32) {}

        fn set_fx_filter_parameter(&mut self, _: u8, _: u8, _: i32) {}

        fn samples_left(&self, client: bt_audio::engine::ClientId) -> i32 {
            QuietHost.samples_left(client)
        }
    }

    macro_rules! recorded {
        ($($method:ident),* $(,)?) => {
            impl PlatformWorld for Recorder {
                $(fn $method(&mut self) {
                    self.0.borrow_mut().push(stringify!($method));
                })*

                fn crash_debugger_pending(&mut self) -> bool {
                    self.0.borrow_mut().push("crash_debugger_pending");
                    true
                }

                fn copy_protection_byte(&mut self) -> u8 {
                    self.0.borrow_mut().push("copy_protection_byte");
                    7
                }

                fn real_time_count(&mut self) -> u32 {
                    self.0.borrow_mut().push("real_time_count");
                    99
                }
            }

            const VOIDS: &[&str] = &[$(stringify!($method)),*];

            fn call_voids(world: &mut World) {
                $(PlatformWorld::$method(world);)*
            }
        };
    }

    recorded!(
        record_memory_size,
        start_copy_protection,
        start_video,
        allocate_framebuffers,
        allocate_depth_buffer,
        start_scheduler,
        place_code_end,
        start_controllers,
        start_controller_paks,
        start_audio,
        clear_framebuffers,
        release_frame_sync,
        service_copy_protection,
        step_crash_debugger,
    );

    #[test]
    fn every_platform_call_goes_to_the_host() {
        use bt_game_core::actors::framework::world::PlatformWorld as FrameworkPlatformWorld;
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut world = World::blank(Box::new(Recorder(log.clone())));
        call_voids(&mut world);
        FrameworkPlatformWorld::wait_for_graphics(&mut world);
        FrameworkPlatformWorld::note_map_loaded(&mut world);
        assert!(world.crash_debugger_pending());
        assert_eq!(world.copy_protection_byte(), 7);
        let mut expected: Vec<&str> = VOIDS.to_vec();
        expected.extend([
            "wait_for_graphics",
            "note_map_loaded",
            "crash_debugger_pending",
            "copy_protection_byte",
        ]);
        assert_eq!(*log.borrow(), expected);
    }

    #[test]
    fn the_real_time_count_is_the_frames_input() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut world = World::blank(Box::new(Recorder(log.clone())));
        world.frame_input.real_time_count = 1234;
        assert_eq!(world.real_time_count(), 1234);
        assert!(log.borrow().is_empty(), "the host is not asked");
    }

    #[test]
    fn the_quiet_host_answers_quietly() {
        let mut world = blank();
        call_voids(&mut world);
        assert!(!world.crash_debugger_pending());
        assert_eq!(world.copy_protection_byte(), 0);
        assert_eq!(world.real_time_count(), 0);
    }
}
