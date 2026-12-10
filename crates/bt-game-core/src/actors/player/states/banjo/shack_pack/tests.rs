//! Unit tests of the shack's states: the seven state tables' pointers, and the decisions the oracle
//! cannot see (a stub answers every call alike): which of two calls of one service was made, with
//! what, and the boundaries of the draw and of the backpack's states.

use super::world::{SLOT, ShackWorld};
use super::*;
use crate::actors::player::{StateRow, StateTraits};
use bt_render::animation::controller::PlaybackType;

type Hook = StateHook<ShackWorld>;

/// A world with a state table in which the shack's states are class 19, and one saved stick zone to
/// pop.
fn fresh() -> ShackWorld {
    let mut world = ShackWorld::new();
    world.me().stick.push_zones();
    world.players.state_table = (0..0x170)
        .map(|id| StateRow {
            id,
            class: if matches!(id, 0x5E | 0x5F | 0x16A..=0x16E) {
                SHACK_CLASS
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
        shack_pack_enter_hook::<ShackWorld>,
        shack_pack_enter_exit::<ShackWorld>,
        shack_pack_enter_enter::<ShackWorld>,
        shack_pack_enter_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_getting_out_names_its_four() {
    names_the_four(
        shack_pack_leave_hook::<ShackWorld>,
        leave_shack_pack_session::<ShackWorld>,
        shack_pack_leave_enter::<ShackWorld>,
        shack_pack_leave_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_jump_names_its_four() {
    names_the_four(
        shack_pack_jump_hook::<ShackWorld>,
        shack_pack_jump_exit::<ShackWorld>,
        shack_pack_jump_enter::<ShackWorld>,
        shack_pack_jump_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_walk_names_its_four() {
    names_the_four(
        shack_pack_walk_hook::<ShackWorld>,
        leave_shack_pack_session::<ShackWorld>,
        shack_pack_walk_enter::<ShackWorld>,
        shack_pack_walk_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_drone_names_its_four() {
    names_the_four(
        shack_pack_drone_hook::<ShackWorld>,
        shack_pack_drone_exit::<ShackWorld>,
        shack_pack_drone_enter::<ShackWorld>,
        shack_pack_drone_update::<ShackWorld>,
        kazooie_drone_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_rest_names_its_four() {
    names_the_four(
        shack_pack_rest_hook::<ShackWorld>,
        shack_pack_rest_exit::<ShackWorld>,
        shack_pack_rest_enter::<ShackWorld>,
        shack_pack_rest_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_table_of_the_standing_names_its_four() {
    names_the_four(
        shack_pack_idle_hook::<ShackWorld>,
        leave_shack_pack_session::<ShackWorld>,
        shack_pack_idle_enter::<ShackWorld>,
        shack_pack_idle_update::<ShackWorld>,
        kazooie_interrupt::<ShackWorld>,
    );
}

#[test]
fn the_default_and_the_drone_interrupt_hooks_differ() {
    let normal: Hook = kazooie_interrupt::<ShackWorld>;
    let drone: Hook = kazooie_drone_interrupt::<ShackWorld>;
    assert!(!std::ptr::fn_addr_eq(normal, drone));
}

// ---- the buttons ------------------------------------------------------------------------------

#[test]
fn no_button_leaves_the_state_as_it_was() {
    let mut world = fresh();
    let next = shack_button_state(&mut world, SLOT, PlayerStateId(0x16C));
    assert_eq!(next, PlayerStateId(0x16C));
}

#[test]
fn each_button_asks_for_its_state_and_the_last_that_holds_wins() {
    let mut world = fresh();
    press(&mut world, "button_pressed", ControllerButton::A);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId::NONE),
        SHACK_PACK_JUMP
    );
    world.set("slip_requested", 1);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId::NONE),
        SLIDE
    );
    world.set("will_take_fall_damage", 1);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId::NONE),
        FALL_DAMAGE
    );
    press(&mut world, "button_released", ControllerButton::Z);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId::NONE),
        SHACK_PACK_LEAVE
    );
}

#[test]
fn only_the_released_button_leaves_when_nothing_else_asks() {
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::Z);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId(0x16D)),
        SHACK_PACK_LEAVE
    );
    let mut world = fresh();
    world.set("slip_requested", 1);
    assert_eq!(
        shack_button_state(&mut world, SLOT, PlayerStateId(0x16D)),
        SLIDE
    );
}

#[test]
fn the_move_state_walks_when_the_stick_is_out_and_the_buttons_override() {
    let mut world = fresh();
    assert_eq!(
        shack_move_state(&mut world, SLOT, PlayerStateId::NONE),
        PlayerStateId::NONE
    );
    stick_out_to(&mut world, 0.5);
    assert_eq!(
        shack_move_state(&mut world, SLOT, PlayerStateId::NONE),
        SHACK_PACK_WALK
    );
    press(&mut world, "button_pressed", ControllerButton::A);
    assert_eq!(
        shack_move_state(&mut world, SLOT, PlayerStateId::NONE),
        SHACK_PACK_JUMP
    );
}

#[test]
fn the_walk_speed_is_none_in_the_dead_zone_and_the_stick_s_place_between_30_and_300() {
    let mut world = fresh();
    world.me().physics.set_target_speed(9.0);
    shack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    stick_out_to(&mut world, 0.5);
    shack_walk_speed(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), lerp(0.5, 30.0, 300.0));
}

// ---- the session ------------------------------------------------------------------------------

#[test]
fn leaving_into_a_shack_state_keeps_the_backpack_at_5() {
    let mut world = fresh();
    world.me().state.next = SHACK_PACK_IDLE;
    world.set("backpack_state", 1);
    leave_shack_pack_session(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(5,)"]
    );
    assert!(world.calls("set_pack_shown").is_empty());
    assert!(world.calls("reset_collision_size").is_empty());
    assert_eq!(world.me().stick.saved_count, 1);
    let mut world = fresh();
    world.me().state.next = SHACK_PACK_IDLE;
    world.set("backpack_state", 5);
    leave_shack_pack_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_state").is_empty());
}

#[test]
fn leaving_for_good_shows_the_pack_animates_the_way_out_and_gives_the_zones_back() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    world.me().state.current = SHACK_PACK_WALK;
    world.set("backpack_state", 5);
    leave_shack_pack_session(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(1,)"]);
    assert_eq!(world.calls("evaluate_player_animation").len(), 1);
    assert_eq!(world.calls("reset_collision_size").len(), 1);
    assert_eq!(world.me().stick.saved_count, 0);
    assert_eq!(world.me().animation.controller().animation_id(), 0x6F);
}

#[test]
fn getting_out_does_not_animate_the_way_out_again_and_a_backpack_at_1_stays() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    world.me().state.current = SHACK_PACK_LEAVE;
    world.set("backpack_state", 1);
    leave_shack_pack_session(&mut world, SLOT);
    assert!(world.calls("set_backpack_state").is_empty());
    assert!(world.calls("evaluate_player_animation").is_empty());
    assert_eq!(world.calls("reset_collision_size").len(), 1);
}

#[test]
fn entering_from_a_shack_state_changes_nothing() {
    let mut world = fresh();
    world.me().state.previous = SHACK_PACK_IDLE;
    enter_shack_pack_session(&mut world, SLOT);
    assert!(world.log.is_empty());
}

#[test]
fn entering_from_another_state_sets_the_backpack_hides_the_pack_and_sizes_the_collision() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    enter_shack_pack_session(&mut world, SLOT);
    assert_eq!(
        world.log,
        [
            "set_backpack_state(5,)",
            "set_pack_shown(0,)",
            "set_collision_size(53.0, 25.0)",
            "set_probe_top(53.0,)"
        ]
    );
    assert_eq!(world.me().stick.saved_count, 2);
    assert_eq!(world.me().stick.zones.upper[0], 0.12);
    assert_eq!(world.me().stick.zones.upper[1], 1.0);
}

