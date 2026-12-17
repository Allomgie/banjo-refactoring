//! Unit tests of the fire kinds: the descriptors' hooks, the decisions between two calls of one stub (the
//! limiter's choice, the flamer's states and spawns) and the helpers.

use super::fire::{self, fire_entry, update_fire_sound};
use super::flamer::{self, flamer_entry, set_on_fire, spawn_flamer};
use super::limiter::{fire_sound_limiter_entry, limiter_update, register_with_limiter};
use super::static_torch::{self, static_torch_entry};
use super::test_world::{ACTOR, OTHER, THIRD, TestWorld, flame};
use super::*;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorHook, MessageHook};
use crate::actors::framework::messages::Message;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use std::ptr::fn_addr_eq;

fn same_hook(stored: Option<ActorHook<TestWorld>>, expected: ActorHook<TestWorld>) -> bool {
    stored.is_some_and(|hook| fn_addr_eq(hook, expected))
}
fn same_draw(stored: Option<DrawHook<TestWorld>>, expected: DrawHook<TestWorld>) -> bool {
    stored.is_some_and(|hook| fn_addr_eq(hook, expected))
}
fn same_message(stored: Option<MessageHook<TestWorld>>, expected: MessageHook<TestWorld>) -> bool {
    stored.is_some_and(|hook| fn_addr_eq(hook, expected))
}

#[test]
fn the_fire_descriptor_holds_its_functions() {
    let info = fire_entry::<TestWorld>();
    assert_eq!(info.actor_id.0, 0x3AC);
    assert!(same_hook(info.update, fire::update_fire::<TestWorld>));
    assert!(same_draw(info.draw, fire::draw_fire::<TestWorld>));
    assert!(same_hook(
        info.first_update,
        fire::fire_first_update::<TestWorld>
    ));
    assert!(same_message(
        info.on_message,
        fire::fire_on_message::<TestWorld>
    ));
    assert!(info.on_remove.is_none());
}

#[test]
fn the_limiter_descriptor_holds_its_functions() {
    let info = fire_sound_limiter_entry::<TestWorld>();
    assert_eq!(info.actor_id.0, 0x289);
    assert!(same_hook(info.update, limiter::limiter_update::<TestWorld>));
    assert!(same_hook(
        info.first_update,
        limiter::limiter_first_update::<TestWorld>
    ));
    assert!(info.draw.is_none());
}

#[test]
fn the_flamer_descriptor_holds_its_functions() {
    let info = flamer_entry::<TestWorld>();
    assert_eq!(info.actor_id.0, 0x3A2);
    assert!(same_hook(info.update, flamer::flamer_update::<TestWorld>));
    assert!(same_draw(info.draw, flamer::flamer_draw::<TestWorld>));
    assert!(same_hook(
        info.first_update,
        flamer::flamer_first_update::<TestWorld>
    ));
    assert!(same_message(
        info.on_message,
        flamer::flamer_on_message::<TestWorld>
    ));
}

#[test]
fn the_torch_descriptor_holds_its_functions() {
    let info = static_torch_entry::<TestWorld>();
    assert_eq!(info.actor_id.0, 0x2AE);
    assert!(same_hook(
        info.update,
        static_torch::torch_update::<TestWorld>
    ));
    assert!(same_draw(info.draw, static_torch::torch_draw::<TestWorld>));
    assert!(same_hook(
        info.on_remove,
        static_torch::torch_remove::<TestWorld>
    ));
    assert!(same_hook(
        info.first_update,
        static_torch::torch_first_update::<TestWorld>
    ));
    assert!(same_message(
        info.on_message,
        static_torch::torch_on_message::<TestWorld>
    ));
}

#[test]
fn the_nearest_first_sort_is_stable_and_leaves_a_nan() {
    let mut fires = [ActorIndex(0), ActorIndex(1), ActorIndex(2), ActorIndex(3)];
    let mut distances = [5.0, 2.0, 5.0, 2.0];
    limiter::nearest_first(&mut fires, &mut distances);
    assert_eq!(
        fires,
        [ActorIndex(1), ActorIndex(3), ActorIndex(0), ActorIndex(2)]
    );
    let mut fires = [ActorIndex(0), ActorIndex(1)];
    let mut distances = [f32::NAN, 1.0];
    limiter::nearest_first(&mut fires, &mut distances);
    assert_eq!(fires, [ActorIndex(0), ActorIndex(1)]);
}

