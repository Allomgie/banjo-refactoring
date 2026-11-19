//! The respawn records and their state machine (`core2/1EE06E0.c`): wave 4a,
//! group 2 (`spawn_respawn.md` T6). **Step K0-D declares the records, the
//! kind's respawn table and the pool**; the functions (acquire, release, the
//! five-state machine, `set_respawn_state`) are the unit's.

use super::kit::audio::SoundDesc;
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::ShortVec3;

/// The slots the pool starts with (`freelist_new(0x18, 0xC)`); the pool
/// grows.
pub const RESPAWN_POOL_INITIAL: i32 = 12;

/// The number of states a respawn table has an entry for.
pub const RESPAWN_STATES: usize = 5;

/// The most points one burst takes from the actor's volumes (R-4.11: the
/// original's buffer holds twenty).
pub const BURST_POINTS: usize = 20;

/// The state of a respawn record (+0x0A; O2: a newtype, the values pass
/// through and the switch has other paths).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnState(pub i16);

impl RespawnState {
    /// 0: the actor is alive.
    pub const ALIVE: RespawnState = RespawnState(0);
    /// 1: the actor relocates to its home.
    pub const RELOCATING: RespawnState = RespawnState(1);
    /// 2: the actor vanishes.
    pub const VANISHING: RespawnState = RespawnState(2);
    /// 3: the actor waits to return.
    pub const WAITING: RespawnState = RespawnState(3);
    /// 4: the actor returns.
    pub const RETURNING: RespawnState = RespawnState(4);
}

/// The record's word at +0x0C: the actor's home territory. Bits 31 to 20 are
/// the group, bits 19 to 8 the volume; bits 7 to 0 stay in the word (O3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeTerritory(pub u32);

impl HomeTerritory {
    /// The territory group, bits 31 to 20.
    pub fn group(self) -> u32 {
        self.0 >> 20
    }

    /// Stores the group: its low twelve bits.
    pub fn set_group(&mut self, group: u32) {
        self.0 = (self.0 & 0x000F_FFFF) | (group & 0xFFF) << 20;
    }

    /// The territory volume, bits 19 to 8.
    pub fn volume(self) -> u32 {
        (self.0 >> 8) & 0xFFF
    }

    /// Stores the volume: its low twelve bits.
    pub fn set_volume(&mut self, volume: u32) {
        self.0 = (self.0 & !(0xFFF << 8)) | (volume & 0xFFF) << 8;
    }
}

/// A respawn record, 0x18 bytes in the original. The padding bytes travel
/// with the record (the snapshot copies the whole record, O10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RespawnRecord {
    /// The wait, then the return's delay, in seconds (+0x00).
    pub timer: f32,
    /// Where the actor's home is, in whole units (+0x04).
    pub home: ShortVec3,
    /// The record's state (+0x0A).
    pub state: RespawnState,
    /// The home territory (+0x0C).
    pub home_territory: HomeTerritory,
    /// Two bytes the original leaves alone (+0x10).
    pub padding: [u8; 2],
    /// The actor's home yaw (+0x12).
    pub home_yaw: i16,
    /// The next volume of the particle burst (+0x14).
    pub burst_cursor: i16,
    /// Two bytes the original leaves alone (+0x16).
    pub tail_padding: [u8; 2],
}

/// The options of a respawn table's entry (+0x02).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnOptions(pub i16);

impl RespawnOptions {
    /// The actor stays active.
    pub const STAYS_ACTIVE: RespawnOptions = RespawnOptions(1);
    /// The state starts no particle burst.
    pub const NO_BURST: RespawnOptions = RespawnOptions(2);
    /// The actor keeps its presence.
    pub const KEEPS_PRESENCE: RespawnOptions = RespawnOptions(4);

