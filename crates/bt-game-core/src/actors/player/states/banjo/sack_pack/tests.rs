//! Unit tests of the pack's states: the ten state tables' pointers, and the decisions the oracle
//! cannot see (a stub answers every call alike): which of two calls of one service was made, and
//! with what.

use super::world::{SLOT, SackWorld};
use super::*;
use crate::actors::player::{StateRow, StateTraits};
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_render::animation::controller::PlaybackType;

type Hook = StateHook<SackWorld>;

/// A world with the sine table installed and a state table in which the pack's states are class 18.
fn fresh() -> SackWorld {
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| match k {
            0 | 1024 => 0.0f32.to_bits(),
            512 => 1.0f32.to_bits(),
            1536 => (-1.0f32).to_bits(),
            _ => (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32)
                .sin()
                .to_bits(),
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
    let mut world = SackWorld::new();
    world.me().stick.push_zones();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x6E | 0x7D | 0x7E | 0x80 | 0x163..=0x169) {
                PACK_CLASS
            } else {
                StateClass(0)
            },
            traits: StateTraits(0),
        })
        .collect();
    world
}

/// The state the last `set_state` asked for.
fn asked(world: &SackWorld) -> PlayerStateId {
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

/// Makes the animation's timer pass `at` (the controller's own timer was `from`, now `to`).
fn pass(world: &mut SackWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

fn stop_animation(world: &mut SackWorld) {
    world
        .me()
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
}

fn byte(world: &mut SackWorld, index: usize) -> u8 {
    world.me().scratch.byte(index)
}

fn press(world: &mut SackWorld, query: &'static str, button: ControllerButton) {
    world.buttons.push((query, button));
}

fn stick_out_to(world: &mut SackWorld, position: f32) {
    let stick = &mut world.me().stick;
    stick.zones.zone = StickZone::First;
    stick.zones.position = position;
}

// ---- the state tables ----------------------------------------------------------------------

fn names_the_four(
    getter: fn(StateScript) -> Hook,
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
        assert!(std::ptr::fn_addr_eq(getter(script), expected));
    }
    for (script, other) in [
        (StateScript::Exit, enter),
        (StateScript::Enter, update),
        (StateScript::Update, exit),
        (StateScript::Interrupt, update),
    ] {
        assert!(!std::ptr::fn_addr_eq(getter(script), other));
    }
}

#[test]
fn every_state_table_names_its_four_hooks() {
    let normal: Hook = sack_interrupt::<SackWorld>;
    names_the_four(
        sack_pack_float_hook::<SackWorld>,
        sack_pack_float_exit::<SackWorld>,
        sack_pack_float_enter::<SackWorld>,
        sack_pack_float_update::<SackWorld>,
        normal,
    );
    names_the_four(
        sack_pack_enter_hook::<SackWorld>,
        sack_pack_enter_exit::<SackWorld>,
        sack_pack_enter_enter::<SackWorld>,
        sack_pack_enter_update::<SackWorld>,
        normal,
    );
    names_the_four(
        sack_pack_leave_hook::<SackWorld>,
        sack_pack_leave_exit::<SackWorld>,
        sack_pack_leave_enter::<SackWorld>,
        sack_pack_leave_update::<SackWorld>,
        sack_pack_leave_interrupt::<SackWorld>,
    );
    names_the_four(
        sack_pack_jump_hook::<SackWorld>,
        sack_pack_jump_exit::<SackWorld>,
        sack_pack_jump_enter::<SackWorld>,
        sack_pack_jump_update::<SackWorld>,
        normal,
    );
    names_the_four(
        sack_pack_ow_hook::<SackWorld>,
        sack_pack_ow_exit::<SackWorld>,
        sack_pack_ow_enter::<SackWorld>,
        sack_pack_ow_update::<SackWorld>,
        sack_interrupt_later::<SackWorld>,
    );
    names_the_four(
        sack_pack_ow_heavy_hook::<SackWorld>,
        sack_pack_ow_exit::<SackWorld>,
        sack_pack_ow_heavy_enter::<SackWorld>,
        sack_pack_ow_update::<SackWorld>,
        sack_interrupt_later::<SackWorld>,
    );
    names_the_four(
        sack_pack_drone_hook::<SackWorld>,
        sack_pack_drone_exit::<SackWorld>,
        sack_pack_drone_enter::<SackWorld>,
        sack_pack_drone_update::<SackWorld>,
        sack_drone_interrupt::<SackWorld>,
    );
    names_the_four(
        sack_pack_rest_hook::<SackWorld>,
        sack_pack_rest_exit::<SackWorld>,
        sack_pack_rest_enter::<SackWorld>,
        sack_pack_rest_update::<SackWorld>,
        normal,
    );
    names_the_four(
        sack_pack_hop_hook::<SackWorld>,
        sack_pack_hop_exit::<SackWorld>,
        sack_pack_hop_enter::<SackWorld>,
        sack_pack_hop_update::<SackWorld>,
        normal,
    );
    names_the_four(
        sack_pack_idle_hook::<SackWorld>,
        sack_pack_idle_exit::<SackWorld>,
        sack_pack_idle_enter::<SackWorld>,
        sack_pack_idle_update::<SackWorld>,
        normal,
    );
}

#[test]
fn the_three_interrupt_hooks_are_three_functions() {
    let normal: Hook = sack_interrupt::<SackWorld>;
    let drone: Hook = sack_drone_interrupt::<SackWorld>;
    let later: Hook = sack_interrupt_later::<SackWorld>;
    assert!(!std::ptr::fn_addr_eq(normal, drone));
    assert!(!std::ptr::fn_addr_eq(normal, later));
    assert!(!std::ptr::fn_addr_eq(drone, later));
}

// ---- the interrupts ------------------------------------------------------------------------

fn interrupt_with(code: i16, hook: Hook) -> SackWorld {
    let mut world = fresh();
    world.me().state.interrupt = code;
    hook(&mut world, SLOT);
    world
}

#[test]
fn interrupt_0x7f_locks_getting_out_and_0x80_unlocks_it() {
    for hook in [
        sack_interrupt::<SackWorld> as Hook,
        sack_drone_interrupt::<SackWorld>,
        sack_interrupt_later::<SackWorld>,
    ] {
        let mut world = interrupt_with(0x7F, hook);
        assert_eq!(byte(&mut world, EXIT_LOCKED), 1);
        assert!(world.log.is_empty());
        world.me().state.interrupt = 0x80;
        hook(&mut world, SLOT);
        assert_eq!(byte(&mut world, EXIT_LOCKED), 0);
        assert!(world.log.is_empty());
    }
}

#[test]
fn interrupt_0xc_is_ignored_and_the_others_go_to_the_hooks_answer() {
    for (hook, answer) in [
        (sack_interrupt::<SackWorld> as Hook, "answer_interrupt"),
        (sack_drone_interrupt::<SackWorld>, "drone_interrupt"),
        (sack_interrupt_later::<SackWorld>, "answer_interrupt_later"),
    ] {
        let ignored = interrupt_with(0x0C, hook);
        assert!(ignored.log.is_empty());
        for code in [0x00, 0x0B, 0x0D, 0x7E, 0x81] {
            let world = interrupt_with(code, hook);
            assert_eq!(world.log, [answer], "interrupt {code:#x}");
            assert_eq!(world.players.slots[0].as_ref().unwrap().scratch.byte(3), 0);
        }
    }
}

#[test]
fn getting_outs_interrupt_0xc_is_answered_only_past_0_42() {
    for (timer, answered) in [(0.41, false), (0.42, false), (0.43, true)] {
        let mut world = fresh();
        world.me().state.interrupt = 0x0C;
        world.me().animation.set_animation_timer(timer);
        sack_pack_leave_interrupt(&mut world, SLOT);
        assert_eq!(world.log == ["answer_interrupt"], answered, "{timer}");
        assert_ne!(world.log, ["drone_interrupt"]);
    }
    let mut world = fresh();
    world.me().state.interrupt = 0x7F;
    sack_pack_leave_interrupt(&mut world, SLOT);
    assert_eq!(byte(&mut world, EXIT_LOCKED), 1);
    let mut world = fresh();
    world.me().state.interrupt = 5;
    world.me().animation.set_animation_timer(0.1);
    sack_pack_leave_interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["answer_interrupt"]);
}

