//! Unit tests of Banjo's underwater states: the four state tables' pointers, and the decisions the
//! oracle cannot see (a stub answers every call alike): which of two calls of one service was
//! made, in which order, and with what.

use super::world::{BanjoSwimWorld, SLOT};
use super::*;
use crate::actors::player::states::swim_underwater::ids::DIVE_PADDLE;
use crate::actors::player::{StateClass, StateRow, StateTraits};

type Hook = StateHook<BanjoSwimWorld>;

/// A world whose state table has the paddles and the idle in the class of the session.
fn fresh() -> BanjoSwimWorld {
    let mut world = BanjoSwimWorld::new();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x2B | 0x2C | 0x6D | 0x81 | 0x82 | 0x90) {
                StateClass::DIVE
            } else {
                StateClass(0)
            },
            traits: StateTraits(0),
        })
        .collect();
    world.set("in_water", 1);
    world
}

/// The state the last `set_state` asked for.
fn asked(world: &BanjoSwimWorld) -> PlayerStateId {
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
fn pass(world: &mut BanjoSwimWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

/// The index of the first logged call that starts with `name`.
fn position(world: &BanjoSwimWorld, name: &str) -> usize {
    world
        .log
        .iter()
        .position(|line| line.starts_with(name))
        .unwrap_or_else(|| panic!("{name} was not called: {:?}", world.log))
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
    let answer: Hook = answer_interrupt_hook::<BanjoSwimWorld>;
    let session: Hook = session_exit::<BanjoSwimWorld>;
    let paddles: Hook = paddle_exit::<BanjoSwimWorld>;
    names_the_four(
        dive_hook::<BanjoSwimWorld>,
        session,
        dive_enter::<BanjoSwimWorld>,
        dive_update::<BanjoSwimWorld>,
        answer,
    );
    names_the_four(
        paddle_hook::<BanjoSwimWorld>,
        paddles,
        paddle_enter::<BanjoSwimWorld>,
        paddle_update::<BanjoSwimWorld>,
        answer,
    );
    names_the_four(
        paddle_faster_hook::<BanjoSwimWorld>,
        paddles,
        paddle_faster_enter::<BanjoSwimWorld>,
        paddle_faster_update::<BanjoSwimWorld>,
        answer,
    );
    names_the_four(
        paddle_fastest_hook::<BanjoSwimWorld>,
        paddles,
        paddle_fastest_enter::<BanjoSwimWorld>,
        paddle_fastest_update::<BanjoSwimWorld>,
        answer,
    );
}

#[test]
fn the_three_paddles_differ_in_their_own_hooks_only() {
    assert!(!std::ptr::fn_addr_eq(
        paddle_enter::<BanjoSwimWorld> as Hook,
        paddle_faster_enter::<BanjoSwimWorld> as Hook
    ));
    assert!(!std::ptr::fn_addr_eq(
        paddle_faster_update::<BanjoSwimWorld> as Hook,
        paddle_fastest_update::<BanjoSwimWorld> as Hook
    ));
}

#[test]
fn the_states_this_unit_names_are_the_originals() {
    assert_eq!(ids::BANJO_DIVE, PlayerStateId(0x6D));
    assert_eq!(ids::BANJO_DIVE_FASTER, PlayerStateId(0x82));
    assert_eq!(ids::BANJO_DIVE_FASTEST, PlayerStateId(0x90));
    assert_eq!(BANJO_DIVE_PADDLE, PlayerStateId(0x81));
}

#[test]
fn the_literals_of_the_dive_and_of_the_paddles_are_the_originals() {
    let dive = SurfaceDive::BANJO;
    assert_eq!(dive.descend_until, 0.37);
    assert_eq!(dive.raise_speed, 300.0);
    assert_eq!(dive.decay, 200.0);
    assert_eq!(dive.swim_until, 0.76);
    let rows = [
        (BanjoPaddle::SLOW, SwimStroke::Glide, 320.0, 250.0, 1.0),
        (BanjoPaddle::FASTER, SwimStroke::Paddle, 450.0, 300.0, 0.8),
        (BanjoPaddle::FASTEST, SwimStroke::Fast, 600.0, 400.0, 0.7),
    ];
    for (paddle, stroke, boost, cruise, duration) in rows {
        assert_eq!(paddle.stroke, stroke);
        assert_eq!(paddle.boost_speed, boost);
        assert_eq!(paddle.cruise_speed, cruise);
        assert_eq!(paddle.duration, duration);
    }
}

// ---- the paddles' session ------------------------------------------------------------------

#[test]
fn only_the_three_paddles_are_paddle_states() {
    for id in 0..0x170 {
        assert_eq!(
            is_paddle_state(PlayerStateId(id)),
            matches!(id, 0x81 | 0x82 | 0x90),
            "{id:#x}"
        );
    }
}

#[test]
fn leaving_a_paddle_for_a_paddle_keeps_the_session() {
    for next in [0x81, 0x82, 0x90] {
        let mut world = fresh();
        world.set("backpack_free", 1);
        world.me().state.next = PlayerStateId(next);
        leave_paddle_session(&mut world, SLOT);
        assert!(world.log.is_empty(), "{next:#x}: {:?}", world.log);
    }
}

#[test]
fn leaving_the_paddles_puts_the_backpack_back_and_ends_the_session() {
    let mut world = fresh();
    world.set("backpack_free", 1);
    world.me().state.next = PlayerStateId(0x2D);
    leave_paddle_session(&mut world, SLOT);
    assert_eq!(world.calls("set_backpack_pose"), ["set_backpack_pose(3,)"]);
    assert!(position(&world, "apart_and_backpack_free") < position(&world, "set_backpack_pose"));
    assert!(position(&world, "set_backpack_pose") < position(&world, "leave_swim"));
}

#[test]
fn leaving_the_paddles_leaves_the_backpack_alone_unless_it_is_free() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x2D);
    leave_paddle_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_pose").is_empty());
    assert_eq!(world.calls("apart_and_backpack_free").len(), 1);
    assert_eq!(world.calls("leave_swim").len(), 1);
}

