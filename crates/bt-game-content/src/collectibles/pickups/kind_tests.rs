//! Tests of the pickup kinds (doubloon, big top ticket, Cheato page, empty honeycomb, invisibility pot, bean seed) in a world that
//! records the calls: the order of the services each kind calls (what the oracle compares against the original, pinned here so a
//! change of the order is seen without it), and the branches whose services answer by the case.

use std::collections::VecDeque;

use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::kind::{ActorId, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{
    Actor, ActorIndex, ActorInfo, ActorWorld, Actors, Framework,
};
use bt_game_core::actors::player::{InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::CollectibleRef;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

use super::collect::CollectServices;
use super::shared::PickupKindsServices;
use crate::collectibles::{
    bean_seed, big_top_ticket, cheato_page, doubloon, empty_honeycomb, invisibility_pot,
};
use crate::kind::{float_of_word, word_of};
use crate::state::{Content, ContentWorld};

/// One service call the kinds make.
#[derive(Debug, Clone, PartialEq)]
enum Call {
    Dialog(u16, i32),
    DialogLater(f32, u16),
    Talk(Option<MarkerId>, u32, u32, bool, i16),
    SetFlag(u16),
    Collected(u32, u32),
    Item(i32),
    Fanfare(i32),
    Track(i32),
    TrackAt(i32, i32),
    OneShot(SoundScriptRef),
    Sparkle(i32),
    Collidable(bool),
    Delete,
    DeleteMarker(MarkerId),
    FlagAsked(u16),
    State(u32),
    Lock(i32),
    Count(i32),
    Replace(u16, bool),
    Cutscene(u16, i32),
    Interrupt(i32, i32, f32),
    Script(Option<SoundScriptRef>),
    Packed(i32, i32),
    Sees(i32),
    Lacks(i32),
    Allocate,
    LightPosition(i32, Vec3),
    LightRadii(i32, [f32; 2]),
    LightColour(i32, IntRgb),
    FreeLight(i32),
    Twinkle(Vec3, i32),
}

/// The world: one actor (index 0, marker 0) and the answers of the services.
struct World {
    framework: Framework,
    content: Content,
    calls: Vec<Call>,
    delta: f32,
    flags_set: Vec<u16>,
    sees: bool,
    lacks: bool,
    count: i32,
    replace_was_set: bool,
    form: u8,
    light: i32,
    floats: VecDeque<f32>,
    first_passed: VecDeque<bool>,
    /// The lists of animation times the seed asked about.
    times_asked: Vec<Vec<f32>>,
}

impl World {
    fn new(actor: Actor) -> World {
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content: Content::default(),
            calls: Vec::new(),
            delta: 0.5,
            flags_set: Vec::new(),
            sees: true,
            lacks: true,
            count: 0,
            replace_was_set: false,
            form: 0,
            light: 0,
            floats: VecDeque::new(),
            first_passed: VecDeque::new(),
            times_asked: Vec::new(),
        }
    }

    /// An actor with the marker 0 at a position.
    fn at(position: Vec3) -> World {
        World::new(Actor {
            marker: Some(MarkerId(0)),
            position,
            ..Actor::default()
        })
    }

    fn actor(&self) -> &Actor {
        self.framework.actors.get(ActorIndex(0))
    }

    fn actor_mut(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ActorIndex(0))
    }

    /// The calls so far, emptied.
    fn take(&mut self) -> Vec<Call> {
        std::mem::take(&mut self.calls)
    }
}

