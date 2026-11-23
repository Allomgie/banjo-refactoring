//! The zone bounds of a map: three lists of groups of cylinders, the
//! territories, the regions and the sound areas (`D_8012AE80`, `D_8012AF60`,
//! `core2/1EA5180.c`).
//!
//! Wave 4b's step K0-D declared the state ([`ZoneBounds`], T5 and T6) which
//! [`Spatial::zones`](super::Spatial::zones) holds, and the records of the
//! lists (`ZoneList`, `ZoneVolume`, [`ZoneGroup`], `ZoneCursor`) in the
//! module root. The plan's rest `g1/spatial_zones.md` is ported in parts; this
//! file holds the first part (`rest_spatial_zones_a`) and the second
//! (`rest_spatial_zones_b`, below the first's table). The first part:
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
//! and the views of [`ZoneGroup`]'s packed word (T3). The second part:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800CBC00` | [`ZoneBounds::sound_area_has_reverb`] (F19) |
//! | `func_800CBC3C`, `func_800CBD84` | [`ZoneBounds::territory_group_at`] (F20), [`ZoneBounds::open_territory_group_at`] (F21) |
//! | `func_800CBDD4` | [`ZoneBounds::region_group_at`] (F22) |
//! | `func_800CC078` | [`ZoneBounds::sound_area_group_at`] (F23) |
//! | `func_800CC338`, `func_800CC4D4` | [`ZoneBounds::territory_volume_at`] (F24), [`ZoneBounds::blocker_at`] (F25) |
//! | `func_800CC5E8`, `func_800CC5F4`, `func_800CC61C` | [`ZoneBounds::territory_group_count`], [`ZoneBounds::territory_volume_count`], [`ZoneBounds::territory_blocker_count`] (F26, F27) |
//! | `func_800CC63C`, `func_800CC684`, `func_800CC6CC` | [`ZoneBounds::territory_volume`], [`ZoneBounds::territory_blocker`] (F28), [`ZoneBounds::territory_volume_has_walls`] (F29) |
//! | `func_800CC6F4`, `func_800CCAB0` | [`ZoneBounds::sound_area_volume_at`] (F30), [`ZoneBounds::region_volume_at`] (F31) |
//! | `func_800CCDF4`, `func_800CCEF4` | [`ZoneBounds::in_region`] (F32), [`ZoneBounds::in_sound_area`] (F33) |
//! | `func_800CD08C`, `func_800CD1E0` | [`random_point_in_territory`] (F34), [`random_point_in_territory_above`] (F35) |
//!
//! with the views of [`ZoneVolume`] (T2: its flags, the byte image of the pool's
//! element) and the three tests of a volume (H2 to H4), the cursor's walk
//! (H5). `func_800CCFEC` (the defragmentation) is dropped (D-20: the lists are
//! owned vectors). `func_800CBA68`,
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
//! * **A volume is read by its place in the pool.** The original hands out
//!   the address of a volume (`func_800CC63C`, `func_800CC684`) and every
//!   query tests the volumes by pointer; the port copies the volume out of
//!   the pool's bytes ([`ZoneVolume::from_bytes`]; O14: a copy for the
//!   address, \[A\] no caller found writes through it). A `first_try` or a
//!   volume index is not tested against the group's run (it indexes the pool
//!   from the group's first place), only against the pool.
//! * **The three tests of a volume** (the territory's and blocker's, the
//!   region's, the sound area's) are three predicates of [`ZoneVolume`]; the
//!   radius test comes last in each, as in the original. Every radius test is
//!   `distance² < radius`, strictly.
//! * **The random point** is returned (O6) and not written through a
//!   pointer; the draws are made in the original's order (volume, angle,
//!   distance, height) through the world's random numbers.
//!
//! Glitch candidates (panics, DEVIATIONS §1): a group without a run that names
//! volumes or blockers ("zone bounds: a group without a run names volumes or
//! blockers: the original computes with address 0"), a group with a run
//! while the volume pool does not exist ("zone bounds: a group's run is read
//! without a volume pool: the original reads address 0"), an index beyond
//! the sets' table or beyond a list's groups, a volume read beyond the pool
//! ("zone bounds: a volume lies beyond the volume pool: the original reads the
//! memory beside the pool") or without a pool ("zone bounds: a volume is read
//! without a volume pool: the original reads address 0"), and a volume read
//! from a group without a run ("zone bounds: a volume of a group without a run
//! is read: the original reads beside address 0").

use crate::actors::framework::world::EngineWorld;
use crate::world::spatial::{SpatialState, ZoneCursor, ZoneGroup, ZoneList, ZoneVolume, ZoneWorld};
use bt_core::collections::RunPool;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, distance_squared_xz};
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

/// The bytes of a volume in the pool.
const VOLUME_BYTES: usize = 0x18;
/// Bit 20 of a volume's flags: the blocker.
const VOLUME_BLOCKER: u32 = 1 << 20;
/// Bit 16 of a volume's flags: the walls (territories) or the reverb (sound areas).
const VOLUME_WALLS: u32 = 1 << 16;
/// Bits 31..21 of a volume's flags: the prop's value.
const VOLUME_VALUE_SHIFT: u32 = 21;
/// Bits 19..17 of a volume's flags: the kind.
const VOLUME_KIND_SHIFT: u32 = 17;

/// The margin the random point keeps from a volume's rim and from its top and
/// bottom, in whole units.
const RANDOM_POINT_MARGIN: i32 = 5;
/// The largest angle the random point's direction is drawn from, in degrees.
const RANDOM_POINT_MAX_ANGLE: f32 = 359.0;

const NO_POOL_MESSAGE: &str =
    "zone bounds: a volume is read without a volume pool: the original reads address 0";
const BESIDE_POOL_MESSAGE: &str = "zone bounds: a volume lies beyond the volume pool: the original reads the memory beside the pool";
const NO_RUN_READ_MESSAGE: &str =
    "zone bounds: a volume of a group without a run is read: the original reads beside address 0";

