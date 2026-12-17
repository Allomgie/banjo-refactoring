//! Unit tests of the pair's standing states: the decision's order, the idle's enter, exit and
//! turn in place, the fidget helpers, the landing, the drone's wrappers and the four state tables.

use super::*;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
use crate::actors::player::states::walk::probe::{clear_answers, set_answer};

/// The unit's services on the attack states' probe: a log, and answers from `set_answer`.
mod probe {
    use super::*;

    impl StandServices for AttackProbe {
        fn state_class(&mut self, _: PlayerSlot, state: PlayerStateId) -> i32 {
            self.log.push(format!("state_class{:?}", (state,)));
            answer("state_class") as i32
        }
        fn release(&mut self, _: PlayerSlot) {
            self.log.push("release".to_string());
        }
        fn is_split_up(&mut self, _: PlayerSlot) -> bool {
            self.log.push("is_split_up".to_string());
            answer("is_split_up") != 0
        }
        fn start_idle_blink(&mut self, _: PlayerSlot) {
            self.log.push("start_idle_blink".to_string());
        }
        fn start_blink_once(&mut self, _: PlayerSlot) {
            self.log.push("start_blink_once".to_string());
        }
        fn stop_blink_sequence(&mut self, _: PlayerSlot) {
            self.log.push("stop_blink_sequence".to_string());
        }
        fn close_eyes(&mut self, _: PlayerSlot) {
            self.log.push("close_eyes".to_string());
        }
        fn open_eyes(&mut self, _: PlayerSlot) {
            self.log.push("open_eyes".to_string());
        }
        fn play_effect(&mut self, _: PlayerSlot, sound: i32, pitch: f32) {
            self.log.push(format!("play_effect{:?}", (sound, pitch)));
        }
        fn drone_enter(&mut self, _: PlayerSlot) {
            self.log.push("drone_enter".to_string());
        }
        fn drone_update(&mut self, _: PlayerSlot) {
            self.log.push("drone_update".to_string());
        }
        fn drone_exit(&mut self, _: PlayerSlot) {
            self.log.push("drone_exit".to_string());
        }
        fn drone_interrupt(&mut self, _: PlayerSlot) {
            self.log.push("drone_interrupt".to_string());
        }
        fn set_eggs_blocked(&mut self, _: PlayerSlot, blocked: u8) {
            self.log.push(format!("set_eggs_blocked{:?}", (blocked,)));
        }
    }

    /// The tables of a test: the alone sequence 0x08 0x10 0x40 (three steps), the together
    /// sequence 0x20 0x08.
    impl StandTablesWorld for AttackProbe {
        fn fidget_step(&self, sequence: FidgetSequence, position: u32) -> Option<FidgetStep> {
            let table: &[u8] = match sequence {
                FidgetSequence::Alone => &[0x08, 0x10, 0x40],
                FidgetSequence::Together => &[0x20, 0x08],
            };
            table.get(position as usize).map(|&step| FidgetStep(step))
        }
    }

    thread_local! {
        static ANSWERS: std::cell::RefCell<std::collections::BTreeMap<&'static str, i64>> =
            const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
    }

    /// Sets the answer of one of this unit's services.
    pub(super) fn set_stand(key: &'static str, value: i64) {
        ANSWERS.with(|answers| {
            answers.borrow_mut().insert(key, value);
        });
    }

    pub(super) fn clear_stand() {
        ANSWERS.with(|answers| answers.borrow_mut().clear());
    }

    fn answer(key: &'static str) -> i64 {
        ANSWERS.with(|answers| answers.borrow().get(key).copied().unwrap_or(0))
    }
}

fn fresh() -> AttackProbe {
    clear_answers();
    probe::clear_stand();
    AttackProbe::new()
}

fn state_asked(state: i32) -> String {
    format!("set_state{:?}", (PlayerStateId(state),))
}

fn zone(probe: &mut AttackProbe, zone: StickZone) {
    probe.me().stick.zones.zone = zone;
}

