//! Unit tests of the water's surface: the four state tables' pointers, and the decisions the oracle
//! cannot see (a stub answers every call alike): which of two calls of one service was made, in
//! which order, and with what.

use super::world::{SLOT, SwimWorld};
use super::*;
use crate::actors::player::{StateClass, StateRow};

type Hook = StateHook<SwimWorld>;

const PLUNGE: i32 = 0x4C;

/// A world in the water whose state table marks the states under the water (the plunge, the
/// drowning, the dive) and the surface's own as the water's.
fn fresh() -> SwimWorld {
    let mut world = SwimWorld::new();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: StateClass(0),
            traits: StateTraits(match id {
                0x4C | 0x54 | 0x0F | 0x2B => StateTraits::UNDERWATER.0 | StateTraits::IN_WATER.0,
                0x2D | 0x2E => StateTraits::IN_WATER.0,
                _ => 0,
            }),
        })
        .collect();
    world.water = true;
    world.drone_look = PlayerStateId(0xBB);
    world.after_rest = PlayerStateId(0x42);
    world
}

/// The state the last `set_state` asked for.
fn asked(world: &SwimWorld) -> i32 {
    let line = world
        .calls("set_state")
        .last()
        .copied()
        .expect("a state was asked for");
    line.trim_start_matches("set_state ")
        .parse()
        .expect("a number")
}