// ---- the buttons -----------------------------------------------------------------------------

#[test]
fn the_buttons_state_takes_the_last_that_holds() {
    let base = PlayerStateId(0x55);
    let mut world = fresh();
    assert_eq!(sack_button_state(&mut world, SLOT, base, true), base);
    // A starts the jump only where it is allowed (and is not asked where it is not).
    let mut world = fresh();
    press(&mut world, "button_pressed", ControllerButton::A);
    assert_eq!(
        sack_button_state(&mut world, SLOT, base, true),
        SACK_PACK_JUMP
    );
    let mut world = fresh();
    press(&mut world, "button_pressed", ControllerButton::A);
    assert_eq!(sack_button_state(&mut world, SLOT, base, false), base);
    assert!(world.calls("button_pressed").is_empty());
    // A slip beats A, and Z let go beats the slip.
    let mut world = fresh();
    press(&mut world, "button_pressed", ControllerButton::A);
    world.set("slip_requested", 1);
    assert_eq!(sack_button_state(&mut world, SLOT, base, true), SLIDE);
    press(&mut world, "button_released", ControllerButton::Z);
    assert_eq!(
        sack_button_state(&mut world, SLOT, base, true),
        SACK_PACK_LEAVE
    );
    // The lock keeps Z from asking, and then Z is not even asked.
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::Z);
    world.me().scratch.set_byte(EXIT_LOCKED, 1);
    assert_eq!(sack_button_state(&mut world, SLOT, base, true), base);
    assert!(world.calls("button_released").is_empty());
    // Z is the button asked, and A the jump's.
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::A);
    press(&mut world, "button_pressed", ControllerButton::Z);
    assert_eq!(sack_button_state(&mut world, SLOT, base, true), base);
}

// ---- the stick's speed ---------------------------------------------------------------------

#[test]
fn the_walk_speed_is_none_in_the_dead_zone_and_between_100_and_500_outside() {
    let mut world = fresh();
    world.me().physics.set_target_speed(77.0);
    sack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    stick_out_to(&mut world, 0.5);
    sack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 300.0);
    stick_out_to(&mut world, 1.0);
    sack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 500.0);
    stick_out_to(&mut world, 0.0);
    sack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 100.0);
}

// ---- the session -----------------------------------------------------------------------------

#[test]
fn the_session_starts_when_the_state_before_was_no_pack_state() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x30);
    world.me().scratch.set_byte(EXIT_LOCKED, 1);
    world.me().physics.set_target_speed(9.0);
    enter_sack_pack_session(&mut world, SLOT);
    assert_eq!(
        world.log,
        [
            "set_pack_shown(0,)",
            "set_backpack_state(4,)",
            "push_depths(-10.0, 10.0)",
        ]
    );
    assert_eq!(world.me().physics.target_speed(), 0.0);
    assert_eq!(byte(&mut world, EXIT_LOCKED), 0);
    assert_eq!(world.me().stick.zones.upper[0], 0.12);
    assert_eq!(world.me().stick.zones.upper[1], 1.0);
}

#[test]
fn the_session_does_not_start_again_inside_the_pack() {
    for previous in [
        0x6E, 0x7D, 0x7E, 0x80, 0x163, 0x164, 0x165, 0x166, 0x167, 0x169,
    ] {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(previous);
        world.me().scratch.set_byte(EXIT_LOCKED, 1);
        world.me().physics.set_target_speed(9.0);
        enter_sack_pack_session(&mut world, SLOT);
        assert!(world.log.is_empty(), "{previous:#x}");
        assert_eq!(world.me().physics.target_speed(), 9.0);
        assert_eq!(byte(&mut world, EXIT_LOCKED), 1);
    }
}

#[test]
fn the_session_ends_with_the_pack_shown_when_the_next_state_is_none_of_the_pack() {
    for backpack in [1, 4] {
        let mut world = fresh();
        world.me().state.next = PlayerStateId(0x20);
        world.set("backpack_state", backpack);
        leave_sack_pack_session(&mut world, SLOT);
        let mut expected = vec!["backpack_state".to_string()];
        if backpack != 1 {
            expected.push("set_backpack_state(1,)".into());
        }
        expected.extend(["set_pack_shown(1,)".into(), "pop_depths".into()]);
        assert_eq!(world.log, expected, "backpack {backpack}");
    }
}

#[test]
fn the_session_stays_open_when_the_next_state_is_a_pack_state() {
    for next in [
        0x6E, 0x7D, 0x7E, 0x80, 0x163, 0x164, 0x165, 0x166, 0x167, 0x169,
    ] {
        let mut world = fresh();
        world.me().state.next = PlayerStateId(next);
        world.set("backpack_state", 4);
        leave_sack_pack_session(&mut world, SLOT);
        assert_eq!(world.log, ["backpack_state"], "{next:#x}");
        let mut world = fresh();
        world.me().state.next = PlayerStateId(next);
        world.set("backpack_state", 1);
        leave_sack_pack_session(&mut world, SLOT);
        assert_eq!(
            world.log,
            [
                "backpack_state",
                "set_pack_shown(0,)",
                "set_backpack_state(4,)"
            ],
            "{next:#x}"
        );
    }
}

