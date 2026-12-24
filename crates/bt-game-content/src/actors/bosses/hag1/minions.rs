//! The minions of [Hag 1](super)'s arena: the [flying ones](fly), the [walking ones](ground) and the
//! [spawner] that throws those into the arena.

pub mod fly;
pub mod ground;
pub mod spawner;

use bt_game_core::actors::framework::array::Actor;

/// Sets whether a ground minion has landed (lifecycle bit 20): it stands still until then, and wakes
/// in its next update. The [spawner] sets it at the end of a throw, and the minion itself when it
/// starts with a placement. Gruntilda's attacks and the lift of the arena's exit set it too.
pub(in crate::actors::bosses::hag1) fn set_landed(minion: &mut Actor, landed: bool) {
    minion.lifecycle.set_kind_latch(landed);
}

/// Whether a ground minion has landed ([`set_landed`]).
fn has_landed(minion: &Actor) -> bool {
    minion.lifecycle.kind_latch()
}

/// The ROM content of the minions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MinionsData {
    /// The ground minion's.
    pub ground: ground::GroundMinionData,
    /// The spawner's.
    pub spawner: spawner::MinionSpawnerData,
}