const A: ActorIndex = ActorIndex(0);

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the kinds ask no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the kinds ask no kind")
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
        self.calls.push(Call::Dialog(topic.0, options));
    }
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag) {
        self.calls.push(Call::DialogLater(delay, topic.0));
    }
    fn start_talk(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        argument: i16,
    ) {
        self.calls.push(Call::Talk(
            owner,
            dialog,
            options,
            camera_target.is_some(),
            argument,
        ));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.calls.push(Call::SetFlag(flag.0));
    }
    fn mark_collected(&mut self, item: CollectibleRef) {
        self.calls
            .push(Call::Collected(item.index, item.category.0));
    }
    fn add_item(&mut self, item: ItemId) {
        self.calls.push(Call::Item(item.0));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.calls.push(Call::Fanfare(track));
    }
    fn start_track(&mut self, track: i32) {
        self.calls.push(Call::Track(track));
    }
    fn start_track_at(&mut self, track: i32, volume: i32) {
        self.calls.push(Call::TrackAt(track, volume));
    }
    fn burst(&mut self, _: &Vec3, _: ParticleScriptRef) {
        unreachable!("the kinds burst nothing");
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: &Vec3, sound: SoundScriptRef) {
        self.calls.push(Call::OneShot(sound));
    }
    fn sparkle(&mut self, _: &Vec3, kind: i32) {
        self.calls.push(Call::Sparkle(kind));
    }
    fn set_collidable(&mut self, _: ActorIndex, on: bool) {
        self.calls.push(Call::Collidable(on));
    }
    fn mark_for_deletion(&mut self, _: ActorIndex) {
        self.calls.push(Call::Delete);
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.calls.push(Call::DeleteMarker(marker));
    }
}

impl PickupKindsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(7)
    }
    fn flag_is_set(&mut self, flag: GameFlag) -> bool {
        self.calls.push(Call::FlagAsked(flag.0));
        self.flags_set.contains(&flag.0)
    }
    fn start_state(&mut self, _: ActorIndex, state: AnimationIndex) {
        self.calls.push(Call::State(state.0));
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {}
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
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32) {
        self.calls.push(Call::Twinkle(*position, sprite));
    }
    fn spawn_gold_twinkle(&mut self, _: &Vec3) {}
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn step_timer(&mut self, timer: &mut f32) -> bool {
        bt_core::time::countdown_step(timer, self.delta)
    }
    fn first_passed(&mut self, _: ActorIndex, times: &[f32]) -> Option<usize> {
        self.times_asked.push(times.to_vec());
        self.first_passed
            .pop_front()
            .expect("an answer")
            .then_some(0)
    }
    fn player_sees_actor(&mut self, _: ActorIndex, player: PlayerSlot) -> bool {
        self.calls.push(Call::Sees(player.0));
        self.sees
    }
    fn state_lacks_trait_200000(&mut self, player: PlayerSlot) -> bool {
        self.calls.push(Call::Lacks(player.0));
        self.lacks
    }
    fn player_form(&mut self, _: PlayerSlot) -> TransformationId {
        TransformationId(self.form)
    }
    fn set_control_lock(&mut self, _: PlayerSlot, lock: i32) {
        self.calls.push(Call::Lock(lock));
    }
    fn send_interrupt_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        value: f32,
    ) {
        self.calls
            .push(Call::Interrupt(player.0, interrupt.0, value));
    }
    fn collected_count(&mut self, category: i32) -> i32 {
        self.calls.push(Call::Count(category));
        self.count
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool {
        self.calls.push(Call::Replace(flag.0, on));
        self.replace_was_set
    }
    fn start_cutscene(&mut self, map: MapId, cutscene: i32) {
        self.calls.push(Call::Cutscene(map.0, cutscene));
    }
    fn play_sound_script(&mut self, _: Option<&Vec3>, script: Option<SoundScriptRef>) {
        self.calls.push(Call::Script(script));
    }
    fn play_packed_positional_sound(&mut self, sound: i32, _: &Vec3, distances: i32) {
        self.calls.push(Call::Packed(sound, distances));
    }
}

