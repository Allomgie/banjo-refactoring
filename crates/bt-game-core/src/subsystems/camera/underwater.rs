//! The camera's underwater state: the tint and the wobble of a camera below
//! the water (`core2/1EEE770.c`, the four functions the mapping gives the
//! camera).
//!
//! Skeleton of wave 4b's step K0-D: the record `g3/controller.md` T5, ROM
//! content that [`Cameras::underwater_tables`](super::Cameras::underwater_tables)
//! holds. The functions are ported by the rest of that plan.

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
