//! The parts of the armoured caveman the oracle's cases do not see: the kind's entry, what follows
//! from a state or a flag the caveman has just changed, and what the port stops at.

use super::state::{ATTACK, DEFEATED, IDLE, MEET, TALKING};
use super::test_world::{ATTACKER, FALL, OWN, TestWorld};
use super::{
    ALL_BEATEN, ARMOURED_CAVEMAN, ARMOURED_CAVEMAN_DATA, BEHIND_ANGLE, BODY_CONTACT, CAVEMEN,
    CLOCKWORK_BLAST, EXPLAINED, EXPLANATION, FIRST_WORDS, LAST_WORDS, Motion, OTHER_WORDS, REWARD,
    REWARD_BOUNCING, REWARD_PLACED, armoured_caveman_kinds, beaten_flag, defeat, first_update,
    on_message, update,
};
use crate::kind::local;
use bt_core::math::vec3::ShortVec3;
use bt_game_core::actors::framework::Framework;
use bt_game_core::actors::framework::markers::{MarkerId, is_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::PropRange;
use std::panic::catch_unwind;

/// A hit names its attacker by the marker's id plus one.
const HIT: i32 = ATTACKER.0 as i32 + 1;

#[test]
fn the_kind_has_its_id_descriptor_and_hooks() {
    let kinds = armoured_caveman_kinds::<TestWorld>();
    let [(id, entry)] = kinds.as_slice() else {
        panic!("one kind");
    };
    assert_eq!((*id, entry.data), (ARMOURED_CAVEMAN, ARMOURED_CAVEMAN_DATA));
    assert_eq!(entry.data.overlay.0, 284);
    let info = (entry.info)();
    assert!(info.update.is_some() && info.first_update.is_some() && info.on_message.is_some());
    assert!(info.draw.is_none() && info.on_remove.is_none(), "standard");
}

#[test]
fn the_caveman_explains_itself_after_the_first_hit_only() {
    let mut world = TestWorld::new(0, IDLE);
    on_message(&mut world, OWN, Message::STRUCK, HIT);
    assert_eq!(world.played, [MEET]);
    assert_eq!(world.dialogs, [EXPLANATION]);
    assert!(!is_collidable(&world.framework, OWN));
    world.stopped = true;
    update(&mut world, OWN);
    assert_eq!(world.played, [MEET, TALKING]);

    on_message(
        &mut world,
        OWN,
        Message::DIALOG_ENDED,
        (EXPLANATION << 16) as i32,
    );
    assert!(world.flags.contains(&EXPLAINED.0) && is_collidable(&world.framework, OWN));
    on_message(&mut world, OWN, Message::STRUCK, HIT);
    update(&mut world, OWN);
    assert_eq!(world.played, [MEET, TALKING, IDLE, MEET, IDLE]);
    assert_eq!(world.dialogs, [EXPLANATION], "only once");
    assert!(!world.is_gone());
}

#[test]
fn a_hit_in_the_attack_is_laughed_off_after_it() {
    let mut world = TestWorld::new(0, ATTACK);
    world.flags.insert(EXPLAINED.0);
    on_message(&mut world, OWN, Message::TOUCHED, HIT);
    on_message(&mut world, OWN, Message::TOUCHED, HIT);
    assert!(world.played.is_empty(), "it clubs on");
    world.stopped = true;
    update(&mut world, OWN);
    assert_eq!(world.played, [MEET]);
    update(&mut world, OWN);
    on_message(&mut world, OWN, Message::TOUCHED, HIT);
    assert_eq!(world.played, [MEET, IDLE, MEET]);
}

#[test]
fn an_attack_replaces_the_answer_to_an_egg_of_the_same_frame() {
    let mut world = TestWorld::new(0, IDLE);
    world.flags.insert(EXPLAINED.0);
    world.egg_bounces = true;
    let sense = &mut world.framework.player_sense;
    (sense.present, sense.noticeable) = (1, 1);
    update(&mut world, OWN);
    assert_eq!(world.played, [MEET, ATTACK]);
    assert_eq!(world.turns, 1, "it still turns to the player");
}

/// Beats the caveman of a number in a world with these flags; the world afterwards.
fn beat(number: i32, before: &TestWorld) -> TestWorld {
    let mut world = TestWorld::new(number, IDLE);
    world.flags = before.flags.clone();
    first_update(&mut world, OWN);
    assert!(!world.is_gone());
    let motion = local::<_, Motion>(&world, OWN);
    assert_eq!(motion.vertical, FALL, "the move to the floor is kept");
    defeat(&mut world, OWN, ATTACKER);
    assert_eq!(world.played, [DEFEATED]);
    world
}

#[test]
fn the_last_beaten_caveman_leaves_the_reward_and_keeps_its_place() {
    let mut world = TestWorld::new(0, IDLE);
    let mut words = Vec::new();
    for number in [3, 0, 4, 1, 2] {
        world = beat(number, &world);
        words.extend(world.dialogs.iter().copied());
        let last = number == 2;
        assert_eq!(world.flags.contains(&ALL_BEATEN.0), last);
        let reward: &[_] = if last {
            &[(REWARD, REWARD_BOUNCING)]
        } else {
            &[]
        };
        assert_eq!(world.collectibles, reward);
        if !last {
            let flag = beaten_flag(local::<_, Motion>(&world, OWN));
            assert!(world.flags.contains(&flag.0));
        }
    }
    let others = [OTHER_WORDS; 3];
    assert_eq!(words[0], FIRST_WORDS);
    assert_eq!(words[1..4], others);
    assert_eq!(words[4..], [LAST_WORDS]);

    // Back in the level, all are gone, and the reward lies where the last one stood.
    for number in 0..CAVEMEN {
        let mut later = TestWorld::new(number, IDLE);
        later.flags = world.flags.clone();
        first_update(&mut later, OWN);
        assert!(later.is_gone());
        let reward: &[_] = if number == 2 {
            &[(REWARD, REWARD_PLACED)]
        } else {
            &[]
        };
        assert_eq!(later.collectibles, reward);
    }
}

#[test]
fn a_hit_without_an_attacker_stops() {
    for hit in [Message::SHOT, Message::TOUCHED, Message::STRUCK] {
        let stopped = catch_unwind(|| on_message(&mut TestWorld::new(0, IDLE), OWN, hit, 0));
        let stopped = stopped.expect_err("the port stops");
        let words = stopped.downcast_ref::<String>().map(String::as_str);
        let words = words.or(stopped.downcast_ref::<&str>().copied());
        assert_eq!(words, Some("armoured caveman: no attacker"));
    }
}

/// A world in which the blast of a clockwork egg hits the caveman's body.
fn blasted_world() -> TestWorld {
    let mut world = TestWorld::new(0, IDLE);
    let markers = &mut world.framework.markers;
    markers.get_mut(ATTACKER).packed.set_kind(CLOCKWORK_BLAST);
    markers.get_mut(MarkerId(0)).set_contact_kind(BODY_CONTACT);
    world
}

#[test]
fn a_blast_from_the_side_is_not_from_behind() {
    // The blast comes from 90 degrees; a caveman that looks exactly the limit away is not beaten.
    for (yaw, beaten) in [
        (90.0, false),
        (90.0 - BEHIND_ANGLE, false),
        (89.0 - BEHIND_ANGLE, true),
        (91.0 + BEHIND_ANGLE, true),
    ] {
        let mut world = blasted_world();
        world.framework.actors.get_mut(OWN).rotation.y = yaw;
        let Framework { props, markers, .. } = &mut world.framework;
        props.init();
        let prop = props.push_marker_prop(markers, &mut PropRange::default());
        props.update_prop(prop, |prop| {
            prop.position = ShortVec3 { x: 100, y: 0, z: 0 }
        });
        markers.get_mut(ATTACKER).prop = Some(prop);
        on_message(&mut world, OWN, Message::SHOT, HIT);
        let expected = if beaten { DEFEATED } else { MEET };
        assert_eq!(world.played, [expected], "looking to {yaw}");
    }
}

#[test]
#[should_panic(expected = "the armoured caveman has a marker")]
fn a_blast_on_a_caveman_without_a_marker_stops() {
    let mut world = blasted_world();
    world.framework.actors.get_mut(OWN).marker = None;
    on_message(&mut world, OWN, Message::SHOT, HIT);
}

#[test]
#[should_panic(expected = "prop")]
fn a_blast_without_a_prop_stops() {
    on_message(&mut blasted_world(), OWN, Message::SHOT, HIT);
}
