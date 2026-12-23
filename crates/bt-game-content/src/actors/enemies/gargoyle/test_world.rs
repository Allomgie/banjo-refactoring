//! A world of a few actors for the unit tests of the gargoyle's and the stone dart gun's branches the oracle's cases cannot reach
//! (rule 20): the spawns that fail, the gun without a base prop and the hooks' places. It answers what these branches ask;
//! every other service is not reached.

use super::GargoyleServices;
use super::lob::LobServices;
use crate::actors::enemies::stone_dart_gun::StoneDartGunServices;
use crate::state::{Content, ContentWorld};
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{
    ActorWorld, BoneOverridesRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::effects::water::BounceHook;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::particles::manager::EmitterId;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// The hook a burst gave its emitter.
    pub bounce_hook: Option<BounceHook<TestWorld>>,
    /// The effects made from a script: where, how many particles, the script.
    pub effects: Vec<(Vec3, i32, ParticleScriptRef)>,
    /// The points a base prop was looked for near.
    pub searched: Vec<Vec3>,
}

impl TestWorld {
    /// What a move leaves of an actor's motion.
    pub const MOVED: Motion = Motion {
        anchor: Vec3::ZERO,
        speed: 0.0,
        velocity: Vec3::ZERO,
        vertical: -9.0,
    };

    /// A world with one actor, the index 0.
    pub fn new() -> TestWorld {
        let marker = MarkerId(0);
        let actor = Actor {
            marker: Some(marker),
            position: Vec3::new(3.0, 0.0, 4.0),
            scale: 1.0,
            ..Actor::default()
        };
        let mut framework = Framework {
            actors: Actors::from_actors(vec![actor]),
            ..Framework::default()
        };
        framework
            .markers
            .get_mut(marker)
            .set_actor_index(ActorIndex(0));
        TestWorld {
            framework,
            content: Content::default(),
            time: FrameTime::new(),
            info: ActorInfo::default(),
            bounce_hook: None,
            effects: Vec::new(),
            searched: Vec::new(),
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
    /// The registry has no kinds: every spawn fails.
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

impl LobServices for TestWorld {
    never! {
        main_player() -> PlayerSlot;
        predicted_anchor_position(PlayerSlot, f32, i32) -> Vec3;
    }
}

impl GargoyleServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn add_emitter(&mut self, _: i32) -> EmitterId {
        EmitterId(1)
    }
    fn set_bounce_hook(&mut self, _: EmitterId, hook: BounceHook<Self>) {
        self.bounce_hook = Some(hook);
    }
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        _: Option<&Vec3>,
        _: Option<&Vec3>,
        _: f32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        emitter
    }
    fn spawn_particles(&mut self, _: EmitterId, _: i32) {}
    fn create_from_script(
        &mut self,
        position: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId {
        self.effects.push((*position, count, script));
        EmitterId(2)
    }
    fn play_packed_positional_sound(&mut self, _: i32, _: &Vec3, _: i32) {}
    fn stop_loop_sound(&mut self, _: ActorIndex) {}
    fn fade_out_light(&mut self, _: LightId, _: f32, _: i32) -> i32 {
        0
    }
    never! {
        player_position(PlayerSlot) -> Vec3;
        is_noticeable(PlayerSlot) -> bool;
        push_players_out_of_actor_scaled(ActorIndex, &Vec3);
        probe_floor_ahead(ActorIndex) -> bool;
        frame_masked(i32) -> i32;
        next_float_in(f32, f32) -> f32;
        next_int_in(i32, i32) -> i32;
        animation_timer(ActorIndex) -> f32;
        is_stopped(ActorIndex) -> bool;
        has_passed(ActorIndex, f32) -> bool;
        play_animation(ActorIndex, AnimationIndex);
        button_frames(ActorIndex, i32) -> i32;
        set_loop_pitch(ActorIndex, f32);
        update_loop_sound(ActorIndex, &Vec3, bool, SoundScriptRef) -> bool;
        update_loop_sound_in_range(ActorIndex, &Vec3, bool, Option<i32>, SoundScriptRef);
        defer_message(ActorIndex, u32);
        bone_overrides_of(MarkerId, u32) -> Option<BoneOverridesRef>;
        add_bone_override(Option<BoneOverridesRef>, OverrideKind, u8, f32, Vec3);
        scaled_model_radius(ActorIndex) -> f32;
        explode_skeleton(ActorIndex, &Vec3, [i32; 2]);
        set_skeleton_sound_set(ActorIndex, i32);
        set_respawn_state(ActorIndex, RespawnState) -> bool;
        map_ray_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags, f32) -> Option<TriangleHit>;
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

impl StoneDartGunServices for TestWorld {
    fn nearest_prop_position_by_id_flat(&mut self, _: i32, _: &Vec3) -> Option<Vec3> {
        None
    }
    fn first_prop_with_id_near(&mut self, _: i32, position: &Vec3) -> Option<NodePropRef> {
        self.searched.push(*position);
        None
    }
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        *motion = Self::MOVED;
        MoveResult::NONE
    }
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    never! {
        push_players_out_of_actor_column(ActorIndex, i32, i32);
        animation_timer(ActorIndex) -> f32;
        set_animation_timer(ActorIndex, f32);
        has_passed(ActorIndex, f32) -> bool;
        start_animation(ActorIndex, AnimationIndex);
        play_animation(ActorIndex, AnimationIndex);
        button_frames(ActorIndex, i32) -> i32;
        stick(ActorIndex) -> [f32; 2];
        play_one_shot(ActorIndex, &Vec3, SoundScriptRef);
        play_one_shot_at(ActorIndex, Option<&Vec3>, SoundScriptRef, f32) -> bool;
        set_loop_pitch(ActorIndex, f32);
        update_loop_sound(ActorIndex, &Vec3, bool, SoundScriptRef) -> bool;
        play_positional_sound_muffled_underwater(i32, f32, i32, &Vec3, f32, f32);
        defer_message(ActorIndex, u32);
        yaw_relative_to(f32) -> i32;
        run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId;
        set_emitter_min_y(EmitterId, i16);
        spawn_particles(EmitterId, i32);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId;
        set_part_selector(i32, i32);
        set_standard_draw(ActorIndex, &mut DisplayList);
    }
}
