//! Unit tests of the ambient kinds of part A: the descriptors' hooks, the decisions between two calls of
//! one stub and the panics that the oracle's stubs (which answer every call alike) cannot tell apart.

use super::ambient_kit::{AmbientBounds, AmbientCue, AmbientScript, DripPoint};
use super::ambient_kit_test_world::{ACTOR, TestWorld};
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::effects::ambient_sounder::{
    AMBIENT_SOUNDER, ambient_sounder_entry, ambient_sounder_first_update,
    ambient_sounder_on_remove, play_ambient_loop,
};
use crate::subsystems::effects::floor_bubbles::{
    FLOOR_BUBBLES, floor_bubbles_entry, floor_bubbles_on_remove, place_floor_points,
    release_floor_bubbles,
};
use crate::subsystems::effects::floor_smoke::{
    FLOOR_SMOKE, FloorSmokeVariant, emit_floor_smoke, floor_smoke_at, floor_smoke_entry,
    pick_floor_smoke_variant, update_floor_smoke,
};
use crate::subsystems::effects::rain_ripples::{
    RAIN_RIPPLES, rain_ripples_entry, rain_ripples_first_update, spawn_rain_ripples,
};
use crate::subsystems::effects::water_drips::{
    WATER_DRIPS, drip_into_water, drip_onto_ground, free_drip_points, place_drip_points,
    release_drip, water_drips_entry,
};
use crate::subsystems::effects::waterfall::{
    WATERFALL, place_waterfall, spawn_waterfall_drops, update_waterfall, waterfall_entry,
    waterfall_on_message,
};
use bt_core::math::vec3::Vec3;
use std::ptr::fn_addr_eq;

#[test]
fn the_sounders_descriptor_names_its_hooks() {
    let info = ambient_sounder_entry::<TestWorld>();
    assert_eq!(info.actor_id, AMBIENT_SOUNDER);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        play_ambient_loop::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("remove"),
        ambient_sounder_on_remove::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        ambient_sounder_first_update::<TestWorld> as fn(&mut TestWorld, _)
    ));
}

#[test]
fn the_floor_bubbles_descriptor_names_its_hooks() {
    let info = floor_bubbles_entry::<TestWorld>();
    assert_eq!(info.actor_id, FLOOR_BUBBLES);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        release_floor_bubbles::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("remove"),
        floor_bubbles_on_remove::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        place_floor_points::<TestWorld> as fn(&mut TestWorld, _)
    ));
}

#[test]
fn the_floor_smoke_descriptor_names_its_hooks() {
    let info = floor_smoke_entry::<TestWorld>();
    assert_eq!(info.actor_id, FLOOR_SMOKE);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        update_floor_smoke::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        pick_floor_smoke_variant::<TestWorld> as fn(&mut TestWorld, _)
    ));
}

#[test]
fn the_rain_ripples_descriptor_names_its_hooks() {
    let info = rain_ripples_entry::<TestWorld>();
    assert_eq!(info.actor_id, RAIN_RIPPLES);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        spawn_rain_ripples::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        rain_ripples_first_update::<TestWorld> as fn(&mut TestWorld, _)
    ));
}

#[test]
fn the_drips_descriptor_names_its_hooks() {
    let info = water_drips_entry::<TestWorld>();
    assert_eq!(info.actor_id, WATER_DRIPS);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        release_drip::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.on_remove.expect("remove"),
        free_drip_points::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        place_drip_points::<TestWorld> as fn(&mut TestWorld, _)
    ));
}

#[test]
fn the_waterfalls_descriptor_names_its_hooks() {
    let info = waterfall_entry::<TestWorld>();
    assert_eq!(info.actor_id, WATERFALL);
    assert!(fn_addr_eq(
        info.update.expect("update"),
        update_waterfall::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first"),
        place_waterfall::<TestWorld> as fn(&mut TestWorld, _)
    ));
    assert!(info.on_message.is_some());
    let _ = waterfall_on_message::<TestWorld>;
    let _ = spawn_waterfall_drops::<TestWorld>;
}

#[test]
fn the_sounder_plays_the_loop_of_its_instance_number_and_no_other() {
    let mut world = TestWorld::new();
    world.actor().behaviour.set_placement_value(0x32);
    play_ambient_loop(&mut world, ACTOR);
    world.actor().behaviour.set_placement_value(0x33);
    play_ambient_loop(&mut world, ACTOR);
    world.actor().behaviour.set_placement_value(0x34);
    play_ambient_loop(&mut world, ACTOR);
    assert_eq!(world.log.len(), 2);
    assert!(
        world.log[0].ends_with("true -1 SounderLow"),
        "{}",
        world.log[0]
    );
    assert!(
        world.log[1].ends_with("true -1 SounderHigh"),
        "{}",
        world.log[1]
    );
}

