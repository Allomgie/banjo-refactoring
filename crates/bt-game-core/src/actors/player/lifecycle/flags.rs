//! The player flags' block `PlayerFlags` and its functions (`core2/baflag.c`).
//!
//! The block at +0x80 of a player: one byte per flag, which the setters store as 1 and 0. This
//! step (4c K0-a) ports [`PlayerFlags::get`] (`baflag_isTrue`), [`PlayerFlags::is_clear`]
//! (`baflag_isFalse`), [`PlayerFlags::set`] (`baflag_set`) and [`PlayerFlags::clear`]
//! (`baflag_clear`); the rest of the wave 4c adds [`PlayerFlags::clear_all`]
//! (`baflag_clearAll`).
//!
//! Equivalence decisions:
//!
//! * A flag beyond the block's 0x42 bytes panics (Q-4c3-6): the original reads or writes beside
//!   the block. No caller does it.
//! * [`PlayerFlags::get`] hands the byte out as it is (O1), not as a `bool`.

use crate::actors::player::PlayerFlagId;

/// The flags' block (`BaFlag`, +0x80, 0x42 bytes) \[O1: the bytes stay bytes\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerFlags {
    pub bytes: [u8; PlayerFlagId::COUNT],
}

impl Default for PlayerFlags {
    /// Every flag byte 0 (the allocation's zero; arrays beyond 32 entries have no `Default`).
    fn default() -> Self {
        Self {
            bytes: [0; PlayerFlagId::COUNT],
        }
    }
}

impl PlayerFlags {
    /// The flag's byte as it is stored.
    ///
    /// # Panics
    ///
    /// If the flag is beyond the block.
    #[doc(alias = "baflag_isTrue")]
    pub fn get(&self, flag: PlayerFlagId) -> u8 {
        *self
            .bytes
            .get(usize::from(flag.0))
            .unwrap_or_else(|| Self::beyond(flag))
    }

    /// Whether the flag's byte is 0.
    ///
    /// # Panics
    ///
    /// If the flag is beyond the block.
    #[doc(alias = "baflag_isFalse")]
    pub fn is_clear(&self, flag: PlayerFlagId) -> bool {
        self.get(flag) == 0
    }

    /// Sets the flag (stores 1).
    ///
    /// # Panics
    ///
    /// If the flag is beyond the block.
    #[doc(alias = "baflag_set")]
    pub fn set(&mut self, flag: PlayerFlagId) {
        *self.byte_mut(flag) = 1;
    }

    /// Clears the flag (stores 0).
    ///
    /// # Panics
    ///
    /// If the flag is beyond the block.
    #[doc(alias = "baflag_clear")]
    pub fn clear(&mut self, flag: PlayerFlagId) {
        *self.byte_mut(flag) = 0;
    }

    /// Clears every flag but the first: the flags 1 to 0x41 (byte 0 is kept).
    #[doc(alias = "baflag_clearAll")]
    pub fn clear_all(&mut self) {
        self.bytes[1..].fill(0);
    }

    fn byte_mut(&mut self, flag: PlayerFlagId) -> &mut u8 {
        self.bytes
            .get_mut(usize::from(flag.0))
            .unwrap_or_else(|| Self::beyond(flag))
    }

    fn beyond(flag: PlayerFlagId) -> ! {
        panic!(
            "player flag {:#X} is beyond the {:#X} of the block",
            flag.0,
            PlayerFlagId::COUNT
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags() -> PlayerFlags {
        PlayerFlags {
            bytes: [0; PlayerFlagId::COUNT],
        }
    }

    #[test]
    fn set_and_clear_store_one_and_zero() {
        let mut flags = flags();
        flags.set(PlayerFlagId::NO_TALK);
        assert_eq!(flags.get(PlayerFlagId::NO_TALK), 1);
        assert!(!flags.is_clear(PlayerFlagId::NO_TALK));
        flags.clear(PlayerFlagId::NO_TALK);
        assert_eq!(flags.get(PlayerFlagId::NO_TALK), 0);
        assert!(flags.is_clear(PlayerFlagId::NO_TALK));
    }

    #[test]
    fn get_hands_the_byte_out_as_it_is() {
        let mut flags = flags();
        flags.bytes[3] = 0xAB;
        assert_eq!(flags.get(PlayerFlagId::DAMAGE_FLOOR_SAFE), 0xAB);
        assert!(!flags.is_clear(PlayerFlagId::DAMAGE_FLOOR_SAFE));
    }

    #[test]
    fn the_last_flag_is_in_the_block() {
        let mut flags = flags();
        flags.set(PlayerFlagId(0x41));
        assert_eq!(flags.get(PlayerFlagId(0x41)), 1);
    }

    #[test]
    fn clear_all_keeps_byte_zero() {
        let mut flags = flags();
        flags.bytes = [7; PlayerFlagId::COUNT];
        flags.clear_all();
        assert_eq!(flags.bytes[0], 7);
        assert!(flags.bytes[1..].iter().all(|&byte| byte == 0));
    }

    #[test]
    #[should_panic(expected = "player flag 0x42 is beyond the 0x42 of the block")]
    fn a_flag_beyond_the_block_panics() {
        flags().get(PlayerFlagId(0x42));
    }
}
