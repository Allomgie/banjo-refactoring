//! The floor records (`core2/1EDDC40.c`): what an actor knows of the floor
//! below it, for its tint and its shadow. Wave 4a, group 1
//! (`rotation_flags_floor.md`, T5 and T6). **Step K0-D declares the
//! records and the pool**; the functions (acquire, release, store, the
//! probes, the colours) are the unit's.

use bt_core::collections::FreeListPool;
use bt_core::math::vec3::ShortVec3;

/// The room the pool of floor records starts with (`freelist_new` of
/// `func_80104350`); the pool grows.
pub const FLOOR_RECORD_ROOM: i32 = 8;

/// A floor record (0x2C bytes in the original): the triangle an actor stood
/// over when it was last probed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorRecord {
    /// The floor's normal, each component times 127 (+0x00).
    pub packed_normal: [i8; 3],
    /// Whether the record holds a floor (+0x03; O1).
    pub valid: bool,
    /// The triangle's vertices in whole units (+0x04).
    pub vertices: [ShortVec3; 3],
    /// The floor's height below the actor, in whole units (+0x16).
    pub height: i16,
    /// The triangle's vertex colours, four bytes each (+0x18).
    pub colours: [[u8; 4]; 3],
    /// The floor's collision flags (+0x24).
    pub collision_flags: u32,
    /// Whether the actor has been tinted from this floor (+0x28; O1).
    pub tinted: bool,
}

/// The floor records (`D_80136E80`) and the spare record an actor without a
/// record of its own gets (`D_80136E88`). Actors hold
/// [`FloorRecordId`](super::components::FloorRecordId)s into the pool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FloorRecords {
    /// The pool of records; `None` before `init` and after `free` (the
    /// original's NULL pointer).
    pub pool: Option<FreeListPool<FloorRecord>>,
    /// The record of an actor without one.
    pub spare: FloorRecord,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_records_start_without_a_pool_and_the_spare_holds_no_floor() {
        let records = FloorRecords::default();
        assert!(records.pool.is_none());
        assert!(!records.spare.valid && !records.spare.tinted);
        assert_eq!(records.spare, FloorRecord::default());
        assert_eq!(FLOOR_RECORD_ROOM, 8);
    }
}
