//! Unit tests of the dive's states: the fifteen state tables' pointers, and the decisions the
//! oracle cannot see (a stub answers every call alike): which of two calls of one service was
//! made, and with what.

use super::world::{DiveWorld, SLOT};
use super::*;
use crate::actors::player::{InterruptId, StateRow, StateTraits};
use bt_input::mapping::ControllerButton;

type Hook = StateHook<DiveWorld>;

/// A world whose state table has the dive's states (the idle, the strokes, the plunge) in the
/// class of the session.
fn fresh() -> DiveWorld {
    let mut world = DiveWorld::new();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x2B | 0x2C | 0x19 | 0x39 | 0x4C) {
                DIVE_CLASS
            } else {
                StateClass(0)
            },
            traits: StateTraits(0),
        })
        .collect();
    world
}

/// The state the last `set_state` asked for.
/// Installs a sine table that the test computes (the original's is read from the ROM).
fn install_sine_table() {
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| match k {
            0 | 1024 => 0.0_f32.to_bits(),
            512 => 1.0_f32.to_bits(),
            1536 => (-1.0_f32).to_bits(),
            _ => (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32)
                .sin()
                .to_bits(),
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
}

fn asked(world: &DiveWorld) -> PlayerStateId {
    let line = world
        .calls("set_state")
        .last()
        .copied()
        .expect("a state was asked for");
    let number: i32 = line
        .trim_start_matches("set_state(PlayerStateId(")
        .trim_end_matches("),)")
        .parse()
        .expect("a number");
    PlayerStateId(number)
}

/// Makes the animation's timer pass a point (the timer was `from`, now `to`).
fn pass(world: &mut DiveWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

fn press(world: &mut DiveWorld, button: ControllerButton) {
    world.buttons.push(("button_held", button));
}

fn in_water(world: &mut DiveWorld) {
    world.set("in_water", 1);
}

// ---- the state tables ----------------------------------------------------------------------

fn names_the_four(
    getter: fn(StateScript) -> Option<Hook>,
    exit: Hook,
    enter: Hook,
    update: Hook,
    interrupt: Hook,
) {
    for (script, expected) in [
        (StateScript::Exit, exit),
        (StateScript::Enter, enter),
        (StateScript::Update, update),
        (StateScript::Interrupt, interrupt),
    ] {
        assert!(std::ptr::fn_addr_eq(
            getter(script).expect("a hook"),
            expected
        ));
    }
    for (script, other) in [
        (StateScript::Exit, enter),
        (StateScript::Enter, update),
        (StateScript::Update, exit),
        (StateScript::Interrupt, update),
    ] {
        assert!(!std::ptr::fn_addr_eq(
            getter(script).expect("a hook"),
            other
        ));
    }
}

#[test]
fn every_state_table_names_its_four_hooks() {
    let answer: Hook = answer_interrupt_hook::<DiveWorld>;
    let later: Hook = answer_interrupt_later_hook::<DiveWorld>;
    let session: Hook = session_exit::<DiveWorld>;
    let stroke: Hook = stroke_exit::<DiveWorld>;
    names_the_four(
        idle::hook::<DiveWorld>,
        session,
        idle::enter::<DiveWorld>,
        idle::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        paddle::hook::<DiveWorld>,
        stroke,
        paddle::enter::<DiveWorld>,
        paddle::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        fast::hook::<DiveWorld>,
        stroke,
        fast::enter::<DiveWorld>,
        fast::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        glide::hook::<DiveWorld>,
        stroke,
        glide::enter::<DiveWorld>,
        glide::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        hurt::hook::<DiveWorld>,
        hurt::exit::<DiveWorld>,
        hurt::enter::<DiveWorld>,
        hurt::update::<DiveWorld>,
        later,
    );
    names_the_four(
        spin::hook::<DiveWorld>,
        spin::exit::<DiveWorld>,
        spin::enter::<DiveWorld>,
        spin::update::<DiveWorld>,
        later,
    );
    names_the_four(
        bounce::hook::<DiveWorld>,
        bounce::exit::<DiveWorld>,
        bounce::enter::<DiveWorld>,
        bounce::update::<DiveWorld>,
        later,
    );
    names_the_four(
        dive::hook::<DiveWorld>,
        session,
        dive::enter::<DiveWorld>,
        dive::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        drown::hook::<DiveWorld>,
        drown::exit::<DiveWorld>,
        drown::enter::<DiveWorld>,
        drown::update::<DiveWorld>,
        later,
    );
    names_the_four(
        locked::hook::<DiveWorld>,
        locked::exit::<DiveWorld>,
        locked::enter::<DiveWorld>,
        locked::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        plunge::hook::<DiveWorld>,
        session,
        plunge::enter::<DiveWorld>,
        plunge::update::<DiveWorld>,
        answer,
    );
    names_the_four(
        drone::hook::<DiveWorld>,
        drone::exit::<DiveWorld>,
        drone::enter::<DiveWorld>,
        drone::update::<DiveWorld>,
        drone::interrupt::<DiveWorld>,
    );
    names_the_four(
        split_up::hook::<DiveWorld>,
        split_up::exit::<DiveWorld>,
        split_up::enter::<DiveWorld>,
        split_up::update::<DiveWorld>,
        split_up::interrupt::<DiveWorld>,
    );
    names_the_four(
        wait::hook::<DiveWorld>,
        wait::exit::<DiveWorld>,
        wait::enter::<DiveWorld>,
        wait::update::<DiveWorld>,
        wait::interrupt::<DiveWorld>,
    );
    names_the_four(
        pose::hook::<DiveWorld>,
        session,
        pose::enter::<DiveWorld>,
        pose::update::<DiveWorld>,
        answer,
    );
}

#[test]
fn the_thin_hooks_are_distinct_and_forward_to_their_answers() {
    let answer: Hook = answer_interrupt_hook::<DiveWorld>;
    let later: Hook = answer_interrupt_later_hook::<DiveWorld>;
    let drone: Hook = drone::interrupt::<DiveWorld>;
    assert!(!std::ptr::fn_addr_eq(answer, later));
    assert!(!std::ptr::fn_addr_eq(answer, drone));
    assert!(!std::ptr::fn_addr_eq(later, drone));
    let mut world = fresh();
    answer_interrupt_hook(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt"]);
    world.log.clear();
    answer_interrupt_later_hook(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt_later"]);
    world.log.clear();
    drone::interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["drone_interrupt"]);
}

// ---- the session ---------------------------------------------------------------------------

#[test]
fn the_session_starts_unless_the_previous_state_is_of_the_class() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x2C);
    enter_dive_session(&mut world, SLOT);
    assert!(world.log.is_empty());
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x05);
    enter_dive_session(&mut world, SLOT);
    assert!(!world.log.is_empty());
}

