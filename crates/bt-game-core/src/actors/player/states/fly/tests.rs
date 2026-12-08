//! Unit tests of the Banjo-Kazooie flight states: the ten hook rows, the phase types and the decisions
//! that the oracle's stubs answer alike (one stub for several calls).

use super::test_world::{TestWorld, names_the_four};
use super::*;

type T = TestWorld;

#[test]
fn the_take_off_row_names_its_four_functions() {
    names_the_four(
        take_off_hook::<T>,
        take_off_exit::<T>,
        take_off_enter::<T>,
        take_off_update::<T>,
        flight_interrupt::<T>,
    );
}

#[test]
fn the_fly_row_names_its_four_functions() {
    names_the_four(
        fly_hook::<T>,
        fly_exit::<T>,
        fly_enter::<T>,
        fly_update::<T>,
        fly_interrupt::<T>,
    );
}

#[test]
fn the_beak_bomb_row_names_its_four_functions() {
    names_the_four(
        beak_bomb_hook::<T>,
        beak_bomb_exit::<T>,
        beak_bomb_enter::<T>,
        beak_bomb_update::<T>,
        flight_interrupt::<T>,
    );
}

#[test]
fn the_recovery_row_names_its_four_functions() {
    names_the_four(
        recovery_hook::<T>,
        recovery_exit::<T>,
        recovery_enter::<T>,
        recovery_update::<T>,
        flight_interrupt::<T>,
    );
}

#[test]
fn the_crash_row_names_its_four_functions() {
    names_the_four(
        crash_hook::<T>,
        crash_exit::<T>,
        crash_enter::<T>,
        crash_update::<T>,
        answer_interrupt_later_hook::<T>,
    );
}

#[test]
fn the_bonk_row_names_its_four_functions() {
    names_the_four(
        bonk_hook::<T>,
        knocked_exit::<T>,
        bonk_enter::<T>,
        knocked_update::<T>,
        flight_interrupt::<T>,
    );
}

#[test]
fn the_flight_hit_row_names_its_four_functions() {
    names_the_four(
        flight_hit_hook::<T>,
        knocked_exit::<T>,
        flight_hit_enter::<T>,
        knocked_update::<T>,
        flight_interrupt::<T>,
    );
}

#[test]
fn the_bounce_row_names_its_four_functions() {
    names_the_four(
        flight_bounce_hook::<T>,
        flight_bounce_exit::<T>,
        flight_bounce_enter::<T>,
        flight_bounce_update::<T>,
        answer_interrupt_hook::<T>,
    );
}

#[test]
fn the_locked_row_names_its_four_functions() {
    names_the_four(
        flight_locked_hook::<T>,
        flight_locked_exit::<T>,
        flight_locked_enter::<T>,
        flight_locked_update::<T>,
        answer_interrupt_hook::<T>,
    );
}

#[test]
fn the_drone_row_names_its_four_functions() {
    names_the_four(
        flight_drone_hook::<T>,
        flight_drone_exit::<T>,
        flight_drone_enter::<T>,
        flight_drone_update::<T>,
        flight_drone_interrupt::<T>,
    );
}

#[test]
fn the_phase_types_take_their_words_and_no_other() {
    for (word, phase) in [
        (0, DivePhase::Ending),
        (1, DivePhase::Aiming),
        (2, DivePhase::Diving),
        (3, DivePhase::Holding),
    ] {
        assert_eq!(DivePhase::of(word), Some(phase));
        assert_eq!(phase as u32, word);
    }
    assert_eq!(DivePhase::of(4), None);
    assert_eq!(ClimbPhase::of(0), Some(ClimbPhase::Gliding));
    assert_eq!(ClimbPhase::of(1), Some(ClimbPhase::Climbing));
    assert_eq!(ClimbPhase::of(2), None);
    assert_eq!(CrashPhase::of(0), Some(CrashPhase::Tumbling));
    assert_eq!(CrashPhase::of(1), Some(CrashPhase::GettingUp));
    assert_eq!(CrashPhase::of(2), Some(CrashPhase::Dying));
    assert_eq!(CrashPhase::of(3), None);
    assert_eq!(RecoveryPhase::of(0), Some(RecoveryPhase::Falling));
    assert_eq!(RecoveryPhase::of(1), Some(RecoveryPhase::Landing));
    assert_eq!(RecoveryPhase::of(2), None);
}

fn world_with_memory() -> T {
    let mut world = T::watching(|_| 0);
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world
}

fn ends() -> DiveEnds {
    FlightProfile::BANJO_KAZOOIE.dive_ends
}

