//! Unit tests of the spell: a whole flight's rules, its light and its hooks.

use super::super::tests::{MAIN, PART, TestWorld, part_world};
use super::*;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_game_core::actors::framework::flags::FadeState;

const WALL: f32 = 32.0;

/// A spell in flight at the origin, whose boss aims at `target`. The sines are the zeros every test of
/// this crate installs, so the spell keeps its place; the oracle checks where it flies.
fn flying(target: Vec3) -> TestWorld {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    let mut world = part_world(Motion {
        speed: 1000.0,
        ..Motion::default()
    });
    world.actor().local.set(MingyLocal {
        target,
        ..MingyLocal::default()
    });
    let spell = world.framework.actors.get_mut(PART);
    spell.territory.set_kind_state(FLYING);
    spell.timer = LIFETIME;
    world
}

fn motion(world: &mut TestWorld) -> &mut Motion {
    local_mut::<TestWorld, Motion>(world, PART)
}

#[test]
fn a_weakened_boss_casts_spells_that_home_longer_and_turn_harder() {
    for (health, homing, share) in [(4, 0.5, 0.799_987_8), (5, 0.25, 0.399_993_9)] {
        let mut world = part_world(Motion::default());
        world.block_mut().health = health;
        world.answer("allocate_light", &[7.0]);
        first_update(&mut world, PART);
        let motion = motion(&mut world);
        assert_eq!(
            (*motion.homing_time(), *motion.turn_share()),
            (homing, share)
        );
        assert_eq!(motion.speed, 1000.0);
        let spell = world.framework.actors.get(PART);
        assert_eq!((spell.scale, spell.timer), (0.4, 2.5));
        assert_eq!(spell.ids.kind_value(), 7);
        // The boss's target is his feet at the origin: straight above the spell.
        assert_eq!(
            spell.rotation.x,
            pitch_between_points(&Vec3::ZERO, &Vec3::new(0.0, 100.0, 0.0))
        );
    }
}

#[test]
fn the_light_keeps_nine_bits_of_its_id() {
    let mut world = part_world(Motion::default());
    world.answer("allocate_light", &[517.0]);
    first_update(&mut world, PART);
    world.take();
    on_remove(&mut world, PART);
    assert_eq!(world.take(), ["free_light LightId(5)"]);
}

#[test]
fn a_spell_without_a_light_frees_none() {
    let mut world = part_world(Motion::default());
    on_remove(&mut world, PART);
    assert!(world.take().is_empty());
}

#[test]
fn the_spell_turns_by_its_share_and_its_homing_fades() {
    let mut world = flying(Vec3::new(1000.0, -100.0, 0.0));
    *motion(&mut world).turn_share() = 0.5;
    *motion(&mut world).homing_time() = 0.1;
    world.answer("frame_delta", &[0.1, 0.1]);
    let to = yaw_between_points(&Vec3::ZERO, &Vec3::new(1000.0, 0.0, 0.0));
    update(&mut world, PART);
    assert_eq!(
        world.framework.actors.get(PART).rotation.y,
        0.5 * signed_angle_difference(to, 0.0)
    );
    assert_eq!(*motion(&mut world).turn_share(), 0.5);
    update(&mut world, PART);
    assert_eq!(*motion(&mut world).turn_share(), 0.25);
    assert_eq!(*motion(&mut world).roll(), 100.0);
    assert_eq!(motion(&mut world).speed, 960.0);
}

#[test]
fn a_spell_that_has_turned_twice_round_fades_away() {
    let mut world = flying(Vec3::new(1000.0, -100.0, 0.0));
    *motion(&mut world).turn_share() = 0.5;
    *motion(&mut world).turned() = 700.0;
    update(&mut world, PART);
    let fade = world.framework.actors.get(PART).presentation.fade_state();
    assert_eq!(fade, FadeState::OutAndDelete);
}

#[test]
fn a_spell_flies_straight_on_once_the_jiggy_is_there() {
    let mut world = flying(Vec3::new(1000.0, 0.0, 0.0));
    *motion(&mut world).turn_share() = 0.5;
    world.answer("is_spawned", &[1.0]);
    update(&mut world, PART);
    assert_eq!(world.framework.actors.get(PART).rotation, Vec3::ZERO);
}

#[test]
fn a_wall_bursts_the_spell_and_its_light_fades() {
    let mut world = flying(Vec3::ZERO);
    let spell = world.framework.actors.get_mut(PART);
    spell.ids.set_kind_value(9);
    world.answer("move_actor", &[WALL]);
    update(&mut world, PART);
    let calls = world.take();
    assert!(calls.contains(&String::from("fade_out_light LightId(9) 1.4 3")));
    assert!(
        calls
            .iter()
            .any(|call| call.starts_with("create_from_script"))
    );
    let spell = world.framework.actors.get(PART);
    assert_eq!(spell.ids.kind_value(), 0);
    assert!(spell.lifecycle.pending_delete());
}

#[test]
fn a_spell_ends_when_its_time_is_out() {
    let mut world = flying(Vec3::ZERO);
    world.framework.actors.get_mut(PART).timer = 0.0;
    update(&mut world, PART);
    assert!(world.framework.actors.get(PART).lifecycle.pending_delete());
}

#[test]
fn the_visibility_answer_tells_a_retry() {
    let mut world = flying(Vec3::ZERO);
    let ask = |world: &mut TestWorld| on_message(world, PART, Message::VISIBILITY_QUERY, 0);
    assert_eq!(ask(&mut world), 1);
    super::super::set_retry_flag(&mut world, MAIN, true);
    assert_eq!(ask(&mut world), 2);
}

#[test]
fn the_draw_turns_the_pitch_round_and_back() {
    let mut world = flying(Vec3::ZERO);
    world.framework.actors.get_mut(PART).rotation = Vec3::new(30.0, 0.0, 0.0);
    draw(&mut world, PART, &mut DisplayList::default());
    let calls = world.take();
    assert!(calls[3].contains("Some(Vec3 { x: -30.0"), "{calls:?}");
    assert_eq!(world.framework.actors.get(PART).rotation.x, 30.0);
}

#[test]
fn the_hooks_are_the_spells() {
    let mut world = flying(Vec3::ZERO);
    let info = info::<TestWorld>();
    assert_eq!(info.handlers, Some(HandlersRef::DAMAGEABLE));
    info.alternative_update.expect("the path follower")(&mut world, PART);
    assert_eq!(world.take(), ["follow_path ActorIndex(1)"]);
}
