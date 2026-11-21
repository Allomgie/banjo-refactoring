//! The cheat table.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the cheat id [`Cheat`] (T29) with the
//! constants the plans name and the service trait [`CheatWorld`] (F36 and the
//! methods `g4/cheats.md` adds). The module has no state of its own (INTERFACE
//! section 3.1: the cheat table is ROM content, loaded by `bt_game`) and is one
//! file (`g4/cheats.md` section 6), which the functions of `core2/1EAD6C0.c`
//! fill.

/// A cheat: the row of the cheat table (T29 of the 4b interface plan; O2:
/// the callers pass a number).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cheat(pub i32);

impl Cheat {
    /// [P, Q-4b4-3: the names follow `gameflags.h`'s order of the "active" flags
    /// and what this unit does with the rows] Doubled feathers (F165).
    pub const FEATHERS: Self = Self(1);
    /// Doubled eggs (F165).
    pub const EGGS: Self = Self(2);
    /// \[P, P4-07: Q-4b2-23\] Cheat 8: the steps of `physics_steps` go 1.5 times
    /// as fast (4b-2's `STEP_SPEED_CHEAT`; the name follows `gameflags.h`'s order).
    pub const SUPERBADDY: Self = Self(8);
    /// The cheat whose activation fills the main player's health (F168).
    pub const HONEYKING: Self = Self(9);
    /// Infinite eggs and feathers (F165).
    pub const NESTKING: Self = Self(10);
}

/// Up-calls into `subsystems::cheats` (4b's F36 with the methods
/// `g4/cheats.md` adds for 4d L3 and `session`).
pub trait CheatWorld {
    /// Whether a cheat is on (`func_800D3E40`).
    fn cheat_active(&mut self, cheat: Cheat) -> bool;
    // -- NEW: callers in 4d L3 (the menus, the code chamber), 4b `session::game_init`
    /// `func_800D3DD0`, `func_800D3E14`, `func_800D3E6C`, `func_800D3EC8`, `func_800D3FC0`.
    fn cheat_unlocked(&mut self, cheat: Cheat) -> bool;
    fn cheat_disabled(&mut self, cheat: Cheat) -> bool;
    fn cheat_enterable(&mut self, cheat: Cheat) -> bool;
    fn cheat_not_disabled(&mut self, cheat: Cheat) -> bool;
    fn cheat_text(&mut self, cheat: Cheat) -> u16;
    /// `func_800D3FD4`: the capacities of eggs and feathers from the cheats.
    fn apply_cheat_capacities(&mut self, enable: i32);
    /// `func_800D3EF4`, `func_800D3F2C`, `func_800D3F58`.
    fn unlock_cheat(&mut self, cheat: Cheat);
    fn disable_cheat(&mut self, cheat: Cheat);
    fn set_cheat_active(&mut self, cheat: Cheat, on: i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_named_cheats_have_the_tables_rows() {
        assert_eq!(Cheat::FEATHERS, Cheat(1));
        assert_eq!(Cheat::EGGS, Cheat(2));
        assert_eq!(Cheat::SUPERBADDY, Cheat(8));
        assert_eq!(Cheat::HONEYKING, Cheat(9));
        assert_eq!(Cheat::NESTKING, Cheat(10));
    }
}
