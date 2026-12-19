use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::transit::chuffy::{self, ChuffyExit};
use bt_game_core::world::transit::goto;
use bt_game_core::world::transit::map_exits::ExitTarget;

use crate::world::World;

/// `_gcgoto_entrypoint_3`. Rule (D-6): the target's map goes on as the `int` the original takes.
pub(in crate::world) fn warp_from(
    world: &mut World,
    node: Option<NodePropRef>,
    target: ExitTarget,
) {
    goto::warp_from(world, node, i32::from(target.map.0), target.exit);
}

fn exit_target(exit: ChuffyExit) -> ExitTarget {
    ExitTarget {
        map: MapId(exit.map.0),
        exit: exit.exit,
    }
}

/// `_chchuffycont_entrypoint_0`. Rule (D-7): Chuffy's exit and the map exit are the same pair (map, exit).
pub(in crate::world) fn chuffy_cab_exit(world: &mut World) -> Option<ExitTarget> {
    chuffy::cab_exit(world).map(exit_target)
}

/// `_chchuffycont_entrypoint_1`. Rule (D-7): as the cab's.
pub(in crate::world) fn chuffy_wagon_exit(world: &mut World) -> Option<ExitTarget> {
    chuffy::wagon_exit(world).map(exit_target)
}