/// Makes the animation's timer pass a point (the timer was `from`, now `to`).
fn pass(world: &mut SwimWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

fn position(world: &SwimWorld, name: &str) -> usize {
    world
        .log
        .iter()
        .position(|line| line.starts_with(name))
        .unwrap_or_else(|| panic!("{name} was not called: {:?}", world.log))
}

fn previous(world: &mut SwimWorld, state: i32) {
    world.me().state.previous = PlayerStateId(state);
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
fn tread_table_names_its_four_hooks() {
    names_the_four(
        tread_hook::<SwimWorld>,
        tread_exit::<SwimWorld>,
        tread_enter::<SwimWorld>,
        tread_update::<SwimWorld>,
        answer_interrupt_hook::<SwimWorld>,
    );
}

#[test]
fn paddle_table_names_its_four_hooks() {
    names_the_four(
        paddle_hook::<SwimWorld>,
        paddle_exit::<SwimWorld>,
        paddle_enter::<SwimWorld>,
        paddle_update::<SwimWorld>,
        answer_interrupt_hook::<SwimWorld>,
    );
}

#[test]
fn rest_table_names_its_four_hooks() {
    names_the_four(
        swim_rest_hook::<SwimWorld>,
        swim_rest_exit::<SwimWorld>,
        swim_rest_enter::<SwimWorld>,
        swim_rest_update::<SwimWorld>,
        answer_interrupt_hook::<SwimWorld>,
    );
}

#[test]
fn drone_table_names_its_four_hooks() {
    names_the_four(
        swim_drone_hook::<SwimWorld>,
        swim_drone_exit::<SwimWorld>,
        swim_drone_enter::<SwimWorld>,
        swim_drone_update::<SwimWorld>,
        swim_drone_interrupt::<SwimWorld>,
    );
    assert!(!std::ptr::fn_addr_eq(
        swim_drone_interrupt::<SwimWorld> as Hook,
        answer_interrupt_hook::<SwimWorld> as Hook
    ));
}

// ---- the helpers ----------------------------------------------------------------------------

#[test]
fn the_dive_is_banjos_when_the_pair_is_apart() {
    let mut world = fresh();
    assert_eq!(dive_state(&mut world, SLOT), SURFACE_DIVE);
    world.apart = true;
    assert_eq!(dive_state(&mut world, SLOT), BANJO_DIVE);
    assert_ne!(SURFACE_DIVE, BANJO_DIVE);
}

#[test]
fn no_bubble_without_water() {
    let mut world = fresh();
    spawn_breath_bubble(&mut world, SLOT);
    assert!(world.log.is_empty());
}

#[test]
fn the_bubble_comes_from_the_mouth_or_the_beak_and_starts_downwards() {
    let mut world = fresh();
    world.water_found = true;
    let mut seen = [false; 2];
    for _ in 0..40 {
        world.log.clear();
        spawn_breath_bubble(&mut world, SLOT);
        let point = world.calls("model_point");
        assert_eq!(point.len(), 1);
        seen[usize::from(point[0] == "model_point 2")] = true;
        assert!(position(&world, "model_point") < position(&world, "bubbles"));
        assert!(position(&world, "bubbles") < position(&world, "velocity_box"));
        assert!(position(&world, "velocity_box") < position(&world, "start_emitter"));
        assert!(world.log.iter().any(|l| l.ends_with(" 0")), "half size 0");
        assert_eq!(
            world.calls("velocity_box"),
            ["velocity_box 7 [-60, -100, -60] [60, 0, 60]"]
        );
        assert_eq!(world.calls("start_emitter"), ["start_emitter 7 1"]);
    }
    assert_eq!(seen, [true, true], "both points come up");
}

#[test]
fn the_tread_cycle_steps_and_wraps_at_ten() {
    let mut world = fresh();
    world.table = [10, 11, 12, 13, 14, 15, 16, 17, 18, 19];
    for (at, wanted) in [(0u32, 10i16), (3, 13), (9, 19)] {
        set_scratch_word(&mut world, SLOT, 0, at);
        step_tread_animation(&mut world, SLOT);
        assert_eq!(
            world.me().animation.controller_mut().animation_index(),
            wanted
        );
        assert_eq!(scratch_word(&world, SLOT, 0), (at + 1) % 10);
    }
}

#[test]
fn a_running_tread_animation_is_not_restarted() {
    let mut world = fresh();
    world.table = [5; 10];
    let controller = world.me().animation.controller_mut();
    controller.set_animation_index(5);
    controller.start();
    pass(&mut world, 0.0, 0.7);
    step_tread_animation(&mut world, SLOT);
    // the start was not moved to the timer, so the timer is untouched by a restart
    assert!((world.me().animation.controller_mut().animation_timer() - 0.7).abs() < 1e-6);
    assert_eq!(scratch_word(&world, SLOT, 0), 1);
}

#[test]
fn the_paddle_speed_is_zero_centred_and_mapped_otherwise() {
    let mut world = fresh();
    world.me().stick.zones.zone = StickZone::Dead;
    world.me().stick.zones.position = 0.9;
    set_paddle_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed, 0.0);
    world.me().stick.zones.zone = StickZone::First;
    world.me().stick.zones.position = 0.5;
    set_paddle_speed(&mut world, SLOT);
    assert!((world.me().physics.target_speed - 165.0).abs() < 1e-4);
    world.me().stick.zones.zone = StickZone::Third;
    world.me().stick.zones.position = 1.0;
    set_paddle_speed(&mut world, SLOT);
    assert!((world.me().physics.target_speed - 300.0).abs() < 1e-4);
}

#[test]
fn entering_the_water_from_the_land_sets_it_up() {
    let mut world = fresh();
    previous(&mut world, 1);
    enter_water(&mut world, SLOT);
    assert_eq!(world.me().physics.gravity, 100.0);
    assert!((world.me().physics.terminal_velocity - 133.33).abs() < 1e-3);
    assert_eq!(world.me().stick.zones.upper[0], 0.03);
    assert_eq!(world.me().stick.zones.upper[1], 1.0);
    assert_eq!(world.log, ["collision_mode 3"]);
    world.apart = true;
    world.backpack_free = true;
    world.log.clear();
    enter_water(&mut world, SLOT);
    assert_eq!(world.log, ["collision_mode 3", "backpack 4"]);
    world.backpack_free = false;
    world.log.clear();
    enter_water(&mut world, SLOT);
    assert_eq!(world.log, ["collision_mode 3"]);
}

#[test]
fn entering_from_the_water_changes_nothing() {
    let mut world = fresh();
    previous(&mut world, 0x2D);
    enter_water(&mut world, SLOT);
    assert!(world.log.is_empty());
    assert_eq!(world.me().physics.gravity, 0.0);
}

#[test]
fn leaving_the_water_puts_it_back_in_order() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    leave_water(&mut world, SLOT);
    assert_eq!(
        world.log,
        [
            "reset_terminal_velocity",
            "reset_gravity",
            "collision_mode 1"
        ]
    );
    assert_eq!(world.me().stick.zones.upper, [0.12, 0.2, 0.5, 0.75, 1.0]);
    world.apart = true;
    world.backpack_free = true;
    world.log.clear();
    leave_water(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("backpack 3"));
}

#[test]
fn leaving_to_the_water_changes_nothing() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(0x2E);
    leave_water(&mut world, SLOT);
    assert!(world.log.is_empty());
}

// ---- treading -------------------------------------------------------------------------------

#[test]
fn entering_the_tread_from_the_plunge_is_silent_and_restarts_with_a_long_blend() {
    let mut world = fresh();
    previous(&mut world, PLUNGE);
    world.air = 0.5;
    world
        .me()
        .animation
        .controller_mut()
        .set_animation_index(0x57);
    tread_enter(&mut world, SLOT);
    assert!(world.calls("voice_volume").is_empty());
    assert_eq!(world.calls("dive_cooldown"), ["dive_cooldown 0.7"]);
    assert_eq!(world.calls("set_modes"), ["set_modes 1 3 3 2"]);
    assert_eq!(world.calls("force_camera"), ["force_camera 8"]);
    assert_eq!(
        world.me().animation.controller_mut().animation_index(),
        0x57
    );
    assert_eq!(world.me().physics.target_speed, 0.0);
}