impl LightServices for World {
    fn allocate_light(&mut self) -> LightId {
        self.calls.push(Call::Allocate);
        LightId(self.light)
    }
    fn set_light_position(&mut self, light: LightId, position: &Vec3) {
        self.calls.push(Call::LightPosition(light.0, *position));
    }
    fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]) {
        self.calls.push(Call::LightRadii(light.0, radii));
    }
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {
        unreachable!("the kinds set no radii pair");
    }
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb) {
        self.calls.push(Call::LightColour(light.0, *colour));
    }
    fn set_light_channels(&mut self, _: LightId, _: i32, _: i32, _: i32) {
        unreachable!("the kinds set no channels");
    }
    fn set_light_flags(&mut self, _: LightId, _: i32) {
        unreachable!("the kinds set no light flags");
    }
    fn set_light_lit(&mut self, _: LightId, _: i32) {
        unreachable!("the kinds light nothing");
    }
    fn free_light(&mut self, light: LightId) {
        self.calls.push(Call::FreeLight(light.0));
    }
    fn light_position(&mut self, _: LightId) -> Vec3 {
        unreachable!("the kinds read no light position");
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        unreachable!("the kinds read no light flags");
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        unreachable!("the kinds read no light colour");
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        unreachable!("the kinds look for no light");
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        unreachable!("the kinds read no light radii");
    }
}

/// The word of a marker as a message carries it (the slot plus one).
fn marker_arg(slot: u8) -> i32 {
    i32::from(slot) + 1
}

// ---------------------------------------------------------------------------------------------
// The doubloon and the ticket

#[test]
fn the_doubloon_collection_runs_in_the_originals_order() {
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    world.content.collectibles.doubloon.collect_sound = SoundScriptRef(9);
    // The registry index is a word kept in the target yaw.
    assert_eq!(
        doubloon::on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 0x2A),
        1
    );
    assert_eq!(word_of(world.actor().target_yaw), 0x2A);
    assert_eq!(doubloon::on_message(&mut world, A, Message::TOUCHED, 0), 1);
    assert_eq!(
        world.take(),
        [
            Call::Dialog(0x165, 4),
            Call::Collected(0x2A, 7),
            Call::Item(0x4E),
            Call::OneShot(SoundScriptRef(9)),
            Call::Sparkle(0x13),
            Call::Delete,
        ]
    );
    assert_eq!(doubloon::on_message(&mut world, A, Message(0), 0), 0);
    assert!(world.take().is_empty());
}

#[test]
fn the_doubloon_turns_and_stays_inactive() {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    world.actor_mut().activity.set_active(true);
    doubloon::update(&mut world, A);
    // 300 degrees a second at the step of the world.
    assert_eq!(world.actor().rotation.y, 150.0);
    assert!(!world.actor().activity.active());
    world.actor_mut().rotation.x = 5.0;
    doubloon::first_update(&mut world, A);
    assert_eq!(world.actor().rotation.x, 0.0);
}

#[test]
fn the_thrown_doubloons_spin_twinkles_only_below_the_chance() {
    // Off screen: the coin only turns; no random number is drawn.
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    doubloon::spin(&mut world, A);
    assert_eq!(world.actor().rotation.y, 150.0);
    assert!(world.calls.is_empty());
    // On screen the twinkles' directions read the sine table; a table of zeros keeps the points at the actor.
    bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    // On screen: four tries; a draw below 0.015 twinkles (two spreads follow), one at or above it does not.
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    world.actor_mut().activity.set_drawn_this_frame(true);
    world.floats = [0.0149, 0.0, 0.0, 0.015, 0.02, 0.9].into();
    doubloon::spin(&mut world, A);
    assert!(world.floats.is_empty());
    let twinkles: Vec<_> = world
        .calls
        .iter()
        .filter(|call| matches!(call, Call::Twinkle(_, 0x9E2)))
        .collect();
    assert_eq!(twinkles.len(), 1);
}

#[test]
fn the_ticket_collection_runs_in_the_originals_order() {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    big_top_ticket::on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 3);
    assert_eq!(
        big_top_ticket::on_message(&mut world, A, Message::TOUCHED, 0),
        1
    );
    assert_eq!(
        world.take(),
        [
            Call::Dialog(0x19F, 4),
            Call::Collected(word_of(world.actor().target_yaw) as u32, 8),
            Call::Item(0x4D),
            Call::Fanfare(0x73),
            Call::Sparkle(0x11),
            Call::Collidable(false),
            Call::Delete,
        ]
    );
    assert_eq!(big_top_ticket::on_message(&mut world, A, Message(0), 0), 0);
}

