//! Unit tests of the boots' states: the eight state tables' pointers, and the decisions the oracle
//! cannot see (a stub answers every call alike): which of two calls of one service was made, and
//! with what; which of the conditions that all hold wins.

use super::test_world::{ME, TestWorld};
use super::*;
use crate::actors::player::{Player, StateRow};
use bt_assets::anim::AnimationSettings;

type Hook = StateHook<TestWorld>;

/// A world whose state table has the boots' states (0x25 to 0x29, 0x55, 0x62, 0x9B) in the class of
/// the session, with a player that has an animation controller.
fn fresh() -> TestWorld {
    let mut world = TestWorld::default();
    world.players.slots[0] = Some(Box::new(Player::new(ME)));
    let settings = AnimationSettings::default();
    let mut cache = bt_render::animation::pose_cache::PoseCache::default();
    world.player_mut(ME).animation.controller = Some(
        bt_render::animation::controller::AnimationController::new(&mut cache, &settings),
    );
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x25..=0x29 | 0x55 | 0x62 | 0x9B) {
                StateClass::WADING_BOOTS
            } else {
                StateClass(0)
            },
            traits: StateTraits(if id == 0x40 { 0x40 } else { 0 }),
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

fn press(world: &mut TestWorld, name: &str) {
    world.truths.insert(name.to_string(), true);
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
    let carrying: Hook = answer_interrupt_carrying_hook::<TestWorld>;
    let answer: Hook = answer_interrupt_hook::<TestWorld>;
    names_the_four(
        put_on_hook::<TestWorld>,
        put_on_exit::<TestWorld>,
        put_on_enter::<TestWorld>,
        put_on_update::<TestWorld>,
        carrying,
    );
    names_the_four(
        idle_hook::<TestWorld>,
        boots_exit::<TestWorld>,
        idle_enter::<TestWorld>,
        idle_update::<TestWorld>,
        carrying,
    );
    names_the_four(
        walk_hook::<TestWorld>,
        boots_exit::<TestWorld>,
        walk_enter::<TestWorld>,
        walk_update::<TestWorld>,
        carrying,
    );
    names_the_four(
        take_off_hook::<TestWorld>,
        take_off_exit::<TestWorld>,
        take_off_enter::<TestWorld>,
        take_off_update::<TestWorld>,
        carrying,
    );
    names_the_four(
        jump_hook::<TestWorld>,
        jump_exit::<TestWorld>,
        jump_enter::<TestWorld>,
        jump_update::<TestWorld>,
        answer,
    );
    names_the_four(
        slide_hook::<TestWorld>,
        boots_exit::<TestWorld>,
        slide_enter::<TestWorld>,
        slide_update::<TestWorld>,
        carrying,
    );
    names_the_four(
        rest_hook::<TestWorld>,
        rest_exit::<TestWorld>,
        rest_enter::<TestWorld>,
        rest_update::<TestWorld>,
        answer,
    );
    names_the_four(
        drone_hook::<TestWorld>,
        drone_exit::<TestWorld>,
        drone_enter::<TestWorld>,
        drone_update::<TestWorld>,
        drone_interrupt::<TestWorld>,
    );
}

#[test]
fn the_thin_hooks_forward_to_the_other_owners_functions() {
    let mut world = fresh();
    answer_interrupt_carrying_hook(&mut world, ME);
    answer_interrupt_hook(&mut world, ME);
    drone_interrupt(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "answer_interrupt_carrying",
            "answer_interrupt",
            "drone_interrupt"
        ]
    );
}

// ---- the session ----

#[test]
fn the_session_enters_unless_the_state_before_is_of_the_class() {
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x26);
    enter_session(&mut world, ME);
    assert!(world.log.is_empty());
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    enter_session(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "set_collision_height(1, -50.0)",
            "set_expression(1)",
            "set_leg_pose(1)",
            "set_long_legs(1)",
            "set_model_facing(2)",
            "new_alarm",
        ]
    );
    let block = world.player(ME);
    assert_eq!(block.flags.get(SESSION_FLAG), 1);
    assert_eq!((block.pitch.limit, block.pitch.rate), (1000.0, 12.0));
    assert_eq!((block.roll.limit, block.roll.rate), (1000.0, 12.0));
    assert_eq!(block.stick.zones.upper[0], 0.03);
    assert_eq!(block.stick.zones.upper[1], 1.0);
}

