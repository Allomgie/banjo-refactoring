//! Unit tests of the snooze pack's states: the six state tables' pointers, and the decisions the
//! oracle cannot see (a stub answers every call alike): which of two calls of one service was made,
//! with what, and the boundaries of the backpack's states, the health and the heal's tick.

use super::super::shack_pack::world::{SLOT, ShackWorld};
use super::*;
use crate::actors::player::{StateRow, StateTraits};
use bt_core::math::curve_lookup::CurvePoint;
use bt_render::animation::controller::PlaybackType;

type Hook = StateHook<ShackWorld>;

/// A world with a state table in which the snooze pack's states are class 20, and one saved stick
/// zone to pop.
fn fresh() -> ShackWorld {
    let mut world = ShackWorld::new();
    world.me().stick.push_zones();
    world.players.state_table = (0..0x180)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x60 | 0x61 | 0x16F..=0x172) {
                SNOOZE_CLASS
            } else {
                StateClass(0)
            },
            traits: StateTraits(0),
        })
        .collect();
    world
}

/// The state the last `set_state` asked for.
fn asked(world: &ShackWorld) -> PlayerStateId {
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
fn pass(world: &mut ShackWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

fn stop_animation(world: &mut ShackWorld) {
    world
        .me()
        .animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
}

fn press(world: &mut ShackWorld, query: &'static str, button: ControllerButton) {
    world.buttons.push((query, button));
}

fn stick_out_to(world: &mut ShackWorld, position: f32) {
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
fn the_table_of_getting_in_names_its_four() {
    names_the_four(
        snooze_pack_enter_hook::<ShackWorld>,
        snooze_pack_enter_exit::<ShackWorld>,
        snooze_pack_enter_enter::<ShackWorld>,
        snooze_pack_enter_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_getting_out_names_its_four() {
    names_the_four(
        snooze_pack_leave_hook::<ShackWorld>,
        leave_snooze_pack_session::<ShackWorld>,
        snooze_pack_leave_enter::<ShackWorld>,
        snooze_pack_leave_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_crawl_names_its_four() {
    names_the_four(
        snooze_pack_crawl_hook::<ShackWorld>,
        leave_snooze_pack_session::<ShackWorld>,
        snooze_pack_crawl_enter::<ShackWorld>,
        snooze_pack_crawl_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_drone_names_its_four() {
    names_the_four(
        snooze_pack_drone_hook::<ShackWorld>,
        snooze_pack_drone_exit::<ShackWorld>,
        snooze_pack_drone_enter::<ShackWorld>,
        snooze_pack_drone_update::<ShackWorld>,
        kazooie_drone_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_rest_names_its_four() {
    names_the_four(
        snooze_pack_rest_hook::<ShackWorld>,
        snooze_pack_rest_exit::<ShackWorld>,
        snooze_pack_rest_enter::<ShackWorld>,
        snooze_pack_rest_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_sleep_names_its_four() {
    names_the_four(
        snooze_pack_sleep_hook::<ShackWorld>,
        snooze_pack_sleep_exit::<ShackWorld>,
        snooze_pack_sleep_enter::<ShackWorld>,
        snooze_pack_sleep_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

// ---- the session ------------------------------------------------------------------------------

#[test]
fn leaving_into_a_snooze_state_keeps_the_backpack_at_6() {
    let mut world = fresh();
    world.me().state.next = SNOOZE_PACK_SLEEP;
    world.set("backpack_state", 1);
    leave_snooze_pack_session(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(6,)"]
    );
    assert!(world.calls("set_pack_shown").is_empty());
    assert!(world.calls("clear_forced_camera").is_empty());
    assert_eq!(world.me().stick.saved_count, 1);
    let mut world = fresh();
    world.me().state.next = SNOOZE_PACK_SLEEP;
    world.set("backpack_state", 6);
    leave_snooze_pack_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_state").is_empty());
}

#[test]
fn leaving_for_good_shows_the_pack_gives_the_zones_and_the_camera_back() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    world.set("backpack_state", 6);
    leave_snooze_pack_session(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(1,)"]);
    assert_eq!(world.calls("reset_collision_size").len(), 1);
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
    assert_eq!(world.me().stick.saved_count, 0);
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    world.set("backpack_state", 1);
    leave_snooze_pack_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_state").is_empty());
}

#[test]
fn entering_from_a_snooze_state_changes_nothing() {
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_CRAWL;
    enter_snooze_pack_session(&mut world, SLOT);
    assert!(world.log.is_empty());
}

#[test]
fn entering_from_another_state_hides_the_pack_sizes_the_collision_and_forces_the_camera() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    enter_snooze_pack_session(&mut world, SLOT);
    assert_eq!(
        world.log,
        [
            "set_pack_shown(0,)",
            "set_backpack_state(6,)",
            "set_collision_size(60.0, 30.0)",
            "force_camera(8,)"
        ]
    );
    assert_eq!(world.me().stick.saved_count, 2);
    assert_eq!(world.me().stick.zones.upper[0], 0.12);
    assert_eq!(world.me().stick.zones.upper[1], 1.0);
}

#[test]
fn the_walk_speed_is_scaled_and_none_in_the_dead_zone() {
    let mut world = fresh();
    world.me().physics.set_target_speed(9.0);
    snooze_walk_speed(&mut world, SLOT, 2.0);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    stick_out_to(&mut world, 0.5);
    snooze_walk_speed(&mut world, SLOT, 2.0);
    assert_eq!(
        world.me().physics.target_speed(),
        lerp(0.5, 50.0, 100.0) * 2.0
    );
}

// ---- getting in and out ---------------------------------------------------------------------

#[test]
fn getting_in_exits_by_the_session_when_inside_and_by_the_pack_when_not() {
    let mut world = fresh();
    world.me().scratch.set_byte(INSIDE, 1);
    world.me().state.next = PlayerStateId(1);
    world.set("backpack_state", 6);
    snooze_pack_enter_exit(&mut world, SLOT);
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
    let mut world = fresh();
    world.set("backpack_state", 6);
    snooze_pack_enter_exit(&mut world, SLOT);
    assert_eq!(
        world.log,
        [
            "backpack_state",
            "set_pack_shown(1,)",
            "set_backpack_state(1,)"
        ]
    );
    let mut world = fresh();
    world.set("backpack_state", 1);
    snooze_pack_enter_exit(&mut world, SLOT);
    assert_eq!(world.log, ["backpack_state"]);
}

#[test]
fn getting_in_starts_outside_with_a_voice_and_intent_1_off() {
    let mut world = fresh();
    world.me().scratch.set_byte(INSIDE, 1);
    snooze_pack_enter_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(INSIDE), 0);
    assert_eq!(world.calls("play_voice").len(), 1);
    assert!(world.calls("enable_intent")[0].contains("false"));
}

#[test]
fn getting_in_makes_its_sounds_and_goes_inside_at_the_marks() {
    let mut world = fresh();
    pass(&mut world, 0.1, 0.19);
    snooze_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.calls("play_effect").len(), 1);
    assert!(world.calls("play_sound").is_empty());
    let mut world = fresh();
    pass(&mut world, 0.2, 0.23);
    snooze_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.calls("play_sound").len(), 1);
    assert!(world.calls("play_effect").is_empty());
    let mut world = fresh();
    pass(&mut world, 0.11, 0.12);
    snooze_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(0,)"]);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(2,)"]
    );
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    pass(&mut world, 0.3, 0.4);
    snooze_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(INSIDE), 1);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(6,)"]
    );
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn getting_in_ends_in_the_sleep() {
    let mut world = fresh();
    stop_animation(&mut world);
    snooze_pack_enter_update(&mut world, SLOT);
    assert_eq!(asked(&world), SNOOZE_PACK_SLEEP);
}

#[test]
fn getting_out_makes_its_sound_and_voice_and_the_pack_comes_back() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    snooze_pack_leave_enter(&mut world, SLOT);
    assert_eq!(world.calls("play_effect_with_volume").len(), 1);
    assert_eq!(world.me().animation.controller().animation_id(), 0x279);
    let mut world = fresh();
    pass(&mut world, 0.7, 0.78);
    snooze_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice").len(), 1);
    assert!(world.calls("set_backpack_state").is_empty());
    let mut world = fresh();
    pass(&mut world, 0.6, 0.66);
    snooze_pack_leave_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(1,)"]);
    let mut world = fresh();
    stop_animation(&mut world);
    snooze_pack_leave_update(&mut world, SLOT);
    assert_eq!(asked(&world), SLIDE);
}

// ---- the crawl --------------------------------------------------------------------------------

#[test]
fn the_crawl_s_speed_is_scaled_by_the_curve_at_the_animation_s_time() {
    let mut world = fresh();
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_timer(0.5);
    // A made-up curve: the first point's y is 0, the last's 3, so the middle of its time is 1.5.
    world.tables.snooze_crawl_curve = [
        CurvePoint::new(0.0, 0.0),
        CurvePoint::new(1.0, 3.0),
        CurvePoint::new(2.0, 3.0),
    ];
    stick_out_to(&mut world, 0.5);
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(
        world.me().physics.target_speed(),
        lerp(0.5, 50.0, 100.0) * 1.5
    );
}

#[test]
fn the_crawl_sleeps_when_the_stick_rests_and_the_speed_is_down_to_3() {
    let mut world = fresh();
    world.me().physics.velocity.x = 3.0;
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(asked(&world), SNOOZE_PACK_SLEEP);
    let mut world = fresh();
    world.me().physics.velocity.x = 3.1;
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    stick_out_to(&mut world, 0.5);
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn the_crawl_leaves_when_z_is_let_go_and_the_water_wins() {
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::Z);
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(asked(&world), SNOOZE_PACK_LEAVE);
    world.set("in_water", 1);
    snooze_pack_crawl_update(&mut world, SLOT);
    assert_eq!(asked(&world), WATER);
}

#[test]
fn the_crawl_starts_with_its_ranges() {
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_SLEEP;
    snooze_pack_crawl_enter(&mut world, SLOT);
    let this = world.me();
    assert_eq!(this.yaw.bounded_limit, 100.0);
    assert_eq!(this.yaw.bounded_rate, 3.5);
    assert_eq!(this.animation.duration_min, 0.1);
    assert_eq!(this.animation.duration_max, 5.0);
    assert_eq!(this.animation.speed_min, 50.0);
    assert_eq!(this.animation.speed_max, 100.0);
    assert_eq!(this.animation.relative_duration_min, 0.7);
    assert_eq!(this.animation.relative_duration_max, 0.7);
    assert_eq!(this.animation.duration_scale, 1.0);
    assert!(this.animation.scales_duration);
}

// ---- the sleep -------------------------------------------------------------------------------

#[test]
fn the_sleep_opens_the_eyes_when_it_ends() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    snooze_pack_sleep_exit(&mut world, SLOT);
    assert_eq!(world.log.first().map(String::as_str), Some("open_eyes"));
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
}

#[test]
fn the_sleep_changes_the_health_by_nothing_at_full_health_and_not_below() {
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_LEAVE;
    world.set("health", 3);
    world.set("max_health", 3);
    snooze_pack_sleep_enter(&mut world, SLOT);
    assert_eq!(world.calls("change_health"), ["change_health(0,)"]);
    assert_eq!(world.calls("close_eyes").len(), 1);
    assert_eq!(world.me().step_timers.get(HEAL_TIMER), 1.0);
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_LEAVE;
    world.set("health", 2);
    world.set("max_health", 3);
    snooze_pack_sleep_enter(&mut world, SLOT);
    assert!(world.calls("change_health").is_empty());
}

#[test]
fn the_sleep_snores_at_once_unless_it_comes_from_the_crawl() {
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_CRAWL;
    snooze_pack_sleep_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), SnorePhase::Silent as u8);
    let mut world = fresh();
    world.me().state.previous = SNOOZE_PACK_LEAVE;
    snooze_pack_sleep_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), SnorePhase::First as u8);
    assert_eq!(world.me().animation.controller().animation_id(), 0x277);
}

/// A sleeping player whose heal timer runs out in this frame.
fn about_to_heal(health: i64, max: i64) -> ShackWorld {
    let mut world = fresh();
    world.set_float("frame_delta", 0.05);
    world.me().step_timers.set(HEAL_TIMER, 0.05);
    world.set("health", health);
    world.set("max_health", max);
    world
}

#[test]
fn once_a_second_one_health_comes_with_the_jingle_below_the_most() {
    let mut world = about_to_heal(2, 3);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(world.calls("start_track"), ["start_track(8,)"]);
    assert_eq!(world.calls("change_health"), ["change_health(1,)"]);
    assert_eq!(world.me().step_timers.get(HEAL_TIMER), 1.0);
    let mut world = about_to_heal(3, 3);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert!(world.calls("start_track").is_empty());
    assert!(world.calls("change_health").is_empty());
    assert_eq!(world.me().step_timers.get(HEAL_TIMER), 1.0);
}

#[test]
fn before_the_second_is_up_nothing_is_healed() {
    let mut world = fresh();
    world.set_float("frame_delta", 0.05);
    world.me().step_timers.set(HEAL_TIMER, 0.06);
    world.set("health", 1);
    world.set("max_health", 3);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert!(world.calls("change_health").is_empty());
    assert!(world.calls("start_track").is_empty());
    assert!(world.me().step_timers.get(HEAL_TIMER) < 0.06);
}

#[test]
fn the_snore_comes_at_the_mark_of_its_phase() {
    for (phase, from, to, voices) in [
        (SnorePhase::Silent as u8, 0.0, 0.2, 0),
        (SnorePhase::First as u8, 0.09, 0.11, 1),
        (SnorePhase::First as u8, 0.005, 0.015, 0),
        (SnorePhase::Cycling as u8, 0.005, 0.015, 1),
        (SnorePhase::Cycling as u8, 0.09, 0.11, 0),
        (7, 0.005, 0.015, 1),
    ] {
        let mut world = fresh();
        world.me().scratch.set_byte(PHASE, phase);
        pass(&mut world, from, to);
        snooze_pack_sleep_update(&mut world, SLOT);
        assert_eq!(
            world.calls("play_voice_random").len(),
            voices,
            "{phase} {from}"
        );
    }
}

#[test]
fn the_breath_comes_at_0_5_while_a_snore_is_due_and_the_cycles_start_at_0_99() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, SnorePhase::First as u8);
    pass(&mut world, 0.49, 0.51);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(world.calls("play_effect_random").len(), 1);
    let mut world = fresh();
    pass(&mut world, 0.49, 0.51);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert!(world.calls("play_effect_random").is_empty());
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, SnorePhase::First as u8);
    pass(&mut world, 0.98, 1.0);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), SnorePhase::Cycling as u8);
}

