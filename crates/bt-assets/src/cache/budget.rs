//! The memory policy of the asset cache (`core2/1E837B0.c`, first part): how
//! much free memory counts as plenty, per map, and how long an entry may
//! stay unused before the garbage collection takes it.
//!
//! The other half of that translation unit, the multiplayer tournament, is
//! `bt_game::subsystems::minigame`.

/// The threshold when a map has no entry in the table (`0x3E800`, 256,000
/// bytes).
pub const DEFAULT_THRESHOLD: i32 = 0x3E800;

/// One row of the table of thresholds (`D_8011A480`, initialised data, so
/// ROM content): a map id and a size in kilobytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThresholdEntry {
    /// The map (the key the world overlay passes, `func_800A9EC0`).
    pub id: i16,
    /// The threshold in kilobytes.
    pub kilobytes: i16,
}

/// Rows of the table of thresholds (the words between `D_8011A480` and
/// `D_8011A498`).
pub const THRESHOLD_ROWS: usize = 6;

/// The free-memory threshold of the map that is loaded, and the table it
/// comes from.
#[doc(alias = "D_80127770")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryBudget {
    /// The threshold in bytes (`D_80127770`); zero until a map selects one.
    pub threshold: i32,
    /// The rows of the table (`D_8011A480`), read from the ROM by whoever owns
    /// the budget.
    pub table: [ThresholdEntry; THRESHOLD_ROWS],
}

impl MemoryBudget {
    /// A budget with the given table and a threshold of zero, as the bss
    /// starts.
    pub fn new(table: [ThresholdEntry; THRESHOLD_ROWS]) -> MemoryBudget {
        MemoryBudget {
            threshold: 0,
            table,
        }
    }

    /// Picks the threshold for map `id` (`func_800A9EC0`): the table's value
    /// in kilobytes, or [`DEFAULT_THRESHOLD`] when the map is not in it. The
    /// first matching row counts.
    #[doc(alias = "func_800A9EC0")]
    pub fn select_for_map(&mut self, id: i32) {
        self.threshold = DEFAULT_THRESHOLD;
        if let Some(row) = self.table.iter().find(|row| i32::from(row.id) == id) {
            self.threshold = i32::from(row.kilobytes) * 1024;
        }
    }

    /// How many frames old an entry has to be for the garbage collection of
    /// trim level `level` (`func_800A9F14`): 3 for level 2, 18 for the others.
    #[doc(alias = "func_800A9F14")]
    pub fn age_cutoff(level: i32) -> i32 {
        if level == 2 { 3 } else { 0x12 }
    }

    /// Whether the largest free block of the heap is bigger than the
    /// threshold (`func_800A9F30`). The original asks the heap
    /// (`func_8001BDAC`); the port has no such heap, and the caller passes
    /// `bt_core::memory::largest_free_block()`, whose answer is fixed.
    #[doc(alias = "func_800A9F30")]
    pub fn has_free_memory(&self, largest_free_block: i32) -> bool {
        self.threshold < largest_free_block
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> [ThresholdEntry; THRESHOLD_ROWS] {
        let mut rows = [ThresholdEntry::default(); THRESHOLD_ROWS];
        rows[0] = ThresholdEntry {
            id: 5,
            kilobytes: 350,
        };
        rows[3] = ThresholdEntry {
            id: -1,
            kilobytes: -2,
        };
        rows
    }

    #[test]
    fn a_map_in_the_table_takes_its_row_in_kilobytes() {
        let mut budget = MemoryBudget::new(table());
        budget.select_for_map(5);
        assert_eq!(budget.threshold, 350 * 1024);
        budget.select_for_map(-1);
        assert_eq!(budget.threshold, -2048);
    }

    #[test]
    fn a_map_that_is_not_in_the_table_gets_the_default() {
        let mut budget = MemoryBudget::new(table());
        budget.select_for_map(99);
        assert_eq!(budget.threshold, 256_000);
    }

    #[test]
    fn the_first_row_counts_and_zero_rows_match_map_zero() {
        let mut budget = MemoryBudget::new(table());
        budget.select_for_map(0);
        assert_eq!(budget.threshold, 0);
    }

    #[test]
    fn the_age_cutoff_is_three_for_level_two() {
        assert_eq!(MemoryBudget::age_cutoff(2), 3);
        assert_eq!(MemoryBudget::age_cutoff(1), 18);
        assert_eq!(MemoryBudget::age_cutoff(3), 18);
    }

    #[test]
    fn free_memory_is_a_signed_comparison() {
        let mut budget = MemoryBudget::new(table());
        budget.select_for_map(99);
        assert!(budget.has_free_memory(256_001));
        assert!(!budget.has_free_memory(256_000));
        budget.threshold = -1;
        assert!(budget.has_free_memory(0));
    }
}