impl ZoneVolume {
    /// T2 \[fixed, R-bit\]. The prop's value: bits 31 to 21 of the flags.
    pub fn value(&self) -> u16 {
        (self.flags >> VOLUME_VALUE_SHIFT) as u16
    }

    /// T2 \[fixed, R-bit\]. Bit 20 of the flags: the volume is a blocker.
    pub fn is_blocker(&self) -> bool {
        self.flags & VOLUME_BLOCKER != 0
    }

    /// T2 \[fixed, R-bit\]. Stores the low 11 bits of `value` in bits 31 to 21
    /// of the flags, as a bit-field store does; the other bits stay.
    pub fn set_value(&mut self, value: u16) {
        self.flags = self.flags & ((1 << VOLUME_VALUE_SHIFT) - 1)
            | (u32::from(value) & 0x7FF) << VOLUME_VALUE_SHIFT;
    }

    /// T2 \[fixed, R-bit\]. Sets or clears bit 20 of the flags.
    pub fn set_blocker(&mut self, blocker: bool) {
        if blocker {
            self.flags |= VOLUME_BLOCKER;
        } else {
            self.flags &= !VOLUME_BLOCKER;
        }
    }

    /// T2 \[fixed, R-bit\]. Stores the low 3 bits of `kind` in bits 19 to 17
    /// of the flags; the other bits stay.
    pub fn set_kind(&mut self, kind: u8) {
        self.flags =
            self.flags & !(7 << VOLUME_KIND_SHIFT) | (u32::from(kind) & 7) << VOLUME_KIND_SHIFT;
    }

    /// T2 \[fixed, R-bit\]. Sets or clears bit 16 of the flags.
    pub fn set_has_walls(&mut self, walls: bool) {
        if walls {
            self.flags |= VOLUME_WALLS;
        } else {
            self.flags &= !VOLUME_WALLS;
        }
    }

    /// T2 \[fixed, R-bit\]. A volume from its 0x18 bytes in the pool (the
    /// pool holds them big-endian): the one place with the volume's offsets,
    /// with [`ZoneVolume::to_bytes`].
    pub fn from_bytes(bytes: &[u8; VOLUME_BYTES]) -> ZoneVolume {
        let word = |at: usize| [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
        let half = |at: usize| i16::from_be_bytes([bytes[at], bytes[at + 1]]);
        ZoneVolume {
            centre: Vec3 {
                x: f32::from_be_bytes(word(0)),
                y: f32::from_be_bytes(word(4)),
                z: f32::from_be_bytes(word(8)),
            },
            whole_radius: half(0x0C),
            half_height: half(0x0E),
            radius: f32::from_be_bytes(word(0x10)),
            flags: u32::from_be_bytes(word(0x14)),
        }
    }

    /// T2 \[fixed, R-bit\]. The volume's 0x18 bytes as the pool holds them.
    pub fn to_bytes(&self) -> [u8; VOLUME_BYTES] {
        let mut bytes = [0; VOLUME_BYTES];
        bytes[0..4].copy_from_slice(&self.centre.x.to_be_bytes());
        bytes[4..8].copy_from_slice(&self.centre.y.to_be_bytes());
        bytes[8..12].copy_from_slice(&self.centre.z.to_be_bytes());
        bytes[0x0C..0x0E].copy_from_slice(&self.whole_radius.to_be_bytes());
        bytes[0x0E..0x10].copy_from_slice(&self.half_height.to_be_bytes());
        bytes[0x10..0x14].copy_from_slice(&self.radius.to_be_bytes());
        bytes[0x14..0x18].copy_from_slice(&self.flags.to_be_bytes());
        bytes
    }

    /// T2 \[fixed\]. The kind: bits 19 to 17 of the flags (a mask for the
    /// regions, a number for the sound areas, O3).
    pub fn kind(&self) -> u32 {
        (self.flags >> VOLUME_KIND_SHIFT) & 7
    }

    /// T2 \[fixed\]. Bit 16 of the flags: the territory's walls, the sound
    /// area's reverb.
    pub fn has_walls(&self) -> bool {
        self.flags & VOLUME_WALLS != 0
    }

    /// H1 \[preferred\]. Whether the point lies within the squared radius,
    /// horizontally (strictly).
    fn within_radius(&self, point: &Vec3) -> bool {
        distance_squared_xz(&self.centre, point) < self.radius
    }

    /// The centre's height less and plus the half height.
    fn height_ends(&self) -> (f32, f32) {
        let half = f32::from(self.half_height);
        (self.centre.y - half, self.centre.y + half)
    }

    /// H2 \[preferred\]. A territory's (and a blocker's) test: the point's
    /// height strictly between the two ends, and within the radius.
    fn holds_territory_point(&self, point: &Vec3) -> bool {
        let (low, high) = self.height_ends();
        low < point.y && point.y < high && self.within_radius(point)
    }

    /// H3 \[preferred\]. A region's test: the kind shares a bit with `kinds`;
    /// with bit 0 of `kinds` the centre's height lies within the asker's span
    /// (`bottom < y <= top`), else a kind with bit 1 has no height test and
    /// the others the point's height from the low end (included) to the high
    /// end (excluded); and within the radius.
    fn holds_region_point(&self, point: &Vec3, top: f32, bottom: f32, kinds: i32) -> bool {
        if self.kind() as i32 & kinds == 0 {
            return false;
        }
        let height_holds = if kinds & 1 != 0 {
            self.centre.y <= top && bottom < self.centre.y
        } else {
            let (low, high) = self.height_ends();
            self.kind() & 2 != 0 || (low <= point.y && point.y < high)
        };
        height_holds && self.within_radius(point)
    }

    /// H4 \[preferred\]. A sound area's test by kind: 0 the radius alone, 1
    /// both height ends (strict), 2 only above the low end, 3 only below the
    /// high end; the other kinds hold nothing.
    fn holds_sound_point(&self, point: &Vec3) -> bool {
        let (low, high) = self.height_ends();
        match self.kind() {
            0 => self.within_radius(point),
            1 => low < point.y && point.y < high && self.within_radius(point),
            2 => low < point.y && self.within_radius(point),
            3 => point.y < high && self.within_radius(point),
            _ => false,
        }
    }
}

impl ZoneGroup {
    /// Whether the point lies within the group's squared radius,
    /// horizontally (strictly).
    fn holds_point(&self, point: &Vec3) -> bool {
        distance_squared_xz(&self.centre, point) < self.radius
    }
}

impl ZoneBounds {
    /// The volume at a place of the pool (a copy of its 0x18 bytes).
    ///
    /// # Panics
    ///
    /// Without a pool, or for a place beyond the pool (the original reads the
    /// memory beside it; glitch candidates).
    pub fn volume(&self, place: i32) -> ZoneVolume {
        let pool = self.volumes.as_ref().expect(NO_POOL_MESSAGE);
        let bytes = usize::try_from(pool.element_offset(place))
            .ok()
            .and_then(|at| pool.elements.get(at..)?.get(..VOLUME_BYTES))
            .expect(BESIDE_POOL_MESSAGE);
        ZoneVolume::from_bytes(bytes.try_into().expect("a volume's bytes"))
    }