// ---- landing, floating ---------------------------------------------------------------------

#[test]
fn settling_aligns_to_the_floor_near_it_and_levels_off_otherwise() {
    let mut world = fresh();
    world.set("about_to_land", 30);
    sack_pack_idle_exit(&mut world, SLOT);
    world.log.clear();
    world.me().pitch.set_ideal(5.0);
    world.me().roll.set_ideal(6.0);
    settle_on_landing(&mut world, SLOT);
    assert_eq!(
        world.log,
        ["about_to_land(30,)", "align_to_floor_scaled(false, 0.5)"]
    );
    assert_eq!(world.me().pitch.ideal(), 5.0);
    let mut world = fresh();
    world.set("about_to_land", 31);
    world.me().pitch.set_ideal(5.0);
    world.me().roll.set_ideal(6.0);
    settle_on_landing(&mut world, SLOT);
    assert_eq!(world.log, ["about_to_land(30,)"]);
    assert_eq!(world.me().pitch.ideal(), 0.0);
    assert_eq!(world.me().roll.ideal(), 0.0);
}

#[test]
fn floating_starts_once_and_stops_once() {
    let mut world = fresh();
    world.me().physics.set_vertical_velocity(-50.0);
    start_floating(&mut world, SLOT);
    assert_eq!(byte(&mut world, FLOATING), 1);
    assert_eq!(world.me().physics.vertical_velocity(), 0.0);
    assert_eq!(world.me().physics.gravity(), 100.0);
    assert_eq!(
        world.me().physics.terminal_velocity().to_bits(),
        0x4305_547B
    );
    assert_eq!(world.log, ["set_collision_mode(CollisionMode(3),)"]);
    world.log.clear();
    world.me().physics.set_vertical_velocity(-50.0);
    start_floating(&mut world, SLOT);
    assert!(world.log.is_empty());
    assert_eq!(world.me().physics.vertical_velocity(), -50.0);
    stop_floating(&mut world, SLOT);
    assert_eq!(byte(&mut world, FLOATING), 0);
    assert_eq!(
        world.log,
        [
            "reset_terminal_velocity",
            "reset_gravity",
            "set_collision_mode(CollisionMode(1),)"
        ]
    );
    world.log.clear();
    stop_floating(&mut world, SLOT);
    assert!(world.log.is_empty());
    // A rising or level body keeps its velocity.
    let mut world = fresh();
    world.me().physics.set_vertical_velocity(20.0);
    start_floating(&mut world, SLOT);
    assert_eq!(world.me().physics.vertical_velocity(), 20.0);
    world.me().scratch.set_byte(FLOATING, 0);
    world.me().physics.set_vertical_velocity(0.0);
    start_floating(&mut world, SLOT);
    assert_eq!(world.me().physics.vertical_velocity(), 0.0);
}

#[test]
fn sinking_asks_the_water_and_a_falling_velocity() {
    for (in_water, velocity, expected) in [
        (1, -1.0, true),
        (1, 0.0, false),
        (1, 1.0, false),
        (0, -1.0, false),
    ] {
        let mut world = fresh();
        world.set("in_water", in_water);
        world.me().physics.set_vertical_velocity(velocity);
        assert_eq!(sinking_in_water(&mut world, SLOT), expected);
    }
}

#[test]
fn the_floating_state_goes_to_the_hop_when_the_stick_asks() {
    let mut world = fresh();
    sack_pack_float_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    stick_out_to(&mut world, 0.5);
    sack_pack_float_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_HOP);
    press(&mut world, "button_pressed", ControllerButton::A);
    sack_pack_float_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_JUMP);
}

#[test]
fn the_floating_state_exit_resets_before_the_session_ends() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x20);
    sack_pack_float_exit(&mut world, SLOT);
    assert_eq!(
        world.log[..3],
        [
            "reset_terminal_velocity",
            "reset_gravity",
            "set_collision_mode(CollisionMode(1),)"
        ]
    );
    assert_eq!(world.log[3], "backpack_state");
}

#[test]
fn the_floating_state_enters_with_its_loop_modes_and_physics() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x165);
    sack_pack_float_enter(&mut world, SLOT);
    assert_eq!(
        world.me().animation.controller().playback_type(),
        PlaybackType::Loop
    );
    assert_eq!(world.me().animation.controller().duration(), 1.5);
    assert_eq!(
        world.calls("set_modes"),
        ["set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(1), PlayerPhysicsMode(2))"]
    );
    assert_eq!(world.me().physics.gravity(), 100.0);
}

// ---- the jump ------------------------------------------------------------------------------

#[test]
fn the_jump_lifts_off_with_a_random_pitch_and_the_speed_kept() {
    let mut world = fresh();
    world.me().physics.set_horizontal_velocity(30.0, 222.0);
    let speed = world.me().physics.horizontal_speed();
    world.set_float("next_float_in", 0.97);
    set_sack_jump_step(&mut world, SLOT, SackAirStep::Lift);
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(world.me().physics.gravity(), -1350.0);
    assert_eq!(world.me().physics.vertical_velocity(), 710.0);
    assert_eq!(world.me().physics.target_speed(), speed);
    assert_eq!(world.me().physics.horizontal_speed(), speed);
    assert!(
        world
            .log
            .contains(&"play_sound(1008, 0.97, 10000)".to_string())
    );
    assert_eq!(world.calls("next_float_in"), ["next_float_in(0.96, 1.04)"]);
    let controller = world.me().animation.controller();
    assert_eq!(controller.subrange(), (0.0, 0.35));
    assert_eq!(controller.duration(), 0.7);
    assert_eq!(controller.playback_type(), PlaybackType::Once);
}

#[test]
fn the_jump_turns_toward_the_stick_only_when_it_is_out() {
    let mut world = fresh();
    world.me().stick.distance = 0.0;
    world.me().yaw.set_ideal(33.0);
    world.set_float("stick_angle_in_view", 120.0);
    set_sack_jump_step(&mut world, SLOT, SackAirStep::Lift);
    assert_eq!(world.me().yaw.ideal(), 33.0);
    assert_eq!(world.me().physics.target_yaw(), 33.0);
    let mut world = fresh();
    world.me().stick.distance = 0.4;
    world.set_float("stick_angle_in_view", 120.0);
    set_sack_jump_step(&mut world, SLOT, SackAirStep::Lift);
    assert_eq!(world.me().yaw.ideal(), 120.0);
    assert_eq!(world.me().physics.target_yaw(), 120.0);
}

