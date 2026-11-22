//! Banjo and Kazooie and every other playable character, as one component
//! system (ARCHITECTURE §4.1).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod abilities;
pub mod api;
pub mod appearance;
pub mod collision;
pub mod effects;
pub mod input;
pub mod lifecycle;
pub mod movement;
pub mod party;
pub mod state_machine;
pub mod states;
pub mod vitals;

/// A slot of the party's roster (`D_80135490`, eight entries): the original's
/// `int`. The framework only passes it to `PlayerWorld` (Q-4a-7; declared by
/// group 3 of wave 4a, here by step K0-D).
///
/// The value travels as the original's integer (O5): the main player's slot is
/// -1 before a player is controlled, and most callers pass the result on
/// without a test; [`PlayerSlot::NONE`] and [`PlayerSlot::is_none`] are the
/// one test.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerSlot(pub i32);

impl PlayerSlot {
    /// The original's -1: no player.
    pub const NONE: PlayerSlot = PlayerSlot(-1);
    /// The roster's size where the original loops to a literal 8.
    pub const COUNT: i32 = 8;

    /// Whether the slot is the original's -1.
    pub fn is_none(self) -> bool {
        self.0 == -1
    }

    /// The slots 0 to 7 in ascending order, as the original's loops.
    pub fn all() -> impl Iterator<Item = PlayerSlot> {
        (0..Self::COUNT).map(PlayerSlot)
    }
}

/// An ability (the argument of `func_800C6E38`; T28 of 4c's interface plan,
/// O2). **Provisional declaration of wave 4b's step K0-D**: the owner is 4c's
/// group 2, which completes it; 4b's `ProgressWorld` needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AbilityId(pub i32);

/// The cylinder others push a player out of (`func_800A3148`'s three results;
/// T33 of 4c's interface plan, O6: returned). **Provisional declaration of wave
/// 4b's step `rest_collision_volumes`** (D-4b-5: `PlayerWorld::extent` needs
/// it; the owner is 4c's group 2, which may complete it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerExtent {
    /// The cylinder's radius.
    pub radius: f32,
    /// The height of the cylinder's centre above the player's position.
    pub centre_y: f32,
    /// The cylinder's height.
    pub height: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minus_one_is_no_player() {
        assert!(PlayerSlot::NONE.is_none());
        assert!(PlayerSlot(-1).is_none());
        assert!(!PlayerSlot(0).is_none());
        assert!(!PlayerSlot(-2).is_none());
        assert!(!PlayerSlot(7).is_none());
    }

    #[test]
    fn the_roster_has_eight_slots() {
        let all: Vec<_> = PlayerSlot::all().collect();
        assert_eq!(all.len(), 8);
        assert_eq!(all.first(), Some(&PlayerSlot(0)));
        assert_eq!(all.last(), Some(&PlayerSlot(7)));
        assert_eq!(PlayerSlot::COUNT, 8);
    }
}
