//! A world of one armoured caveman and an attacker for the unit tests: an animation that is played
//! becomes the caveman's state at once and the game flags are kept, as in the game. The oracle's
//! cases see the calls, but not what a changed state or flag leads to.

use super::{
    ARMOURED_CAVEMAN, ArmouredCavemanServices, CAVEMEN, CollectibleRef, FIRST_PLACEMENT, GameFlag,
};
use crate::state::{Content, ContentWorld};
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::particles::manager::EmitterId;
use std::collections::BTreeSet;

pub(crate) const OWN: ActorIndex = ActorIndex(0);
/// The marker of the attacker.
pub(crate) const ATTACKER: MarkerId = MarkerId(1);

/// The fall a move leaves in the motion.
pub(crate) const FALL: f32 = -3.0;

/// The world of the tests.
pub(crate) struct TestWorld {
    pub framework: Framework,
    pub content: Content,
    info: ActorInfo<TestWorld>,
    /// Whether the caveman's animation has stopped.
    pub stopped: bool,
    /// Whether an egg bounces off the caveman in this frame.
    pub egg_bounces: bool,
    /// The states entered.
    pub played: Vec<AnimationIndex>,
    /// The game flags that are set.
    pub flags: BTreeSet<u16>,
    /// The dialogs started.
    pub dialogs: Vec<u32>,
    /// The collectibles spawned, with how they come.
    pub collectibles: Vec<(CollectibleRef, u32)>,
    /// How often the caveman turned.
    pub turns: usize,
}

impl TestWorld {
    /// A world whose caveman has this number and stands in the animation `state`.
    pub fn new(number: i32, state: AnimationIndex) -> TestWorld {
        let actors = (0..2).map(|slot| Actor {
            marker: Some(MarkerId(slot)),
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
        this.ids.set_actor_id(ARMOURED_CAVEMAN);
        this.behaviour
            .set_placement_value((FIRST_PLACEMENT + number) as _);
        this.territory.set_kind_state(state.0);
        this.local.set(Motion::default());
        TestWorld {
            framework,
            content: Content::default(),
            info: ActorInfo::default(),
            stopped: false,
            egg_bounces: false,
            played: Vec::new(),
            flags: BTreeSet::new(),
            dialogs: Vec::new(),
            collectibles: Vec::new(),
            turns: 0,
        }
    }

    /// Whether the caveman is marked for deletion.
    pub fn is_gone(&self) -> bool {
        let this = self.framework.actors.get(OWN);
        this.lifecycle.pending_delete()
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

impl ArmouredCavemanServices for TestWorld {
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag.0)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.flags.insert(flag.0);
    }
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
        let set = |bit: &i32| self.flags.contains(&first.offset(*bit).0);
        (0..bits).filter(set).map(|bit| 1 << bit).sum()
    }
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32) {
        for bit in 0..bits {
            let flag = first.offset(bit).0;
            if value & 1 << bit != 0 {
                self.flags.insert(flag);
            } else {
                self.flags.remove(&flag);
            }
        }
    }
    fn count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32 {
        assert_eq!(count, CAVEMEN);
        self.progress_counter(first, count).count_ones() as i32
    }
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        _: Option<&Vec3>,
        mode: u32,
        _: Option<MarkerId>,
    ) {
        self.collectibles.push((item, mode));
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.stopped
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.played.push(index);
    }
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        motion.vertical = FALL;
        MoveResult(0)
    }
    fn turn_yaw(&mut self, _: ActorIndex, _: f32, _: f32, _: f32) {
        self.turns += 1;
    }
    fn keep_out_of_cylinder(
        &mut self,
        _: &Vec3,
        _: f32,
        _: f32,
        _: f32,
        _: KeepOutMask,
    ) -> KeepOutMask {
        match self.egg_bounces {
            true => KeepOutMask::EGGS,
            false => KeepOutMask::PLAYERS,
        }
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        self.dialogs.push(dialog);
        0
    }
    silent! {
        next_float_in(f32, f32) -> f32 = 0.0;
        request_constant(usize, f32, f32);
        start_shake(ShakeAxis, f32, f32) -> ShakeRef = ShakeRef(0);
        ending_cutscene_runs() -> bool = false;
        collected_state(CollectibleRef) -> i32 = 0;
        has_passed(ActorIndex, f32) -> bool = false;
        has_transformation_in(PlayerSlot, TransformationMask) -> bool = false;
        spawn_hit_sparks(ActorIndex, Option<MarkerId>);
        model_centre(ActorIndex) -> Vec3 = Vec3::ZERO;
        queue_reward_spawn([u32; 5]);
        set_shot_scaled(&[f32; 4], f32);
        play_one_shot_at(ActorIndex, Option<&Vec3>, SoundScriptRef, f32) -> bool = false;
        play_one_shot_at_any(ActorIndex, Option<&Vec3>, SoundScriptRef, &[f32]) -> bool = false;
        run_sound_script(Option<SourceId>, Option<&Vec3>, Option<SoundScriptRef>) -> Option<SourceId> = None;
        set_source_sound(SourceId, i32);
        set_source_pitch(SourceId, f32);
        set_source_volume(SourceId, u32);
        play_source(Option<SourceId>);
        create_from_script(&Vec3, Option<&Vec3>, f32, i32, ParticleScriptRef) -> EmitterId = EmitterId(1);
    }
}
