use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;

use crate::collectibles::glowbo::tests::{A, World};
use crate::collectibles::stop_n_swop::test_world::actor_of;

use super::{
    EGG, EggColour, EggsData, first_update as egg_first, on_message as egg_message, sparkle,
    update as egg_update,
};
use crate::collectibles::stop_n_swop::before_terminator;

#[test]
fn the_models_name_the_three_eggs_and_no_other_model_is_an_egg() {
    assert_eq!(EggColour::of_model(0x974), Some(EggColour::Pink));
    assert_eq!(EggColour::of_model(0x975), Some(EggColour::Blue));
    assert_eq!(EggColour::of_model(0x976), Some(EggColour::Yellow));
    assert_eq!(EggColour::of_model(0x973), None);
    assert_eq!(EggColour::of_model(0x977), None);
}

#[test]
fn the_idle_windows_end_at_their_terminator() {
    assert_eq!(
        before_terminator(&[0.0, 0.08, -1.0, 0.5, -1.0]),
        [0.0, 0.08]
    );
    assert_eq!(before_terminator(&[-1.0]), [] as [f32; 0]);
    assert_eq!(before_terminator(&[0.25, 0.5]), [0.25, 0.5]);
}

#[test]
fn the_sparkle_takes_the_particles_of_the_colour_and_spawns_twenty() {
    let mut world = World::new(actor_of(EGG));
    world.content.collectibles.eggs = EggsData::default();
    world.framework.markers.get_mut(MarkerId(0)).model = 0x975;
    sparkle(&mut world, A);
    let calls = world.take();
    assert_eq!(calls.first().map(String::as_str), Some("new_emitter 20"));
    assert!(
        calls.contains(&"set_emitter_asset 3 0x9e0".to_string()),
        "{calls:?}"
    );
    assert_eq!(calls.last().map(String::as_str), Some("spawn_particles 20"));
}

fn egg_of(model: u16) -> World {
    let mut world = World::new(actor_of(EGG));
    world.framework.markers.get_mut(MarkerId(0)).model = model;
    world
}

#[test]
fn the_touch_of_a_pink_egg_sets_its_flag_shows_its_line_gives_the_item_and_sparkles() {
    let mut world = egg_of(0x974);
    assert_eq!(egg_message(&mut world, A, Message::TOUCHED, 0), 1);
    let calls = world.take();
    assert_eq!(calls[0], "set_progress_flag 997");
    assert_eq!(calls[1], "start_talk 0x1552 4 111");
    assert_eq!(
        calls[2],
        format!(
            "add_item {}",
            bt_game_core::collectibles::inventory::ItemId::SECRET_EGGS.0
        )
    );
    assert_eq!(calls[3], "new_emitter 20");
    assert_eq!(
        &calls[calls.len() - 2..],
        ["start_track 14", "mark_marker_for_deletion 0"]
    );
}

#[test]
fn the_touch_of_a_blue_egg_sets_the_blue_flag_and_shows_the_blue_line() {
    let mut world = egg_of(0x975);
    egg_message(&mut world, A, Message::TOUCHED, 0);
    let calls = world.take();
    assert_eq!(calls[0], "set_progress_flag 995");
    assert_eq!(calls[1], "start_talk 0x1551 4 111");
}

#[test]
fn the_touch_of_a_yellow_egg_sets_no_flag_and_shows_no_line() {
    let mut world = egg_of(0x976);
    egg_message(&mut world, A, Message::TOUCHED, 0);
    let calls = world.take();
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("set_progress_flag") || call.starts_with("start_talk"))
    );
    assert!(calls[0].starts_with("add_item"));
}

#[test]
fn the_hatch_message_starts_the_hatch_unless_it_runs() {
    let mut world = egg_of(0x976);
    assert_eq!(egg_message(&mut world, A, Message::DONE_WITH_EGG, 0), 1);
    assert_eq!(world.take(), ["play_animation 2"]);
    assert_eq!(egg_message(&mut world, A, Message::DONE_WITH_EGG, 0), 1);
    assert!(world.take().is_empty());
}

#[test]
fn the_pre_draw_picks_the_part_of_the_states_animation_row() {
    let mut world = egg_of(0x974);
    world.content.collectibles.eggs.animation_ids = [0, 0x1D4, 0x1D5];
    for (state, expected) in [(0, None), (1, Some(1)), (2, Some(2))] {
        world.actor().territory.set_kind_state(state);
        assert_eq!(egg_message(&mut world, A, Message::PRE_DRAW, 0), 1);
        let mut want = vec!["standard_pre_draw".to_string()];
        if let Some(value) = expected {
            want.push(format!("set_part_selector 1 {value}"));
        }
        assert_eq!(world.take(), want, "state {state}");
    }
}

#[test]
fn another_message_is_not_handled_by_an_egg() {
    let mut world = egg_of(0x974);
    assert_eq!(egg_message(&mut world, A, Message::ACTIVATED, 0), 0);
    assert!(world.take().is_empty());
}

/// An egg of a model in a state; hatching means the presentation's bit 5.
fn egg_in(model: u16, state: u32, hatching: bool) -> World {
    let mut world = egg_of(model);
    world.actor().territory.set_kind_state(state);
    world.actor().presentation.set_overlay_resident(hatching);
    world.content.collectibles.eggs.idle_windows = ([0.1, 0.2, -1.0, 0.0, 0.0], [0.5, -1.0, 0.0]);
    world
}

