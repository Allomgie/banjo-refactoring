//! Tests of the jiggy family in a world that records the calls: the branches the oracle does not enter
//! (the message that spawns the collect sequence, the container's messages with their spawns, the container's
//! first update with three places) and the kit calls the oracle cannot run (rule 20: the spawns and
//! `reset_activity_radius` are called directly).

use std::collections::VecDeque;

use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::kind::{ActorId, KindRef, SpawnArgument};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::{NodeProp, NodePropRef};
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{
    Actor, ActorIndex, ActorInfo, ActorWorld, Actors, Framework,
};
use bt_game_core::actors::player::{AnchorId, InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

use super::bits::{
    JiggyBits, JiggyBitsRow, JiggyPiece, container_first_update, container_on_message, piece_update,
};
use super::collect::{JiggyCollect, start};
use super::on_message;
use super::shared::{FollowAnimation, JiggyServices};
use crate::collectibles::pickups::collect::CollectServices;
use crate::collectibles::pickups::shared::PickupKindsServices;
use crate::state::{Content, ContentWorld};
use bt_game_core::actors::framework::local::{block, block_mut, set_block};

/// A world of one container or jiggy (actor 0, marker 0) that records every service call by name and arguments.
pub(crate) struct World {
    framework: Framework,
    content: Content,
    calls: Vec<String>,
    delta: f32,
    time: FrameTime,
    flags_set: Vec<u16>,
    floats: VecDeque<f32>,
    collected: i32,
    places: Vec<ShortVec3>,
    spawned: Vec<(IntVec3, i32)>,
    info: ActorInfo<World>,
    anim: f32,
    sphere_visible: bool,
    container: ActorIndex,
}

impl World {
    fn new(actor: Actor) -> World {
        let mut content = Content::default();
        content.collectibles.jiggy.bits_rows = vec![JiggyBitsRow {
            jiggy: 0x11,
            pieces: 3,
            delay: (0.5, 2.5),
            seen: GameFlag(0x40F),
            first_piece_flag: GameFlag(0x410),
        }];
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content,
            calls: Vec::new(),
            delta: 0.5,
            time: FrameTime::from_parts(0.5, 0),
            flags_set: Vec::new(),
            floats: VecDeque::new(),
            collected: 0,
            places: Vec::new(),
            spawned: Vec::new(),
            info: ActorInfo {
                spawn: Some(spawn_hook),
                ..ActorInfo::default()
            },
            anim: 0.0,
            sphere_visible: false,
            container: ActorIndex(0),
        }
    }

    fn at(position: Vec3) -> World {
        World::new(Actor {
            marker: Some(MarkerId(0)),
            position,
            ..Actor::default()
        })
    }

    fn log(&mut self, entry: String) {
        self.calls.push(entry);
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls)
    }
}

const A: ActorIndex = ActorIndex(0);

/// The spawn of the case: a new actor at the point, recorded.
fn spawn_hook(
    world: &mut World,
    position: &IntVec3,
    yaw: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    world.spawned.push((*position, yaw));
    let actor = world.framework.actors.push();
    world.framework.actors.get_mut(actor).kind = Some(KindRef(0));
    Some(actor)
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
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl CollectServices for World {
    fn first_time_dialog(&mut self, topic: GameFlag, options: i32) {
        self.log(format!("first_time_dialog {} {options}", topic.0));
    }
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag) {
        self.log(format!("first_time_dialog_later {delay} {}", topic.0));
    }
    fn start_talk(&mut self, _: Option<MarkerId>, dialog: u32, _: u32, _: Option<&Vec3>, _: i16) {
        self.log(format!("start_talk {dialog}"));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log(format!("set_progress_flag {}", flag.0));
    }
    fn mark_collected(&mut self, item: CollectibleRef) {
        self.log(format!("mark_collected {} {}", item.index, item.category.0));
    }
    fn add_item(&mut self, item: ItemId) {
        self.log(format!("add_item {}", item.0));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.log(format!("start_track_if_free {track}"));
    }
    fn start_track(&mut self, track: i32) {
        self.log(format!("start_track {track}"));
    }
    fn start_track_at(&mut self, track: i32, volume: i32) {
        self.log(format!("start_track_at {track} {volume}"));
    }
    fn burst(&mut self, _: &Vec3, _: ParticleScriptRef) {
        self.log("burst".into());
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: &Vec3, sound: SoundScriptRef) {
        self.log(format!("play_one_shot {}", sound.0));
    }
    fn sparkle(&mut self, _: &Vec3, kind: i32) {
        self.log(format!("sparkle {kind}"));
    }
    fn set_collidable(&mut self, _: ActorIndex, on: bool) {
        self.log(format!("set_collidable {on}"));
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.log(format!("mark_for_deletion {}", actor.0));
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.log(format!("mark_marker_for_deletion {}", marker.0));
    }
}