#[test]
fn the_session_leaves_unless_the_state_after_is_of_the_class() {
    let mut world = fresh();
    world.player_mut(ME).state.next = PlayerStateId(0x27);
    leave_session(&mut world, ME);
    assert!(world.log.is_empty());
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    world.player_mut(ME).flags.set(SESSION_FLAG);
    world.player_mut(ME).state_timers.set(BOOTS_TIMER, 0.5);
    world.player_mut(ME).pitch.ideal = 7.0;
    world.player_mut(ME).roll.ideal = 7.0;
    leave_session(&mut world, ME);
    assert_eq!(
        world.log,
        [
            "free_alarm",
            "set_collision_height(1, 0.0)",
            "set_expression(0)",
            "set_leg_pose(0)",
            "set_long_legs(0)",
            "set_model_facing(1)",
            "set_music_zone(1)",
            "alarm_beep(0.0, 0.0)",
        ]
    );
    let block = world.player(ME);
    assert_eq!(block.flags.get(SESSION_FLAG), 0);
    assert_eq!(block.state_timers.get(BOOTS_TIMER), 0.0);
    assert_eq!((block.pitch.ideal, block.roll.ideal), (0.0, 0.0));
    assert_eq!(block.step_timers.now[4], 0.5);
}

#[test]
fn the_alarm_beeps_and_the_end_sound_plays_when_the_timer_falls_through_0_01() {
    let mut world = fresh();
    let timer = &mut world.player_mut(ME).state_timers.timers[2];
    timer.now = 0.005;
    timer.previous = 0.02;
    tick_alarm(&mut world, ME);
    assert_eq!(
        world.log,
        ["alarm_beep(0.02, 0.005)", "play_voice(1003, 1.0)"]
    );
    world.log.clear();
    let timer = &mut world.player_mut(ME).state_timers.timers[2];
    timer.now = 0.5;
    timer.previous = 0.5;
    tick_alarm(&mut world, ME);
    assert_eq!(world.log, ["alarm_beep(0.5, 0.5)"]);
}

#[test]
fn the_footstep_is_higher_or_lower() {
    let mut world = fresh();
    play_footstep(&mut world, ME, true);
    play_footstep(&mut world, ME, false);
    assert_eq!(
        world.log,
        ["play_voice(17459, 0.88)", "play_voice(17459, 0.96)"]
    );
}

#[test]
fn the_water_test_is_the_services_answer() {
    let mut world = fresh();
    assert!(!in_water(&mut world, ME));
    press(&mut world, "in_water");
    assert!(in_water(&mut world, ME));
}

#[test]
fn the_walk_speed_is_zero_in_the_centre_and_between_80_and_500_else() {
    let mut world = fresh();
    world.player_mut(ME).physics.target_speed = 9.0;
    set_walk_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 0.0);
    let stick = &mut world.player_mut(ME).stick.zones;
    stick.zone = StickZone::First;
    stick.position = 0.5;
    set_walk_speed(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_speed(), 290.0);
}

// ---- the put-on and the take-off ----

#[test]
fn the_put_on_starts_with_the_main_animation_after_the_talon_trot_else_with_the_lead_in() {
    let mut world = fresh();
    world.source = 3;
    world.time = 30.0;
    world.player_mut(ME).state.previous = PlayerStateId(0x40);
    put_on_enter(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 1);
    assert_eq!(world.player(ME).state_timers.get(BOOTS_TIMER), 30.0);
    assert_eq!(world.calls("boots_time").len(), 1);
    assert_eq!(world.calls("play_source(3)").len(), 1);
    assert_eq!(
        &world.log[..4],
        [
            "allocate_source",
            "set_source_sound(3, 0x41D)",
            "set_source_policy(3, 3)",
            "set_source_pitch_sweep(3, 0.8, 1.9, 1.2)"
        ]
    );
    assert_eq!(world.log.last().map(String::as_str), Some("play_squawk"));
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    world.player_mut(ME).flags.set(TOUCHING_BOOTS);
    put_on_enter(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 0);
    assert_eq!(world.player(ME).flags.get(TOUCHING_BOOTS), 0);
    assert!(world.calls("boots_time").is_empty());
    assert!(world.calls("play_source").is_empty());
}