    /// The volume `index` places behind the first one of a group's run (the
    /// original's `first + index * 0x18`, unchecked against the run).
    ///
    /// # Panics
    ///
    /// For a group without a run (the original reads beside address 0), and as
    /// [`ZoneBounds::volume`].
    fn volume_in_run(&self, group: &ZoneGroup, index: i32) -> ZoneVolume {
        let first = self.first_volume(group).expect(NO_RUN_READ_MESSAGE);
        self.volume(first.wrapping_add(index))
    }

    /// The blocker `index` places behind the end of a group's volumes.
    ///
    /// # Panics
    ///
    /// As `ZoneBounds::volume_in_run`.
    fn blocker_in_run(&self, group: &ZoneGroup, index: i32) -> ZoneVolume {
        let volumes = group.volume_count() as i32;
        self.volume_in_run(group, volumes.wrapping_add(index))
    }

    /// The group of a territory list from the original's `int` index.
    fn territory(&self, group: i32) -> &ZoneGroup {
        &self.list(ZoneList::Territories)[self.group_place(ZoneList::Territories, group)]
    }

    /// Whether a region's set is switched on (`D_8012AE98[set]` is not 0).
    ///
    /// # Panics
    ///
    /// Beyond the sets' table (R-4.11; the original reads beside it: a glitch
    /// candidate).
    fn set_is_on(&self, set: i32) -> bool {
        let slot = usize::try_from(set)
            .ok()
            .and_then(|set| self.set_enabled.get(set))
            .expect("zone bounds: the set index is beyond the sets' table");
        *slot != 0
    }

    /// F19 \[fixed\]. Bit 16 of the flags of a sound-area group's first volume.
    ///
    /// # Panics
    ///
    /// For a group beyond the list, for a group without a run (a glitch
    /// candidate: the original reads beside address 0) and as
    /// [`ZoneBounds::volume`].
    #[doc(alias = "func_800CBC00")]
    pub fn sound_area_has_reverb(&self, group: i32) -> bool {
        let place = self.group_place(ZoneList::SoundAreas, group);
        let group = &self.list(ZoneList::SoundAreas)[place];
        self.volume_in_run(group, 0).has_walls()
    }

    /// F20 \[fixed, 4b\]. The first territory group with a volume that holds
    /// the point; -1 for none.
    #[doc(alias = "func_800CBC3C")]
    pub fn territory_group_at(&self, position: &Vec3) -> i32 {
        for (index, group) in self.list(ZoneList::Territories).iter().enumerate() {
            let holds = self
                .volume_span(group)
                .any(|place| self.volume(place).holds_territory_point(position));
            if holds {
                return index as i32;
            }
        }
        -1
    }

    /// F21 \[fixed\]. As [`ZoneBounds::territory_group_at`], but -1 when a
    /// blocker of that group holds the point. \[D\]: the original's K&R
    /// declaration passes the position on to the group search.
    #[doc(alias = "func_800CBD84")]
    pub fn open_territory_group_at(&self, position: &Vec3) -> i32 {
        let group = self.territory_group_at(position);
        if group != -1 && self.blocker_at(position, group) != -1 {
            return -1;
        }
        group
    }

    /// F22 \[fixed\]. The first switched-on region group whose circle holds
    /// the point, whose set is on and that has a volume of the kinds holding
    /// the point (`height` is the asker's height); -1 for none. A group whose
    /// set is off is passed over after its circle test.
    #[doc(alias = "func_800CBDD4")]
    pub fn region_group_at(&self, position: &Vec3, height: i32, kinds: i32) -> i32 {
        let (top, bottom) = asker_span(position, height);
        for (index, group) in self.list(ZoneList::Regions).iter().enumerate() {
            if !group.enabled() || !group.holds_point(position) {
                continue;
            }
            let volumes = self.volume_span(group);
            if !self.set_is_on(group.set) {
                continue;
            }
            let holds = volumes.into_iter().any(|place| {
                self.volume(place)
                    .holds_region_point(position, top, bottom, kinds)
            });
            if holds {
                return index as i32;
            }
        }
        -1
    }

    /// F23 \[fixed\]. The first sound-area group whose circle holds the point
    /// and that has a volume holding it; -1 for none.
    #[doc(alias = "func_800CC078")]
    pub fn sound_area_group_at(&self, position: &Vec3) -> i32 {
        for (index, group) in self.list(ZoneList::SoundAreas).iter().enumerate() {
            if !group.holds_point(position) {
                continue;
            }
            let holds = self
                .volume_span(group)
                .any(|place| self.volume(place).holds_sound_point(position));
            if holds {
                return index as i32;
            }
        }
        -1
    }

