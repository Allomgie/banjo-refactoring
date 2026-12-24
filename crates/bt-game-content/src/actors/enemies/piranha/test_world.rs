//! A world with a school and one more actor for the unit tests of the piranha's branches the
//! oracle's cases do not see (rule 20). It answers what these branches ask; every other service is
//! not reached.

use super::PiranhaServices;
use crate::state::{Content, ContentWorld};
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef, ParticleScriptRef};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::AnchorId;
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// Whether the player is in the school's territory.
    pub in_territory: bool,
    /// The flags stored.
    pub flags: Vec<(GameFlag, i32)>,
}

impl TestWorld {
    /// A world with a school, the index 0, and one more actor, each with its marker.
    pub fn new() -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            ..Actor::default()
        });
        let mut framework = Framework {
            actors: Actors::from_actors(actors.collect()),
            ..Framework::default()
        };
        for slot in 0..2 {
            let marker = framework.markers.get_mut(MarkerId(slot));
            marker.set_actor_index(ActorIndex(usize::from(slot)));
        }
        TestWorld {
            framework,
            content: Content::default(),
            time: FrameTime::new(),
            info: ActorInfo::default(),
            in_territory: false,
            flags: Vec::new(),
        }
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

impl PiranhaServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    /// As the real one, the animation becomes the state.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
    }
    fn next_float_in(&mut self, _: f32, high: f32) -> f32 {
        high
    }
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
        self.flags.push((flag, value));
    }
    fn player_in_territory(&mut self, _: ActorIndex) -> bool {
        self.in_territory
    }
    never! {
        next_int_in(i32, i32) -> i32;
        finish_source(SourceId);
        progress_flag(GameFlag) -> bool;
        in_cutscene() -> bool;
        main_player_anchor(AnchorId) -> Vec3;
        main_player_yaw() -> f32;
        main_player_velocity() -> Vec3;
        main_player_hit(i32, HitSource<'_>) -> bool;
        map_segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;
        map_sweep_hit(&Vec3, &mut Vec3, f32, &mut Vec3, i32, SurfaceFlags) -> Option<TriangleHit>;
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId;
        model_of(MarkerId) -> Option<AssetRef>;
        cached_asset(u16) -> Option<AssetRef>;
        set_env_alpha(i32);
        set_render_mode(u32);
        draw_model(&mut DisplayList, Option<&Vec3>, Option<&Vec3>, f32, Option<[f32; 2]>, Option<AssetRef>) -> bool;
    }
}