#[test]
fn leaving_for_a_state_of_the_session_ends_nothing() {
    let mut world = fresh();
    world.set("backpack_free", 1);
    world.me().state.next = DIVE_PADDLE;
    leave_paddle_session(&mut world, SLOT);
    assert!(world.calls("leave_swim").is_empty());
    assert_eq!(world.calls("set_backpack_pose"), ["set_backpack_pose(3,)"]);
}

#[test]
fn entering_a_paddle_from_a_paddle_does_nothing() {
    for previous in [0x81, 0x82, 0x90] {
        let mut world = fresh();
        world.set("backpack_free", 1);
        world.me().state.previous = PlayerStateId(previous);
        enter_paddle_session(&mut world, SLOT);
        assert!(world.log.is_empty(), "{previous:#x}: {:?}", world.log);
    }
}

#[test]
fn the_paddles_session_starts_the_stroke_the_swim_and_the_backpack() {
    let mut world = fresh();
    world.set("backpack_free", 1);
    world.me().state.previous = PlayerStateId(0x2D);
    enter_paddle_session(&mut world, SLOT);
    let controller = world.me().animation.controller();
    assert_eq!(controller.animation_id(), 0x27E);
    assert_eq!(controller.duration(), 0.75);
    assert_eq!(world.me().physics.approach_rate, 2.0);
    assert_eq!(world.calls("set_modes").len(), 1);
    assert_eq!(world.calls("enter_swim").len(), 1);
    assert_eq!(world.calls("raise_swim_speed"), ["raise_swim_speed(0.0,)"]);
    assert_eq!(world.calls("set_swim_decay"), ["set_swim_decay(600.0,)"]);
    assert_eq!(world.calls("set_backpack_pose"), ["set_backpack_pose(4,)"]);
    assert!(position(&world, "set_modes") < position(&world, "enter_swim"));
    assert!(position(&world, "enter_swim") < position(&world, "raise_swim_speed"));
    assert!(position(&world, "raise_swim_speed") < position(&world, "set_swim_decay"));
    assert!(position(&world, "set_swim_decay") < position(&world, "apart_and_backpack_free"));
}

#[test]
fn the_paddles_session_leaves_the_backpack_unless_it_is_free() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x2D);
    enter_paddle_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_pose").is_empty());
    assert_eq!(world.calls("apart_and_backpack_free").len(), 1);
}

#[test]
fn each_paddle_sets_its_animations_duration_after_the_session() {
    let enters: [(Hook, f32); 3] = [
        (paddle_enter::<BanjoSwimWorld>, 1.0),
        (paddle_faster_enter::<BanjoSwimWorld>, 0.8),
        (paddle_fastest_enter::<BanjoSwimWorld>, 0.7),
    ];
    for (enter, duration) in enters {
        let mut world = fresh();
        world.me().state.previous = PlayerStateId(0x2D);
        enter(&mut world, SLOT);
        assert_eq!(world.me().animation.controller().duration(), duration);
        assert_eq!(world.me().animation.controller().animation_id(), 0x27E);
    }
    // Coming from a paddle the session is skipped, the duration is set all the same.
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x81);
    paddle_fastest_enter(&mut world, SLOT);
    assert!(world.log.is_empty());
    assert_eq!(world.me().animation.controller().duration(), 0.7);
}

