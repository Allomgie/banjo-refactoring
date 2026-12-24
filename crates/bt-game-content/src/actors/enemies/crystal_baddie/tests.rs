//! The parts of the crystal baddie the oracle's cases do not see: the kind's entry, the round of its
//! states, and the messages the original answers by reading through a null pointer.

use super::state::{CHASE, GIVE_UP, IDLE, NOTICE};
use super::{CRYSTAL_BADDIE, CRYSTAL_BADDIE_DATA, crystal_baddie_kinds, on_message, update};
use crate::actors::enemies::minjo::route_chaser::Steering;
use crate::actors::enemies::minjo::test_world::{CHASER, TestWorld, VERTICAL_AFTER_STEPS};
use crate::kind::local;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::physics::steps::Motion;

fn world_in(state: AnimationIndex) -> TestWorld {
    let mut world = TestWorld::new(state);
    let this = world.framework.actors.get_mut(CHASER);
    this.local_data[0].set(Steering::default());
    world
}

#[test]
fn the_kind_has_its_id_descriptor_and_hooks() {
    let kinds = crystal_baddie_kinds::<TestWorld>();
    let [(id, kind)] = kinds.as_slice() else {
        panic!("the module has one kind");
    };
    assert_eq!((*id, kind.data), (CRYSTAL_BADDIE, CRYSTAL_BADDIE_DATA));
    assert_eq!(kind.data.overlay.0, 352);
    let info = (kind.info)();
    assert!(info.update.is_some() && info.first_update.is_some() && info.draw.is_some());
    assert!(info.on_message.is_some() && info.on_remove.is_some());
    let [Some(block), None] = info.data_blocks else {
        panic!("a crystal baddie has one data block");
    };
    let block = block();
    assert_eq!(block.get::<Steering>(), Some(&Steering::default()));
}

#[test]
fn it_notices_chases_and_rests_before_it_notices_again() {
    let mut world = world_in(IDLE);
    world.finds_player = true;
    world.stopped = true;
    update(&mut world, CHASER);
    assert_eq!(world.state(), NOTICE);
    update(&mut world, CHASER);
    assert_eq!(world.state(), CHASE);
    let motion = local::<_, Motion>(&world, CHASER);
    assert_eq!((motion.speed, motion.velocity.y), (0.0, 425.0));

    let mut world = world_in(GIVE_UP);
    world.finds_player = true;
    world.stopped = true;
    update(&mut world, CHASER);
    update(&mut world, CHASER);
    assert_eq!(world.state(), IDLE, "it rests");
}

#[test]
fn it_keeps_the_motion_the_steps_of_its_chase_leave() {
    let mut world = world_in(CHASE);
    update(&mut world, CHASER);
    let motion = local::<_, Motion>(&world, CHASER);
    assert_eq!(motion.vertical, VERTICAL_AFTER_STEPS);
}

#[test]
#[should_panic(expected = "shot by no marker")]
fn a_shot_needs_a_shooter() {
    on_message(&mut world_in(IDLE), CHASER, Message::SHOT, 0);
}

#[test]
#[should_panic(expected = "exploded by no exploder")]
fn the_pieces_need_an_exploder() {
    on_message(&mut world_in(IDLE), CHASER, Message::EXPLODED, 0);
}