#[test]
fn the_kind_value_is_the_low_nine_bits_of_the_ids_word() {
    let mut world = TestWorld::new();
    world.actor().ids.0 = 0xFFFF_FE00;
    world.actor().ids.set_kind_value(0x2AB);
    assert_eq!(world.actor().ids.kind_value(), 0xAB);
    assert_eq!(world.actor().ids.0, 0xFFFF_FEAB);
}

#[test]
fn the_bubbles_move_their_point_only_after_a_burst_and_by_a_second_draw() {
    let mut world = TestWorld::new();
    world.floor_points = vec![Vec3::new(1.0, 2.0, 3.0); 10];
    world.units = [0.5].into();
    release_floor_bubbles(&mut world, ACTOR);
    assert_eq!(world.calls(), ["random_unit"]);

    world.log.clear();
    world.units = [0.05, 0.74].into();
    world.ints = [3, 6].into();
    release_floor_bubbles(&mut world, ACTOR);
    assert_eq!(world.actor().ids.kind_value(), 6);
    assert_eq!(
        world.log.last().map(String::as_str),
        Some("random_int 0 10")
    );

    world.log.clear();
    world.units = [0.05, 0.75].into();
    world.ints = [3].into();
    release_floor_bubbles(&mut world, ACTOR);
    assert_eq!(world.actor().ids.kind_value(), 6);
}

#[test]
#[should_panic(expected = "floor bubbles point outside the ten")]
fn a_bubble_point_past_the_ten_panics() {
    let mut world = TestWorld::new();
    world.actor().ids.set_kind_value(10);
    world.units = [0.0].into();
    world.ints = [1].into();
    release_floor_bubbles(&mut world, ACTOR);
}

#[test]
fn the_floor_smoke_picks_its_variant_by_the_map() {
    for (map, value, bit) in [(0xD1, 1, true), (0x12B, 2, false), (0x100, 0, true)] {
        let mut world = TestWorld::new();
        world.map = map;
        pick_floor_smoke_variant(&mut world, ACTOR);
        assert_eq!(world.actor().ids.kind_value(), value);
        assert_eq!(world.actor().lifecycle.hisses(), bit);
    }
    assert_eq!(FloorSmokeVariant::BOILER.0, 1);
}

#[test]
fn the_boiler_smoke_waits_for_its_flag_and_draws_nothing_before() {
    let mut world = TestWorld::new();
    world.actor().ids.set_kind_value(1);
    world.flag = false;
    emit_floor_smoke(&mut world, ACTOR);
    assert_eq!(world.calls(), ["flag 0x66f"]);
}

#[test]
fn the_smoke_intervals_differ_by_variant() {
    for (value, expect) in [
        (0, "random_float 2 3"),
        (1, "random_float 1 1.5"),
        (2, "random_float 1 1.5"),
    ] {
        let mut world = TestWorld::new();
        world.actor().ids.set_kind_value(value);
        world.flag = true;
        world.floats = [1.25].into();
        world.visible = false;
        emit_floor_smoke(&mut world, ACTOR);
        assert!(
            world.log.iter().any(|l| l == expect),
            "{value}: {:?}",
            world.log
        );
        assert_eq!(world.actor().timer, 1.25);
        assert!(world.log.iter().any(|l| l == "start_state 2"));
    }
}

#[test]
fn the_smoke_counts_down_and_restarts_its_emission() {
    let mut world = TestWorld::new();
    world.actor().territory.set_kind_state(2);
    world.actor().timer = 0.75;
    update_floor_smoke(&mut world, ACTOR);
    assert!(world.log.is_empty());
    update_floor_smoke(&mut world, ACTOR);
    assert_eq!(world.log, ["start_state 1"]);
}

#[test]
fn the_kinds_views_of_the_latches_sit_on_lifecycle_bits_20_and_19() {
    let mut flags = LifecycleFlags(0);
    flags.set_hisses(true);
    assert_eq!(flags.0, 1 << 20);
    assert!(flags.hisses() && flags.without_drops() && !flags.loop_volume_raised());
    flags.set_hisses(false);
    assert_eq!(flags.0, 0);
    flags.set_without_drops(true);
    assert_eq!(flags.0, 1 << 20);
    assert!(flags.hisses() && flags.without_drops());
    flags.set_without_drops(false);
    assert_eq!(flags.0, 0);
    flags.set_loop_volume_raised(true);
    assert_eq!(flags.0, 1 << 19);
    assert!(flags.loop_volume_raised() && !flags.hisses() && !flags.without_drops());
    flags.set_loop_volume_raised(false);
    assert_eq!(flags.0, 0);
    let mut flags = LifecycleFlags(u32::MAX);
    flags.set_hisses(false);
    flags.set_loop_volume_raised(false);
    assert_eq!(flags.0, !(3u32 << 19), "the other bits stay");
}