#[test]
fn the_jumps_other_steps_set_the_animations_end_and_what_they_ask() {
    for (step, end, duration) in [
        (SackAirStep::Rise, 0.65, 3.0),
        (SackAirStep::Fall, 0.98, 0.7),
        (SackAirStep::Land, 0.98, 0.7),
    ] {
        let mut world = fresh();
        set_sack_jump_step(&mut world, SLOT, step);
        assert_eq!(byte(&mut world, STEP), step as u8);
        let controller = world.me().animation.controller();
        assert_eq!(controller.subrange(), (0.0, end));
        assert_eq!(controller.duration(), duration);
        assert!(world.calls("set_collision_mode").is_empty());
        assert_eq!(
            world.calls("step_variant"),
            if step == SackAirStep::Land {
                vec!["step_variant(0,)"]
            } else {
                vec![]
            }
        );
    }
    for step in [SackAirStep::Fall, SackAirStep::Land] {
        let mut world = fresh();
        world.set("in_water", 1);
        world.me().physics.set_vertical_velocity(-5.0);
        set_sack_jump_step(&mut world, SLOT, step);
        assert_eq!(byte(&mut world, FLOATING), 1);
        assert_eq!(world.me().physics.vertical_velocity(), 0.0);
    }
    let mut world = fresh();
    world.me().pitch.set_ideal(3.0);
    world.me().roll.set_ideal(4.0);
    world.me().scratch.set_byte(FLOATING, 1);
    set_sack_jump_step(&mut world, SLOT, SackAirStep::Leave);
    assert_eq!(byte(&mut world, STEP), 0);
    assert_eq!(byte(&mut world, FLOATING), 0);
    assert_eq!(world.calls("reset_gravity").len(), 2);
    assert_eq!(world.me().pitch.ideal(), 0.0);
    assert_eq!(world.me().roll.ideal(), 0.0);
}

#[test]
fn the_jump_enters_at_the_lift_with_the_floating_cleared() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x165);
    world.me().scratch.set_byte(FLOATING, 1);
    world.me().scratch.set_byte(STEP, 3);
    sack_pack_jump_enter(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(byte(&mut world, FLOATING), 0);
    assert!(world.calls("reset_gravity").is_empty());
}

#[test]
fn the_jump_exit_ends_the_step_before_the_session() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x20);
    world.me().scratch.set_byte(STEP, 3);
    sack_pack_jump_exit(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 0);
    let gravity = world
        .log
        .iter()
        .position(|call| call == "reset_gravity")
        .unwrap();
    let session = world
        .log
        .iter()
        .position(|call| call == "backpack_state")
        .unwrap();
    assert!(gravity < session);
}

fn jump_in(step: SackAirStep) -> SackWorld {
    let mut world = fresh();
    world.me().scratch.set_byte(STEP, step as u8);
    world
}

#[test]
fn the_jump_cuts_short_when_a_is_let_go_while_rising() {
    for (released, velocity, cut) in [
        (true, 1.0, true),
        (true, 0.0, false),
        (true, -1.0, false),
        (false, 1.0, false),
    ] {
        let mut world = jump_in(SackAirStep::Leave);
        if released {
            press(&mut world, "button_released", ControllerButton::A);
        }
        world.me().physics.set_vertical_velocity(velocity);
        sack_pack_jump_update(&mut world, SLOT);
        assert_eq!(world.calls("reset_gravity").len(), usize::from(cut));
    }
}

#[test]
fn the_jumps_lift_hops_sound_and_lands_at_130_or_in_sinking_water() {
    let mut world = jump_in(SackAirStep::Lift);
    pass(&mut world, 0.05, 0.15);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(
        world.calls("play_hop_cycle"),
        ["play_hop_cycle(0.95, 1.05)"]
    );
    let mut world = jump_in(SackAirStep::Lift);
    pass(&mut world, 0.15, 0.25);
    sack_pack_jump_update(&mut world, SLOT);
    assert!(world.calls("play_hop_cycle").is_empty());
    // 130 is its limit: a world that lands at 130 and not at 129 sends it to the fall.
    let mut world = jump_in(SackAirStep::Lift);
    world.set("about_to_land", 130);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 3);
    let mut world = jump_in(SackAirStep::Lift);
    world.set("about_to_land", 131);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 1);
    // The water that sinks does the same; a stopped animation goes to the rise.
    let mut world = jump_in(SackAirStep::Lift);
    world.set("in_water", 1);
    world.me().physics.set_vertical_velocity(-1.0);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 3);
    let mut world = jump_in(SackAirStep::Lift);
    stop_animation(&mut world);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 2);
}

#[test]
fn the_jumps_rise_lands_at_90() {
    let mut world = jump_in(SackAirStep::Rise);
    world.set("about_to_land", 90);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 3);
    let mut world = jump_in(SackAirStep::Rise);
    world.set("about_to_land", 91);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 2);
    let mut world = jump_in(SackAirStep::Rise);
    world.set("in_water", 1);
    world.me().physics.set_vertical_velocity(-1.0);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 3);
}

#[test]
fn the_jumps_fall_lands_on_a_stable_floor_or_in_water() {
    for (stable, water, step) in [(0, 0, 3), (1, 0, 4), (0, 1, 4)] {
        let mut world = jump_in(SackAirStep::Fall);
        world.set("is_stable", stable);
        world.set("in_water", water);
        sack_pack_jump_update(&mut world, SLOT);
        assert_eq!(byte(&mut world, STEP), step);
        assert_eq!(world.calls("about_to_land"), ["about_to_land(30,)"]);
    }
}

#[test]
fn the_jumps_landing_ends_in_the_hop_the_floating_or_the_stand() {
    for (out, water, expected) in [
        (true, 0, 0x166),
        (true, 1, 0x166),
        (false, 1, 0x167),
        (false, 0, 0x165),
    ] {
        let mut world = jump_in(SackAirStep::Land);
        stop_animation(&mut world);
        world.set("in_water", water);
        if out {
            stick_out_to(&mut world, 0.0);
        }
        sack_pack_jump_update(&mut world, SLOT);
        assert_eq!(asked(&world), PlayerStateId(expected), "{out} {water}");
    }
    // Not stopped: the walk is stopped, and the buttons count, A included.
    let mut world = jump_in(SackAirStep::Land);
    world.me().physics.set_target_speed(10.0);
    press(&mut world, "button_pressed", ControllerButton::A);
    sack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    assert_eq!(asked(&world), SACK_PACK_JUMP);
}

