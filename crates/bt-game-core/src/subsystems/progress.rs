//! Game flags and the contents of the save data (ARCHITECTURE §4.17).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::subsystems::progress` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// A game flag: the original's index into the flags of the save data
/// (`flag_e`, `include/gameflags.h`), as it comes (O2, O5: the original
/// takes an `int` and the accessors answer for values outside the six
/// blocks).
///
/// **Provisional declaration of wave 4a's step K0-D.** The owner is 4b's
/// group 4 (`subsystems::progress`, T7 of the 4b interface plan); 4a's
/// declarations (the descriptor's removal flag, `ProgressWorld`) need the
/// type to compile. 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameFlag(pub u16);

impl GameFlag {
    /// The flag stored in a descriptor: 0 stands for none (O4: one test).
    pub fn from_raw(raw: u16) -> Option<GameFlag> {
        (raw != 0).then_some(GameFlag(raw))
    }

    /// The stored value of an optional flag: 0 for none.
    pub fn to_raw(flag: Option<GameFlag>) -> u16 {
        flag.map_or(0, |flag| flag.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_no_flag() {
        assert_eq!(GameFlag::from_raw(0), None);
        assert_eq!(GameFlag::from_raw(1), Some(GameFlag(1)));
        assert_eq!(GameFlag::from_raw(0xFFFF), Some(GameFlag(0xFFFF)));
        assert_eq!(GameFlag::to_raw(None), 0);
        assert_eq!(GameFlag::to_raw(Some(GameFlag(0x2A))), 0x2A);
    }
}
