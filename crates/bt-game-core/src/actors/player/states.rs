//! The player's states that the overlays add, grouped into families that
//! share one parameterised implementation (ARCHITECTURE §4.2, §4.13).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::states` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod memory;

use crate::actors::player::PlayerSlot;

/// F14. The states and the transformations (4d), as far as the player's core
/// calls them directly (beside the state table's hooks). 4d names the methods (R-up).
pub trait PlayerStatesWorld {
    /// `_bsjump_entrypoint_16`. Whether the jump state counts as "in the air" for `medium_class`.
    fn jump_is_airborne(&mut self, player: PlayerSlot) -> bool;
    /// `_basnowball_entrypoint_4`. The snowball's size factor.
    fn snowball_scale(&mut self, player: PlayerSlot) -> f32;
}