#[test]
fn a_fire_registers_with_the_limiter_and_sets_its_update_bit() {
    let mut world = TestWorld::new();
    register_with_limiter(&mut world, ACTOR, OTHER);
    assert_eq!(world.limiter.count, 1);
    assert_eq!(world.limiter.links[0].marker, Some(MarkerId(1)));
    assert_eq!(world.log, ["set_update_bit(0, true)"]);
}

#[test]
#[should_panic(expected = "fire sound limiter holds 16 fires")]
fn a_seventeenth_fire_panics() {
    let mut world = TestWorld::new();
    world.limiter.count = 16;
    register_with_limiter(&mut world, ACTOR, OTHER);
}

#[test]
fn the_limiter_lets_the_nearest_play() {
    let mut world = TestWorld::new();
    for (actor, x) in [(OTHER, 30.0), (THIRD, 10.0), (ActorIndex(3), 20.0)] {
        let record = world.actor(actor);
        record.position = Vec3::new(x, 0.0, 0.0);
        record.territory.set_kind_state(2);
    }
    world.fire.sound_far = 1000;
    world.limiter.count = 3;
    world.limiter.max_audible = 2;
    for (slot, actor) in [OTHER, THIRD, ActorIndex(3)].into_iter().enumerate() {
        world.limiter.links[slot].track(&world.framework, Some(MarkerId(actor.0 as u8)));
    }
    limiter_update(&mut world, ACTOR);
    let played: Vec<&String> = world
        .log
        .iter()
        .filter(|entry| entry.starts_with("loop_sound_at(0,"))
        .collect();
    assert_eq!(played.len(), 2);
    assert!(played[0].contains("x: 10.0"), "{played:?}");
    assert!(played[1].contains("x: 20.0"), "{played:?}");
    assert_eq!(world.limiter.count, 0);
    assert!(world.log.contains(&"set_update_bit(0, false)".to_string()));
}

#[test]
fn a_fire_exactly_at_the_far_radius_still_plays() {
    let mut world = TestWorld::new();
    let record = world.actor(ACTOR);
    record.position = Vec3::new(50.0, 0.0, 0.0);
    record.territory.set_kind_state(2);
    world.fire.sound_far = 50;
    update_fire_sound(&mut world, ACTOR);
    assert!(
        world.log.contains(&"play_source(5)".to_string()),
        "{:?}",
        world.log
    );
    // The first lookup of the sound asks with the table of sounds, the second (the source known) without.
    let asks: Vec<&String> = world
        .log
        .iter()
        .filter(|e| e.starts_with("loop_sound_at("))
        .collect();
    assert!(
        asks[0].starts_with("loop_sound_at(0,") && asks[0].ends_with("true)"),
        "{asks:?}"
    );
    assert!(
        asks[1].starts_with("loop_sound_at(5,") && asks[1].ends_with("false)"),
        "{asks:?}"
    );
    assert_eq!(
        world.framework.actors.get(ACTOR).loop_sound,
        Some(SourceId(5))
    );
    world.log.clear();
    world.actor(ACTOR).position = Vec3::new(50.01, 0.0, 0.0);
    update_fire_sound(&mut world, ACTOR);
    assert!(
        world.log.contains(&"stop_loop_sound(0)".to_string()),
        "{:?}",
        world.log
    );
}

