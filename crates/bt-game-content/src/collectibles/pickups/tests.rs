//! Tests of the thrown pickups and of the collection helper, in a world that records the calls.

use super::collect::{CollectServices, CollectStep, run};
use super::*;
use crate::state::{Content, ContentWorld};
use bt_core::math::color::IntRgb;
use bt_game_core::actors::framework::ActorWorld;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::actors::framework::{Actor, Actors, Framework};
use bt_game_core::actors::player::{InterruptId, TransformationId};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

#[derive(Debug, PartialEq)]
enum Call {
    Delta,
    MainPlayer,
    Held,
    PlayerPosition,
    CarryOffsets(f32, f32),
    Give(ActorId),
    Lose(ActorId),
    NoteThrown(ActorId),
    ActorOfMarker(MarkerId),
    State(AnimationIndex),
    Delete(ActorIndex),
    DeleteMarker(MarkerId),
    Send(ActorId, Message, i32),
    OneShot(SoundScriptRef),
    Sparkle(i32),
    TrackIfFree(i32),
    Collidable(bool),
    Radius,
    Height,
    Cylinder(f32, f32, f32, u32),
    Flag(GameFlag),
    Form,
    Dialog(GameFlag, i32),
    DialogLater(f32, GameFlag),
    Talk(u32, u32, bool, i16),
    SetFlag(GameFlag),
    Collected(CollectibleRef),
    Add(ItemId),
    Track(i32),
    TrackAt(i32, i32),
    Burst(ParticleScriptRef),
}

struct World {
    framework: Framework,
    content: Content,
    calls: Vec<Call>,
    delta: f32,
    /// The owner of each talk and the position of each one-shot sound, as the helper passed them.
    owners: Vec<Option<MarkerId>>,
    sound_positions: Vec<Vec3>,
    held: Option<MarkerId>,
    player_at: Vec3,
    flag_set: bool,
    banjo: bool,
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
            delta: 1.0 / 30.0,
            owners: Vec::new(),
            sound_positions: Vec::new(),
            held: None,
            player_at: Vec3::new(0.0, 0.0, 0.0),
            flag_set: false,
            banjo: false,
        }
    }

    /// A pickup of an id in a state, at a position, with the marker 0.
    fn pickup(id: ActorId, state: AnimationIndex, position: Vec3) -> World {
        let mut actor = Actor {
            marker: Some(MarkerId(0)),
            position,
            ..Actor::default()
        };
        actor.ids.set_actor_id(id);
        actor.territory.set_kind_state(state.0);
        World::new(actor)
    }

    fn actor(&self) -> &Actor {
        self.framework.actors.get(ActorIndex(0))
    }

    fn block(&mut self) -> ThrownPickup {
        *local_mut::<World, ThrownPickup>(self, ActorIndex(0))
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
        unreachable!("the pickups ask no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the pickups ask no kind")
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
        self.calls.push(Call::Dialog(topic, options));
    }
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag) {
        self.calls.push(Call::DialogLater(delay, topic));
    }
    fn start_talk(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        argument: i16,
    ) {
        self.owners.push(owner);
        self.calls.push(Call::Talk(
            dialog,
            options,
            camera_target.is_some(),
            argument,
        ));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.calls.push(Call::SetFlag(flag));
    }
    fn mark_collected(&mut self, item: CollectibleRef) {
        self.calls.push(Call::Collected(item));
    }
    fn add_item(&mut self, item: ItemId) {
        self.calls.push(Call::Add(item));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.calls.push(Call::TrackIfFree(track));
    }
    fn start_track(&mut self, track: i32) {
        self.calls.push(Call::Track(track));
    }
    fn start_track_at(&mut self, track: i32, volume: i32) {
        self.calls.push(Call::TrackAt(track, volume));
    }
    fn burst(&mut self, _: &Vec3, script: ParticleScriptRef) {
        self.calls.push(Call::Burst(script));
    }
    fn play_one_shot(&mut self, _: ActorIndex, position: &Vec3, sound: SoundScriptRef) {
        self.sound_positions.push(*position);
        self.calls.push(Call::OneShot(sound));
    }
    fn sparkle(&mut self, _: &Vec3, kind: i32) {
        self.calls.push(Call::Sparkle(kind));
    }
    fn set_collidable(&mut self, _: ActorIndex, on: bool) {
        self.calls.push(Call::Collidable(on));
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.calls.push(Call::Delete(actor));
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.calls.push(Call::DeleteMarker(marker));
    }
}