    /// F24 \[fixed, 4b\]. The volume of a territory group that holds the
    /// point: -1 when a blocker of the group holds it, else `first_try` if it
    /// holds (its range is not tested: it indexes the pool from the group's
    /// first volume), else the first that does; -1 for none.
    ///
    /// # Panics
    ///
    /// For a group beyond the list and as `ZoneBounds::volume_in_run`.
    #[doc(alias = "func_800CC338")]
    pub fn territory_volume_at(&self, position: &Vec3, group: i32, first_try: i32) -> i32 {
        let record = self.territory(group);
        if self.blocker_at(position, group) != -1 {
            return -1;
        }
        let volumes = self.volume_span(record);
        if self
            .volume_in_run(record, first_try)
            .holds_territory_point(position)
        {
            return first_try;
        }
        volumes
            .clone()
            .find(|&place| self.volume(place).holds_territory_point(position))
            .map_or(-1, |place| place - volumes.start)
    }

    /// F25 \[fixed\]. The index (among the group's blockers) of the first
    /// blocker that holds the point; -1, also for a group whose packed word
    /// names no blockers (the run is not looked at then).
    ///
    /// # Panics
    ///
    /// For a group beyond the list, and as [`ZoneBounds::blocker_span`].
    #[doc(alias = "func_800CC4D4")]
    pub fn blocker_at(&self, position: &Vec3, group: i32) -> i32 {
        let record = self.territory(group);
        if record.blocker_count() == 0 {
            return -1;
        }
        let blockers = self.blocker_span(record);
        blockers
            .clone()
            .find(|&place| self.volume(place).holds_territory_point(position))
            .map_or(-1, |place| place - blockers.start)
    }

    /// F26 \[fixed, 4b\]. The number of territory groups.
    #[doc(alias = "func_800CC5E8")]
    pub fn territory_group_count(&self) -> i32 {
        self.list(ZoneList::Territories).len() as i32
    }

    /// F27 \[fixed, 4b\]. The number of volumes in a territory group's packed
    /// word.
    ///
    /// # Panics
    ///
    /// For a group beyond the list.
    #[doc(alias = "func_800CC5F4")]
    pub fn territory_volume_count(&self, group: i32) -> u32 {
        self.territory(group).volume_count()
    }

    /// F27 \[fixed, 4b\]. The number of blockers in a territory group's packed
    /// word.
    ///
    /// # Panics
    ///
    /// For a group beyond the list.
    #[doc(alias = "func_800CC61C")]
    pub fn territory_blocker_count(&self, group: i32) -> u8 {
        self.territory(group).blocker_count()
    }

    /// F28 \[fixed, 4b; O14\]. A volume of a territory group, by index: a copy
    /// for the address the original hands out (\[A\]: no caller found writes
    /// through it).
    ///
    /// # Panics
    ///
    /// For a group beyond the list and as `ZoneBounds::volume_in_run`.
    #[doc(alias = "func_800CC63C")]
    pub fn territory_volume(&self, group: i32, volume: i32) -> ZoneVolume {
        self.volume_in_run(self.territory(group), volume)
    }

    /// F28 \[fixed, 4b; O14\]. A blocker of a territory group, by index: a
    /// copy, as [`ZoneBounds::territory_volume`].
    ///
    /// # Panics
    ///
    /// As [`ZoneBounds::territory_volume`].
    #[doc(alias = "func_800CC684")]
    pub fn territory_blocker(&self, group: i32, blocker: i32) -> ZoneVolume {
        self.blocker_in_run(self.territory(group), blocker)
    }

    /// F29 \[fixed, 4b\]. Bit 16 of a territory volume's flags. \[D\]: declared
    /// without parameters in the original, which passes the group and the
    /// volume through to `func_800CC63C`.
    ///
    /// # Panics
    ///
    /// As [`ZoneBounds::territory_volume`].
    #[doc(alias = "func_800CC6CC")]
    pub fn territory_volume_has_walls(&self, group: i32, volume: i32) -> bool {
        self.territory_volume(group, volume).has_walls()
    }

    /// F30 \[fixed\]. The volume of a sound-area group that holds the point:
    /// `first_try` if it does (its range is not tested), else the first that
    /// does; -1 for none.
    ///
    /// # Panics
    ///
    /// For a group beyond the list and as `ZoneBounds::volume_in_run`.
    #[doc(alias = "func_800CC6F4")]
    pub fn sound_area_volume_at(&self, position: &Vec3, group: i32, first_try: i32) -> i32 {
        let place = self.group_place(ZoneList::SoundAreas, group);
        let record = &self.list(ZoneList::SoundAreas)[place];
        let volumes = self.volume_span(record);
        if self
            .volume_in_run(record, first_try)
            .holds_sound_point(position)
        {
            return first_try;
        }
        volumes
            .clone()
            .find(|&place| self.volume(place).holds_sound_point(position))
            .map_or(-1, |place| place - volumes.start)
    }