#[test]
fn the_stick_zones_pick_the_walking_states_and_the_dead_zone_keeps_the_caller_state() {
    for (stick_zone, state) in [
        (StickZone::First, 0x1F),
        (StickZone::Second, 2),
        (StickZone::Third, 3),
        (StickZone::Fourth, 4),
        (StickZone::Dead, 0x55),
    ] {
        let mut probe = fresh();
        zone(&mut probe, stick_zone);
        assert_eq!(
            stand_next_state(&mut probe, SLOT, PlayerStateId(0x55)),
            PlayerStateId(state),
            "{stick_zone:?}"
        );
    }
}

#[test]
fn z_overrides_the_zone_and_the_attack_button_overrides_z() {
    let mut probe = fresh();
    zone(&mut probe, StickZone::Fourth);
    probe.buttons.push(("button_held", ControllerButton::Z));
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(7)
    );
    probe.buttons.push(("button_pressed", ControllerButton::B));
    set_answer("attack_state", 0x30);
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x30)
    );
    assert_eq!(
        probe.calls("attack_state"),
        [format!("attack_state{:?}", (PlayerStateId(7), false))]
    );
}

#[test]
fn a_pressed_a_asks_the_jump_then_the_meeting_then_the_swap_which_ends_the_decision() {
    let mut probe = fresh();
    probe.buttons.push(("button_pressed", ControllerButton::A));
    probe.set("jump_state", 0x51);
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x51)
    );
    assert_eq!(probe.calls("ready_for_duo").len(), 1);
    set_answer("duo_meeting_and_together", 1);
    set_answer("ready_for_duo", 1);
    probe.log.clear();
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0xB8)
    );
    assert_eq!(probe.calls("ready_for_duo").len(), 0);
    set_answer("duo_meeting_and_together", 0);
    probe.log.clear();
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId::NONE
    );
    assert_eq!(probe.calls("take_off_shoes_and_swap").len(), 1);
    assert_eq!(
        probe.calls("wants_first_person").len(),
        0,
        "the swap returns at once"
    );
}

#[test]
fn the_first_person_the_slide_and_the_water_override_in_that_order() {
    let mut probe = fresh();
    set_answer("wants_first_person", 1);
    set_answer("drone_state", 0x61);
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x61)
    );
    assert_eq!(probe.calls("drone_state").len(), 1);
    set_answer("slip_requested", 1);
    probe.log.clear();
    stand_next_state(&mut probe, SLOT, PlayerStateId::NONE);
    assert_eq!(probe.calls("drone_state").len(), 2);
    probe.set("in_water", 1);
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x2D)
    );
    set_answer("state_from_flags", 0x7A);
    assert_eq!(
        stand_next_state(&mut probe, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x7A)
    );
}

#[test]
fn the_next_fidget_position_goes_on_and_wraps_at_the_length_signed() {
    let mut scratch = StateScratch::default();
    scratch.words[2] = 6;
    assert_eq!(next_fidget_position(&scratch, 0), 1);
    assert_eq!(next_fidget_position(&scratch, 4), 5);
    assert_eq!(next_fidget_position(&scratch, 5), 0);
    assert_eq!(next_fidget_position(&scratch, 9), 0);
    assert_eq!(
        next_fidget_position(&scratch, u32::MAX),
        0,
        "-1 + 1 is 0 below the length"
    );
    scratch.words[2] = 0;
    assert_eq!(next_fidget_position(&scratch, 0), 0);
    scratch.words[2] = u32::MAX;
    assert_eq!(
        next_fidget_position(&scratch, 7),
        0,
        "a negative length wraps at once"
    );
}

#[test]
fn the_current_step_reads_the_sequence_of_word_1_at_word_0() {
    let probe = AttackProbe::new();
    let mut scratch = StateScratch::default();
    scratch.words[1] = 0;
    scratch.words[0] = 2;
    assert_eq!(current_fidget_step(&probe, &scratch), FidgetStep(0x40));
    scratch.words[1] = 1;
    scratch.words[0] = 0;
    assert_eq!(current_fidget_step(&probe, &scratch), FidgetStep(0x20));
}

#[test]
#[should_panic(expected = "stand: the fidget position lies outside its sequence")]
fn a_position_beyond_the_sequence_panics() {
    let probe = AttackProbe::new();
    let mut scratch = StateScratch::default();
    scratch.words[1] = 1;
    scratch.words[0] = 2;
    let _ = current_fidget_step(&probe, &scratch);
}

