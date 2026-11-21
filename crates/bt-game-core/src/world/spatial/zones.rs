//! The zone bounds of a map: three lists of groups of cylinders, the
//! territories, the regions and the sound areas (`D_8012AE80`, `D_8012AF60`,
//! `core2/1EA5180.c`).
//!
//! Skeleton of wave 4b's step K0-D: the state `g1/spatial_zones.md` T5 and T6,
//! which [`Spatial::zones`](super::Spatial::zones) holds; the records of the
//! lists ([`ZoneList`](super::ZoneList), [`ZoneVolume`](super::ZoneVolume),
//! [`ZoneGroup`], [`ZoneCursor`](super::ZoneCursor)) are in
//! the module root. The functions (F2 to F35: the ranges, the territories, the
//! regions and the sound areas) are ported by the rest of that plan.

use crate::world::spatial::ZoneGroup;
use bt_core::collections::RunPool;

/// T5 \[fixed\]. R-4.11: the sets' table has 200 bytes; the original does not test the index.
pub const ZONE_SET_CAPACITY: usize = 200;

/// T6 \[fixed, 4b\]. The zone bounds of a map (`D_8012AE80`, `D_8012AF60`).
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneBounds {
    /// +0x00..+0x17: the three lists, by [`ZoneList`](super::ZoneList) (count and array each).
    pub lists: [Vec<ZoneGroup>; 3],
    /// +0x18 \[O1: the setter stores the low byte\]: per set, whether its regions count.
    pub set_enabled: [u8; ZONE_SET_CAPACITY],
    /// `D_8012AF60` (+0xE0): the volumes of all groups, 0x18 bytes each.
    pub volumes: Option<RunPool>,
}

impl Default for ZoneBounds {
    fn default() -> Self {
        ZoneBounds {
            lists: Default::default(),
            set_enabled: [0; ZONE_SET_CAPACITY],
            volumes: None,
        }
    }
}
