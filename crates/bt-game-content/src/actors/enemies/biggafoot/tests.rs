//! The parts of the biggafoot and its projectile the oracle's cases do not see: the kinds' entries,
//! what follows from a state they have just entered, and what the port stops at.

use super::projectile::{self, PROJECTILE, PROJECTILE_DATA};
use super::state::{COUNTDOWN, COUNTDOWN_ON, LAST_DIALOG, REACT, RUN_OFF, STOMP, WAIT};
use super::test_world::{OWN, THROWN, TestWorld};
use super::{
    BIGGAFOOT, BIGGAFOOT_DATA, COUNTDOWN_STEPS, FAREWELL, FAREWELL_SHOT, STRUCK_DIALOG, THROW_SHOT,
    biggafoot_kinds, countdown_sound, first_update, on_message, update,
};
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_game_core::actors::framework::markers::is_collidable;
use bt_game_core::actors::framework::messages::Message;

/// The turns need a sine table: one of zeros, like the other tests of this crate.
fn install_sine_table() {
    SineTable::from_words(&[0u32; SINE_TABLE_LEN])
        .expect("the table has the right length")
        .install();
}

#[test]
fn the_kinds_have_their_ids_descriptors_and_hooks() {
    let kinds = biggafoot_kinds::<TestWorld>();
    let named: Vec<_> = kinds.iter().map(|(id, entry)| (*id, entry.data)).collect();
    assert_eq!(
        named,
        [(BIGGAFOOT, BIGGAFOOT_DATA), (PROJECTILE, PROJECTILE_DATA)]
    );
    assert!(kinds.iter().all(|(_, kind)| kind.data.overlay.0 == 310));
    let [own, thrown] = [0, 1].map(|kind: usize| (kinds[kind].1.info)());
    assert!(own.update.is_some() && own.first_update.is_some());
    assert!(own.on_message.is_some() && own.on_remove.is_some());
    assert!(thrown.update.is_some() && thrown.first_update.is_some());
    assert!(thrown.on_message.is_some() && thrown.on_remove.is_none());
    assert!(own.draw.is_none() && thrown.draw.is_none(), "standard");
}

#[test]
fn a_landed_projectile_starts_the_countdown_which_ends_with_the_run_off() {
    install_sine_table();
    let mut world = TestWorld::new(WAIT);
    let data = &mut world.content.enemies.biggafoot;
    data.countdown_shots = [11, 12, 13, 14];
    data.countdown_reverbs = [21, 22, 23, 24];
    let thrower = world.framework.actors.get(OWN).marker;
    world.framework.actors.get_mut(THROWN).partner = thrower;
    projectile::update(&mut world, THROWN);
    assert_eq!(world.exploded, [THROWN]);
    projectile::update(&mut world, THROWN);
    assert_eq!(world.exploded, [THROWN], "it lands once");
    assert_eq!(
        world.played,
        [(THROWN, projectile::state::LANDED), (OWN, REACT)]
    );

    world.played.clear();
    update(&mut world, OWN);
    assert!(world.played.is_empty(), "the mark is still to come");
    world.passed = true;
    update(&mut world, OWN);
    assert_eq!(world.shots, [11]);
    // The first animation ends in the first frame; a step takes two.
    world.stopped = true;
    for _ in 0..2 * COUNTDOWN_STEPS {
        assert!(world.dialogs.is_empty());
        update(&mut world, OWN);
    }
    let states = [COUNTDOWN, COUNTDOWN_ON, LAST_DIALOG].map(|state| (OWN, state));
    assert_eq!(world.played, states);
    assert_eq!(world.shots, [11, 12, 13, 14, FAREWELL_SHOT]);
    assert_eq!(world.reverbs, [21, 22, 23, 24]);
    update(&mut world, OWN);
    assert_eq!(world.dialogs, [FAREWELL], "the countdown is over");

    on_message(
        &mut world,
        OWN,
        Message::DIALOG_ENDED,
        (FAREWELL << 16) as i32,
    );
    assert_eq!(world.played.last(), Some(&(OWN, RUN_OFF)));
}

#[test]
fn a_stomp_can_be_struck_once_and_is_remarked_on_once() {
    install_sine_table();
    let mut world = TestWorld::new(STOMP);
    update(&mut world, OWN);
    assert!(is_collidable(&world.framework, OWN));
    for _ in 0..2 {
        on_message(&mut world, OWN, Message::STRUCK, 0);
        update(&mut world, OWN);
        assert!(!is_collidable(&world.framework, OWN));
    }
    assert_eq!(world.dialogs, [STRUCK_DIALOG]);
    world.stopped = true;
    update(&mut world, OWN);
    assert_eq!(world.played, [(OWN, WAIT)]);
}

#[test]
#[should_panic(expected = "biggafoot: no home prop")]
fn a_biggafoot_without_a_home_stops() {
    first_update(&mut TestWorld::new(WAIT), OWN);
}

#[test]
#[should_panic(expected = "biggafoot: projectile spawn failed")]
fn a_throw_without_a_projectile_stops() {
    install_sine_table();
    on_message(&mut TestWorld::new(WAIT), OWN, Message::AFTER_LOOP, 0);
}

#[test]
#[should_panic(expected = "biggafoot: no projectile in the throw's shot")]
fn a_throw_s_shot_without_a_projectile_stops() {
    let mut world = TestWorld::new(WAIT);
    on_message(&mut world, OWN, Message::POD_NODE_REACHED, THROW_SHOT);
}

#[test]
#[should_panic(expected = "biggafoot projectile: no thrower")]
fn a_landing_without_a_thrower_stops() {
    projectile::update(&mut TestWorld::new(WAIT), THROWN);
}

#[test]
#[should_panic(expected = "biggafoot projectile: the pieces come from no exploder")]
fn an_explosion_without_an_exploder_stops() {
    projectile::on_message(&mut TestWorld::new(WAIT), THROWN, Message::EXPLODED, 0);
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn a_countdown_past_its_last_step_stops() {
    let mut world = TestWorld::new(COUNTDOWN_ON);
    let this = world.framework.actors.get_mut(OWN);
    this.ids.set_kind_value(COUNTDOWN_STEPS as u32 + 1);
    countdown_sound(&mut world, OWN);
}
