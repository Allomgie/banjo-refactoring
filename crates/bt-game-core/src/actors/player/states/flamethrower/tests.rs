//! Unit tests of the fire breath: the tables' pointers, the phases and the decisions the oracle's
//! uniform stubs cannot tell apart, and the ray.

use super::super::crouch::Rider;
use super::super::crouch::world::{ClusterWorld, SLOT};
use super::super::kazooie::flamethrower::{
    kazooie_flamethrower_enter, kazooie_flamethrower_exit, kazooie_flamethrower_hook,
    kazooie_flamethrower_update,
};
use super::*;

type Hook = StateHook<ClusterWorld>;

fn is(got: Hook, want: Hook) -> bool {
    std::ptr::fn_addr_eq(got, want)
}

fn asked(world: &ClusterWorld) -> i32 {
    world
        .calls("set_state")
        .last()
        .copied()
        .expect("a state was asked for")
        .trim_start_matches("set_state ")
        .parse()
        .expect("a number")
}

fn pass(world: &mut ClusterWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

fn phase(world: &mut ClusterWorld, rider: Rider, phase: FlamePhase) {
    set_flame_phase(world, SLOT, rider, phase);
    world.log.clear();
}

#[test]
fn the_two_rows_name_their_hooks() {
    assert!(is(
        flamethrower_hook::<ClusterWorld>(StateScript::Exit),
        flamethrower_exit::<ClusterWorld>
    ));
    assert!(is(
        flamethrower_hook::<ClusterWorld>(StateScript::Enter),
        flamethrower_enter::<ClusterWorld>
    ));
    assert!(is(
        flamethrower_hook::<ClusterWorld>(StateScript::Update),
        flamethrower_update::<ClusterWorld>
    ));
    assert!(is(
        kazooie_flamethrower_hook::<ClusterWorld>(StateScript::Exit),
        kazooie_flamethrower_exit::<ClusterWorld>
    ));
    assert!(is(
        kazooie_flamethrower_hook::<ClusterWorld>(StateScript::Enter),
        kazooie_flamethrower_enter::<ClusterWorld>
    ));
    assert!(is(
        kazooie_flamethrower_hook::<ClusterWorld>(StateScript::Update),
        kazooie_flamethrower_update::<ClusterWorld>
    ));
    assert!(is(
        flamethrower_hook::<ClusterWorld>(StateScript::Interrupt),
        kazooie_flamethrower_hook::<ClusterWorld>(StateScript::Interrupt)
    ));
    assert!(!is(
        flamethrower_hook::<ClusterWorld>(StateScript::Interrupt),
        flamethrower_update::<ClusterWorld>
    ));
}

#[test]
fn the_ray_is_the_position_plus_a_length_along_the_aim_and_a_height() {
    crate::world::mesh_fx::water::test_support::install_test_sine_table();
    let mut world = ClusterWorld::new();
    world.me().position.set(&Vec3::new(10.0, 20.0, 30.0));
    for (source, length, height) in [
        (FlameRaySource::Pair, 40.0, 94.0),
        (FlameRaySource::Kazooie, 17.0, 57.0),
    ] {
        let (origin, direction) = flame_ray_of(&world, SLOT, source);
        let norm =
            (direction.x * direction.x + direction.y * direction.y + direction.z * direction.z)
                .sqrt();
        assert!((norm - 1.0).abs() < 1e-5);
        assert!((origin.x - (10.0 + direction.x * length)).abs() < 1e-3);
        assert!((origin.y - (20.0 + direction.y * length + height)).abs() < 1e-3);
        assert!((origin.z - (30.0 + direction.z * length)).abs() < 1e-3);
    }
}

#[test]
fn the_enter_winds_up_with_the_riders_own_extras() {
    let mut world = ClusterWorld::new();
    world.learned = vec![AbilityId(0x32)];
    flamethrower_enter(&mut world, SLOT);
    assert_eq!(world.calls("squawk").len(), 1);
    assert_eq!(
        world.calls("start_flamethrower"),
        ["start_flamethrower Pair"]
    );
    assert_eq!(world.me().step_timers.get(CHAIN_TIMER), 0.24);
    let mut world = ClusterWorld::new();
    world.learned = vec![AbilityId(0x32)];
    kazooie_flamethrower_enter(&mut world, SLOT);
    assert!(world.calls("squawk").is_empty());
    assert_eq!(
        world.calls("start_flamethrower"),
        ["start_flamethrower Kazooie"]
    );
    assert_eq!(world.me().step_timers.get(CHAIN_TIMER), 0.0);
    let mut world = ClusterWorld::new();
    flamethrower_enter(&mut world, SLOT);
    assert_eq!(world.me().step_timers.get(CHAIN_TIMER), 0.0);
}

#[test]
fn the_pair_may_chain_into_the_bash_only_while_the_timer_runs() {
    let mut world = ClusterWorld::new();
    world.pressed = vec![ControllerButton::B];
    world.me().step_timers.set(CHAIN_TIMER, 0.1);
    update_flame_state(&mut world, SLOT, Rider::Pair);
    assert_eq!(asked(&world), BREEGULL_BASH.0);
    world.me().step_timers.set(CHAIN_TIMER, 0.0);
    update_flame_state(&mut world, SLOT, Rider::Pair);
    assert_eq!(asked(&world), PlayerStateId::NONE.0);
    world.me().step_timers.set(CHAIN_TIMER, 0.1);
    update_flame_state(&mut world, SLOT, Rider::Kazooie);
    assert_eq!(asked(&world), PlayerStateId::NONE.0);
}

#[test]
fn the_wind_up_voices_and_then_holds_at_the_riders_marks() {
    for (rider, voice, hold) in [(Rider::Pair, 0.23, 0.41), (Rider::Kazooie, 0.21, 0.38)] {
        let mut world = ClusterWorld::new();
        phase(&mut world, rider, FlamePhase::WindUp);
        pass(&mut world, voice - 0.02, voice);
        update_flame_state(&mut world, SLOT, rider);
        assert_eq!(world.calls("voice_volume"), ["voice_volume 17823 1 26000"]);
        assert!(world.calls("fire_flamethrower").is_empty());
        pass(&mut world, hold - 0.02, hold);
        update_flame_state(&mut world, SLOT, rider);
        assert_eq!(world.calls("fire_flamethrower").len(), 1);
        assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::Hold.word());
    }
}

