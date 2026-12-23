//! The parts of the gargoyle the oracle's cases cannot reach, and the fall of a lobbed shot by hand (its arc needs the ROM's
//! sine table: the oracle has it).

use super::fireball::{FIREBALL, FIREBALL_DATA, burst};
use super::lob::step;
use super::test_world::TestWorld;
use super::{GARGOYLE, GARGOYLE_DATA, gargoyle_kinds, on_message};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::subsystems::physics::steps::Motion;

const ACTOR: ActorIndex = ActorIndex(0);

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = gargoyle_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    assert_eq!(
        named,
        [(GARGOYLE, GARGOYLE_DATA), (FIREBALL, FIREBALL_DATA)]
    );
    assert!(kinds.iter().all(|(_, kind)| kind.data.overlay.0 == 589));
    let hooks: Vec<_> = kinds
        .iter()
        .map(|(_, entry)| {
            let info = (entry.info)();
            assert!(info.draw.is_none() && info.spawn.is_none(), "standard");
            [
                info.update.is_some(),
                info.first_update.is_some(),
                info.on_message.is_some(),
            ]
        })
        .collect();
    assert_eq!(hooks, [[true, true, true], [true, false, true]]);
}

#[test]
#[should_panic(expected = "gargoyle: fireball spawn failed")]
fn a_fireball_that_cannot_be_made_panics() {
    on_message(&mut TestWorld::new(), ACTOR, Message::AFTER_LOOP, 0);
}

#[test]
#[should_panic(expected = "names its exploder")]
fn pieces_without_an_exploder_panic() {
    on_message(&mut TestWorld::new(), ACTOR, Message::SKELETON_EXPLODED, 0);
}

#[test]
fn a_burst_ends_its_lumps_in_puffs() {
    let mut world = TestWorld::new();
    world.content.enemies.gargoyle.fireball.puff_script = ParticleScriptRef(7);
    burst(&mut world, ACTOR, &Vec3::ZERO);
    let hook = world.bounce_hook.expect("the burst sets the hook");
    world.effects.clear();
    let point = Vec3::new(1.0, 2.0, 3.0);
    hook(&mut world, &point);
    assert_eq!(world.effects, [(point, 1, ParticleScriptRef(7))]);
    assert_eq!(world.framework.pending_deletes, 1);
}

/// A shot of two seconds along x, its arc 100 high, seen after `flown` seconds.
fn shot(flown: f32) -> Motion {
    Motion {
        anchor: Vec3::new(10.0, 5.0, 0.0),
        speed: flown,
        velocity: Vec3::new(20.0, 0.0, 0.0),
        vertical: 100.0,
    }
}

#[test]
fn a_shot_falls_from_where_it_is_after_its_flight() {
    let mut motion = shot(2.5);
    let position = Vec3::new(50.0, 40.0, 1.0);
    let fallen = step(&mut motion, &position, 2.0, 10.0, 0.5);
    assert_eq!(motion.anchor, shot(2.5).anchor);
    assert_eq!(motion.velocity, Vec3::new(20.0, -5.0, 0.0));
    assert_eq!(fallen, Vec3::new(60.0, 37.5, 1.0));
}
