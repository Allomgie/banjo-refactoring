//! The collectibles' kinds: the actors that lie in the world and give the player an item.
//!
//! The registry of the placed collectibles is `bt_game_core::collectibles`; the kinds of this module are
//! the content built on it. The family's list of kinds is [`collectible_kinds`].

use bt_game_core::actors::framework::{KindEntry, kind::ActorId};

pub mod pickups;

/// What the collectibles' kinds reach, all kinds together: the union of the kinds' bundles (T27).
/// `bt_game`'s world satisfies it; an adapter implements the traits of one kind's bundle.
pub trait CollectiblesKindsWorld: pickups::PickupsServices {}

impl<W: pickups::PickupsServices> CollectiblesKindsWorld for W {}

/// The kinds of the family, each with the actor id it is registered under (the rows of the original's
/// table of getters, `ge/markersDll.c`).
pub fn collectible_kinds<W: CollectiblesKindsWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    pickups::pickup_kinds()
}
