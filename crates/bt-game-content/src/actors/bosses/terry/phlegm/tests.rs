//! Tests of the goo and of [its spitter](super::super::phlegm_spitter) for what the oracle's cases do not reach: the descriptors'
//! hooks, the spitter's way from state to state, and what the original reads or writes through a null pointer.

use super::super::phlegm_spitter::{self, SpitterLocal, spitter_info, spitter_kinds};
use super::*;
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::{Actor, Actors, Framework};

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
enum Call {
    Draw(ActorIndex),
    FollowPath(ActorIndex),
}

/// A world with one actor, whose animations set the state as the framework's do, and whose kinds spawn nothing.
struct World {
    framework: Framework,
    content: crate::state::Content,
    info: ActorInfo<World>,
    calls: Vec<Call>,
    /// The player stands on the marked ground.
    in_reach: bool,
    flags: Vec<GameFlag>,
}

const ACTOR: ActorIndex = ActorIndex(0);

impl World {
    fn with(actor: Actor) -> World {
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            info: ActorInfo::default(),
            calls: Vec::new(),
            in_reach: false,
            flags: Vec::new(),
        }
    }
}

impl ActorWorld for World {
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

impl ContentWorld for World {
    fn content(&self) -> &crate::state::Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut crate::state::Content {
        &mut self.content
    }
}

/// The services a test only needs an answer of, or none.
macro_rules! answers {
    ($(fn $name:ident($($ty:ty),*) $(-> $ret:ty = $value:expr)?;)*) => {
        $(
            fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                $($value)?
            }
        )*
    };
}

impl PhlegmServices for World {
    answers! {
        fn frame_delta() -> f32 = 0.0;
        fn step_timer(&mut f32) -> bool = true;
        fn step_timer_or_expire(&mut f32) -> bool = true;
        fn chance(f32) -> bool = true;
        fn next_float_in(f32, f32) -> f32 = 1.0;
        fn main_player() -> PlayerSlot = PlayerSlot(0);
        fn main_player_position() -> Vec3 = Vec3::ZERO;
        fn main_player_noticeable() -> i32 = 1;
        fn main_transition_active() -> bool = false;
        fn start_dialog(Option<MarkerId>, u32, u32, Option<&Vec3>, i16) -> u32 = 0;
        fn turn_yaw(ActorIndex, f32, f32, f32);
        fn stick_strength_or_yaw(ActorIndex, &mut f32, StickYawOptions) -> f32 = 0.0;
        fn may_chase(ActorIndex) -> bool = false;
        fn segment_hit(&Vec3, &mut Vec3, &mut Vec3, SurfaceFlags) -> Option<TriangleHit> = None;
        fn is_stopped(ActorIndex) -> bool = true;
        fn animation_timer(ActorIndex) -> f32 = 0.0;
        fn set_model(ActorIndex, u16, u16) -> u16 = 0;
        fn model_centre(ActorIndex) -> Vec3 = Vec3::ZERO;
        fn set_part_selector(i32, i32);
        fn add_emitter(i32) -> EmitterId = EmitterId(0);
        fn set_emitter_asset(EmitterId, u16);
        fn run_particle_script(EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef) -> EmitterId =
            EmitterId(0);
        fn play_one_shot(ActorIndex, Option<&Vec3>, SoundDesc);
        fn explode_at(ActorIndex, &ShortVec3, ExploderOptions);
        fn set_exploder_section(ActorIndex, i32, i32);
        fn keep_exploder_bones(ActorIndex, &[i16]);
        fn queue_reward_spawn([u32; 5]);
        fn defer_message(ActorIndex, u32);
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.flags.push(flag);
    }
    fn floor_flags_of(&mut self, _: PlayerSlot) -> u32 {
        if self.in_reach {
            SurfaceFlags::HOT.0
        } else {
            0
        }
    }
    /// The move slows the actor down.
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        motion.speed -= 1.0;
        MoveResult(0)
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.start_animation(actor, index);
    }
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let actor = self.framework.actors.get_mut(actor);
        actor.territory.set_kind_state(index.0);
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.calls.push(Call::Draw(actor));
    }
}

type Update = fn(&mut World, ActorIndex);
type OnMessage = fn(&mut World, ActorIndex, Message, i32) -> i32;