impl PickupKindsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.calls.push(Call::Delta);
        self.delta
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.calls.push(Call::MainPlayer);
        PlayerSlot(0)
    }
    fn flag_is_set(&mut self, flag: GameFlag) -> bool {
        self.calls.push(Call::Flag(flag));
        self.flag_set
    }
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex) {
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state.0);
        self.calls.push(Call::State(state));
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        unreachable!("the thrown pickups are not drawn");
    }
    fn camera_position(&mut self) -> Vec3 {
        unreachable!("the thrown doubloon is not on screen in these tests");
    }
    fn next_unit(&mut self) -> f32 {
        unreachable!("the thrown doubloon is not on screen in these tests");
    }
    fn next_float_in(&mut self, _: f32, _: f32) -> f32 {
        unreachable!("the thrown doubloon is not on screen in these tests");
    }
    fn chance(&mut self, _: f32) -> bool {
        unreachable!("the thrown pickups roll no chance");
    }
    fn spawn_twinkle(&mut self, _: &Vec3, _: i32) {
        unreachable!("the thrown doubloon is not on screen in these tests");
    }
    fn spawn_gold_twinkle(&mut self, _: &Vec3) {
        unreachable!("the thrown pickups twinkle only as the doubloon does");
    }
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        unreachable!("the thrown pickups ask no centre");
    }
    fn step_timer(&mut self, _: &mut f32) -> bool {
        unreachable!("the thrown pickups run no timer");
    }
    fn first_passed(&mut self, _: ActorIndex, _: &[f32]) -> Option<usize> {
        unreachable!("the thrown pickups ask no animation time");
    }
    fn player_sees_actor(&mut self, _: ActorIndex, _: PlayerSlot) -> bool {
        unreachable!("the thrown pickups do not ask whether the player sees them");
    }
    fn state_lacks_trait_200000(&mut self, _: PlayerSlot) -> bool {
        unreachable!("the thrown pickups ask no trait");
    }
    fn player_form(&mut self, _: PlayerSlot) -> TransformationId {
        unreachable!("the thrown pickups ask for no form");
    }
    fn set_control_lock(&mut self, _: PlayerSlot, _: i32) {
        unreachable!("the thrown pickups lock no controls");
    }
    fn send_interrupt_with_value(&mut self, _: PlayerSlot, _: InterruptId, _: f32) {
        unreachable!("the thrown pickups send no interrupt");
    }
    fn collected_count(&mut self, _: i32) -> i32 {
        unreachable!("the thrown pickups count nothing");
    }
    fn replace_progress_flag(&mut self, _: GameFlag, _: bool) -> bool {
        unreachable!("the thrown pickups replace no flag");
    }
    fn start_cutscene(&mut self, _: MapId, _: i32) {
        unreachable!("the thrown pickups start no cutscene");
    }
    fn play_sound_script(&mut self, _: Option<&Vec3>, _: Option<SoundScriptRef>) {
        unreachable!("the thrown pickups play no script");
    }
    fn play_packed_positional_sound(&mut self, _: i32, _: &Vec3, _: i32) {
        unreachable!("the thrown pickups play no packed sound");
    }
}

