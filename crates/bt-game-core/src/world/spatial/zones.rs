//! The zone bounds of a map: three lists of groups of cylinders, the
//! territories, the regions and the sound areas (`D_8012AE80`, `D_8012AF60`,
//! `core2/1EA5180.c`).
//!
//! Wave 4b's step K0-D declared the state ([`ZoneBounds`], T5 and T6) which
//! [`Spatial::zones`](super::Spatial::zones) holds, and the records of the
//! lists (`ZoneList`, `ZoneVolume`, [`ZoneGroup`], `ZoneCursor`) in the
//! module root. The plan's rest `g1/spatial_zones.md` is ported in parts; this
//! file holds the first part (`rest_spatial_zones_a`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800CB890` | [`ZoneBounds::first_volume`] (F2) |
//! | `func_800CB8F0`, `func_800CB910` | [`ZoneBounds::volume_span`] (F3) |
//! | `func_800CB948`, `func_800CB968`, `func_800CB8BC` | [`ZoneBounds::blocker_span`] (F4) |
//! | `func_800CB9AC` | [`ZoneBounds::end_map`] (F5) |
//! | `func_800CB988`, `func_800CB9B4`, `func_800CB9D8` | [`reset_zone_bounds`], [`init_zone_bounds`], [`free_zone_bounds`] (F6) |
//! | `func_800CB9FC`, `func_800CBA20`, `func_800CBA44` | [`sort_zone_volumes`], [`merge_zone_groups`], [`finish_zone_bounds`] (F7) |
//! | `func_800CBB70`, `func_800CBB80` | [`ZoneBounds::set_region_set_enabled`] (F15), [`ZoneBounds::set_region_group_enabled`] (F16) |
//! | `func_800CBBC0`, `func_800CBBE0` | [`ZoneBounds::region_set`] (F17), [`ZoneBounds::sound_area_set`] (F18) |
//!
//! and the views of [`ZoneGroup`]'s packed word (T3). `func_800CBA68`,
//! `func_800CBAC8` and `func_800CBB18` (F8 to F10: they add a volume to a list
//! through the leaf's entry points 3, 4 and 5) have no item here: their one
//! caller is the leaf, and the leaf's plan (`zone_bounds`, 4d) ports them as
//! `add_territory_volume`, `add_region_volume` and its sibling (Q-4b1-16).
//!
//! Original globals: `D_8012AE80` is [`ZoneBounds::lists`] (three counts and
//! arrays of groups; the count is the length of the vector) and
//! [`ZoneBounds::set_enabled`] (`D_8012AE98`, +0x18); `D_8012AF60` is
//! [`ZoneBounds::volumes`]. The lists' heap blocks are owned by the vectors
//! (D-20); `func_800CCFEC` (their defragmentation) is dropped.
//!
//! Equivalence decisions:
//!
//! * **A group's run is two ranges of pool places.** The original hands out
//!   the *addresses* of a group's first volume, of the end of its volumes
//!   (which is also where its blockers begin) and of the end of its run;
//!   four of the six functions are K&R wrappers that pass the group's
//!   address on. The port gives the places of the pool: [`ZoneBounds::volume_span`]
//!   and [`ZoneBounds::blocker_span`]. The original's address of a place is
//!   the pool's address plus 4 plus the place times the element size.
//! * **A group without a run (`start` 0) has an empty run.** The original
//!   then computes with address 0; a group of the game has no volumes, no
//!   blockers and a run of no elements together. A group without a run that
//!   names volumes or blockers has no pool place to give, and the port
//!   panics (see below); likewise a group with a run and no pool.
//! * **The sets' table has 200 bytes** (R-4.11); the original stores the
//!   low byte of any `int` at any index of it.
//! * **Indices into a list** (a group of the regions or the sound areas) are
//!   the original's `int`s and are not checked there; the port panics outside
//!   the list (Q-4b1-6).
//!
//! Glitch candidates (panics, DEVIATIONS §1): a group without a run that names
//! volumes or blockers ("zone bounds: a group without a run names volumes or
//! blockers: the original computes with address 0"), a group with a run
//! while the volume pool does not exist ("zone bounds: a group's run is read
//! without a volume pool: the original reads address 0"), an index beyond
//! the sets' table or beyond a list's groups.

