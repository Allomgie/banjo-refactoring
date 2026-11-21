//! The camera's underwater state: the tint and the wobble of a camera below
//! the water (`core2/1EEE770.c`, the four functions the mapping gives the
//! camera).
//!
//! The record `g3/controller.md` T5, ROM content that
//! [`Cameras::underwater_tables`](super::Cameras::underwater_tables) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the lookup of a map's tint entry
//! ([`UnderwaterTables::tint_index`], `func_80114E80`) and the submerged flag
//! ([`underwater_submerged`], `func_801150F0`). `func_801150F8` (the free of
//! the state) is the drop of `Camera::underwater`'s `Option` and
//! `func_80115324` (its defragmentation) is dropped: the heap becomes Rust
//! ownership (D-20). The rest of that plan's functions are ported by the rest
//! of that plan.
//!
//! The state itself is `bt_render`'s [`UnderwaterView`].

use crate::world::manager::MapId;
use bt_render::effects::underwater::UnderwaterView;

// =================================================================== underwater (1EEE770)

/// T5 \[fixed\]. ROM content (`D_80124A50`, `D_80124A58`): the maps of the
/// tint table, and the maps without the effect; loaded by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnderwaterTables {
    /// The first byte of each tint entry, up to the terminating 0 entry.
    pub tint_maps: Vec<u8>,
    /// The maps that turn the effect off, up to the terminating 0.
    pub excluded_maps: Vec<i16>,
}

impl UnderwaterTables {
    /// F26 \[fixed\]. The index of the map's tint entry: the first entry whose
    /// map byte equals `map`, else the index of the terminating entry (a map
    /// byte of 0, or the end of the list).
    #[doc(alias = "func_80114E80")]
    pub fn tint_index(&self, map: MapId) -> i32 {
        let mut index = 0;
        for &entry in &self.tint_maps {
            if entry == 0 {
                break;
            }
            if map.0 == u16::from(entry) {
                return index;
            }
            index += 1;
        }
        index
    }
}

/// F29 \[fixed\]. The submerged flag (`UnderwaterView::submerged`), read by
/// `Camera::is_submerged`.
#[doc(alias = "func_801150F0")]
pub fn underwater_submerged(view: &UnderwaterView) -> bool {
    view.submerged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables(maps: &[u8]) -> UnderwaterTables {
        UnderwaterTables {
            tint_maps: maps.to_vec(),
            excluded_maps: Vec::new(),
        }
    }

    #[test]
    fn a_map_in_the_table_gets_its_index() {
        let table = tables(&[0x10, 0x20, 0x30, 0]);
        assert_eq!(table.tint_index(MapId(0x10)), 0);
        assert_eq!(table.tint_index(MapId(0x30)), 2);
    }

    #[test]
    fn a_map_not_in_the_table_gets_the_terminators_index() {
        let table = tables(&[0x10, 0x20, 0x30, 0]);
        assert_eq!(table.tint_index(MapId(0x40)), 3);
        assert_eq!(
            table.tint_index(MapId(0x110)),
            3,
            "only the low byte is stored"
        );
        assert_eq!(tables(&[0x10, 0x20]).tint_index(MapId(0x40)), 2);
    }

    #[test]
    fn the_search_stops_at_the_first_terminator() {
        let table = tables(&[0x10, 0, 0x30]);
        assert_eq!(table.tint_index(MapId(0x30)), 1);
        assert_eq!(table.tint_index(MapId(0)), 1);
    }

    #[test]
    fn the_flag_is_the_views_submerged_flag() {
        let mut view = UnderwaterView::default();
        assert!(!underwater_submerged(&view));
        view.submerged = true;
        assert!(underwater_submerged(&view));
    }
}