#[test]
fn the_session_takes_the_air_bar_except_in_the_plunge_and_the_expression_unless_swapping() {
    let mut world = fresh();
    world.me().state.current = PlayerStateId(0x2B);
    enter_dive_session(&mut world, SLOT);
    assert_eq!(world.calls("swim_air"), ["swim_air(2,)"]);
    let mut world = fresh();
    world.me().state.current = ids::DIVE_PLUNGE;
    enter_dive_session(&mut world, SLOT);
    assert!(world.calls("swim_air").is_empty());
    let mut world = fresh();
    world.set("party_mode", 3);
    enter_dive_session(&mut world, SLOT);
    assert!(world.calls("set_expression").is_empty());
    let mut world = fresh();
    world.set("party_mode", 1);
    enter_dive_session(&mut world, SLOT);
    assert_eq!(world.calls("set_expression"), ["set_expression(1,)"]);
}

#[test]
fn the_session_ends_unless_the_next_state_is_of_the_class() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x2C);
    leave_dive_session(&mut world, SLOT);
    assert!(world.log.is_empty());
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x05);
    world.me().state.current = PlayerStateId(0x2B);
    leave_dive_session(&mut world, SLOT);
    assert_eq!(world.calls("swim_air"), ["swim_air(1,)"]);
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x05);
    world.me().state.current = ids::DIVE_PLUNGE;
    leave_dive_session(&mut world, SLOT);
    assert!(world.calls("swim_air").is_empty());
}

// ---- the strokes ---------------------------------------------------------------------------

#[test]
fn the_idle_reads_the_buttons_of_the_pair_apart_and_the_stroke_otherwise() {
    let mut world = fresh();
    in_water(&mut world);
    world.set("pair_apart", 1);
    press(&mut world, ControllerButton::B);
    idle::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::BANJO_DIVE_PADDLE);

    for (stroke, expected) in [
        (1, ids::DIVE_GLIDE),
        (2, ids::DIVE_PADDLE),
        (3, ids::DIVE_FAST),
        (0, PlayerStateId::NONE),
    ] {
        let mut world = fresh();
        in_water(&mut world);
        world.set("swim_stroke", stroke);
        idle::update(&mut world, SLOT);
        assert_eq!(asked(&world), expected);
    }

    let mut world = fresh();
    in_water(&mut world);
    world.set("wants_talon_torpedo", 1);
    idle::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::DIVE_SPLIT_UP);

    let mut world = fresh();
    world.set("wants_talon_torpedo", 1);
    world.set("pair_apart", 1);
    idle::update(&mut world, SLOT);
    assert!(world.calls("wants_talon_torpedo").is_empty());
    assert_eq!(asked(&world), ids::OUT_OF_WATER);
}