use crate::world::spatial::{ZoneGroup, ZoneList, ZoneWorld};
use bt_core::collections::RunPool;
use std::ops::Range;

/// T5 \[fixed\]. R-4.11: the sets' table has 200 bytes; the original does not test the index.
pub const ZONE_SET_CAPACITY: usize = 200;

/// T6 \[fixed, 4b\]. The zone bounds of a map (`D_8012AE80`, `D_8012AF60`).
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneBounds {
    /// +0x00..+0x17: the three lists, by [`ZoneList`] (count and array each).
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

impl ZoneGroup {
    /// T3 \[fixed, R-bit\]. The number of volumes of the group's run: bits 31
    /// to 9 of the packed word.
    pub fn volume_count(&self) -> u32 {
        self.packed >> 9
    }

    /// T3 \[fixed, R-bit\]. The group's switch (bit 8 of the packed word).
    pub fn enabled(&self) -> bool {
        self.packed & GROUP_ENABLED != 0
    }

    /// T3 \[fixed, R-bit\]. Sets or clears the group's switch; the other bits
    /// of the packed word stay.
    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled {
            self.packed |= GROUP_ENABLED;
        } else {
            self.packed &= !GROUP_ENABLED;
        }
    }

    /// T3 \[fixed, R-bit\]. The number of blockers of the group's run: bits 7
    /// to 0 of the packed word.
    pub fn blocker_count(&self) -> u8 {
        self.packed as u8
    }
}

/// Bit 8 of a group's packed word: the group's switch.
const GROUP_ENABLED: u32 = 0x100;

impl ZoneBounds {
    /// The groups of one of the three lists.
    pub fn list(&self, list: ZoneList) -> &[ZoneGroup] {
        &self.lists[list as usize]
    }

    /// The place of a group of a list, from the original's `int` index. The
    /// original does not test the index against the list's count.
    ///
    /// # Panics
    ///
    /// Outside the list (Q-4b1-6; a glitch candidate: the original reads the
    /// memory beside the group array).
    fn group_place(&self, list: ZoneList, index: i32) -> usize {
        let count = self.list(list).len();
        match usize::try_from(index) {
            Ok(place) if place < count => place,
            _ => match list {
                ZoneList::Territories => {
                    panic!("zone bounds: the territory group index is beyond the list's groups")
                }
                ZoneList::Regions => {
                    panic!("zone bounds: the region group index is beyond the list's groups")
                }
                ZoneList::SoundAreas => {
                    panic!("zone bounds: the sound area group index is beyond the list's groups")
                }
            },
        }
    }

    /// F2 \[fixed\]. The place of a group's first volume in the pool; `None`
    /// for a group without a run (the original's address 0).
    ///
    /// # Panics
    ///
    /// For a group with a run while the pool does not exist (the original
    /// reads the pool's header through address 0; a glitch candidate: the set-up
    /// makes the pool before any group is added).
    #[doc(alias = "func_800CB890")]
    pub fn first_volume(&self, group: &ZoneGroup) -> Option<i32> {
        match &self.volumes {
            Some(pool) => pool.first_element(group.volumes),
            None => {
                assert!(
                    group.volumes.start == 0,
                    "zone bounds: a group's run is read without a volume pool: the original reads address 0"
                );
                None
            }
        }
    }

    /// F3 \[fixed; begin and end become one range\]. The pool places of a
    /// group's volumes: the first `volume_count` places of its run.
    ///
    /// Shared with the leaf (P4-04: Q-4dL7-58): `func_808006A8_gcboundDll`,
    /// `func_808006E0_gcboundDll` compute the same span.
    ///
    /// # Panics
    ///
    /// For a group without a run that names volumes (the original's span
    /// would lie behind address 0; a glitch candidate, no group of the game
    /// has volumes without a run).
    #[doc(alias = "func_800CB8F0")]
    #[doc(alias = "func_800CB910")]
    #[doc(alias = "func_808006A8_gcboundDll")]
    #[doc(alias = "func_808006E0_gcboundDll")]
    pub fn volume_span(&self, group: &ZoneGroup) -> Range<i32> {
        let count = group.volume_count() as i32;
        match self.first_volume(group) {
            Some(first) => first..first + count,
            None => {
                assert!(count == 0, "{WITHOUT_A_RUN}");
                0..0
            }
        }
    }