#[test]
fn the_put_on_goes_on_after_each_animation() {
    let mut world = fresh();
    stopped(&mut world);
    world.player_mut(ME).scratch.words[0] = 0;
    put_on_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 1);
    assert_eq!(asked(&world), PlayerStateId(0));
    world.log.clear();
    stopped(&mut world);
    put_on_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_IDLE);
    let mut world = fresh();
    running(&mut world);
    world.player_mut(ME).scratch.words[0] = 1;
    put_on_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    world.player_mut(ME).scratch.words[0] = 7;
    stopped(&mut world);
    put_on_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    assert_eq!(world.player(ME).scratch.words[0], 7);
}

#[test]
fn the_put_on_ends_by_finishing_its_source() {
    let mut world = fresh();
    world.player_mut(ME).scratch.set_byte(SOUND_BYTE, 9);
    world.player_mut(ME).state.next = PlayerStateId(0x26);
    put_on_exit(&mut world, ME);
    assert_eq!(world.log, ["finish_source(9)"]);
}

#[test]
fn the_take_off_plays_its_source_at_its_point_and_ends_in_the_pairs_walk() {
    let mut world = fresh();
    world.source = 4;
    take_off_enter(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 0);
    assert_eq!(
        world.log,
        [
            "animation_settings",
            "allocate_source",
            "set_source_sound(4, 0x41D)",
            "set_source_policy(4, 3)",
            "set_source_pitch_sweep(4, 1.4, 0.4, -1.2)"
        ]
    );
    // the second animation ends in the pair's walk; water beats it
    let mut world = fresh();
    world.player_mut(ME).scratch.words[0] = 1;
    stopped(&mut world);
    take_off_update(&mut world, ME);
    assert_eq!(asked(&world), PAIR_WALK);
    press(&mut world, "in_water");
    take_off_update(&mut world, ME);
    assert_eq!(asked(&world), DIVE_PLUNGE);
    // the first animation goes on to the second when it stops
    let mut world = fresh();
    stopped(&mut world);
    take_off_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 1);
    assert_eq!(asked(&world), PlayerStateId(0));
    assert_eq!(world.calls("align_to_floor(true)").len(), 1);
}

#[test]
fn the_take_off_ends_by_finishing_its_source_before_the_session() {
    let mut world = fresh();
    world.player_mut(ME).scratch.set_byte(SOUND_BYTE, 5);
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    take_off_exit(&mut world, ME);
    assert_eq!(world.log[0], "finish_source(5)");
    assert_eq!(world.log[1], "free_alarm");
}

// ---- the idle and the walk ----

#[test]
fn the_idle_takes_the_last_decision_that_holds() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    world.player_mut(ME).state_timers.timers[2].previous = 0.5;
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    // the first person asks the drone's look
    world
        .states
        .insert("drone_state".into(), PlayerStateId(0x9B));
    press(&mut world, "wants:EnterFirstPerson");
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0x9B));
    // each later decision wins over the one before
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_WALK);
    press(&mut world, "sliding_on_steep");
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_SLIDE);
    press(&mut world, "button_pressed:A");
    press(&mut world, "is_stable");
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_JUMP);
    world.player_mut(ME).state_timers.timers[2].now = 0.0;
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_TAKE_OFF);
    press(&mut world, "in_water");
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), DIVE_PLUNGE);
}

#[test]
fn the_jump_needs_the_floor_to_be_stable() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    press(&mut world, "button_pressed:A");
    idle_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    walk_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    press(&mut world, "is_stable");
    walk_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_JUMP);
}

#[test]
fn b_ends_the_boots_only_in_the_idle_and_at_a_standstill_in_the_walk() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    press(&mut world, "button_pressed:B");
    idle_update(&mut world, ME);
    assert_eq!(world.player(ME).state_timers.get(BOOTS_TIMER), 0.0);
    assert_eq!(asked(&world), WADING_BOOTS_TAKE_OFF);
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    world.player_mut(ME).physics.target_speed = 5.0;
    world.player_mut(ME).stick.zones.zone = StickZone::First;
    world.player_mut(ME).stick.zones.position = 0.5;
    press(&mut world, "button_pressed:B");
    walk_update(&mut world, ME);
    assert_eq!(world.player(ME).state_timers.get(BOOTS_TIMER), 0.5);
    world.player_mut(ME).stick.zones.zone = StickZone::Dead;
    walk_update(&mut world, ME);
    assert_eq!(world.player(ME).state_timers.get(BOOTS_TIMER), 0.0);
}

