//! Unit tests of the talk: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn talk_table_names_its_four_hooks() {
    names_the_four(
        talk_hook::<TestWorld>,
        talk_exit::<TestWorld> as Hook,
        talk_enter::<TestWorld> as Hook,
        talk_update::<TestWorld> as Hook,
        talk_interrupt::<TestWorld> as Hook,
    );
}

fn interrupted_by(world: &mut TestWorld, code: i16) {
    world.me().state.interrupt = code;
}

#[test]
fn the_dialog_goes_on_until_an_update_finds_the_word_clear() {
    let mut world = TestWorld::new();
    talk_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[0], 1);
    talk_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[0], 0);
    assert_eq!(
        world.calls("set_state"),
        [format!("set_state{:?}", (SLOT, PlayerStateId::NONE))]
    );
    talk_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_state")[1],
        format!("set_state{:?}", (SLOT, PlayerStateId(1)))
    );
}

#[test]
fn the_dialogs_end_is_taken_and_keeps_the_talk_for_one_more_update() {
    let mut world = TestWorld::new();
    interrupted_by(&mut world, InterruptId::TALK.0 as i16);
    talk_interrupt(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[0], 1);
    assert_eq!(world.me().state.reply, InterruptReply::ACCEPTED);
    assert!(world.calls("answer_interrupt").is_empty());
}

#[test]
fn every_other_interrupt_is_answered_as_a_state_does() {
    let mut world = TestWorld::new();
    interrupted_by(&mut world, InterruptId::TALK.0 as i16 + 1);
    talk_interrupt(&mut world, SLOT);
    assert_eq!(world.me().scratch.words[0], 0);
    assert_eq!(world.calls("answer_interrupt").len(), 1);
}

#[test]
fn the_enter_stops_the_player_and_plays_the_look() {
    let mut world = TestWorld::new();
    world.me().physics.set_target_speed(5.0);
    talk_enter(&mut world, SLOT);
    assert_eq!(world.calls("apply_look_animation").len(), 1);
    assert_eq!(world.me().physics.target_speed(), 0.0);
}
