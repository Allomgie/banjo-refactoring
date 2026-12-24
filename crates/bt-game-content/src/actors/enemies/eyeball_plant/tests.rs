//! The parts of the eyeball plant the oracle's cases do not see: the kinds' entries, what follows
//! from a state a plant has just entered, and what the port stops at.

use super::seed::{SEED, SEED_DATA};
use super::state::{
    DEAD, DEAD_AWAKE, HAND_OVER, HAND_OVER_AWAKE, SLEEP, SPIT, TAKE_OVER, WATCH, WILT, WILT_AWAKE,
};
use super::test_world::{HOLDER, JIGGY_ACTOR, SECOND, THIRD, TestWorld};
use super::{
    BURST_SEED, DEFEATED_TRACK, EYEBALL_PLANT, EYEBALL_PLANT_DATA, EyeballLocal, FIRST_WILT,
    JiggyLink, LAST_WORDS, MAKE_JIGGY, SPIT_SEED, eyeball_plant_kinds, on_message, set_state,
    update,
};
use crate::kind::{block, block_mut, local};
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::actors::framework::markers::is_collidable;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::ControlLock;

/// The camera's place needs a sine table: one of zeros, like the other tests of this crate.
fn install_sine_table() {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("the table has the right length")
        .install();
}

/// Whether a plant holds the jiggy, and whether its link has one.
fn has_jiggy(world: &TestWorld, plant: super::ActorIndex) -> [bool; 2] {
    let link = block::<_, JiggyLink>(world, plant, 0);
    [
        super::holds_jiggy(world, plant),
        link.jiggy.marker.is_some(),
    ]
}

/// A world without the jiggy the holder should have.
fn world_without_jiggy(state: super::AnimationIndex) -> TestWorld {
    let mut world = TestWorld::new(state);
    block_mut::<_, JiggyLink>(&mut world, HOLDER, 0)
        .jiggy
        .clear();
    world
}

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = eyeball_plant_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    assert_eq!(
        named,
        [(EYEBALL_PLANT, EYEBALL_PLANT_DATA), (SEED, SEED_DATA)]
    );
    assert!(kinds.iter().all(|(_, kind)| kind.data.overlay.0 == 608));
    let [plant, seed] = [0, 1].map(|kind: usize| (kinds[kind].1.info)());
    assert!(plant.update.is_some() && plant.first_update.is_some() && plant.on_message.is_some());
    assert!(seed.update.is_some() && seed.first_update.is_none() && seed.on_message.is_some());
    assert!(plant.draw.is_none() && seed.draw.is_none(), "standard");
    let [Some(link), None] = plant.data_blocks else {
        panic!("a plant has one data block");
    };
    assert_eq!(link().get::<JiggyLink>(), Some(&JiggyLink::default()));
    assert!(seed.data_blocks.iter().all(Option::is_none));
}

#[test]
fn a_struck_holder_wilts_as_it_was_and_names_the_plant_of_the_lowest_variant() {
    for (before, after) in [(SLEEP, WILT), (SPIT, WILT_AWAKE)] {
        let mut world = TestWorld::new(before);
        on_message(&mut world, HOLDER, Message::STRUCK, 0);
        assert_eq!(world.played, [(HOLDER, after)]);
        let successor = local::<_, EyeballLocal>(&world, HOLDER).successor;
        assert_eq!(successor, world.framework.actors.get(THIRD).marker);
        assert_eq!(world.dialogs, [FIRST_WILT.1]);
        assert_eq!(world.locks, [ControlLock::LISTENING]);
    }
}

#[test]
fn a_dead_holder_hands_the_jiggy_to_its_successor() {
    for (before, after) in [(HAND_OVER, DEAD), (HAND_OVER_AWAKE, DEAD_AWAKE)] {
        let mut world = TestWorld::new(before);
        let successor = world.framework.actors.get(SECOND).marker;
        let this = super::local_mut::<_, EyeballLocal>(&mut world, HOLDER);
        this.successor = successor;
        let activity = &mut world.framework.actors.get_mut(SECOND).activity;
        activity.set_radius(70);
        update(&mut world, HOLDER);
        assert_eq!(world.played, [(SECOND, TAKE_OVER), (HOLDER, after)]);
        let activity = &world.framework.actors.get(SECOND).activity;
        assert_eq!(activity.radius(), 0, "the new holder is active everywhere");
        assert_eq!(has_jiggy(&world, SECOND), [true, true]);
        assert!(!super::holds_jiggy(&world, HOLDER));
        assert!(world.pushed_from.is_empty(), "a dead plant carries nothing");
    }
}