    /// F31 \[fixed\]. The volume of a region group that holds the point: -1
    /// for a group switched off or of a set that is off, else `first_try` if
    /// it holds (its range is not tested), else the first that does; -1 for
    /// none. `height` and `kinds` are the asker's, as for
    /// [`ZoneBounds::region_group_at`].
    ///
    /// # Panics
    ///
    /// For a group beyond the list, beyond the sets' table, and as
    /// `ZoneBounds::volume_in_run`.
    #[doc(alias = "func_800CCAB0")]
    pub fn region_volume_at(
        &self,
        position: &Vec3,
        group: i32,
        first_try: i32,
        height: i32,
        kinds: i32,
    ) -> i32 {
        let place = self.group_place(ZoneList::Regions, group);
        let record = &self.list(ZoneList::Regions)[place];
        if !record.enabled() || !self.set_is_on(record.set) {
            return -1;
        }
        let volumes = self.volume_span(record);
        let (top, bottom) = asker_span(position, height);
        if self
            .volume_in_run(record, first_try)
            .holds_region_point(position, top, bottom, kinds)
        {
            return first_try;
        }
        volumes
            .clone()
            .find(|&place| {
                self.volume(place)
                    .holds_region_point(position, top, bottom, kinds)
            })
            .map_or(-1, |place| place - volumes.start)
    }

    /// F32 \[fixed, 4b\]. Whether a region holds the point; the cursor (the
    /// group and volume the caller was last found in) is written on every
    /// path.
    #[doc(alias = "func_800CCDF4")]
    pub fn in_region(
        &self,
        position: &Vec3,
        cursor: &mut ZoneCursor,
        height: i32,
        kinds: i32,
    ) -> bool {
        Self::follow_cursor(
            cursor,
            || self.region_group_at(position, height, kinds),
            |group, volume| self.region_volume_at(position, group, volume, height, kinds),
        )
    }

    /// F33 \[fixed\]. Whether a sound area holds the point, as
    /// [`ZoneBounds::in_region`]. The original's fourth parameter is not used
    /// and not ported.
    #[doc(alias = "func_800CCEF4")]
    pub fn in_sound_area(&self, position: &Vec3, cursor: &mut ZoneCursor) -> bool {
        Self::follow_cursor(
            cursor,
            || self.sound_area_group_at(position),
            |group, volume| self.sound_area_volume_at(position, group, volume),
        )
    }

