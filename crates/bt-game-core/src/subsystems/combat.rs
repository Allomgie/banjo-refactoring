//! Damage rules between actors.
//!
//! Nothing is ported here yet but the service trait [`CombatWorld`], with the
//! one method the collision's area hits call (wave 4b's step
//! `rest_collision_volumes`, D-4b-5). The TUs this module receives are listed
//! under `bt_game::subsystems::combat` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

use crate::actors::framework::markers::MarkerId;

/// Up-calls into `subsystems::combat` (4d's F17, group L9, which completes
/// the trait with `apply_hit` and the hit table's methods).
pub trait CombatWorld {
    /// Matches an attacker and a target against the hit table and sends the
    /// hit to both markers; `false` without a row (`_glhittableDll_entrypoint_1`;
    /// the plan of L9 names it `resolve_hit`). The attacker is `None` where the
    /// original passes NULL (`func_80109C20`, which has no caller in the game).
    /// `g2/collision_volumes.md` F17 to F20, step `rest_collision_volumes`,
    /// D-4b-5; owner: 4d L9.
    fn resolve_hit(&mut self, attacker: Option<MarkerId>, target: MarkerId) -> bool;
}
