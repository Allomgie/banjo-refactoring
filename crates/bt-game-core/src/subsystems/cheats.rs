//! The cheat table.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::subsystems::cheats` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// A cheat: the row of the cheat table (T29 of the 4b interface plan; O2:
/// the callers pass a number).
///
/// **Provisional declaration of wave 4a's step R-D.** The owner is 4b's
/// group 4 (`subsystems::cheats`); 4a's animation unit asks whether a cheat
/// is on (`func_801026CC`, cheat 8; `g1/animation.md` C25). 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cheat(pub i32);

/// Up-calls into `subsystems::cheats` (4b's F36, `CheatWorld`; the root
/// file of the module it calls into, Q-4b-2). The owner is 4b's group 4; a
/// new trait of step R-D.
pub trait CheatWorld {
    /// Whether a cheat is on (`func_800D3E40`).
    fn cheat_active(&mut self, cheat: Cheat) -> bool;
}