/// Checks a descriptor's hooks of the module, and that the other two are the framework's path and `draws` calls of its draw.
fn check(info: &ActorInfo<World>, first: Update, frame: Update, answers: OnMessage, draws: usize) {
    let address = |hook: Option<Update>| hook.map(|hook| hook as usize);
    assert_eq!(address(info.first_update), Some(first as usize));
    assert_eq!(address(info.update), Some(frame as usize));
    assert_eq!(
        info.on_message.map(|hook| hook as usize),
        Some(answers as usize)
    );
    let mut world = World::with(Actor::default());
    info.alternative_update.unwrap()(&mut world, ACTOR);
    assert_eq!(world.calls, [Call::FollowPath(ACTOR)]);
    world.calls.clear();
    info.draw.unwrap()(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.calls.len(), draws);
    assert!(world.calls.iter().all(|call| *call == Call::Draw(ACTOR)));
}

#[test]
fn the_kinds_are_registered_with_their_descriptors() {
    let kinds = phlegm_kinds::<World>().into_iter().chain(spitter_kinds());
    let kinds: Vec<_> = kinds
        .map(|(id, entry)| {
            assert_eq!((entry.info)().actor_id, id);
            (id.0, entry.data.overlay.0, entry.data.offset)
        })
        .collect();
    let expected = [
        (0x398, 271, 0xB58),
        (0x399, 271, 0xBA0),
        (0x3A0, 271, 0xBE8),
    ];
    assert_eq!(kinds, expected);
}

#[test]
fn the_descriptors_hold_the_hooks_of_their_modules() {
    let ball = ball_info::<World>();
    check(&ball, ball_first_update, ball_update, ball_on_message, 1);
    assert_eq!(ball.handlers, Some(HandlersRef::DAMAGEABLE));
    let blob = blob_info::<World>();
    check(&blob, blob_first_update, blob_update, blob_on_message, 1);
    assert_eq!(blob.handlers, Some(HandlersRef::DAMAGEABLE));
    let spitter = spitter_info::<World>();
    check(
        &spitter,
        phlegm_spitter::first_update,
        phlegm_spitter::update,
        phlegm_spitter::on_message,
        0,
    );
    assert_eq!(spitter.handlers, None);
}

#[test]
fn the_ball_keeps_the_motion_that_its_move_leaves() {
    let mut actor = Actor::default();
    actor.territory.set_kind_state(FLYING.0);
    actor.local.set(Motion {
        speed: 5.0,
        ..Motion::default()
    });
    let mut world = World::with(actor);
    ball_update(&mut world, ACTOR);
    assert_eq!(local::<World, Motion>(&world, ACTOR).speed, 4.0);
}

#[test]
fn the_spitter_warns_once_and_then_spits_with_pauses() {
    let mut actor = Actor::default();
    actor.local.set(SpitterLocal::default());
    let mut world = World::with(actor);
    world.in_reach = true;
    let mut states = Vec::new();
    phlegm_spitter::on_message(&mut world, ACTOR, Message::ACTIVATED, 0);
    for _ in 0..3 {
        phlegm_spitter::update(&mut world, ACTOR);
        states.push(state(&world, ACTOR).0);
    }
    // She talks until the dialog ends.
    phlegm_spitter::on_message(&mut world, ACTOR, Message::DIALOG_ENDED, 0);
    for _ in 0..3 {
        phlegm_spitter::update(&mut world, ACTOR);
        states.push(state(&world, ACTOR).0);
    }
    assert_eq!(states, [2, 4, 4, 3, 2, 3]);
    assert_eq!(world.flags, [GameFlag(0x1A6), GameFlag(0x170)]);
}

#[test]
#[should_panic(expected = "phlegm ball: blob spawn failed")]
fn a_blob_that_is_not_spawned_stops_the_port() {
    ball_on_message(
        &mut World::with(Actor::default()),
        ACTOR,
        Message::AFTER_LOOP,
        0,
    );
}

#[test]
#[should_panic(expected = "phlegm spitter: goo ball spawn failed")]
fn a_ball_that_is_not_spawned_stops_the_port() {
    phlegm_spitter::spit(&mut World::with(Actor::default()), ACTOR);
}

#[test]
#[should_panic(expected = "goo is shot by an attacker")]
fn a_shot_without_an_attacker_stops_the_port() {
    blob_on_message(&mut World::with(Actor::default()), ACTOR, Message::SHOT, 0);
}

#[test]
#[should_panic(expected = "the reply register names the blob's exploder")]
fn an_explosion_without_an_exploder_stops_the_port() {
    blob_on_message(
        &mut World::with(Actor::default()),
        ACTOR,
        Message::EXPLODED,
        0,
    );
}