impl PickupsServices for World {
    fn held_item_marker(&mut self) -> Option<MarkerId> {
        self.calls.push(Call::Held);
        self.held
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.calls.push(Call::PlayerPosition);
        self.player_at
    }
    fn set_carry_offsets(&mut self, _: PlayerSlot, height: f32, second: f32) {
        self.calls.push(Call::CarryOffsets(height, second));
    }
    fn give_carried(&mut self, _: PlayerSlot, id: ActorId) {
        self.calls.push(Call::Give(id));
    }
    fn lose_carried(&mut self, _: PlayerSlot, id: ActorId) {
        self.calls.push(Call::Lose(id));
    }
    fn note_thrown(&mut self, id: ActorId) {
        self.calls.push(Call::NoteThrown(id));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.calls.push(Call::ActorOfMarker(marker));
        ActorIndex(0)
    }
    fn send_to_actor_id(&mut self, id: ActorId, message: Message, argument: i32) {
        self.calls.push(Call::Send(id, message, argument));
    }
    fn actor_radius(&mut self, _: ActorIndex) -> f32 {
        self.calls.push(Call::Radius);
        12.0
    }
    fn actor_height(&mut self, _: ActorIndex) -> f32 {
        self.calls.push(Call::Height);
        34.0
    }
    fn keep_out_of_cylinder(&mut self, _: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: u32) {
        self.calls.push(Call::Cylinder(y_max, y_min, radius, mask));
    }
    fn main_player_is_in(&mut self, _: TransformationMask) -> bool {
        self.calls.push(Call::Form);
        self.banjo
    }
}

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The frames the arc takes from a height to fall below a target height (28 per frame, 5 less each).
fn frames_to(start_y: f32, target_y: f32) -> f32 {
    let (mut speed, mut y, mut frames) = (28.0_f32, start_y, 0.0_f32);
    while !(y < target_y && speed < 0.0) {
        speed -= 5.0;
        y += speed;
        frames += 1.0;
    }
    frames
}

#[test]
fn the_throw_takes_as_many_frames_as_the_arc_needs() {
    for (start, target) in [(10.0, 100.0), (10.0, 10.0), (100.0, 10.0), (0.0, -500.0)] {
        let mut world = World::pickup(THROWN_BEAN, phase::RESTING, at(0.0, start, 0.0));
        throw_to(&mut world, MarkerId(0), &at(60.0, target, -30.0));
        let frames = frames_to(start, target);
        assert_eq!(world.actor().timer, frames * 30.0, "{start} to {target}");
        let block = world.block();
        assert_eq!(
            block.velocity,
            at(60.0 / frames * 30.0, 28.0 * 30.0, -30.0 / frames * 30.0)
        );
        assert_eq!(block.landing, at(60.0, target, -30.0));
    }
}

#[test]
fn the_throw_announces_all_kinds_but_six() {
    for (id, announced) in [
        (THROWN_BEAN, true),
        (THROWN_1D9, true),
        (THROWN_3CA, true),
        (THROWN_3CB, true),
        (THROWN_4D7, true),
        (THROWN_TICKET, false),
        (THROWN_HONEYCOMB, false),
        (THROWN_CHEATO_PAGE, false),
        (THROWN_DOUBLOON, false),
        (THROWN_BLUE_EGG, false),
        (THROWN_PINK_EGG, false),
    ] {
        let mut world = World::pickup(id, phase::RESTING, Vec3::default());
        throw_to(&mut world, MarkerId(0), &at(1.0, 1.0, 1.0));
        let expected = if announced {
            vec![
                Call::ActorOfMarker(MarkerId(0)),
                Call::NoteThrown(id),
                Call::State(phase::THROWN),
            ]
        } else {
            vec![Call::ActorOfMarker(MarkerId(0)), Call::State(phase::THROWN)]
        };
        assert_eq!(world.calls, expected, "{id:?}");
        assert_eq!(world.actor().territory.kind_state(), 4);
    }
}

#[test]
#[should_panic]
fn a_target_no_whole_number_holds_stops_the_throw() {
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, Vec3::default());
    throw_to(&mut world, MarkerId(0), &at(f32::NAN, 0.0, 0.0));
}

/// A flying pickup that lands in this step: landing row 5 below it, falling.
fn landing(id: ActorId, state: AnimationIndex) -> World {
    let mut world = World::pickup(id, state, at(0.0, 5.0, 0.0));
    world.content.collectibles.pickups = PickupsData {
        bean_landing: SoundScriptRef(1),
        landing: SoundScriptRef(2),
    };
    *local_mut::<World, ThrownPickup>(&mut world, ActorIndex(0)) = ThrownPickup {
        landing: at(1.0, 5.0, 1.0),
        velocity: at(0.0, -300.0, 0.0),
    };
    world
}