    /// F4 \[fixed\]. The pool places of a group's blockers: from the end of
    /// its volumes to the end of its run (the run's length is the handle's
    /// count). The range is reversed (and the loops over it empty) where the
    /// packed word names more volumes than the run holds.
    ///
    /// # Panics
    ///
    /// For a group without a run that names volumes or blockers, as
    /// [`ZoneBounds::volume_span`].
    #[doc(alias = "func_800CB948")]
    #[doc(alias = "func_800CB968")]
    #[doc(alias = "func_800CB8BC")]
    pub fn blocker_span(&self, group: &ZoneGroup) -> Range<i32> {
        let volumes = group.volume_count() as i32;
        let length = i32::from(group.volumes.count);
        match self.first_volume(group) {
            Some(first) => first + volumes..first + length,
            None => {
                assert!(volumes == 0 && length == 0, "{WITHOUT_A_RUN}");
                0..0
            }
        }
    }

    /// F5 \[fixed\]. Empty in the game: the zone bounds' part of a map's end.
    #[doc(alias = "func_800CB9AC")]
    pub fn end_map(&mut self) {}

    /// F15 \[fixed, 4b\]. Stores the low byte of `enabled` in the sets' table
    /// \[O1\].
    ///
    /// # Panics
    ///
    /// Beyond the table (R-4.11; the original writes behind it: a glitch
    /// candidate, the callers' sets are regions' sets of 0 to 199).
    #[doc(alias = "func_800CBB70")]
    pub fn set_region_set_enabled(&mut self, set: i32, enabled: i32) {
        let slot = usize::try_from(set)
            .ok()
            .and_then(|set| self.set_enabled.get_mut(set))
            .expect("zone bounds: the set index is beyond the sets' table");
        *slot = enabled as u8;
    }

    /// F16 \[fixed\]. Sets or clears a region group's switch (the original's
    /// argument is only tested against 0).
    ///
    /// # Panics
    ///
    /// For a group beyond the list.
    #[doc(alias = "func_800CBB80")]
    pub fn set_region_group_enabled(&mut self, group: i32, enabled: bool) {
        let place = self.group_place(ZoneList::Regions, group);
        self.lists[ZoneList::Regions as usize][place].set_enabled(enabled);
    }

    /// F17 \[fixed, 4b\]. The set of a region group.
    ///
    /// # Panics
    ///
    /// For a group beyond the list.
    #[doc(alias = "func_800CBBC0")]
    pub fn region_set(&self, group: i32) -> i32 {
        self.list(ZoneList::Regions)[self.group_place(ZoneList::Regions, group)].set
    }

    /// F18 \[fixed\]. The set of a sound-area group (its reverb kind).
    ///
    /// # Panics
    ///
    /// For a group beyond the list.
    #[doc(alias = "func_800CBBE0")]
    pub fn sound_area_set(&self, group: i32) -> i32 {
        self.list(ZoneList::SoundAreas)[self.group_place(ZoneList::SoundAreas, group)].set
    }
}

/// The message of the two spans for a group that names volumes or blockers
/// without a run.
const WITHOUT_A_RUN: &str = "zone bounds: a group without a run names volumes or blockers: the original computes with address 0";

/// F6 \[fixed\]. The leaf's first step with the zone bounds: clears the three
/// lists (`_gcboundDll_entrypoint_0` on `D_8012AE80`).
#[doc(alias = "func_800CB988")]
pub fn reset_zone_bounds<W: ZoneWorld>(world: &mut W) {
    world.clear_zone_lists();
}