// ---- getting in ------------------------------------------------------------------------------

#[test]
fn getting_in_exits_by_the_session_when_inside_and_by_the_pack_when_not() {
    let mut world = fresh();
    world.me().scratch.set_byte(INSIDE, 1);
    world.me().state.next = PlayerStateId(1);
    world.set("backpack_state", 5);
    shack_pack_enter_exit(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("reset_collision_size").len(), 1);
    let mut world = fresh();
    world.set("backpack_state", 5);
    shack_pack_enter_exit(&mut world, SLOT);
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
    shack_pack_enter_exit(&mut world, SLOT);
    assert_eq!(world.log, ["backpack_state"]);
}

#[test]
fn getting_in_starts_outside_with_intent_5_off() {
    let mut world = fresh();
    world.me().scratch.set_byte(INSIDE, 1);
    shack_pack_enter_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(INSIDE), 0);
    assert_eq!(world.calls("enable_intent").len(), 1);
    assert!(world.calls("enable_intent")[0].contains("false"));
}

#[test]
fn getting_in_goes_inside_at_the_mark_and_stands_when_the_animation_stops() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    pass(&mut world, 0.1, 0.2);
    shack_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(INSIDE), 1);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(5,)"]
    );
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    stop_animation(&mut world);
    shack_pack_enter_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_IDLE);
    assert!(world.calls("play_sound_plain").is_empty());
}

