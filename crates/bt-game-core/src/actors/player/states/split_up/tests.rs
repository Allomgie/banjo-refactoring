//! Unit tests of the split-up: every getter hands out the four hooks the original's table names, in the order
//! exit, enter, update, interrupt (a table with two hooks swapped fails); and the behaviours the oracle
//! cannot tell apart with a stub that answers alike.

use super::*;
use crate::actors::player::states::ride::test_world::{Hook, SLOT, TestWorld, names_the_four};

#[test]
fn banjo_table_names_its_four_hooks() {
    names_the_four(
        split_up_banjo_hook::<TestWorld>,
        split_up_banjo_exit::<TestWorld> as Hook,
        split_up_banjo_enter::<TestWorld> as Hook,
        split_up_banjo_update::<TestWorld> as Hook,
        split_up_banjo_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn kazooie_table_names_its_four_hooks() {
    names_the_four(
        split_up_kazooie_hook::<TestWorld>,
        split_up_kazooie_exit::<TestWorld> as Hook,
        split_up_kazooie_enter::<TestWorld> as Hook,
        split_up_kazooie_update::<TestWorld> as Hook,
        split_up_kazooie_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn handover_table_names_its_four_hooks() {
    names_the_four(
        split_up_handover_hook::<TestWorld>,
        split_up_handover_exit::<TestWorld> as Hook,
        split_up_handover_enter::<TestWorld> as Hook,
        split_up_handover_update::<TestWorld> as Hook,
        split_up_handover_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn recoil_back_table_names_its_four_hooks() {
    names_the_four(
        recoil_back_hook::<TestWorld>,
        recoil_exit::<TestWorld> as Hook,
        recoil_back_enter::<TestWorld> as Hook,
        recoil_update::<TestWorld> as Hook,
        recoil_interrupt::<TestWorld> as Hook,
    );
}

#[test]
fn recoil_forward_table_names_its_four_hooks() {
    names_the_four(
        recoil_forward_hook::<TestWorld>,
        recoil_exit::<TestWorld> as Hook,
        recoil_forward_enter::<TestWorld> as Hook,
        recoil_update::<TestWorld> as Hook,
        recoil_interrupt::<TestWorld> as Hook,
    );
}

use bt_render::animation::controller::PlaybackType;

fn playing(world: &mut TestWorld, stopped: bool) {
    let playback = if stopped {
        PlaybackType::Stopped
    } else {
        PlaybackType::Loop
    };
    world
        .me()
        .animation
        .controller_mut()
        .set_playback_type(playback);
}

fn state_set(state: PlayerStateId) -> String {
    format!("set_state{:?}", (SLOT, state))
}

#[test]
fn banjo_stands_up_when_his_animation_has_stopped() {
    let mut world = TestWorld::new();
    playing(&mut world, false);
    split_up_banjo_update(&mut world, SLOT);
    assert_eq!(world.calls("set_state"), [state_set(PlayerStateId::NONE)]);
    assert!(world.calls("set_control_lock").is_empty());
    playing(&mut world, true);
    world.set("main_player", 1);
    split_up_banjo_update(&mut world, SLOT);
    assert_eq!(world.calls("set_state")[1], state_set(STAND_STATE));
    assert_eq!(world.calls("set_control_lock").len(), 1);
}

#[test]
fn the_control_goes_over_only_when_the_player_is_not_the_main_one() {
    let mut world = TestWorld::new();
    playing(&mut world, true);
    world.set("main_player", 0);
    split_up_banjo_update(&mut world, SLOT);
    assert!(world.calls("set_control_lock").is_empty());
}

#[test]
fn the_control_compares_the_records_own_slot() {
    let mut world = TestWorld::new();
    playing(&mut world, true);
    world.me().slot = PlayerSlot(2);
    world.set("main_player", 2);
    split_up_banjo_update(&mut world, SLOT);
    assert!(world.calls("set_control_lock").is_empty());
    world.set("main_player", 0);
    split_up_banjo_update(&mut world, SLOT);
    assert_eq!(world.calls("set_control_lock").len(), 1);
}

#[test]
fn banjos_exit_shows_the_text_unless_he_is_removed() {
    let mut world = TestWorld::new();
    world.me().state.next = PlayerStateId::NONE;
    split_up_banjo_exit(&mut world, SLOT);
    assert_eq!(world.calls("set_duo_state").len(), 1);
    assert_eq!(world.calls("show_first_time_text").len(), 1);
    world.me().state.next = REMOVED_STATE;
    split_up_banjo_exit(&mut world, SLOT);
    assert_eq!(world.calls("show_first_time_text").len(), 1);
}

#[test]
fn kazooies_exit_parks_the_records_own_slot() {
    let mut world = TestWorld::new();
    world.me().slot = PlayerSlot(3);
    split_up_kazooie_exit(&mut world, SLOT);
    assert_eq!(world.calls("set_duo_state").len(), 1);
    assert_eq!(
        world.calls("park_member"),
        [format!("park_member{:?}", (PlayerSlot(3),))]
    );
}

#[test]
fn the_phases_of_kazooies_split_do_their_own_things() {
    let mut world = TestWorld::new();
    set_split_phase(&mut world, SLOT, 1);
    assert_eq!(world.me().scratch.words[0], 1);
    assert_eq!(world.calls("play_voice_with_volume").len(), 1);
    assert!(world.calls("leave_at").is_empty());
    world.set("find_split_pad", 1);
    set_split_phase(&mut world, SLOT, 2);
    assert_eq!(world.me().scratch.words[0], 2);
    assert_eq!(world.calls("leave_at").len(), 1);
    assert_eq!(world.calls("find_split_pad").len(), 1);
    set_split_phase(&mut world, SLOT, 3);
    assert_eq!(world.me().scratch.words[0], 3);
    set_split_phase(&mut world, SLOT, 4);
    assert_eq!(world.me().scratch.words[0], 4);
    assert_eq!(world.calls("leave_at").len(), 1);
    assert_eq!(world.calls("play_voice_with_volume").len(), 1);
}

#[test]
#[should_panic(expected = "a split pad is near the player")]
fn the_second_phase_needs_a_pad() {
    let mut world = TestWorld::new();
    set_split_phase(&mut world, SLOT, 2);
}

#[test]
fn the_handover_waits_a_tenth_of_a_second_and_splits_up() {
    let mut world = TestWorld::new();
    world.delta = 0.04;
    split_up_handover_enter(&mut world, SLOT);
    assert_eq!(world.me().step_timers.get(WAIT_TIMER), WAIT_SECONDS);
    split_up_handover_update(&mut world, SLOT);
    split_up_handover_update(&mut world, SLOT);
    assert!(world.calls("split_up").is_empty());
    split_up_handover_update(&mut world, SLOT);
    assert_eq!(world.calls("split_up").len(), 1);
    assert_eq!(
        world.calls("set_state")[2],
        state_set(PlayerStateId::SPLIT_UP_BANJO)
    );
    assert_eq!(world.calls("set_state")[0], state_set(PlayerStateId::NONE));
}

#[test]
fn the_handovers_exit_does_nothing_and_its_interrupt_defers() {
    let mut world = TestWorld::new();
    split_up_handover_exit(&mut world, SLOT);
    assert!(world.log.is_empty());
    split_up_handover_interrupt(&mut world, SLOT);
    split_up_banjo_interrupt(&mut world, SLOT);
    split_up_kazooie_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt_later").len(), 3);
}

#[test]
fn the_recoils_stand_up_when_stopped() {
    let mut world = TestWorld::new();
    playing(&mut world, false);
    recoil_update(&mut world, SLOT);
    assert_eq!(world.calls("set_state")[0], state_set(PlayerStateId::NONE));
    playing(&mut world, true);
    recoil_update(&mut world, SLOT);
    assert_eq!(world.calls("set_state")[1], state_set(STAND_STATE));
    recoil_interrupt(&mut world, SLOT);
    assert_eq!(world.calls("answer_interrupt(").len(), 1);
}
