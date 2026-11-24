//! The ammunition of a deathmatch (`DeathmatchAmmo`, `overlays/ba/deathmatch.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/abilities.md` fills it in. Step K0-c ports
//! [`DeathmatchAmmo::egg_of_item`] (`badeathmatch_entrypoint_4`, level 0), which needs no block.

use crate::actors::player::EggKind;

/// U1 T5. +0x158 (0x30 bytes), behind `Option<Box<…>>`.
pub struct DeathmatchAmmo {
    pub max: [i16; 8],
    pub ammo: [i16; 8],
    pub current: EggKind,
    pub unlimited: bool,
    pub timed: bool,
    pub locks: DeathmatchLocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeathmatchLocks(pub u8);

impl DeathmatchAmmo {
    /// The egg kind an item gives in a deathmatch (`badeathmatch_entrypoint_4`): the items 0x40
    /// to 0x45 give the kinds 1 to 6, any other item no kind.
    #[doc(alias = "badeathmatch_entrypoint_4")]
    pub fn egg_of_item(item: i32) -> EggKind {
        match item.wrapping_sub(0x40) {
            // The match arm's range keeps the cast to a byte exact.
            offset @ 0..=5 => EggKind(offset as u8 + 1),
            _ => EggKind::NONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_items_give_the_kinds_one_to_six() {
        for (item, kind) in (0x40..=0x45).zip(1..=6) {
            assert_eq!(DeathmatchAmmo::egg_of_item(item), EggKind(kind));
        }
    }

    #[test]
    fn other_items_give_no_kind() {
        for item in [0x3F, 0x46, 0, -1, i32::MAX, i32::MIN] {
            assert_eq!(DeathmatchAmmo::egg_of_item(item), EggKind::NONE);
        }
    }
}