#[test]
fn getting_in_plays_its_sound_at_0_31() {
    let mut world = fresh();
    pass(&mut world, 0.3, 0.32);
    shack_pack_enter_update(&mut world, SLOT);
    assert_eq!(world.calls("play_sound_plain").len(), 1);
    assert_eq!(world.me().scratch.byte(INSIDE), 0);
}

// ---- getting out -----------------------------------------------------------------------------

#[test]
fn getting_out_sounds_the_steps_at_0_29_and_0_74() {
    let mut world = fresh();
    pass(&mut world, 0.28, 0.3);
    shack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice_random").len(), 1);
    assert!(world.calls("play_voice_random")[0].contains("1411"));
    let mut world = fresh();
    pass(&mut world, 0.7, 0.75);
    shack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.calls("play_voice_random").len(), 1);
    assert!(world.calls("play_voice_random")[0].contains("1412"));
}

#[test]
fn getting_out_shows_the_pack_at_the_mark_and_slides_when_the_animation_stops() {
    let mut world = fresh();
    pass(&mut world, 0.6, 0.7);
    shack_pack_leave_update(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(1,)"]
    );
    assert_eq!(world.calls("set_pack_shown"), ["set_pack_shown(1,)"]);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    stop_animation(&mut world);
    shack_pack_leave_update(&mut world, SLOT);
    assert_eq!(asked(&world), SLIDE);
}

#[test]
fn getting_out_pushes_up_at_0_1351() {
    let mut world = fresh();
    pass(&mut world, 0.1, 0.14);
    shack_pack_leave_update(&mut world, SLOT);
    assert_eq!(world.me().physics.vertical_velocity(), 600.0);
}

#[test]
fn getting_out_enters_the_session_and_stands_still() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    world.me().physics.set_target_speed(5.0);
    shack_pack_leave_enter(&mut world, SLOT);
    assert_eq!(
        world.calls("set_backpack_state"),
        ["set_backpack_state(5,)"]
    );
    assert_eq!(world.me().physics.target_speed(), 0.0);
    assert_eq!(world.me().animation.controller().animation_id(), 0x295);
}

// ---- the jump --------------------------------------------------------------------------------

#[test]
fn a_phase_is_stored_in_byte_0_and_each_one_does_its_own_work() {
    let mut world = fresh();
    world.me().scratch.words[LANDED] = 5;
    set_shack_jump_phase(&mut world, SLOT, ShackJumpPhase::Rise);
    assert_eq!(world.me().scratch.byte(PHASE), 1);
    assert_eq!(world.me().scratch.words[LANDED], 0);
    assert_eq!(world.me().physics.vertical_velocity(), 610.0);
    assert_eq!(world.me().animation.controller().animation_id(), 0x294);
    assert_eq!(world.calls("play_voice_with_volume").len(), 1);
    assert!(world.calls("reset_gravity").is_empty());

    let mut world = fresh();
    set_shack_jump_phase(&mut world, SLOT, ShackJumpPhase::Leave);
    assert_eq!(world.me().scratch.byte(PHASE), 0);
    assert_eq!(world.calls("reset_gravity").len(), 1);

    for (phase, byte) in [(ShackJumpPhase::Fall, 2), (ShackJumpPhase::Land, 3)] {
        let mut world = fresh();
        set_shack_jump_phase(&mut world, SLOT, phase);
        assert_eq!(world.me().scratch.byte(PHASE), byte);
        assert!(world.log.is_empty());
    }
}

#[test]
fn the_fall_and_the_landing_end_the_animation_at_their_own_marks() {
    let mut world = fresh();
    set_shack_jump_phase(&mut world, SLOT, ShackJumpPhase::Fall);
    let fall = world.me().animation.controller().subrange().1;
    let mut world = fresh();
    set_shack_jump_phase(&mut world, SLOT, ShackJumpPhase::Land);
    let land = world.me().animation.controller().subrange().1;
    assert_eq!(fall, 0.81);
    assert_eq!(land, 1.0);
}

