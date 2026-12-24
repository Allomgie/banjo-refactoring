//! Tests of what the oracle's cases do not reach: the descriptor's hooks, the change from one state to another (the oracle's stub
//! of the animation leaves the state as it is), and a drawn point that is missing. The tests of the parts use the same world.

use super::arena_pod::ARENA_POD;
use super::egg_shot::EGG_SHOT;
use super::platform::PLATFORM;
use super::shared::{DragonPartsServices, dragon_of, join_dragon, part_kinds};
use super::*;
use crate::kind::KindState;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::{Actor, Actors, Framework};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::particles::manager::EmitterId;

/// What the world was asked for, as far as a test looks at it.
#[derive(Debug, PartialEq)]
pub(super) enum Call {
    Burst(i32),
    Draw(ActorIndex),
    Explode(ActorIndex),
    FollowPath(ActorIndex),
    Jiggy(Vec3, u32),
    Lock(ControlLock),
    Particles(Vec3, ParticleScriptRef),
    Sound(Vec3, SoundDesc),
    SetPart(i32, i32),
    Theme(u32),
}

/// A world with one dragon, and one of its parts if there is one. The animations set the state as the framework's do.
pub(super) struct World {
    pub(super) framework: Framework,
    pub(super) content: crate::state::Content,
    pub(super) calls: Vec<Call>,
    /// The progress flags that are set.
    flags: Vec<GameFlag>,
    /// The point of the drawn mouth, if it was drawn.
    mouth: Option<Vec3>,
    /// The time of the frame.
    pub(super) delta: f32,
    /// Whether a flying part hits something.
    pub(super) hits: bool,
    /// The one kind that is looked up: nothing spawns it.
    info: ActorInfo<World>,
}

/// The place of a part in the world of [`part_world`].
pub(super) const PART: ActorIndex = ActorIndex(1);

/// A dragon in a state and a part of its arena: the dragon is its partner, `local` its local block.
pub(super) fn part_world<T: KindState>(dragon: AnimationIndex, local: T) -> World {
    let mut world = World::in_state(dragon);
    let part = world.framework.actors.push();
    assert_eq!(part, PART);
    let marker = MarkerId(5);
    let slot = world.framework.markers.get_mut(marker);
    slot.set_actor_index(part);
    let mut actor = Actor {
        marker: Some(marker),
        partner: Some(MarkerId(3)),
        ..Actor::default()
    };
    actor.local.set(local);
    *world.framework.actors.get_mut(part) = actor;
    world
}

/// Whether the kind's alternative update is the framework's path follower.
pub(super) fn follows_its_path(info: &ActorInfo<World>) -> bool {
    let mut world = part_world(CUTSCENE, Motion::default());
    info.alternative_update.expect("the path follower")(&mut world, PART);
    world.calls == [Call::FollowPath(PART)]
}

const DRAGON_ACTOR: ActorIndex = ActorIndex(0);