    /// H5 \[preferred; shared by F32 and F33\]. The cursor's walk: find a
    /// group if none is known (none found: clear the volume, answer no); try
    /// the known volume (0 for none) of the group; on a miss search the
    /// groups again (none found: clear the volume, answer no) and try from
    /// volume 0; clear the group when that misses too (the volume keeps the
    /// miss's -1). The cursor is stored after each step, as the original
    /// stores it.
    fn follow_cursor(
        cursor: &mut ZoneCursor,
        find_group: impl Fn() -> i32,
        find_volume: impl Fn(i32, i32) -> i32,
    ) -> bool {
        if cursor.group == -1 {
            cursor.group = find_group();
            if cursor.group == -1 {
                cursor.volume = -1;
                return false;
            }
        }
        let start = if cursor.volume == -1 {
            0
        } else {
            cursor.volume
        };
        cursor.volume = find_volume(cursor.group, start);
        if cursor.volume >= 0 {
            return true;
        }
        cursor.group = find_group();
        if cursor.group == -1 {
            cursor.volume = -1;
            return false;
        }
        cursor.volume = find_volume(cursor.group, 0);
        if cursor.volume >= 0 {
            return true;
        }
        cursor.group = -1;
        false
    }
}

/// The asker's span around a point, computed once per query: the point's
/// height plus and minus half the asker's height (`top`, `bottom`).
fn asker_span(position: &Vec3, height: i32) -> (f32, f32) {
    let half = height as f32 * 0.5;
    (position.y + half, position.y - half)
}

/// F34 \[fixed; O6: returned\]. A random point of a territory group that no
/// blocker holds: per try four draws, in this order (the volume, the angle,
/// the distance from the volume's axis, the height), repeated while a blocker
/// holds the point. The distance's bound is the volume's whole radius, the
/// height's the volume's half height, each less a margin of 5 units.
///
/// # Panics
///
/// For a group beyond the list, for a group without a run and as
/// [`ZoneBounds::volume`]: the draw may name a place the pool does not hold
/// (glitch candidates; the original reads beside the pool).
#[doc(alias = "func_800CD08C")]
pub fn random_point_in_territory<W: SpatialState + EngineWorld>(world: &mut W, group: i32) -> Vec3 {
    let record = *world.spatial().zones.territory(group);
    let volume_count = record.volume_count() as i32;
    loop {
        let index = world.rng_mut().next_int_in(0, volume_count);
        let volume = world.spatial().zones.volume_in_run(&record, index);
        let mut point = volume.centre;
        let angle = world.rng_mut().next_float_in(0.0, RANDOM_POINT_MAX_ANGLE);
        let reach = (i32::from(volume.whole_radius) - RANDOM_POINT_MARGIN) as f32;
        let distance = world.rng_mut().next_float_in(0.0, reach);
        add_assign_xz_direction(&mut point, angle, distance);
        let half = i32::from(volume.half_height);
        let low = (RANDOM_POINT_MARGIN - half) as f32;
        let high = (half - RANDOM_POINT_MARGIN) as f32;
        point.y += world.rng_mut().next_float_in(low, high);
        if world.spatial().zones.blocker_at(&point, group) == -1 {
            return point;
        }
    }
}

/// F35 \[fixed; O6: returned\]. As [`random_point_in_territory`], with the
/// point's height raised to at least `min_y`. \[D\]: the original's K&R
/// declaration passes the point's pointer on.
#[doc(alias = "func_800CD1E0")]
pub fn random_point_in_territory_above<W: SpatialState + EngineWorld>(
    world: &mut W,
    group: i32,
    min_y: f32,
) -> Vec3 {
    let mut point = random_point_in_territory(world, group);
    if point.y < min_y {
        point.y = min_y;
    }
    point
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

    fn volume(centre: [f32; 3], half_height: i16, radius: f32, flags: u32) -> ZoneVolume {
        ZoneVolume {
            centre: Vec3 {
                x: centre[0],
                y: centre[1],
                z: centre[2],
            },
            whole_radius: 10,
            half_height,
            radius,
            flags,
        }
    }

    /// Zone bounds whose pool holds `volumes` from place 1 on, and one list of
    /// the given groups (each: volumes, blockers, packed switch, set).
    fn lists_with(
        list: ZoneList,
        volumes: &[ZoneVolume],
        groups: &[(u32, u8, bool, i32)],
    ) -> ZoneBounds {
        let mut pool = RunPool::new(0x18, volumes.len() as i32);
        for (i, volume) in volumes.iter().enumerate() {
            let at = (i + 1) * 0x18;
            pool.elements[at..at + 0x18].copy_from_slice(&volume.to_bytes());
        }
        let mut zones = ZoneBounds {
            volumes: Some(pool),
            ..ZoneBounds::default()
        };
        let mut next = 1;
        for &(volume_count, blockers, enabled, set) in groups {
            let length = volume_count as i16 + i16::from(blockers);
            let mut record = group(volume_count, blockers, next, length);
            record.set_enabled(enabled);
            record.set = set;
            record.radius = 10_000.0;
            zones.lists[list as usize].push(record);
            next += length;
        }
        zones
    }

    fn at(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    #[test]
    fn a_volume_round_trips_through_its_bytes_and_its_flag_views() {
        let volume = ZoneVolume {
            centre: at(1.5, -2.5, 3.5),
            whole_radius: -7,
            half_height: 9,
            radius: 49.0,
            flags: 0xABCD_1234,
        };
        assert_eq!(ZoneVolume::from_bytes(&volume.to_bytes()), volume);
        assert_eq!(volume.to_bytes()[0x14..], [0xAB, 0xCD, 0x12, 0x34]);
        assert_eq!(volume.to_bytes()[0x0C..0x10], [0xFF, 0xF9, 0x00, 0x09]);
        assert_eq!(volume.value(), 0x55E);
        let mut flags = ZoneVolume::default();
        flags.set_value(0x7FF);
        assert_eq!((flags.flags, flags.value()), (0xFFE0_0000, 0x7FF));
        flags.set_value(0x801);
        assert_eq!((flags.flags, flags.value()), (0x0020_0000, 1));
        flags.set_value(0);
        flags.set_blocker(true);
        flags.set_kind(0xFF);
        flags.set_has_walls(true);
        assert_eq!(flags.flags, 0x001F_0000);
        assert!(flags.is_blocker() && flags.has_walls());
        assert_eq!(flags.kind(), 7);
        flags.set_blocker(false);
        flags.set_kind(2);
        flags.set_has_walls(false);
        assert_eq!(flags.flags, 0x0004_0000);
        assert!(!flags.is_blocker() && !flags.has_walls());
        assert_eq!(flags.kind(), 2);
    }

    #[test]
    fn a_territory_volume_holds_strictly_inside_its_height_and_radius() {
        let zones = lists_with(
            ZoneList::Territories,
            &[volume([0.0, 0.0, 0.0], 5, 25.0, 0)],
            &[(1, 0, false, 0)],
        );
        assert_eq!(zones.territory_group_at(&at(3.0, 4.9, 0.0)), 0);
        assert_eq!(zones.territory_group_at(&at(0.0, 5.0, 0.0)), -1);
        assert_eq!(zones.territory_group_at(&at(0.0, -5.0, 0.0)), -1);
        assert_eq!(zones.territory_group_at(&at(5.0, 0.0, 0.0)), -1);
        assert_eq!(zones.territory_group_at(&at(0.0, 0.0, 4.999_999)), 0);
        let empty = ZoneBounds::default();
        assert_eq!(empty.territory_group_at(&at(0.0, 0.0, 0.0)), -1);
        assert_eq!(empty.territory_group_count(), 0);
    }

    #[test]
    fn the_first_territory_group_that_holds_the_point_wins() {
        let zones = lists_with(
            ZoneList::Territories,
            &[
                volume([100.0, 0.0, 0.0], 5, 25.0, 0),
                volume([0.0, 0.0, 0.0], 5, 25.0, 0),
                volume([0.0, 0.0, 0.0], 5, 25.0, 0),
            ],
            &[(1, 0, false, 0), (1, 0, false, 0), (1, 0, false, 0)],
        );
        assert_eq!(zones.territory_group_count(), 3);
        assert_eq!(zones.territory_group_at(&at(0.0, 0.0, 0.0)), 1);
    }

    #[test]
    fn a_blocker_closes_a_territory_group_and_the_counts_and_getters_read_the_group() {
        let mut blocker = volume([0.0, 0.0, 0.0], 5, 4.0, 0);
        blocker.set_blocker(true);
        let mut walled = volume([50.0, 0.0, 0.0], 5, 25.0, 0);
        walled.set_has_walls(true);
        let zones = lists_with(
            ZoneList::Territories,
            &[
                volume([0.0, 0.0, 0.0], 5, 100.0, 0),
                walled,
                blocker,
                volume([0.0, 0.0, 0.0], 5, 100.0, 0),
            ],
            &[(2, 1, true, 0), (1, 0, false, 0)],
        );
        let inside_blocker = at(1.0, 0.0, 0.0);
        let outside_blocker = at(5.0, 0.0, 0.0);
        assert_eq!(zones.blocker_at(&inside_blocker, 0), 0);
        assert_eq!(zones.blocker_at(&outside_blocker, 0), -1);
        assert_eq!(zones.blocker_at(&inside_blocker, 1), -1);
        assert_eq!(zones.open_territory_group_at(&inside_blocker), -1);
        assert_eq!(zones.open_territory_group_at(&outside_blocker), 0);
        assert_eq!(zones.territory_group_at(&inside_blocker), 0);
        assert_eq!(zones.territory_volume_at(&inside_blocker, 0, 0), -1);
        assert_eq!(zones.territory_volume_at(&outside_blocker, 0, 0), 0);
        assert_eq!(zones.territory_volume_at(&outside_blocker, 0, 1), 0);
        assert_eq!(zones.territory_volume_at(&at(50.0, 0.0, 0.0), 0, 1), 1);
        assert_eq!(zones.territory_volume_at(&at(50.0, 0.0, 0.0), 0, 0), 1);
        assert_eq!(zones.territory_volume_at(&at(500.0, 0.0, 0.0), 0, 1), -1);
        assert_eq!(zones.territory_volume_count(0), 2);
        assert_eq!(zones.territory_blocker_count(0), 1);
        assert_eq!(zones.territory_volume_count(1), 1);
        assert_eq!(zones.territory_blocker_count(1), 0);
        assert!(zones.territory_volume_has_walls(0, 1));
        assert!(!zones.territory_volume_has_walls(0, 0));
        assert_eq!(zones.territory_volume(0, 1).centre, at(50.0, 0.0, 0.0));
        assert!(zones.territory_blocker(0, 0).is_blocker());
        assert_eq!(zones.territory_blocker(0, 0).radius, 4.0);
    }

    #[test]
    fn a_region_asks_its_switch_its_circle_its_set_and_the_kinds() {
        let kind1 = 1 << 17;
        let kind2 = 2 << 17;
        let mut zones = lists_with(
            ZoneList::Regions,
            &[
                volume([0.0, 10.0, 0.0], 5, 100.0, kind1),
                volume([0.0, 10.0, 0.0], 5, 100.0, kind2),
                volume([0.0, 10.0, 0.0], 5, 100.0, kind1),
            ],
            &[(1, 0, true, 0), (1, 0, true, 1), (1, 0, false, 0)],
        );
        zones.set_enabled[0] = 1;
        zones.set_enabled[1] = 1;
        let inside = at(1.0, 10.0, 0.0);
        let above = at(1.0, 30.0, 0.0);
        // a kind without bit 1 asks no height; the mask must share a bit
        assert_eq!(zones.region_group_at(&inside, 0, 2), 1);
        assert_eq!(zones.region_group_at(&inside, 0, 4), -1);
        assert_eq!(zones.region_group_at(&inside, 0, 6), 1);
        // a set that is off passes the group over
        zones.set_enabled[1] = 0;
        assert_eq!(zones.region_group_at(&inside, 0, 6), -1);
        zones.set_enabled[1] = 7;
        assert_eq!(zones.region_group_at(&above, 0, 2), 1);
        assert_eq!(zones.region_group_at(&above, 0, 4), -1);
        // a mask with bit 0: the centre's height within the asker's span
        assert_eq!(zones.region_group_at(&above, 60, 3), 0);
        assert_eq!(zones.region_group_at(&above, 40, 1), -1);
        assert_eq!(zones.region_group_at(&at(1.0, 10.0, 0.0), 0, 1), -1);
        assert_eq!(zones.region_group_at(&at(1.0, 10.0, 0.0), 2, 1), 0);
        // the high end of the span includes the centre, the low end does not
        assert_eq!(zones.region_group_at(&at(1.0, 5.0, 0.0), 10, 1), 0);
        assert_eq!(zones.region_group_at(&at(1.0, 15.0, 0.0), 10, 1), -1);
        // volumes: the switch and the set decide before any volume
        assert_eq!(zones.region_volume_at(&inside, 2, 0, 0, 1), -1);
        zones.set_enabled[0] = 0;
        assert_eq!(zones.region_volume_at(&inside, 0, 0, 0, 1), -1);
        zones.set_enabled[0] = 1;
        assert_eq!(zones.region_volume_at(&inside, 0, 0, 2, 1), 0);
        assert_eq!(zones.region_volume_at(&inside, 0, 1, 2, 1), 0);
        assert_eq!(zones.region_volume_at(&inside, 0, 0, 0, 1), -1);
        assert_eq!(zones.region_set(1), 1);
    }

    #[test]
    fn a_sound_area_tests_its_height_by_kind() {
        let kinds: Vec<ZoneVolume> = (0..8)
            .map(|kind| volume([0.0, 10.0, 0.0], 5, 25.0, kind << 17))
            .collect();
        let groups: Vec<(u32, u8, bool, i32)> = (0..8).map(|_| (1, 0, false, 0)).collect();
        let zones = lists_with(ZoneList::SoundAreas, &kinds, &groups);
        let near = |y: f32| at(1.0, y, 0.0);
        for kind in 0..8 {
            let group = kind;
            let holds = |y: f32| zones.sound_area_volume_at(&near(y), group, 0) == 0;
            let expected = match kind {
                0 => [true, true, true, true, true],
                1 => [false, false, true, false, false],
                2 => [false, false, true, true, true],
                3 => [true, true, true, false, false],
                _ => [false; 5],
            };
            let probes = [0.0, 5.0, 10.0, 15.0, 20.0];
            for (probe, want) in probes.into_iter().zip(expected) {
                assert_eq!(holds(probe), want, "kind {kind} at height {probe}");
            }
        }
        // the first group that holds the point; the circle of a group first
        assert_eq!(zones.sound_area_group_at(&near(10.0)), 0);
        assert_eq!(zones.sound_area_group_at(&near(200.0)), 0);
        assert_eq!(zones.sound_area_group_at(&at(100.0, 10.0, 0.0)), -1);
        assert!(!zones.sound_area_has_reverb(0));
    }

    #[test]
    fn the_cursor_walk_follows_the_original_order() {
        let zones = lists_with(
            ZoneList::SoundAreas,
            &[
                volume([0.0, 0.0, 0.0], 5, 25.0, 0),
                volume([20.0, 0.0, 0.0], 5, 25.0, 0),
                volume([40.0, 0.0, 0.0], 5, 25.0, 0),
            ],
            &[(2, 0, false, 0), (1, 0, false, 0)],
        );
        let cases = [
            // (cursor in, point x, holds, cursor out)
            ((-1, -1), 0.0, true, (0, 0)),
            ((-1, -1), 100.0, false, (-1, -1)),
            ((0, -1), 20.0, true, (0, 1)),
            ((0, 1), 20.0, true, (0, 1)),
            ((0, 1), 0.0, true, (0, 0)),
            ((0, 0), 40.0, true, (1, 0)),
            ((0, 0), 100.0, false, (-1, -1)),
            ((1, 0), 100.0, false, (-1, -1)),
            ((0, 1), 100.0, false, (-1, -1)),
        ];
        for ((group, volume), x, holds, (out_group, out_volume)) in cases {
            let mut cursor = ZoneCursor { group, volume };
            assert_eq!(zones.in_sound_area(&at(x, 0.0, 0.0), &mut cursor), holds);
            assert_eq!(
                (cursor.group, cursor.volume),
                (out_group, out_volume),
                "{group} {volume} at {x}"
            );
        }
    }

    #[test]
    fn the_cursor_walk_stores_each_step_as_the_original_does() {
        use std::cell::RefCell;
        // The answers a consistent world never gives (a negative volume other
        // than -1) pin each store and test of the walk.
        let walk = |cursor: ZoneCursor, groups: &[i32], volumes: &[i32]| {
            let asked = RefCell::new(Vec::new());
            let (mut next_group, mut next_volume) = (groups.iter(), volumes.iter());
            let find_group = std::cell::RefCell::new(&mut next_group);
            let find_volume = std::cell::RefCell::new(&mut next_volume);
            let mut cursor = cursor;
            let holds = ZoneBounds::follow_cursor(
                &mut cursor,
                || *find_group.borrow_mut().next().expect("a group search"),
                |group, volume| {
                    asked.borrow_mut().push((group, volume));
                    *find_volume.borrow_mut().next().expect("a volume search")
                },
            );
            (holds, cursor.group, cursor.volume, asked.into_inner())
        };
        let cursor = |group, volume| ZoneCursor { group, volume };
        // only -1 means no known volume: another negative one is asked as it is
        assert_eq!(
            walk(cursor(2, -2), &[3], &[-1, -1]),
            (false, -1, -1, vec![(2, -2), (3, 0)])
        );
        assert_eq!(walk(cursor(2, -1), &[], &[4]), (true, 2, 4, vec![(2, 0)]));
        // no group on the second search: the volume is cleared
        assert_eq!(
            walk(cursor(0, 0), &[-1], &[-3]),
            (false, -1, -1, vec![(0, 0)])
        );
        // a miss on both tries clears the group; the volume keeps the miss's value
        assert_eq!(
            walk(cursor(-1, -1), &[5, 5], &[-2, -4]),
            (false, -1, -4, vec![(5, 0), (5, 0)])
        );
        assert_eq!(
            walk(cursor(-1, -1), &[5, 6], &[-2, 3]),
            (true, 6, 3, vec![(5, 0), (6, 0)])
        );
    }

    #[test]
    fn a_region_cursor_walks_like_a_sound_area_cursor() {
        let mut zones = lists_with(
            ZoneList::Regions,
            &[
                volume([0.0, 0.0, 0.0], 5, 25.0, 1 << 17),
                volume([20.0, 0.0, 0.0], 5, 25.0, 1 << 17),
            ],
            &[(2, 0, true, 0)],
        );
        zones.set_enabled[0] = 1;
        let mut cursor = ZoneCursor {
            group: -1,
            volume: -1,
        };
        assert!(zones.in_region(&at(20.0, 0.0, 0.0), &mut cursor, 2, 7));
        assert_eq!((cursor.group, cursor.volume), (0, 1));
        assert!(!zones.in_region(&at(60.0, 0.0, 0.0), &mut cursor, 0, 7));
        assert_eq!((cursor.group, cursor.volume), (-1, -1));
    }

    #[test]
    fn a_volume_beyond_the_pool_or_without_a_run_panics() {
        let zones = lists_with(
            ZoneList::Territories,
            &[volume([0.0, 0.0, 0.0], 5, 25.0, 0)],
            &[(1, 0, false, 0)],
        );
        assert_eq!(
            panic_message(|| {
                zones.volume(2);
            }),
            "zone bounds: a volume lies beyond the volume pool: the original reads the memory beside the pool"
        );
        assert_eq!(
            panic_message(|| {
                zones.volume(-1);
            }),
            "zone bounds: a volume lies beyond the volume pool: the original reads the memory beside the pool"
        );
        assert_eq!(
            panic_message(|| {
                ZoneBounds::default().volume(1);
            }),
            "zone bounds: a volume is read without a volume pool: the original reads address 0"
        );
        let mut without_run = zones.clone();
        without_run.lists[0][0].volumes = RunHandle { start: 0, count: 0 };
        without_run.lists[0][0].packed = 0;
        assert_eq!(
            panic_message(|| {
                without_run.territory_volume(0, 0);
            }),
            "zone bounds: a volume of a group without a run is read: the original reads beside address 0"
        );
        assert_eq!(
            panic_message(|| {
                zones.territory_volume_at(&at(0.0, 0.0, 0.0), 1, 0);
            }),
            "zone bounds: the territory group index is beyond the list's groups"
        );
    }

    #[test]
    fn a_region_whose_set_lies_beyond_the_sets_table_panics() {
        let zones = lists_with(
            ZoneList::Regions,
            &[volume([0.0, 0.0, 0.0], 5, 25.0, 1 << 17)],
            &[(1, 0, true, 200)],
        );
        let message = "zone bounds: the set index is beyond the sets' table";
        assert_eq!(
            panic_message(|| {
                zones.region_group_at(&at(0.0, 0.0, 0.0), 0, 1);
            }),
            message
        );
        assert_eq!(
            panic_message(|| {
                zones.region_volume_at(&at(0.0, 0.0, 0.0), 0, 0, 0, 1);
            }),
            message
        );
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