#[test]
fn the_smoke_hisses_only_where_bit_20_is_set_and_the_flag_is_not() {
    for (bit, flag, hiss) in [
        (true, false, true),
        (true, true, false),
        (false, false, false),
    ] {
        let mut world = TestWorld::new();
        world.actor().lifecycle.set_hisses(bit);
        world.flag = flag;
        floor_smoke_at(&mut world, ACTOR, &Vec3::ZERO);
        assert_eq!(world.log.iter().any(|l| l.contains("FloorSmokeHiss")), hiss);
    }
}

#[test]
fn the_smoke_runs_the_arena_script_for_variant_two() {
    for (value, script) in [(2, "FloorSmokeArena"), (1, "FloorSmoke")] {
        let mut world = TestWorld::new();
        world.actor().ids.set_kind_value(value);
        world.visible = true;
        floor_smoke_at(&mut world, ACTOR, &Vec3::new(0.0, 100.0, 0.0));
        let run = world
            .log
            .iter()
            .find(|l| l.starts_with("run_script"))
            .expect("a script");
        assert!(run.ends_with(&format!("1 {script}")), "{run}");
    }
}

#[test]
fn the_drips_hooks_are_chosen_by_the_water() {
    let mut world = TestWorld::new();
    world.drip_points = vec![
        DripPoint {
            position: Vec3::ZERO,
            landing_y: 5.0,
            in_water: true,
        },
        DripPoint {
            position: Vec3::ZERO,
            landing_y: 6.0,
            in_water: false,
        },
    ];
    world.chances = [true].into();
    world.ints = [1].into();
    world.actor().ids.set_kind_value(0);
    world.actor().behaviour.set_placement_value(10);
    release_drip(&mut world, ACTOR);
    assert!(fn_addr_eq(
        world.hooks[0],
        drip_into_water::<TestWorld> as fn(&mut TestWorld, &Vec3)
    ));
    world.chances = [true].into();
    world.ints = [1].into();
    release_drip(&mut world, ACTOR);
    assert!(fn_addr_eq(
        world.hooks[1],
        drip_onto_ground::<TestWorld> as fn(&mut TestWorld, &Vec3)
    ));
}

#[test]
fn the_script_and_sound_names_are_distinct() {
    assert_ne!(AmbientScript::DripRelease, AmbientScript::DripSplash);
    assert_ne!(AmbientCue::SounderLow, AmbientCue::SounderHigh);
    fn bounds<W: AmbientBounds>() {}
    bounds::<TestWorld>();
    let _: &dyn Fn(&mut TestWorld) -> &mut crate::actors::framework::array::Actors =
        &|w| w.actors_mut();
}

#[test]
fn the_bubbles_take_the_probes_slot_even_where_the_probe_found_nothing() {
    let mut world = TestWorld::new();
    world.actor().behaviour.set_placement_value(1);
    world.floats = [0.0; 20].into();
    place_floor_points(&mut world, ACTOR);
    assert_eq!(world.floor_points.len(), 10);
    assert_eq!(world.floor_points[3].y, 0.0);
    assert_eq!(super::ambient_kit::local_float(world.actor(), 1), 0.0);
}

#[test]
fn the_kinds_have_the_ids_of_the_game() {
    assert_eq!(AMBIENT_SOUNDER.0, 0x175);
    assert_eq!(FLOOR_BUBBLES.0, 0x2AF);
    assert_eq!(FLOOR_SMOKE.0, 0x326);
    assert_eq!(RAIN_RIPPLES.0, 0x3DF);
    assert_eq!(WATER_DRIPS.0, 0x371);
    assert_eq!(WATERFALL.0, 0x1BB);
}

#[test]
fn the_waterfall_spawns_nothing_at_exactly_five_thousand_from_the_camera() {
    for (x, near) in [(5000.0, false), (4999.0, true)] {
        let mut world = TestWorld::new();
        world.actor().position = Vec3::new(x, 0.0, 0.0);
        world.visible = false;
        spawn_waterfall_drops(&mut world, ACTOR);
        let asked = world.calls().iter().any(|call| call.starts_with("visible"));
        assert_eq!(asked, near, "at {x}");
    }
}