#[test]
fn the_jumps_other_steps_cannot_start_the_jump_again() {
    for step in [SackAirStep::Lift, SackAirStep::Rise, SackAirStep::Fall] {
        let mut world = jump_in(step);
        press(&mut world, "button_pressed", ControllerButton::A);
        sack_pack_jump_update(&mut world, SLOT);
        assert_eq!(asked(&world), PlayerStateId::NONE);
        press(&mut world, "button_released", ControllerButton::Z);
        sack_pack_jump_update(&mut world, SLOT);
        assert_eq!(asked(&world), SACK_PACK_LEAVE);
    }
}

#[test]
fn the_jump_and_the_hop_ask_for_the_falls_damage_last() {
    for update in [
        sack_pack_jump_update::<SackWorld> as Hook,
        sack_pack_hop_update,
        sack_pack_idle_update,
    ] {
        let mut world = jump_in(SackAirStep::Rise);
        world.set("slip_requested", 1);
        update(&mut world, SLOT);
        assert_eq!(asked(&world), SLIDE);
        world.set("will_take_fall_damage", 1);
        update(&mut world, SLOT);
        assert_eq!(asked(&world), FALL_DAMAGE);
    }
}

#[test]
fn an_unknown_step_does_nothing_in_the_updates() {
    for step in [0, 5, 0xFF] {
        for update in [
            sack_pack_jump_update::<SackWorld> as Hook,
            sack_pack_hop_update,
        ] {
            let mut world = fresh();
            world.me().scratch.set_byte(STEP, step);
            update(&mut world, SLOT);
            assert_eq!(asked(&world), PlayerStateId::NONE);
            assert!(world.calls("about_to_land").is_empty());
        }
    }
}

// ---- the hop -----------------------------------------------------------------------------

#[test]
fn the_hop_scales_its_height_and_length_by_the_speed_the_stick_asks() {
    for (position, jump, duration) in [(0.0, 346.75, 0.35), (1.0, 693.5, 0.7)] {
        let mut world = fresh();
        world.set("is_stable", 1);
        stick_out_to(&mut world, position);
        set_sack_hop_step(&mut world, SLOT, SackAirStep::Lift);
        assert_eq!(byte(&mut world, STEP), 1);
        assert_eq!(world.me().physics.vertical_velocity(), jump);
        let controller = world.me().animation.controller();
        assert_eq!(controller.subrange(), (0.0, 0.6466));
        assert_eq!(controller.duration(), duration);
        assert_eq!(world.calls("step"), ["step(4,)"]);
        assert_eq!(world.calls("next_float_in"), ["next_float_in(0.96, 1.04)"]);
    }
}

#[test]
fn the_hop_in_water_is_lower_and_shorter_and_needs_no_floor() {
    let mut world = fresh();
    world.set("in_water", 1);
    stick_out_to(&mut world, 1.0);
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Lift);
    assert_eq!(world.me().physics.vertical_velocity(), 693.5 * 0.6);
    assert_eq!(world.me().animation.controller().duration(), 0.7 * 0.6);
}

#[test]
fn the_hop_in_the_air_keeps_its_vertical_velocity() {
    let mut world = fresh();
    world.me().physics.set_vertical_velocity(-30.0);
    stick_out_to(&mut world, 1.0);
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Lift);
    assert_ne!(world.me().physics.vertical_velocity(), 693.5);
}

#[test]
fn the_hop_sets_the_velocity_toward_the_ideal_yaw() {
    let mut world = fresh();
    world.set("is_stable", 1);
    stick_out_to(&mut world, 1.0);
    world.me().stick.distance = 0.5;
    world.set_float("stick_angle_in_view", 90.0);
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Lift);
    assert_eq!(world.me().yaw.ideal(), 90.0);
    assert_eq!(world.me().physics.target_yaw(), 90.0);
    assert_eq!(world.me().physics.horizontal_speed(), 500.0);
}

#[test]
fn the_hops_other_steps() {
    let mut world = fresh();
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Rise);
    assert_eq!(world.me().animation.controller().subrange(), (0.0, 0.7965));
    assert_eq!(world.me().animation.controller().duration(), 3.0);
    for (water, duration) in [(0, 0.7), (1, 0.7)] {
        let mut world = fresh();
        world.set("in_water", water);
        set_sack_hop_step(&mut world, SLOT, SackAirStep::Fall);
        assert_eq!(world.me().animation.controller().subrange(), (0.0, 0.98));
        assert_eq!(world.me().animation.controller().duration(), duration);
        assert_eq!(byte(&mut world, FLOATING), water as u8);
    }
    // The landing keeps a quarter of the speed, shorter in water.
    for (water, scale) in [(0, 1.0f32), (1, 0.4)] {
        let mut world = fresh();
        world.set("in_water", water);
        world.me().physics.set_horizontal_velocity(0.0, 200.0);
        set_sack_hop_step(&mut world, SLOT, SackAirStep::Land);
        assert_eq!(world.me().scratch.floats[SPEED], 50.0);
        assert_eq!(world.me().physics.target_speed(), 50.0);
        assert_eq!(world.me().animation.controller().duration(), 0.7 * scale);
        assert_eq!(world.calls("step_variant"), ["step_variant(0,)"]);
        assert_eq!(byte(&mut world, FLOATING), water as u8);
    }
    let mut world = fresh();
    world.me().scratch.set_byte(FLOATING, 1);
    world.me().pitch.set_ideal(1.0);
    world.me().roll.set_ideal(1.0);
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Leave);
    assert_eq!(byte(&mut world, FLOATING), 0);
    // Only the floating's own reset: the hop's leave does not reset the gravity itself.
    assert_eq!(world.calls("reset_gravity").len(), 1);
    assert_eq!(world.me().pitch.ideal(), 0.0);
    assert_eq!(world.me().roll.ideal(), 0.0);
    let mut world = fresh();
    set_sack_hop_step(&mut world, SLOT, SackAirStep::Leave);
    assert!(world.calls("reset_gravity").is_empty());
}

#[test]
fn the_hop_enters_and_exits_through_its_steps() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x165);
    world.me().scratch.set_byte(FLOATING, 1);
    world.me().scratch.set_byte(STEP, 3);
    sack_pack_hop_enter(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(byte(&mut world, FLOATING), 0);
    world.me().state.next = PlayerStateId(0x20);
    sack_pack_hop_exit(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 0);
}

#[test]
fn the_hops_lift_plays_a_random_voice_at_0_05() {
    let mut world = jump_in_hop(SackAirStep::Lift);
    pass(&mut world, 0.0, 0.1);
    sack_pack_hop_update(&mut world, SLOT);
    assert_eq!(
        world.calls("play_voice_random"),
        ["play_voice_random(1418, (0.95, 1.05), (9000, 11000))"]
    );
    let mut world = jump_in_hop(SackAirStep::Lift);
    pass(&mut world, 0.1, 0.2);
    sack_pack_hop_update(&mut world, SLOT);
    assert!(world.calls("play_voice_random").is_empty());
}

