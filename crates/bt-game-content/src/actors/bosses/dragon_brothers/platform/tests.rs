//! Unit tests of the platform: the descriptor's hooks, and its way up and down again as the dragon commands it.

use super::super::CUTSCENE;
use super::super::tests::{Call, PART, World, follows_its_path, part_world};
use super::*;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_render::gfx::display_list::DisplayList;

#[test]
fn the_descriptor_holds_the_hooks_of_the_module() {
    let info = info::<World>();
    assert!(follows_its_path(&info));
    assert!(info.on_message.is_none() && info.handlers.is_none());
    let mut world = part_world(CUTSCENE, Motion::default());
    info.draw.expect("a draw")(&mut world, PART, &mut DisplayList::default());
    assert_eq!(world.calls, [Call::Draw(PART)]);
}

#[test]
fn the_platform_goes_where_the_dragon_wants_it_and_says_so() {
    let mut world = part_world(CUTSCENE, Motion::default());
    world.delta = 0.1;
    let platform = world.framework.actors.get_mut(PART);
    platform.position = PLACE;
    platform.territory.set_kind_state(LOWERED.0);
    let dragon_at = dragon_of(&world, PART);
    for (command, answer, rest) in [
        (PlatformCommand::RAISE, PlatformCommand::RAISED, RAISED),
        (PlatformCommand::LOWER, PlatformCommand::LOWERED, LOWERED),
    ] {
        world.calls.clear();
        dragon_mut(&mut world, dragon_at).platform_command = command;
        let mut frames = 0;
        while dragon(&world, dragon_at).platform_command == command {
            update(&mut world, PART);
            frames += 1;
            assert!(frames < 100, "the platform arrives");
        }
        let arrived = dragon(&world, dragon_at).platform_command;
        assert_eq!((arrived, state(&world, PART)), (answer, rest));
        let stops = |call: &&Call| matches!(call, Call::Sound(..));
        assert_eq!(world.calls.iter().filter(stops).count(), 1);
    }
}