#[test]
fn a_landing_plays_the_sound_of_its_kind() {
    for (id, sound) in [
        (THROWN_BEAN, Some(1)),
        (THROWN_1D9, Some(2)),
        (THROWN_BLUE_EGG, Some(2)),
        (THROWN_PINK_EGG, Some(2)),
        (THROWN_3CA, None),
        (THROWN_3CB, None),
        (THROWN_4D7, None),
        (THROWN_TICKET, None),
        (THROWN_CHEATO_PAGE, None),
        (THROWN_DOUBLOON, None),
        (THROWN_HONEYCOMB, None),
    ] {
        let mut world = landing(id, phase::FLYING);
        fly(&mut world, ActorIndex(0));
        let mut expected = vec![Call::Delta];
        expected.extend(sound.map(|row| Call::OneShot(SoundScriptRef(row))));
        expected.push(Call::State(phase::RESTING));
        assert_eq!(world.calls, expected, "{id:?}");
        assert_eq!(
            world.actor().position.y,
            5.0,
            "it stops at the landing height"
        );
    }
}

#[test]
fn a_thrown_pickup_that_lands_in_a_deleting_marker_disappears() {
    let mut world = landing(THROWN_TICKET, phase::THROWN);
    world
        .framework
        .markers
        .get_mut(MarkerId(0))
        .packed
        .set_kind(DISAPPEARING_MARKER_KIND);
    fly(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls,
        [
            Call::Delta,
            Call::Send(LANDING_END_ACTOR, LANDING_END, 0),
            Call::Delete(ActorIndex(0)),
            Call::State(phase::RESTING),
        ]
    );
    // Not in state 4 (the marker kind is not read): it only rests.
    let mut world = landing(THROWN_TICKET, phase::FLYING);
    world
        .framework
        .markers
        .get_mut(MarkerId(0))
        .packed
        .set_kind(DISAPPEARING_MARKER_KIND);
    fly(&mut world, ActorIndex(0));
    assert_eq!(world.calls, [Call::Delta, Call::State(phase::RESTING)]);
}

#[test]
fn the_flight_clears_the_throw_bits_on_landing() {
    let mut world = landing(THROWN_TICKET, phase::FLYING);
    {
        let flags = &mut world.framework.actors.get_mut(ActorIndex(0)).lifecycle;
        flags.set_thrown(true);
        flags.set_hand_over_pending(true);
    }
    fly(&mut world, ActorIndex(0));
    let flags = world.actor().lifecycle;
    assert!(!flags.thrown() && !flags.hand_over_pending());
}

#[test]
fn a_pickup_in_the_air_keeps_flying() {
    let mut world = World::pickup(THROWN_BEAN, phase::THROWN, at(0.0, 500.0, 0.0));
    *local_mut::<World, ThrownPickup>(&mut world, ActorIndex(0)) = ThrownPickup {
        landing: at(0.0, 0.0, 0.0),
        velocity: at(30.0, 100.0, -60.0),
    };
    fly(&mut world, ActorIndex(0));
    // Gravity first, then the move: vy = 100 - 150 * (30 * dt) = -50.
    let block = world.block();
    assert_eq!(block.velocity.y, 100.0 - 150.0 * (30.0 * (1.0 / 30.0)));
    assert_eq!(
        world.actor().position,
        at(1.0, 500.0 + block.velocity.y / 30.0, -2.0)
    );
    assert_eq!(world.calls, [Call::Delta]);
}

#[test]
fn the_held_pickup_follows_the_player_or_is_lost() {
    // Not the player's any more: the player loses it, it is deleted.
    let mut world = World::pickup(THROWN_BEAN, phase::HELD, Vec3::default());
    world.held = Some(MarkerId(3));
    follow_holder(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls,
        [
            Call::Held,
            Call::MainPlayer,
            Call::Lose(THROWN_BEAN),
            Call::Delete(ActorIndex(0))
        ]
    );
    // Still held, thrown again: thrown at the player.
    let mut world = World::pickup(THROWN_BEAN, phase::HELD, Vec3::default());
    world.held = Some(MarkerId(0));
    world
        .framework
        .actors
        .get_mut(ActorIndex(0))
        .lifecycle
        .set_thrown(true);
    world.player_at = at(5.0, 6.0, 7.0);
    follow_holder(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls[..4],
        [
            Call::Held,
            Call::MainPlayer,
            Call::PlayerPosition,
            Call::ActorOfMarker(MarkerId(0))
        ]
    );
    assert_eq!(world.block().landing, at(5.0, 6.0, 7.0));
    // Still held, not thrown: nothing.
    let mut world = World::pickup(THROWN_BEAN, phase::HELD, Vec3::default());
    world.held = Some(MarkerId(0));
    follow_holder(&mut world, ActorIndex(0));
    assert_eq!(world.calls, [Call::Held]);
}

