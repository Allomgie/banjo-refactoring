//! What the oracle's cases of the forcefield cannot reach.

use super::super::test_world::{PART, TestWorld};
use super::draw;
use bt_render::gfx::display_list::DisplayList;

#[test]
#[should_panic(expected = "the forcefield has a marker")]
fn a_forcefield_without_a_marker_is_not_drawn() {
    let mut world = TestWorld::new();
    world.framework.actors.get_mut(PART).marker = None;
    draw(&mut world, PART, &mut DisplayList::default());
}