#[test]
fn the_walk_stops_in_the_centre_when_slow_and_steps_on_its_marks() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    walk_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_IDLE);
    assert_eq!(
        world.calls("step_at_frame"),
        ["step_at_frame(0.47, 4)", "step_at_frame(0.97, 3)"]
    );
    world.player_mut(ME).physics.velocity = Vec3::new(2.0, 0.0, 0.0);
    walk_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
}

// ---- the jump ----

#[test]
fn the_jump_starts_rising_with_the_stick_s_heading_when_it_is_out_of_the_centre() {
    install_sine_table();
    let mut world = fresh();
    world.player_mut(ME).stick.distance = 0.0;
    world.player_mut(ME).yaw.ideal = 33.0;
    jump_enter(&mut world, ME);
    assert_eq!(world.player(ME).yaw.ideal, 33.0);
    assert_eq!(world.player(ME).physics.target_yaw, 33.0);
    assert_eq!(world.player(ME).physics.velocity.y, 400.0);
    assert_eq!(world.player(ME).physics.gravity, -800.0);
    assert_eq!(world.player(ME).scratch.words[0], 0);
    assert_eq!(world.player(ME).scratch.floats[LANDING_TIME], 0.14);
    assert_eq!(world.calls("play_voice(17458, 0.9)").len(), 1);
    assert!(world.calls("stick_angle_in_view").is_empty());
    let mut world = fresh();
    world.player_mut(ME).stick.distance = 0.7;
    world.floats.insert("stick_angle_in_view".into(), 270.0);
    jump_enter(&mut world, ME);
    assert_eq!(world.player(ME).yaw.ideal, 270.0);
    assert_eq!(world.player(ME).physics.target_yaw, 270.0);
}

#[test]
fn the_jump_rises_then_falls_then_lands_then_recovers() {
    let mut world = fresh();
    world.height = 100.0;
    world.floor = 0.0;
    // rising: the animation goes on at its end
    running(&mut world);
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 0);
    stopped(&mut world);
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 1);
    // falling: below 70 above the floor and past 0.4 the landing is recorded
    world
        .player_mut(ME)
        .animation
        .controller_mut()
        .set_animation_timer(0.5);
    world.height = 69.0;
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 2);
    assert_eq!(world.player(ME).scratch.floats[LANDING_TIME], 0.5);
    assert_eq!(world.player(ME).scratch.floats[LANDING_HEIGHT], 69.0);
    // landing: a stable floor ends it
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 2);
    press(&mut world, "is_stable");
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).scratch.words[0], 3);
    assert_eq!(world.calls("refresh_footsteps").len(), 1);
    // recovering: the idle at the end of the animation, A jumps again, the timer takes the boots off
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    stopped(&mut world);
    jump_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_IDLE);
    press(&mut world, "button_pressed:A");
    jump_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_JUMP);
    world.player_mut(ME).state_timers.timers[2].now = 0.0;
    jump_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_TAKE_OFF);
    press(&mut world, "in_water");
    jump_update(&mut world, ME);
    assert_eq!(asked(&world), DIVE_PLUNGE);
}

#[test]
fn a_released_a_cuts_the_rise_short_and_the_gravity_comes_back_at_the_end() {
    let mut world = fresh();
    running(&mut world);
    press(&mut world, "button_released:A");
    world.player_mut(ME).physics.velocity.y = 50.0;
    jump_update(&mut world, ME);
    assert_eq!(world.calls("reset_gravity").len(), 1);
    world.player_mut(ME).physics.velocity.y = 0.0;
    jump_update(&mut world, ME);
    assert_eq!(world.calls("reset_gravity").len(), 1);
    jump_exit(&mut world, ME);
    assert_eq!(world.calls("reset_gravity").len(), 2);
}