#[test]
fn the_source_the_lookup_answers_is_kept_unless_it_is_zero() {
    for (answer, kept) in [
        (0u8, None),
        (1, Some(SourceId(1))),
        (200, Some(SourceId(200))),
    ] {
        let mut world = TestWorld::new();
        world.source_answer = answer;
        world.actor(ACTOR).territory.set_kind_state(2);
        world.fire.sound_far = 100;
        update_fire_sound(&mut world, ACTOR);
        assert_eq!(
            world.framework.actors.get(ACTOR).loop_sound,
            kept,
            "{answer}"
        );
        // A source of 0 is no source: nothing is set or played for it.
        assert!(
            !world.log.contains(&"play_source(0)".to_string()),
            "{answer}"
        );
        assert_eq!(
            world.log.contains(&format!("play_source({answer})")),
            answer != 0,
            "{answer}"
        );
    }
}

#[test]
fn a_silent_fire_stops_its_sound() {
    let mut world = TestWorld::new();
    update_fire_sound(&mut world, ACTOR);
    assert_eq!(world.log, ["listener_position()", "stop_loop_sound(0)"]);
}

#[test]
fn the_ageing_removes_a_finished_flame_and_looks_at_the_one_that_took_its_place() {
    let mut flames = vec![flame(8.9, 0, 0), flame(0.0, 10, 100), flame(1.0, 20, 50)];
    let retired = age_flames(&mut flames, &Vec3::ZERO, 0.1, 0.0, 0.0, 1.0e9);
    assert_eq!(
        retired.len(),
        1,
        "the last flame moved into the hole and its slot kept it"
    );
    assert_eq!(retired[0].0, 2);
    assert_eq!(retired[0].1.rise_speed, 20);
    assert_eq!(flames.len(), 2);
    assert_eq!(flames[0].rise_speed, 20);
    assert_eq!(flames[0].point.y, 52);
    assert_eq!(flames[1].point.y, 101);
    assert!((flames[0].frame - 2.5).abs() < 1e-6);
}

#[test]
fn the_ageing_keeps_a_finished_last_flame_in_its_slot_with_its_advanced_frame() {
    let mut flames = vec![flame(0.0, 10, 100), flame(8.9, 20, 50)];
    let retired = age_flames(&mut flames, &Vec3::ZERO, 0.1, 0.0, 0.0, 1.0e9);
    assert_eq!(flames.len(), 1);
    assert_eq!(retired.len(), 1);
    assert_eq!(retired[0].0, 1);
    assert!((retired[0].1.frame - 10.4).abs() < 1e-5);
    assert_eq!(retired[0].1.rise_speed, 20);
}

#[test]
fn the_ageing_pushes_a_far_flame_back() {
    let mut flames = vec![flame(0.0, 0, 0)];
    flames[0].point.x = 100;
    let _ = age_flames(&mut flames, &Vec3::ZERO, 0.1, 0.0, 10.0, 1600.0);
    assert_eq!(flames[0].point.x, 90);
}

#[test]
fn setting_fire_to_an_actor_tells_a_listening_source_and_defers_a_flamer() {
    let mut world = TestWorld::new();
    world.framework.markers.get_mut(MarkerId(2)).flags = 1; // has an actor
    set_on_fire(&mut world, OTHER, Some(MarkerId(2)));
    assert_eq!(
        world.log,
        [
            "send_message_to_marker(2, 0x92, 0)",
            "send_message(1, 0x2b, 1)"
        ]
    );
    assert_ne!(world.actor(OTHER).behaviour.0 & (1 << 24), 0);
    set_on_fire(&mut world, OTHER, None);
    assert_eq!(
        world.log.len(),
        2,
        "a burning actor is not set alight again"
    );
}

#[test]
fn a_source_that_does_not_listen_is_not_told() {
    let mut world = TestWorld::new();
    set_on_fire(&mut world, OTHER, Some(MarkerId(2)));
    assert_eq!(world.log, ["send_message(1, 0x2b, 1)"]);
}

#[test]
fn a_dying_actor_is_not_set_alight() {
    let mut world = TestWorld::new();
    world.actor(OTHER).lifecycle.set_pending_delete(true);
    set_on_fire(&mut world, OTHER, None);
    assert!(world.log.is_empty());
    assert_eq!(world.actor(OTHER).behaviour.0, 0);
}

