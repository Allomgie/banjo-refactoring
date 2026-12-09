//! Unit tests of Kazooie's flight states: the ten state tables (every getter hands out the four
//! hooks the original's table names, in the order exit, enter, update, interrupt) and the profile
//! the shared helpers are called with.

use super::*;
use crate::actors::player::states::fly::test_world::{TestWorld, names_the_four};
use crate::actors::player::states::fly::{
    answer_interrupt_hook, answer_interrupt_later_hook, boost_pending, crash_exit,
    dive_contact_state, flight_bounce_exit, flight_drone_enter, flight_drone_exit,
    flight_drone_interrupt, flight_drone_update, flight_locked_exit, take_off_exit,
};

use crate::actors::player::states::memory::{FlightMemory, StateMemory};
use crate::actors::player::{FirstPersonMode, PlayerFlagId};
use bt_core::math::vec3::Vec3;

type T = TestWorld;
const SLOT: PlayerSlot = PlayerSlot(0);

fn world_with_memory() -> T {
    let mut world = T::watching(|_| 0);
    world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
    world
}

impl KazooieFlightServices for TestWorld {
    fn land_hard(&mut self, _player: PlayerSlot) {
        unreachable!("the tests of the tables never call a service");
    }
}

#[test]
fn the_take_off_row_names_its_four_functions() {
    names_the_four(
        take_off_hook::<T>,
        take_off_exit::<T>,
        take_off_enter::<T>,
        take_off_update::<T>,
        kazooie_flight_interrupt::<T>,
    );
}

#[test]
fn the_fly_row_names_its_four_functions() {
    names_the_four(
        fly_hook::<T>,
        fly_exit::<T>,
        fly_enter::<T>,
        fly_update::<T>,
        kazooie_flight_interrupt::<T>,
    );
}

#[test]
fn the_beak_bomb_row_names_its_four_functions() {
    names_the_four(
        beak_bomb_hook::<T>,
        beak_bomb_exit::<T>,
        beak_bomb_enter::<T>,
        beak_bomb_update::<T>,
        kazooie_flight_interrupt::<T>,
    );
}

#[test]
fn the_recovery_row_names_its_four_functions() {
    names_the_four(
        recovery_hook::<T>,
        recovery_exit::<T>,
        recovery_enter::<T>,
        recovery_update::<T>,
        kazooie_flight_interrupt::<T>,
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
        kazooie_flight_interrupt::<T>,
    );
}

#[test]
fn the_flight_hit_row_names_its_four_functions() {
    names_the_four(
        flight_hit_hook::<T>,
        knocked_exit::<T>,
        flight_hit_enter::<T>,
        knocked_update::<T>,
        kazooie_flight_interrupt::<T>,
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
fn the_two_profiles_name_two_sparkle_scripts() {
    assert_ne!(
        FlightProfile::KAZOOIE.sparkle,
        FlightProfile::BANJO_KAZOOIE.sparkle
    );
    assert_eq!(FlightProfile::KAZOOIE.sparkle, KAZOOIE_FLIGHT_SPARKLE);
}

#[test]
fn the_state_ids_are_the_ones_of_the_originals_table() {
    assert_eq!(flight_ids::KAZOOIE_FLY, PlayerStateId(0x162));
    assert_eq!(flight_ids::KAZOOIE_FLIGHT_BOUNCE, PlayerStateId(0x173));
    assert_eq!(flight_ids::KAZOOIE_BEAK_BOMB, PlayerStateId(0x174));
    assert_eq!(flight_ids::KAZOOIE_RECOVERY, PlayerStateId(0x175));
    assert_eq!(flight_ids::KAZOOIE_BONK, PlayerStateId(0x177));
    assert_eq!(flight_ids::KAZOOIE_FLIGHT_HIT, PlayerStateId(0x179));
    assert_eq!(flight_ids::KAZOOIE_KNOCKED_OUT, PlayerStateId(0x101));
}

#[test]
fn a_hard_hit_bonks_with_health_left_and_knocks_out_without() {
    let ends = FlightProfile::KAZOOIE.dive_ends;
    for (health, expected) in [
        (0, PlayerStateId(0x101)),
        (1, PlayerStateId(0x177)),
        (3, PlayerStateId(0x177)),
    ] {
        let mut world = world_with_memory();
        world.me().collision.mover.contact_count = 1;
        world.me().flags.clear(PlayerFlagId(8));
        memory(&mut world, SLOT).dive_direction = Vec3::new(1.0, 0.0, 0.0);
        world.vector = Vec3::new(1.0, 0.0, 0.0);
        world.integer = health;
        let next = dive_contact_state(&mut world, SLOT, PlayerStateId(0), &ends);
        assert_eq!(next, expected, "health {health}");
    }
}

#[test]
fn leaving_the_fly_state_for_an_aim_keeps_the_egg_aim_flags() {
    // the three states of the aim are Kazooie's own: the bounce, the beak bomb and the hit
    fn flags_now(world: &TestWorld) -> u64 {
        let player = world.players.slots[0].as_deref().expect("the player");
        u64::from(player.flags.get(PlayerFlagId(0x2F)) != 0) * 2
            + u64::from(player.flags.get(PlayerFlagId(0x30)) != 0)
    }
    for (next, mode, aiming, seen) in [
        (PlayerStateId(0x173), 3, true, 3),
        (PlayerStateId(0x174), 3, true, 3),
        (PlayerStateId(0x179), 3, false, 2),
        (PlayerStateId(0x179), 2, true, 0),
        (PlayerStateId(0x175), 3, true, 0),
    ] {
        let mut world = T::watching(flags_now);
        world.players.state_table = (0..0x200)
            .map(|id| crate::actors::player::StateRow {
                id,
                class: crate::actors::player::StateClass(0),
                traits: crate::actors::player::StateTraits(0),
            })
            .collect();
        world.me().state_memory = Some(StateMemory::Flight(FlightMemory::default()));
        world.me().flags.set(PlayerFlagId(0x2F));
        world.me().flags.set(PlayerFlagId(0x30));
        world.answer_bool = aiming;
        world.me().state.next = next;
        world.me().first_person.mode = FirstPersonMode(mode);
        fly_exit(&mut world, SLOT);
        assert_eq!(
            world.seen("first_person_off"),
            seen,
            "next {next:?} mode {mode}"
        );
    }
}

#[test]
fn the_recovery_hover_runs_out_when_the_countdown_goes_below_zero() {
    for (countdown, delta, ended) in [(0.5, 0.5, false), (0.5, 0.75, true), (0.5, 0.25, false)] {
        let mut world = world_with_memory();
        world.delta = delta;
        memory(&mut world, SLOT).countdown = countdown;
        recovery_update(&mut world, SLOT);
        assert_eq!(
            boost_pending(&world.me().scratch) != 0,
            ended,
            "delta {delta}"
        );
    }
}