#[test]
fn only_a_resting_or_flying_pickup_is_collected() {
    for state in 1..=5 {
        let mut world = World::pickup(THROWN_1D9, AnimationIndex(state), Vec3::default());
        assert_eq!(
            on_message(&mut world, ActorIndex(0), Message::TOUCHED, 0),
            1
        );
        if state <= 2 {
            assert_eq!(
                world.calls,
                [
                    Call::Sparkle(5),
                    Call::TrackIfFree(0xE),
                    Call::MainPlayer,
                    Call::Give(THROWN_1D9),
                    Call::Delete(ActorIndex(0)),
                ]
            );
        } else {
            assert_eq!(world.calls, []);
        }
    }
    let mut world = World::pickup(THROWN_TICKET, phase::RESTING, Vec3::default());
    collect(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls,
        [
            Call::MainPlayer,
            Call::Give(THROWN_TICKET),
            Call::Delete(ActorIndex(0))
        ]
    );
}

#[test]
fn the_activation_drops_a_held_on_set_up_pickup_to_state_three() {
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, Vec3::default());
    assert_eq!(
        on_message(&mut world, ActorIndex(0), Message::ACTIVATED, 0),
        1
    );
    assert_eq!(world.calls, []);
    world
        .framework
        .actors
        .get_mut(ActorIndex(0))
        .lifecycle
        .set_hand_over_pending(true);
    on_message(&mut world, ActorIndex(0), Message::ACTIVATED, 0);
    assert_eq!(
        world.calls,
        [
            Call::MainPlayer,
            Call::CarryOffsets(0.0, 0.0),
            Call::State(phase::HELD)
        ]
    );
    assert_eq!(on_message(&mut world, ActorIndex(0), Message(0x1234), 0), 0);
}

#[test]
fn the_update_runs_the_state_and_skips_a_deleted_pickup() {
    let mut world = World::pickup(THROWN_BEAN, phase::NEW, Vec3::default());
    update(&mut world, ActorIndex(0));
    assert_eq!(world.calls, [Call::State(phase::RESTING)]);
    world.calls.clear();
    update(&mut world, ActorIndex(0));
    assert_eq!(world.calls, []);
    world
        .framework
        .actors
        .get_mut(ActorIndex(0))
        .territory
        .set_kind_state(phase::HELD.0);
    world
        .framework
        .actors
        .get_mut(ActorIndex(0))
        .lifecycle
        .set_pending_delete(true);
    update(&mut world, ActorIndex(0));
    assert_eq!(world.calls, []);
}

#[test]
fn the_deflecting_kind_pushes_unless_the_relic_is_back_or_the_player_is_not_banjo() {
    let set_kind = |world: &mut World| {
        world
            .framework
            .markers
            .get_mut(MarkerId(0))
            .packed
            .set_kind(DEFLECTING_MARKER_KIND);
    };
    // The relic is back: collidable off, a push with mask 10.
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, at(1.0, 2.0, 3.0));
    set_kind(&mut world);
    world.flag_set = true;
    update(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls,
        [
            Call::Flag(GOLD_RELIC_RETURNED),
            Call::Collidable(false),
            Call::Height,
            Call::Radius,
            Call::Cylinder(34.0, 0.0, 12.0, 10)
        ]
    );
    // Banjo or Banjo-Kazooie: on, mask 8.
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, Vec3::default());
    set_kind(&mut world);
    world.banjo = true;
    update(&mut world, ActorIndex(0));
    assert_eq!(
        world.calls[..3],
        [
            Call::Flag(GOLD_RELIC_RETURNED),
            Call::Form,
            Call::Collidable(true)
        ]
    );
    assert_eq!(world.calls[5], Call::Cylinder(34.0, 0.0, 12.0, 8));
    // Not resting: no push.
    let mut world = World::pickup(THROWN_BEAN, phase::HELD, Vec3::default());
    set_kind(&mut world);
    world.held = Some(MarkerId(0));
    update(&mut world, ActorIndex(0));
    assert!(
        world
            .calls
            .iter()
            .all(|call| !matches!(call, Call::Cylinder(..)))
    );
}