#[test]
fn a_wilted_holder_hands_over_only_to_a_successor() {
    install_sine_table();
    for (before, with, without) in [
        (WILT, HAND_OVER, DEAD),
        (WILT_AWAKE, HAND_OVER_AWAKE, DEAD_AWAKE),
    ] {
        let mut world = TestWorld::new(before);
        world.stopped = true;
        update(&mut world, HOLDER);
        assert_eq!(world.played, [(HOLDER, without)]);
        assert!(is_collidable(&world.framework, JIGGY_ACTOR));
        assert_eq!(world.dialogs, [LAST_WORDS.1]);

        let mut world = TestWorld::new(before);
        world.stopped = true;
        let successor = world.framework.actors.get(SECOND).marker;
        super::local_mut::<_, EyeballLocal>(&mut world, HOLDER).successor = successor;
        update(&mut world, HOLDER);
        assert_eq!(world.played, [(HOLDER, with)]);
        assert!(!is_collidable(&world.framework, JIGGY_ACTOR));
        assert_eq!(
            world.pushed_from,
            [JIGGY_ACTOR],
            "it still carries the jiggy"
        );
    }
}

#[test]
fn the_new_holder_sleeps_and_gives_the_player_back_when_the_jiggy_is_there() {
    install_sine_table();
    let mut world = TestWorld::new(TAKE_OVER);
    world.framework.actors.get_mut(HOLDER).kind = Some(KindRef(1));
    update(&mut world, HOLDER);
    assert_eq!(world.played, [(HOLDER, SLEEP)]);
    assert_eq!(world.locks, [ControlLock::NONE]);
    assert_eq!(world.framework.actors.get(JIGGY_ACTOR).alpha, 255);
}

#[test]
fn the_last_plant_goes_when_its_words_are_said() {
    install_sine_table();
    let mut world = TestWorld::new(DEAD);
    world.framework.actors.get_mut(HOLDER).kind = Some(KindRef(1));
    super::set_holds_camera(&mut world, HOLDER, true);
    update(&mut world, HOLDER);
    assert_eq!(world.framework.pending_deletes, 0);
    let words = (LAST_WORDS.1 << 16) as i32;
    on_message(&mut world, HOLDER, Message::DIALOG_ENDED, words);
    update(&mut world, HOLDER);
    assert_eq!(world.framework.pending_deletes, 1);
    assert_eq!(world.tracks, [DEFEATED_TRACK]);
}

#[test]
fn a_plant_rests_longer_the_more_plants_are_alive() {
    let mut world = TestWorld::new(WATCH);
    let rest = |world: &mut TestWorld| {
        set_state(world, HOLDER, WATCH);
        local::<_, EyeballLocal>(world, HOLDER).spit_cooldown
    };
    assert_eq!(rest(&mut world), 1.5);
    set_state(&mut world, THIRD, WILT);
    assert_eq!(rest(&mut world), 1.0);
}

#[test]
#[should_panic(expected = "seed spawn failed")]
fn a_seed_that_cannot_be_made_panics() {
    on_message(
        &mut TestWorld::new(SPIT),
        HOLDER,
        Message::AFTER_LOOP,
        SPIT_SEED as i32,
    );
}

#[test]
#[should_panic(expected = "burst seed spawn failed")]
fn a_bursting_seed_that_cannot_be_made_panics() {
    on_message(
        &mut TestWorld::new(WILT),
        HOLDER,
        Message::AFTER_LOOP,
        BURST_SEED as i32,
    );
}

#[test]
#[should_panic(expected = "jiggy spawn failed")]
fn a_jiggy_that_cannot_be_made_panics() {
    on_message(
        &mut TestWorld::new(SLEEP),
        HOLDER,
        Message::AFTER_LOOP,
        MAKE_JIGGY as i32,
    );
}

#[test]
#[should_panic(expected = "come from no exploder")]
fn pieces_without_an_exploder_panic() {
    on_message(
        &mut TestWorld::new(DEAD),
        HOLDER,
        Message::SKELETON_EXPLODED,
        0,
    );
}

#[test]
#[should_panic(expected = "no jiggy to fade")]
fn a_plant_without_the_jiggy_cannot_fade_it() {
    update(&mut world_without_jiggy(HAND_OVER), HOLDER);
}

#[test]
#[should_panic(expected = "the last plant has no jiggy")]
fn the_last_plant_needs_the_jiggy() {
    let mut world = world_without_jiggy(WILT);
    world.stopped = true;
    update(&mut world, HOLDER);
}

#[test]
#[should_panic(expected = "struck by no marker")]
fn a_seed_struck_by_no_marker_panics() {
    super::seed::on_message(&mut TestWorld::new(SPIT), SECOND, Message::STRUCK, 0);
}