#[test]
fn a_dive_without_contact_keeps_its_next_state_and_the_water_overrides_it() {
    let mut world = world_with_memory();
    let kept = dive_contact_state(&mut world, PlayerSlot(0), PlayerStateId(0x33), &ends());
    assert_eq!(kept, PlayerStateId(0x33));
    assert!(world.log.iter().all(|(name, _)| *name == "in_water"));
    world.answer_bool = true;
    let plunged = dive_contact_state(&mut world, PlayerSlot(0), PlayerStateId(0x33), &ends());
    assert_eq!(plunged, ends().plunge);
}

#[test]
fn a_dive_hitting_the_bounce_flag_marks_the_impact_and_bounces() {
    let mut world = world_with_memory();
    world.me().collision.mover.contact_count = 1;
    world.me().flags.set(DIVE_BOUNCE_FLAG);
    let next = dive_contact_state(&mut world, PlayerSlot(0), PlayerStateId(0), &ends());
    assert_eq!(next, ends().bounce);
    assert_eq!(world.seen("set_hit_origin"), 0);
    assert_eq!(world.seen("play_effect"), 0);
}

#[test]
fn a_flat_contact_without_the_flag_leaves_the_next_state_alone() {
    // the stand-in's normal is the zero vector: the dot product is 0, below the 0.4 of a hard hit
    let mut world = world_with_memory();
    world.me().collision.mover.contact_count = 1;
    let next = dive_contact_state(&mut world, PlayerSlot(0), PlayerStateId(0x21), &ends());
    assert_eq!(next, PlayerStateId(0x21));
    assert!(world.log.iter().all(|(name, _)| *name != "set_hit_origin"));
}

#[test]
fn the_impact_point_is_the_position_plus_the_dive_direction() {
    let mut world = T::watching(|_| 0);
    let memory = FlightMemory {
        dive_direction: Vec3::new(1.0, 2.0, 3.0),
        ..FlightMemory::default()
    };
    world.me().state_memory = Some(StateMemory::Flight(memory));
    world.me().position.set(&Vec3::new(10.0, 20.0, 30.0));
    mark_dive_impact(&mut world, PlayerSlot(0));
    assert!(world.log.iter().any(|(name, _)| *name == "set_hit_origin"));
    assert!(world.log.iter().any(|(name, _)| *name == "play_effect"));
}

#[test]
fn ending_the_dive_stops_the_voice_and_stores_phase_zero_and_holding_only_stores() {
    let mut world = world_with_memory();
    set_phase(&mut world, PlayerSlot(0), 7);
    set_dive_phase(
        &mut world,
        PlayerSlot(0),
        DivePhase::Holding,
        &FlightProfile::BANJO_KAZOOIE,
    );
    assert_eq!(phase_of(&world, PlayerSlot(0)), 3);
    assert!(world.log.is_empty());
    world.me().flags.set(DIVING_FLAG);
    set_dive_phase(
        &mut world,
        PlayerSlot(0),
        DivePhase::Ending,
        &FlightProfile::BANJO_KAZOOIE,
    );
    assert_eq!(phase_of(&world, PlayerSlot(0)), 0);
    assert_eq!(world.seen("stop_voice"), 0);
    assert_eq!(world.me().flags.get(DIVING_FLAG), 0);
}

#[test]
fn steering_without_stick_sets_the_velocity_to_the_dive_direction() {
    let mut world = world_with_memory();
    memory(&mut world, PlayerSlot(0)).dive_direction = Vec3::new(1.0, 2.0, 3.0);
    steer_dive(&mut world, PlayerSlot(0));
    assert_eq!(world.me().physics.velocity(), Vec3::new(1.0, 2.0, 3.0));
}

const SLOT: PlayerSlot = PlayerSlot(0);

fn profile() -> &'static FlightProfile {
    &FlightProfile::BANJO_KAZOOIE
}

#[test]
fn the_take_off_flies_on_once_the_player_falls() {
    for (velocity, expected) in [
        (-1.0, profile().fly),
        (0.0, PlayerStateId(0)),
        (1.0, PlayerStateId(0)),
    ] {
        let mut world = world_with_memory();
        set_phase(&mut world, SLOT, 1);
        world.me().physics.set_vertical_velocity(velocity);
        take_off_step(&mut world, SLOT, profile());
        assert_eq!(world.last_state, Some(expected), "velocity {velocity}");
    }
}

