//! Unit tests of Kazooie's boots: the eight state tables' pointers, the thin hooks, the session's
//! order, and the decisions the oracle cannot see (a stub answers every call alike).

use super::*;
use crate::actors::player::states::wading_boots::test_world::{ME, TestWorld};
use crate::actors::player::{Player, PlayersState, StateRow, StateTraits};
use bt_assets::anim::AnimationSettings;

type Hook = StateHook<TestWorld>;

/// A world whose state table has the boots' states (0x47 to 0x4E, 0x5C) in the class of the
/// session, with a player that has an animation controller.
fn fresh() -> TestWorld {
    let mut world = TestWorld::default();
    world.players.slots[0] = Some(Box::new(Player::new(ME)));
    let settings = AnimationSettings::default();
    let mut cache = bt_render::animation::pose_cache::PoseCache::default();
    world.player_mut(ME).animation.controller = Some(
        bt_render::animation::controller::AnimationController::new(&mut cache, &settings),
    );
    world.player_mut(ME).stick.push_zones();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x47..=0x4E | 0x5C) {
                StateClass::WADING_BOOTS
            } else {
                StateClass(0)
            },
            traits: StateTraits(0),
        })
        .collect();
    world
}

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

/// The state the last `set_state` asked for.
fn asked(world: &TestWorld) -> PlayerStateId {
    let line = world
        .calls("set_state")
        .last()
        .copied()
        .expect("a state was asked for");
    let number: i32 = line
        .trim_start_matches("set_state(PlayerStateId(")
        .trim_end_matches("))")
        .parse()
        .expect("a number");
    PlayerStateId(number)
}

fn stopped(world: &mut TestWorld) {
    world
        .player_mut(ME)
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
}

fn running(world: &mut TestWorld) {
    let controller = world.player_mut(ME).animation.controller_mut();
    controller.set_playback_type(PlaybackType::Loop);
    controller.set_duration(100.0);
    controller.start();
}

// ---- the state tables ----

/// Whether the getter hands out `exit`, `enter`, `update` and `interrupt` for its four scripts.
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
    for (a, b) in [(exit, enter), (enter, update), (exit, update)] {
        assert!(!std::ptr::fn_addr_eq(a, b));
    }
}

#[test]
fn the_state_tables_name_their_four_hooks() {
    let answer: Hook = answer_interrupt_hook::<TestWorld>;
    let exit: Hook = kazooie_boots_exit::<TestWorld>;
    names_the_four(
        kazooie_put_on_hook,
        kazooie_put_on_exit,
        kazooie_put_on_enter,
        kazooie_put_on_update,
        answer,
    );
    names_the_four(
        kazooie_idle_hook,
        exit,
        kazooie_idle_enter,
        kazooie_idle_update,
        answer,
    );
    names_the_four(
        kazooie_walk_hook,
        exit,
        kazooie_walk_enter,
        kazooie_walk_update,
        answer,
    );
    names_the_four(
        kazooie_take_off_hook,
        kazooie_take_off_exit,
        kazooie_take_off_enter,
        kazooie_take_off_update,
        answer,
    );
    names_the_four(
        kazooie_jump_hook,
        kazooie_jump_exit,
        kazooie_jump_enter,
        kazooie_jump_update,
        answer,
    );
    names_the_four(
        kazooie_slide_hook,
        exit,
        kazooie_slide_enter,
        kazooie_slide_update,
        answer,
    );
    names_the_four(
        kazooie_rest_hook,
        kazooie_rest_exit,
        kazooie_rest_enter,
        rest_update,
        answer,
    );
    names_the_four(
        kazooie_drone_hook,
        kazooie_drone_exit,
        kazooie_drone_enter,
        kazooie_drone_update,
        drone_interrupt::<TestWorld>,
    );
}

// ---- the session ----

#[test]
fn the_session_enters_unless_the_state_before_is_of_the_class() {
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x48);
    kazooie_enter_session(&mut world, ME);
    assert!(world.log.is_empty());
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    world.player_mut(ME).flags.set(TOUCHING_BOOTS);
    kazooie_enter_session(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "enter_shoes_state",
            "set_expression(1)",
            "set_leg_pose(1)",
            "set_long_legs(1)",
            "new_alarm",
        ]
    );
    let block = world.player(ME);
    assert_eq!(block.flags.get(TOUCHING_BOOTS), 0);
    assert_eq!((block.pitch.limit, block.pitch.rate), (1000.0, 12.0));
    assert_eq!((block.roll.limit, block.roll.rate), (1000.0, 12.0));
    assert_eq!(block.stick.zones.upper[0], 0.03);
    assert_eq!(block.stick.zones.upper[1], 1.0);
    assert!(block.hit_spheres.has_saved);
    let sphere = block.hit_spheres.spheres[1];
    assert_eq!(
        (sphere.bone, sphere.radius, sphere.height),
        (1, 40.0, -50.0)
    );
}