#[test]
fn the_paddles_exit_is_the_sessions_end_of_the_paddles() {
    let mut world = fresh();
    world.set("backpack_free", 1);
    world.me().state.next = PlayerStateId(0x2D);
    paddle_exit(&mut world, SLOT);
    assert_eq!(world.calls("set_backpack_pose"), ["set_backpack_pose(3,)"]);
    assert_eq!(world.calls("leave_swim").len(), 1);
}

// ---- the paddles' frames -------------------------------------------------------------------

#[test]
fn a_paddle_steers_pitches_and_pushes_first() {
    let mut world = fresh();
    paddle_update(&mut world, SLOT);
    assert!(position(&world, "steer_swim") < position(&world, "pitch_swim"));
    assert!(position(&world, "pitch_swim") < position(&world, "push_swim"));
    assert!(position(&world, "push_swim") < position(&world, "raise_swim_speed"));
}

#[test]
fn each_paddle_raises_the_swim_to_its_own_speeds() {
    let updates: [(Hook, f32, f32); 3] = [
        (paddle_update::<BanjoSwimWorld>, 320.0, 250.0),
        (paddle_faster_update::<BanjoSwimWorld>, 450.0, 300.0),
        (paddle_fastest_update::<BanjoSwimWorld>, 600.0, 400.0),
    ];
    for (update, boost, cruise) in updates {
        let mut world = fresh();
        update(&mut world, SLOT);
        assert_eq!(
            world.calls("raise_swim_speed"),
            [format!("raise_swim_speed({cruise:?},)")]
        );
        let mut world = fresh();
        pass(&mut world, 0.5, 0.52);
        update(&mut world, SLOT);
        assert_eq!(
            world.calls("raise_swim_speed"),
            [format!("raise_swim_speed({boost:?},)")]
        );
    }
}

#[test]
fn a_paddle_sounds_its_two_strokes_at_their_points() {
    let mut world = fresh();
    paddle_update(&mut world, SLOT);
    assert!(world.calls("play_voice_with_volume").is_empty());
    let mut world = fresh();
    pass(&mut world, 0.1, 0.2);
    paddle_update(&mut world, SLOT);
    assert_eq!(
        world.calls("play_voice_with_volume"),
        ["play_voice_with_volume(1021, 1.9, 10000)"]
    );
    let mut world = fresh();
    pass(&mut world, 0.6, 0.7);
    paddle_update(&mut world, SLOT);
    assert_eq!(
        world.calls("play_voice_with_volume"),
        ["play_voice_with_volume(1021, 1.7, 10000)"]
    );
    let mut world = fresh();
    pass(&mut world, 0.1, 0.7);
    paddle_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice_with_volume").len(), 2);
}

#[test]
fn a_paddle_keeps_its_own_stroke_and_switches_to_the_others() {
    // (the paddle's update, its own stroke, the states the other strokes ask for)
    let updates: [(Hook, i64); 3] = [
        (paddle_update::<BanjoSwimWorld>, 1),
        (paddle_faster_update::<BanjoSwimWorld>, 2),
        (paddle_fastest_update::<BanjoSwimWorld>, 3),
    ];
    let states = [(1, 0x81), (2, 0x82), (3, 0x90)];
    for (update, own) in updates {
        for (stroke, state) in states {
            let mut world = fresh();
            world.set("swim_stroke", stroke);
            update(&mut world, SLOT);
            let expected = if stroke == own { 0 } else { state };
            assert_eq!(asked(&world), PlayerStateId(expected), "{own} {stroke}");
        }
    }
}

#[test]
fn no_stroke_goes_idle_at_the_end_of_the_animation_only() {
    let updates: [Hook; 3] = [
        paddle_update::<BanjoSwimWorld>,
        paddle_faster_update::<BanjoSwimWorld>,
        paddle_fastest_update::<BanjoSwimWorld>,
    ];
    for update in updates {
        let mut world = fresh();
        update(&mut world, SLOT);
        assert_eq!(asked(&world), PlayerStateId::NONE);
        let mut world = fresh();
        pass(&mut world, 0.98, 0.995);
        update(&mut world, SLOT);
        assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
        // The end of the animation does not matter while a stroke is asked for.
        let mut world = fresh();
        world.set("swim_stroke", 1);
        pass(&mut world, 0.98, 0.995);
        update(&mut world, SLOT);
        assert_ne!(asked(&world), PlayerStateId::DIVE_IDLE);
    }
}

