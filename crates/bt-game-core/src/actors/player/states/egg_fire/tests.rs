//! Unit tests of the egg states: the four tables' pointers, the queue, the marks and the decisions
//! after them, which the oracle's uniform stubs cannot tell apart.

use super::super::crouch::world::{ClusterWorld, SLOT};
use super::super::kazooie::egg_fire::{
    kazooie_egg_ass_enter, kazooie_egg_ass_exit, kazooie_egg_ass_hook, kazooie_egg_ass_update,
    kazooie_egg_head_enter, kazooie_egg_head_exit, kazooie_egg_head_hook, kazooie_egg_head_update,
};
use super::*;
use bt_render::animation::controller::PlaybackType;

type Hook = StateHook<ClusterWorld>;
type Getter = fn(StateScript) -> Hook;

fn is(got: Hook, want: Hook) -> bool {
    std::ptr::fn_addr_eq(got, want)
}

fn pass(world: &mut ClusterWorld, from: f32, to: f32) {
    let controller = world.me().animation.controller_mut();
    controller.set_timer(from);
    controller.set_animation_timer(to);
}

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

/// A world in the middle of a state: entered, with eggs left.
fn entered(fire: EggFire) -> ClusterWorld {
    let mut world = ClusterWorld::new();
    world.supply = 3;
    world.kind = 4;
    world.burst = 2;
    enter_egg_fire(&mut world, SLOT, fire);
    world.log.clear();
    world
}

const ALL: [EggFire; 4] = [
    EggFire::PAIR_REAR,
    EggFire::PAIR_BEAK,
    EggFire::KAZOOIE_REAR,
    EggFire::KAZOOIE_BEAK,
];

#[test]
fn the_eight_getters_name_their_four_hooks() {
    let rows: [(Getter, [Hook; 3]); 4] = [
        (
            egg_ass_hook::<ClusterWorld>,
            [
                egg_ass_exit::<ClusterWorld>,
                egg_ass_enter::<ClusterWorld>,
                egg_ass_update::<ClusterWorld>,
            ],
        ),
        (
            egg_head_hook::<ClusterWorld>,
            [
                egg_head_exit::<ClusterWorld>,
                egg_head_enter::<ClusterWorld>,
                egg_head_update::<ClusterWorld>,
            ],
        ),
        (
            kazooie_egg_ass_hook::<ClusterWorld>,
            [
                kazooie_egg_ass_exit::<ClusterWorld>,
                kazooie_egg_ass_enter::<ClusterWorld>,
                kazooie_egg_ass_update::<ClusterWorld>,
            ],
        ),
        (
            kazooie_egg_head_hook::<ClusterWorld>,
            [
                kazooie_egg_head_exit::<ClusterWorld>,
                kazooie_egg_head_enter::<ClusterWorld>,
                kazooie_egg_head_update::<ClusterWorld>,
            ],
        ),
    ];
    for (getter, [exit, enter, update]) in rows {
        assert!(is(getter(StateScript::Exit), exit));
        assert!(is(getter(StateScript::Enter), enter));
        assert!(is(getter(StateScript::Update), update));
        assert!(!is(getter(StateScript::Interrupt), update));
        assert!(!is(getter(StateScript::Update), enter));
    }
    assert!(is(
        egg_ass_hook::<ClusterWorld>(StateScript::Interrupt),
        egg_head_hook::<ClusterWorld>(StateScript::Interrupt)
    ));
    assert!(!is(
        egg_ass_hook::<ClusterWorld>(StateScript::Interrupt),
        kazooie_egg_ass_hook::<ClusterWorld>(StateScript::Interrupt)
    ));
}

#[test]
fn only_kazooie_opens_and_closes_her_session() {
    for fire in ALL {
        let mut world = ClusterWorld::new();
        enter_egg_fire(&mut world, SLOT, fire);
        exit_egg_fire(&mut world, SLOT, fire);
        let wants = usize::from(fire.rider == Rider::Kazooie);
        assert_eq!(world.calls("enter_session").len(), wants);
        assert_eq!(world.calls("leave_session").len(), wants);
        assert_eq!(world.calls("reset_gravity").len(), 1);
    }
}

#[test]
fn the_queue_never_passes_the_burst() {
    for fire in ALL {
        let mut world = entered(fire);
        world.intents = vec![fire.intent()];
        world.fire_ok = true;
        for expected in [2, 2] {
            update_egg_fire(&mut world, SLOT, fire);
            assert_eq!(scratch_word(&world, SLOT, 0), expected);
        }
        world.burst = 5;
        update_egg_fire(&mut world, SLOT, fire);
        assert_eq!(scratch_word(&world, SLOT, 0), 3);
        world.fire_ok = false;
        update_egg_fire(&mut world, SLOT, fire);
        assert_eq!(scratch_word(&world, SLOT, 0), 3);
    }
}

#[test]
fn no_eggs_left_fire_nothing_but_the_state_still_decides() {
    for fire in ALL {
        let mut world = entered(fire);
        world.supply = 0;
        pass(&mut world, 0.0, 1.0);
        update_egg_fire(&mut world, SLOT, fire);
        assert!(world.calls("lay_egg").is_empty() && world.calls("shoot_egg").is_empty());
        assert_eq!(world.calls("set_state").len(), 1);
    }
}

