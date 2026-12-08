//! Unit tests of the golden statue: what the oracle's decoded cases do not decide by themselves (the order of
//! the services' calls, the descriptor's hooks, the stop points, the bits the loop sound's source is kept in).

use super::test_world::{ACTOR, TestWorld};
use super::*;
use crate::actors::framework::draw::DrawHook;
use crate::subsystems::effects::mumbo_magic::effect::{MagicEffect, MagicMode};

/// A statue in `state`, with an effect of 45 sparkles in block 1 unless `effect` is false.
fn statue_in(state: StatueState, effect: bool) -> TestWorld {
    let mut world = TestWorld::new();
    let actor = world.framework.actors.get_mut(ACTOR);
    actor.marker = Some(MarkerId(9));
    actor.position = Vec3::new(5.0, 6.0, 7.0);
    actor.rotation.y = 33.0;
    actor.territory.set_kind_state(state as u32);
    if effect {
        world
            .blocks
            .insert((ACTOR.0, 1), MagicEffect::with_sparkles(45));
    }
    world
}

fn drawn(world: &mut TestWorld) {
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .activity
        .set_drawn_this_frame(true);
}

#[test]
fn the_states_are_one_to_seven() {
    for (number, state) in [
        (1, StatueState::Waiting),
        (2, StatueState::Awake),
        (3, StatueState::SpellFirst),
        (4, StatueState::SpellAgain),
        (5, StatueState::HandOver),
        (6, StatueState::StandIn),
        (7, StatueState::Cutscene),
    ] {
        assert_eq!(StatueState::of(number), Some(state));
        assert_eq!(state as u32, number);
    }
    assert_eq!(StatueState::of(0), None);
    assert_eq!(StatueState::of(8), None);
}

#[test]
fn the_descriptor_names_the_statues_id_and_its_three_hooks() {
    let info = golden_statue_entry::<TestWorld>();
    assert_eq!(info.actor_id, GOLDEN_STATUE);
    assert_eq!(GOLDEN_STATUE.0, 0x163);
    let update: fn(&mut TestWorld, ActorIndex) = statue_update::<TestWorld>;
    let first: fn(&mut TestWorld, ActorIndex) = statue_first_update::<TestWorld>;
    let draw: DrawHook<TestWorld> = statue_draw::<TestWorld>;
    assert!(std::ptr::fn_addr_eq(
        info.update.expect("an update"),
        update
    ));
    assert!(std::ptr::fn_addr_eq(
        info.first_update.expect("a first update"),
        first
    ));
    assert!(std::ptr::fn_addr_eq(info.draw.expect("a draw"), draw));
    assert!(info.on_remove.is_none());
}

#[test]
fn the_magic_wraps_the_statue_with_45_sparkles_and_fades_in_by_the_flag() {
    let mut world = statue_in(StatueState::Waiting, false);
    wrap_in_magic(&mut world, ACTOR);
    assert_eq!(
        world.calls()[..3],
        ["spell_target", "allocate", "fetch"],
        "{:?}",
        world.log
    );
    assert_eq!(world.log[1], "allocate(1, 45)");
    let effect = world.blocks.get(&(ACTOR.0, 1)).expect("the effect");
    assert_eq!(effect.sparkles.len(), 45);
    assert_eq!(effect.sprite, 2532);
    assert!((effect.scale - 0.65).abs() < f32::EPSILON);
    let first = effect.time_left;
    let mut again = statue_in(StatueState::Waiting, false);
    again.flags.push(0x57C);
    wrap_in_magic(&mut again, ACTOR);
    let second = again
        .blocks
        .get(&(ACTOR.0, 1))
        .expect("the effect")
        .time_left;
    assert!(
        first > second,
        "the first time fades in longer ({first} against {second})"
    );
    assert!((first - 3.0).abs() < f32::EPSILON);
    assert!((second - 0.25).abs() < f32::EPSILON);
}

#[test]
fn the_flag_is_read_after_the_effect_is_made() {
    let mut world = statue_in(StatueState::Waiting, false);
    wrap_in_magic(&mut world, ACTOR);
    let calls = world.calls();
    let made = calls.iter().position(|c| *c == "fetch").expect("a fetch");
    let flag = calls.iter().position(|c| *c == "flag").expect("the flag");
    assert!(made < flag, "{calls:?}");
}