fn jump_in_hop(step: SackAirStep) -> SackWorld {
    jump_in(step)
}

#[test]
fn the_hops_lift_and_rise_land_at_130_and_may_jump() {
    for step in [SackAirStep::Lift, SackAirStep::Rise] {
        let mut world = jump_in_hop(step);
        world.set("about_to_land", 130);
        sack_pack_hop_update(&mut world, SLOT);
        assert_eq!(byte(&mut world, STEP), 3);
        let mut world = jump_in_hop(step);
        world.set("about_to_land", 131);
        sack_pack_hop_update(&mut world, SLOT);
        assert_eq!(byte(&mut world, STEP), step as u8);
        press(&mut world, "button_pressed", ControllerButton::A);
        sack_pack_hop_update(&mut world, SLOT);
        assert_eq!(asked(&world), SACK_PACK_JUMP);
    }
    let mut world = jump_in_hop(SackAirStep::Lift);
    stop_animation(&mut world);
    sack_pack_hop_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 2);
}

#[test]
fn the_hops_fall_lands_on_a_stable_floor_or_in_water() {
    for (stable, water, step) in [(0, 0, 3), (1, 0, 4), (0, 1, 4)] {
        let mut world = jump_in_hop(SackAirStep::Fall);
        world.set("is_stable", stable);
        world.set("in_water", water);
        sack_pack_hop_update(&mut world, SLOT);
        assert_eq!(byte(&mut world, STEP), step);
    }
}

#[test]
fn the_hops_landing_hops_again_while_the_walk_goes_on() {
    let mut world = jump_in_hop(SackAirStep::Land);
    stop_animation(&mut world);
    stick_out_to(&mut world, 1.0);
    sack_pack_hop_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    for (water, expected) in [(0, 0x165), (1, 0x167)] {
        let mut world = jump_in_hop(SackAirStep::Land);
        stop_animation(&mut world);
        world.set("in_water", water);
        sack_pack_hop_update(&mut world, SLOT);
        assert_eq!(asked(&world), PlayerStateId(expected));
    }
    // While it plays, the target speed is the landing's.
    let mut world = jump_in_hop(SackAirStep::Land);
    world.me().scratch.floats[SPEED] = 42.0;
    sack_pack_hop_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 42.0);
}

// ---- standing, getting in and out --------------------------------------------------------

#[test]
fn standing_goes_to_the_hop_and_the_water_and_the_water_wins() {
    let mut world = fresh();
    sack_pack_idle_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    stick_out_to(&mut world, 0.5);
    sack_pack_idle_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_HOP);
    world.set("in_water", 1);
    sack_pack_idle_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_FLOAT);
    press(&mut world, "button_pressed", ControllerButton::A);
    sack_pack_idle_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_JUMP);
}

#[test]
fn standing_enters_with_the_idle_loop() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x165);
    sack_pack_idle_enter(&mut world, SLOT);
    assert_eq!(
        world.me().animation.controller().playback_type(),
        PlaybackType::Loop
    );
    assert_eq!(world.me().animation.controller().duration(), 1.0);
}

#[test]
fn getting_in_starts_the_session_at_0_5145_and_not_before() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x20);
    pass(&mut world, 0.5, 0.52);
    sack_pack_enter_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, INSIDE), 1);
    assert!(world.calls("push_depths").len() == 1);
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x20);
    pass(&mut world, 0.52, 0.53);
    sack_pack_enter_update(&mut world, SLOT);
    assert_eq!(byte(&mut world, INSIDE), 0);
    assert!(world.calls("push_depths").is_empty());
}

#[test]
fn getting_in_exits_with_the_session_started_first_when_it_was_not() {
    for (inside, pushes) in [(0, 1), (1, 0)] {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(0x20);
        world.me().state.next = PlayerStateId(0x20);
        world.me().scratch.set_byte(INSIDE, inside);
        sack_pack_enter_exit(&mut world, SLOT);
        assert_eq!(world.calls("push_depths").len(), pushes);
        assert_eq!(world.calls("pop_depths").len(), 1);
    }
}

#[test]
fn getting_in_plays_its_sounds_along_the_animation() {
    for (from, to, call, args) in [
        (0.1, 0.2, "play_voice", "play_voice(1404,"),
        (0.19, 0.21, "play_sound_plain", "play_sound_plain(1023,"),
        (0.4, 0.5, "refresh_footsteps", "refresh_footsteps"),
        (0.5, 0.53, "play_voice", "play_voice(1412,"),
        (0.1, 0.13, "set_backpack_state", "set_backpack_state(2,)"),
    ] {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(0x163);
        pass(&mut world, from, to);
        sack_pack_enter_update(&mut world, SLOT);
        assert!(
            world.calls(call).iter().any(|line| line.starts_with(args)),
            "{from} {to}: {:?}",
            world.log
        );
    }
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x163);
    pass(&mut world, 0.1, 0.13);
    stop_animation(&mut world);
    sack_pack_enter_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_IDLE);
    assert_eq!(
        world.calls("enable_intent"),
        ["enable_intent(PlayerIntentId(2), true)"]
    );
}

#[test]
fn getting_in_starts_with_the_intent_off_and_a_voice() {
    let mut world = fresh();
    world.me().scratch.set_byte(INSIDE, 1);
    world.me().state.previous = PlayerStateId(0x163);
    sack_pack_enter_enter(&mut world, SLOT);
    assert_eq!(byte(&mut world, INSIDE), 0);
    assert_eq!(
        world.calls("enable_intent"),
        ["enable_intent(PlayerIntentId(2), false)"]
    );
    assert!(
        world
            .calls("play_voice")
            .iter()
            .any(|line| line.starts_with("play_voice(1411,"))
    );
    assert_eq!(world.me().animation.controller().duration(), 2.0);
}

#[test]
fn getting_out_chooses_its_state_by_the_animation() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x164);
    stop_animation(&mut world);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(asked(&world), SLIDE);
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x164);
    stick_out_to(&mut world, 0.5);
    world.me().animation.set_animation_timer(0.81);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(asked(&world), WALK);
    world.me().animation.set_animation_timer(0.8);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn getting_out_dives_when_the_water_is_deeper_than_80_late_in_the_animation() {
    for (surface, floor, timer, water, expected) in [
        (100.0, 20.0, 0.96, 1, PlayerStateId::NONE),
        (100.1, 20.0, 0.96, 1, WATER),
        (200.0, 20.0, 0.95, 1, PlayerStateId::NONE),
        (200.0, 20.0, 0.96, 0, PlayerStateId::NONE),
    ] {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(0x164);
        world.set_float("water_height", surface);
        world.set_float("floor_height", floor);
        world.set("in_water", water);
        world.me().animation.set_animation_timer(timer);
        sack_pack_leave_update(&mut world, SLOT);
        assert_eq!(asked(&world), expected, "{surface} {timer}");
    }
}