#[test]
fn the_sleep_leaves_when_z_is_let_go_and_the_water_wins() {
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::Z);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(asked(&world), SNOOZE_PACK_LEAVE);
    world.set("in_water", 1);
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(asked(&world), WATER);
    let mut world = fresh();
    snooze_pack_sleep_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

// ---- the drone and the rest ---------------------------------------------------------------------

#[test]
fn the_drone_wrapper_pairs_its_calls_with_the_session() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    snooze_pack_drone_enter(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("drone_enter"));
    assert_eq!(world.calls("set_collision_size").len(), 1);
    snooze_pack_drone_update(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("drone_update"));
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    snooze_pack_drone_exit(&mut world, SLOT);
    assert_eq!(world.log.first().map(String::as_str), Some("drone_exit"));
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
}

#[test]
fn the_rest_wrapper_pairs_its_calls_with_the_session_and_sleeps_when_it_is_over() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    snooze_pack_rest_enter(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("enter_rest"));
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    snooze_pack_rest_exit(&mut world, SLOT);
    assert_eq!(world.log.first().map(String::as_str), Some("leave_rest"));
    assert_eq!(world.calls("clear_forced_camera").len(), 1);
    let mut world = fresh();
    snooze_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    world.set("update_rest", 1);
    snooze_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), SNOOZE_PACK_SLEEP);
}

// ---- the ids ------------------------------------------------------------------------------------

#[test]
fn the_four_states_have_their_ids() {
    assert_eq!(ids::SNOOZE_PACK_SLEEP, PlayerStateId(0x16F));
    assert_eq!(ids::SNOOZE_PACK_CRAWL, PlayerStateId(0x170));
    assert_eq!(ids::SNOOZE_PACK_ENTER, PlayerStateId(0x171));
    assert_eq!(ids::SNOOZE_PACK_LEAVE, PlayerStateId(0x172));
}
