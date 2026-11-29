//! The clockwork egg (`overlays/ch/egg/clockwork.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/egg_kinds.md` fills it in. Step K0-F ports
//! the level-0 function [`start_history`] (`func_808007DC_cheggclockwork`).
//!
//! Equivalence decisions:
//! - The original allocates the history's block and fills it with the point; the port owns the
//!   block in the egg's state (bt-core's memory rule: a handle becomes an owned block).

use super::common::{EggActorBounds, EggFlags, EggLaunchBounds, set_sprite_speed, spawn_egg};
use super::motion::{clip_launch, set_bounces, set_fall, set_velocity};
use super::plain::SPRITE_SPEED;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorId;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

/// The clockwork egg's actor id.
const ACTOR_ID: ActorId = ActorId(0x15E);

/// Starts the clockwork egg's history: three copies of the point
/// (`func_808007DC_cheggclockwork`).
#[doc(alias = "func_808007DC_cheggclockwork")]
pub fn start_history<W: EggActorBounds>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    world.egg_state_mut(actor).clockwork_history = Some(Box::new([*point; 3]));
}

/// Launches a clockwork egg for a player: the end point is clipped against the map (`from` to `at`),
/// the egg spawns there, its history starts at `from`, and it is steerable when the low bit of
/// `controllable` is set; it bounces once and rests in its second state
/// (`cheggclockwork_entrypoint_1`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggclockwork_entrypoint_1")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
    controllable: u32,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, ACTOR_ID, &end, owner);
    start_history(world, egg, from);
    let state = world.egg_state_mut(egg);
    let flag = EggFlags::CONTROLLABLE.0;
    state.flags = EggFlags(if controllable & 1 != 0 {
        state.flags.0 | flag
    } else {
        state.flags.0 & !flag
    });
    let this = world.actors_mut().get_mut(egg);
    this.scale = 0.134;
    this.territory.set_kind_state(2);
    set_sprite_speed(world, egg, SPRITE_SPEED);
    set_bounces(world, egg, 1);
    set_fall(world, egg, -2200.0, -100_000.0);
    set_velocity(world, egg, velocity);
    egg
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