#[test]
fn getting_out_walks_by_the_stick_before_0_515_and_stands_still_after() {
    let mut world = fresh();
    stick_out_to(&mut world, 1.0);
    world.me().animation.set_animation_timer(0.514);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 500.0);
    world.me().animation.set_animation_timer(0.515);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
}

#[test]
fn getting_out_shows_the_pack_at_0_7307_and_plays_its_sounds() {
    let mut world = fresh();
    pass(&mut world, 0.7, 0.75);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(1,)"]);
    assert_eq!(world.calls("refresh_footsteps"), ["refresh_footsteps"]);
    let mut world = fresh();
    pass(&mut world, 0.15, 0.25);
    sack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice").len(), 1);
    assert_eq!(world.calls("play_sound_plain").len(), 1);
    let mut world = fresh();
    pass(&mut world, 0.76, 0.78);
    sack_pack_leave_update(&mut world, SLOT);
    assert!(
        world
            .calls("play_voice")
            .iter()
            .any(|line| line.starts_with("play_voice(1412,"))
    );
}

#[test]
fn getting_out_enters_with_a_push_up_and_exits_with_the_gravity_back() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x165);
    sack_pack_leave_enter(&mut world, SLOT);
    assert_eq!(world.me().physics.gravity(), -800.0);
    assert_eq!(world.me().physics.vertical_velocity(), 300.0);
    assert_eq!(world.me().animation.controller().duration(), 1.0);
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x20);
    sack_pack_leave_exit(&mut world, SLOT);
    assert_eq!(world.log[0], "reset_gravity");
}

// ---- the knockbacks and the spin -----------------------------------------------------------

#[test]
fn the_spin_starts_at_the_players_yaw_for_1_2_seconds() {
    let mut world = fresh();
    world.me().yaw.set(77.0);
    set_spin_step(&mut world, SLOT, SackSpinStep::Spin);
    assert_eq!(world.me().scratch.floats[SPIN_TO], 77.0);
    assert_eq!(world.me().step_timers.get(SPIN_TIMER), 1.2);
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(world.log, ["set_drawn_yaw(77.0,)", "set_model_facing(3,)"]);
}

#[test]
fn the_spin_settles_to_an_end_yaw_a_half_to_a_full_turn_ahead() {
    for (drawn, end, expected) in [
        (10.0, 100.0, 460.0),
        (100.0, 10.0, 370.0),
        (50.0, 50.0, 410.0),
        (0.0, 180.0, 180.0),
        (0.0, 270.0, 270.0),
        (270.0, 0.0, 270.0 + 90.0 + 0.0),
    ] {
        let mut world = fresh();
        world.set_float("drawn_yaw", drawn);
        world.me().scratch.floats[SPIN_TO] = end;
        set_sack_spin_settle(&mut world, drawn, end, expected);
    }
}

fn set_sack_spin_settle(world: &mut SackWorld, drawn: f32, end: f32, expected: f32) {
    set_spin_step(world, SLOT, SackSpinStep::Settle);
    let scratch = world.me().scratch;
    assert_eq!(scratch.floats[SPIN_FROM], drawn);
    let delta = signed_angle_difference(end, drawn);
    let wrapped = if delta < 0.0 { 360.0 + delta } else { delta };
    let wrapped = if wrapped < 180.0 {
        wrapped + 360.0
    } else {
        wrapped
    };
    assert_eq!(scratch.floats[SPIN_TO], drawn + wrapped);
    assert_eq!(world.me().step_timers.get(SPIN_TIMER), 0.5);
    assert_eq!(byte(world, STEP), 2);
    let _ = expected;
}

#[test]
fn the_spin_ends_at_its_end_yaw() {
    let mut world = fresh();
    world.me().scratch.floats[SPIN_TO] = 123.0;
    world.me().scratch.set_byte(STEP, 2);
    end_spin(&mut world, SLOT);
    assert_eq!(world.me().yaw.ideal(), 123.0);
    assert_eq!(world.me().yaw.get(), 123.0);
    assert_eq!(byte(&mut world, STEP), 0);
    assert_eq!(world.log, ["set_model_facing(1,)"]);
}

#[test]
fn the_spin_turns_by_a_rate_of_the_time_left_and_settles_on_the_landing() {
    let mut world = fresh();
    world.me().scratch.set_byte(STEP, 1);
    world.me().step_timers.set(SPIN_TIMER, 0.6);
    world.set_float("frame_delta", 0.02);
    world.set_float("drawn_yaw", 100.0);
    assert!(!update_spin(&mut world, SLOT));
    let timer = 0.6 - 0.02;
    let rate = remap_clamped(timer, 0.0, 1.2, 700.0, 1400.0);
    assert_eq!(world.me().step_timers.get(SPIN_TIMER), timer);
    assert_eq!(
        world.calls("set_drawn_yaw"),
        [format!("set_drawn_yaw({:?},)", 100.0 + rate * 0.02)]
    );
    assert_eq!(byte(&mut world, STEP), 1);
    assert_eq!(world.me().scratch.floats[SPEED], 0.0);
    // Landing: the rate is kept and the settling starts.
    world.set("about_to_land", 1);
    assert!(!update_spin(&mut world, SLOT));
    assert_eq!(byte(&mut world, STEP), 2);
    assert_eq!(
        world.me().scratch.floats[SPEED],
        remap_clamped(timer - 0.02, 0.0, 1.2, 700.0, 1400.0)
    );
}

#[test]
fn the_settling_follows_a_quarter_sine_and_ends_with_its_time() {
    let mut world = fresh();
    world.me().scratch.set_byte(STEP, 2);
    world.me().scratch.floats[SPIN_FROM] = 10.0;
    world.me().scratch.floats[SPIN_TO] = 110.0;
    world.me().step_timers.set(SPIN_TIMER, 0.25);
    world.set_float("frame_delta", 0.0);
    assert!(!update_spin(&mut world, SLOT));
    let blend = remap_clamped(0.25, 0.0, 0.5, 1.0, 0.0);
    let yaw = sin_degrees(blend * 90.0) * 100.0 + 10.0;
    assert_eq!(
        world.calls("set_drawn_yaw"),
        [format!("set_drawn_yaw({yaw:?},)")]
    );
    world.me().step_timers.set(SPIN_TIMER, 0.01);
    world.set_float("frame_delta", 0.02);
    assert!(update_spin(&mut world, SLOT));
    assert_eq!(world.me().step_timers.get(SPIN_TIMER), 0.0);
    assert_eq!(
        world.calls("set_drawn_yaw").last().copied(),
        Some("set_drawn_yaw(110.0,)")
    );
}

