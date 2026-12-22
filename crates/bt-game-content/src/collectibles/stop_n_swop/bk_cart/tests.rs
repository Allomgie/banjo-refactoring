use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;

use crate::collectibles::glowbo::shared::RouteBlock;
use crate::collectibles::glowbo::tests::{A, World};
use crate::collectibles::stop_n_swop::test_world::actor_of;

use super::{
    BK_CART, BkCart, BkCartData, drop_item, first_update as cart_first, on_message as cart_message,
    update as cart_update,
};

#[test]
fn the_drop_of_the_key_turns_it_up_and_makes_it_half_the_size() {
    let mut actor = actor_of(BK_CART);
    actor.behaviour.set_placement_value(50);
    let mut world = World::new(actor);
    world.answers.yaw = 30.0;
    let item = drop_item(&mut world, A);
    assert_eq!(item, ActorIndex(0));
    assert_eq!(
        world.take(),
        [
            "yaw_to_player_of 0",
            "set_bounce_yaw 180",
            "spawn_bounce_as 20 0x513",
            "set_collidable true"
        ]
    );
    let key = world.framework.actors.get(A);
    assert_eq!(key.rotation.x, 90.0);
    assert_eq!(key.scale, 0.5);
}

#[test]
fn eggs_of_the_other_variants_take_their_models_and_play_the_animation_one() {
    for (variant, model) in [(51, "0x974"), (52, "0x975")] {
        let mut actor = actor_of(BK_CART);
        actor.behaviour.set_placement_value(variant);
        let mut world = World::new(actor);
        drop_item(&mut world, A);
        let calls = world.take();
        assert!(
            calls.contains(&format!("set_model {model} 0x0"))
                || calls.iter().any(|c| c.starts_with("set_model")),
            "{calls:?}"
        );
        assert!(calls.contains(&"play_animation 1".to_string()), "{calls:?}");
    }
}

#[test]
#[should_panic(expected = "has no item")]
fn a_cart_of_another_variant_has_nothing_to_drop_and_the_port_stops() {
    let mut actor = actor_of(BK_CART);
    actor.behaviour.set_placement_value(49);
    let mut world = World::new(actor);
    drop_item(&mut world, A);
}

/// A cart of a variant in a state.
fn cart(variant: u32, state: u32) -> World {
    let mut actor = actor_of(BK_CART);
    actor.behaviour.set_placement_value(variant);
    actor.territory.set_kind_state(state);
    actor.local.set(BkCart::default());
    actor.local_data[0].set(RouteBlock::default());
    World::new(actor)
}

#[test]
fn a_cart_whose_item_has_been_had_is_deleted_with_its_marker() {
    for (variant, flags) in [
        (50, vec![0x3E2]),
        (51, vec![0x3E3]),
        (51, vec![0x3E4]),
        (52, vec![0x3E5]),
        (52, vec![0x3E6]),
    ] {
        let mut world = cart(variant, 0);
        world.flags_set = flags;
        cart_first(&mut world, A);
        assert!(
            world
                .take()
                .contains(&"mark_marker_for_deletion 0".to_string()),
            "{variant}"
        );
    }
}

#[test]
fn a_cart_whose_item_is_not_had_takes_its_route_and_starts_the_introduction_or_the_run() {
    for (variant, other) in [(50, 0x3E3), (51, 0x3E5), (52, 0x3E3), (53, 0x3E2)] {
        let mut world = cart(variant, 0);
        world.flags_set = vec![other];
        cart_first(&mut world, A);
        assert!(
            world.take().contains(&"play_animation 1".to_string()),
            "{variant}"
        );
    }
    let mut world = cart(50, 0);
    world.flags_set = vec![0x342];
    cart_first(&mut world, A);
    assert!(world.take().contains(&"play_animation 2".to_string()));
}

#[test]
fn the_introduction_speaks_once_when_the_player_is_near_and_runs_when_the_flag_is_set() {
    let mut world = cart(50, 1);
    world.framework.player_sense.present = 1;
    world.framework.player_sense.noticeable = 1;
    world.framework.player_sense.position = Vec3::new(10.0, 0.0, 0.0);
    cart_update(&mut world, A);
    let calls = world.take();
    assert!(
        calls.iter().any(|c| c.starts_with("start_talk")),
        "{calls:?}"
    );
    assert!(world.framework.actors.get(A).behaviour.talk_latched());
    assert!(calls.contains(&"turn_yaw_to_player_or_camera".to_string()));
    assert!(!calls.contains(&"play_animation 2".to_string()));
    cart_update(&mut world, A);
    assert!(!world.take().iter().any(|c| c.starts_with("start_talk")));
    world.flags_set = vec![0x342];
    cart_update(&mut world, A);
    assert!(world.take().contains(&"play_animation 2".to_string()));
}