#[test]
fn a_phase_byte_beyond_the_four_is_none() {
    assert_eq!(ShackJumpPhase::from_byte(0), Some(ShackJumpPhase::Leave));
    assert_eq!(ShackJumpPhase::from_byte(3), Some(ShackJumpPhase::Land));
    assert_eq!(ShackJumpPhase::from_byte(4), None);
    assert_eq!(ShackJumpPhase::from_byte(255), None);
}

#[test]
fn the_jump_leaves_by_phase_0_and_the_session() {
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    world.me().scratch.set_byte(PHASE, 2);
    shack_pack_jump_exit(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 0);
    assert_eq!(world.calls("reset_gravity").len(), 1);
    assert_eq!(world.calls("reset_collision_size").len(), 1);
}

#[test]
fn the_jump_starts_at_phase_1_after_the_session() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    world.me().scratch.set_byte(PHASE, 3);
    shack_pack_jump_enter(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 1);
    assert_eq!(world.calls("set_collision_size").len(), 1);
}

#[test]
fn the_jump_cuts_off_when_a_is_let_go_while_rising() {
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::A);
    world.me().physics.set_vertical_velocity(1.0);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.calls("reset_gravity").len(), 1);
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::A);
    world.me().physics.set_vertical_velocity(0.0);
    shack_pack_jump_update(&mut world, SLOT);
    assert!(world.calls("reset_gravity").is_empty());
}

#[test]
fn the_rise_ends_into_the_fall_and_the_landing_by_its_own_marks() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 1);
    stop_animation(&mut world);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 2);
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 1);
    world.set("about_to_land", 0x5A);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 3);
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 1);
    world.set("about_to_land", 0x5B);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 1);
}

#[test]
fn the_fall_lands_by_its_own_mark_and_stays_otherwise() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 2);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 2);
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 2);
    world.set("about_to_land", 0x5A);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 3);
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 2);
    world.set("about_to_land", 0x5B);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.me().scratch.byte(PHASE), 2);
}

#[test]
fn landed_the_footsteps_come_once_and_the_stand_when_the_animation_stops() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 3);
    world.set("is_stable", 1);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.calls("refresh_footsteps").len(), 1);
    assert_eq!(world.me().scratch.words[LANDED], 1);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(world.calls("refresh_footsteps").len(), 1);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    stop_animation(&mut world);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_IDLE);
}

#[test]
fn landed_but_not_stable_nothing_happens_and_the_fall_s_damage_overrides() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 3);
    stop_animation(&mut world);
    shack_pack_jump_update(&mut world, SLOT);
    assert!(world.calls("refresh_footsteps").is_empty());
    assert_eq!(asked(&world), PlayerStateId::NONE);
    world.set("will_take_fall_damage", 1);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(asked(&world), FALL_DAMAGE);
}

#[test]
fn landed_with_a_button_the_speed_is_not_stopped() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 3);
    world.set("is_stable", 1);
    world.me().physics.set_target_speed(7.0);
    press(&mut world, "button_pressed", ControllerButton::A);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_JUMP);
    assert_eq!(world.me().physics.target_speed(), 7.0);
}

#[test]
fn a_phase_outside_the_four_changes_nothing() {
    let mut world = fresh();
    world.me().scratch.set_byte(PHASE, 9);
    world.set("is_stable", 1);
    shack_pack_jump_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    assert_eq!(world.me().scratch.byte(PHASE), 9);
}

// ---- the walk and the stand ------------------------------------------------------------------

#[test]
fn the_walk_s_stride_sound_is_chosen_by_one_draw_below_0_5() {
    for (draw, sound) in [(0.49, 0x58A), (0.5, 0x58B), (0.51, 0x58B), (0.0, 0x58A)] {
        let mut world = fresh();
        world.set_float("next_unit", draw);
        pass(&mut world, 0.5, 0.52);
        shack_pack_walk_update(&mut world, SLOT);
        assert_eq!(world.calls("next_unit").len(), 1);
        assert_eq!(
            world.calls("play_voice_with_volume"),
            [format!(
                "play_voice_with_volume{:?}",
                (sound, 1.0f32, 0x1388,)
            )]
        );
    }
}