#[test]
fn unwrapping_frees_block_one() {
    let mut world = statue_in(StatueState::Waiting, true);
    unwrap_magic(&mut world, ACTOR);
    assert!(world.blocks.is_empty());
    assert_eq!(world.log, ["fetch(1)", "free(1)"]);
}

#[test]
fn the_draw_adds_the_effect_and_the_environment_colour_when_there_is_one() {
    let mut world = statue_in(StatueState::Waiting, true);
    statue_draw(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(world.calls()[..2], ["fetch", "draw_model"]);
    let last = world.log.last().expect("a call");
    assert!(last.starts_with("environment(255, "), "{last}");
    assert!(last.ends_with(", 255, 255)"), "{last}");
    let mut bare = statue_in(StatueState::Waiting, false);
    statue_draw(&mut bare, ACTOR, &mut DisplayList::default());
    assert_eq!(bare.calls(), ["fetch", "draw_model"]);
}

#[test]
fn the_environment_green_is_half_the_alpha_plus_128() {
    let mut world = statue_in(StatueState::Waiting, true);
    world
        .blocks
        .get_mut(&(ACTOR.0, 1))
        .expect("the effect")
        .intensity = 1.0;
    statue_draw(&mut world, ACTOR, &mut DisplayList::default());
    let level = {
        let effect = world.blocks.get(&(ACTOR.0, 1)).expect("the effect");
        effect.alpha()
    };
    let last = world.log.last().expect("a call").clone();
    let green = truncate_to_i32(level as f32 * 0.5 + 128.0);
    assert_eq!(last, format!("environment(255, {green}, 255, 255)"));
}

#[test]
#[should_panic(expected = "golden statue: no magic effect in block 1")]
fn a_drawn_statue_without_an_effect_stops_the_magic_frame() {
    let mut world = statue_in(StatueState::Awake, false);
    drawn(&mut world);
    update_statue_magic(&mut world, ACTOR);
}

#[test]
fn an_undrawn_statue_without_an_effect_does_nothing_in_the_magic_frame() {
    let mut world = statue_in(StatueState::Awake, false);
    update_statue_magic(&mut world, ACTOR);
    assert_eq!(world.calls(), ["fetch"]);
}

#[test]
#[should_panic(expected = "golden statue: no magic effect in block 1")]
fn the_spells_fade_out_needs_the_effect() {
    let mut world = statue_in(StatueState::SpellFirst, false);
    world.passed = vec![0.39];
    update_statue_magic_free(&mut world);
}

#[test]
#[should_panic(expected = "golden statue: no magic effect in block 1")]
fn the_second_spells_fade_out_needs_the_effect() {
    let mut world = statue_in(StatueState::SpellAgain, false);
    world.passed = vec![0.34];
    update_statue_magic_free(&mut world);
}

/// The update with an undrawn statue (the magic frame returns at once).
fn update_statue_magic_free(world: &mut TestWorld) {
    statue_update(world, ACTOR);
}

#[test]
fn a_statue_being_deleted_is_left_alone() {
    let mut world = statue_in(StatueState::Waiting, true);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .lifecycle
        .set_pending_delete(true);
    statue_update(&mut world, ACTOR);
    assert!(world.log.is_empty());
}

#[test]
fn waiting_pushes_the_player_out_until_the_spell_is_cast() {
    let mut world = statue_in(StatueState::Waiting, true);
    world.pushed_to = Some(Vec3::new(8.0, 9.0, 10.0));
    statue_update(&mut world, ACTOR);
    assert_eq!(world.log[1], "keep_out(240, 0, 100, 14)");
    assert_eq!(
        world.framework.actors.get(ACTOR).position,
        Vec3::new(8.0, 9.0, 10.0)
    );
    assert_eq!(world.calls()[2], "flag");
    assert!(!world.log.iter().any(|c| c.starts_with("play_animation")));
    let mut cast = statue_in(StatueState::Waiting, true);
    cast.flags.push(0x9DE);
    statue_update(&mut cast, ACTOR);
    assert!(
        cast.log.contains(&"play_animation(2)".to_string()),
        "{:?}",
        cast.log
    );
}

#[test]
fn waking_up_takes_the_camera_wraps_the_statue_and_locks_the_player() {
    let mut world = statue_in(StatueState::Waiting, false);
    set_statue_state(&mut world, ACTOR, StatueState::Awake);
    let calls = world.calls();
    assert_eq!(
        calls[..6],
        [
            "play_animation",
            "kit_model",
            "model",
            "flag",
            "node_camera",
            "send_to_actor"
        ],
        "{calls:?}"
    );
    assert!(world.log.contains(&"model(0x673)".to_string()));
    assert!(
        world.log.contains(&"node_camera(9, 2, 0x20)".to_string()),
        "{:?}",
        world.log
    );
    assert!(
        world
            .log
            .contains(&"send_to_actor(0x2b0, 0xbb, 2)".to_string()),
        "{:?}",
        world.log
    );
    assert_eq!(world.log.last().expect("a call"), "lock(2, 5, 6, 7)");
    let mut again = statue_in(StatueState::Waiting, false);
    again.flags.push(0x57C);
    set_statue_state(&mut again, ACTOR, StatueState::Awake);
    assert!(
        again.log.contains(&"node_camera(9, 8, 0x20)".to_string()),
        "{:?}",
        again.log
    );
}

#[test]
fn the_first_spell_sets_the_summoned_flag_and_the_second_does_not() {
    let mut world = statue_in(StatueState::Waiting, true);
    set_statue_state(&mut world, ACTOR, StatueState::SpellFirst);
    assert_eq!(world.log, ["play_animation(3)", "set_flag_to(0x57c, true)"]);
    let mut again = statue_in(StatueState::Waiting, true);
    set_statue_state(&mut again, ACTOR, StatueState::SpellAgain);
    assert_eq!(again.log, ["play_animation(4)"]);
}

#[test]
fn handing_over_releases_the_camera_and_the_magic_and_sends_the_interrupt() {
    let mut world = statue_in(StatueState::Waiting, true);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .lifecycle
        .set_visible(true);
    set_statue_state(&mut world, ACTOR, StatueState::HandOver);
    let calls = world.calls();
    assert_eq!(
        calls,
        [
            "play_animation",
            "release_pod",
            "fetch",
            "free",
            "main_player",
            "interrupt_at",
            "clear_flag",
            "release_resources"
        ]
    );
    assert!(
        world.log.contains(&format!(
            "interrupt_at(3, {:#x}, 5, 6, 7, 33)",
            InterruptId::SPLIT_OFF_GOLDEN_GOLIATH.0
        )),
        "{:?}",
        world.log
    );
    assert!(world.log.contains(&"clear_flag(0x9de)".to_string()));
    assert!(!world.framework.actors.get(ACTOR).lifecycle.visible());
}

#[test]
fn standing_in_releases_the_resources_only_while_visible() {
    let mut world = statue_in(StatueState::Waiting, true);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .lifecycle
        .set_visible(true);
    set_statue_state(&mut world, ACTOR, StatueState::StandIn);
    assert_eq!(world.log, ["play_animation(6)", "release_resources()"]);
    assert!(!world.framework.actors.get(ACTOR).lifecycle.visible());
    let mut hidden = statue_in(StatueState::Waiting, true);
    set_statue_state(&mut hidden, ACTOR, StatueState::StandIn);
    assert_eq!(hidden.log, ["play_animation(6)"]);
}

#[test]
fn the_cutscene_changes_the_model() {
    let mut world = statue_in(StatueState::Waiting, true);
    set_statue_state(&mut world, ACTOR, StatueState::Cutscene);
    assert_eq!(world.log, ["play_animation(7)", "model(0x673)"]);
}

#[test]
fn the_arm_follows_the_state_the_animation_stored_not_the_argument() {
    let mut world = statue_in(StatueState::Waiting, true);
    world
        .framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(6);
    world.log.clear();
    // the stand-in world's animation start stores the argument; a statue already in another state keeps it
    set_statue_state(&mut world, ACTOR, StatueState::Waiting);
    assert_eq!(world.log, ["play_animation(1)"]);
}

#[test]
fn the_first_update_stands_in_for_a_goliath_and_otherwise_clears_the_spell() {
    let mut world = statue_in(StatueState::Waiting, true);
    world.transformation = 0xE;
    statue_first_update(&mut world, ACTOR);
    assert_eq!(
        world.calls()[..3],
        ["route", "transformation", "play_animation"]
    );
    assert!(world.log.contains(&"play_animation(6)".to_string()));
    assert!(!world.log.iter().any(|c| c.starts_with("clear_flag")));
    let mut other = statue_in(StatueState::Waiting, true);
    other.transformation = 0xD;
    statue_first_update(&mut other, ACTOR);
    assert_eq!(
        other.log,
        [
            "route()",
            "transformation()",
            "clear_flag(0x9de)",
            "cutscene()"
        ]
    );
    let mut cutscene = statue_in(StatueState::Waiting, true);
    cutscene.cutscene = true;
    statue_first_update(&mut cutscene, ACTOR);
    assert_eq!(cutscene.calls().last(), Some(&"model"));
    assert!(cutscene.log.contains(&"play_animation(7)".to_string()));
}

#[test]
fn the_first_spell_plays_its_sounds_and_hands_over_when_the_animation_stops() {
    let mut world = statue_in(StatueState::SpellFirst, true);
    world.passed = vec![0.35, 0.38, 0.39];
    world.timer = 0.37;
    world.stopped = true;
    statue_update(&mut world, ACTOR);
    let calls = world.calls();
    assert!(calls.contains(&"glowbo"), "{calls:?}");
    assert!(calls.contains(&"one_shot"), "{calls:?}");
    assert!(world.log.contains(&"set_flag(0x9df)".to_string()));
    assert!(world.log.contains(&"play_animation(5)".to_string()));
    assert!(calls.contains(&"loop"), "{calls:?}");
    assert!(
        world.log.contains(&"free(1)".to_string()),
        "{:?}",
        world.log
    );
}

#[test]
fn the_lists_of_times_choose_the_other_sounds() {
    let mut world = statue_in(StatueState::SpellFirst, true);
    world.list_passed = [true, false];
    statue_update(&mut world, ACTOR);
    assert!(
        world.log.contains(&"one_shot(5, ShotSecond)".to_string()),
        "{:?}",
        world.log
    );
    let mut second = statue_in(StatueState::SpellFirst, true);
    second.list_passed = [false, true];
    statue_update(&mut second, ACTOR);
    assert!(
        second.log.contains(&"one_shot(5, ShotThird)".to_string()),
        "{:?}",
        second.log
    );
    let mut first = statue_in(StatueState::SpellFirst, true);
    first.passed = vec![0.38];
    first.list_passed = [true, true];
    statue_update(&mut first, ACTOR);
    assert!(
        first.log.contains(&"one_shot(5, ShotFirst)".to_string()),
        "{:?}",
        first.log
    );
    assert!(!first.log.iter().any(|c| c.starts_with("first_passed")));
}

#[test]
fn the_second_spell_fades_out_quickly_and_then_hands_over() {
    let mut world = statue_in(StatueState::SpellAgain, true);
    world.passed = vec![0.34];
    statue_update(&mut world, ACTOR);
    assert!(
        world
            .log
            .contains(&"one_shot_from(5, ShotFirst, 0.38)".to_string()),
        "{:?}",
        world.log
    );
    assert!(world.log.contains(&"set_flag(0x9df)".to_string()));
    assert!(!world.log.iter().any(|c| c == "play_animation(5)"));
    let fade = world.blocks.get(&(ACTOR.0, 1)).expect("the effect");
    assert!((fade.time_left - 0.25).abs() < f32::EPSILON);
    let mut late = statue_in(StatueState::SpellAgain, true);
    late.passed = vec![0.39];
    statue_update(&mut late, ACTOR);
    assert!(late.log.contains(&"play_animation(5)".to_string()));
    assert!(!late.log.iter().any(|c| c.starts_with("set_flag")));
}

#[test]
fn the_hand_over_waits_for_the_player_to_leave_and_standing_in_tells_the_goliath() {
    let mut world = statue_in(StatueState::HandOver, true);
    world.in_territory = true;
    statue_update(&mut world, ACTOR);
    assert_eq!(world.log, ["fetch(1)", "in_territory()"]);
    world.in_territory = false;
    world.log.clear();
    statue_update(&mut world, ACTOR);
    assert!(world.log.contains(&"play_animation(6)".to_string()));
    let mut standing = statue_in(StatueState::StandIn, true);
    statue_update(&mut standing, ACTOR);
    assert_eq!(standing.log, ["fetch(1)", "in_territory()"]);
    standing.in_territory = true;
    standing.log.clear();
    statue_update(&mut standing, ACTOR);
    assert_eq!(
        standing.log,
        [
            "fetch(1)",
            "in_territory()",
            "main_player()",
            &format!("interrupt(3, {:#x})", InterruptId::GOLIATH_AT_STATUE.0)
        ]
    );
}

#[test]
fn the_cutscene_and_unnamed_states_do_nothing() {
    let mut world = statue_in(StatueState::Cutscene, true);
    statue_update(&mut world, ACTOR);
    assert_eq!(world.log, ["fetch(1)"]);
    let mut none = statue_in(StatueState::Waiting, true);
    none.framework
        .actors
        .get_mut(ACTOR)
        .territory
        .set_kind_state(0);
    statue_update(&mut none, ACTOR);
    assert_eq!(none.log, ["fetch(1)"]);
}

#[test]
fn the_loop_sources_low_nine_bits_are_kept_in_the_id_word() {
    let mut world = statue_in(StatueState::SpellFirst, true);
    world.timer = 0.37;
    world.source = Some(SourceId(0xFF));
    world.framework.actors.get_mut(ACTOR).ids =
        crate::actors::framework::flags::ActorIds(0xFFFF_F377);
    statue_update(&mut world, ACTOR);
    assert!(
        world
            .log
            .contains(&"source(Some(119), 5, true, LoopSecond, false)".to_string()),
        "{:?}",
        world.log
    );
    assert!(world.log.contains(&"loop(5, true, LoopFirst)".to_string()));
    assert_eq!(world.framework.actors.get(ACTOR).ids.0, 0xFFFF_F2FF);
    let mut stopped = statue_in(StatueState::SpellFirst, true);
    stopped.timer = 0.37;
    stopped.framework.actors.get_mut(ACTOR).ids =
        crate::actors::framework::flags::ActorIds(0xFFFF_FFFF);
    statue_update(&mut stopped, ACTOR);
    assert_eq!(stopped.framework.actors.get(ACTOR).ids.0, 0xFFFF_FE00);
    assert!(
        stopped
            .log
            .contains(&"source(Some(255), 5, true, LoopSecond, false)".to_string()),
        "{:?}",
        stopped.log
    );
}

#[test]
fn the_loop_plays_only_before_the_animation_reaches_0_38() {
    let mut world = statue_in(StatueState::SpellFirst, true);
    world.timer = 0.38;
    statue_update(&mut world, ACTOR);
    assert!(!world.calls().contains(&"loop"));
    let mut again = statue_in(StatueState::SpellAgain, true);
    again.timer = 0.38;
    statue_update(&mut again, ACTOR);
    assert!(!again.calls().contains(&"loop"));
    let mut early = statue_in(StatueState::SpellAgain, true);
    early.timer = 0.379;
    statue_update(&mut early, ACTOR);
    assert!(early.calls().contains(&"loop"));
}

#[test]
fn a_settled_awake_statue_goes_to_the_spell_by_the_summoned_flag() {
    let mut world = statue_in(StatueState::Awake, true);
    drawn(&mut world);
    {
        let effect = world.blocks.get_mut(&(ACTOR.0, 1)).expect("the effect");
        effect.time_left = 0.0;
        effect.spawned = 45;
        for sparkle in &mut effect.sparkles {
            sparkle.fade = 1.0;
        }
    }
    update_statue_magic(&mut world, ACTOR);
    let went = world.log.iter().find(|c| c.starts_with("play_animation"));
    assert_eq!(
        went.map(String::as_str),
        Some("play_animation(3)"),
        "{:?}",
        world.log
    );
    let effect = world.blocks.get(&(ACTOR.0, 1)).expect("the effect");
    assert_eq!(effect.mode, MagicMode::Steady);
    assert!(
        (effect.time_left - 1.0).abs() < f32::EPSILON,
        "{}",
        effect.time_left
    );
}

#[test]
fn a_settled_awake_statue_that_cast_before_goes_to_the_second_spell() {
    let mut world = statue_in(StatueState::Awake, true);
    world.flags.push(0x57C);
    drawn(&mut world);
    {
        let effect = world.blocks.get_mut(&(ACTOR.0, 1)).expect("the effect");
        effect.time_left = 0.0;
        effect.spawned = 45;
        for sparkle in &mut effect.sparkles {
            sparkle.fade = 1.0;
        }
    }
    update_statue_magic(&mut world, ACTOR);
    assert!(
        world.log.contains(&"play_animation(4)".to_string()),
        "{:?}",
        world.log
    );
}

#[test]
fn an_awake_statue_whose_effect_has_not_settled_stays_awake() {
    let mut world = statue_in(StatueState::Awake, true);
    drawn(&mut world);
    update_statue_magic(&mut world, ACTOR);
    assert!(
        !world.log.iter().any(|c| c.starts_with("play_animation")),
        "{:?}",
        world.log
    );
}