#[test]
fn the_ticket_sinks() {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    big_top_ticket::update(&mut world, A);
    assert_eq!(world.actor().rotation.y, -87.5);
}

// ---------------------------------------------------------------------------------------------
// The Cheato page

#[test]
fn only_the_listed_page_is_excluded() {
    let data = cheato_page::CheatoPageData { excluded: [0x18] };
    assert!(cheato_page::excluded(&data, 0x18));
    for index in [0, 1, 0x17, 0x19, -1, 0x1800] {
        assert!(!cheato_page::excluded(&data, index), "{index}");
    }
}

fn page_world(index: u32) -> World {
    let mut world = World::at(Vec3::new(0.0, 0.0, 0.0));
    world.content.collectibles.cheato_page = cheato_page::CheatoPageData { excluded: [0x18] };
    world.actor_mut().target_pitch = float_of_word(index as i32);
    world
}

#[test]
fn a_page_the_player_does_not_see_stays() {
    let mut world = page_world(1);
    world.sees = false;
    cheato_page::collect(&mut world, A, MarkerId(0));
    assert_eq!(world.take(), [Call::Sees(0)]);
}

#[test]
fn a_collected_page_flies_to_the_player_once() {
    let mut world = page_world(1);
    world.framework.markers.get_mut(MarkerId(0)).actor_slot = 3 << 5;
    cheato_page::collect(&mut world, A, MarkerId(0));
    assert_eq!(
        world.take(),
        [
            Call::Sees(3),
            Call::Sparkle(0x14),
            Call::Item(0x4A),
            Call::Collected(1, 4),
            Call::Track(0x72),
            Call::Count(4),
            Call::Replace(0x67, true),
            Call::Lock(2),
            Call::Collidable(false),
            Call::State(2),
        ]
    );
    let actor = world.actor();
    assert_eq!(actor.timer, 0.75);
    assert!(actor.activity.active());
    assert!(!actor.lifecycle.visible());
    assert!(!actor.behaviour.has_blob_shadow());
}

#[test]
fn a_page_after_the_first_or_an_excluded_one_is_deleted() {
    let mut world = page_world(1);
    world.replace_was_set = true;
    cheato_page::collect(&mut world, A, MarkerId(0));
    assert_eq!(world.take().last(), Some(&Call::Delete));

    let mut world = page_world(0x18);
    cheato_page::collect(&mut world, A, MarkerId(0));
    let calls = world.take();
    // The exclusion decides before the flag is asked.
    assert!(!calls.iter().any(|c| matches!(c, Call::Replace(..))));
    assert_eq!(calls.last(), Some(&Call::Delete));
}

#[test]
fn the_fifth_page_speaks() {
    let mut world = page_world(1);
    world.count = 5;
    world.replace_was_set = true;
    cheato_page::collect(&mut world, A, MarkerId(0));
    let calls = world.take();
    assert!(calls.contains(&Call::Talk(Some(MarkerId(0)), 0x114A, 4, false, 0)));
    let mut world = page_world(1);
    world.count = 4;
    world.replace_was_set = true;
    cheato_page::collect(&mut world, A, MarkerId(0));
    assert!(!world.take().iter().any(|c| matches!(c, Call::Talk(..))));
}

#[test]
fn the_page_messages_store_or_collect() {
    let mut world = page_world(1);
    assert_eq!(
        cheato_page::on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 9),
        1
    );
    assert_eq!(word_of(world.actor().target_pitch), 9);
    assert_eq!(
        cheato_page::on_message(&mut world, A, Message::COLLECTIBLE_SPARKLES, 0),
        1
    );
    assert!(world.actor().lifecycle.kind_latch());
    assert_eq!(cheato_page::on_message(&mut world, A, Message(0), 0), 0);
    world.take();
    assert_eq!(
        cheato_page::on_message(&mut world, A, Message::TOUCHED, marker_arg(0)),
        1
    );
    assert!(!world.take().is_empty());
}