impl World {
    fn in_state(state: AnimationIndex) -> World {
        let mut actor = Actor {
            marker: Some(MarkerId(3)),
            position: Vec3::new(1.0, 2.0, 3.0),
            ..Actor::default()
        };
        actor.ids.set_actor_id(DRAGON);
        actor.territory.set_kind_state(state.0);
        actor.local_data[DRAGON_BLOCK] = dragon_block();
        actor.activity.set_drawn_this_frame(true);
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content: crate::state::Content::default(),
            calls: Vec::new(),
            flags: Vec::new(),
            mouth: None,
            delta: 0.0,
            hits: false,
            info: ActorInfo {
                spawn: Some(|_, _, _, _, _| None),
                ..ActorInfo::default()
            },
        }
    }

    fn actor(&self) -> &Actor {
        self.framework.actors.get(DRAGON_ACTOR)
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
        Some(KindRef(0))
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

impl DragonBrothersServices for World {
    answers! {
        fn set_progress_flag(GameFlag);
        fn clear_progress_flag(GameFlag);
        fn replace_progress_flag(GameFlag, bool) -> bool = true;
        fn current_map() -> MapId = FIRE_ARENA;
        fn frame_masked(i32) -> i32 = 1;
        fn chance(f32) -> bool = true;
        fn hold_frames(usize, Button) -> i32 = 0;
        fn shoulder_button_hold_frames(usize, usize) -> i32 = 0;
        fn ending_cutscene_runs() -> bool = false;
        fn in_replay_mode() -> bool = false;
        fn unlock_frontend_entry(i32);
        fn leave_replay_entry();
        fn restart_replay_entry();
        fn show_map_intro_text(bool) -> bool = false;
        fn show_intro_text(u16, i16, u8, IntroPlacement);
        fn show_counter(HudItem, u32, u32);
        fn is_spawned(CollectibleRef) -> bool = false;
        fn start_dialog_without_choice(
            i32, u32, Option<&Vec3>, Option<MarkerId>, Option<DialogHook<Self>>,
            Option<DialogHook<Self>>, i16
        ) -> i32 = 0;
        fn end_dialog_if(i32) -> bool = false;
        fn set_shot_scaled(&[f32; 4], f32);
        fn set_shot_position(&Vec3);
        fn aim_dialog_camera_at(MarkerId);
        fn place_dialog_camera_at_player();
        fn player_camera(PlayerSlot) -> Option<CameraRef> = Some(CameraRef(0));
        fn enter_pod(CameraRef, Option<MarkerId>, PodOwner, PodFlags) -> bool = true;
        fn leave_pod(CameraRef, bool) -> CameraStep = CameraStep::POD_LEFT;
        fn set_pod_pose(CameraRef, &Vec3, &Vec3);
        fn set_pod_camera_kind(CameraRef, PodCameraKind);
        fn start_node_camera(CameraRef, Option<MarkerId>, i32, PodFlags) -> CameraStep =
            CameraStep::RUNNING;
        fn set_dialog_shot(CameraRef, i32, i32);
        fn set_dialog_side(CameraRef, i32);
        fn update_main_camera_now();
        fn reset_main_camera();
        fn set_main_dynamic_position(&Vec3);
        fn set_main_dynamic_rotation(&Vec3);
        fn start_shake_at(ShakeAxis, f32, f32, &Vec3) -> ShakeRef = ShakeRef(0);
        fn slot_of(TransformationId) -> PlayerSlot = PlayerSlot(0);
        fn main_player() -> PlayerSlot = PlayerSlot(0);
        fn player_position(PlayerSlot) -> Vec3 = Vec3::ZERO;
        fn anchor_position(PlayerSlot, AnchorId) -> Vec3 = Vec3::ZERO;
        fn is_present(PlayerSlot) -> i32 = 1;
        fn in_climb_state(PlayerSlot) -> bool = false;
        fn is_noticeable(PlayerSlot) -> bool = true;
        fn send_interrupt(PlayerSlot, InterruptId) -> InterruptReply = InterruptReply::ACCEPTED;
        fn main_player_velocity() -> Vec3 = Vec3::ZERO;
        fn main_player_has_transformation_in(TransformationMask) -> bool = false;
        fn main_player_stable() -> bool = true;
        fn main_player_can_talk(TransformationMask, u32) -> bool = true;
        fn set_model_keeping_animation(ActorIndex, u16, u16) -> u16 = 0;
        fn is_stopped(ActorIndex) -> bool = false;
        fn has_passed(ActorIndex, f32) -> bool = false;
        fn first_passed(ActorIndex, &[f32]) -> Option<usize> = Some(0);
        fn animation_timer(ActorIndex) -> f32 = 0.5;
        fn set_animation_timer(ActorIndex, f32);
        fn acquire_expression(ActorIndex, usize, i16);
        fn release_expression(ActorIndex, usize);
        fn ignore_dialog_once(ActorIndex);
        fn update_expression(ActorIndex, Option<&Vec3>);
        fn defer_message(ActorIndex, u32);
        fn play_with_pitch_and_volume(i32, f32, i32);
        fn play_one_shot_at(ActorIndex, Option<&Vec3>, SoundDesc, f32) -> bool = false;
        fn update_loop_sound(ActorIndex, &Vec3, bool, SoundDesc) -> bool = false;
    }

    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn set_part_selector(&mut self, part: i32, value: i32) {
        self.calls.push(Call::SetPart(part, value));
    }
    fn set_standard_draw(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.calls.push(Call::Draw(actor));
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag)
    }
    fn spawn_collectible(
        &mut self,
        _: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        _: Option<MarkerId>,
    ) {
        self.calls.push(Call::Jiggy(*position.unwrap(), mode));
    }
    fn set_main_player_control_lock(&mut self, lock: ControlLock) {
        self.calls.push(Call::Lock(lock));
    }
    fn main_player_set_control_lock_at(&mut self, lock: ControlLock, _: Option<&Vec3>) {
        self.calls.push(Call::Lock(lock));
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
    }
    fn drawn_point(&mut self, _: MarkerId, _: i32) -> Option<Vec3> {
        self.mouth
    }
    fn follow_path(&mut self, actor: ActorIndex) {
        self.calls.push(Call::FollowPath(actor));
    }
    fn play_one_shot(&mut self, _: ActorIndex, position: Option<&Vec3>, sound: SoundDesc) {
        let position = position.copied().unwrap_or_default();
        self.calls.push(Call::Sound(position, sound));
    }
    fn create_from_script(
        &mut self,
        position: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        _: i32,
        script: ParticleScriptRef,
    ) {
        self.calls.push(Call::Particles(*position, script));
    }
    fn set_theme_phase(&mut self, phase: u32) {
        self.calls.push(Call::Theme(phase));
    }
}

