//! Warps, return points and entrances.
//!
//! The entrance lookup of `overlays/ge/markersDll.c` is ported here (wave 4a,
//! the rest of group 2's registry plan, Q-g2-31): [`entrance_marker_id`]. The
//! other TUs this module receives are listed under `bt_game::world::transit`
//! in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`; nothing else is ported
//! here yet.

use crate::session::SessionWorld;

/// The entrance markers of a special sequence are numbered from this offset
/// (entrance 1 is marker 0x80).
const SPECIAL_SEQUENCE_OFFSET: i32 = 0x7F;

/// The id of the marker of an entrance number
/// (`gemarkersDll_entrypoint_1`): while a special sequence runs the
/// entrances 1 to 8 are the markers 0x80 to 0x87; otherwise the entrances 1
/// to 0x28 are the markers of the same number; every other entrance, and
/// every entrance of the other kind, gives 0 (no marker). The result stays
/// the original's `int` (the one caller passes it on, O5).
#[doc(alias = "gemarkersDll_entrypoint_1")]
pub fn entrance_marker_id<W: SessionWorld>(world: &mut W, entrance: i32) -> i32 {
    if world.in_special_sequence() {
        if entrance > 0 && entrance < 9 {
            return entrance + SPECIAL_SEQUENCE_OFFSET;
        }
    } else if entrance > 0 && entrance < 0x29 {
        return entrance;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sequence(bool);

    impl SessionWorld for Sequence {
        fn in_special_sequence(&mut self) -> bool {
            self.0
        }
        fn special_sequence(&mut self) -> u8 {
            unreachable!("the entrance lookup asks no sequence number")
        }
        fn in_story_mode(&mut self) -> bool {
            unreachable!("the entrance lookup asks no game mode")
        }
        fn in_replay_mode(&mut self) -> bool {
            unreachable!("the entrance lookup asks no replay mode")
        }
        fn replay_entry_unlocked(&mut self, _: i32) -> bool {
            unreachable!("the entrance lookup asks no replay entry")
        }
        fn population_suppressed(&mut self) -> bool {
            unreachable!("the entrance lookup asks no population state")
        }
        fn in_multiplayer(&mut self) -> bool {
            unreachable!("the entrance lookup asks no multiplayer state")
        }
    }

    #[test]
    fn a_special_sequence_offsets_the_first_eight_entrances() {
        let mut world = Sequence(true);
        for (entrance, marker) in [
            (-1, 0),
            (0, 0),
            (1, 0x80),
            (8, 0x87),
            (9, 0),
            (0x28, 0),
            (0x29, 0),
            (i32::MIN, 0),
            (i32::MAX, 0),
        ] {
            assert_eq!(
                entrance_marker_id(&mut world, entrance),
                marker,
                "{entrance}"
            );
        }
    }

    #[test]
    fn outside_a_special_sequence_the_entrances_one_to_0x28_are_their_markers() {
        let mut world = Sequence(false);
        for (entrance, marker) in [
            (-1, 0),
            (0, 0),
            (1, 1),
            (8, 8),
            (9, 9),
            (0x28, 0x28),
            (0x29, 0),
            (i32::MIN, 0),
            (i32::MAX, 0),
        ] {
            assert_eq!(
                entrance_marker_id(&mut world, entrance),
                marker,
                "{entrance}"
            );
        }
    }
}
