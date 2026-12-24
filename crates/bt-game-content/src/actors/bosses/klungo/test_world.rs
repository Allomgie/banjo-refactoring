//! A world of two actors for the unit tests of the forcefield and the phial: the throw, the
//! trail, and what the oracle's cases cannot reach (rule 20). It answers what these ask with
//! values that are made up; every other service is not reached.

use super::phial;
use super::shared::KlungoPartsServices;
use crate::state::{Content, ContentWorld};
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef, ParticleScriptRef};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;
use bt_render::sprite::frame_animator::AnimationKey;

/// The phial (or the forcefield), and the trail.
pub(super) const PART: ActorIndex = ActorIndex(0);
pub(super) const TRAIL: ActorIndex = ActorIndex(1);

/// The world of the tests.
pub(super) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    pub time: FrameTime,
    /// Where the player is going to be, and the seconds asked for.
    pub target: Vec3,
    pub lead: f32,
    /// The kinds of the spawns.
    pub spawned: Vec<ActorId>,
    /// The frames and places of the sprites that were drawn.
    pub drawn: Vec<(i32, Vec3)>,
}

impl TestWorld {
    /// A world with a phial and a trail, each with its marker and its blocks.
    pub fn new() -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            ..Actor::default()
        });
        let mut actors: Vec<Actor> = actors.collect();
        for (actor, info) in actors
            .iter_mut()
            .zip([phial::phial_info::<Self>(), phial::trail_info::<Self>()])
        {
            let make = info.data_blocks[0].expect("block 0");
            actor.local_data[0] = make();
        }
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(actors),
                ..Framework::default()
            },
            content: Content::default(),
            time: FrameTime::new(),
            target: Vec3::ZERO,
            lead: 0.0,
            spawned: Vec::new(),
            drawn: Vec::new(),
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
        unreachable!("the parts read no descriptor")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the parts spawn nothing at once")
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

impl LightServices for TestWorld {
    fn allocate_light(&mut self) -> LightId {
        LightId(3)
    }
    fn set_light_position(&mut self, _: LightId, _: &Vec3) {}
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {}
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {}
    never! {
        set_light_radii(LightId, [f32; 2]);
        set_light_channels(LightId, i32, i32, i32);
        set_light_flags(LightId, i32);
        set_light_lit(LightId, i32);
        free_light(LightId);
        light_position(LightId) -> Vec3;
        light_flags(LightId) -> i32;
        light_colour(LightId) -> IntRgb;
        nearest_light(&Vec3) -> Option<LightId>;
        light_radii(LightId) -> [f32; 2];
    }
}

impl KlungoPartsServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn chance(&mut self, _: f32) -> bool {
        true
    }
    fn next_float_in(&mut self, low: f32, _: f32) -> f32 {
        low
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(0)
    }
    fn predicted_anchor_position(&mut self, _: PlayerSlot, seconds: f32, _: i32) -> Vec3 {
        self.lead = seconds;
        self.target
    }
    fn defer_spawn(&mut self, id: ActorId, _: &Vec3, _: f32, _: u32) {
        self.spawned.push(id);
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: Option<&Vec3>, _: SoundDesc) {}
    /// Moves by the velocity, as the step does in the open.
    fn move_actor(&mut self, actor: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        let delta = self.time.delta();
        let this = self.framework.actors.get_mut(actor);
        this.position.x += motion.velocity.x * delta;
        this.position.y += motion.velocity.y * delta;
        this.position.z += motion.velocity.z * delta;
        MoveResult::NONE
    }
    fn in_map_bounds(&mut self, _: &Vec3) -> bool {
        true
    }
    fn drawn_point_or_position(&mut self, marker: MarkerId, _: i32) -> Vec3 {
        self.framework
            .actors
            .get(ActorIndex(marker.0.into()))
            .position
    }
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let actor = self.framework.actors.get_mut(actor);
        actor.territory.set_kind_state(index.0);
    }
    fn animator_frame(&mut self, _: u8) -> i32 {
        0
    }
    fn camera_rotation(&mut self) -> Vec3 {
        Vec3::ZERO
    }
    fn set_draw_distance_of(&mut self, _: ActorIndex) {}
    fn set_standard_pre_draw(&mut self, _: ActorIndex) {}
    fn cached_asset(&mut self, _: u16) -> Option<AssetRef> {
        None
    }
    fn set_sprite_combine_mode(&mut self, _: u32) {}
    fn begin_sprite_batch(&mut self, _: &mut DisplayList, _: Option<AssetRef>) {}
    fn set_keep_small(&mut self, _: u32) {}
    fn set_sprite_roll(&mut self, _: f32) {}
    fn draw_batched_billboard(
        &mut self,
        _: &mut DisplayList,
        frame: i32,
        position: &Vec3,
        _: &Vec3,
        _: i32,
    ) {
        self.drawn.push((frame, *position));
    }
    fn end_sprite_batch(&mut self, _: &mut DisplayList) {}
    never! {
        model_centre(ActorIndex) -> Vec3;
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef);
        fade_out_light(LightId, f32, i32) -> i32;
        update_loop_sound(ActorIndex, &Vec3, bool, SoundDesc) -> bool;
        set_loop_volume(ActorIndex, u32);
        play_footsteps(ActorIndex, &[f32]);
        follow_path(ActorIndex);
        set_path_speed(ActorIndex, f32);
        set_snap_to_floor(ActorIndex);
        segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit>;
        cutscene_runs(i32) -> bool;
        start_dialog(Option<MarkerId>, u32, u32, &Vec3, i16) -> u32;
        main_enter_pod_with_node_camera(Option<MarkerId>, Option<MarkerId>, i32, PodFlags) -> bool;
        run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId;
        set_initial_rotation(EmitterId, i16, i16, i16);
        spawn_particles(EmitterId, i32);
        create_animator(i32) -> u8;
        destroy_animator(u8);
        set_animator_frame_count(u8, i32);
        set_animator_duration(u8, f32);
        set_animator_keys(u8, &[AnimationKey]);
        set_standard_draw(ActorIndex, &mut DisplayList);
        prepare_model_override(MarkerId);
        draw_model(&mut DisplayList, Option<&Vec3>, Option<&Vec3>, f32, Option<[f32; 2]>, Option<AssetRef>) -> bool;
    }
}
