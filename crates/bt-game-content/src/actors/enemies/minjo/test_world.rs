//! A world of a chaser and an exploder for the unit tests of the Minjo and of the crystal baddie: an
//! animation that is played becomes the actor's state at once, as in the game, and what the tests ask
//! for is recorded. The oracle's cases see the calls, but not what a changed state leads to.

use super::MinjoServices;
use super::route_chaser::RouteChaserServices;
use crate::actors::enemies::crystal_baddie::CrystalBaddieServices;
use crate::state::{Content, ContentWorld};
use bt_audio::sfx::SourceId;
use bt_core::math::curve_lookup::CurvePoint;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{
    ActorWorld, EmitterSetting, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::LevelId;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The chaser of the tests.
pub(crate) const CHASER: ActorIndex = ActorIndex(0);

/// The vertical speed the steps of a move leave.
pub(crate) const VERTICAL_AFTER_STEPS: f32 = -12.5;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// Whether the actor steers in this frame, may chase, and has the player in its territory.
    pub finds_player: bool,
    /// Whether the actor's animation has stopped.
    pub stopped: bool,
    /// The animations played.
    pub played: Vec<AnimationIndex>,
    /// The game flags stored.
    pub flags: Vec<GameFlag>,
    /// The arguments of the dialogs started.
    pub dialogs: Vec<i16>,
}

impl TestWorld {
    /// A world of two actors in the animation `state`, each with its marker.
    pub fn new(state: AnimationIndex) -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            ..Actor::default()
        });
        let mut world = TestWorld {
            framework: Framework {
                actors: Actors::from_actors(actors.collect()),
                ..Framework::default()
            },
            content: Content::default(),
            time: FrameTime::from_parts(0.1, 0),
            info: ActorInfo::default(),
            finds_player: false,
            stopped: false,
            played: Vec::new(),
            flags: Vec::new(),
            dialogs: Vec::new(),
        };
        world.content.enemies.minjo.speed_curve = vec![CurvePoint { x: 0.0, y: 1.0 }];
        world.framework.player_sense.noticeable = 1;
        let chaser = world.framework.actors.get_mut(CHASER);
        chaser.territory.set_kind_state(state.0);
        world
    }

    /// The state the chaser is in.
    pub fn state(&self) -> AnimationIndex {
        super::route_chaser::state_of(self, CHASER)
    }
}

impl ActorWorld for TestWorld {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.info
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        None
    }
}

impl ContentWorld for TestWorld {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

/// Services whose calls the tests do not look at.
macro_rules! silent {
    ($($name:ident($($ty:ty),*) $(-> $ret:ty = $value:expr)?;)*) => {
        $(
            fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                $($value)?
            }
        )*
    };
}

impl RouteChaserServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.played.push(index);
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.stopped
    }
    fn is_turn_frame(&mut self, _: ActorIndex) -> bool {
        self.finds_player
    }
    fn move_actor_scaled(
        &mut self,
        _: ActorIndex,
        motion: &mut Motion,
        _: MoveSteps,
        _: f32,
    ) -> MoveResult {
        motion.vertical = VERTICAL_AFTER_STEPS;
        MoveResult(0)
    }
    fn may_chase(&mut self, _: ActorIndex) -> bool {
        self.finds_player
    }
    fn player_in_territory(&mut self, _: ActorIndex) -> bool {
        self.finds_player
    }
    silent! {
        chance(f32) -> bool = false;
        play_footsteps(ActorIndex, Option<&[f32]>);
        set_part_selector(i32, i32);
        set_respawn_state(ActorIndex, RespawnState) -> bool = false;
        acquire_route(ActorIndex);
        steer(ActorIndex, &mut SteerResult, Headings, f32, SteerOptions, Option<&Vec3>) -> bool = false;
        turn_after_step(ActorIndex, &ShortVec3, SteerBlock, f32, f32, f32);
        turn_yaw(ActorIndex, f32, f32, f32);
        stick_strength_or_yaw(ActorIndex, &mut f32, StickYawOptions) -> f32 = 0.0;
        refresh_territory_volume(ActorIndex) -> bool = false;
    }
}

impl MinjoServices for TestWorld {
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool {
        assert!(on, "the flag is only set");
        let was = self.flags.contains(&flag);
        self.flags.push(flag);
        was
    }
    fn start_dialog(
        &mut self,
        _: Option<MarkerId>,
        _: u32,
        _: u32,
        _: &Vec3,
        argument: i16,
    ) -> u32 {
        self.dialogs.push(argument);
        0
    }
    silent! {
        next_unit() -> f32 = 0.5;
        next_int_in(i32, i32) -> i32 = 0;
        frame_masked(i32) -> i32 = 0;
        current_level() -> LevelId = LevelId(0);
        in_replay_mode() -> bool = false;
        has_passed(ActorIndex, f32) -> bool = false;
        animation_timer(ActorIndex) -> f32 = 0.0;
        animation_id(ActorIndex) -> i32 = 0;
        set_duration_by_speed(ActorIndex, SpeedDuration, f32);
        set_model(ActorIndex, u16, u16) -> u16 = 0;
        standard_pre_draw(ActorIndex);
        main_player_faces_away_from(&Vec3, f32) -> bool = false;
        push_players_out_of_actor_sphere(ActorIndex);
        new_one_shot(ActorIndex, Option<&Vec3>) -> Option<SourceId> = None;
        set_source_release_policy(SourceId, i32);
        set_source_volume(SourceId, u32);
        set_source_pitch(SourceId, f32);
        run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId> = None;
        play_source(Option<SourceId>);
        is_playing(SourceId) -> bool = true;
        finish_source(SourceId);
        add_emitter(i32) -> EmitterId = EmitterId(0);
        set_asset(EmitterId, u16);
        set_acceleration_range(EmitterId, [i16; 3], [i16; 3]);
        set_angular_velocity_range(EmitterId, [i16; 3], [i16; 3]);
        configure_emitter(EmitterId, EmitterSetting);
        spawn_particles(EmitterId, i32);
    }
}

impl CrystalBaddieServices for TestWorld {
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        motion.vertical = VERTICAL_AFTER_STEPS;
        MoveResult(0)
    }
    silent! {
        next_float_in(f32, f32) -> f32 = 425.0;
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        play_one_shot_at(ActorIndex, Option<&Vec3>, SoundScriptRef, f32) -> bool = false;
        set_standard_draw(ActorIndex, &mut DisplayList);
        rumble(ActorIndex, f32, f32);
        explode_at(ActorIndex, &ShortVec3, ExploderOptions);
        set_exploder_radius(ActorIndex, i32);
        set_exploder_max_bounces(ActorIndex, i32);
        set_exploder_section(ActorIndex, i32, i32);
        set_exploder_dust(ActorIndex, DustKind, f32);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId = EmitterId(0);
    }
}
