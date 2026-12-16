//! Unit tests of the crouch: the state tables' pointers and the decisions the oracle cannot see
//! (a stub answers every call alike): the order of the move table, which service was asked.

use super::world::{ClusterWorld, SLOT};
use super::*;
use crate::actors::player::states::kazooie::crouch::{
    kazooie_crouch_enter, kazooie_crouch_exit, kazooie_crouch_hook, kazooie_crouch_update,
};

type Hook = StateHook<ClusterWorld>;

fn asked(world: &ClusterWorld) -> i32 {
    world
        .calls("set_state")
        .last()
        .copied()
        .expect("a state was asked for")
        .trim_start_matches("set_state ")
        .parse()
        .expect("a number")
}

fn names_the_four(getter: fn(StateScript) -> Hook, hooks: [Hook; 4]) {
    for (script, expected) in [
        (StateScript::Exit, hooks[0]),
        (StateScript::Enter, hooks[1]),
        (StateScript::Update, hooks[2]),
        (StateScript::Interrupt, hooks[3]),
    ] {
        assert!(std::ptr::fn_addr_eq(getter(script), expected));
        for other in hooks
            .iter()
            .filter(|h| !std::ptr::fn_addr_eq(**h, expected))
        {
            assert!(!std::ptr::fn_addr_eq(getter(script), *other));
        }
    }
}

#[test]
fn the_pairs_row_names_its_four_hooks() {
    names_the_four(
        crouch_hook::<ClusterWorld>,
        [
            crouch_exit::<ClusterWorld>,
            crouch_enter::<ClusterWorld>,
            crouch_update::<ClusterWorld>,
            crouch_interrupt::<ClusterWorld>,
        ],
    );
}

#[test]
fn kazooies_row_names_its_four_hooks() {
    let hook = kazooie_crouch_hook::<ClusterWorld>(StateScript::Update);
    assert!(std::ptr::fn_addr_eq(
        hook,
        kazooie_crouch_update::<ClusterWorld> as Hook
    ));
    let hook = kazooie_crouch_hook::<ClusterWorld>(StateScript::Exit);
    assert!(std::ptr::fn_addr_eq(
        hook,
        kazooie_crouch_exit::<ClusterWorld> as Hook
    ));
    let hook = kazooie_crouch_hook::<ClusterWorld>(StateScript::Enter);
    assert!(std::ptr::fn_addr_eq(
        hook,
        kazooie_crouch_enter::<ClusterWorld> as Hook
    ));
    assert!(!std::ptr::fn_addr_eq(
        kazooie_crouch_hook::<ClusterWorld>(StateScript::Interrupt),
        crouch_interrupt::<ClusterWorld> as Hook
    ));
}

#[test]
fn z_released_goes_to_the_idle_and_a_beats_b() {
    let mut world = ClusterWorld::new();
    world.released = vec![ControllerButton::Z];
    world.attack = PlayerStateId(0x77);
    world.jump = PlayerStateId(0x78);
    world.pressed = vec![ControllerButton::B];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x77)
    );
    assert_eq!(world.calls("attack_state"), ["attack_state 1"]);
    world.pressed = vec![ControllerButton::B, ControllerButton::A];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId::NONE),
        PlayerStateId(0x78)
    );
    world.pressed = vec![];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId::NONE),
        ids::IDLE
    );
}

#[test]
fn the_last_move_that_applies_wins_together() {
    let mut world = ClusterWorld::new();
    world.fire_ok = true;
    world.intents = vec![Intent::TalonTrot, Intent::PoopEgg];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::EGG_REAR
    );
    world.intents = vec![Intent::PoopEgg, Intent::ShootEgg];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::EGG_BEAK
    );
    world.fire_ok = false;
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId(5)
    );
    world.intents = vec![Intent::ShootEgg, Intent::FlapFlip, Intent::BeakBarge];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId::BEAK_BARGE
    );
    world.intents = vec![Intent::FlapFlip];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId::FLAP_FLIP
    );
}

#[test]
fn the_wonderwing_spends_an_item_and_may_fail() {
    let mut world = ClusterWorld::new();
    world.intents = vec![Intent::Wonderwing];
    world.spent = Some(0x33);
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId(0x33)
    );
    assert_eq!(
        world.calls("spend_item"),
        [format!("spend_item 5 -1 {} 71 1", ids::WONDERWING.0)]
    );
    world.spent = None;
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId(5)
    );
}