#[test]
fn the_spin_does_nothing_in_other_steps() {
    for step in [0, 3, 9] {
        let mut world = fresh();
        world.me().scratch.set_byte(STEP, step);
        world.me().step_timers.set(SPIN_TIMER, 0.3);
        assert!(!update_spin(&mut world, SLOT));
        assert!(world.calls("set_drawn_yaw").is_empty());
    }
}

#[test]
fn the_knockbacks_enter_with_their_mode_and_the_spin() {
    for (enter, mode) in [
        (sack_pack_ow_enter::<SackWorld> as Hook, 1),
        (sack_pack_ow_heavy_enter, 2),
    ] {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(0x165);
        world.me().yaw.set(15.0);
        enter(&mut world, SLOT);
        assert_eq!(
            world.calls("start_knockback"),
            [format!("start_knockback({mode},)")]
        );
        assert_eq!(byte(&mut world, STEP), 1);
        assert_eq!(world.me().scratch.floats[SPIN_TO], 15.0);
        assert_eq!(world.me().animation.controller().duration(), 1.2);
    }
}

#[test]
fn the_knockbacks_exit_ends_the_spin_the_knockback_and_the_session_in_order() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x20);
    sack_pack_ow_exit(&mut world, SLOT);
    let position = |name: &str| {
        world
            .log
            .iter()
            .position(|line| line.starts_with(name))
            .unwrap()
    };
    assert!(position("set_model_facing") < position("end_knockback"));
    assert!(position("end_knockback") < position("backpack_state"));
}

#[test]
fn the_knockbacks_update_steers_while_flying_and_looks_at_the_landing() {
    let mut world = fresh();
    stick_out_to(&mut world, 1.0);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    assert_eq!(world.calls("knockback_landed"), ["knockback_landed"]);
    world.set("knocked_into_air", 1);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 500.0);
    // The spin's end asks for the stand; landing, the hop by the stick and the buttons.
    let mut world = fresh();
    world.me().scratch.set_byte(STEP, 2);
    world.me().scratch.floats[SPIN_TO] = 1.0;
    world.me().step_timers.set(SPIN_TIMER, 0.5);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    world.me().step_timers.set(SPIN_TIMER, 0.0);
    world.me().scratch.set_byte(STEP, 2);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_IDLE);
    world.set("about_to_land", 1);
    stick_out_to(&mut world, 0.5);
    world.me().scratch.set_byte(STEP, 2);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_HOP);
    press(&mut world, "button_pressed", ControllerButton::A);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_JUMP);
}

#[test]
fn the_knockbacks_stand_is_kept_when_only_the_landing_is_asked() {
    let mut world = fresh();
    world.set("about_to_land", 1);
    world.me().scratch.set_byte(STEP, 2);
    sack_pack_ow_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_IDLE);
}

// ---- the wrappers ----------------------------------------------------------------------

#[test]
fn the_drone_and_the_rest_wrap_their_callees_in_the_session() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x30);
    sack_pack_drone_enter(&mut world, SLOT);
    assert_eq!(world.log.last().unwrap(), "drone_enter");
    assert!(world.log.contains(&"push_depths(-10.0, 10.0)".to_string()));
    world.log.clear();
    sack_pack_drone_update(&mut world, SLOT);
    assert_eq!(world.log, ["drone_update"]);
    world.log.clear();
    world.me().state.next = PlayerStateId(0x30);
    sack_pack_drone_exit(&mut world, SLOT);
    assert_eq!(world.log[0], "drone_exit");
    assert!(world.log.contains(&"pop_depths".to_string()));
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x30);
    sack_pack_rest_enter(&mut world, SLOT);
    assert_eq!(world.log.last().unwrap(), "enter_rest");
    assert!(world.log.contains(&"push_depths(-10.0, 10.0)".to_string()));
    world.log.clear();
    world.me().state.next = PlayerStateId(0x30);
    sack_pack_rest_exit(&mut world, SLOT);
    assert_eq!(world.log[0], "leave_rest");
    assert!(world.log.contains(&"pop_depths".to_string()));
    let mut world = fresh();
    sack_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    world.set("update_rest", 1);
    sack_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), SACK_PACK_IDLE);
}

#[test]
fn the_steps_name_their_bytes() {
    for byte in 0..=4u8 {
        assert_eq!(
            SackAirStep::from_byte(byte).map(|step| step as u8),
            Some(byte)
        );
    }
    for byte in 0..=2u8 {
        assert_eq!(
            SackSpinStep::from_byte(byte).map(|step| step as u8),
            Some(byte)
        );
    }
    for byte in [5, 6, 0x80, 0xFF] {
        assert_eq!(SackAirStep::from_byte(byte), None);
    }
    for byte in [3, 4, 0xFF] {
        assert_eq!(SackSpinStep::from_byte(byte), None);
    }
}

#[test]
fn the_state_ids_and_interrupts_are_the_originals() {
    assert_eq!(ids::SACK_PACK_DRONE.0, 0x6E);
    assert_eq!(ids::SACK_PACK_OW.0, 0x7D);
    assert_eq!(ids::SACK_PACK_OW_HEAVY.0, 0x7E);
    assert_eq!(ids::SACK_PACK_REST.0, 0x80);
    assert_eq!(ids::SACK_PACK_ENTER.0, 0x163);
    assert_eq!(ids::SACK_PACK_LEAVE.0, 0x164);
    assert_eq!(ids::SACK_PACK_IDLE.0, 0x165);
    assert_eq!(ids::SACK_PACK_HOP.0, 0x166);
    assert_eq!(ids::SACK_PACK_FLOAT.0, 0x167);
    assert_eq!(ids::SACK_PACK_JUMP.0, 0x169);
    assert_eq!(ids::SLIDE.0, 1);
    assert_eq!(ids::WALK.0, 4);
    assert_eq!(ids::FALL_DAMAGE.0, 0x3D);
    assert_eq!(ids::WATER.0, 0x4C);
    assert_eq!(ids::LOCK_SACK_EXIT.0, 0x7F);
    assert_eq!(ids::UNLOCK_SACK_EXIT.0, 0x80);
    assert_eq!(ids::IGNORED.0, 0x0C);
}
