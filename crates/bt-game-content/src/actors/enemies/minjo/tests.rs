//! The parts of the Minjo the oracle's cases do not see: the kind's entry, and what follows from a
//! state it has just entered.

use super::state::{CHASE, DEAD, IDLE, RETURN, TURN};
use super::test_world::{CHASER, TestWorld, VERTICAL_AFTER_STEPS};
use super::{EXPLAINED, MINJO, MINJO_DATA, Minjo, enter_state, minjo_kinds, update};
use crate::kind::{block_mut, local, local_mut};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::KindRef;
use bt_game_core::subsystems::physics::steps::Motion;

/// A world whose Minjo is in `state`, with the player at right angles to it.
fn world_in(state: AnimationIndex) -> TestWorld {
    let mut world = TestWorld::new(state);
    world.framework.player_sense.position = Vec3::new(500.0, 0.0, 0.0);
    let this = world.framework.actors.get_mut(CHASER);
    this.local_data[0].set(Minjo::default());
    world
}

#[test]
fn the_kind_has_its_id_descriptor_and_hooks() {
    let kinds = minjo_kinds::<TestWorld>();
    let [(id, kind)] = kinds.as_slice() else {
        panic!("the module has one kind");
    };
    assert_eq!((*id, kind.data), (MINJO, MINJO_DATA));
    assert_eq!(kind.data.overlay.0, 401);
    let info = (kind.info)();
    assert!(info.update.is_some() && info.first_update.is_some());
    assert!(info.on_message.is_some() && info.on_remove.is_some());
    assert!(info.draw.is_none(), "the standard draw");
    let [Some(block), None] = info.data_blocks else {
        panic!("a Minjo has one data block");
    };
    assert_eq!(block().get::<Minjo>(), Some(&Minjo::default()));
}

#[test]
fn an_idle_minjo_turns_to_a_player_beside_it() {
    let mut world = world_in(IDLE);
    update(&mut world, CHASER);
    assert_eq!(world.state(), TURN);
}

#[test]
fn a_minjo_that_sets_out_does_not_turn_on_the_spot() {
    let mut world = world_in(IDLE);
    world.finds_player = true;
    update(&mut world, CHASER);
    assert_eq!(world.played, [CHASE]);
}

#[test]
fn only_the_first_chase_is_explained_in_the_words_of_the_colour() {
    let mut world = world_in(IDLE);
    world.content.enemies.minjo.colour_dialog_arguments[3] = 1234;
    block_mut::<_, Minjo>(&mut world, CHASER, 0).colour = 3;
    enter_state(&mut world, CHASER, CHASE);
    enter_state(&mut world, CHASER, CHASE);
    assert_eq!(world.flags, [EXPLAINED; 2]);
    assert_eq!(world.dialogs, [1234]);
}

#[test]
fn a_minjo_goes_home_at_half_its_speed() {
    let mut world = world_in(IDLE);
    let home = Vec3::new(7.0, 8.0, 9.0);
    block_mut::<_, Minjo>(&mut world, CHASER, 0).home = home;
    local_mut::<_, Motion>(&mut world, CHASER).velocity.z = 300.0;
    enter_state(&mut world, CHASER, CHASE);
    enter_state(&mut world, CHASER, RETURN);
    let motion = local::<_, Motion>(&world, CHASER);
    assert_eq!((motion.anchor, motion.velocity.y), (home, 150.0));
}

#[test]
fn a_dead_minjo_without_a_respawn_record_fades_out_when_its_animation_ends() {
    let fade = |world: &TestWorld| {
        let this = world.framework.actors.get(CHASER);
        this.presentation.fade_state()
    };
    let mut world = world_in(DEAD);
    world.framework.actors.get_mut(CHASER).kind = Some(KindRef(1));
    update(&mut world, CHASER);
    assert_eq!(fade(&world), FadeState::None);
    world.stopped = true;
    update(&mut world, CHASER);
    assert_eq!(fade(&world), FadeState::OutAndDelete);
}

#[test]
fn a_chasing_minjo_keeps_the_motion_its_steps_leave() {
    let mut world = world_in(CHASE);
    update(&mut world, CHASER);
    let motion = local::<_, Motion>(&world, CHASER);
    assert_eq!(motion.vertical, VERTICAL_AFTER_STEPS);
}