#[test]
fn a_boost_starts_the_climb_and_lifts_by_its_count() {
    let tuning = &profile().tuning;
    let mut world = world_with_memory();
    climb_and_fly(&mut world, SLOT, 1, tuning);
    assert_eq!(phase_of(&world, SLOT), ClimbPhase::Climbing as u32);
    let mut world = world_with_memory();
    climb_and_fly(&mut world, SLOT, 0, tuning);
    assert_eq!(phase_of(&world, SLOT), ClimbPhase::Gliding as u32);
    for boost in [1, 2] {
        let mut world = world_with_memory();
        set_phase(&mut world, SLOT, ClimbPhase::Climbing as u32);
        climb_and_fly(&mut world, SLOT, boost, tuning);
        assert_eq!(phase_of(&world, SLOT), ClimbPhase::Climbing as u32);
        assert_eq!(
            world.me().physics.vertical_velocity(),
            boost as f32 * tuning.boost_lift
        );
    }
}

#[test]
fn a_climb_without_boost_ends_gliding_with_the_slow_pitch_rate_and_the_wing_duration() {
    let mut world = world_with_memory();
    set_phase(&mut world, SLOT, ClimbPhase::Climbing as u32);
    world.me().animation.controller_mut().set_duration(1.0);
    climb_and_fly(&mut world, SLOT, 0, &profile().tuning);
    assert_eq!(phase_of(&world, SLOT), ClimbPhase::Gliding as u32);
    assert_eq!(world.me().animation.controller().duration(), 0.62);
    assert_eq!(world.me().pitch.rate, 1.2);
}

#[test]
fn the_climb_pulls_the_pitch_down_by_thirty_and_keeps_it_out_of_the_band() {
    // the target is the ideal less 30, wrapped: inside (80, 300) it is replaced by 300
    for (ideal, expected) in [
        (110.0, 80.0),
        (110.5, 300.0),
        (200.0, 300.0),
        (329.0, 300.0),
        (330.0, 300.0),
        (340.0, 310.0),
        (10.0, 340.0),
    ] {
        let mut world = world_with_memory();
        set_phase(&mut world, SLOT, ClimbPhase::Climbing as u32);
        world.me().pitch.ideal = ideal;
        climb_and_fly(&mut world, SLOT, 1, &profile().tuning);
        assert_eq!(world.me().pitch.ideal(), expected, "ideal {ideal}");
    }
}

#[test]
fn leaving_the_fly_state_for_an_aim_keeps_the_egg_aim_flags() {
    // read when the first person is switched off: after the flags' clear and the set, before the session's leave
    fn flags_now(world: &TestWorld) -> u64 {
        let player = world.players.slots[0].as_deref().expect("the player");
        u64::from(player.flags.get(AIM_EGGS_IN_FLIGHT) != 0) * 2
            + u64::from(player.flags.get(AIM_EGGS_ZOOMED) != 0)
    }
    for (next, mode, aiming, seen) in [
        (profile().aiming_states[1], 3, true, 3),
        (profile().aiming_states[2], 3, false, 2),
        (profile().aiming_states[0], 2, true, 0),
        (PlayerStateId(0x33), 3, true, 0),
    ] {
        let mut world = T::watching(flags_now);
        world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
        world.me().flags.set(AIM_EGGS_IN_FLIGHT);
        world.me().flags.set(AIM_EGGS_ZOOMED);
        world.answer_bool = aiming;
        world.me().state.next = next;
        world.me().first_person.mode = FirstPersonMode(mode);
        leave_fly(&mut world, SLOT, profile());
        assert_eq!(
            world.seen("first_person_off"),
            seen,
            "next {next:?} mode {mode}"
        );
    }
}

#[test]
fn a_hard_hit_bonks_with_health_left_and_knocks_out_without() {
    for (health, expected) in [(0, ends().knocked_out), (1, ends().bonk), (3, ends().bonk)] {
        let mut world = world_with_memory();
        world.me().collision.mover.contact_count = 1;
        world.me().flags.clear(DIVE_BOUNCE_FLAG);
        memory(&mut world, SLOT).dive_direction = Vec3::new(1.0, 0.0, 0.0);
        world.vector = Vec3::new(1.0, 0.0, 0.0);
        world.integer = health;
        let next = dive_contact_state(&mut world, SLOT, PlayerStateId(0), &ends());
        assert_eq!(next, expected, "health {health}");
        assert!(world.log.iter().any(|(name, _)| *name == "change_health"));
        assert!(world.log.iter().any(|(name, _)| *name == "set_hit_origin"));
    }
}

