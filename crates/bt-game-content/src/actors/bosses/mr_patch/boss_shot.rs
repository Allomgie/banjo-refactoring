//! The camera shot a boss holds: a pod of the main camera that runs along a camera node and tracks
//! an actor.
//!
//! Several bosses keep the same byte, whether they hold a shot, and the same pair of functions
//! around it: a new shot replaces the one that is held, and a held one can be given back. What
//! differs is where the byte lies (the boss' data block 0 embeds a [`HeldShot`]) and which markers
//! the shot is given, which the caller passes.
//!
//! A boss that uses them embeds a [`HeldShot`] in its data block 0 (`impl Embeds<HeldShot>`) and has
//! [`BossShotServices`] among its services; [`start`] and [`release`] need nothing else.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80802A2C_chinflatableboss`, `func_80802210_changlerboss` | [`start`] |
//! | `func_80802A9C_chinflatableboss`, `func_80802288_changlerboss` | [`release`] |

use crate::kind::{Embeds, block_part_mut};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::camera::pod::PodFlags;

/// Whether a boss holds a shot: a part of his data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldShot(pub bool);

/// What a boss' shots need of the world.
pub trait BossShotServices: ActorWorld {
    /// `_capod_entrypoint_13`: puts the main camera into a pod with a node camera
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_14`: releases the main camera's pod (`pod::main_release_pod`; bound
    /// `PodWorld`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
}

/// Starts a shot at a camera node; one that is held is given back first, and the letterbox then
/// stays closed.
#[doc(alias = "func_80802A2C_chinflatableboss")]
#[doc(alias = "func_80802210_changlerboss")]
pub fn start<W: BossShotServices, S: Embeds<HeldShot>>(
    world: &mut W,
    actor: ActorIndex,
    track: Option<MarkerId>,
    target: Option<MarkerId>,
    node: i32,
    flags: PodFlags,
) {
    let mut flags = flags;
    if block_part_mut::<W, S, HeldShot>(world, actor, 0).0 {
        flags.0 |= PodFlags::LETTERBOX_IN_AT_ONCE.0;
        world.main_release_pod(false);
    }
    world.main_enter_pod_with_node_camera(track, target, node, flags);
    *block_part_mut::<W, S, HeldShot>(world, actor, 0) = HeldShot(true);
}

/// Gives the held shot back, if there is one.
#[doc(alias = "func_80802A9C_chinflatableboss")]
#[doc(alias = "func_80802288_changlerboss")]
pub fn release<W: BossShotServices, S: Embeds<HeldShot>>(world: &mut W, actor: ActorIndex) {
    if block_part_mut::<W, S, HeldShot>(world, actor, 0).0 {
        world.main_release_pod(false);
        *block_part_mut::<W, S, HeldShot>(world, actor, 0) = HeldShot(false);
    }
}