#[test]
fn the_hold_ends_only_with_the_timer_run_out_and_b_released() {
    let mut world = ClusterWorld::new();
    phase(&mut world, Rider::Pair, FlamePhase::Hold);
    world.delta = 0.01;
    world.released = vec![ControllerButton::B];
    update_flame_state(&mut world, SLOT, Rider::Pair);
    assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::Hold.word());
    world.delta = 1.0;
    world.released.clear();
    update_flame_state(&mut world, SLOT, Rider::Pair);
    assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::Hold.word());
    world.released = vec![ControllerButton::B];
    update_flame_state(&mut world, SLOT, Rider::Pair);
    assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::Release.word());
    assert_eq!(world.calls("end_flamethrower").len(), 1);
}

#[test]
fn the_release_runs_into_the_wind_down() {
    let mut world = ClusterWorld::new();
    phase(&mut world, Rider::Kazooie, FlamePhase::Release);
    world.delta = 0.01;
    update_flame_state(&mut world, SLOT, Rider::Kazooie);
    assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::Release.word());
    world.delta = 1.0;
    update_flame_state(&mut world, SLOT, Rider::Kazooie);
    assert_eq!(scratch_word(&world, SLOT, 0), FlamePhase::WindDown.word());
}

#[test]
fn the_wind_down_goes_idle_when_stopped_and_to_the_stand_late() {
    for (rider, idle) in [(Rider::Pair, 1), (Rider::Kazooie, 0xBB)] {
        let mut world = ClusterWorld::new();
        phase(&mut world, rider, FlamePhase::WindDown);
        world.stand = PlayerStateId(0x51);
        world.kazooie_stand = PlayerStateId(0x52);
        world
            .me()
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Stopped);
        world
            .me()
            .animation
            .controller_mut()
            .set_animation_timer(0.5);
        update_flame_state(&mut world, SLOT, rider);
        assert_eq!(asked(&world), idle);
        world
            .me()
            .animation
            .controller_mut()
            .set_animation_timer(0.8);
        world.me().animation.controller_mut().set_timer(0.8);
        update_flame_state(&mut world, SLOT, rider);
        assert_eq!(
            asked(&world),
            if rider == Rider::Pair { 0x51 } else { 0x52 }
        );
    }
}

#[test]
fn the_exit_stops_and_only_the_pair_closes_its_expression() {
    let mut world = ClusterWorld::new();
    flamethrower_exit(&mut world, SLOT);
    assert_eq!(world.calls("stop_flamethrower").len(), 1);
    let mut world = ClusterWorld::new();
    kazooie_flamethrower_exit(&mut world, SLOT);
    assert_eq!(world.calls("stop_flamethrower").len(), 1);
}

/// Kazooie's fire breath state id, as the original's table names it.
#[test]
fn the_state_ids_are_those_of_the_tables() {
    assert_eq!(KAZOOIE_FLAMETHROWER.0, 0x18B);
}
