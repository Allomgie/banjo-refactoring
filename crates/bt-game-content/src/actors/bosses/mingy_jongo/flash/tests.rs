//! Unit tests of the flash: its whole life, its draw and its hooks.

use super::super::tests::{PART, TestWorld, part_world};
use super::*;

fn flash() -> TestWorld {
    let mut world = part_world(FlashLocal::default());
    first_update(&mut world, PART);
    world
}

fn local_of(world: &TestWorld) -> FlashLocal {
    *local::<TestWorld, FlashLocal>(world, PART)
}

#[test]
fn it_grows_flickers_fades_and_removes_itself() {
    let mut world = flash();
    assert_eq!(state_of(&world, PART), step::GROWING);
    assert_eq!(
        local_of(&world),
        FlashLocal {
            timer: 0.3,
            brightness: 0.0
        }
    );
    world.answer("frame_delta", &[0.15, 1.0, 0.0, 1.0, 0.1, 1.0]);
    update(&mut world, PART);
    update(&mut world, PART);
    assert_eq!(state_of(&world, PART), step::FLICKERING);
    assert_eq!(
        local_of(&world),
        FlashLocal {
            timer: 0.15,
            brightness: 1.0
        }
    );
    assert_eq!(world.framework.actors.get(PART).scale, 1.0);
    update(&mut world, PART);
    assert_eq!(world.framework.actors.get(PART).scale, 0.75);
    update(&mut world, PART);
    assert_eq!(state_of(&world, PART), step::FADING);
    assert_eq!(local_of(&world).timer, 0.2);
    assert_eq!(world.framework.actors.get(PART).scale, 1.0);
    update(&mut world, PART);
    update(&mut world, PART);
    assert_eq!(state_of(&world, PART), step::DONE);
    assert_eq!(local_of(&world).brightness, 0.0);
    assert!(!world.framework.actors.get(PART).lifecycle.pending_delete());
    update(&mut world, PART);
    assert!(world.framework.actors.get(PART).lifecycle.pending_delete());
}

#[test]
fn a_dark_flash_still_fades_for_a_moment() {
    let mut world = flash();
    set_step(&mut world, PART, step::FADING);
    assert_eq!(local_of(&world).timer, 0.01);
}

#[test]
fn it_is_drawn_upright_at_the_hand_of_its_boss() {
    let mut world = flash();
    world.block_mut().hand = Vec3::new(7.0, 8.0, 9.0);
    world.framework.actors.get_mut(PART).rotation = Vec3::new(1.0, 1.0, 1.0);
    world.framework.actors.get_mut(PART).scale = 0.75;
    world.answer("model_of", &[5.0]);
    draw(&mut world, PART, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "set_pre_draw_by_message ActorIndex(1)",
            "model_of MarkerId(1)",
            "draw_model Some(Vec3 { x: 7.0, y: 8.0, z: 9.0 }) Some(Vec3 { x: 0.0, y: 0.0, z: 0.0 }) 0.75 Some(AssetRef(5))",
        ]
    );
}

#[test]
fn the_pre_draw_sets_the_brightness_as_alpha() {
    let mut world = flash();
    flash_mut(&mut world, PART).brightness = 0.5;
    assert_eq!(on_message(&mut world, PART, Message::PRE_DRAW, 0), 1);
    assert_eq!(world.take(), ["set_env_alpha 127", "set_render_mode 2"]);
    assert_eq!(on_message(&mut world, PART, Message::SHOT, 0), 0);
    assert!(world.take().is_empty());
}

#[test]
fn the_hooks_are_the_flashs() {
    let mut world = flash();
    let info = info::<TestWorld>();
    info.alternative_update.expect("the path follower")(&mut world, PART);
    info.on_remove.expect("the removal")(&mut world, PART);
    assert_eq!(world.take(), ["follow_path ActorIndex(1)"]);
}