#[test]
fn the_deferred_spawn_makes_a_flamer_that_ramps_up() {
    let mut world = TestWorld::new();
    spawn_flamer(&mut world, &[1, 0]);
    assert_eq!(
        world.log,
        ["actor_of_marker(1)", "spawn_actor_at(0x3a2, 1)"]
    );
    assert_eq!(world.flamer.victim.marker, Some(MarkerId(1)));
    let record = world.actor(THIRD);
    assert!((4.0..=6.0).contains(&record.timer));
    assert_eq!(record.territory.kind_state(), 1);
}

#[test]
fn the_deferred_spawn_stops_when_the_spawn_fails() {
    let mut world = TestWorld::new();
    world.spawn_ok = false;
    spawn_flamer(&mut world, &[1, 0]);
    assert_eq!(world.flamer.victim.marker, None);
}

#[test]
fn extinguishing_tells_the_victim_and_starts_the_end() {
    let mut world = TestWorld::new();
    world.actor(OTHER).behaviour.0 = 1 << 24;
    world
        .flamer
        .victim
        .track(&world.framework, Some(MarkerId(1)));
    flamer::extinguish(&mut world, ACTOR);
    assert_eq!(world.actor(OTHER).behaviour.0, 0);
    assert_eq!(world.log, ["send_message(1, 0x2b, 0)"]);
    assert_eq!(world.flamer.victim.marker, None);
    assert_eq!(world.actor(ACTOR).territory.kind_state(), 3);
}

#[test]
fn the_flamer_without_a_victim_still_asks_for_points_and_stops_on_none() {
    let mut world = TestWorld::new();
    world.flamer.timer = 4;
    let batches = flamer::spawn_flamer_flames(&mut world, ACTOR, None);
    assert_eq!(batches, 1);
    assert_eq!(world.log, ["surface_points(None, 2, 4, 0)"]);
}

#[test]
fn the_flamer_adds_the_points_it_is_given_and_asks_again() {
    let mut world = TestWorld::new();
    world.flamer.timer = 3;
    world
        .surfaces
        .push_back((vec![Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0)], 2));
    world
        .surfaces
        .push_back((vec![Vec3::new(7.0, 8.0, 9.0)], 1));
    let batches = flamer::spawn_flamer_flames(&mut world, ACTOR, Some(OTHER));
    assert_eq!(batches, 2);
    assert_eq!(world.flamer.flames.len(), 3);
    assert_eq!(world.flamer.cursor, 2);
    assert_eq!(
        world.log,
        [
            "surface_points(Some(1), 2, 3, 0)",
            "surface_points(Some(1), 2, 1, 1)"
        ]
    );
}

#[test]
fn a_flamer_with_enough_flames_asks_for_none() {
    let mut world = TestWorld::new();
    world.flamer.timer = 1;
    world.flamer.flames.push(FireFlame::default());
    assert_eq!(flamer::spawn_flamer_flames(&mut world, ACTOR, None), 1);
    assert!(world.log.is_empty());
}

#[test]
fn the_flamer_light_is_only_set_while_it_may_be_seen() {
    let mut world = TestWorld::new();
    world.flamer.placed = true;
    world.visible.extend([false, false]);
    flamer::update_flamer_light(&mut world, ACTOR, None);
    assert_eq!(
        world.calls(),
        ["actor_sphere_visible", "block_sphere_visible"]
    );
    world.log.clear();
    world.visible.extend([false, true]);
    flamer::update_flamer_light(&mut world, ACTOR, None);
    assert_eq!(
        world.calls(),
        [
            "actor_sphere_visible",
            "block_sphere_visible",
            "set_light_position",
            "set_light_colour",
            "set_light_radii"
        ]
    );
}

#[test]
fn the_torch_flame_follows_the_bone_while_drawn() {
    let mut world = TestWorld::new();
    let mut gfx = bt_render::gfx::display_list::DisplayList::default();
    static_torch::torch_draw(&mut world, ACTOR, &mut gfx);
    assert_eq!(world.log, ["draw_actor(0)"]);
    world.actor(ACTOR).activity.set_drawn_this_frame(true);
    static_torch::torch_draw(&mut world, ACTOR, &mut gfx);
    assert_eq!(world.point, Vec3::new(1.0, 12.0, 3.0));
    assert_eq!(
        &world.log[1..],
        [
            "draw_actor(0)",
            "bone_position(5)",
            "has_flame()",
            "draw_flame(0)"
        ]
    );
}

