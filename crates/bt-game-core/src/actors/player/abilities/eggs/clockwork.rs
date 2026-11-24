//! The clockwork egg (`overlays/ch/egg/clockwork.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/egg_kinds.md` fills it in. Step K0-F ports
//! the level-0 function [`start_history`] (`func_808007DC_cheggclockwork`).
//!
//! Equivalence decisions:
//! - The original allocates the history's block and fills it with the point; the port owns the
//!   block in the egg's state (bt-core's memory rule: a handle becomes an owned block).

use super::common::EggActorBounds;
use crate::actors::framework::array::ActorIndex;
use bt_core::math::vec3::Vec3;

/// Starts the clockwork egg's history: three copies of the point
/// (`func_808007DC_cheggclockwork`).
#[doc(alias = "func_808007DC_cheggclockwork")]
pub fn start_history<W: EggActorBounds>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    world.egg_state_mut(actor).clockwork_history = Some(Box::new([*point; 3]));
}

#[cfg(test)]
mod tests {
    use super::super::common::tests::world_with_one_actor;
    use super::*;

    #[test]
    fn the_history_starts_as_three_copies_of_the_point() {
        let mut world = world_with_one_actor();
        let point = Vec3::new(1.0, 2.0, 3.0);
        start_history(&mut world, ActorIndex(0), &point);
        let history = world.egg.clockwork_history.as_deref().expect("a history");
        assert_eq!(*history, [point; 3]);
    }
}
