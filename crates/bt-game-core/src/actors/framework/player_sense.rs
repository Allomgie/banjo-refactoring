//! What the actors know of the players (`core2/1EE5DF0.c`, the framework's
//! 38 functions): wave 4a, group 3 (`player_sense.md`). **Step K0-D
//! declares [`PlayerSense`]** (T9, a field of `Framework`) and the list of
//! players in range; the refresh, the range tests and the rest are the
//! unit's.

use super::super::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

/// What the actors know of the players (`D_80136F50` to `D_80136F8C`); the
/// frame's refresh fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerSense {
    /// Where the main player was at the refresh (`D_80136F50`).
    pub position: Vec3,
    /// The low half of the word `PlayerWorld::main_player_present` hands
    /// out (`D_80136F5C`; O1). 0 while the sense is inactive.
    pub present: i16,
    /// The low half of the word `PlayerWorld::main_player_noticeable` hands
    /// out (`D_80136F5E`; O1).
    pub noticeable: i16,
    /// The main player's transformation (`D_80136F60`).
    pub transformation: i32,
    /// The main player's movement class (`D_80136F64`).
    pub movement_class: i32,
    /// The players the last range query found (`D_80136F68`).
    pub in_range: PlayersInRange,
}

/// The result of the last range query and the place its reader has reached
/// (`D_80136F68`: eight slots, the count, and the cursor `D_80136F8C`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayersInRange {
    /// The slots found, in ascending order.
    pub slots: [i32; PlayersInRange::ROOM],
    /// How many were found.
    pub count: i32,
    /// The next slot the reader takes.
    pub cursor: i32,
}

impl PlayersInRange {
    /// R-4.11: the original writes past the eight slots into its own count
    /// if more players are found; the port panics.
    pub const ROOM: usize = 8;

    /// The players found, in ascending slot order.
    pub fn found(&self) -> impl Iterator<Item = PlayerSlot> + '_ {
        let count = usize::try_from(self.count).unwrap_or(0).min(Self::ROOM);
        self.slots.iter().take(count).map(|slot| PlayerSlot(*slot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_found_are_the_first_count_slots() {
        let mut range = PlayersInRange::default();
        assert_eq!(range.found().count(), 0);
        range.slots = [3, 5, 7, 0, 0, 0, 0, 0];
        range.count = 3;
        assert_eq!(
            range.found().collect::<Vec<_>>(),
            [PlayerSlot(3), PlayerSlot(5), PlayerSlot(7)]
        );
        range.count = -2;
        assert_eq!(range.found().count(), 0);
        range.count = 99;
        assert_eq!(range.found().count(), PlayersInRange::ROOM);
        assert_eq!(PlayersInRange::ROOM, 8);
    }

    #[test]
    fn the_sense_starts_inactive() {
        let sense = PlayerSense::default();
        assert_eq!((sense.present, sense.noticeable), (0, 0));
        assert_eq!(sense.in_range.count, 0);
    }
}