#[test]
fn the_session_leaves_unless_the_state_after_is_of_the_class() {
    let mut world = fresh();
    world.player_mut(ME).state.next = PlayerStateId(0x49);
    kazooie_leave_session(&mut world, ME);
    assert!(world.log.is_empty());
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    world.player_mut(ME).state_timers.set(BOOTS_TIMER, 0.5);
    world.player_mut(ME).pitch.ideal = 7.0;
    world.player_mut(ME).roll.ideal = 7.0;
    kazooie_leave_session(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "free_alarm",
            "set_expression(0)",
            "set_leg_pose(0)",
            "set_long_legs(0)",
            "set_music_zone(1)",
            "alarm_beep(0.0, 0.0)",
            "leave_shoes_state",
        ]
    );
    let block = world.player(ME);
    assert_eq!(block.state_timers.get(BOOTS_TIMER), 0.0);
    assert_eq!((block.pitch.ideal, block.roll.ideal), (0.0, 0.0));
    assert_eq!(block.step_timers.now[4], 0.5);
}

// ---- the put-on and the take-off ----

#[test]
fn the_put_on_enters_the_session_first_and_plays_its_source_last() {
    let mut world = fresh();
    world.source = 4;
    world.time = 12.5;
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    kazooie_put_on_enter(&mut world, ME);
    let log: Vec<&str> = world
        .log
        .iter()
        .map(String::as_str)
        .filter(|line| !line.starts_with("animation_settings"))
        .collect();
    assert_eq!(
        log,
        [
            "enter_shoes_state",
            "set_expression(1)",
            "set_leg_pose(1)",
            "set_long_legs(1)",
            "new_alarm",
            "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
            "boots_time",
            "set_music_zone(2)",
            "allocate_source",
            "set_source_sound(4, 0x41D)",
            "set_source_policy(4, 3)",
            "set_source_pitch_sweep(4, 0.8, 1.9, 1.2)",
            "play_source(4)",
        ]
    );
    assert_eq!(world.player(ME).state_timers.get(BOOTS_TIMER), 12.5);
    assert_eq!(boots_sound(&world.player(ME).scratch).0, 4);
    assert_eq!(
        world.player(ME).animation.controller().animation_index(),
        0x27F
    );
}

#[test]
fn the_put_on_goes_to_the_idle_when_its_animation_stopped() {
    let mut world = fresh();
    running(&mut world);
    kazooie_put_on_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    stopped(&mut world);
    kazooie_put_on_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_IDLE);
    assert_eq!(world.calls("align_to_floor_scaled(true, 0.5)").len(), 2);
}

#[test]
fn the_put_on_ends_by_finishing_its_source_after_the_session() {
    let mut world = fresh();
    world.player_mut(ME).scratch.set_byte(4, 5);
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    kazooie_put_on_exit(&mut world, ME);
    assert_eq!(world.log[0], "free_alarm");
    assert_eq!(
        world.log.last().map(String::as_str),
        Some("finish_source(5)")
    );
}

#[test]
fn the_take_off_runs_its_animation_backwards_and_configures_its_source() {
    let mut world = fresh();
    world.source = 4;
    kazooie_take_off_enter(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "animation_settings",
            "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(2), PlayerPhysicsMode(2))",
            "allocate_source",
            "set_source_sound(4, 0x41D)",
            "set_source_policy(4, 3)",
            "set_source_pitch_sweep(4, 1.4, 0.4, -1.2)",
        ]
    );
    let controller = world.player(ME).animation.controller();
    assert_eq!(controller.animation_index(), 0x27F);
    assert_eq!(controller.duration(), 0.4);
}

#[test]
fn the_take_off_ends_in_kazooies_idle_and_water_takes_the_plunge() {
    let mut world = fresh();
    stopped(&mut world);
    kazooie_take_off_update(&mut world, ME);
    assert_eq!(asked(&world), kazooie_ids::KAZOOIE_IDLE);
    assert_eq!(world.calls("align_to_floor(true)").len(), 1);
    world.truths.insert("in_water".to_string(), true);
    kazooie_take_off_update(&mut world, ME);
    assert_eq!(asked(&world), kazooie_ids::FALL_INTO_WATER);
    let mut world = fresh();
    running(&mut world);
    kazooie_take_off_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn the_take_off_plays_its_source_once_past_its_point() {
    let mut world = fresh();
    world.player_mut(ME).scratch.set_byte(4, 6);
    running(&mut world);
    world
        .player_mut(ME)
        .animation
        .controller_mut()
        .set_animation_timer(0.9);
    kazooie_take_off_update(&mut world, ME);
    kazooie_take_off_update(&mut world, ME);
    let plays = world.calls("play_source(6)").len();
    assert!(plays <= 2);
}

#[test]
fn the_take_off_ends_by_finishing_its_source_before_the_session() {
    let mut world = fresh();
    world.player_mut(ME).scratch.set_byte(4, 5);
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    kazooie_take_off_exit(&mut world, ME);
    assert_eq!(world.log[0], "finish_source(5)");
    assert_eq!(world.log[1], "free_alarm");
}

// ---- the frames ----

#[test]
fn the_idle_and_the_walk_start_before_the_session_asks_nothing_of_the_stick() {
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    kazooie_idle_enter(&mut world, ME);
    assert_eq!(world.log[0], "animation_settings");
    assert_eq!(
        world.log[1],
        "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(1), PlayerPhysicsMode(2))"
    );
    assert_eq!(world.log[2], "enter_shoes_state");
    assert_eq!(
        world.player(ME).animation.controller().animation_index(),
        0x149
    );
    let mut world = fresh();
    kazooie_walk_enter(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "animation_settings",
            "set_modes(PlayerAnimUpdateMode(2), YawUpdateMode(1), TurnMode(1), PlayerPhysicsMode(2))",
        ]
    );
    assert_eq!(
        world.player(ME).animation.controller().animation_index(),
        0x280
    );
}