#[test]
fn an_egg_that_does_not_hatch_does_nothing_in_the_first_update() {
    let mut world = egg_in(0x976, 0, false);
    egg_first(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn a_hatching_egg_is_not_collidable_until_the_yellow_egg_has_hatched_and_then_is_deleted() {
    let mut world = egg_in(0x976, 0, true);
    egg_first(&mut world, A);
    assert_eq!(world.take(), ["flag_is_set 999", "set_collidable false"]);
    world.flags_set = vec![0x3E7];
    egg_first(&mut world, A);
    assert_eq!(
        world.take(),
        ["flag_is_set 999", "mark_marker_for_deletion 0"]
    );
}

#[test]
fn the_idle_egg_plays_the_first_sound_of_its_first_window_else_the_second() {
    let mut world = egg_in(0x976, 1, false);
    world.passed = vec![0.2];
    egg_update(&mut world, A);
    assert_eq!(
        world.take(),
        ["play_packed_positional_sound 0xf2efa53f 10 0x4b000fa"]
    );
    world.passed = vec![0.5];
    egg_update(&mut world, A);
    assert_eq!(
        world.take(),
        ["play_packed_positional_sound 0xbfcfa53d 10 0x4b000fa"]
    );
    world.passed.clear();
    egg_update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_window_terminator_ends_the_idle_windows() {
    let mut world = egg_in(0x976, 1, false);
    world.passed = vec![0.0];
    egg_update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn a_hatching_egg_tells_the_player_standing_on_it_and_not_nobody() {
    let mut world = egg_in(0x976, 1, true);
    egg_update(&mut world, A);
    assert_eq!(
        world.take(),
        ["player_standing_on 0", "send_interrupt_from 0 0x53 0"]
    );
    world.nobody_stands = true;
    egg_update(&mut world, A);
    assert_eq!(world.take(), ["player_standing_on 0"]);
}

#[test]
fn the_hatch_sounds_sparkles_and_pushes_the_player_of_a_hatching_egg() {
    let mut world = egg_in(0x976, 2, true);
    world.passed = vec![0.32, 0.4];
    egg_update(&mut world, A);
    let calls = world.take();
    assert_eq!(calls[0], "animation_passed 0.32");
    assert_eq!(
        calls[1],
        "play_packed_positional_sound 0x7fff4561 10 0x4b000fa"
    );
    assert_eq!(calls[2], "animation_passed 0.4");
    assert_eq!(calls[3], "new_emitter 20");
    assert_eq!(
        &calls[calls.len() - 2..],
        ["spawn_particles 20", "push_from_point 0 9 10"]
    );
}

#[test]
fn an_egg_that_does_not_hatch_sparkles_without_the_push() {
    let mut world = egg_in(0x976, 2, false);
    world.passed = vec![0.4];
    egg_update(&mut world, A);
    let calls = world.take();
    assert!(calls.contains(&"new_emitter 20".to_string()));
    assert!(!calls.iter().any(|call| call.starts_with("push_from_point")));
}

#[test]
fn at_the_end_of_the_hatch_the_flag_is_set_once_and_the_egg_fades() {
    let mut world = egg_in(0x976, 2, true);
    world.stopped = true;
    egg_update(&mut world, A);
    let calls = world.take();
    assert!(
        calls.contains(&"set_progress_flag 999".to_string()),
        "{calls:?}"
    );
    assert_eq!(
        world.framework.actors.get(A).presentation.fade_state(),
        FadeState::OutAndDelete
    );
    let mut done = egg_in(0x976, 2, true);
    done.stopped = true;
    done.flags_set = vec![0x3E7];
    egg_update(&mut done, A);
    assert!(!done.take().contains(&"set_progress_flag 999".to_string()));
    assert_eq!(
        done.framework.actors.get(A).presentation.fade_state(),
        FadeState::OutAndDelete
    );
}

#[test]
fn at_the_end_of_the_hatch_an_egg_that_does_not_hatch_only_fades() {
    let mut world = egg_in(0x974, 2, false);
    world.stopped = true;
    egg_update(&mut world, A);
    assert!(
        !world
            .take()
            .iter()
            .any(|call| call.starts_with("set_progress_flag"))
    );
    assert_eq!(
        world.framework.actors.get(A).presentation.fade_state(),
        FadeState::OutAndDelete
    );
}

#[test]
fn a_hatch_that_is_running_does_not_fade_the_egg() {
    let mut world = egg_in(0x976, 2, true);
    egg_update(&mut world, A);
    assert_eq!(
        world.framework.actors.get(A).presentation.fade_state(),
        FadeState::None
    );
}

#[test]
fn the_hatch_tells_the_listener_of_the_hatch_and_only_it() {
    let mut world = egg_in(0x976, 2, true);
    let listener = {
        let mut actor = actor_of(ActorId(0x514));
        actor.behaviour.set_accepts_messages(true);
        actor
    };
    let other = {
        let mut actor = actor_of(ActorId(0x515));
        actor.behaviour.set_accepts_messages(true);
        actor
    };
    let egg = world.framework.actors.get(A).clone();
    world.framework.actors =
        bt_game_core::actors::framework::Actors::from_actors(vec![egg, listener, other]);
    world.info.on_message = Some(|world, actor, message, argument| {
        world.log(format!("heard {} {} {argument}", actor.0, message.0));
        1
    });
    world.stopped = true;
    egg_update(&mut world, A);
    let calls = world.take();
    assert!(calls.contains(&"heard 1 24 1".to_string()), "{calls:?}");
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.starts_with("heard"))
            .count(),
        1,
        "{calls:?}"
    );
}