#[test]
fn a_page_ready_to_play_its_track_plays_it_once() {
    let mut world = page_world(1);
    world.actor_mut().lifecycle.set_kind_latch(true);
    cheato_page::first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            Call::FlagAsked(0x666),
            Call::Collidable(true),
            Call::Track(0x77)
        ]
    );
    assert!(!world.actor().lifecycle.kind_latch());
    world.flags_set.push(0x666);
    cheato_page::first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [Call::FlagAsked(0x666), Call::Collidable(false)]
    );
}

#[test]
fn a_flying_page_frees_the_player_and_starts_the_cutscene() {
    let mut world = page_world(1);
    world.actor_mut().territory.set_kind_state(2);
    world.actor_mut().timer = 0.25;
    cheato_page::update(&mut world, A);
    assert_eq!(
        world.take(),
        [Call::Lock(0), Call::Delete, Call::Cutscene(0xAD, 1)]
    );
    // A spinning page turns and does not stay active.
    let mut world = page_world(1);
    world.actor_mut().territory.set_kind_state(1);
    cheato_page::update(&mut world, A);
    assert_eq!(world.actor().rotation.y, 93.0);
}

// ---------------------------------------------------------------------------------------------
// The empty honeycomb

fn honeycomb_world() -> World {
    let mut world = World::at(Vec3::new(1.0, 100.0, 3.0));
    world.content.collectibles.empty_honeycomb = empty_honeycomb::EmptyHoneycombData {
        light_colour: [0xFF, 0xFF, 0xC0],
        light_radii: [250.0, 350.0],
    };
    world.actor_mut().target_pitch = 4.0;
    world
}

#[test]
fn the_honeycomb_collection_runs_in_the_originals_order() {
    let mut world = honeycomb_world();
    empty_honeycomb::collect(&mut world, A, MarkerId(0));
    assert_eq!(
        world.take(),
        [
            Call::Lacks(0),
            Call::FlagAsked(0x663),
            Call::Collected(4, 2),
            Call::TrackAt(9, 0x6D60),
            Call::DialogLater(2.0, 0x32),
            Call::Item(0x49),
            Call::Sparkle(0),
            Call::DeleteMarker(MarkerId(0)),
        ]
    );
}

#[test]
fn the_honeycomb_frees_its_light_first() {
    let mut world = honeycomb_world();
    world.actor_mut().ids.set_kind_value(0x34);
    empty_honeycomb::collect(&mut world, A, MarkerId(0));
    assert_eq!(world.take()[2], Call::FreeLight(0x34));
}

#[test]
fn the_honeycomb_stays_when_the_player_may_not_or_the_flag_is_set() {
    let mut world = honeycomb_world();
    world.lacks = false;
    empty_honeycomb::collect(&mut world, A, MarkerId(0));
    assert_eq!(world.take(), [Call::Lacks(0)]);
    let mut world = honeycomb_world();
    world.flags_set.push(0x663);
    empty_honeycomb::collect(&mut world, A, MarkerId(0));
    assert_eq!(world.take(), [Call::Lacks(0), Call::FlagAsked(0x663)]);
}

#[test]
fn the_honeycomb_light_uses_the_nine_bits_it_stored() {
    // The original keeps the light in nine bits of the ids word and passes what it stored on.
    let mut world = honeycomb_world();
    world.light = 0x1234;
    assert_eq!(
        empty_honeycomb::on_message(&mut world, A, Message::COLLECTIBLE_LIGHT, 0),
        1
    );
    assert_eq!(world.actor().ids.kind_value(), 0x34);
    let at = Vec3::new(1.0, 100.0, 3.0);
    assert_eq!(
        world.take(),
        [
            Call::Allocate,
            Call::LightPosition(0x34, at),
            Call::LightRadii(0x34, [250.0, 350.0]),
            Call::LightColour(0x34, IntRgb::new(0xFF, 0xFF, 0xC0)),
            Call::LightPosition(0x34, Vec3::new(1.0, 250.0, 3.0)),
        ]
    );
}

