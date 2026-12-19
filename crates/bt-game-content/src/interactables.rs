//! Objects the player interacts with, such as doors, switches and platforms.
//!
//! The family's list of kinds is [`interactable_kinds`]; the TUs this module
//! receives are listed under `bt_game::interactables` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

use bt_game_core::actors::framework::{KindEntry, kind::ActorId};

pub mod fire_torch;

use fire_torch::{FireTorchBounds, fire_torch_kinds};

/// What the interactables reach, all kinds together: the union of the kinds'
/// bundles (T27). `bt_game`'s world satisfies it; an adapter implements the
/// traits of one kind's bundle.
pub trait InteractablesWorld: FireTorchBounds {}

impl<W: FireTorchBounds> InteractablesWorld for W {}

/// The kinds of the family, each with the actor id it is registered under
/// (the rows of the original's table of getters, `ge/markersDll.c`).
/// `bt_game` walks the lists of all families in a fixed order and fills its
/// table of kinds from them.
pub fn interactable_kinds<W: InteractablesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = Vec::new();
    kinds.extend(fire_torch_kinds::<W>());
    kinds
}