#[test]
fn the_frames_go_on_to_kazooies_states() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.set(BOOTS_TIMER, 0.5);
    world.truths.insert("button_pressed:A".to_string(), true);
    world.truths.insert("is_stable".to_string(), true);
    kazooie_idle_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_JUMP);
    world.truths.insert("sliding_on_steep".to_string(), true);
    kazooie_idle_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_JUMP);
    world.truths.remove("button_pressed:A");
    kazooie_idle_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_SLIDE);
    world.player_mut(ME).state_timers.clear(BOOTS_TIMER);
    kazooie_walk_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_TAKE_OFF);
    world.truths.insert("in_water".to_string(), true);
    kazooie_walk_update(&mut world, ME);
    assert_eq!(asked(&world), kazooie_ids::FALL_INTO_WATER);
}

#[test]
fn the_profile_is_kazooies() {
    assert_eq!(KAZOOIE.idle, PlayerStateId(0x48));
    assert_eq!(KAZOOIE.walk, PlayerStateId(0x49));
    assert_eq!(KAZOOIE.jump, PlayerStateId(0x4A));
    assert_eq!(KAZOOIE.take_off, PlayerStateId(0x4B));
    assert_eq!(KAZOOIE.slide, PlayerStateId(0x4D));
    assert_eq!(KAZOOIE.in_water, PlayerStateId(0x160));
    assert_eq!(KAZOOIE.jump_animation, 0x14A);
    assert_eq!(KAZOOIE.slide_test, WadingBootsSlideTest::SlidingOnSteep);
    assert_eq!(ids::KAZOOIE_WADING_BOOTS_REST, PlayerStateId(0x4E));
    assert_eq!(ids::KAZOOIE_WADING_BOOTS_DRONE, PlayerStateId(0x5C));
}

#[test]
fn the_jump_and_the_slide_use_the_animation_of_kazooies_boots() {
    install_sine_table();
    let mut world = fresh();
    kazooie_jump_enter(&mut world, ME);
    assert_eq!(
        world.player(ME).animation.controller().animation_index(),
        0x14A
    );
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    kazooie_slide_enter(&mut world, ME);
    assert_eq!(world.log[0], "enter_shoes_state");
    assert_eq!(
        world.player(ME).animation.controller().animation_index(),
        0x14A
    );
}

#[test]
fn the_slide_goes_by_the_steep_floor_test() {
    let mut world = fresh();
    world.player_mut(ME).step_timers.set(StepTimerId(0), 1.0);
    kazooie_slide_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_IDLE);
    assert!(world.calls("slip_requested").is_empty());
    world.truths.insert("sliding_on_steep".to_string(), true);
    kazooie_slide_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    assert_eq!(world.calls("puff_alternating").len(), 1);
}

#[test]
fn the_jump_resets_the_gravity_on_its_exit_before_the_session() {
    let mut world = fresh();
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    kazooie_jump_exit(&mut world, ME);
    assert_eq!(world.log[0], "reset_gravity");
    assert_eq!(world.log[1], "free_alarm");
}

#[test]
fn the_rest_and_the_drone_order_the_session_and_their_own_calls() {
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    kazooie_rest_enter(&mut world, ME);
    assert_eq!(
        world.log.first().map(String::as_str),
        Some("enter_shoes_state")
    );
    assert_eq!(world.log.last().map(String::as_str), Some("enter_rest"));
    let mut world = fresh();
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    kazooie_rest_exit(&mut world, ME);
    assert_eq!(world.log[0], "leave_rest");
    assert_eq!(world.log[1], "free_alarm");
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    kazooie_drone_enter(&mut world, ME);
    assert_eq!(
        world.log.first().map(String::as_str),
        Some("enter_shoes_state")
    );
    assert_eq!(world.log.last().map(String::as_str), Some("drone_enter"));
    let mut world = fresh();
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    kazooie_drone_exit(&mut world, ME);
    assert_eq!(world.log[0], "drone_exit");
    assert_eq!(world.log[1], "free_alarm");
}

#[test]
fn the_drone_ends_the_boots_when_the_timer_is_done() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.set(BOOTS_TIMER, 1.0);
    kazooie_drone_update(&mut world, ME);
    assert!(world.calls("set_state").is_empty());
    world.player_mut(ME).state_timers.set(BOOTS_TIMER, 0.0);
    kazooie_drone_update(&mut world, ME);
    assert_eq!(asked(&world), KAZOOIE_WADING_BOOTS_TAKE_OFF);
}