impl PickupKindsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(0)
    }
    fn flag_is_set(&mut self, flag: GameFlag) -> bool {
        self.log(format!("flag_is_set {}", flag.0));
        self.flags_set.contains(&flag.0)
    }
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex) {
        self.log(format!("start_state {}", state.0));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state.0);
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.log("set_standard_draw".into());
    }
    fn camera_position(&mut self) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn next_unit(&mut self) -> f32 {
        self.floats.pop_front().expect("a drawn unit")
    }
    fn next_float_in(&mut self, _: f32, _: f32) -> f32 {
        self.floats.pop_front().expect("a drawn float")
    }
    fn chance(&mut self, _: f32) -> bool {
        self.floats.pop_front().expect("a drawn chance") != 0.0
    }
    fn spawn_twinkle(&mut self, _: &Vec3, sprite: i32) {
        self.log(format!("spawn_twinkle {sprite}"));
    }
    fn spawn_gold_twinkle(&mut self, _: &Vec3) {
        self.log("spawn_gold_twinkle".into());
    }
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn step_timer(&mut self, timer: &mut f32) -> bool {
        bt_core::time::countdown_step(timer, self.delta)
    }
    fn first_passed(&mut self, _: ActorIndex, _: &[f32]) -> Option<usize> {
        None
    }
    fn player_sees_actor(&mut self, _: ActorIndex, _: PlayerSlot) -> bool {
        false
    }
    fn state_lacks_trait_200000(&mut self, _: PlayerSlot) -> bool {
        false
    }
    fn player_form(&mut self, _: PlayerSlot) -> TransformationId {
        TransformationId(0)
    }
    fn set_control_lock(&mut self, _: PlayerSlot, _: i32) {}
    fn send_interrupt_with_value(&mut self, _: PlayerSlot, _: InterruptId, _: f32) {}
    fn collected_count(&mut self, _: i32) -> i32 {
        self.collected
    }
    fn replace_progress_flag(&mut self, _: GameFlag, _: bool) -> bool {
        false
    }
    fn start_cutscene(&mut self, _: MapId, _: i32) {}
    fn play_sound_script(&mut self, _: Option<&Vec3>, _: Option<SoundScriptRef>) {}
    fn play_packed_positional_sound(&mut self, _: i32, _: &Vec3, _: i32) {}
}

impl LightServices for World {
    fn allocate_light(&mut self) -> LightId {
        self.log("allocate_light".into());
        LightId(5)
    }
    fn set_light_position(&mut self, light: LightId, _: &Vec3) {
        self.log(format!("set_light_position {}", light.0));
    }
    fn set_light_radii(&mut self, _: LightId, _: [f32; 2]) {}
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {}
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {}
    fn set_light_channels(&mut self, _: LightId, _: i32, _: i32, _: i32) {}
    fn set_light_flags(&mut self, _: LightId, _: i32) {}
    fn set_light_lit(&mut self, _: LightId, _: i32) {}
    fn free_light(&mut self, light: LightId) {
        self.log(format!("free_light {}", light.0));
    }
    fn light_position(&mut self, _: LightId) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        0
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        IntRgb::default()
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        None
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        [0.0, 0.0]
    }
}

