//! `world::manager::map_table` (TU `gc/sectionDll.c`, overlay `gcsectionDll`):
//! the map table. One row per map (the map, its options, its level); the
//! rows are ROM content of the overlay (`D_80800210_gcsectionDll`, six bytes
//! each), read by the loader of `bt_game` and handed out by the world
//! ([`MapLoadServices::map_table`](super::map_load::MapLoadServices::map_table);
//! `WorldManager` has no field for them). The game asks for a map's record
//! (the row's index), whether a record has options, a map's level and
//! whether a map is known.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_808000F0_gcsectionDll` | [`MapTable::find`] |
//! | `gcsectionDll_entrypoint_2` | [`MapTable::record`] |
//! | `gcsectionDll_entrypoint_3` | [`MapTable::record_has`] |
//! | `gcsectionDll_entrypoint_4` | [`MapTable::level_of`] |
//! | `gcsectionDll_entrypoint_5` | [`MapTable::knows`] |
//!
//! The two hooks of the TU (`gcsectionDll_entrypoint_0` and `_1`) are in
//! [`map_load`](super::map_load).
//!
//! Equivalence decisions:
//!
//! * Row 0 is a header the search skips; the search runs from row 1 up to
//!   the first row whose map is 0 and takes the first row that matches (so a
//!   map that occurs twice finds its first row). The original's second
//!   argument of the search changes nothing (both paths return null) and is
//!   dropped.
//! * For an unknown map the original's record lookup returns a garbage
//!   index (the null pointer minus the table's address, divided by six):
//!   [`MapTable::record`] returns `None`. The two lookups that then use the
//!   garbage read beside the table (the options test) or near address 4
//!   (the level); they panic with their own message (G-L7-2, G-L7-3).
//! * The options are the row's halfword sign-extended, as the original
//!   widens it before it masks.

use super::{LevelId, MapId, MapOptions, MapRecordRef};

/// T4 \[fixed\]. A row of the map table (6 bytes). Byte +5 is not a field:
/// no code reads it and the table is not written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapRecord {
    /// +0x00 (a halfword).
    pub map: MapId,
    /// +0x02: the halfword sign-extended, as `record_has` tests it.
    pub options: MapOptions,
    /// +0x04.
    pub level: LevelId,
}

/// T5 \[fixed\]. The map table; row 0 is a header the lookup skips, so a
/// [`MapRecordRef`] is the row's index as in the original.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[doc(alias = "D_80800210_gcsectionDll")]
pub struct MapTable {
    /// The rows from the table's start (row 0 included).
    pub rows: Vec<MapRecord>,
}

impl MapTable {
    /// F1. The index of the first row of `map`, from row 1 on, up to the
    /// first row of map 0.
    #[doc(alias = "func_808000F0_gcsectionDll")]
    pub fn find(&self, map: MapId) -> Option<usize> {
        self.rows
            .iter()
            .enumerate()
            .skip(1)
            .take_while(|(_, row)| row.map != MapId::NONE)
            .find(|(_, row)| row.map == map)
            .map(|(index, _)| index)
    }

    /// F2. The record of `map`, or `None` for an unknown map (the original
    /// returns a garbage index there).
    #[doc(alias = "gcsectionDll_entrypoint_2")]
    pub fn record(&self, map: MapId) -> Option<MapRecordRef> {
        self.find(map).map(|index| {
            MapRecordRef(u16::try_from(index).expect("map table: a row index beyond 16 bits"))
        })
    }

    /// F3. Whether the record's options have any bit of `options`.
    ///
    /// # Panics
    ///
    /// "map table: no record" for `None` (G-L7-2: the original reads near
    /// address 0 with an unknown map's garbage index), and "map table: record
    /// {index} is beyond the table" for a record the table does not hold.
    #[doc(alias = "gcsectionDll_entrypoint_3")]
    pub fn record_has(&self, record: Option<MapRecordRef>, options: MapOptions) -> bool {
        let record = record.expect("map table: no record");
        let row = self
            .rows
            .get(usize::from(record.0))
            .unwrap_or_else(|| panic!("map table: record {} is beyond the table", record.0));
        row.options.0 & options.0 != 0
    }