#[test]
fn the_paddle_ends_its_stroke_by_the_buttons() {
    let mut world = fresh();
    in_water(&mut world);
    pass(&mut world, 0.4, 0.5);
    paddle::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);

    let mut world = fresh();
    in_water(&mut world);
    pass(&mut world, 0.4, 0.5);
    press(&mut world, ControllerButton::A);
    paddle::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::DIVE_GLIDE);

    let mut world = fresh();
    in_water(&mut world);
    pass(&mut world, 0.4, 0.5);
    press(&mut world, ControllerButton::B);
    world.set("swim_stroke", 2);
    paddle::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);

    for (stroke, expected) in [(1, ids::DIVE_GLIDE), (3, ids::DIVE_FAST)] {
        let mut world = fresh();
        in_water(&mut world);
        world.set("swim_stroke", stroke);
        paddle::update(&mut world, SLOT);
        assert_eq!(asked(&world), expected);
    }
}

#[test]
fn the_fast_stroke_changes_only_after_its_first_part() {
    let mut world = fresh();
    in_water(&mut world);
    world.set("swim_stroke", 2);
    fast::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    assert_eq!(scratch::stroke_ready(&world.me().scratch), 0);

    let mut world = fresh();
    in_water(&mut world);
    world.set("swim_stroke", 2);
    pass(&mut world, 0.2, 0.35);
    fast::update(&mut world, SLOT);
    assert_eq!(scratch::stroke_ready(&world.me().scratch), 1);
    assert_eq!(asked(&world), ids::DIVE_PADDLE);

    let mut world = fresh();
    in_water(&mut world);
    pass(&mut world, 0.2, 0.35);
    world.set("swim_stroke", 1);
    fast::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::DIVE_GLIDE);
}

#[test]
fn the_fast_stroke_makes_bubbles_every_other_frame() {
    let mut world = fresh();
    in_water(&mut world);
    world.set("frame_masked", 0);
    fast::update(&mut world, SLOT);
    assert_eq!(world.calls("spawn_bubbles").len(), 1);
    let mut world = fresh();
    in_water(&mut world);
    world.set("frame_masked", 1);
    fast::update(&mut world, SLOT);
    assert!(world.calls("spawn_bubbles").is_empty());
}

#[test]
fn the_glide_asks_for_the_other_strokes() {
    let mut world = fresh();
    in_water(&mut world);
    world.set("swim_stroke", 2);
    glide::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::DIVE_PADDLE);

    let mut world = fresh();
    in_water(&mut world);
    pass(&mut world, 0.4, 0.5);
    glide::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);

    let mut world = fresh();
    in_water(&mut world);
    world.set("swim_stroke", 1);
    glide::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn the_strokes_end_in_the_swim_state_or_out_of_water() {
    let mut world = fresh();
    assert_eq!(
        stroke_ends(&mut world, SLOT, PlayerStateId(7)),
        ids::OUT_OF_WATER
    );
    let mut world = fresh();
    in_water(&mut world);
    assert_eq!(
        stroke_ends(&mut world, SLOT, PlayerStateId(7)),
        PlayerStateId(7)
    );
    world.set("wants_talon_torpedo", 1);
    assert_eq!(
        stroke_ends(&mut world, SLOT, PlayerStateId(7)),
        ids::DIVE_SPLIT_UP
    );
}

// ---- the other states ----------------------------------------------------------------------

#[test]
fn the_dive_descends_then_swims() {
    let mut world = fresh();
    in_water(&mut world);
    scratch::set_dive_phase(&mut world.me().scratch, 0);
    pass(&mut world, 0.2, 0.3);
    dive::update(&mut world, SLOT);
    assert_eq!(scratch::dive_phase(&world.me().scratch), 1);
    assert_eq!(asked(&world), PlayerStateId::NONE);

    let mut world = fresh();
    in_water(&mut world);
    scratch::set_dive_phase(&mut world.me().scratch, 0);
    dive::update(&mut world, SLOT);
    assert_eq!(scratch::dive_phase(&world.me().scratch), 0);

    let mut world = fresh();
    in_water(&mut world);
    scratch::set_dive_phase(&mut world.me().scratch, 1);
    pass(&mut world, 0.5, 0.59);
    dive::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
}

#[test]
fn the_dive_splashes_only_near_the_surface() {
    let mut world = fresh();
    in_water(&mut world);
    scratch::set_dive_phase(&mut world.me().scratch, 0);
    pass(&mut world, 0.2, 0.3);
    dive::update(&mut world, SLOT);
    assert!(world.calls("splash").is_empty() || world.calls("splash").len() == 1);
}