impl DragonPartsServices for World {
    answers! {
        fn next_unit() -> f32 = 0.0;
        fn next_float_in(f32, f32) -> f32 = 0.0;
        fn sphere_hits_model(MarkerId, &Vec3, f32, &mut Vec3, u32) -> i32 = 0;
        fn sprite_frame_count(MarkerId) -> i32 = 1;
        fn set_keep_small(u32);
        fn draw_billboard(ActorIndex, &mut DisplayList);
        fn run_particle_script(
            EmitterId, Option<&Vec3>, Option<&Vec3>, f32, ParticleScriptRef
        ) -> EmitterId = EmitterId::default();
        fn set_emitter_flags(EmitterId, u32);
        fn spawn_egg_trail_slot12(&Vec3, f32) -> EmitterId = EmitterId::default();
        fn spawn_egg_trail_slot11(&Vec3, f32) -> EmitterId = EmitterId::default();
        fn spawn_fire_egg_flame(&Vec3, f32) -> EmitterId = EmitterId::default();
        fn spawn_egg_smoke(&Vec3, Option<&Vec3>, f32) -> EmitterId = EmitterId::default();
        fn spawn_golden_egg_trail(&Vec3, f32, &Vec3) -> EmitterId = EmitterId::default();
        fn play_in_channel(usize, i32, &Vec3, SoundDesc);
        fn set_exploder_section(ActorIndex, i32, i32);
        fn set_exploder_impact_sound(ActorIndex, i32);
        fn set_exploder_dust(ActorIndex, DustKind, f32);
    }

    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.play_animation(actor, index);
    }
    fn segment_hit(
        &mut self,
        _: &Vec3,
        _: &mut Vec3,
        _: &mut Vec3,
        _: SurfaceFlags,
    ) -> Option<TriangleHit> {
        self.hits.then(TriangleHit::default)
    }
    fn spawn_egg_burst(&mut self, kind: i32, _: &Vec3, _: f32) {
        self.calls.push(Call::Burst(kind));
    }
    fn explode(&mut self, source: ActorIndex, _: Option<&Vec3>, _: ExploderOptions) {
        self.calls.push(Call::Explode(source));
    }
}

#[test]
fn the_parts_are_registered_with_their_descriptors() {
    let places = part_kinds::<World>().into_iter().map(|(id, entry)| {
        assert_eq!((entry.info)().actor_id, id);
        assert_eq!(entry.data.overlay.0, 470);
        (id, entry.data.offset)
    });
    let expected = [
        (ARENA_POD, 0x574C),
        (FIREBALL, 0x58A8),
        (EGG_SHOT, 0x5A08),
        (PLATFORM, 0x5A5C),
    ];
    assert!(places.eq(expected));
}

#[test]
fn a_part_joins_the_dragon_and_finds_it_again() {
    let mut world = part_world(HIDDEN, Motion::default());
    world.framework.actors.get_mut(PART).partner = None;
    assert_eq!(join_dragon(&mut world, PART), DRAGON_ACTOR);
    let partner = world.framework.actors.get(PART).partner;
    assert_eq!(partner, Some(MarkerId(3)));
    assert_eq!(dragon_of(&world, PART), DRAGON_ACTOR);
}

#[test]
#[should_panic(expected = "the dragon is there before the parts of its arena")]
fn a_part_without_a_dragon_to_join_panics() {
    let mut world = part_world(HIDDEN, Motion::default());
    let dragon = world.framework.actors.get_mut(DRAGON_ACTOR);
    dragon.lifecycle.set_pending_delete(true);
    join_dragon(&mut world, PART);
}