#[test]
fn the_spinning_doubloon_starts_upright() {
    let mut world = World::pickup(THROWN_DOUBLOON, phase::NEW, Vec3::default());
    world.framework.actors.get_mut(ActorIndex(0)).rotation = at(45.0, 90.0, 10.0);
    first_update_spinning(&mut world, ActorIndex(0));
    assert_eq!(world.actor().rotation, at(0.0, 90.0, 10.0));
}

#[test]
fn the_kinds_are_registered_under_their_ids_and_descriptors() {
    let kinds = pickup_kinds::<World>();
    assert_eq!(kinds.len(), 11);
    for (id, entry) in kinds {
        let info = (entry.info)();
        assert_eq!(info.actor_id, id);
        assert!(info.update.is_some() && info.on_message.is_some());
        assert_eq!(entry.data.overlay, OverlayRef(177));
    }
    assert_eq!(thrown_bean_entry::<World>().data.offset, 0x868);
    assert_eq!(thrown_honeycomb_entry::<World>().data.offset, 0xA60);
}

#[test]
fn a_collection_does_its_steps_in_order() {
    let mut world = World::pickup(THROWN_DOUBLOON, phase::RESTING, at(1.0, 2.0, 3.0));
    let topic = GameFlag(0x165);
    run(
        &mut world,
        ActorIndex(0),
        7,
        &[
            CollectStep::FirstTimeDialog { topic, options: 4 },
            CollectStep::LaterFirstTimeDialog { delay: 0.5, topic },
            CollectStep::Talk {
                dialog: 9,
                options: 1,
                at_actor: true,
                argument: -1,
            },
            CollectStep::SetFlag(topic),
            CollectStep::MarkCollected(CollectibleCategory(7)),
            CollectStep::AddItem(ItemId::DOUBLOONS),
            CollectStep::Fanfare(0xE),
            CollectStep::Track(3),
            CollectStep::TrackAt {
                track: 4,
                volume: 5,
            },
            CollectStep::Burst(ParticleScriptRef(6)),
            CollectStep::QuickSound(SoundScriptRef(8)),
            CollectStep::Sparkle(0x13),
            CollectStep::NotCollidable,
            CollectStep::Delete,
            CollectStep::DeleteByMarker,
        ],
    );
    assert_eq!(
        world.calls,
        [
            Call::Dialog(topic, 4),
            Call::DialogLater(0.5, topic),
            Call::Talk(9, 1, true, -1),
            Call::SetFlag(topic),
            Call::Collected(CollectibleRef::new(7, CollectibleCategory(7))),
            Call::Add(ItemId::DOUBLOONS),
            Call::TrackIfFree(0xE),
            Call::Track(3),
            Call::TrackAt(4, 5),
            Call::Burst(ParticleScriptRef(6)),
            Call::OneShot(SoundScriptRef(8)),
            Call::Sparkle(0x13),
            Call::Collidable(false),
            Call::Delete(ActorIndex(0)),
            Call::DeleteMarker(MarkerId(0)),
        ]
    );
    assert_eq!(
        world.owners,
        [Some(MarkerId(0))],
        "the talk is the pickup's marker's"
    );
    assert_eq!(
        world.sound_positions,
        [at(1.0, 2.0, 3.0)],
        "the sound is where the pickup is"
    );
    // The same steps in another order give the calls in that order.
    let mut other = World::pickup(THROWN_DOUBLOON, phase::RESTING, Vec3::default());
    run(
        &mut other,
        ActorIndex(0),
        1,
        &[CollectStep::Delete, CollectStep::Sparkle(1)],
    );
    assert_eq!(other.calls, [Call::Delete(ActorIndex(0)), Call::Sparkle(1)]);
}

fn info_has_the_doubloons_draw() -> bool {
    thrown_doubloon_info::<World>().draw.is_some() && thrown_bean_info::<World>().draw.is_none()
}

