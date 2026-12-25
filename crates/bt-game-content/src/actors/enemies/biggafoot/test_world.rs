//! A world of a biggafoot and its projectile for the unit tests: an animation that is played
//! becomes the actor's state at once, as in the game, and what the tests ask for is recorded. The
//! oracle's cases see the calls, but not what a changed state leads to.

use super::projectile::state::FLY;
use super::projectile::{Flight, PROJECTILE};
use super::{
    ApproachDialog, AssetRef, BIGGAFOOT, BiggafootServices, ExploderOptions, FoundProp, GameFlag,
    PodFlags, PodOwner,
};
use crate::state::{Content, ContentWorld};
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::particles::manager::EmitterId;

pub(crate) const OWN: ActorIndex = ActorIndex(0);
pub(crate) const THROWN: ActorIndex = ActorIndex(1);
/// The time of a frame.
const FRAME: f32 = 0.5;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    time: FrameTime,
    info: ActorInfo<TestWorld>,
    /// Whether the actors' animations have stopped, and have passed the mark that is asked for.
    pub stopped: bool,
    pub passed: bool,
    /// The states entered, with their actors.
    pub played: Vec<(ActorIndex, AnimationIndex)>,
    /// The dialogs started.
    pub dialogs: Vec<u32>,
    /// The fixed shots shown.
    pub shots: Vec<i32>,
    /// The reverbs of the countdown's sounds.
    pub reverbs: Vec<i32>,
    /// The actors that exploded.
    pub exploded: Vec<ActorIndex>,
}

impl TestWorld {
    /// A world whose biggafoot is in the animation `state`, with a projectile that lands in the next
    /// frame.
    pub fn new(state: AnimationIndex) -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
            kind: Some(KindRef(1)),
            scale: 1.0,
            ..Actor::default()
        });
        let mut framework = Framework {
            actors: Actors::from_actors(actors.collect()),
            ..Framework::default()
        };
        for slot in 0..2 {
            let marker = framework.markers.get_mut(MarkerId(slot));
            marker.set_actor_index(ActorIndex(slot.into()));
        }
        let this = framework.actors.get_mut(OWN);
        this.ids.set_actor_id(BIGGAFOOT);
        this.territory.set_kind_state(state.0);
        this.behaviour.set_accepts_messages(true);
        this.local.set(Motion::default());
        let thrown = framework.actors.get_mut(THROWN);
        thrown.ids.set_actor_id(PROJECTILE);
        thrown.territory.set_kind_state(FLY.0);
        thrown.timer = FRAME;
        thrown.local.set(Flight {
            seconds: 1.0,
            ..Flight::default()
        });
        TestWorld {
            framework,
            content: Content::default(),
            time: FrameTime::from_parts(FRAME, 0),
            info: super::info(),
            stopped: false,
            passed: false,
            played: Vec::new(),
            dialogs: Vec::new(),
            shots: Vec::new(),
            reverbs: Vec::new(),
            exploded: Vec::new(),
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
    /// Every actor that is asked is the biggafoot.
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

impl BiggafootServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.stopped
    }
    fn has_passed(&mut self, _: ActorIndex, _: f32) -> bool {
        self.passed
    }
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.play_animation(actor, index);
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.played.push((actor, index));
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        self.dialogs.push(dialog);
        0
    }
    fn main_start_fixed_camera(&mut self, _: Option<MarkerId>, node: i32, _: PodFlags) -> i32 {
        self.shots.push(node);
        0
    }
    fn set_source_reverb(&mut self, _: Option<SourceId>, reverb: i32) {
        self.reverbs.push(reverb);
    }
    fn explode(&mut self, source: ActorIndex, _: Option<&Vec3>, _: ExploderOptions) {
        self.exploded.push(source);
    }
    silent! {
        main_player() -> PlayerSlot = PlayerSlot(0);
        is_present(PlayerSlot) -> i32 = 0;
        is_noticeable(PlayerSlot) -> bool = false;
        player_position(PlayerSlot) -> Vec3 = Vec3::ZERO;
        add_aim_offset(PlayerSlot, &mut Vec3) -> f32 = 0.0;
        set_input_frozen_of(PlayerSlot, bool);
        in_special_sequence() -> bool = false;
        ending_cutscene_runs() -> bool = false;
        progress_flag(GameFlag) -> bool = false;
        set_progress_flag(GameFlag);
        clear_progress_flag(GameFlag);
        store_progress_flag(GameFlag, i32);
        props_of_id_and_selector(i32, i32) -> Vec<FoundProp> = Vec::new();
        animation_timer(ActorIndex) -> f32 = 1.0;
        animation_id(ActorIndex) -> i32 = 0;
        turn_yaw(ActorIndex, f32, f32, f32);
        move_actor(ActorIndex, &mut Motion, MoveSteps) -> MoveResult = MoveResult(0);
        defer_message(ActorIndex, u32);
        keep_out_of_sphere(&Vec3, f32, f32, KeepOutMask) -> KeepOutMask = KeepOutMask(0);
        keep_out_of_turned_box(&Vec3, &Vec3, &Vec3, &Vec3, KeepOutMask) -> KeepOutMask = KeepOutMask(0);
        push_caught_players(i32, &Vec3);
        approach(ActorIndex, &Vec3, &ApproachDialog) -> Option<u32> = None;
        set_shot_scaled(&[f32; 4], f32);
        main_enter_pod(Option<MarkerId>, PodOwner, PodFlags) -> bool = true;
        main_leave_pod(bool) -> i32 = 0;
        main_start_node_camera(Option<MarkerId>, i32, PodFlags) -> i32 = 0;
        main_node_camera_passed(f32) -> bool = true;
        morph_model(ActorIndex, Option<AssetRef>, i32, &[f32]);
        standard_pre_draw(ActorIndex);
        play_in_channel(usize, i32, &Vec3, SoundScriptRef);
        play_one_shot(ActorIndex, Option<&Vec3>, SoundScriptRef);
        play_one_shot_at(ActorIndex, Option<&Vec3>, SoundScriptRef, f32) -> bool = false;
        play_one_shot_at_any(ActorIndex, Option<&Vec3>, SoundScriptRef, &[f32]) -> bool = false;
        run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId> = None;
        play_source(Option<SourceId>);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId = EmitterId(1);
        set_exploder_speed(ActorIndex, f32, f32);
        set_exploder_section(ActorIndex, i32, i32);
    }
}