#[test]
fn surfacing_after_a_drowning_is_loud_and_otherwise_by_the_air() {
    let mut world = fresh();
    previous(&mut world, 0x54);
    tread_enter(&mut world, SLOT);
    assert_eq!(world.calls("voice_volume"), ["voice_volume 1121 1 30000"]);
    for (air, volume) in [(1.0f32, 8000), (0.0, 30000), (0.5, 19000)] {
        let mut world = fresh();
        previous(&mut world, 0x0F);
        world.air = air;
        tread_enter(&mut world, SLOT);
        assert_eq!(
            world.calls("voice_volume"),
            [format!("voice_volume 1121 1 {volume}")]
        );
        assert_eq!(world.calls("dive_cooldown").len(), 1);
    }
}

#[test]
fn coming_from_the_land_has_no_voice_and_no_cooldown() {
    let mut world = fresh();
    previous(&mut world, 1);
    tread_enter(&mut world, SLOT);
    assert!(world.calls("voice_volume").is_empty());
    assert!(world.calls("dive_cooldown").is_empty());
    assert_eq!(scratch_word(&world, SLOT, 0), 0);
}

#[test]
fn the_tread_update_without_a_cause_asks_for_no_state() {
    let mut world = fresh();
    world.masked = 1;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0);
    assert!(world.calls("ripple").is_empty());
    assert!(world.calls("model_point").is_empty());
}

#[test]
fn a_ripple_and_a_bubble_each_draw_on_their_own() {
    let mut world = fresh();
    world.masked = 0;
    world.water_found = true;
    let mut ripples = 0;
    let mut bubbles = 0;
    for _ in 0..200 {
        world.log.clear();
        tread_update(&mut world, SLOT);
        assert_eq!(world.calls("masked 7").len(), 2);
        ripples += world.calls("ripple 1").len();
        bubbles += world.calls("start_emitter").len();
    }
    assert!((60..140).contains(&ripples), "{ripples}");
    assert!((60..140).contains(&bubbles), "{bubbles}");
}

#[test]
fn the_tread_voice_and_step_come_at_their_points() {
    let mut world = fresh();
    world.masked = 1;
    world.table = [20; 10];
    pass(&mut world, 0.0, 0.02);
    tread_update(&mut world, SLOT);
    assert_eq!(world.calls("voice_random"), ["voice_random 1135"]);
    assert_eq!(scratch_word(&world, SLOT, 0), 0);
    pass(&mut world, 0.4, 0.45);
    tread_update(&mut world, SLOT);
    assert_eq!(scratch_word(&world, SLOT, 0), 1);
}

#[test]
fn the_tread_update_picks_the_last_cause_that_holds() {
    let mut world = fresh();
    world.masked = 1;
    world.me().stick.zones.zone = StickZone::First;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x2E);
    world.water = false;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 1);
    world.water = true;
    world.first_person = true;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0xBB);
    world.wants_dive = true;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x30);
    world.apart = true;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), BANJO_DIVE.0);
    world.clamped = true;
    world.a_pressed = true;
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 5);
    world.me().flags.set(PlayerFlagId(0x14));
    tread_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x0D);
}

#[test]
fn the_jump_needs_both_the_clamp_and_the_press() {
    for (clamped, pressed) in [(true, false), (false, true)] {
        let mut world = fresh();
        world.masked = 1;
        world.clamped = clamped;
        world.a_pressed = pressed;
        tread_update(&mut world, SLOT);
        assert_eq!(asked(&world), 0);
    }
}

#[test]
fn either_time_up_flag_hands_over() {
    for flag in [0x06, 0x14] {
        let mut world = fresh();
        world.masked = 1;
        world.me().flags.set(PlayerFlagId(flag));
        tread_update(&mut world, SLOT);
        assert_eq!(asked(&world), 0x0D);
    }
}

#[test]
fn the_tread_exit_leaves_the_water_then_the_camera() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    tread_exit(&mut world, SLOT);
    assert!(position(&world, "collision_mode") < position(&world, "clear_camera"));
}

// ---- paddling -------------------------------------------------------------------------------

#[test]
fn the_paddle_enter_sets_modes_and_ranges() {
    let mut world = fresh();
    previous(&mut world, 0x2D);
    paddle_enter(&mut world, SLOT);
    assert_eq!(
        world.me().animation.controller_mut().animation_index(),
        0x39
    );
    assert_eq!(world.calls("physics_mode"), ["physics_mode 2"]);
}