#[test]
fn the_rise_shortens_its_animation_when_slow_or_low() {
    let mut world = fresh();
    world.height = 100.0;
    running(&mut world);
    world.player_mut(ME).physics.velocity.y = 200.0;
    jump_update(&mut world, ME);
    let fast = world.player(ME).animation.controller().duration();
    world.player_mut(ME).physics.velocity.y = 99.0;
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).animation.controller().duration(), 0.4);
    assert_ne!(fast, 0.4);
    let mut world = fresh();
    running(&mut world);
    world.player_mut(ME).physics.velocity.y = 200.0;
    world.height = 9.0;
    jump_update(&mut world, ME);
    assert_eq!(world.player(ME).animation.controller().duration(), 0.4);
}

// ---- the slide ----

#[test]
fn the_slide_follows_the_floors_normal_while_its_test_holds_else_it_goes_idle() {
    let mut world = fresh();
    world.player_mut(ME).step_timers.now[0] = 0.5;
    world.normal = Vec3::new(0.0, 1.0, 0.0);
    slide_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_IDLE);
    assert!(world.calls("floor_normal").is_empty());
    press(&mut world, "slip_requested");
    world.normal = Vec3::new(1.0, 0.5, 0.0);
    world.player_mut(ME).pitch.ideal = 40.0;
    slide_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    assert_eq!(world.player(ME).physics.target_speed(), 625.0);
    assert_eq!(world.player(ME).physics.target_yaw, 90.0);
    assert_eq!(world.calls("puff_alternating").len(), 1);
    // no direction: the heading is 0
    world.normal = Vec3::new(0.0, 1.0, 0.0);
    world.player_mut(ME).physics.target_yaw = 77.0;
    slide_update(&mut world, ME);
    assert_eq!(world.player(ME).physics.target_yaw, 0.0);
}

#[test]
fn the_slide_jumps_when_its_timer_is_out_and_a_is_pressed() {
    let mut world = fresh();
    press(&mut world, "slip_requested");
    press(&mut world, "button_pressed:A");
    world.player_mut(ME).step_timers.now[0] = 5.0;
    slide_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    world.player_mut(ME).step_timers.now[0] = 0.0;
    slide_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_JUMP);
    press(&mut world, "in_water");
    slide_update(&mut world, ME);
    assert_eq!(asked(&world), DIVE_PLUNGE);
}

#[test]
fn the_slide_counts_its_timer_down_by_the_frame() {
    let mut world = fresh();
    world.floats.insert("frame_delta".into(), 0.25);
    world.player_mut(ME).step_timers.now[0] = 1.0;
    slide_update(&mut world, ME);
    assert_eq!(world.player(ME).step_timers.now[0], 0.75);
}

#[test]
fn the_slide_starts_with_its_poses_its_sound_and_a_second_s_timer() {
    install_sine_table();
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x26);
    world.player_mut(ME).physics.target_speed = 250.0;
    world.player_mut(ME).yaw.ideal = 45.0;
    slide_enter(&mut world, ME);
    assert_eq!(world.player(ME).step_timers.now[0], 1.0);
    assert_eq!(world.player(ME).physics.target_speed(), 0.0);
    assert_eq!(world.player(ME).physics.target_yaw, 45.0);
    assert_eq!(
        world.log,
        [
            "animation_settings",
            "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(3))",
            "set_expression(1)",
            "set_leg_pose(1)",
            "play_slide_loop",
        ]
    );
}

#[test]
fn kazooies_slide_goes_by_the_steep_floor_test() {
    let kazooie = WadingBootsProfile {
        slide_test: WadingBootsSlideTest::SlidingOnSteep,
        ..BANJO
    };
    let mut world = fresh();
    press(&mut world, "slip_requested");
    slide_step(&mut world, ME, &kazooie);
    assert_eq!(asked(&world), kazooie.idle);
    assert!(world.calls("slip_requested").is_empty());
    press(&mut world, "sliding_on_steep");
    world.normal = Vec3::new(1.0, 0.5, 0.0);
    slide_step(&mut world, ME, &kazooie);
    assert_eq!(asked(&world), PlayerStateId(0));
    assert_eq!(world.calls("floor_normal").len(), 1);
}