#[test]
fn the_dive_ends_when_it_has_flown_further_than_four_thousand() {
    for (at, recovery) in [
        (Vec3::new(4000.0, 0.0, 0.0), false),
        (Vec3::new(4000.0, 1.0, 0.0), true),
        (Vec3::new(0.0, 0.0, 3999.0), false),
    ] {
        let mut world = world_with_memory();
        set_phase(&mut world, SLOT, DivePhase::Diving as u32);
        world.me().position.set(&at);
        beak_bomb_step(&mut world, SLOT, profile());
        let expected = if recovery {
            ends().recovery
        } else {
            PlayerStateId(0)
        };
        assert_eq!(world.last_state, Some(expected), "at {at:?}");
    }
}

#[test]
fn a_crash_that_takes_the_last_health_announces_the_death() {
    for (health, announced) in [(0, true), (1, false), (2, false)] {
        let mut world = world_with_memory();
        world.integer = health;
        finish_crash_enter(&mut world, SLOT);
        assert_eq!(
            world.log.iter().any(|(name, _)| *name == "announce_death"),
            announced
        );
        assert_eq!(phase_of(&world, SLOT), CrashPhase::Tumbling as u32);
    }
}

#[test]
fn the_drone_enters_the_special_physics_mode_for_its_mode_fourteen() {
    for (mode, special) in [(0xE, true), (0xF, false), (0xD, false)] {
        let mut world = world_with_memory();
        world.integer = mode;
        flight_drone_enter(&mut world, SLOT);
        assert_eq!(world.me().physics.mode().0 == 7, special, "mode {mode}");
    }
}

#[test]
fn an_updraft_boosts_the_fly_state_only() {
    for (state, boosted) in [(PlayerStateId::FLY, true), (PlayerStateId(0x33), false)] {
        let mut world = world_with_memory();
        world.me().state.interrupt = UPDRAFT.0 as i16;
        world.me().state.current = state;
        flight_interrupt(&mut world, SLOT);
        assert_eq!(world.me().boost.running(), i32::from(boosted));
        assert_eq!(world.me().boost.timers[0], if boosted { 6.0 } else { 0.0 });
    }
}

#[test]
fn the_recovery_hover_runs_out_when_the_countdown_goes_below_zero() {
    for (countdown, delta, ended) in [(0.5, 0.5, false), (0.5, 0.75, true), (0.5, 0.25, false)] {
        let mut world = world_with_memory();
        world.delta = delta;
        memory(&mut world, SLOT).countdown = countdown;
        set_phase(&mut world, SLOT, RecoveryPhase::Landing as u32);
        recovery_update(&mut world, SLOT);
        assert_eq!(
            boost_pending(&world.me().scratch) != 0,
            ended,
            "delta {delta}"
        );
        assert!(world.last_state.is_some());
    }
}

#[test]
fn the_drone_state_answers_an_interrupt_through_the_drone() {
    let mut world = world_with_memory();
    flight_drone_interrupt(&mut world, SLOT);
    assert_eq!(world.log.len(), 1);
    assert_eq!(world.seen("drone_interrupt"), 0);
}

// The order of a service call and a store that the original makes in this order: the probe reads the store at
// the moment of the call (a real callee of the service may read what the store writes).

fn me_of(world: &TestWorld) -> &crate::actors::player::Player<TestWorld> {
    world.players.slots[0].as_deref().expect("the player")
}

#[test]
fn the_collision_mode_is_set_before_the_boost_is_switched_off() {
    let mut world = T::watching(|w| u64::from(me_of(w).boost.enabled));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world.me().boost.enabled = 1;
    leave_flight_session(&mut world, SLOT);
    assert_eq!(world.seen("set_collision_mode"), 1);
    assert_eq!(world.me().boost.enabled, 0);
}

#[test]
fn the_voice_stops_before_the_diving_flag_is_cleared() {
    let mut world = T::watching(|w| u64::from(me_of(w).flags.get(DIVING_FLAG)));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world.me().flags.set(DIVING_FLAG);
    set_dive_phase(&mut world, SLOT, DivePhase::Ending, profile());
    assert_ne!(world.seen("stop_voice"), 0);
    assert_eq!(world.me().flags.get(DIVING_FLAG), 0);
}

#[test]
fn the_physics_mode_is_set_before_the_dive_camera_is_forced() {
    let mut world = T::watching(|w| u64::from(me_of(w).physics.mode().0 as u32));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    set_dive_phase(&mut world, SLOT, DivePhase::Diving, profile());
    assert_eq!(world.seen("force_camera"), 8);
}

