//! What the framework needs from the rest of the game (decision A3 of
//! stage F, ARCHITECTURE D-27).
//!
//! The framework's functions take `world: &mut W` with `W: ActorWorld`.
//! The trait gives short borrows of the state the framework owns and the
//! **up-calls**: calls into modules later in the order (the registry of
//! kinds in `bt_game`, the cube grid of `world::spatial`), each documented
//! with the original's name. No borrow from an accessor is held across
//! another call through the world: a kind's hook gets the whole world.
//!
//! The concrete `World` of the game implements this trait once the modules
//! behind the up-calls are ported; the oracle adapters implement it with
//! stubs.

use super::array::Actors;
use super::kind::{ActorInfo, KindRef};
use super::markers::Markers;
use super::messages::MessageReplies;

/// The rest of the game, as the actor framework sees it.
pub trait ActorWorld: Sized {
    /// The actor array.
    fn actors(&mut self) -> &mut Actors;

    /// The marker pool.
    fn markers(&mut self) -> &mut Markers;

    /// The actor array and the marker pool at once.
    fn actors_and_markers(&mut self) -> (&mut Actors, &mut Markers);

    /// The reply registers of messages.
    fn replies(&mut self) -> &mut MessageReplies;

    /// The descriptor of a kind, from the registry of `bt_game`. The
    /// original calls the kind's getter, whose address the actor holds.
    fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self>;
}
