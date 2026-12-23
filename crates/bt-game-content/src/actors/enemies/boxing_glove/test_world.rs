//! A world of a few actors for the unit tests of the boxing glove's, the Stomping Plains foot's and
//! the TNT box's branches the oracle's cases cannot reach (rule 20): the missing base, the spawn that
//! fails, the alpha a draw meets and the kinds' places. It answers what these branches ask; every
//! other service is not reached.

use super::BoxingGloveServices;
use crate::actors::enemies::stomping_plains_foot::StompingPlainsFootServices;
use crate::actors::enemies::tnt_box::TntBoxServices;
use crate::state::{Content, ContentWorld};
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::actors::player::{ControlLock, InterruptId, InterruptReply, PlayerSlot};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// Whether the gloves' flag is set.
    pub done: bool,
    /// The alpha the foot was drawn with.
    pub drawn_alpha: Option<u8>,
}

impl TestWorld {
    /// A world with two actors, each with its marker.
    pub fn new() -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            ..Actor::default()
        });
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(actors.collect()),
                ..Framework::default()
            },
            content: Content::default(),
            time: FrameTime::new(),
            info: ActorInfo {
                spawn: Some(spawn),
                ..ActorInfo::default()
            },
            done: false,
            drawn_alpha: None,
        }
    }
}

/// The spawn hook of every kind: it fails.
fn spawn(
    _: &mut TestWorld,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    None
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
        Some(KindRef(1))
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

/// Services the unit tests do not reach.
macro_rules! never {
    ($($name:ident($($ty:ty),*) $(-> $ret:ty)?;)*) => {
        $(
            fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                unreachable!(concat!(stringify!($name), " is not reached by the unit tests"))
            }
        )*
    };
}

impl BoxingGloveServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn progress_flag(&mut self, _: GameFlag) -> bool {
        self.done
    }
    never! {
        main_player() -> PlayerSlot;
        main_player_control_lock() -> ControlLock;
        predicted_position(PlayerSlot, f32) -> Vec3;
        next_float_in(f32, f32) -> f32;
        is_stopped(ActorIndex) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        start_animation(ActorIndex, AnimationIndex);
        map_segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        update_loop_sound(ActorIndex, &Vec3, bool, SoundScriptRef) -> bool;
    }
}

impl StompingPlainsFootServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.drawn_alpha = Some(self.framework.actors.get(actor).alpha());
    }
    never! {
        main_player() -> PlayerSlot;
        is_present(PlayerSlot) -> bool;
        is_noticeable(PlayerSlot) -> bool;
        player_position(PlayerSlot) -> Vec3;
        predicted_position(PlayerSlot, f32) -> Vec3;
        animation_timer(ActorIndex) -> f32;
        is_stopped(ActorIndex) -> bool;
        has_passed(ActorIndex, f32) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        play_one_shot_at(ActorIndex, Option<&Vec3>, SoundScriptRef, f32) -> bool;
        progress_flag(GameFlag) -> bool;
        set_progress_flag(GameFlag);
        ending_cutscene_runs() -> bool;
        show_intro_text(u16, i16, u8, IntroPlacement);
        enter_pod_with_node_camera(Option<MarkerId>, Option<MarkerId>, i32, PodFlags) -> bool;
        set_theme_phase(u32);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId;
        start_shake(ShakeAxis, f32, f32) -> ShakeRef;
        start_rumble(usize, f32, f32);
        send_interrupt(PlayerSlot, InterruptId) -> InterruptReply;
        hit_from_marker(PlayerSlot, i32, Option<MarkerId>) -> bool;
        place_shadow(ActorIndex, &Vec3, f32);
    }
}

impl TntBoxServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    never! {
        main_player() -> PlayerSlot;
        player_touches_actor(ActorIndex, i32) -> bool;
        shoot(PlayerSlot, i32, i32, i32, &Vec3) -> bool;
        main_player_hit(i32, HitSource<'_>) -> bool;
        frame_count() -> i32;
        next_float_in(f32, f32) -> f32;
        is_stopped(ActorIndex) -> bool;
        has_passed(ActorIndex, f32) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        button_frames(ActorIndex, i32) -> i32;
        defer_message(ActorIndex, u32);
        set_respawn_state(ActorIndex, RespawnState) -> bool;
        scaled_model_radius(ActorIndex) -> f32;
        move_actor(ActorIndex, &mut Motion, MoveSteps) -> MoveResult;
        in_map_bounds(&Vec3) -> bool;
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        start_shake_at(ShakeAxis, f32, f32, &Vec3) -> ShakeRef;
        start_rumble(usize, f32, f32);
        fade_out_light(LightId, f32, i32) -> i32;
        add_emitter(i32) -> EmitterId;
        run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId;
        set_emitter_asset(EmitterId, u16);
        spawn_particles(EmitterId, i32);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId;
        set_standard_draw(ActorIndex, &mut DisplayList);
        set_draw_distance_of(ActorIndex);
        set_render_mode(u32);
        set_env_alpha(i32);
        cached_asset(u16) -> Option<AssetRef>;
        draw_model(&mut DisplayList, Option<&Vec3>, Option<&Vec3>, f32, Option<[f32; 2]>, Option<AssetRef>) -> bool;
    }
}

impl LightServices for TestWorld {
    never! {
        allocate_light() -> LightId;
        set_light_position(LightId, &Vec3);
        set_light_radii(LightId, [f32; 2]);
        set_light_radii_pair(LightId, f32, f32);
        set_light_colour(LightId, &IntRgb);
        set_light_channels(LightId, i32, i32, i32);
        set_light_flags(LightId, i32);
        set_light_lit(LightId, i32);
        free_light(LightId);
        light_position(LightId) -> Vec3;
        light_flags(LightId) -> i32;
        light_colour(LightId) -> IntRgb;
        light_radii(LightId) -> [f32; 2];
        nearest_light(&Vec3) -> Option<LightId>;
    }
}