#[test]
fn alone_the_first_c_move_that_is_learned_wins_and_a_overrides() {
    let mut world = ClusterWorld::new();
    world.split_up = true;
    world.pressed = vec![ControllerButton::CDown, ControllerButton::CUp];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        PlayerStateId(5)
    );
    world.learned = vec![ABILITY_C_UP];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::PACK_C_UP
    );
    world.learned = vec![ABILITY_C_DOWN, ABILITY_C_UP];
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::PACK_C_DOWN
    );
    world.pressed.push(ControllerButton::A);
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::PACK_JUMP
    );
}

#[test]
fn a_busy_backpack_asks_for_a_passenger() {
    let mut world = ClusterWorld::new();
    world.split_up = true;
    world.learned = vec![ABILITY_C_LEFT];
    world.pressed = vec![ControllerButton::CLeft];
    world.busy = true;
    for (answer, want) in [
        (0, PlayerStateId(5)),
        (1, ids::PICK_UP),
        (2, ids::PICK_UP_TURNING),
        (3, PlayerStateId(5)),
    ] {
        world.passenger = (answer, Vec3::new(10.0, 0.0, 0.0));
        world.me().yaw.set_ideal(0.0);
        assert_eq!(crouch_next_state(&mut world, SLOT, PlayerStateId(5)), want);
        let turned = if answer == 2 { 90.0 } else { 0.0 };
        assert_eq!(world.me().yaw.ideal(), turned, "answer {answer}");
    }
    world.busy = false;
    assert_eq!(
        crouch_next_state(&mut world, SLOT, PlayerStateId(5)),
        ids::PACK_C_LEFT
    );
}

#[test]
fn the_idle_waits_for_the_start_timer_and_the_water_wins() {
    let mut world = ClusterWorld::new();
    world.delta = 0.0;
    world.released = vec![ControllerButton::Z];
    world.me().step_timers.set(START_TIMER, 1.0);
    update_crouch(&mut world, SLOT, Rider::Pair);
    assert_eq!(asked(&world), PlayerStateId::NONE.0);
    world.me().step_timers.set(START_TIMER, 0.0);
    update_crouch(&mut world, SLOT, Rider::Pair);
    assert_eq!(asked(&world), ids::IDLE.0);
    world.water = true;
    update_crouch(&mut world, SLOT, Rider::Pair);
    assert_eq!(asked(&world), PlayerStateId::SWIM.0);
    update_crouch(&mut world, SLOT, Rider::Kazooie);
    assert_eq!(asked(&world), ids::KAZOOIE_SWIM.0);
}

#[test]
fn the_pair_falls_far_but_a_move_may_override() {
    let mut world = ClusterWorld::new();
    world.delta = 0.0;
    world.falling_far = true;
    update_crouch(&mut world, SLOT, Rider::Pair);
    assert!(world.calls("is_falling_far").len() == 1);
    world.slip = true;
    world.drone = PlayerStateId(0x44);
    update_crouch(&mut world, SLOT, Rider::Pair);
    assert!(world.calls("drone_state").len() == 1);
}

#[test]
fn the_crouch_enter_sets_the_slide() {
    let mut world = ClusterWorld::new();
    world.me().state.previous = PlayerStateId(9);
    crouch_enter(&mut world, SLOT);
    assert_eq!(scratch_word(&world, SLOT, 0), CrouchPhase::Slide.word());
    assert_eq!(world.me().step_timers.get(SLIDE_TIMER), 0.7);
}

/// The interrupt hooks are only reached through the state tables, which the oracle's original
/// points at its own resident functions: each asks for its own answer, the carrying one for the
/// pair's crouch and egg states.
#[test]
fn the_interrupt_hooks_ask_their_own_answer() {
    use crate::actors::player::states::egg_fire::egg_interrupt;
    use crate::actors::player::states::flamethrower::flame_interrupt;
    use crate::actors::player::states::kazooie::crouch::kazooie_crouch_interrupt;
    use crate::actors::player::states::kazooie::egg_fire::kazooie_egg_interrupt;
    type Interrupt = fn(&mut ClusterWorld, PlayerSlot);
    let cases: [(Interrupt, &str); 5] = [
        (
            crouch_interrupt::<ClusterWorld>,
            "answer_interrupt_carrying",
        ),
        (egg_interrupt::<ClusterWorld>, "answer_interrupt_carrying"),
        (kazooie_crouch_interrupt::<ClusterWorld>, "answer_interrupt"),
        (kazooie_egg_interrupt::<ClusterWorld>, "answer_interrupt"),
        (flame_interrupt::<ClusterWorld>, "answer_interrupt"),
    ];
    for (interrupt, asked) in cases {
        let mut world = ClusterWorld::new();
        interrupt(&mut world, SLOT);
        assert_eq!(world.log, [asked], "{asked}");
    }
}