#[test]
#[should_panic(expected = "stand: the fidget sequence word is neither 0 nor 1")]
fn a_sequence_word_beside_0_and_1_panics() {
    let probe = AttackProbe::new();
    let mut scratch = StateScratch::default();
    scratch.words[1] = 2;
    let _ = current_fidget_step(&probe, &scratch);
}

#[test]
fn the_tables_value_answers_a_step_per_sequence_and_none_beyond() {
    let tables = StandTables {
        alone: vec![FidgetStep(8)],
        together: vec![FidgetStep(1), FidgetStep(2)],
    };
    assert_eq!(tables.step(FidgetSequence::Alone, 0), Some(FidgetStep(8)));
    assert_eq!(tables.step(FidgetSequence::Alone, 1), None);
    assert_eq!(
        tables.step(FidgetSequence::Together, 1),
        Some(FidgetStep(2))
    );
    assert_eq!(tables.step(FidgetSequence::Together, 2), None);
}

#[test]
fn the_fidget_step_bits_are_tested_one_by_one() {
    let step = FidgetStep(FidgetStep::IDLE.0 | FidgetStep::SHORT_FIDGET.0);
    assert!(step.has(FidgetStep::IDLE));
    assert!(step.has(FidgetStep::SHORT_FIDGET));
    assert!(!step.has(FidgetStep::LONG_FIDGET));
    assert!(!FidgetStep(0).has(FidgetStep::IDLE_SQUAWK));
}

#[test]
fn the_enter_sets_up_the_sequence_by_the_pairs_state_and_zeroes_the_turn() {
    for (split, sequence, length) in [(1, 0, 6), (0, 1, 21)] {
        let mut probe = fresh();
        probe::set_stand("is_split_up", split);
        probe.me().scratch.words = [9, 9, 9, 9];
        probe.me().physics.set_target_speed(40.0);
        stand_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words, [0, sequence, length, 0]);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        assert_eq!(probe.calls("start_idle_blink").len(), 1);
        assert_eq!(probe.calls("set_modes").len(), 1);
        assert_eq!(probe.calls("release").len(), 0);
    }
}

#[test]
fn the_enter_lets_go_for_the_class_0xa_only() {
    let mut probe = fresh();
    probe::set_stand("state_class", 0xA);
    stand_enter(&mut probe, SLOT);
    assert_eq!(probe.calls("release").len(), 1);
    let mut probe = fresh();
    probe::set_stand("state_class", 0xB);
    stand_enter(&mut probe, SLOT);
    assert_eq!(probe.calls("release").len(), 0);
}

#[test]
fn the_exit_clears_the_expression_stops_the_blink_and_opens_the_eyes() {
    let mut probe = fresh();
    stand_exit(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "set_expression(0,)".to_string(),
            "stop_blink_sequence".to_string(),
            "open_eyes".to_string()
        ]
    );
}

#[test]
fn the_turn_in_place_bounds_the_yaw_in_the_dead_zone_off_centre_and_keeps_the_yaw_after() {
    let mut probe = fresh();
    zone(&mut probe, StickZone::Dead);
    probe.me().stick.distance = 0.5;
    turn_in_place(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.words[3], 1);
    assert_eq!(probe.me().yaw.mode, YawUpdateMode(3));
    assert_eq!(
        (probe.me().yaw.bounded_limit, probe.me().yaw.bounded_rate),
        (200.0, 14.0)
    );
    probe.me().stick.distance = 0.0;
    probe.me().yaw.angle = 33.0;
    turn_in_place(&mut probe, SLOT);
    assert_eq!(probe.me().scratch.words[3], 0);
    assert_eq!(probe.me().yaw.ideal, 33.0, "the turn's yaw stays");
    assert_eq!(probe.me().yaw.mode, YawUpdateMode(1));
    probe.me().yaw.angle = 77.0;
    turn_in_place(&mut probe, SLOT);
    assert_eq!(
        probe.me().yaw.ideal,
        33.0,
        "no turn before: the ideal is left"
    );
}