#[test]
fn the_honeycomb_messages_store_what_they_carry() {
    let mut world = honeycomb_world();
    assert_eq!(
        empty_honeycomb::on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 24),
        1
    );
    assert_eq!(world.actor().target_pitch, 24.0);
    assert_eq!(
        empty_honeycomb::on_message(&mut world, A, Message::COLLECTIBLE_FALLS, 3),
        1
    );
    assert!(world.actor().lifecycle.kind_latch_2());
    empty_honeycomb::on_message(&mut world, A, Message::COLLECTIBLE_FALLS, 2);
    assert!(!world.actor().lifecycle.kind_latch_2());
    assert_eq!(empty_honeycomb::on_message(&mut world, A, Message(0), 0), 0);
}

#[test]
fn the_honeycomb_turns_either_way() {
    let mut world = honeycomb_world();
    world.floats.push_back(1.0);
    empty_honeycomb::first_update(&mut world, A);
    assert_eq!(world.actor().timer, 200.0);
    world.floats.push_back(0.0);
    empty_honeycomb::first_update(&mut world, A);
    assert_eq!(world.actor().timer, -200.0);
}

// ---------------------------------------------------------------------------------------------
// The invisibility pot

fn pot_world() -> World {
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    world.content.collectibles.invisibility_pot.touch_sound = SoundScriptRef(5);
    world.actor_mut().rotation.y = 8.0;
    world
}

#[test]
fn the_pot_shows_and_hides() {
    let mut world = pot_world();
    world.actor_mut().lifecycle.set_visible(false);
    invisibility_pot::set_state(&mut world, A, invisibility_pot::APPEARS);
    assert!(world.actor().lifecycle.visible());
    assert_eq!(world.actor().alpha, 0);
    assert_eq!(world.take(), [Call::Collidable(true), Call::State(1)]);

    world.floats.push_back(0.75);
    invisibility_pot::set_state(&mut world, A, invisibility_pot::HIDES);
    assert!(!world.actor().lifecycle.visible());
    // The time hidden is the yaw (the touch's seconds) times the drawn factor.
    assert_eq!(world.actor().timer, 6.0);
    assert_eq!(world.take(), [Call::Collidable(false), Call::State(2)]);

    // Any other mode only starts its animation.
    invisibility_pot::set_state(&mut world, A, 7);
    assert_eq!(world.take(), [Call::State(7)]);
}

#[test]
fn a_hidden_pot_shows_itself_when_its_time_is_up() {
    let mut world = pot_world();
    world.actor_mut().territory.set_kind_state(2);
    world.actor_mut().timer = 0.25;
    invisibility_pot::update(&mut world, A);
    assert_eq!(world.take(), [Call::Collidable(true), Call::State(1)]);
    // A pot that is not hidden, or whose time is not up, waits.
    world.actor_mut().timer = 5.0;
    invisibility_pot::update(&mut world, A);
    world.actor_mut().territory.set_kind_state(1);
    world.actor_mut().timer = 0.25;
    invisibility_pot::update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn a_touched_pot_makes_the_player_invisible_and_hides() {
    let mut world = pot_world();
    world.floats.push_back(0.5);
    world.framework.markers.get_mut(MarkerId(1)).actor_slot = 2 << 5;
    assert_eq!(
        invisibility_pot::on_message(&mut world, A, Message::TOUCHED, marker_arg(1)),
        1
    );
    assert_eq!(
        world.take(),
        [
            Call::Interrupt(2, 0x67, 8.0),
            Call::Sparkle(2),
            Call::Script(Some(SoundScriptRef(5))),
            Call::Collidable(false),
            Call::State(2),
        ]
    );
    assert_eq!(
        invisibility_pot::on_message(&mut world, A, Message(0), 0),
        0
    );
    assert!(world.take().is_empty());
}

#[test]
fn the_pot_is_scaled_to_half() {
    let mut world = pot_world();
    invisibility_pot::first_update(&mut world, A);
    assert_eq!(world.actor().scale, 0.5);
}

// ---------------------------------------------------------------------------------------------
// The bean seed

fn seed_world(variant: u32) -> World {
    let mut world = World::at(Vec3::new(1.0, 2.0, 3.0));
    world.actor_mut().behaviour.set_placement_value(variant);
    world.content.collectibles.bean_seed = bean_seed::BeanSeedData {
        steps_a: [0.07, 0.2, 0.57, 0.7, -1.0],
        steps_b: [0.37, 0.87, -1.0],
    };
    world
}

#[test]
fn a_seed_whose_flag_is_set_is_removed() {
    let mut world = seed_world(3);
    bean_seed::first_update(&mut world, A);
    assert_eq!(world.take(), [Call::FlagAsked(0x340)]);
    world.flags_set.push(0x340);
    bean_seed::first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [Call::FlagAsked(0x340), Call::DeleteMarker(MarkerId(0))]
    );
}