#[test]
fn the_thrown_doubloon_spins_after_its_update() {
    let mut world = World::pickup(THROWN_DOUBLOON, phase::NEW, Vec3::default());
    update_spinning(&mut world, ActorIndex(0));
    // Off screen the spin only turns the coin by 300 degrees a second.
    assert_eq!(world.calls, [Call::State(phase::RESTING), Call::Delta]);
    assert_eq!(world.actor().rotation.y, world.delta * 300.0);
    assert!(info_has_the_doubloons_draw());
    let info = thrown_doubloon_info::<World>();
    assert!(info.first_update.is_some());
    assert!(thrown_bean_info::<World>().first_update.is_none());
}

#[test]
fn the_arc_ends_only_below_the_target() {
    // From height 0 the arc passes 23, 41, 54, 62, 65 (rising to its top), then 63, 56: a target of 63 is not
    // "below" at the sixth frame (63 < 63 is false), so the throw takes seven frames.
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, at(0.0, 0.0, 0.0));
    throw_to(&mut world, MarkerId(0), &at(0.0, 63.0, 0.0));
    assert_eq!(world.actor().timer, 7.0 * 30.0);
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, at(0.0, 0.0, 0.0));
    throw_to(&mut world, MarkerId(0), &at(0.0, 64.0, 0.0));
    assert_eq!(world.actor().timer, 6.0 * 30.0);
    // The target's whole part is what the arc aims at: 63.9 is 63.
    let mut world = World::pickup(THROWN_BEAN, phase::RESTING, at(0.0, 0.0, 0.0));
    throw_to(&mut world, MarkerId(0), &at(0.0, 63.9, 0.0));
    assert_eq!(world.actor().timer, 7.0 * 30.0);
}

#[test]
fn a_pickup_exactly_at_the_landing_height_has_not_landed() {
    // With half a second per frame gravity takes 2250 off the speed and the move is half the speed: from
    // 60 with a speed of 2150 the pickup is at 10 after the step, exactly its landing height.
    let mut world = World::pickup(THROWN_TICKET, phase::THROWN, at(0.0, 60.0, 0.0));
    world.delta = 0.5;
    *local_mut::<World, ThrownPickup>(&mut world, ActorIndex(0)) = ThrownPickup {
        landing: at(0.0, 10.0, 0.0),
        velocity: at(0.0, 2150.0, 0.0),
    };
    fly(&mut world, ActorIndex(0));
    assert_eq!(world.calls, [Call::Delta]);
    assert_eq!(world.actor().position.y, 10.0);
    // A rising pickup below the landing height has not landed either.
    let mut world = World::pickup(THROWN_TICKET, phase::THROWN, at(0.0, 60.0, 0.0));
    world.delta = 0.5;
    *local_mut::<World, ThrownPickup>(&mut world, ActorIndex(0)) = ThrownPickup {
        landing: at(0.0, 100.0, 0.0),
        velocity: at(0.0, 2400.0, 0.0),
    };
    fly(&mut world, ActorIndex(0));
    assert_eq!(world.calls, [Call::Delta]);
}

impl LightServices for World {
    fn allocate_light(&mut self) -> LightId {
        unreachable!("the pickups' tests allocate no light");
    }
    fn set_light_position(&mut self, _: LightId, _: &Vec3) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_radii(&mut self, _: LightId, _: [f32; 2]) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_channels(&mut self, _: LightId, _: i32, _: i32, _: i32) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_flags(&mut self, _: LightId, _: i32) {
        unreachable!("the pickups' tests set no light");
    }
    fn set_light_lit(&mut self, _: LightId, _: i32) {
        unreachable!("the pickups' tests set no light");
    }
    fn free_light(&mut self, _: LightId) {
        unreachable!("the pickups' tests free no light");
    }
    fn light_position(&mut self, _: LightId) -> Vec3 {
        unreachable!("the pickups' tests read no light");
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        unreachable!("the pickups' tests read no light");
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        unreachable!("the pickups' tests read no light");
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        unreachable!("the pickups' tests look for no light");
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        unreachable!("the pickups' tests read no light");
    }
}