#[test]
fn off_the_mark_the_walk_makes_no_draw() {
    let mut world = fresh();
    pass(&mut world, 0.3, 0.4);
    shack_pack_walk_update(&mut world, SLOT);
    assert!(world.calls("next_unit").is_empty());
    assert_eq!(
        world.calls("step_at_frame"),
        ["step_at_frame(0.25, 4)", "step_at_frame(0.75, 3)"]
    );
}

#[test]
fn the_walk_stands_when_the_stick_rests_and_the_speed_is_down_to_3() {
    let mut world = fresh();
    world.me().physics.velocity.x = 3.0;
    shack_pack_walk_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_IDLE);
    let mut world = fresh();
    world.me().physics.velocity.x = 3.1;
    shack_pack_walk_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    let mut world = fresh();
    world.me().physics.velocity.x = 0.0;
    stick_out_to(&mut world, 0.5);
    shack_pack_walk_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
}

#[test]
fn the_walk_s_buttons_override_the_stand() {
    let mut world = fresh();
    press(&mut world, "button_released", ControllerButton::Z);
    shack_pack_walk_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_LEAVE);
}

#[test]
fn the_walk_starts_with_its_ranges() {
    let mut world = fresh();
    world.me().state.previous = SHACK_PACK_IDLE;
    shack_pack_walk_enter(&mut world, SLOT);
    let animation = &world.me().animation;
    assert_eq!(animation.duration_min, 0.1);
    assert_eq!(animation.duration_max, 5.0);
    assert_eq!(animation.speed_min, 30.0);
    assert_eq!(animation.speed_max, 300.0);
    assert_eq!(animation.relative_duration_min, 0.8);
    assert_eq!(animation.relative_duration_max, 0.5);
    assert_eq!(animation.duration_scale, 1.0);
    assert!(animation.scales_duration);
}

#[test]
fn the_stand_starts_still_and_takes_what_the_buttons_and_the_stick_ask() {
    let mut world = fresh();
    world.me().state.previous = SHACK_PACK_WALK;
    world.me().physics.set_target_speed(4.0);
    shack_pack_idle_enter(&mut world, SLOT);
    assert_eq!(world.me().physics.target_speed(), 0.0);
    stick_out_to(&mut world, 0.5);
    shack_pack_idle_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_WALK);
}

// ---- the drone and the rest ---------------------------------------------------------------------

#[test]
fn the_drone_wrapper_pairs_its_calls_with_the_session() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    shack_pack_drone_enter(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("drone_enter"));
    assert_eq!(world.calls("set_collision_size").len(), 1);
    shack_pack_drone_update(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("drone_update"));
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    shack_pack_drone_exit(&mut world, SLOT);
    assert_eq!(world.log.first().map(String::as_str), Some("drone_exit"));
    assert_eq!(world.calls("reset_collision_size").len(), 1);
}

#[test]
fn the_rest_wrapper_pairs_its_calls_with_the_session_and_stands_when_it_is_over() {
    let mut world = fresh();
    world.me().state.previous = PlayerStateId(1);
    shack_pack_rest_enter(&mut world, SLOT);
    assert_eq!(world.log.last().map(String::as_str), Some("enter_rest"));
    let mut world = fresh();
    world.me().state.next = PlayerStateId(1);
    shack_pack_rest_exit(&mut world, SLOT);
    assert_eq!(world.log.first().map(String::as_str), Some("leave_rest"));
    assert_eq!(world.calls("reset_collision_size").len(), 1);
    let mut world = fresh();
    shack_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), PlayerStateId::NONE);
    world.set("update_rest", 1);
    shack_pack_rest_update(&mut world, SLOT);
    assert_eq!(asked(&world), SHACK_PACK_IDLE);
}

// ---- the ids ------------------------------------------------------------------------------------

#[test]
fn the_five_states_have_their_ids() {
    assert_eq!(ids::SHACK_PACK_ENTER, PlayerStateId(0x16A));
    assert_eq!(ids::SHACK_PACK_LEAVE, PlayerStateId(0x16B));
    assert_eq!(ids::SHACK_PACK_IDLE, PlayerStateId(0x16C));
    assert_eq!(ids::SHACK_PACK_WALK, PlayerStateId(0x16D));
    assert_eq!(ids::SHACK_PACK_JUMP, PlayerStateId(0x16E));
}