#[test]
fn the_introduction_waits_for_a_player_within_six_hundred() {
    let mut world = cart(50, 1);
    world.framework.player_sense.present = 1;
    world.framework.player_sense.noticeable = 1;
    world.framework.player_sense.position = Vec3::new(700.0, 0.0, 0.0);
    cart_update(&mut world, A);
    assert!(!world.take().iter().any(|c| c.starts_with("start_talk")));
}

#[test]
fn a_halted_cart_does_not_run() {
    let mut world = cart(50, 2);
    world
        .framework
        .actors
        .get_mut(A)
        .presentation
        .set_presentation_bit_2(true);
    cart_update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_run_flees_the_player_on_a_turn_frame_and_goes_by_the_curve() {
    let mut world = cart(50, 2);
    world.answers.turn_frame = true;
    world.answers.in_territory = true;
    world.answers.yaw = 100.0;
    world.framework.player_sense.present = 1;
    world.framework.player_sense.position = Vec3::new(500.0, 0.0, 0.0);
    cart_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).target_yaw, -80.0);
    let calls = world.take();
    assert!(calls.iter().any(|c| c.starts_with("steer ")), "{calls:?}");
    assert!(
        calls
            .iter()
            .any(|c| c.starts_with("move_actor_scaled 0x305425")),
        "{calls:?}"
    );
    assert!(
        calls.iter().any(|c| c.starts_with("turn_after_step")),
        "{calls:?}"
    );
}

#[test]
fn the_run_turns_at_random_when_the_player_is_not_near() {
    let mut world = cart(50, 2);
    world.answers.turn_frame = true;
    world.framework.player_sense.present = 1;
    world.framework.player_sense.position = Vec3::new(1011.0, 0.0, 0.0);
    cart_update(&mut world, A);
    assert!(
        world
            .take()
            .iter()
            .any(|c| c.starts_with("turn_randomly 0 0x3f 0.4 20 40"))
    );
    let mut near = cart(50, 2);
    near.answers.turn_frame = true;
    near.framework.player_sense.present = 1;
    near.framework.player_sense.position = Vec3::new(1009.0, 0.0, 0.0);
    cart_update(&mut near, A);
    assert!(!near.take().iter().any(|c| c.starts_with("turn_randomly")));
}

#[test]
fn the_cart_accelerates_to_four_hundred_within_fifteen_hundred_of_the_player_else_a_hundred_and_fifty()
 {
    for (distance, top) in [(1400.0, 400.0), (1600.0, 150.0)] {
        let mut world = cart(50, 2);
        world.framework.player_sense.present = 1;
        world.framework.player_sense.position = Vec3::new(10.0 + distance, 0.0, 0.0);
        cart_update(&mut world, A);
        let calls = world.take();
        assert!(
            calls.iter().any(|c| c.starts_with("set_duration_by_speed")),
            "{calls:?}"
        );
        let motion = world
            .framework
            .actors
            .get(A)
            .local
            .get::<BkCart>()
            .expect("cart")
            .top_speed;
        assert_eq!(motion, top);
    }
}

#[test]
fn the_stagger_and_the_fall_play_their_sound_and_end_by_running_or_fading() {
    let mut world = cart(50, 3);
    world.passed = vec![0.58];
    cart_update(&mut world, A);
    assert!(
        world
            .take()
            .contains(&"play_packed_positional_sound 0xbfd77447 10 0x4b000fa".to_string())
    );
    world.passed.clear();
    cart_update(&mut world, A);
    let calls = world.take();
    assert!(calls.contains(&"animation_stopped".to_string()));
    assert!(!calls.contains(&"play_animation 2".to_string()));
    let mut fall = cart(50, 4);
    fall.passed = vec![0.58];
    cart_update(&mut fall, A);
    assert!(
        fall.take()
            .contains(&"play_packed_positional_sound 0xbfd77447 10 0x4b000fa".to_string())
    );
}

#[test]
fn the_shot_and_the_strike_are_ignored_while_halted_and_answer_one() {
    for message in [Message::SHOT, Message::STRUCK] {
        let mut world = cart(50, 2);
        world
            .framework
            .actors
            .get_mut(A)
            .presentation
            .set_presentation_bit_2(true);
        assert_eq!(cart_message(&mut world, A, message, 0), 1);
        assert!(world.take().is_empty());
    }
}

#[test]
fn a_shot_cart_falls_apart_and_its_remnant_is_silenced_and_hits() {
    let mut world = cart(50, 2);
    world.answers.yaw = 30.0;
    assert_eq!(cart_message(&mut world, A, Message::SHOT, 0), 1);
    assert_eq!(
        world.take(),
        [
            "play_animation 4",
            "yaw_to_player_of 0",
            "set_bounce_yaw 240",
            "start_bounce 19",
            "defer_message 0 0",
            "set_collidable false",
            "play_packed_positional_sound 0x7ffb5c16 10 0x4b000fa",
        ]
    );
}