#[test]
fn the_paddle_splashes_and_strokes_come_at_their_points() {
    for (from, to, expected) in [
        (0.3, 0.4, "splash 1"),
        (0.8, 0.9, "splash 0"),
        (0.1, 0.25, "voice_pitch 1036 0.9 1.1"),
        (0.6, 0.75, "voice_pitch 1036 0.9 1.1"),
    ] {
        let mut world = fresh();
        world.me().stick.zones.zone = StickZone::First;
        pass(&mut world, from, to);
        paddle_update(&mut world, SLOT);
        assert_eq!(world.calls(expected.split(' ').next().unwrap()), [expected]);
    }
}

#[test]
fn the_paddle_update_picks_the_last_cause_that_holds() {
    let mut world = fresh();
    world.me().stick.zones.zone = StickZone::First;
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0);
    world.me().stick.zones.zone = StickZone::Dead;
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x2D);
    world.water = false;
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 1);
    world.water = true;
    world.wants_dive = true;
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x30);
    world.clamped = true;
    world.a_pressed = true;
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 5);
    world.me().flags.set(PlayerFlagId(6));
    paddle_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x0D);
}

#[test]
fn the_paddle_dives_by_a_ceiling_contact_with_the_water_far_above() {
    for (case, (normal_y, depth, can_dive, contact, dives)) in [
        (-0.8, 100.0, true, true, true),
        (-0.8, 90.0, true, true, false),
        (-0.8, 90.5, true, true, true),
        (-0.7, 100.0, true, true, false),
        (-0.6, 100.0, true, true, false),
        (-0.8, 100.0, false, true, false),
        (-0.8, 100.0, true, false, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut world = fresh();
        world.me().stick.zones.zone = StickZone::First;
        world.has_contact = contact;
        world.can_dive = can_dive;
        world.normal = Vec3::new(0.0, normal_y, 0.0);
        world.water_height = 50.0 + depth;
        world.height = 50.0;
        paddle_update(&mut world, SLOT);
        assert_eq!(asked(&world) == 0x30, dives, "case {case}");
    }
}

#[test]
fn the_paddle_exit_leaves_the_water() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    paddle_exit(&mut world, SLOT);
    assert_eq!(world.calls("collision_mode"), ["collision_mode 1"]);
}

// ---- rest and drone -------------------------------------------------------------------------

#[test]
fn the_rest_wraps_the_shared_rest_in_the_water() {
    let mut world = fresh();
    previous(&mut world, 1);
    swim_rest_enter(&mut world, SLOT);
    assert!(position(&world, "collision_mode") < position(&world, "enter_rest"));
    world.log.clear();
    world.me().state.next = PlayerStateId(1);
    swim_rest_exit(&mut world, SLOT);
    assert!(position(&world, "leave_rest") < position(&world, "collision_mode"));
}

#[test]
fn the_rest_hands_on_when_it_is_over() {
    let mut world = fresh();
    swim_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0);
    world.rest_done = true;
    swim_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0x42);
}

#[test]
fn the_drone_wraps_the_shared_drone_in_the_water() {
    let mut world = fresh();
    previous(&mut world, 1);
    swim_drone_enter(&mut world, SLOT);
    assert!(position(&world, "collision_mode") < position(&world, "drone_enter"));
    world.log.clear();
    world.me().state.next = PlayerStateId(1);
    swim_drone_exit(&mut world, SLOT);
    assert!(position(&world, "drone_exit") < position(&world, "collision_mode"));
}

#[test]
fn the_drone_update_runs_the_drone_and_leaves_on_a_look_at_land() {
    let mut world = fresh();
    swim_drone_update(&mut world, SLOT);
    assert_eq!(asked(&world), 0);
    assert_eq!(world.calls("drone_update").len(), 1);
    world.looks_on_land = true;
    swim_drone_update(&mut world, SLOT);
    assert_eq!(asked(&world), 1);
    assert_eq!(world.calls("drone_update").len(), 2);
    assert!(position(&world, "drone_update") < position(&world, "set_state"));
}

#[test]
fn the_decisions_read_the_playing_animation_not_the_set_index() {
    let mut world = fresh();
    previous(&mut world, 1);
    world.table = [5; 10];
    // the index is set but nothing started: the playing animation is another one
    world.me().animation.controller_mut().set_animation_index(5);
    pass(&mut world, 0.0, 0.7);
    step_tread_animation(&mut world, SLOT);
    assert_eq!(world.me().animation.controller_mut().animation_id(), 5);
    paddle_enter(&mut world, SLOT);
    assert_eq!(world.me().animation.controller_mut().animation_id(), 0x39);
}

#[test]
fn the_interrupt_hooks_forward_to_their_owners() {
    let mut world = fresh();
    answer_interrupt_hook(&mut world, SLOT);
    assert_eq!(world.log, ["answer"]);
    world.log.clear();
    swim_drone_interrupt(&mut world, SLOT);
    assert_eq!(world.log, ["drone_interrupt"]);
}