#[test]
#[should_panic(expected = "a part of the arena has its dragon as the partner")]
fn a_part_that_has_not_joined_has_no_dragon() {
    let mut world = part_world(HIDDEN, Motion::default());
    world.framework.actors.get_mut(PART).partner = None;
    dragon_of(&world, PART);
}

#[test]
fn the_kind_is_registered_with_its_descriptor() {
    let kinds = dragon_kinds::<World>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("the module has one kind");
    };
    assert_eq!(*id, ActorId(0x377));
    assert_eq!((entry.data.overlay.0, entry.data.offset), (470, 0x56A8));
    assert_eq!((entry.info)().actor_id, *id);
}

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = dragon_info::<World>();
    let address = |hook: Option<fn(&mut World, ActorIndex)>| hook.map(|hook| hook as usize);
    let own = |hook: fn(&mut World, ActorIndex)| Some(hook as usize);
    assert_eq!(address(info.update), own(update::<World>));
    assert_eq!(address(info.first_update), own(first_update::<World>));
    assert_eq!(address(info.on_remove), own(on_remove::<World>));
    assert!(info.draw.is_some() && info.on_message.is_some());
    assert_eq!(info.handlers, Some(HandlersRef::CONTACT_ONLY));

    let [Some(block), None] = info.data_blocks else {
        panic!("the expression's block is not made with the actor");
    };
    assert_eq!(*block().expect::<Dragon>(), Dragon::default());

    let mut world = World::in_state(CUTSCENE);
    info.alternative_update.unwrap()(&mut world, DRAGON_ACTOR);
    assert_eq!(world.calls, [Call::FollowPath(DRAGON_ACTOR)]);
}

#[test]
fn each_brother_is_the_other_ones_other() {
    assert_eq!((ICE.beaten, ICE.met), (FIRE.other_beaten, FIRE.other_met));
    assert_eq!((FIRE.beaten, FIRE.met), (ICE.other_beaten, ICE.other_met));
}

/// Installs a zero sine table: the directions are not what the unit tests check.
pub(super) fn install_sine_table() {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
}

#[test]
fn a_new_state_ends_the_old_one_and_begins_its_own() {
    install_sine_table();
    // The hidden dragon is shown when it rises, and only then does its theme start.
    let mut world = World::in_state(HIDDEN);
    set_state(&mut world, DRAGON_ACTOR, RISE);
    assert!(world.actor().lifecycle.visible());
    assert!(world.calls.contains(&Call::Theme(THEME_ENTRANCE)));

    // The roar's lock ends with the roar, which opens the pods and shows the health.
    let mut world = World::in_state(RISE);
    set_state(&mut world, DRAGON_ACTOR, ROAR);
    assert_eq!(world.calls, [Call::Lock(ControlLock::LOCKED)]);
    set_state(&mut world, DRAGON_ACTOR, BETWEEN_VOLLEYS);
    assert_eq!(world.calls.last(), Some(&Call::Lock(ControlLock::NONE)));
    let after = *dragon(&world, DRAGON_ACTOR);
    assert!(after.shows_health && !after.is_speaking && !after.player_locked);
    assert_eq!(after.pod_commands, [PodCommand::RAISED; 4]);

    // The breath lasts from the drawing of breath to the end of the sweep.
    let mut world = World::in_state(PREPARE_SWEEP);
    for (state, sweeps) in [(INHALE, true), (SWEEP, true), (SWEEP_END, false)] {
        set_state(&mut world, DRAGON_ACTOR, state);
        assert_eq!(dragon(&world, DRAGON_ACTOR).is_sweeping, sweeps);
    }

    // The wings are spread from the take-off until the dragon is gone, which hides it.
    let mut world = World::in_state(LIE);
    for (state, flies) in [(TAKE_OFF, true), (FLY_AWAY, true), (GONE, false)] {
        set_state(&mut world, DRAGON_ACTOR, state);
        assert_eq!(world.actor().lifecycle.kind_latch(), flies);
    }
    assert!(!world.actor().lifecycle.visible());
}