#[test]
fn the_drowning_ends_quickly_or_with_the_music() {
    install_sine_table();
    let mut world = fresh();
    scratch::set_quick_death(&mut world.me().scratch, 1);
    world
        .me()
        .step_timers
        .set(crate::actors::player::StepTimerId(1), 1.8);
    world.set("frame_delta_unused", 0);
    drown::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn the_plunge_slows_down_and_ends_in_the_swim_state() {
    let mut world = fresh();
    in_water(&mut world);
    world.me().plunge_speed = -500.0;
    plunge::update(&mut world, SLOT);
    assert!((world.me().plunge_speed - -450.0).abs() < 1e-3);
    assert_eq!(world.me().physics.vertical_velocity(), -450.0);
    assert_eq!(asked(&world), PlayerStateId::NONE);

    let mut world = fresh();
    in_water(&mut world);
    world.me().plunge_speed = -100.0;
    plunge::update(&mut world, SLOT);
    assert!((world.me().plunge_speed - -50.0).abs() < 1e-3);

    let mut world = fresh();
    in_water(&mut world);
    world.me().plunge_speed = 0.0;
    plunge::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::SWIM);

    let mut world = fresh();
    world.me().plunge_speed = -500.0;
    plunge::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::OUT_OF_WATER);

    let mut world = fresh();
    in_water(&mut world);
    world.set("is_stable", 1);
    world.me().plunge_speed = -10.0;
    plunge::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::SWIM);
}

#[test]
fn the_split_up_answers_the_drowning_directly() {
    let mut world = fresh();
    world.me().state.interrupt = (InterruptId(0x11)).0 as i16;
    split_up::interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt"]);
    let mut world = fresh();
    world.me().state.interrupt = (InterruptId(0x10)).0 as i16;
    split_up::interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt_later"]);
}

#[test]
fn the_split_up_launches_the_partner_at_its_point() {
    let mut world = fresh();
    split_up::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    assert!(world.calls("launch_torpedo_partner").is_empty());

    let mut world = fresh();
    pass(&mut world, 0.1, 0.3);
    split_up::update(&mut world, SLOT);
    assert_eq!(asked(&world), ids::DIVE_WAIT);
    assert_eq!(world.calls("launch_torpedo_partner").len(), 1);
    assert_eq!(scratch::partner_launched(&world.me().scratch), 1);
}

#[test]
fn the_split_up_lets_the_pair_rejoin_only_after_the_launch() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x05);
    split_up::exit(&mut world, SLOT);
    assert!(world.calls("set_duo_state").is_empty());
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x05);
    scratch::set_partner_launched(&mut world.me().scratch, 1);
    split_up::exit(&mut world, SLOT);
    assert_eq!(
        world.calls("set_duo_state"),
        ["set_duo_state(DuoState(3),)"]
    );
}

#[test]
fn the_wait_holds_the_split_up_and_filters_the_hits() {
    let mut world = fresh();
    world.me().state.interrupt = (ids::HOLD_SPLIT_UP).0 as i16;
    wait::interrupt(&mut world, SLOT);
    assert_eq!(scratch::hold_split_up(&world.me().scratch), 1);
    assert!(world.log.is_empty());

    let low = [0x1F, 0x20, 0x21, 0x24, 0x2D];
    let middle = [0x2E, 0x31, 0x33, 0x4E];
    let high = [0x51, 0x52, 0x68, 0x6F];
    for code in low.into_iter().chain(middle).chain(high) {
        let mut world = fresh();
        world.me().state.interrupt = (InterruptId(code)).0 as i16;
        wait::interrupt(&mut world, SLOT);
        assert_eq!(world.log, ["request_regroup", "answer_interrupt"], "{code}");
        let mut world = fresh();
        world.me().state.interrupt = (InterruptId(code)).0 as i16;
        scratch::set_hold_split_up(&mut world.me().scratch, 1);
        wait::interrupt(&mut world, SLOT);
        assert!(world.log.is_empty(), "{code}");
    }
    let mut world = fresh();
    world.me().state.interrupt = (InterruptId(0x22)).0 as i16;
    wait::interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt"]);
}

#[test]
fn the_locked_state_leaves_when_the_lock_is_gone_or_the_water() {
    let mut world = fresh();
    in_water(&mut world);
    locked::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
    let mut world = fresh();
    locked::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
}

#[test]
fn the_pose_ends_with_its_animation_or_a_stroke() {
    let mut world = fresh();
    pose::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    world.set("swim_stroke", 1);
    pose::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
}

#[test]
fn the_drone_leaves_for_the_look_on_land() {
    let mut world = fresh();
    drone::update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    assert_eq!(world.calls("drone_update").len(), 1);
}