    /// Whether any bit of the option is set.
    pub fn has(self, option: RespawnOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// One entry of a kind's respawn table (ROM content of the kind): the
/// animation index the state plays and its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnEntry {
    /// The animation entry the state starts (+0x00).
    pub animation: i16,
    /// The entry's options (+0x02).
    pub options: RespawnOptions,
}

/// A kind's respawn table: one entry per state.
pub type RespawnTable = [RespawnEntry; RESPAWN_STATES];

/// A kind's respawn table: its place in [`RespawnRecords::tables`] (O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RespawnTableRef(pub u16);

/// The initialised data of `core2/1EE06E0.c` (ROM content, loaded at run
/// time by the loader of `bt_game`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RespawnData {
    /// The sound the vanish plays (`D_801244F0`).
    pub vanish_sound: SoundDesc,
    /// The sound the return plays (`D_801244FC`).
    pub return_sound: SoundDesc,
    /// The particle burst's set-up script (`D_80124508`).
    pub burst_setup: Vec<i16>,
    /// The particle burst's script (`D_80124538`).
    pub burst_particle: Vec<i16>,
}

/// The respawn records (`D_80136F00`), the map's delay factor
/// (`D_80136F10`) and the kinds' tables. A field of `Framework`
/// (`respawns`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RespawnRecords {
    /// The pool of records; `None` before `init` and after `free` (the
    /// original's NULL pointer).
    pub pool: Option<FreeListPool<RespawnRecord>>,
    /// The map's delay factor (`D_80136F10`); starts at 0.0.
    pub delay_factor: f32,
    /// The kinds' respawn tables, by [`RespawnTableRef`].
    pub tables: Vec<RespawnTable>,
    /// The initialised data.
    pub data: RespawnData,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_states_are_numbered_from_zero() {
        let states = [
            RespawnState::ALIVE,
            RespawnState::RELOCATING,
            RespawnState::VANISHING,
            RespawnState::WAITING,
            RespawnState::RETURNING,
        ];
        for (number, state) in states.iter().enumerate() {
            assert_eq!(usize::try_from(state.0), Ok(number));
        }
        assert_eq!(states.len(), RESPAWN_STATES);
    }

    #[test]
    fn the_home_territory_is_a_group_and_a_volume() {
        let territory = HomeTerritory(0xABCD_EF12);
        assert_eq!(territory.group(), 0xABC);
        assert_eq!(territory.volume(), 0xDEF);
        assert_eq!(HomeTerritory(0xFF).group(), 0);
        assert_eq!(HomeTerritory(0xFFF0_00FF).volume(), 0);
        let mut territory = HomeTerritory(u32::MAX);
        territory.set_group(0x123);
        assert_eq!(territory.0, 0x123F_FFFF);
        territory.set_group(0xFFFF_F456);
        assert_eq!(territory.group(), 0x456, "the low twelve bits");
        let mut territory = HomeTerritory(u32::MAX);
        territory.set_volume(0x123);
        assert_eq!(territory.0, 0xFFF1_23FF);
        territory.set_volume(0xFFFF_F456);
        assert_eq!(territory.volume(), 0x456);
        assert_eq!(territory.0 >> 20, 0xFFF);
        assert_eq!(territory.0 & 0xFF, 0xFF, "bits 7 to 0 stay");
    }

    #[test]
    fn an_option_is_a_bit_of_the_entry() {
        let options =
            RespawnOptions(RespawnOptions::STAYS_ACTIVE.0 | RespawnOptions::KEEPS_PRESENCE.0);
        assert!(options.has(RespawnOptions::STAYS_ACTIVE));
        assert!(options.has(RespawnOptions::KEEPS_PRESENCE));
        assert!(!options.has(RespawnOptions::NO_BURST));
        assert!(!RespawnOptions(0).has(RespawnOptions::NO_BURST));
        assert_eq!(
            [
                RespawnOptions::STAYS_ACTIVE.0,
                RespawnOptions::NO_BURST.0,
                RespawnOptions::KEEPS_PRESENCE.0
            ],
            [1, 2, 4]
        );
    }

    #[test]
    fn the_records_start_without_a_pool_and_with_delay_factor_zero() {
        let records = RespawnRecords::default();
        assert!(records.pool.is_none());
        assert_eq!(records.delay_factor, 0.0);
        assert_eq!(RESPAWN_POOL_INITIAL, 12);
        assert_eq!(BURST_POINTS, 20);
    }
}