// ---- the rest and the drone ----

#[test]
fn the_rest_asks_for_the_state_after_it_only_when_it_is_over() {
    let mut world = fresh();
    world
        .states
        .insert("state_after_rest".into(), PlayerStateId(0x30));
    rest_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0));
    assert!(world.calls("state_after_rest").is_empty());
    press(&mut world, "update_rest");
    rest_update(&mut world, ME);
    assert_eq!(asked(&world), PlayerStateId(0x30));
}

#[test]
fn the_rest_and_the_drone_order_the_session_and_their_own_calls() {
    let mut world = fresh();
    world.player_mut(ME).state.previous = PlayerStateId(0x01);
    world.player_mut(ME).state.next = PlayerStateId(0x01);
    rest_enter(&mut world, ME);
    assert_eq!(world.log[0], "set_collision_height(1, -50.0)");
    assert_eq!(world.log.last().map(String::as_str), Some("enter_rest"));
    world.log.clear();
    rest_exit(&mut world, ME);
    assert_eq!(world.log[0], "leave_rest");
    assert_eq!(world.log[1], "free_alarm");
    world.log.clear();
    drone_enter(&mut world, ME);
    assert_eq!(world.log.last().map(String::as_str), Some("drone_enter"));
    world.log.clear();
    drone_exit(&mut world, ME);
    assert_eq!(world.log[0], "drone_exit");
    assert_eq!(world.log[1], "free_alarm");
}

#[test]
fn the_drone_ends_the_boots_when_the_timer_is_done() {
    let mut world = fresh();
    world.player_mut(ME).state_timers.timers[2].now = 0.5;
    drone_update(&mut world, ME);
    assert_eq!(world.calls("drone_update").len(), 1);
    assert!(world.calls("set_state").is_empty());
    world.player_mut(ME).state_timers.timers[2].now = 0.0;
    drone_update(&mut world, ME);
    assert_eq!(asked(&world), WADING_BOOTS_TAKE_OFF);
}

// ---- the types ----

#[test]
fn the_phases_are_the_scratch_words_and_nothing_else() {
    assert_eq!(
        WadingBootsTwoStepPhase::of(0),
        Some(WadingBootsTwoStepPhase::First)
    );
    assert_eq!(
        WadingBootsTwoStepPhase::of(1),
        Some(WadingBootsTwoStepPhase::Second)
    );
    assert_eq!(WadingBootsTwoStepPhase::of(2), None);
    assert_eq!(
        WadingBootsJumpPhase::of(0),
        Some(WadingBootsJumpPhase::Rising)
    );
    assert_eq!(
        WadingBootsJumpPhase::of(1),
        Some(WadingBootsJumpPhase::Falling)
    );
    assert_eq!(
        WadingBootsJumpPhase::of(2),
        Some(WadingBootsJumpPhase::Landing)
    );
    assert_eq!(
        WadingBootsJumpPhase::of(3),
        Some(WadingBootsJumpPhase::Recovering)
    );
    assert_eq!(WadingBootsJumpPhase::of(4), None);
}

#[test]
fn the_sound_source_lives_in_the_scratch_byte() {
    let mut scratch = StateScratch::default();
    set_boots_sound(&mut scratch, SourceId(0xAB));
    assert_eq!(boots_sound(&scratch), SourceId(0xAB));
    assert_eq!(scratch.words[1], 0xAB00_0000);
}

#[test]
fn the_profile_is_banjos() {
    assert_eq!(BANJO.idle, PlayerStateId(0x26));
    assert_eq!(BANJO.walk, PlayerStateId(0x27));
    assert_eq!(BANJO.jump, PlayerStateId(0x28));
    assert_eq!(BANJO.take_off, PlayerStateId(0x29));
    assert_eq!(BANJO.slide, PlayerStateId(0x55));
    assert_eq!(BANJO.in_water, PlayerStateId(0x4C));
    assert_eq!(BANJO.jump_animation, 0x3D);
    assert_eq!(BANJO.slide_test, WadingBootsSlideTest::Slipping);
    assert_eq!(ids::WADING_BOOTS_REST, PlayerStateId(0x62));
    assert_eq!(ids::WADING_BOOTS_DRONE, PlayerStateId(0x9B));
}