impl JiggyServices for World {
    fn collected_state(&mut self, item: CollectibleRef) -> i32 {
        self.log(format!("collected_state {}", item.index));
        0
    }
    fn set_jiggy_marker(&mut self, item: CollectibleRef, _: Option<MarkerId>) {
        self.log(format!("set_jiggy_marker {}", item.index));
    }
    fn set_jiggy_position(&mut self, item: CollectibleRef, _: &Vec3) {
        self.log(format!("set_jiggy_position {}", item.index));
    }
    fn light_row(&mut self, _: CollectibleRef) -> Option<u8> {
        None
    }
    fn set_up_light(&mut self, item: CollectibleRef, light: LightId) {
        self.log(format!("set_up_light {} {}", item.index, light.0));
    }
    fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
        self.container
    }
    fn run_first_update(&mut self, _: ActorIndex) {
        self.log("run_first_update".into());
    }
    fn defer_message(&mut self, actor: ActorIndex, argument: u32) {
        self.log(format!("defer_message {} {argument}", actor.0));
    }
    fn announce_jiggies(&mut self) {
        self.log("announce_jiggies".into());
    }
    fn follow_path(&mut self, _: ActorIndex) {
        self.log("follow_path".into());
    }
    fn map_segment_hit(&mut self, _: &Vec3, _: &mut Vec3, _: &mut Vec3, _: SurfaceFlags) -> bool {
        false
    }
    fn slot_emitter(&mut self, _: u32) -> EmitterId {
        EmitterId(0)
    }
    fn jiggy_script(&mut self) -> ParticleScriptRef {
        ParticleScriptRef(0)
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
    fn spawn_particles(&mut self, _: EmitterId, count: i32) {
        self.log(format!("spawn_particles {count}"));
    }
    fn create_from_script(
        &mut self,
        _: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        count: i32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        self.log(format!("create_from_script {count}"));
        EmitterId(0)
    }
    fn fade_track(&mut self, track: i32, volume: i32, step: i32) {
        self.log(format!("fade_track {track} {volume} {step}"));
    }
    fn stop_track_when_silent(&mut self, track: i32) {
        self.log(format!("stop_track_when_silent {track}"));
    }
    fn track_playing(&mut self, _: i32) -> bool {
        true
    }
    fn set_default_pitch(&mut self, _: f32) {}
    fn fade_out_light(&mut self, light: LightId, _: f32, _: i32) -> i32 {
        self.log(format!("fade_out_light {}", light.0));
        0
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn frame_masked(&mut self, _: i32) -> i32 {
        0
    }
    fn frame_count(&mut self) -> i32 {
        0
    }
    fn set_draw_distance_of(&mut self, _: ActorIndex) {}
    fn draw_actor_model(&mut self, _: ActorIndex, _: &Vec3) {}
    fn animation_timer(&mut self, _: ActorIndex) -> f32 {
        self.anim
    }
    fn main_player_anchor(&mut self, _: AnchorId) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn main_player_yaw(&mut self) -> f32 {
        0.0
    }
    fn follow_player_animation(&mut self, _: ActorIndex, _: FollowAnimation) {}
    fn play_animation_once(&mut self, _: ActorIndex) {}
    fn dialog_may_start(&mut self) -> bool {
        false
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, _: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        0
    }
    fn unlock_frontend_entry(&mut self, _: i32) {}
    fn in_replay_mode(&mut self) -> bool {
        false
    }
    fn sphere_is_visible(&mut self, _: &Vec3, _: f32) -> bool {
        self.sphere_visible
    }
    fn spawn_slow_twinkle(&mut self, _: &Vec3, sprite: i32) {
        self.log(format!("spawn_slow_twinkle {sprite}"));
    }
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef> {
        self.log(format!("props_with_id {id} {limit}"));
        if self.framework.props.nodes.is_none() {
            self.framework.props.init();
        }
        let found: Vec<NodePropRef> = (0..self.places.len().min(limit))
            .map(|k| NodePropRef(k as u16))
            .collect();
        for (k, prop) in found.iter().enumerate() {
            let mut node = NodeProp::from_bytes(&[0; 0x14]);
            node.position = self.places[k];
            self.framework.props.set_node(*prop, &node);
        }
        found
    }
}

// ============================================================================ the jiggy's message that spawns the sequence

#[test]
fn the_after_loop_message_spawns_the_collect_sequence_and_deletes_the_jiggy() {
    for positional in [false, true] {
        let mut world = World::at(Vec3::new(10.7, -20.2, 30.9));
        world.actor_mut().target_pitch = 17.0;
        world
            .actor_mut()
            .territory
            .set_sounds_are_positional(positional);
        let reply = on_message(&mut world, A, Message::AFTER_LOOP, 0);
        assert_eq!(reply, 1);
        assert_eq!(
            world.spawned,
            vec![(
                IntVec3 {
                    x: 10,
                    y: -20,
                    z: 30
                },
                0
            )]
        );
        let made = ActorIndex(1);
        assert_eq!(
            world.actors().get(made).territory.sounds_are_positional(),
            positional
        );
        assert_eq!(block::<World, JiggyCollect>(&world, made, 0).jiggy, 17);
        assert_eq!(world.take(), vec!["mark_for_deletion 0"]);
    }
}

impl World {
    fn actor_mut(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(A)
    }
}

// ============================================================================ the container's messages

fn container() -> World {
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    let state = JiggyBits {
        points: [
            Vec3::new(10.0, 20.0, 30.0),
            Vec3::new(40.0, 50.0, 60.0),
            Vec3::new(70.0, 80.0, 90.0),
        ],
        collected: 0,
    };
    set_block(&mut world, A, 0, state);
    world
}

#[test]
fn the_last_piece_message_starts_the_collect_sequence_for_the_row_jiggy() {
    let mut world = container();
    let reply = container_on_message(&mut world, A, Message::AFTER_LOOP, -1);
    assert_eq!(reply, 1);
    assert_eq!(world.spawned.len(), 1);
    assert_eq!(
        block::<World, JiggyCollect>(&world, ActorIndex(1), 0).jiggy,
        0x11
    );
    assert!(
        !world
            .actors()
            .get(ActorIndex(1))
            .territory
            .sounds_are_positional()
    );
    assert!(
        world.take().is_empty(),
        "no piece is spawned, nothing is deleted"
    );
}

#[test]
fn the_pieces_message_spawns_the_missing_pieces_and_counts_the_collected_ones() {
    let mut world = container();
    world.flags_set.push(0x411);
    world.floats = VecDeque::from([1.0, 2.0]);
    let reply = container_on_message(&mut world, A, Message::AFTER_LOOP, 0);
    assert_eq!(reply, 1);
    assert_eq!(
        world.take(),
        vec!["flag_is_set 1040", "flag_is_set 1041", "flag_is_set 1042"]
    );
    assert_eq!(world.spawned.len(), 2);
    assert_eq!(block::<World, JiggyBits>(&world, A, 0).collected, 1);
    for (piece, index, delay, home) in [
        (ActorIndex(1), 0, 1.0, Vec3::new(10.0, 20.0, 30.0)),
        (ActorIndex(2), 2, 2.0, Vec3::new(70.0, 80.0, 90.0)),
    ] {
        let made = world.actors().get(piece);
        assert_eq!(made.ids.kind_value(), index);
        assert_eq!(made.timer, delay);
        assert_eq!(made.partner, Some(MarkerId(0)));
        assert_eq!(
            made.activity.radius(),
            0,
            "a waiting piece is active everywhere"
        );
        let hop = local_hop(&world, piece);
        assert_eq!(hop, home);
    }
}

fn local_hop(world: &World, piece: ActorIndex) -> Vec3 {
    world
        .actors()
        .get(piece)
        .local
        .get::<JiggyPiece>()
        .expect("the piece's hop")
        .hop
        .target
}

#[test]
fn the_placed_mode_puts_the_pieces_at_rest_at_once() {
    let mut world = container();
    world.floats = VecDeque::from([1.0, 1.0, 1.0]);
    container_on_message(&mut world, A, Message::AFTER_LOOP, 1);
    let calls = world.take();
    assert_eq!(calls.iter().filter(|c| *c == "start_state 4").count(), 3);
    assert_eq!(world.spawned.len(), 3);
}

#[test]
fn a_container_ignores_other_messages() {
    let mut world = container();
    assert_eq!(container_on_message(&mut world, A, Message::DISMISS, 0), 0);
    assert!(world.take().is_empty());
}

// ============================================================================ the container's first update

fn first_container() -> World {
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    world.actor_mut().behaviour.set_placement_value(50);
    set_block(&mut world, A, 0, JiggyBits::default());
    world
}

#[test]
fn the_first_update_finds_up_to_three_places() {
    let mut world = first_container();
    world.places = vec![
        ShortVec3 { x: 1, y: 2, z: 3 },
        ShortVec3 { x: -4, y: 5, z: -6 },
        ShortVec3 { x: 7, y: 8, z: 9 },
    ];
    block_mut::<World, JiggyBits>(&mut world, A, 0).collected = 9;
    container_first_update(&mut world, A);
    assert_eq!(
        world.take(),
        vec![
            "collected_state 17",
            "props_with_id 786 3",
            "flag_is_set 1039"
        ]
    );
    let state = block::<World, JiggyBits>(&world, A, 0);
    assert_eq!(state.collected, 0);
    assert_eq!(
        state.points,
        [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(-4.0, 5.0, -6.0),
            Vec3::new(7.0, 8.0, 9.0)
        ]
    );
    assert_eq!(world.actors().get(A).behaviour.placement_value(), 0);
}

#[test]
fn the_first_update_of_a_seen_puzzle_places_the_pieces_at_once() {
    let mut world = first_container();
    world.flags_set.push(0x40F);
    container_first_update(&mut world, A);
    assert_eq!(
        world.take(),
        vec![
            "collected_state 17",
            "props_with_id 786 3",
            "flag_is_set 1039",
            "defer_message 0 1"
        ]
    );
}

#[test]
fn only_the_variant_50_container_stays() {
    for variant in [0, 49, 51, 511] {
        let mut world = first_container();
        world.actor_mut().behaviour.set_placement_value(variant);
        container_first_update(&mut world, A);
        assert_eq!(
            world.take(),
            vec!["mark_for_deletion 0"],
            "variant {variant}"
        );
    }
}

// ============================================================================ the collect sequence's spawn

#[test]
fn the_collect_sequence_is_spawned_at_the_spawner_with_the_jiggys_number() {
    let mut world = World::at(Vec3::new(10.7, -20.2, 30.9));
    start(
        &mut world,
        A,
        CollectibleRef::new(0x11, CollectibleCategory::JIGGIES),
        true,
    );
    assert_eq!(
        world.spawned,
        vec![(
            IntVec3 {
                x: 10,
                y: -20,
                z: 30
            },
            0
        )]
    );
    let made = ActorIndex(1);
    assert!(world.actors().get(made).territory.sounds_are_positional());
    assert_eq!(block::<World, JiggyCollect>(&world, made, 0).jiggy, 0x11);
    assert_eq!(block::<World, JiggyCollect>(&world, made, 0).light, None);
}

#[test]
fn the_collect_sequence_takes_the_spawners_territory_bit_as_it_is() {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    start(
        &mut world,
        A,
        CollectibleRef::new(1, CollectibleCategory::JIGGIES),
        false,
    );
    assert!(
        !world
            .actors()
            .get(ActorIndex(1))
            .territory
            .sounds_are_positional()
    );
}

#[test]
#[should_panic(expected = "the jiggy-collect sequence is spawned")]
fn a_spawn_that_makes_no_actor_stops_the_sequence() {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    world.info.spawn = Some(|_, _, _, _, _| None);
    start(
        &mut world,
        A,
        CollectibleRef::new(1, CollectibleCategory::JIGGIES),
        false,
    );
}

// ============================================================================ the draws of the twinkles and puffs

/// The chance of a twinkle is a strict bound: a draw equal to it, or just above it, makes none.
#[test]
fn a_twinkle_needs_a_draw_below_its_chance() {
    use super::shared::{Twinkle, twinkle_around};
    bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    let mut world = World::at(Vec3::ZERO);
    world.floats = VecDeque::from([0.015, 0.0155, 0.0155, 0.0155]);
    twinkle_around(&mut world, A, 0.015, 40.0, Twinkle::Gold);
    assert!(world.take().is_empty());
    // Below the chance: the pitch and the yaw are drawn and one twinkle is made per hit.
    world.floats = VecDeque::from([0.0, 10.0, 20.0, 0.9, 0.9, 0.9]);
    twinkle_around(&mut world, A, 0.015, 40.0, Twinkle::Slow(7));
    assert_eq!(world.take(), vec!["spawn_slow_twinkle 7"]);
    world.floats = VecDeque::from([0.0, 10.0, 20.0, 0.9, 0.9, 0.9]);
    twinkle_around(&mut world, A, 0.015, 40.0, Twinkle::Gold);
    assert_eq!(world.take(), vec!["spawn_gold_twinkle"]);
}

#[test]
fn the_jiggys_twinkle_chance_is_fifteen_thousandths() {
    let mut world = World::at(Vec3::ZERO);
    world.actor_mut().activity.set_drawn_this_frame(true);
    world.floats = VecDeque::from([0.0155; 4]);
    super::update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_dummys_twinkle_chance_is_fifteen_thousandths() {
    let mut world = World::at(Vec3::ZERO);
    world.actor_mut().activity.set_drawn_this_frame(true);
    world.floats = VecDeque::from([0.0155; 4]);
    crate::collectibles::dummy_jiggy::update(&mut world, A);
    assert!(world.take().is_empty());
}

/// A puff's chance is two thirds of the sparkle time's seconds: at one second a draw of 0.9 makes none.
#[test]
fn the_puffs_chance_is_two_thirds_of_the_sparkle_time() {
    let mut world = World::at(Vec3::ZERO);
    world.actor_mut().activity.set_drawn_this_frame(true);
    world.actor_mut().timer = 1.0;
    world.floats = VecDeque::from([1.0; 4]);
    world.floats.push_back(0.9);
    super::update(&mut world, A);
    assert!(world.take().is_empty());
    assert_eq!(world.actor_mut().timer, 0.5);
    // A draw below it makes the puff: one particle.
    let mut world = World::at(Vec3::ZERO);
    world.actor_mut().activity.set_drawn_this_frame(true);
    world.actor_mut().timer = 1.0;
    world.floats = VecDeque::from([1.0, 1.0, 1.0, 1.0, 0.6]);
    super::update(&mut world, A);
    assert_eq!(world.take(), vec!["spawn_particles 1"]);
}

#[test]
fn the_hooks_call_the_path_and_the_standard_draw() {
    super::shared::follow_path_hook(&mut World::at(Vec3::ZERO), A);
    let mut world = World::at(Vec3::ZERO);
    super::shared::follow_path_hook(&mut world, A);
    assert_eq!(world.take(), vec!["follow_path"]);
    super::shared::standard_draw_hook(&mut world, A, &mut DisplayList::default());
    assert_eq!(world.take(), vec!["set_standard_draw"]);
}

// ============================================================================ the collect sequence's boundaries

/// A world for the sequence's circling: the player at the origin, the frame time a quarter second.
fn circling(arc: f32, orbit: f32) -> World {
    bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    let mut world = World::at(Vec3::ZERO);
    world.delta = 0.25;
    world.actor_mut().territory.set_kind_state(1);
    world.actor_mut().lifecycle.set_kind_latch(false);
    set_block(
        &mut world,
        A,
        0,
        JiggyCollect {
            arc,
            orbit,
            ..JiggyCollect::default()
        },
    );
    // The sparkle of each circling frame draws a pitch and a yaw.
    world.floats = VecDeque::from([0.0, 0.0]);
    world
}

#[test]
fn the_circling_ends_when_the_arc_reaches_its_end_exactly() {
    let mut world = circling(75.0, 0.0);
    super::collect::update(&mut world, A);
    assert_eq!(block::<World, JiggyCollect>(&world, A, 0).arc, 90.0);
    assert!(world.take().contains(&"start_state 2".to_string()));
}

#[test]
fn the_turn_sound_needs_the_orbit_to_cross_zero_upwards() {
    // From -150 to exactly 0: no crossing.
    let mut world = circling(0.0, -150.0);
    super::collect::update(&mut world, A);
    assert!(!world.take().iter().any(|c| c.starts_with("play_one_shot")));
    // From -10 to 140: the sound plays.
    let mut world = circling(0.0, -10.0);
    super::collect::update(&mut world, A);
    assert!(world.take().iter().any(|c| c.starts_with("play_one_shot")));
}

#[test]
fn the_turn_sound_stops_at_the_sound_arc_limit() {
    let mut world = circling(55.0, -10.0);
    super::collect::update(&mut world, A);
    assert!(!world.take().iter().any(|c| c.starts_with("play_one_shot")));
}

#[test]
fn the_circling_wraps_the_arc_and_the_orbit() {
    let mut world = circling(-400.0, -400.0);
    super::collect::update(&mut world, A);
    let state = block::<World, JiggyCollect>(&world, A, 0);
    assert_eq!(state.arc, -385.0 + 360.0);
    assert_eq!(state.orbit, -250.0 + 360.0);
}

#[test]
fn the_spin_up_twinkles_with_a_chance_of_eight_hundredths() {
    let mut world = circling(0.0, 0.0);
    world.actor_mut().territory.set_kind_state(2);
    world.actor_mut().activity.set_drawn_this_frame(true);
    set_block(
        &mut world,
        A,
        0,
        JiggyCollect {
            spin: 500.0,
            ..JiggyCollect::default()
        },
    );
    world.floats = VecDeque::from([0.085; 4]);
    super::collect::update(&mut world, A);
    assert!(!world.take().iter().any(|c| c.contains("twinkle")));
}

// ============================================================================ the dance's light

#[test]
fn the_dance_frees_its_light_only_after_the_animation_passes_eighty_five_hundredths() {
    use super::dance::update;
    for (timer, freed) in [(0.85, false), (0.855, true)] {
        let mut world = World::at(Vec3::ZERO);
        world.actor_mut().ids.set_kind_value(9);
        world.anim = timer;
        update(&mut world, A);
        assert_eq!(
            world.take().contains(&"free_light 9".to_string()),
            freed,
            "{timer}"
        );
    }
}

// ============================================================================ the pieces

use bt_game_core::actors::framework::kit::bounce::Hop;

/// A piece (actor 0) with its container (actor 1): a piece of the
/// kind's state `state` that has `count` bounces left, at `y` over a floor at 5, standing still.
fn piece(state: u32, count: u32, y: f32) -> World {
    let mut world = World::at(Vec3::new(0.0, y, 0.0));
    world.actor_mut().territory.set_kind_state(state);
    world.actor_mut().presentation.set_kind_index(count);
    world.actor_mut().partner = Some(MarkerId(0));
    world.actor_mut().kind = Some(KindRef(0));
    // The container is a second actor.
    let container = world.framework.actors.push();
    set_block(&mut world, container, 0, JiggyBits::default());
    world.container = container;
    world.actor_mut().local.set(JiggyPiece {
        hop: Hop {
            target: Vec3::new(0.0, 5.0, 0.0),
            launch_speed: 0.0,
            velocity: Vec3::ZERO,
            gravity: -1500.0,
        },
    });
    world
}

#[test]
fn a_piece_at_its_floor_after_the_hops_lands_with_the_remaining_bounces() {
    let mut world = piece(2, 3, 5.0);
    piece_update(&mut world, A);
    assert_eq!(world.actor_mut().presentation.kind_index(), 2);
    assert_eq!(world.take(), vec!["play_one_shot 0"]);
}

#[test]
fn a_hop_that_ends_counts_one_bounce_and_sounds() {
    let mut world = piece(2, 2, 5.0);
    piece_update(&mut world, A);
    assert_eq!(world.actor_mut().presentation.kind_index(), 1);
    assert_eq!(world.take(), vec!["play_one_shot 0"]);
}

#[test]
fn the_last_hop_puts_the_piece_at_rest() {
    let mut world = piece(2, 1, 5.0);
    piece_update(&mut world, A);
    assert_eq!(world.actor_mut().presentation.kind_index(), 0);
    assert_eq!(world.take(), vec!["start_state 3", "play_one_shot 0"]);
}

#[test]
fn a_piece_without_a_count_is_put_at_rest_too() {
    let mut world = piece(2, 0, 5.0);
    piece_update(&mut world, A);
    assert_eq!(world.take(), vec!["start_state 3", "play_one_shot 0"]);
}

#[test]
fn a_waiting_piece_starts_to_bounce_when_its_time_is_up() {
    bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    let mut world = piece(1, 0, 5.0);
    world.actor_mut().timer = 0.0;
    world.floats = VecDeque::from([100.0]);
    piece_update(&mut world, A);
    assert_eq!(world.take(), vec!["start_state 2"]);
    assert_eq!(world.actor_mut().presentation.kind_index(), 3);
    // With time left it counts down.
    let mut world = piece(1, 0, 5.0);
    world.actor_mut().timer = 0.25;
    piece_update(&mut world, A);
    assert_eq!(world.actor_mut().timer, -0.25);
    assert!(world.take().is_empty());
}

#[test]
fn a_piece_at_rest_is_picked_up_by_the_player_in_reach() {
    for (distance, taken) in [(49.5, true), (50.5, false)] {
        let mut world = piece(3, 0, 5.0);
        world.framework.player_sense.noticeable = 1;
        world.framework.player_sense.position = Vec3::new(distance, 5.0, 0.0);
        piece_update(&mut world, A);
        let calls = world.take();
        assert_eq!(
            calls.contains(&"mark_for_deletion 0".to_string()),
            taken,
            "{distance}"
        );
        assert_eq!(
            calls.contains(&"set_progress_flag 1040".to_string()),
            taken,
            "{distance}"
        );
    }
}

#[test]
fn a_piece_in_sight_sparkles_with_a_chance_of_a_tenth_every_fourth_frame() {
    for (draw, sparkles) in [(0.15, false), (0.05, true)] {
        let mut world = piece(3, 0, 5.0);
        world.sphere_visible = true;
        world.floats = VecDeque::from([draw]);
        piece_update(&mut world, A);
        assert_eq!(
            world.take().contains(&"create_from_script 2".to_string()),
            sparkles,
            "{draw}"
        );
    }
}

#[test]
fn counts_of_pieces_found_already_add_to_the_container_count() {
    let mut world = container();
    block_mut::<World, JiggyBits>(&mut world, A, 0).collected = 1;
    world.flags_set.push(0x411);
    world.floats = VecDeque::from([1.0, 2.0]);
    container_on_message(&mut world, A, Message::AFTER_LOOP, 0);
    assert_eq!(block::<World, JiggyBits>(&world, A, 0).collected, 2);
}