#[test]
fn the_feather_is_used_before_the_hold_timer_is_reloaded() {
    let mut world = T::watching(|w| u64::from(me_of(w).step_timers.get(DIVE_TIMER).to_bits()));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world.me().flight.unlimited_feathers = true;
    set_phase(&mut world, SLOT, DivePhase::Holding as u32);
    world.me().step_timers.set(DIVE_TIMER, 0.5);
    world.delta = 1.0;
    beak_bomb_step(&mut world, SLOT, profile());
    assert_ne!(world.seen("use_feather"), u64::from(1.0_f32.to_bits()));
    assert_eq!(world.me().step_timers.get(DIVE_TIMER), 1.0);
}

#[test]
fn the_terminal_velocity_is_reset_before_the_offset_height_is_set() {
    let mut world = T::watching(|w| u64::from(me_of(w).physics.terminal_velocity().to_bits()));
    world.me().physics.set_terminal_velocity(7.0);
    begin_recovery(&mut world, SLOT, profile());
    let reset = world.me().physics.terminal_velocity();
    assert_ne!(reset, 7.0);
    assert_eq!(
        world.seen_last("set_offset_height"),
        u64::from(reset.to_bits())
    );
}

#[test]
fn the_marker_collision_is_disabled_before_the_crash_phase_is_stored() {
    let mut world = T::watching(|w| u64::from(phase_of(w, SLOT)));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world.integer = 3;
    set_phase(&mut world, SLOT, 9);
    finish_crash_enter(&mut world, SLOT);
    assert_eq!(world.seen("disable_marker_collision"), 9);
    assert_eq!(phase_of(&world, SLOT), CrashPhase::Tumbling as u32);
}

#[test]
fn the_death_is_announced_before_the_death_timer_is_set() {
    let mut world = T::watching(|w| u64::from(me_of(w).step_timers.get(DEATH_TIMER).to_bits()));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world
        .me()
        .animation
        .controller_mut()
        .animation_mut()
        .set_timer(0.3);
    world.integer = 1;
    crash_tumble(&mut world, SLOT, profile());
    assert_eq!(world.seen("announce_death"), u64::from(0.0_f32.to_bits()));
    assert_eq!(world.me().step_timers.get(DEATH_TIMER), 3.2);
}

#[test]
fn the_boost_runs_down_before_the_state_changes() {
    // the state change runs the exit (a landing leaves the session and switches the boost off): the
    // timers must have been counted down by then
    let mut world = T::watching(|w| u64::from(me_of(w).boost.timers[0].to_bits()));
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world.me().buttons.history = bt_input::mapping::ButtonHistory::new(2);
    world.me().boost.enabled = 1;
    world.me().boost.timers[0] = 1.0;
    world.delta = 0.25;
    let mut expected = world.me().boost;
    expected.update(0.25);
    assert_ne!(expected.timers[0], 1.0);
    fly_update(&mut world, SLOT);
    assert_eq!(
        world.seen("set_state"),
        u64::from(expected.timers[0].to_bits())
    );
}

#[test]
fn steering_matches_the_rotations_it_is_made_of_down_to_the_sign_of_zero() {
    let rotate = |direction: Vec3, angles: Vec3| {
        let mut aim = direction;
        let mut push = Vec3::new(0.0, 0.0, 0.0);
        for first in [
            Vec3::new(0.0 * 1000.0, 0.0, 0.0),
            Vec3::new(0.0, -0.0 * 1000.0, 0.0),
        ] {
            push = first;
            let source = push;
            vec3::rotate_x(&mut push, &source, angles.x);
            let source = push;
            vec3::rotate_y(&mut push, &source, angles.y);
            vec3::add_assign(&mut aim, &push);
        }
        let _ = push;
        aim
    };
    for x in [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        for y in [0.0, 90.0, 180.0, 270.0] {
            for sign in [0.0_f32, -0.0] {
                let direction = Vec3::new(sign, sign, sign);
                let mut world = world_with_memory();
                memory(&mut world, SLOT).dive_direction = direction;
                world.vector = Vec3::new(x, y, 0.0);
                steer_dive(&mut world, SLOT);
                let got = world.me().physics.velocity();
                let want = rotate(direction, Vec3::new(x, y, 0.0));
                assert_eq!(
                    [got.x.to_bits(), got.y.to_bits(), got.z.to_bits()],
                    [want.x.to_bits(), want.y.to_bits(), want.z.to_bits()],
                    "angles {x} {y}, zeros {sign}"
                );
            }
        }
    }
}