#[test]
fn a_state_that_ends_takes_back_what_it_began() {
    install_sine_table();
    for speaking in [ROAR, THREATEN, LIE_DOWN, LIE] {
        let mut world = World::in_state(speaking);
        dragon_mut(&mut world, DRAGON_ACTOR).is_speaking = true;
        set_state(&mut world, DRAGON_ACTOR, GONE);
        assert!(!dragon(&world, DRAGON_ACTOR).is_speaking, "{speaking:?}");
    }
    for sweeping in [INHALE, SWEEP] {
        let mut world = World::in_state(sweeping);
        dragon_mut(&mut world, DRAGON_ACTOR).is_sweeping = true;
        set_state(&mut world, DRAGON_ACTOR, GONE);
        assert!(!dragon(&world, DRAGON_ACTOR).is_sweeping, "{sweeping:?}");
    }
    for hidden in [HIDDEN, HIDDEN_AGAIN] {
        let mut world = World::in_state(hidden);
        set_state(&mut world, DRAGON_ACTOR, TURN);
        assert!(world.actor().lifecycle.visible(), "{hidden:?}");
    }
}

#[test]
fn a_sweep_that_ends_ends_its_step_too() {
    install_sine_table();
    let mut world = World::in_state(SWEEP);
    let dragon_block = dragon_mut(&mut world, DRAGON_ACTOR);
    dragon_block.talk_step = TalkStep::SWEEP_BACK;
    dragon_block.player_died = true;
    dragon_local(&mut world, DRAGON_ACTOR).top_sweep_speed = 30.0;
    update_sweep(&mut world, DRAGON_ACTOR, SWEEP, 0.0);
    assert_eq!(state(&world, DRAGON_ACTOR), SWEEP_END);
    assert_eq!(dragon(&world, DRAGON_ACTOR).talk_step, TalkStep::NONE);
}

#[test]
fn a_mouth_that_was_not_drawn_breathes_nothing_and_roars_from_the_position() {
    let mut world = World::in_state(FALL);
    breath_effects(&mut world, DRAGON_ACTOR);
    assert_eq!(world.calls, []);

    let mut world = World::in_state(ROAR);
    update_entrance(&mut world, DRAGON_ACTOR, ROAR);
    let roar = SoundDesc::default();
    assert_eq!(world.calls, [Call::Sound(Vec3::new(1.0, 2.0, 3.0), roar)]);

    let mouth = Vec3::new(7.0, 8.0, 9.0);
    world.mouth = Some(mouth);
    update_entrance(&mut world, DRAGON_ACTOR, ROAR);
    assert_eq!(world.calls.last(), Some(&Call::Sound(mouth, roar)));
}

#[test]
fn the_jiggy_has_a_point_at_rest_and_one_where_the_dragon_leaves_it() {
    // The game's two points are equal, so the oracle cannot tell them apart.
    let (at_rest, left) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));
    let mut world = World::in_state(HIDDEN);
    let data = &mut world.content.bosses.dragon_brothers.dragon;
    data.jiggy_at_rest = at_rest;
    data.jiggy_point = left;

    dragon_mut(&mut world, DRAGON_ACTOR).player_yaw = 90.0;
    leave_jiggy(&mut world, DRAGON_ACTOR);
    assert_eq!(world.calls, [Call::Jiggy(left, JIGGY_HELD)]);

    world.flags = vec![ICE_BEATEN, FIRE_BEATEN];
    first_update(&mut world, DRAGON_ACTOR);
    assert_eq!(world.calls[1..], [Call::Jiggy(at_rest, JIGGY_AT_REST)]);
}

#[test]
fn the_player_is_awaited_at_the_entrance_of_the_visit() {
    // The game's two entrances are equal, so the oracle cannot tell them apart.
    let (first, again) = (Vec3::new(0.0, 0.0, 0.0), Vec3::new(9000.0, 0.0, 0.0));
    let enters = |state, player: Vec3| {
        let mut world = World::in_state(state);
        let data = &mut world.content.bosses.dragon_brothers.dragon;
        data.entrance = first;
        data.entrance_again = again;
        dragon_mut(&mut world, DRAGON_ACTOR).talk_step = TalkStep::WAITING;
        world.framework.player_sense.position = player;
        world.framework.player_sense.present = 1;
        update_entrance(&mut world, DRAGON_ACTOR, state);
        dragon(&world, DRAGON_ACTOR).talk_step != TalkStep::WAITING
    };
    assert!(enters(HIDDEN, first) && !enters(HIDDEN, again));
    assert!(enters(HIDDEN_AGAIN, again) && !enters(HIDDEN_AGAIN, first));
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn the_camera_has_three_presets() {
    camera_preset(3);
}