/// F6 \[fixed\]. Sets the zone bounds up for a map: the leaf allocates the
/// lists and the volume pool (`_gcboundDll_entrypoint_1`).
#[doc(alias = "func_800CB9B4")]
pub fn init_zone_bounds<W: ZoneWorld>(world: &mut W) {
    world.allocate_zone_bounds();
}

/// F6 \[fixed\]. Frees the zone bounds of a map (`_gcboundDll_entrypoint_2`).
#[doc(alias = "func_800CB9D8")]
pub fn free_zone_bounds<W: ZoneWorld>(world: &mut W) {
    world.release_zone_bounds();
}

/// F7 \[fixed\]. The cube grid's leaf asks the leaf `zone_bounds` to sort
/// every group's volumes (`_gcboundDll_entrypoint_6`).
#[doc(alias = "func_800CB9FC")]
pub fn sort_zone_volumes<W: ZoneWorld>(world: &mut W) {
    world.sort_volumes_in_groups();
}

/// F7 \[fixed\]. Merges overlapping groups (`_gcboundDll_entrypoint_7`).
#[doc(alias = "func_800CBA20")]
pub fn merge_zone_groups<W: ZoneWorld>(world: &mut W) {
    world.merge_overlapping_groups();
}

/// F7 \[fixed\]. Closes the groups after the last volume was added
/// (`_gcboundDll_entrypoint_8`).
#[doc(alias = "func_800CBA44")]
pub fn finish_zone_bounds<W: ZoneWorld>(world: &mut W) {
    world.close_zone_groups();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::collections::RunHandle;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn group(volumes: u32, blockers: u8, start: i16, count: i16) -> ZoneGroup {
        ZoneGroup {
            packed: volumes << 9 | u32::from(blockers),
            volumes: RunHandle { start, count },
            ..ZoneGroup::default()
        }
    }

    fn zones() -> ZoneBounds {
        ZoneBounds {
            volumes: Some(RunPool::new(0x18, 10)),
            ..ZoneBounds::default()
        }
    }

    fn panic_message(run: impl FnOnce()) -> String {
        let error = catch_unwind(AssertUnwindSafe(run)).expect_err("a panic");
        error
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| error.downcast_ref::<&str>().map(|s| s.to_string()))
            .expect("a message")
    }

    #[test]
    fn the_views_of_the_packed_word_are_its_three_parts() {
        let mut group = ZoneGroup {
            packed: 0xABC << 9 | 0x100 | 0x7F,
            ..ZoneGroup::default()
        };
        assert_eq!(group.volume_count(), 0xABC);
        assert!(group.enabled());
        assert_eq!(group.blocker_count(), 0x7F);
        group.set_enabled(false);
        assert_eq!(group.packed, 0xABC << 9 | 0x7F);
        group.set_enabled(false);
        assert_eq!(group.packed, 0xABC << 9 | 0x7F);
        group.set_enabled(true);
        assert_eq!(group.packed, 0xABC << 9 | 0x100 | 0x7F);
        group.set_enabled(true);
        assert_eq!(group.packed, 0xABC << 9 | 0x100 | 0x7F);
        assert_eq!(group.volume_count(), 0xABC);
        let high = ZoneGroup {
            packed: u32::MAX,
            ..ZoneGroup::default()
        };
        assert_eq!(high.volume_count(), 0x7F_FFFF);
        assert_eq!(high.blocker_count(), 0xFF);
    }

    #[test]
    fn the_volumes_come_first_and_the_blockers_fill_the_rest_of_the_run() {
        let zones = zones();
        let group = group(3, 2, 4, 5);
        assert_eq!(zones.first_volume(&group), Some(4));
        assert_eq!(zones.volume_span(&group), 4..7);
        assert_eq!(zones.blocker_span(&group), 7..9);
        let only_volumes = self::group(2, 0, 1, 2);
        assert_eq!(zones.volume_span(&only_volumes), 1..3);
        assert_eq!(zones.blocker_span(&only_volumes), 3..3);
    }

    #[test]
    fn more_volumes_than_the_run_holds_reverse_the_blocker_span() {
        let zones = zones();
        let group = group(3, 0, 2, 1);
        let span = zones.blocker_span(&group);
        assert_eq!((span.start, span.end), (5, 3));
    }

    #[test]
    fn a_group_without_a_run_has_empty_spans() {
        let empty = group(0, 3, 0, 0);
        assert_eq!(zones().first_volume(&empty), None);
        assert_eq!(zones().volume_span(&empty), 0..0);
        assert_eq!(zones().blocker_span(&empty), 0..0);
        // without a pool as well: the pool is not read for an empty run
        let none = ZoneBounds::default();
        assert_eq!(none.first_volume(&empty), None);
        assert_eq!(none.volume_span(&empty), 0..0);
    }

    #[test]
    fn a_group_without_a_run_that_names_volumes_or_blockers_panics() {
        let message = "zone bounds: a group without a run names volumes or blockers: the original computes with address 0";
        let zones = zones();
        assert_eq!(
            panic_message(|| {
                zones.volume_span(&group(1, 0, 0, 0));
            }),
            message
        );
        assert_eq!(
            panic_message(|| {
                zones.blocker_span(&group(1, 0, 0, 0));
            }),
            message
        );
        assert_eq!(
            panic_message(|| {
                zones.blocker_span(&group(0, 0, 0, 2));
            }),
            message
        );
    }

    #[test]
    fn a_run_without_a_pool_panics() {
        let message = "zone bounds: a group's run is read without a volume pool: the original reads address 0";
        let none = ZoneBounds::default();
        assert_eq!(
            panic_message(|| {
                none.first_volume(&group(1, 0, 1, 1));
            }),
            message
        );
    }

    #[test]
    fn the_sets_table_stores_the_low_byte() {
        let mut zones = ZoneBounds::default();
        zones.set_region_set_enabled(0, 0x1FF);
        zones.set_region_set_enabled(199, 256);
        zones.set_region_set_enabled(7, -1);
        assert_eq!(zones.set_enabled[0], 0xFF);
        assert_eq!(zones.set_enabled[199], 0);
        assert_eq!(zones.set_enabled[7], 0xFF);
        assert_eq!(zones.set_enabled[1], 0);
        let message = "zone bounds: the set index is beyond the sets' table";
        assert_eq!(
            panic_message(|| zones.set_region_set_enabled(200, 1)),
            message
        );
        assert_eq!(
            panic_message(|| zones.set_region_set_enabled(-1, 1)),
            message
        );
    }

    #[test]
    fn a_region_group_switch_and_the_set_getters_read_their_own_list() {
        let mut zones = ZoneBounds::default();
        for (list, base) in [(1, 10), (2, 20)] {
            zones.lists[list] = (0..2)
                .map(|i| ZoneGroup {
                    packed: 7,
                    set: base + i,
                    ..ZoneGroup::default()
                })
                .collect();
        }
        zones.lists[0] = vec![ZoneGroup {
            set: 99,
            ..ZoneGroup::default()
        }];
        assert_eq!(zones.region_set(1), 11);
        assert_eq!(zones.sound_area_set(0), 20);
        zones.set_region_group_enabled(1, true);
        assert_eq!(zones.lists[1][0].packed, 7);
        assert_eq!(zones.lists[1][1].packed, 7 | 0x100);
        assert_eq!(zones.lists[2][1].packed, 7);
        zones.set_region_group_enabled(1, false);
        assert_eq!(zones.lists[1][1].packed, 7);
        assert_eq!(
            panic_message(|| {
                zones.region_set(2);
            }),
            "zone bounds: the region group index is beyond the list's groups"
        );
        assert_eq!(
            panic_message(|| zones.set_region_group_enabled(-1, true)),
            "zone bounds: the region group index is beyond the list's groups"
        );
        assert_eq!(
            panic_message(|| {
                zones.sound_area_set(2);
            }),
            "zone bounds: the sound area group index is beyond the list's groups"
        );
        assert_eq!(zones.list(ZoneList::Territories)[0].set, 99);
    }
}