#[test]
fn the_landing_enter_sets_the_modes_and_stops() {
    let mut probe = fresh();
    probe.me().physics.set_target_speed(9.0);
    landing_enter(&mut probe, SLOT);
    assert_eq!(probe.me().physics.target_speed(), 0.0);
    assert_eq!(probe.calls("set_modes").len(), 1);
    landing_exit(&mut probe, SLOT);
    assert_eq!(probe.calls("set_modes").len(), 1);
}

#[test]
fn the_landing_update_asks_the_decision_and_sets_its_state() {
    let mut probe = fresh();
    landing_update(&mut probe, SLOT);
    assert_eq!(probe.calls("set_state").len(), 1);
    zone(&mut probe, StickZone::Third);
    probe.log.clear();
    landing_update(&mut probe, SLOT);
    assert_eq!(probe.calls("set_state"), [state_asked(3)]);
}

#[test]
fn the_drone_wrappers_forward_one_service_each_and_the_exit_lifts_the_egg_block_first() {
    let mut probe = fresh();
    stand_drone_enter(&mut probe, SLOT);
    stand_drone_update(&mut probe, SLOT);
    stand_drone_exit(&mut probe, SLOT);
    stand_drone_interrupt(&mut probe, SLOT);
    assert_eq!(
        probe.log,
        [
            "drone_enter",
            "drone_update",
            "set_eggs_blocked(0,)",
            "drone_exit",
            "drone_interrupt"
        ]
    );
}

#[test]
fn each_stand_hook_hands_out_its_four_functions() {
    type P = AttackProbe;
    let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
    let carrying: StateHook<P> = <P as StateAnswers>::answer_interrupt_carrying;
    assert!(is(stand_hook::<P>(StateScript::Exit), stand_exit::<P>));
    assert!(is(stand_hook::<P>(StateScript::Enter), stand_enter::<P>));
    assert!(is(stand_hook::<P>(StateScript::Update), stand_update::<P>));
    assert!(is(stand_hook::<P>(StateScript::Interrupt), carrying));
    assert!(is(landing_hook::<P>(StateScript::Exit), landing_exit::<P>));
    assert!(is(
        landing_hook::<P>(StateScript::Enter),
        landing_enter::<P>
    ));
    assert!(is(
        landing_hook::<P>(StateScript::Update),
        landing_update::<P>
    ));
    assert!(is(landing_hook::<P>(StateScript::Interrupt), carrying));
    assert!(is(
        stand_drone_hook::<P>(StateScript::Exit),
        stand_drone_exit::<P>
    ));
    assert!(is(
        stand_drone_hook::<P>(StateScript::Enter),
        stand_drone_enter::<P>
    ));
    assert!(is(
        stand_drone_hook::<P>(StateScript::Update),
        stand_drone_update::<P>
    ));
    assert!(is(
        stand_drone_hook::<P>(StateScript::Interrupt),
        stand_drone_interrupt::<P>
    ));
}

#[test]
fn the_current_sequence_follows_word_1() {
    let mut scratch = StateScratch::default();
    scratch.words[1] = 0;
    assert_eq!(current_fidget_sequence(&scratch), FidgetSequence::Alone);
    scratch.words[1] = 1;
    assert_eq!(current_fidget_sequence(&scratch), FidgetSequence::Together);
}

#[test]
fn the_step_bits_have_the_originals_values_and_test_one_bit_each() {
    assert_eq!(FidgetStep::IDLE_LATE_EXPRESSION.0, 0x02);
    assert_eq!(FidgetStep::IDLE_SQUAWK.0, 0x04);
    assert_eq!(FidgetStep::IDLE.0, 0x08);
    assert_eq!(FidgetStep::LONG_FIDGET.0, 0x10);
    assert_eq!(FidgetStep::LONG_FIDGET_CHAINED.0, 0x20);
    assert_eq!(FidgetStep::SHORT_FIDGET.0, 0x40);
    for bit in [0x01, 0x80] {
        for named in [
            FidgetStep::IDLE_LATE_EXPRESSION,
            FidgetStep::IDLE_SQUAWK,
            FidgetStep::IDLE,
            FidgetStep::LONG_FIDGET,
            FidgetStep::LONG_FIDGET_CHAINED,
            FidgetStep::SHORT_FIDGET,
        ] {
            assert!(!FidgetStep(bit).has(named));
        }
    }
}