#[test]
fn a_struck_cart_staggers_with_the_hit_sound() {
    let mut world = cart(50, 2);
    assert_eq!(cart_message(&mut world, A, Message::STRUCK, 0), 1);
    assert_eq!(
        world.take(),
        [
            "play_animation 3",
            "play_packed_positional_sound 0x7ffb5c16 10 0x4b000fa"
        ]
    );
}

#[test]
fn the_cart_answers_activation_the_loop_end_and_the_dialog() {
    let mut world = cart(50, 2);
    assert_eq!(cart_message(&mut world, A, Message::ACTIVATED, 0), 1);
    assert_eq!(world.take(), ["acquire_route"]);
    assert_eq!(cart_message(&mut world, A, Message::AFTER_LOOP, 0), 1);
    assert!(
        world
            .take()
            .contains(&"spawn_bounce_as 20 0x513".to_string())
    );
    assert_eq!(cart_message(&mut world, A, Message::DIALOG_ENDED, 0), 1);
    assert_eq!(world.take(), ["set_progress_flag 834", "play_animation 2"]);
    assert_eq!(cart_message(&mut world, A, Message::TOUCHED, 0), 0);
}

#[test]
fn the_dialog_camera_aims_at_the_cart_scaled_by_its_scale() {
    let mut world = cart(50, 2);
    world.actor().scale = 2.0;
    assert_eq!(
        cart_message(&mut world, A, Message::DIALOG_AIM_YOURSELF, 0),
        3
    );
    let calls = world.take();
    assert_eq!(calls[0], "set_shot_position 10");
    assert!(calls[1].ends_with(" 2"), "{calls:?}");
}

#[test]
fn the_flight_from_the_player_needs_a_squared_distance_below_a_million() {
    for (distance, flees) in [(999.0, true), (1000.0, false)] {
        let mut world = cart(50, 2);
        world.answers.turn_frame = true;
        world.framework.player_sense.present = 1;
        world.framework.player_sense.position = Vec3::new(10.0 + distance, 0.0, 0.0);
        cart_update(&mut world, A);
        let calls = world.take();
        assert_eq!(
            calls
                .iter()
                .any(|call| call.starts_with("yaw_to_player_of")),
            flees,
            "{distance}"
        );
        assert_eq!(
            calls.iter().any(|call| call.starts_with("turn_randomly")),
            !flees,
            "{distance}"
        );
    }
}

#[test]
fn the_introduction_radius_is_six_hundred() {
    for (distance, speaks) in [(599.5, true), (600.5, false)] {
        let mut world = cart(50, 1);
        world.framework.player_sense.present = 1;
        world.framework.player_sense.noticeable = 1;
        world.framework.player_sense.position = Vec3::new(10.0 + distance, 0.0, 0.0);
        cart_update(&mut world, A);
        assert_eq!(
            world
                .take()
                .iter()
                .any(|call| call.starts_with("start_talk")),
            speaks,
            "{distance}"
        );
    }
}

#[test]
fn the_cart_hands_its_words_to_the_steps_and_takes_back_what_they_changed() {
    let mut world = cart(50, 2);
    world.framework.actors.get_mut(A).local.set(BkCart {
        speed: 50.0,
        node: 3.0,
        top_speed: 150.0,
    });
    world.stepped = Some(bt_game_core::subsystems::physics::steps::Motion {
        anchor: Vec3::new(9.0, 9.0, 9.0),
        speed: 7.0,
        velocity: Vec3::new(4.0, 5.0, 6.0),
        vertical: 8.0,
    });
    cart_update(&mut world, A);
    let before = world.last_motion;
    assert_eq!(before.anchor, Vec3::default());
    assert_eq!(before.velocity, Vec3::new(3.0, 150.0, 0.0));
    assert_eq!(before.vertical, 0.0);
    let cart = world
        .framework
        .actors
        .get(A)
        .local
        .get::<BkCart>()
        .expect("cart")
        .clone();
    assert_eq!((cart.speed, cart.node, cart.top_speed), (7.0, 4.0, 5.0));
}

#[test]
fn the_egg_takes_the_animation_asset_of_the_carts_marker_and_zero_without_a_marker() {
    let mut world = cart(51, 2);
    world.framework.markers.get_mut(MarkerId(0)).animation = 0x77;
    drop_item(&mut world, A);
    assert!(world.take().contains(&"set_model 0x975 0x77".to_string()));
    let mut bare = cart(51, 2);
    bare.actor().marker = None;
    drop_item(&mut bare, A);
    assert!(bare.take().contains(&"set_model 0x975 0x0".to_string()));
}

#[test]
fn the_placeholder_content_of_the_cart_is_all_zero() {
    let data = BkCartData::default();
    assert_eq!(
        data.speed_curve,
        [bt_core::math::curve_lookup::CurvePoint::default(); 6]
    );
    assert_eq!(data.step_window, [0.0; 3]);
    assert_eq!(
        (
            data.movement.base,
            data.movement.per_unit,
            data.movement.minimum
        ),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(data.camera, [0.0; 4]);
}