#[test]
fn the_torch_sound_plays_at_the_flame_while_drawn_else_at_the_actor() {
    let mut world = TestWorld::new();
    world.actor(ACTOR).position = Vec3::new(9.0, 9.0, 9.0);
    world.point = Vec3::new(1.0, 1.0, 1.0);
    static_torch::update_torch_sound(&mut world, ACTOR);
    world.actor(ACTOR).activity.set_drawn_this_frame(true);
    static_torch::update_torch_sound(&mut world, ACTOR);
    assert!(world.log[0].contains("x: 9.0"));
    assert!(world.log[1].contains("x: 1.0"));
}

#[test]
fn removing_a_torch_frees_what_it_holds() {
    let mut world = TestWorld::new();
    world.actor(ACTOR).loop_sound = Some(bt_audio::sfx::SourceId(4));
    static_torch::torch_remove(&mut world, ACTOR);
    assert_eq!(
        world.log,
        ["has_flame()", "free_flame(0)", "finish_source(4)"]
    );
    assert_eq!(world.actor(ACTOR).loop_sound, None);
    world.log.clear();
    world.flame_exists = false;
    static_torch::torch_remove(&mut world, ACTOR);
    assert_eq!(world.log, ["has_flame()"]);
}

#[test]
fn the_messages_answer_only_to_the_reload() {
    let mut world = TestWorld::new();
    assert_eq!(
        static_torch::torch_on_message(&mut world, ACTOR, Message(1), 0),
        0
    );
    assert_eq!(
        flamer::flamer_on_message(&mut world, ACTOR, Message(1), 0),
        0
    );
    assert_eq!(fire::fire_on_message(&mut world, ACTOR, Message(1), 0), 0);
    assert!(world.log.is_empty());
    assert_eq!(
        static_torch::torch_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(
        flamer::flamer_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(
        fire::fire_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert!(world.log[0].starts_with("create_flame(0, 1, 15, 0x9eb)"));
}

/// An initialised fire of the test world (capacity 4, no special flags), burning (the state of the ramp).
fn burning_fire(flags: u16) -> TestWorld {
    let mut world = TestWorld::new();
    fire::init_fire(&mut world, ACTOR, 1.0, 40.0, 4, FireFlags(flags));
    world.log.clear();
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(2);
    world
}

#[test]
fn a_fire_remembers_whether_it_was_placed_in_the_special_map() {
    let mut world = TestWorld::new();
    world.map = 0xED;
    fire::init_fire(&mut world, ACTOR, 1.0, 40.0, 4, FireFlags(0));
    assert_ne!(world.framework.actors.get(ACTOR).lifecycle.0 & (1 << 20), 0);
    world.map = 0x12;
    fire::init_fire(&mut world, ACTOR, 1.0, 40.0, 4, FireFlags(0));
    assert_eq!(world.framework.actors.get(ACTOR).lifecycle.0 & (1 << 20), 0);
}

#[test]
fn a_scalding_fire_next_to_a_wading_player_bursts_into_steam() {
    let mut world = burning_fire(FireFlags::SCALDS);
    update_fire_limit_for_test(&mut world);
    assert!(world.calls().contains(&"steam_burst"));
    assert!(
        world
            .log
            .contains(&"player_state_query(0, 0x51)".to_string())
    );
    assert!(world.log.contains(&"steam_burst(0, 0.75)".to_string()));
    let mut quiet = burning_fire(0);
    update_fire_limit_for_test(&mut quiet);
    assert!(!quiet.calls().contains(&"steam_burst"));
}

/// The ramp of the limit, the first thing a frame does to it (the rest of the frame needs the sine table).
fn update_fire_limit_for_test(world: &mut TestWorld) {
    fire::ramp_fire_limit(world, ACTOR, 0);
    assert_eq!(world.fire.limit, 2);
}