crate::collectibles::jiggy::shared::unreachable_jiggy_services!(World);
crate::collectibles::jinjo::shared::unreachable_jinjo_services!(World);
crate::collectibles::nests::shared::unreachable_nests_services!(World);
crate::collectibles::honeycomb_energy::shared::unreachable_honey_services!(World);
crate::collectibles::glowbo::shared::unreachable_glowbo_services!(World);
crate::collectibles::stop_n_swop::unreachable_stop_n_swop_services!(World);

#[test]
fn the_family_registers_each_kind_under_the_id_of_its_descriptor() {
    let kinds = crate::collectibles::collectible_kinds::<World>();
    let ids: Vec<u16> = kinds.iter().map(|(id, _)| id.0).collect();
    for (id, entry) in &kinds {
        assert_eq!((entry.info)().actor_id, *id);
    }
    // The eleven thrown kinds, then the doubloon, the ticket, the page, the honeycomb, the pot and the seed,
    // then the jiggy, its unlock notice, the collect sequence, the dance, the container, the piece and the dummy,
    // then the Jinjo, the village Jinjo and the family cutscene's controller, then the thirteen nests and the
    // three honeycomb energy kinds, then the four Glowbo kinds and the ice key, the egg and the cart.
    assert_eq!(ids.len(), 50);
    use crate::collectibles::dummy_jiggy::DUMMY_JIGGY;
    use crate::collectibles::glowbo::{GLOWBO, PAID_GLOWBO, PAID_MEGA_GLOWBO, REWARD_GLOWBO};
    use crate::collectibles::honeycomb_energy::{BIG_HONEY_DROP, HONEY_DROP, PLACED_HONEYCOMB};
    use crate::collectibles::jiggy::JIGGY;
    use crate::collectibles::jiggy::bits::{JIGGY_BITS_CONTAINER, JIGGY_BITS_PIECE};
    use crate::collectibles::jiggy::collect::JIGGY_COLLECT;
    use crate::collectibles::jiggy::dance::JIGGY_DANCE;
    use crate::collectibles::jiggy::unlock_notice::JIGGY_NOTICE;
    use crate::collectibles::jinjo::family_cutscene::FAMILY_CUTSCENE;
    use crate::collectibles::jinjo::{JINJO, VILLAGE_JINJO};
    use crate::collectibles::nests::{
        BLUE_EGG_NEST, CLOCKWORK_EGG_NEST, CYCLING_EGG_NEST, CYCLING_FEATHER_NEST, FIRE_EGG_NEST,
        GOLD_FEATHER_NEST, GRENADE_EGG_NEST, ICE_EGG_NEST, ITEM_45_NEST, NOTE_NEST,
        RED_FEATHER_NEST, SPECIAL_NEST, TREBLE_CLEF_NEST,
    };
    use crate::collectibles::stop_n_swop::{bk_cart::BK_CART, eggs::EGG, ice_key::ICE_KEY};
    let later_kinds = [
        JIGGY,
        JIGGY_NOTICE,
        JIGGY_COLLECT,
        JIGGY_DANCE,
        JIGGY_BITS_CONTAINER,
        JIGGY_BITS_PIECE,
        DUMMY_JIGGY,
        JINJO,
        VILLAGE_JINJO,
        FAMILY_CUTSCENE,
        BLUE_EGG_NEST,
        FIRE_EGG_NEST,
        GRENADE_EGG_NEST,
        ICE_EGG_NEST,
        CLOCKWORK_EGG_NEST,
        SPECIAL_NEST,
        ITEM_45_NEST,
        RED_FEATHER_NEST,
        GOLD_FEATHER_NEST,
        NOTE_NEST,
        TREBLE_CLEF_NEST,
        CYCLING_EGG_NEST,
        CYCLING_FEATHER_NEST,
        PLACED_HONEYCOMB,
        HONEY_DROP,
        BIG_HONEY_DROP,
        GLOWBO,
        PAID_GLOWBO,
        PAID_MEGA_GLOWBO,
        REWARD_GLOWBO,
        ICE_KEY,
        EGG,
        BK_CART,
    ]
    .map(|id| id.0);
    for id in [0x4E5, 0x3C6, 0x136, 0x220, 0x2BB, 0x40D]
        .into_iter()
        .chain(later_kinds)
    {
        assert_eq!(ids.iter().filter(|&&i| i == id).count(), 1, "{id:#x}");
    }
}