    /// F4. The level of `map`.
    ///
    /// # Panics
    ///
    /// "map table: map {map} has no level" for an unknown map (G-L7-3: the
    /// original reads address 4).
    #[doc(alias = "gcsectionDll_entrypoint_4")]
    pub fn level_of(&self, map: MapId) -> LevelId {
        let index = self
            .find(map)
            .unwrap_or_else(|| panic!("map table: map {} has no level", map.0));
        self.rows[index].level
    }

    /// F5. Whether `map` has a row. No caller in the game.
    #[doc(alias = "gcsectionDll_entrypoint_5")]
    pub fn knows(&self, map: MapId) -> bool {
        self.find(map).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of the test's own (not the overlay's): row 0 is a header, the
    /// rows 1 to 4 are maps, row 5 ends the search, row 6 lies behind it.
    fn table() -> MapTable {
        let row = |map, options, level| MapRecord {
            map: MapId(map),
            options: MapOptions(options),
            level: LevelId(level),
        };
        MapTable {
            rows: vec![
                row(7, 0xFF, 9),
                row(10, 0x20, 1),
                row(11, 0x0, 2),
                row(10, 0x1, 3),
                row(12, 0xFFFF_8000, 4),
                row(0, 0x20, 5),
                row(13, 0x20, 6),
            ],
        }
    }

    #[test]
    fn the_search_skips_the_header_row() {
        assert_eq!(table().find(MapId(7)), None);
    }

    #[test]
    fn the_search_finds_the_first_row_of_a_map() {
        assert_eq!(table().find(MapId(10)), Some(1));
        assert_eq!(table().find(MapId(11)), Some(2));
        assert_eq!(table().find(MapId(12)), Some(4));
    }

    #[test]
    fn the_search_ends_at_the_first_row_of_map_zero() {
        assert_eq!(table().find(MapId(13)), None);
        assert_eq!(table().find(MapId::NONE), None);
    }

    #[test]
    fn the_record_is_the_rows_index() {
        assert_eq!(table().record(MapId(12)), Some(MapRecordRef(4)));
        assert_eq!(table().record(MapId(99)), None);
    }

    #[test]
    fn a_record_has_options_when_any_bit_is_shared() {
        let table = table();
        assert!(table.record_has(Some(MapRecordRef(1)), MapOptions(0x20)));
        assert!(table.record_has(Some(MapRecordRef(1)), MapOptions(0x30)));
        assert!(!table.record_has(Some(MapRecordRef(2)), MapOptions(0x20)));
        assert!(!table.record_has(Some(MapRecordRef(3)), MapOptions(0x20)));
        assert!(table.record_has(Some(MapRecordRef(4)), MapOptions(0x8000)));
    }

    #[test]
    #[should_panic(expected = "map table: no record")]
    fn the_options_of_no_record_panic() {
        table().record_has(None, MapOptions(1));
    }

    #[test]
    #[should_panic(expected = "map table: record 7 is beyond the table")]
    fn the_options_of_a_record_beyond_the_table_panic() {
        table().record_has(Some(MapRecordRef(7)), MapOptions(1));
    }

    #[test]
    fn the_level_is_the_first_rows() {
        assert_eq!(table().level_of(MapId(10)), LevelId(1));
        assert_eq!(table().level_of(MapId(12)), LevelId(4));
    }

    #[test]
    #[should_panic(expected = "map table: map 99 has no level")]
    fn the_level_of_an_unknown_map_panics() {
        table().level_of(MapId(99));
    }

    #[test]
    fn a_map_is_known_when_it_has_a_row() {
        let table = table();
        assert!(table.knows(MapId(11)));
        assert!(!table.knows(MapId(7)));
        assert!(!table.knows(MapId(13)));
    }
}