#[test]
fn the_rear_egg_is_laid_when_the_mark_is_passed() {
    let mut world = entered(EggFire::PAIR_REAR);
    pass(&mut world, 0.0, 0.3);
    update_egg_fire(&mut world, SLOT, EggFire::PAIR_REAR);
    assert!(world.calls("lay_egg").is_empty());
    pass(&mut world, 0.3, 0.39);
    update_egg_fire(&mut world, SLOT, EggFire::PAIR_REAR);
    assert_eq!(world.calls("lay_egg"), ["lay_egg 4 60 -18"]);
    assert_eq!(world.calls("use_ability"), ["use_ability 0x43"]);
    let mut world = entered(EggFire::KAZOOIE_REAR);
    pass(&mut world, 0.3, 0.39);
    update_egg_fire(&mut world, SLOT, EggFire::KAZOOIE_REAR);
    assert_eq!(world.calls("lay_egg"), ["lay_egg 4 45 25"]);
}

#[test]
fn the_beak_egg_has_three_marks() {
    let mut world = entered(EggFire::PAIR_BEAK);
    pass(&mut world, 0.05, 0.15);
    update_egg_fire(&mut world, SLOT, EggFire::PAIR_BEAK);
    assert_eq!(world.calls("launch_sound").len(), 1);
    assert!(world.calls("kind_sound").is_empty());
    pass(&mut world, 0.35, 0.45);
    update_egg_fire(&mut world, SLOT, EggFire::PAIR_BEAK);
    assert_eq!(world.calls("kind_sound"), ["kind_sound 4"]);
    assert!(world.calls("shoot_egg").is_empty());
    pass(&mut world, 0.45, 0.48);
    update_egg_fire(&mut world, SLOT, EggFire::PAIR_BEAK);
    assert_eq!(world.calls("shoot_egg"), ["shoot_egg 4 80 120"]);
    let mut world = entered(EggFire::KAZOOIE_BEAK);
    pass(&mut world, 0.4, 0.44);
    update_egg_fire(&mut world, SLOT, EggFire::KAZOOIE_BEAK);
    assert_eq!(world.calls("shoot_egg"), ["shoot_egg 4 33 80"]);
}

#[test]
fn a_queued_egg_restarts_the_animation_and_counts_as_played() {
    let fire = EggFire::PAIR_REAR;
    let mut world = entered(fire);
    world.intents = vec![fire.intent()];
    world.fire_ok = true;
    update_egg_fire(&mut world, SLOT, fire);
    assert_eq!(scratch_word(&world, SLOT, 0), 2);
    pass(&mut world, 0.4, 0.5);
    update_egg_fire(&mut world, SLOT, fire);
    assert_eq!(scratch_word(&world, SLOT, 1), 2);
    pass(&mut world, 0.4, 0.5);
    update_egg_fire(&mut world, SLOT, fire);
    assert_eq!(scratch_word(&world, SLOT, 1), 2);
}

#[test]
fn z_held_goes_to_the_crouch_or_its_moves_and_z_up_to_the_idle() {
    for fire in ALL {
        let mut world = entered(fire);
        world.falling_far = true;
        update_egg_fire(&mut world, SLOT, fire);
        assert_eq!(asked(&world), fire.fall_state().0);
        world.falling_far = false;
        world.held = vec![ControllerButton::Z];
        world.pair_moves = PlayerStateId(0x61);
        world.kazooie_moves = PlayerStateId(0x62);
        pass(&mut world, 0.0, fire.threshold() + 0.01);
        update_egg_fire(&mut world, SLOT, fire);
        let want = if fire.rider == Rider::Pair {
            0x61
        } else {
            0x62
        };
        assert_eq!(asked(&world), want);
        pass(&mut world, 0.0, fire.threshold());
        update_egg_fire(&mut world, SLOT, fire);
        assert_eq!(asked(&world), PlayerStateId::NONE.0);
        world.held.clear();
        world
            .me()
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Stopped);
        update_egg_fire(&mut world, SLOT, fire);
        assert_eq!(asked(&world), fire.idle_state().0);
    }
}

/// Each state restarts its animation from its own start when an egg is queued; only Kazooie's rear
/// egg shortens the animation too.
#[test]
fn the_restart_sets_the_start_and_only_the_kazooie_rear_shortens_the_animation() {
    let marks = [(0.4885, 0.349), (0.5919, 0.3878), (0.6, 0.32), (0.55, 0.32)];
    for (fire, (mark, start)) in ALL.into_iter().zip(marks) {
        let mut world = entered(fire);
        world.me().animation.controller_mut().set_duration(1.25);
        set_scratch_word(&mut world, SLOT, 0, 2);
        pass(&mut world, mark - 0.01, mark + 0.01);
        repeat_when_queued(&mut world, SLOT, fire);
        let controller = world.me().animation.controller_mut();
        assert_eq!(controller.start_position(), start, "{fire:?}");
        let duration = if fire == EggFire::KAZOOIE_REAR {
            0.498_214_22
        } else {
            1.25
        };
        assert_eq!(controller.duration(), duration, "{fire:?}");
    }
}
