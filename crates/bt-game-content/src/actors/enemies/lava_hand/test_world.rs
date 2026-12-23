//! A world of a few actors for the unit tests of the lava hand's and the wall snake's branches the
//! oracle's cases cannot reach (rule 20): the spawns that fail, the bones a model lacks and the
//! kinds' places. It answers what these branches ask; every other service is not reached.

use super::LavaHandServices;
use crate::actors::enemies::wall_snake::WallSnakeServices;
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
    ActorWorld, AssetRef, EmitterSetting, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// The actors the next spawns make; a spawn without one fails.
    pub spawns: Vec<ActorIndex>,
    /// The models given to actors.
    pub models: Vec<(ActorIndex, u16)>,
    /// What the next draw of a bone answers.
    pub drawn_bone: i32,
    /// The bone the models have, and where it is.
    pub bone: Option<(i32, Vec3)>,
    /// The points the light was moved to, and its last radii.
    pub light_points: Vec<Vec3>,
    pub light_radii: [f32; 2],
    /// Where a model was drawn.
    pub drawn: Vec<Vec3>,
    /// How many flames were thrown.
    pub thrown: usize,
}

impl TestWorld {
    /// A world with a hand, the index 0, and two more actors, each with its marker.
    pub fn new() -> TestWorld {
        let actors = (0..3).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            position: Vec3::new(3.0, 0.0, 4.0),
            scale: 1.0,
            ..Actor::default()
        });
        let mut framework = Framework {
            actors: Actors::from_actors(actors.collect()),
            ..Framework::default()
        };
        for slot in 0..3 {
            let marker = framework.markers.get_mut(MarkerId(slot));
            marker.set_actor_index(ActorIndex(usize::from(slot)));
            marker.stamp.set_number(100 + i32::from(slot));
        }
        TestWorld {
            framework,
            content: Content::default(),
            time: FrameTime::new(),
            info: ActorInfo {
                spawn: Some(spawn),
                ..ActorInfo::default()
            },
            spawns: Vec::new(),
            models: Vec::new(),
            drawn_bone: 0,
            bone: None,
            light_points: Vec::new(),
            light_radii: [0.0; 2],
            drawn: Vec::new(),
            thrown: 0,
        }
    }
}

/// The spawn hook of every kind.
fn spawn(
    world: &mut TestWorld,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    world.spawns.pop()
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

impl LavaHandServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn next_int_in(&mut self, _: i32, _: i32) -> i32 {
        self.drawn_bone
    }
    fn set_model(&mut self, actor: ActorIndex, model: u16, _: u16) -> u16 {
        self.models.push((actor, model));
        model
    }
    fn bone_position(&mut self, _: ActorIndex, bone: i32) -> Option<Vec3> {
        self.bone
            .and_then(|(own, point)| (own == bone).then_some(point))
    }
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        _: Option<&Vec3>,
        _: Option<&Vec3>,
        _: f32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        self.thrown += 1;
        emitter
    }
    fn standard_pre_draw(&mut self, _: ActorIndex) {}
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
        Some(AssetRef(u32::from(id)))
    }
    fn set_env_alpha(&mut self, _: i32) {}
    fn set_render_mode(&mut self, _: u32) {}
    fn draw_model(
        &mut self,
        _: &mut DisplayList,
        position: Option<&Vec3>,
        _: Option<&Vec3>,
        _: f32,
        _: Option<[f32; 2]>,
        _: Option<AssetRef>,
    ) -> bool {
        self.drawn.extend(position);
        true
    }
    never! {
        main_player() -> PlayerSlot;
        player_position(PlayerSlot) -> Vec3;
        next_unit() -> f32;
        next_float_in(f32, f32) -> f32;
        animation_timer(ActorIndex) -> f32;
        is_stopped(ActorIndex) -> bool;
        has_passed(ActorIndex, f32) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        button_frames(ActorIndex, i32) -> i32;
        set_loop_pitch(ActorIndex, f32);
        set_loop_volume(ActorIndex, u32);
        stop_loop_sound(ActorIndex);
        update_loop_sound(ActorIndex, &Vec3, bool, SoundScriptRef) -> bool;
        play_packed_positional_sound(i32, &Vec3, i32);
        defer_message(ActorIndex, u32);
        set_respawn_state(ActorIndex, RespawnState) -> bool;
        set_standard_draw(ActorIndex, &mut DisplayList);
    }
}

impl LightServices for TestWorld {
    fn set_light_position(&mut self, _: LightId, position: &Vec3) {
        self.light_points.push(*position);
    }
    fn set_light_radii_pair(&mut self, _: LightId, inner: f32, outer: f32) {
        self.light_radii = [inner, outer];
    }
    never! {
        allocate_light() -> LightId;
        set_light_radii(LightId, [f32; 2]);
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

impl WallSnakeServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    never! {
        main_player() -> PlayerSlot;
        player_height(PlayerSlot) -> f32;
        frame_count() -> i32;
        animation_timer(ActorIndex) -> f32;
        is_stopped(ActorIndex) -> bool;
        has_passed(ActorIndex, f32) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        button_frames(ActorIndex, i32) -> i32;
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        set_respawn_state(ActorIndex, RespawnState) -> bool;
        probe_floor_ahead(ActorIndex) -> bool;
        drops_reward(ActorIndex) -> bool;
        queue_reward_spawn([u32; 5]);
        set_part_selector(i32, i32);
        set_standard_draw(ActorIndex, &mut DisplayList);
        bone_position(i32) -> Vec3;
        add_emitter(i32) -> EmitterId;
        set_emitter_asset_type_from(EmitterId, u16);
        run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId;
        configure_emitter(EmitterId, EmitterSetting);
        spawn_particles(EmitterId, i32);
    }
}