#[test]
fn the_seed_steps_sound_at_the_animation_times_of_either_list() {
    let mut world = seed_world(0);
    world.first_passed.extend([true]);
    world.floats.push_back(1.0);
    bean_seed::update(&mut world, A);
    // The pitch fills the upper bits: 1023 << 21 added to the first row.
    assert_eq!(
        world.take(),
        [Call::Packed(
            ((1023u32 << 21) as i32).wrapping_add(0xDABF0),
            0x03E8_00FA
        )]
    );
    world.first_passed.extend([false, true]);
    world.floats.push_back(1.0);
    bean_seed::update(&mut world, A);
    assert_eq!(
        world.take(),
        [Call::Packed(
            ((1023u32 << 21) as i32).wrapping_add(0xDACD5),
            0x03E8_00FA
        )]
    );
    world.first_passed.extend([false, false]);
    bean_seed::update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_seed_asks_only_about_the_times_before_the_terminator() {
    let mut world = seed_world(0);
    world.content.collectibles.bean_seed = bean_seed::BeanSeedData {
        steps_a: [0.1, -1.0, 0.3, 0.4, 0.5],
        steps_b: [-1.0, 0.8, 0.9],
    };
    world.first_passed.extend([false, false]);
    bean_seed::update(&mut world, A);
    assert_eq!(world.times_asked, [vec![0.1], vec![]]);
    // A list without a terminator is asked about whole; -2 is no terminator.
    let mut world = seed_world(0);
    world.content.collectibles.bean_seed = bean_seed::BeanSeedData {
        steps_a: [0.1, 0.2, -2.0, 0.4, 0.5],
        steps_b: [0.6, 0.7, 0.8],
    };
    world.first_passed.extend([false, false]);
    bean_seed::update(&mut world, A);
    assert_eq!(
        world.times_asked,
        [vec![0.1, 0.2, -2.0, 0.4, 0.5], vec![0.6, 0.7, 0.8]]
    );
}

#[test]
fn a_touched_seed_is_collected_and_the_first_time_banjo_speaks() {
    let mut world = seed_world(2);
    world.form = 1;
    assert_eq!(bean_seed::on_message(&mut world, A, Message::TOUCHED, 0), 1);
    assert_eq!(
        world.take(),
        [
            Call::SetFlag(0x33F),
            Call::Fanfare(0),
            Call::Item(0x50),
            Call::FlagAsked(0x6BE),
            Call::Talk(Some(MarkerId(0)), 0x1430, 6, true, 0xC),
            Call::SetFlag(0x6BE),
            Call::DeleteMarker(MarkerId(0)),
        ]
    );
}

#[test]
fn a_touched_seed_says_nothing_to_another_form_or_after_the_line() {
    let mut world = seed_world(2);
    world.form = 4;
    bean_seed::on_message(&mut world, A, Message::TOUCHED, 0);
    assert!(!world.take().iter().any(|c| matches!(c, Call::Talk(..))));
    let mut world = seed_world(2);
    world.form = 1;
    world.flags_set.push(0x6BE);
    bean_seed::on_message(&mut world, A, Message::TOUCHED, 0);
    assert!(!world.take().iter().any(|c| matches!(c, Call::Talk(..))));
    assert_eq!(bean_seed::on_message(&mut world, A, Message(0), 0), 0);
}
