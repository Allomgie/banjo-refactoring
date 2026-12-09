//! Unit tests of the silo wait: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn silo_wait_table_names_its_four_hooks() {
    names_the_four(
        silo_wait_hook::<TestWorld>,
        silo_wait_exit::<TestWorld> as Hook,
        silo_wait_enter::<TestWorld> as Hook,
        silo_wait_update::<TestWorld> as Hook,
        silo_wait_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn the_silos_end_stands_the_player_up_and_is_taken() {
    let mut world = TestWorld::new();
    world.me().state.interrupt = 0x90;
    silo_wait_interrupt(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state"),
        [format!("set_state{:?}", (SLOT, PlayerStateId(1)))]
    );
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
    assert!(world.calls("answer_interrupt_later").is_empty());
}

#[test]
fn every_other_interrupt_is_deferred() {
    let mut world = TestWorld::new();
    world.me().state.interrupt = 0x91;
    silo_wait_interrupt(&mut world, SLOT);
    assert!(world.calls("set_state").is_empty());
    assert_eq!(world.calls("answer_interrupt_later").len(), 1);
}

#[test]
fn the_update_does_nothing() {
    let mut world = TestWorld::new();
    silo_wait_update(&mut world, SLOT);
    assert!(world.log.is_empty());
}
