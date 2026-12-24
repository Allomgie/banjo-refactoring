//! A world of three plants, a jiggy and an exploder for the unit tests of the eyeball plant: an
//! animation that is played becomes the actor's state at once, as in the game, and what the tests
//! ask for is recorded. The oracle's cases see the calls, but not what a changed state leads to.

use super::{
    EYEBALL_PLANT, EyeballLocal, EyeballPlantServices, HOLDER_VARIANT, JiggyLink, LobServices,
};
use crate::state::{Content, ContentWorld};
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{
    ActorWorld, BoneOverridesRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::{ControlLock, InterruptId, InterruptReply, PlayerSlot};
use bt_game_core::collectibles::CollectibleRef;
use bt_game_core::subsystems::camera::controller::ControllerMode;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::particles::manager::EmitterId;

/// The plant that holds the jiggy at first, and two others.
pub(crate) const HOLDER: ActorIndex = ActorIndex(0);
pub(crate) const SECOND: ActorIndex = ActorIndex(1);
pub(crate) const THIRD: ActorIndex = ActorIndex(2);
pub(crate) const JIGGY_ACTOR: ActorIndex = ActorIndex(3);
const ACTORS: usize = 4;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// Whether the actors' animations have stopped.
    pub stopped: bool,
    /// The states entered, with their actors.
    pub played: Vec<(ActorIndex, AnimationIndex)>,
    /// The game flags set.
    pub flags: Vec<GameFlag>,
    /// The dialogs started.
    pub dialogs: Vec<u32>,
    /// The locks of the player's controls.
    pub locks: Vec<ControlLock>,
    /// The music tracks started.
    pub tracks: Vec<i32>,
    /// The actors whose sphere the main player was pushed out of.
    pub pushed_from: Vec<ActorIndex>,
}

impl TestWorld {
    /// A world whose plants are in the animation `state`; the first one holds the jiggy.
    pub fn new(state: AnimationIndex) -> TestWorld {
        let actors = (0..ACTORS).map(|slot| Actor {
            marker: Some(MarkerId(slot as _)),
            scale: 1.0,
            ..Actor::default()
        });
        let mut framework = Framework {
            actors: Actors::from_actors(actors.collect()),
            ..Framework::default()
        };
        for slot in 0..ACTORS {
            let marker = framework.markers.get_mut(MarkerId(slot as _));
            marker.set_actor_index(ActorIndex(slot as _));
        }
        for (plant, variant) in [(HOLDER, HOLDER_VARIANT), (SECOND, 9), (THIRD, 4)] {
            let this = framework.actors.get_mut(plant);
            this.ids.set_actor_id(EYEBALL_PLANT);
            this.behaviour.set_placement_value(variant);
            this.territory.set_kind_state(state.0);
            this.activity.set_drawn_this_frame(true);
            this.local.set(EyeballLocal::default());
            this.local_data[0].set(JiggyLink::default());
        }
        let mut link = JiggyLink::default();
        let jiggy = framework.actors.get(JIGGY_ACTOR).marker;
        link.jiggy.track(&framework, jiggy);
        let holder = framework.actors.get_mut(HOLDER);
        holder.lifecycle.set_kind_latch(true);
        holder.local_data[0].set(link);
        TestWorld {
            framework,
            content: Content::default(),
            time: FrameTime::from_parts(0.1, 0),
            info: ActorInfo::default(),
            stopped: false,
            played: Vec::new(),
            flags: Vec::new(),
            dialogs: Vec::new(),
            locks: Vec::new(),
            tracks: Vec::new(),
            pushed_from: Vec::new(),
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

impl LobServices for TestWorld {
    silent! {
        main_player() -> PlayerSlot = PlayerSlot(0);
        predicted_anchor_position(PlayerSlot, f32, i32) -> Vec3 = Vec3::ZERO;
    }
}

impl EyeballPlantServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.stopped
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.played.push((actor, index));
    }
    fn set_control_lock(&mut self, _: PlayerSlot, lock: ControlLock) {
        self.locks.push(lock);
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.flags.push(flag);
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        self.dialogs.push(dialog);
        0
    }
    fn push_main_player_out_of_actor_sphere(&mut self, actor: ActorIndex) {
        self.pushed_from.push(actor);
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.tracks.push(track);
    }
    silent! {
        next_unit() -> f32 = 0.5;
        next_float_in(f32, f32) -> f32 = 1.0;
        next_int_in(i32, i32) -> i32 = 0;
        has_passed(ActorIndex, f32) -> bool = false;
        player_position(PlayerSlot) -> Vec3 = Vec3::ZERO;
        in_first_person_family(PlayerSlot) -> bool = true;
        send_interrupt(PlayerSlot, InterruptId) -> InterruptReply = InterruptReply::ACCEPTED;
        set_main_camera_mode(ControllerMode);
        set_view_position_and_rotation(&Vec3, &Vec3);
        collected_state(CollectibleRef) -> i32 = 0;
        is_spawned(CollectibleRef) -> bool = false;
        spawn_collectible_now(CollectibleRef, Option<&Vec3>, u32, Option<MarkerId>) -> Option<MarkerId> = None;
        defer_message(ActorIndex, u32);
        map_segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit> = None;
        map_ray_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags, f32) -> Option<TriangleHit> = None;
        keep_out_of_sphere(&Vec3, f32, f32, KeepOutMask) -> KeepOutMask = KeepOutMask(0);
        push_players_out_of_actor(ActorIndex, &Vec3, f32);
        model_point(ActorIndex, i32) -> Vec3 = Vec3::ZERO;
        bone_overrides_of(MarkerId, u32) -> Option<BoneOverridesRef> = None;
        reset_bone_overrides(BoneOverridesRef);
        set_bone_override_weight(BoneOverridesRef, f32);
        add_bone_override(Option<BoneOverridesRef>, OverrideKind, u8, f32, Vec3);
        standard_pre_draw(ActorIndex);
        set_part_selector(i32, i32);
        explode_skeleton_at(ActorIndex, &Vec3);
        set_skeleton_section(ActorIndex, i32, i32);
        set_skeleton_sound_set(ActorIndex, i32);
        play_packed_positional_sound(i32, &Vec3, i32);
        play_packed_sound(u32);
        update_loop_sound(ActorIndex, &Vec3, bool, SoundScriptRef) -> bool = true;
        add_emitter(i32) -> EmitterId = EmitterId(1);
        set_asset(EmitterId, u16);
        run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId = EmitterId(1);
        spawn_particles(EmitterId, i32);
    }
}