#[test]
fn swimming_high_and_leaving_the_water_win_over_the_stroke() {
    let mut world = fresh();
    world.set("swim_stroke", 2);
    world.set("swimming_high", 1);
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::SWIM);
    let mut world = fresh();
    world.set("swim_stroke", 2);
    world.set("swimming_high", 1);
    world.set("in_water", 0);
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), OUT_OF_WATER);
    let mut world = fresh();
    world.set("in_water", 0);
    paddle_fastest_update(&mut world, SLOT);
    assert_eq!(asked(&world), OUT_OF_WATER);
}

// ---- the dive ------------------------------------------------------------------------------

#[test]
fn the_dive_starts_with_the_move_the_animation_the_session_and_the_phase() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(0x2D);
    world.me().scratch.set_byte(8, 7);
    dive_enter(&mut world, SLOT);
    assert_eq!(world.calls("use_ability").len(), 1);
    assert!(world.calls("use_ability")[0].contains("63"));
    let controller = world.me().animation.controller();
    assert_eq!(controller.animation_id(), 0x27D);
    assert_eq!(controller.duration(), 1.7);
    assert_eq!(world.me().yaw.bounded_limit, 500.0);
    assert_eq!(world.me().yaw.bounded_rate, 5.0);
    assert_eq!(world.me().pitch.limit, 200.0);
    assert_eq!(world.me().pitch.rate, 2.5);
    assert_eq!(scratch::dive_phase(&world.me().scratch), 0);
    assert_eq!(world.calls("raise_swim_speed"), ["raise_swim_speed(0.0,)"]);
    assert_eq!(
        world.calls("set_swim_decay").last().copied(),
        Some("set_swim_decay(600.0,)")
    );
    assert!(world.calls("play_squawk").is_empty());
    assert!(position(&world, "use_ability") < position(&world, "set_modes"));
    assert!(position(&world, "set_modes") < position(&world, "enter_swim"));
    assert!(position(&world, "enter_swim") < position(&world, "raise_swim_speed"));
}

#[test]
fn the_dive_descends_until_its_point_and_then_swims() {
    let mut world = fresh();
    scratch::set_dive_phase(&mut world.me().scratch, 0);
    pass(&mut world, 0.3, 0.36);
    dive_update(&mut world, SLOT);
    assert_eq!(scratch::dive_phase(&world.me().scratch), 0);
    assert!(world.calls("raise_swim_speed").is_empty());
    let mut world = fresh();
    world.set("near_surface", 1);
    scratch::set_dive_phase(&mut world.me().scratch, 0);
    pass(&mut world, 0.3, 0.38);
    dive_update(&mut world, SLOT);
    assert_eq!(scratch::dive_phase(&world.me().scratch), 1);
    assert_eq!(
        world.calls("raise_swim_speed"),
        ["raise_swim_speed(300.0,)"]
    );
    assert_eq!(world.calls("set_swim_decay"), ["set_swim_decay(200.0,)"]);
    assert_eq!(world.calls("splash").len(), 1);
}

#[test]
fn the_dive_swims_until_its_end_point_and_then_treads_water() {
    let mut world = fresh();
    scratch::set_dive_phase(&mut world.me().scratch, 1);
    pass(&mut world, 0.7, 0.75);
    dive_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    scratch::set_dive_phase(&mut world.me().scratch, 1);
    pass(&mut world, 0.7, 0.77);
    dive_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::DIVE_IDLE);
}

#[test]
fn the_dive_sounds_at_its_point_and_ends_out_of_the_water() {
    let mut world = fresh();
    pass(&mut world, 0.5, 0.59);
    dive_update(&mut world, SLOT);
    assert!(world.calls("play_voice").is_empty());
    let mut world = fresh();
    pass(&mut world, 0.5, 0.61);
    dive_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice"), ["play_voice(1021, 1.0)"]);
    let mut world = fresh();
    world.set("in_water", 0);
    scratch::set_dive_phase(&mut world.me().scratch, 1);
    pass(&mut world, 0.7, 0.77);
    dive_update(&mut world, SLOT);
    assert_eq!(asked(&world), OUT_OF_WATER);
}
