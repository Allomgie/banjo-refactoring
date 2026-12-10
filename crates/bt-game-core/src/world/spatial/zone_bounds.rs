//! `world::spatial::zone_bounds` (TU `gc/boundDll.c`, and the entry point 2 of
//! `gs/propsDll.c`): the builder of the map's zone bounds (plan
//! `plans/4d/l7/zone_bounds.md`). It writes 4b-1's [`ZoneBounds`]
//! ([`Spatial::zones`](super::Spatial::zones), `D_8012AE80`, `D_8012AF60`);
//! it has no state of its own.
//!
//! The six entry points the cube grid and the loader reach through
//! [`ZoneWorld`](super::ZoneWorld) are free functions generic over
//! [`ZoneBoundsWorld`]; the steps below them are private helpers over the
//! [`ZoneBounds`].
//!
//! | Original | Rust |
//! |---|---|
//! | `gcboundDll_entrypoint_0`, `_1`, `_2` | [`clear_zone_lists`], [`allocate_zone_bounds`], [`release_zone_bounds`] (F1, F2, F4) |
//! | `func_808000AC` | `release_zone_list` (F3) |
//! | `func_808001A8`, `func_80800280` | `push_volume`, `new_zone_group` (F5, F6) |
//! | `gcboundDll_entrypoint_3`, `_4`, `_5` | [`add_territory_volume`], [`add_region_volume`], [`add_sound_area_volume`] (F7 to F9) |
//! | `func_80800630`, `_654`, `_688`, `_700` | `run_span` (F10, F11, F12, F15) |
//! | `func_808006A8`, `_6E0` | 4b-1's [`ZoneBounds::volume_span`] (F13, F14) |
//! | `gcboundDll_entrypoint_6`, `func_80800720`, `_E6C`, `_EBC` | [`sort_volumes_in_groups`], `count_blockers_in_list`, `swap_volumes`, `count_blockers` (F17, F16, F23, F24) |
//! | `func_808008D8` | `measure_zone_groups` (F18) |
//! | `gcboundDll_entrypoint_7`, `func_80800F6C` | [`merge_overlapping_groups`], `merge_groups_in_list` (F19, F25) |
//! | `gcboundDll_entrypoint_8`, `func_80800CA8`, `_D40` | [`close_zone_groups`], `next_run_owner`, `compact_volume_pool` (F22, F20, F21) |
//! | `func_8080132C` | [`region_kind_mask`] (F26) |
//! | `func_80801370`, `_13D4`, `_141C`, `_1450` | `next_group` (F27 to F30) |
//! | `func_80801484` | `group_touches` (F31) |
//! | `gspropsDll_entrypoint_2` | [`register_cube_zones`] (F32) |
//!
//! Decisions and equivalences:
//!
//! * **Addresses are pool places** (`i32`, the pool's element index) and
//!   groups are indices into a list; "begin to end" loops are ranges. The
//!   run of a group is its [`RunHandle`](bt_core::collections::RunHandle):
//!   its begin is the pool's first element of the handle, its end the begin
//!   plus the handle's count (the whole run, the volumes and then the
//!   blockers, not the packed counts, which are 0 while the volumes are
//!   added).
//! * **The heap becomes ownership** (D-20): the three lists are `Vec`s, and
//!   emptying them ([`clear_zone_lists`]) forgets what the original does not
//!   free either.
//! * **A new group's centre and radius** are zero until
//!   `measure_zone_groups` computes them; the original's are the
//!   reallocated block's bytes, and nothing reads them before.
//! * **The merge reads by place** in the current pool. The original reads
//!   the volumes of the group it absorbs through addresses taken before the
//!   pushes (a push that grows the pool moves the block; the original reads
//!   the old, freed block). The bytes are the same as long as the heap has
//!   not written into the freed block, which nothing does in that loop
//!   (G-L7-20, D-20).
//! * **The node props of a cube** and **the box a group starts from** come
//!   through [`ZoneBoundsCallees`]: the first is the node array of
//!   `actors::framework::props` (state of another unit), the second is the
//!   overlay's initialised data (`D_808015B0`, `D_808015B8`: ROM content, so
//!   it is not a constant of this port).
//! * **Nothing reads the key argument** of the original's `func_80801484`; it
//!   is not passed.
//! * **Entry point 2 of `gs/propsDll.c`** is the one function of that
//!   overlay this module ports; the cube null test and the call of the
//!   node run's first function with the cube still in the register (an
//!   original quirk) are the world's [`ZoneBoundsCallees::zone_nodes`].
//!
//! Glitch candidates (panics, DEVIATIONS §1): a group without volumes where
//! the original counts below address 0 ("zone_bounds: a group without
//! volumes"), no volume pool where the original reads address 0 ("zone_bounds:
//! no volume pool") and a blocker sort that reads beside a group's run
//! ("zone_bounds: the blocker sort read beside a group's run"). The
//! groups of the game are built so that none happens: a new group gets a
//! volume at once, the merge cuts the empty ones, and the cube grid builds
//! after [`allocate_zone_bounds`]; the sort finds the blockers behind the
//! volumes already (pass 1 adds a territory group's blockers after its
//! volumes).

use crate::actors::framework::props::NodeProp;
use crate::world::spatial::zones::{ZONE_SET_CAPACITY, ZoneBounds};
use crate::world::spatial::{CubeRef, SpatialState, ZoneGroup, ZoneList, ZoneVolume};
use bt_core::collections::RunPool;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::is_point_in_circle_xz;
use bt_core::math::vec3::{ShortVec3, Vec3, short_to_float};
use std::ops::Range;

/// The volume pool's first size in elements \[a code literal; the pool grows\].
pub const ZONE_POOL_START: i32 = 10;
/// The bytes of a volume in the pool \[4b-1's `ZoneVolume`\].
pub const ZONE_VOLUME_SIZE: i32 = 0x18;
/// The square of the height band within which a volume can join a group
/// (`R_808015A0`, a float literal of the code).
pub const HEIGHT_BAND_SQUARED: f32 = 250_000.0;
/// The height of a zone prop with none \[a code literal\].
pub const DEFAULT_ZONE_HEIGHT: i32 = 300;
/// The factor of the stored heights and of the large radii \[a code literal\].
pub const ZONE_SIZE_FACTOR: i32 = 5;
/// The node kind of a territory \[a code literal\].
pub const TERRITORY_PROP_KIND: u32 = 7;
/// The node kind of a region \[a code literal\].
pub const REGION_PROP_KIND: u32 = 9;
/// The node kind of a sound area \[a code literal\].
pub const SOUND_AREA_PROP_KIND: u32 = 12;

/// Bit 8 of a group's packed word: the group's switch (`local_1`).
const GROUP_ENABLED_BIT: u32 = 0x100;

const NO_POOL: &str = "zone_bounds: no volume pool";
const NO_VOLUMES: &str = "zone_bounds: a group without volumes";
const SORT_BESIDE_RUN: &str = "zone_bounds: the blocker sort read beside a group's run";

/// T1 \[preferred\]. Where and how large a zone prop's volume is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZonePlacement {
    /// The prop's position (+0x00).
    pub position: ShortVec3,
    /// The whole radius (the top nine bits of +0x06, five times with the large bit).
    pub radius: i32,
    /// The full height (the top nine bits of +0x0C times five; 300 for 0).
    pub height: i32,
}

/// T2 \[preferred\]. The bits of a volume's flag halfword (`ZoneVolume::flags` bits 31 to 16).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolumeBits {
    /// Bits 31 to 21 (11 bits): the prop's value.
    pub value: u32,
    /// Bit 20: a blocker (sorted behind the volumes).
    pub blocker: bool,
    /// Bits 19 to 17 (3 bits).
    pub kind: u32,
    /// Bit 16: the walls (territories) or the reverb (sound areas).
    pub walls: bool,
}

/// What the builder reads of the rest of the game: the cube grid's node props
/// and the overlay's initialised data. (Narrow trait, Q-4dL7-60: the node
/// array belongs to `actors::framework::props`.)
pub trait ZoneBoundsCallees {
    /// The node props of a cube's node range, in order (`func_800E9D68` and
    /// `func_800E9D90` with the cube's null and count tests: a cube without
    /// node props gives none).
    fn zone_nodes(&self, cube: CubeRef) -> Vec<NodeProp>;

    /// The box a group without volumes starts from: the first pair (x, z) is
    /// its minimum, the second its maximum (`D_808015B0`, `D_808015B8`; the
    /// overlay's initialised data, ROM content).
    #[doc(alias = "D_808015B0_gcboundDll")]
    #[doc(alias = "D_808015B8_gcboundDll")]
    fn zone_box_start(&self) -> ([f32; 2], [f32; 2]);
}

/// The bound of the builder's free functions.
pub trait ZoneBoundsWorld: SpatialState + ZoneBoundsCallees {}

impl<W: SpatialState + ZoneBoundsCallees> ZoneBoundsWorld for W {}

/// F1 \[fixed\]. Empties the three lists, switches every set on and forgets the pool.
#[doc(alias = "gcboundDll_entrypoint_0")]
pub fn clear_zone_lists<W: ZoneBoundsWorld>(world: &mut W) {
    let zones = &mut world.spatial_mut().zones;
    zones.lists = Default::default();
    zones.set_enabled = [1; ZONE_SET_CAPACITY];
    zones.volumes = None;
}

/// F2 \[fixed\]. Makes the three empty lists and the volume pool.
#[doc(alias = "gcboundDll_entrypoint_1")]
pub fn allocate_zone_bounds<W: ZoneBoundsWorld>(world: &mut W) {
    let zones = &mut world.spatial_mut().zones;
    zones.lists = Default::default();
    zones.volumes = Some(RunPool::new(ZONE_VOLUME_SIZE, ZONE_POOL_START));
}

/// F3. Frees every group's run of one list, then the list.
///
/// # Panics
///
/// For a group with a run while the pool does not exist ("zone_bounds: no
/// volume pool"; the original reads address 0).
#[doc(alias = "func_808000AC_gcboundDll")]
pub fn release_zone_list(bounds: &mut ZoneBounds, list: ZoneList) {
    let ZoneBounds { lists, volumes, .. } = bounds;
    for group in &mut lists[list as usize] {
        if group.volumes.start != 0 {
            let _ = volumes
                .as_mut()
                .expect(NO_POOL)
                .free_handle(&mut group.volumes);
        }
    }
    lists[list as usize] = Vec::new();
}

/// F4. Frees the three lists with their runs, then the pool.
#[doc(alias = "gcboundDll_entrypoint_2")]
pub fn release_zone_bounds<W: ZoneBoundsWorld>(world: &mut W) {
    let zones = &mut world.spatial_mut().zones;
    release_zone_list(zones, ZoneList::Territories);
    release_zone_list(zones, ZoneList::Regions);
    release_zone_list(zones, ZoneList::SoundAreas);
    if let Some(pool) = zones.volumes.take() {
        pool.free();
    }
}

/// The pool, to read.
fn pool(bounds: &ZoneBounds) -> &RunPool {
    bounds.volumes.as_ref().expect(NO_POOL)
}

/// The pool, to change.
fn pool_mut(bounds: &mut ZoneBounds) -> &mut RunPool {
    bounds.volumes.as_mut().expect(NO_POOL)
}

/// H2. Writes a volume's bytes at a pool place.
fn store_volume(pool: &mut RunPool, place: i32, volume: &ZoneVolume) {
    let at = usize::try_from(pool.element_offset(place)).expect("a volume place of the pool");
    pool.elements[at..at + ZONE_VOLUME_SIZE as usize].copy_from_slice(&volume.to_bytes());
}

/// F5. Appends a volume to a group's run and fills it in: the position, the
/// radius, half the height and the flag bits (31 to 16 of the flags word; the
/// bytes of the pool stay in the rest of the element).
///
/// # Panics
///
/// Without a pool; and for a half height out of the `i32` range (not reached:
/// the heights of the props are at most 2555).
#[doc(alias = "func_808001A8_gcboundDll")]
pub fn push_volume(
    bounds: &mut ZoneBounds,
    list: ZoneList,
    group: usize,
    placement: &ZonePlacement,
    bits: VolumeBits,
) {
    let place = {
        let ZoneBounds { lists, volumes, .. } = &mut *bounds;
        let pool = volumes.as_mut().expect(NO_POOL);
        pool.push_element(&mut lists[list as usize][group].volumes)
    };
    let mut volume = bounds.volume(place);
    short_to_float(&mut volume.centre, &placement.position);
    volume.whole_radius = placement.radius as i16;
    let half_height = truncate_to_i32(placement.height as f32 * 0.5);
    volume.half_height = half_height as i16;
    volume.set_value(bits.value as u16);
    volume.set_blocker(bits.blocker);
    volume.set_kind(bits.kind as u8);
    volume.set_has_walls(bits.walls);
    store_volume(pool_mut(bounds), place, &volume);
}

/// F6. Appends an empty, switched-on group with the key to a list; its index.
#[doc(alias = "func_80800280_gcboundDll")]
pub fn new_zone_group(bounds: &mut ZoneBounds, list: ZoneList, key: i32) -> usize {
    let mut group = ZoneGroup {
        set: key,
        ..ZoneGroup::default()
    };
    group.set_enabled(true);
    let groups = &mut bounds.lists[list as usize];
    groups.push(group);
    groups.len() - 1
}

/// F7. Adds a territory volume: a volume joins the first group with the key
/// that it touches; a blocker joins every group it touches, of any key; with
/// none, a new group.
#[doc(alias = "gcboundDll_entrypoint_3")]
#[doc(alias = "func_800CBA68")]
pub fn add_territory_volume<W: ZoneBoundsWorld>(
    world: &mut W,
    key: i32,
    placement: &ZonePlacement,
    value: u32,
    walls: bool,
    blocker: bool,
) {
    let bounds = &mut world.spatial_mut().zones;
    let list = ZoneList::Territories;
    let bits = VolumeBits {
        value,
        blocker,
        kind: 0,
        walls,
    };
    let mut merged = false;
    let mut next = next_group(bounds, list, None, key, blocker);
    while let Some(group) = next {
        let candidate = bounds.lists[list as usize][group];
        if group_touches(bounds, &candidate, &placement.position, placement.radius) {
            push_volume(bounds, list, group, placement, bits);
            if !blocker {
                return;
            }
            merged = true;
        }
        next = next_group(bounds, list, Some(group), key, blocker);
    }
    if !blocker || !merged {
        let group = new_zone_group(bounds, list, key);
        push_volume(bounds, list, group, placement, bits);
    }
}

/// The group of a list a volume joins: the first one with the key that it
/// touches; none for no such group.
fn joinable_group(
    bounds: &ZoneBounds,
    list: ZoneList,
    key: i32,
    placement: &ZonePlacement,
) -> Option<usize> {
    let mut next = next_group(bounds, list, None, key, false);
    while let Some(group) = next {
        let candidate = bounds.lists[list as usize][group];
        if group_touches(bounds, &candidate, &placement.position, placement.radius) {
            return Some(group);
        }
        next = next_group(bounds, list, Some(group), key, false);
    }
    None
}

/// F8. Adds a region volume to the first group with the key that it touches,
/// else to a new group.
#[doc(alias = "gcboundDll_entrypoint_4")]
#[doc(alias = "func_800CBAC8")]
pub fn add_region_volume<W: ZoneBoundsWorld>(
    world: &mut W,
    key: i32,
    placement: &ZonePlacement,
    kind_id: u32,
) {
    let bounds = &mut world.spatial_mut().zones;
    let list = ZoneList::Regions;
    let group = match joinable_group(bounds, list, key, placement) {
        Some(group) => group,
        None => new_zone_group(bounds, list, key),
    };
    let bits = VolumeBits {
        kind: region_kind_mask(kind_id),
        ..VolumeBits::default()
    };
    push_volume(bounds, list, group, placement, bits);
}

/// F9. Adds a sound-area volume as [`add_region_volume`] does; its kind is
/// the kind given and its reverb bit goes where the walls bit of a territory
/// goes.
#[doc(alias = "gcboundDll_entrypoint_5")]
#[doc(alias = "func_800CBB18")]
pub fn add_sound_area_volume<W: ZoneBoundsWorld>(
    world: &mut W,
    key: i32,
    placement: &ZonePlacement,
    kind: u32,
    reverb: bool,
) {
    let bounds = &mut world.spatial_mut().zones;
    let list = ZoneList::SoundAreas;
    let group = match joinable_group(bounds, list, key, placement) {
        Some(group) => group,
        None => new_zone_group(bounds, list, key),
    };
    let bits = VolumeBits {
        kind,
        walls: reverb,
        ..VolumeBits::default()
    };
    push_volume(bounds, list, group, placement, bits);
}

/// F10. The pool places of a group's whole run (the handle's count: the
/// volumes and the blockers); empty for a group without a run.
///
/// # Panics
///
/// For a group with a run while the pool does not exist.
#[doc(alias = "func_80800630_gcboundDll")]
#[doc(alias = "func_80800654_gcboundDll")]
#[doc(alias = "func_80800688_gcboundDll")]
#[doc(alias = "func_80800700_gcboundDll")]
pub fn run_span(bounds: &ZoneBounds, group: &ZoneGroup) -> Range<i32> {
    match &bounds.volumes {
        Some(pool) => match pool.first_element(group.volumes) {
            Some(first) => first..first + i32::from(group.volumes.count),
            None => 0..0,
        },
        None => {
            assert!(group.volumes.start == 0, "{NO_POOL}");
            0..0
        }
    }
}

/// F16. [`count_blockers`] for every group of a list.
#[doc(alias = "func_80800720_gcboundDll")]
pub fn count_blockers_in_list(bounds: &mut ZoneBounds, list: ZoneList) {
    for group in 0..bounds.lists[list as usize].len() {
        count_blockers(bounds, list, group);
    }
}

/// F17. Moves the blockers of each territory group behind its volumes (the
/// original's exchange passes) and counts them; counts the blockers of the
/// other two lists.
///
/// # Panics
///
/// G-L7-18: an exchange that reaches the run's last volume makes the original
/// test the element beside the run; the port panics there.
#[doc(alias = "gcboundDll_entrypoint_6")]
pub fn sort_volumes_in_groups<W: ZoneBoundsWorld>(world: &mut W) {
    let bounds = &mut world.spatial_mut().zones;
    let list = ZoneList::Territories;
    for group in 0..bounds.lists[list as usize].len() {
        let span = run_span(bounds, &bounds.lists[list as usize][group]);
        assert!(!span.is_empty(), "{NO_VOLUMES}");
        // From the second-to-last volume down to the first.
        let mut scan = span.end - 2;
        while scan >= span.start {
            // Carry a blocker backwards over the volumes after it.
            let mut cur = scan;
            while bounds.volume(cur).is_blocker() {
                let next = cur + 1;
                assert!(next < span.end, "{SORT_BESIDE_RUN}");
                if bounds.volume(next).is_blocker() {
                    break;
                }
                swap_volumes(pool_mut(bounds), cur, next);
                cur = next;
            }
            scan -= 1;
        }
        count_blockers(bounds, list, group);
    }
    count_blockers_in_list(bounds, ZoneList::Regions);
    count_blockers_in_list(bounds, ZoneList::SoundAreas);
}

/// F18. Each group's circle (the middle of the box of its volumes' squares and
/// the squared radius that holds them all) and each volume's squared radius.
/// A group without volumes keeps the box the callees give.
#[doc(alias = "func_808008D8_gcboundDll")]
pub fn measure_zone_groups(
    bounds: &mut ZoneBounds,
    list: ZoneList,
    box_start: ([f32; 2], [f32; 2]),
) {
    for index in 0..bounds.lists[list as usize].len() {
        let group = bounds.lists[list as usize][index];
        let whole = run_span(bounds, &group);
        let volumes = bounds.volume_span(&group);
        let (mut min, mut max) = box_start;
        for place in volumes.clone() {
            let mut volume = bounds.volume(place);
            let r = f32::from(volume.whole_radius);
            let corner_min = [volume.centre.x - r, volume.centre.z - r];
            let corner_max = [volume.centre.x + r, volume.centre.z + r];
            let first = place == volumes.start;
            if first || corner_min[0] < min[0] {
                min[0] = corner_min[0];
            }
            if first || corner_min[1] < min[1] {
                min[1] = corner_min[1];
            }
            if first || max[0] < corner_max[0] {
                max[0] = corner_max[0];
            }
            if first || max[1] < corner_max[1] {
                max[1] = corner_max[1];
            }
            volume.radius = r * r;
            store_volume(pool_mut(bounds), place, &volume);
        }
        for place in volumes.end..whole.end {
            let mut volume = bounds.volume(place);
            let r = f32::from(volume.whole_radius);
            volume.radius = r * r;
            store_volume(pool_mut(bounds), place, &volume);
        }
        let centre = Vec3 {
            x: (min[0] + max[0]) * 0.5,
            y: 0.0,
            z: (min[1] + max[1]) * 0.5,
        };
        let mut radius = 0.0f32;
        for place in volumes {
            let volume = bounds.volume(place);
            let dx = volume.centre.x - centre.x;
            let dz = volume.centre.z - centre.z;
            let distance = f32::from(volume.whole_radius) + (dz * dz + dx * dx).sqrt();
            if radius < distance * distance {
                radius = distance * distance;
            }
        }
        let group = &mut bounds.lists[list as usize][index];
        group.centre = centre;
        group.radius = radius;
    }
}

/// F19. [`merge_groups_in_list`] for the three lists.
#[doc(alias = "gcboundDll_entrypoint_7")]
pub fn merge_overlapping_groups<W: ZoneBoundsWorld>(world: &mut W) {
    let bounds = &mut world.spatial_mut().zones;
    merge_groups_in_list(bounds, ZoneList::Territories);
    merge_groups_in_list(bounds, ZoneList::Regions);
    merge_groups_in_list(bounds, ZoneList::SoundAreas);
}

/// F20. The group of a list whose run starts lowest at or after `first` and
/// below `best` (the lowest start found so far, 0 for none; updated); a group
/// that starts exactly at `first` answers at once. None for an empty list or
/// when `first` is `best`.
#[doc(alias = "func_80800CA8_gcboundDll")]
pub fn next_run_owner(
    bounds: &ZoneBounds,
    list: ZoneList,
    first: i32,
    best: &mut i32,
) -> Option<usize> {
    let groups = &bounds.lists[list as usize];
    if first == *best {
        return None;
    }
    let mut found = None;
    for (index, group) in groups.iter().enumerate() {
        let start = i32::from(group.volumes.start);
        if start >= first {
            if *best == 0 || start < *best {
                *best = start;
                found = Some(index);
            }
            if start == first {
                return Some(index);
            }
        }
    }
    found
}

/// F21. Moves the runs down into the free runs before them, in the order of
/// their starts, then gives the pool's free tail back.
///
/// Returns the free tail the pool gave back (the bytes the heap's shrinking cut off).
///
/// # Panics
///
/// Without a pool.
#[doc(alias = "func_80800D40_gcboundDll")]
pub fn compact_volume_pool(bounds: &mut ZoneBounds) -> Vec<u8> {
    let mut first = i32::from(pool(bounds).free_head());
    if first != 0 {
        loop {
            let mut best = 0;
            let mut found = None;
            for list in [
                ZoneList::Territories,
                ZoneList::Regions,
                ZoneList::SoundAreas,
            ] {
                if let Some(group) = next_run_owner(bounds, list, first, &mut best) {
                    found = Some((list, group));
                }
            }
            let Some((list, group)) = found else {
                break;
            };
            let ZoneBounds { lists, volumes, .. } = &mut *bounds;
            let _ = volumes
                .as_mut()
                .expect(NO_POOL)
                .compact_handle(&mut lists[list as usize][group].volumes);
            first = best + 1;
        }
    }
    pool_mut(bounds).release_tail()
}

/// F22. [`measure_zone_groups`] for the three lists, then
/// [`compact_volume_pool`].
#[doc(alias = "gcboundDll_entrypoint_8")]
pub fn close_zone_groups<W: ZoneBoundsWorld>(world: &mut W) {
    let box_start = world.zone_box_start();
    let bounds = &mut world.spatial_mut().zones;
    measure_zone_groups(bounds, ZoneList::Territories, box_start);
    measure_zone_groups(bounds, ZoneList::Regions, box_start);
    measure_zone_groups(bounds, ZoneList::SoundAreas, box_start);
    let _ = compact_volume_pool(bounds);
}

/// F23. Exchanges two volumes of the pool.
#[doc(alias = "func_80800E6C_gcboundDll")]
pub fn swap_volumes(pool: &mut RunPool, a: i32, b: i32) {
    let size = ZONE_VOLUME_SIZE as usize;
    let a = usize::try_from(pool.element_offset(a)).expect("a volume place of the pool");
    let b = usize::try_from(pool.element_offset(b)).expect("a volume place of the pool");
    let held: Vec<u8> = pool.elements[a..a + size].to_vec();
    pool.elements.copy_within(b..b + size, a);
    pool.elements[b..b + size].copy_from_slice(&held);
}

/// F24. Counts the blockers at the end of a group's run and stores the split
/// in its packed word: the volumes in bits 31 to 9, the blockers in the low
/// byte (it wraps at 256, O1); the switch stays.
///
/// # Panics
///
/// G-L7-19: for a group without volumes ("zone_bounds: a group without
/// volumes"); the original counts below address 0.
#[doc(alias = "func_80800EBC_gcboundDll")]
pub fn count_blockers(bounds: &mut ZoneBounds, list: ZoneList, group: usize) {
    let span = run_span(bounds, &bounds.lists[list as usize][group]);
    assert!(!span.is_empty(), "{NO_VOLUMES}");
    let mut blockers = 0i32;
    let mut place = span.end - 1;
    while place >= span.start && bounds.volume(place).is_blocker() {
        blockers += 1;
        place -= 1;
    }
    let group = &mut bounds.lists[list as usize][group];
    let volumes = i32::from(group.volumes.count) - blockers;
    group.packed = group.packed & GROUP_ENABLED_BIT
        | (volumes as u32 & 0x7F_FFFF) << 9
        | blockers as u32 & 0xFF;
}

/// F25. Merges the groups of a list with equal keys whose volumes touch (the
/// inner scan restarts after each merge), moves the groups with a run to the
/// front and cuts the list behind them.
///
/// # Panics
///
/// Without a pool, for a group with a run.
#[doc(alias = "func_80800F6C_gcboundDll")]
pub fn merge_groups_in_list(bounds: &mut ZoneBounds, list: ZoneList) {
    let kept = join_groups_in_list(bounds, list);
    bounds.lists[list as usize].truncate(kept);
}

/// [`merge_groups_in_list`] up to the cut: merges the groups, moves those with a run to the
/// front and returns how many there are. The groups behind them stay in the list as the
/// original leaves them before it reallocates the array to the shorter size.
pub fn join_groups_in_list(bounds: &mut ZoneBounds, list: ZoneList) -> usize {
    let l = list as usize;
    let mut cur = 0;
    while cur < bounds.lists[l].len() {
        let mut other = cur + 1;
        while other < bounds.lists[l].len() {
            let (a, b) = (bounds.lists[l][cur], bounds.lists[l][other]);
            if a.set == b.set
                && a.volumes.count != 0
                && b.volumes.count != 0
                && groups_touch(bounds, &a, &b)
            {
                absorb_group(bounds, list, cur, other);
                // The scan of the others restarts behind `cur`.
                other = cur;
            }
            other += 1;
        }
        cur += 1;
    }
    // Each group without a run takes the next group with one.
    let groups = &mut bounds.lists[l];
    for cur in 0..groups.len() {
        if groups[cur].volumes.count == 0
            && let Some(other) = (cur + 1..groups.len()).find(|&o| groups[o].volumes.count != 0)
        {
            groups[cur] = groups[other];
            groups[other].volumes.clear();
        }
    }
    groups
        .iter()
        .position(|group| group.volumes.count == 0)
        .unwrap_or(groups.len())
}

/// Whether some volume of the run of `a` touches one of the run of `b`: the
/// centres lie closer than the sum of the whole radii (strictly).
fn groups_touch(bounds: &ZoneBounds, a: &ZoneGroup, b: &ZoneGroup) -> bool {
    let (a_span, b_span) = (run_span(bounds, a), run_span(bounds, b));
    a_span.into_iter().any(|a_place| {
        let a_volume = bounds.volume(a_place);
        b_span.clone().any(|b_place| {
            let b_volume = bounds.volume(b_place);
            let reach = i32::from(b_volume.whole_radius) + i32::from(a_volume.whole_radius);
            is_point_in_circle_xz(&a_volume.centre, reach as f32, &b_volume.centre)
        })
    })
}

/// Pushes every volume of the run of `other` into the run of `cur`, frees the
/// run of `other` and clears its counts.
fn absorb_group(bounds: &mut ZoneBounds, list: ZoneList, cur: usize, other: usize) {
    let l = list as usize;
    let source = run_span(bounds, &bounds.lists[l][other]);
    let ZoneBounds { lists, volumes, .. } = bounds;
    let pool = volumes.as_mut().expect(NO_POOL);
    let size = ZONE_VOLUME_SIZE as usize;
    for place in source {
        let to = pool.push_element(&mut lists[l][cur].volumes);
        // By place in the current pool (G-L7-19): the push may have moved the block.
        let from = usize::try_from(pool.element_offset(place)).expect("a volume place");
        let to = usize::try_from(pool.element_offset(to)).expect("a volume place");
        pool.elements.copy_within(from..from + size, to);
    }
    let _ = pool.free_handle(&mut lists[l][other].volumes);
    lists[l][other].packed &= GROUP_ENABLED_BIT;
}

/// F26. A region prop's kind id (1, 2, 3) as its bit; any other: all three bits.
#[doc(alias = "func_8080132C_gcboundDll")]
pub fn region_kind_mask(kind_id: u32) -> u32 {
    match kind_id {
        1 => 1,
        2 => 2,
        3 => 4,
        _ => 7,
    }
}

/// F27. The next group of a list after `previous` (the first for none) with
/// the key, or the next group of any key with `any`.
#[doc(alias = "func_80801370_gcboundDll")]
#[doc(alias = "func_808013D4_gcboundDll")]
#[doc(alias = "func_8080141C_gcboundDll")]
#[doc(alias = "func_80801450_gcboundDll")]
pub fn next_group(
    bounds: &ZoneBounds,
    list: ZoneList,
    previous: Option<usize>,
    key: i32,
    any: bool,
) -> Option<usize> {
    let groups = &bounds.lists[list as usize];
    let start = previous.map_or(0, |previous| previous + 1);
    (start..groups.len()).find(|&index| key == groups[index].set || any)
}

/// F31. Whether some volume of the group's run lies within the height band of
/// the position and within its radius plus `margin`, horizontally (both
/// strictly).
///
/// # Panics
///
/// For a group with a run while the pool does not exist.
#[doc(alias = "func_80801484_gcboundDll")]
pub fn group_touches(
    bounds: &ZoneBounds,
    group: &ZoneGroup,
    position: &ShortVec3,
    margin: i32,
) -> bool {
    let mut point = Vec3::default();
    short_to_float(&mut point, position);
    run_span(bounds, group).any(|place| {
        let volume = bounds.volume(place);
        let dy = f32::from(position.y) - volume.centre.y;
        dy * dy < HEIGHT_BAND_SQUARED
            && is_point_in_circle_xz(
                &point,
                (i32::from(volume.whole_radius) + margin) as f32,
                &volume.centre,
            )
    })
}

/// H1. A zone prop's placement: the radius (five times with the large bit),
/// the height (five times its stored value, 300 for 0).
fn zone_placement(node: &NodeProp) -> ZonePlacement {
    let mut radius = node.radius() as i32;
    if node.links.is_large() {
        radius *= ZONE_SIZE_FACTOR;
    }
    let mut height = node.parameter.high() as i32 * ZONE_SIZE_FACTOR;
    if height == 0 {
        height = DEFAULT_ZONE_HEIGHT;
    }
    ZonePlacement {
        position: node.position,
        radius,
        height,
    }
}

/// F32. Registers a cube's zone props: in pass 0 the territories without the
/// blocker bit, the regions and the sound areas; in pass 1 the territories
/// with the blocker bit (the blockers).
#[doc(alias = "gspropsDll_entrypoint_2")]
pub fn register_cube_zones<W: ZoneBoundsWorld>(world: &mut W, cube: CubeRef, pass: i32) {
    for node in world.zone_nodes(cube) {
        let kind = u32::from(node.kind().0);
        let key = i32::from(node.id);
        let links = node.links;
        if kind == TERRITORY_PROP_KIND && links.is_blocker() == (pass != 0) {
            let placement = zone_placement(&node);
            // The value is bits 31 to 21 of the links, the bits the props call the placement.
            add_territory_volume(
                world,
                key,
                &placement,
                links.placement(),
                links.has_walls(),
                links.is_blocker(),
            );
        }
        if pass == 0 {
            if kind == REGION_PROP_KIND {
                let placement = zone_placement(&node);
                add_region_volume(world, key, &placement, links.zone_kind());
            } else if kind == SOUND_AREA_PROP_KIND {
                let placement = zone_placement(&node);
                add_sound_area_volume(world, key, &placement, links.zone_kind(), links.has_walls());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::props::{NodeKind, NodeLinks, NodeParameter, NodeShape};
    use crate::world::spatial::Spatial;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    /// A world that holds only the state of `world::spatial` and the callees'
    /// answers.
    struct World {
        spatial: Spatial<World>,
        nodes: Vec<NodeProp>,
        start: ([f32; 2], [f32; 2]),
    }

    impl SpatialState for World {
        fn spatial(&self) -> &Spatial<Self> {
            &self.spatial
        }
        fn spatial_mut(&mut self) -> &mut Spatial<Self> {
            &mut self.spatial
        }
    }

    impl ZoneBoundsCallees for World {
        fn zone_nodes(&self, _cube: CubeRef) -> Vec<NodeProp> {
            self.nodes.clone()
        }
        fn zone_box_start(&self) -> ([f32; 2], [f32; 2]) {
            self.start
        }
    }

    fn world() -> World {
        let mut world = World {
            spatial: Spatial::default(),
            nodes: Vec::new(),
            start: ([-4.0, -6.0], [8.0, 2.0]),
        };
        allocate_zone_bounds(&mut world);
        world
    }

    fn panic_message(run: impl FnOnce()) -> String {
        let error = catch_unwind(AssertUnwindSafe(run)).expect_err("a panic");
        error
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| error.downcast_ref::<&str>().map(|s| s.to_string()))
            .expect("a message")
    }

    fn at(x: i16, y: i16, z: i16, radius: i32) -> ZonePlacement {
        ZonePlacement {
            position: ShortVec3 { x, y, z },
            radius,
            height: 200,
        }
    }

    fn zones(world: &World) -> &ZoneBounds {
        &world.spatial.zones
    }

    /// The volumes of a group's whole run, in order.
    fn run_of(world: &World, list: ZoneList, group: usize) -> Vec<ZoneVolume> {
        let bounds = zones(world);
        run_span(bounds, &bounds.lists[list as usize][group])
            .map(|place| bounds.volume(place))
            .collect()
    }

    fn territory(
        world: &mut World,
        key: i32,
        placement: &ZonePlacement,
        value: u32,
        blocker: bool,
    ) {
        add_territory_volume(world, key, placement, value, false, blocker);
    }

    /// The values of the volumes of a run (bits 31 to 21 of the flags).
    fn values(volumes: &[ZoneVolume]) -> Vec<u16> {
        volumes.iter().map(ZoneVolume::value).collect()
    }

    #[test]
    fn the_lists_are_emptied_made_and_freed() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 10), 1, false);
        assert!(zones(&world).volumes.is_some());
        clear_zone_lists(&mut world);
        assert!(zones(&world).lists.iter().all(Vec::is_empty));
        assert_eq!(zones(&world).set_enabled, [1; ZONE_SET_CAPACITY]);
        assert!(zones(&world).volumes.is_none());
        allocate_zone_bounds(&mut world);
        let pool = zones(&world).volumes.as_ref().expect("a pool");
        assert_eq!(
            (pool.element_size, pool.capacity),
            (0x18, ZONE_POOL_START as i16 + 1)
        );
        territory(&mut world, 1, &at(0, 0, 0, 10), 1, false);
        add_region_volume(&mut world, 2, &at(0, 0, 0, 10), 1);
        add_sound_area_volume(&mut world, 3, &at(0, 0, 0, 10), 1, false);
        release_zone_bounds(&mut world);
        assert!(zones(&world).lists.iter().all(Vec::is_empty));
        assert!(zones(&world).volumes.is_none());
    }

    #[test]
    fn a_new_group_holds_the_volume_as_the_original_stores_it() {
        let mut world = world();
        let placement = ZonePlacement {
            position: ShortVec3 {
                x: 100,
                y: 20,
                z: -50,
            },
            radius: 30,
            height: 201,
        };
        add_territory_volume(&mut world, 7, &placement, 0x5A5, true, false);
        let group = zones(&world).lists[0][0];
        assert_eq!(
            (group.set, group.enabled(), group.volumes.count),
            (7, true, 1)
        );
        assert_eq!((group.volume_count(), group.blocker_count()), (0, 0));
        let volume = run_of(&world, ZoneList::Territories, 0)[0];
        assert_eq!(
            volume.centre,
            Vec3 {
                x: 100.0,
                y: 20.0,
                z: -50.0
            }
        );
        assert_eq!((volume.whole_radius, volume.half_height), (30, 100));
        assert_eq!(volume.value(), 0x5A5);
        assert!(volume.has_walls() && !volume.is_blocker());
        assert_eq!(volume.kind(), 0);
        // The low halfword and the radius keep what the pool held.
        assert_eq!((volume.flags & 0xFFFF, volume.radius), (0, 0.0));
    }

    #[test]
    fn a_volume_joins_a_group_of_its_key_only_inside_the_band_and_the_circle() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        // Reach 30 + 20 = 50: 49 joins, 50 (the edge) does not.
        territory(&mut world, 1, &at(49, 0, 0, 20), 2, false);
        territory(&mut world, 1, &at(0, 0, 50, 20), 3, false);
        // The band: 499 joins; 500 does not touch the first volume (its square equals the
        // band's) but joins through the volume at 499, which is a volume of the group too;
        // -500 touches no volume of any group.
        territory(&mut world, 1, &at(0, 499, 0, 20), 4, false);
        territory(&mut world, 1, &at(0, 500, 0, 20), 5, false);
        territory(&mut world, 1, &at(0, -500, 0, 20), 6, false);
        // Another key does not.
        territory(&mut world, 2, &at(0, 0, 0, 20), 7, false);
        let lists = &zones(&world).lists[0];
        assert_eq!(lists.len(), 4);
        assert_eq!(
            values(&run_of(&world, ZoneList::Territories, 0)),
            [1, 2, 4, 5]
        );
        assert_eq!(
            [1, 2, 3].map(|g| (lists[g].set, lists[g].volumes.count)),
            [(1, 1), (1, 1), (2, 1)]
        );
    }

    #[test]
    fn a_blocker_joins_every_group_it_touches_and_a_lone_one_makes_its_own() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        territory(&mut world, 2, &at(100, 0, 0, 30), 2, false);
        territory(&mut world, 3, &at(1000, 0, 0, 30), 3, false);
        // Reach 60 from (50, 0, 0): the first two groups, whatever their keys.
        territory(&mut world, 9, &at(50, 0, 0, 30), 4, true);
        let counts: Vec<i16> = zones(&world).lists[0]
            .iter()
            .map(|g| g.volumes.count)
            .collect();
        assert_eq!(counts, [2, 2, 1]);
        assert!(run_of(&world, ZoneList::Territories, 1)[1].is_blocker());
        // Touching nothing: a group of its own with the blocker's key.
        territory(&mut world, 9, &at(-3000, 0, 0, 30), 5, true);
        let lists = &zones(&world).lists[0];
        assert_eq!(
            (lists.len(), lists[3].set, lists[3].volumes.count),
            (4, 9, 1)
        );
    }

    #[test]
    fn regions_and_sound_areas_keep_their_kind_and_reverb() {
        let mut world = world();
        for (key, kind_id) in [(1, 0), (2, 1), (3, 2), (4, 3)] {
            add_region_volume(&mut world, key, &at(0, 0, 0, 10), kind_id);
        }
        let kinds: Vec<u32> = (0..4)
            .map(|group| run_of(&world, ZoneList::Regions, group)[0].kind())
            .collect();
        assert_eq!(kinds, [7, 1, 2, 4]);
        add_sound_area_volume(&mut world, 1, &at(0, 0, 0, 10), 2, true);
        // The same key and place: one group, the second volume without reverb.
        add_sound_area_volume(&mut world, 1, &at(1, 0, 0, 10), 5, false);
        let run = run_of(&world, ZoneList::SoundAreas, 0);
        assert_eq!(
            run.iter()
                .map(|v| (v.kind(), v.has_walls(), v.is_blocker()))
                .collect::<Vec<_>>(),
            [(2, true, false), (5, false, false)]
        );
        assert_eq!([1, 2, 3, 0, 7].map(region_kind_mask), [1, 2, 4, 7, 7]);
    }

    #[test]
    fn the_sort_moves_the_blockers_behind_the_volumes_and_counts_them() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        territory(&mut world, 1, &at(1, 0, 0, 30), 2, true);
        territory(&mut world, 1, &at(2, 0, 0, 30), 3, false);
        territory(&mut world, 1, &at(3, 0, 0, 30), 4, true);
        // The last one is a blocker (G-L7-18: a blocker carried to the end reads beside the run).
        territory(&mut world, 1, &at(4, 0, 0, 30), 5, true);
        sort_volumes_in_groups(&mut world);
        let group = zones(&world).lists[0][0];
        assert_eq!((group.volume_count(), group.blocker_count()), (2, 3));
        assert!(group.enabled());
        // The exchange passes keep the order inside each kind.
        assert_eq!(
            values(&run_of(&world, ZoneList::Territories, 0)),
            [1, 3, 2, 4, 5]
        );
    }

    #[test]
    fn without_the_pool_a_run_and_the_compaction_panic_with_its_name() {
        let mut bounds = ZoneBounds::default();
        let group = ZoneGroup {
            volumes: bt_core::collections::RunHandle { start: 3, count: 1 },
            ..ZoneGroup::default()
        };
        assert_eq!(
            panic_message(|| {
                run_span(&bounds, &group);
            }),
            NO_POOL
        );
        assert_eq!(
            panic_message(|| drop(compact_volume_pool(&mut bounds))),
            NO_POOL
        );
        // A group without a run needs no pool.
        assert!(run_span(&bounds, &ZoneGroup::default()).is_empty());
    }

    #[test]
    fn the_count_of_a_list_reaches_its_last_group() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        territory(&mut world, 2, &at(2000, 0, 0, 30), 2, false);
        territory(&mut world, 2, &at(2000, 0, 0, 30), 3, true);
        count_blockers_in_list(zones_mut(&mut world), ZoneList::Territories);
        let counts: Vec<(u32, u8)> = zones(&world).lists[0]
            .iter()
            .map(|g| (g.volume_count(), g.blocker_count()))
            .collect();
        assert_eq!(counts, [(1, 0), (1, 1)]);
    }

    #[test]
    fn a_node_without_a_height_gets_the_default_one() {
        let plain = zone_placement(&node(7, 4, 0, 0));
        assert_eq!(plain.height, DEFAULT_ZONE_HEIGHT);
        assert_eq!(DEFAULT_ZONE_HEIGHT, 300);
        assert_eq!(
            zone_placement(&node(7, 4, 3, 0)).height,
            3 * ZONE_SIZE_FACTOR
        );
        assert_eq!(
            zone_placement(&node(7, 4, 3, 1 << 5)).radius,
            4 * ZONE_SIZE_FACTOR
        );
    }

    #[test]
    fn the_packed_word_holds_wide_counts_and_keeps_only_the_enabled_bit() {
        // 130 volumes: the volume count needs more than seven bits.
        let mut world = world();
        for value in 0..130 {
            territory(&mut world, 1, &at(0, 0, 0, 30), value, false);
        }
        count_blockers(zones_mut(&mut world), ZoneList::Territories, 0);
        let group = zones(&world).lists[0][0];
        assert_eq!((group.volume_count(), group.blocker_count()), (130, 0));
        // 130 blockers: the blocker count needs all of the low byte.
        let mut world = world_with_blockers(130);
        count_blockers(zones_mut(&mut world), ZoneList::Territories, 0);
        let group = zones(&world).lists[0][0];
        assert_eq!((group.volume_count(), group.blocker_count()), (0, 130));
        // 256 blockers wrap to 0 in the byte and leave the switch alone, on or off.
        for enabled in [false, true] {
            let mut world = world_with_blockers(256);
            let bounds = zones_mut(&mut world);
            bounds.lists[0][0].packed = if enabled { GROUP_ENABLED_BIT } else { 0 };
            count_blockers(bounds, ZoneList::Territories, 0);
            let packed = zones(&world).lists[0][0].packed;
            assert_eq!(packed, if enabled { GROUP_ENABLED_BIT } else { 0 });
        }
    }

    fn world_with_blockers(count: u32) -> World {
        let mut world = world();
        for value in 0..count {
            territory(&mut world, 1, &at(0, 0, 0, 30), value, true);
        }
        world
    }

    #[test]
    fn making_the_zone_bounds_empties_the_lists_and_makes_a_pool() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        add_region_volume(&mut world, 1, &at(0, 0, 0, 10), 0);
        add_sound_area_volume(&mut world, 1, &at(0, 0, 0, 10), 2, true);
        assert!(zones(&world).lists.iter().all(|list| !list.is_empty()));
        allocate_zone_bounds(&mut world);
        assert!(zones(&world).lists.iter().all(Vec::is_empty));
        assert!(zones(&world).volumes.is_some());
    }

    #[test]
    fn the_blocker_count_wraps_in_its_byte() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, false);
        for _ in 0..256 {
            territory(&mut world, 1, &at(0, 0, 0, 30), 2, true);
        }
        sort_volumes_in_groups(&mut world);
        let group = zones(&world).lists[0][0];
        assert_eq!((group.volume_count(), group.blocker_count()), (1, 0));
        assert_eq!(group.volumes.count, 257);
    }

    #[test]
    fn an_exchange_that_reaches_the_runs_end_panics_and_so_does_a_group_without_volumes() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 30), 1, true);
        territory(&mut world, 1, &at(0, 0, 0, 30), 2, false);
        let message = panic_message(|| sort_volumes_in_groups(&mut world));
        assert_eq!(
            message,
            "zone_bounds: the blocker sort read beside a group's run"
        );
        let mut world = self::world();
        zones_mut(&mut world).lists[0].push(ZoneGroup::default());
        let message = panic_message(|| sort_volumes_in_groups(&mut world));
        assert_eq!(message, "zone_bounds: a group without volumes");
        let mut world = self::world();
        world.spatial.zones.volumes = None;
        world.spatial.zones.lists[1].push(ZoneGroup {
            volumes: bt_core::collections::RunHandle { start: 1, count: 1 },
            ..ZoneGroup::default()
        });
        let message = panic_message(|| release_zone_bounds(&mut world));
        assert_eq!(message, "zone_bounds: no volume pool");
    }

    fn zones_mut(world: &mut World) -> &mut ZoneBounds {
        &mut world.spatial.zones
    }

    #[test]
    fn closing_computes_the_circle_of_each_group_and_the_squared_radii() {
        let mut world = world();
        territory(&mut world, 1, &at(0, 0, 0, 10), 1, false);
        territory(&mut world, 1, &at(12, 0, 16, 20), 2, false);
        territory(&mut world, 1, &at(0, 0, 0, 7), 3, true);
        // A group of blockers only keeps the box the callee gives.
        territory(&mut world, 5, &at(2000, 0, 0, 7), 4, true);
        sort_volumes_in_groups(&mut world);
        close_zone_groups(&mut world);
        let bounds = zones(&world);
        let group = bounds.lists[0][0];
        // The box of the squares: x in [-10, 32], z in [-10, 36].
        assert_eq!(
            group.centre,
            Vec3 {
                x: 11.0,
                y: 0.0,
                z: 13.0
            }
        );
        let far = 10.0 + (13.0f32 * 13.0 + 11.0 * 11.0).sqrt();
        assert_eq!(group.radius, far * far);
        let radii: Vec<f32> = run_of(&world, ZoneList::Territories, 0)
            .iter()
            .map(|v| v.radius)
            .collect();
        assert_eq!(radii, [100.0, 400.0, 49.0]);
        let alone = bounds.lists[0][1];
        assert_eq!(
            alone.centre,
            Vec3 {
                x: 2.0,
                y: 0.0,
                z: -2.0
            }
        );
        assert_eq!(alone.radius, 0.0);
    }

    #[test]
    fn groups_of_one_key_merge_through_a_third_and_the_others_close_the_gap() {
        let mut world = world();
        // The band keeps these apart while they are added: 600 apart in y.
        territory(&mut world, 1, &at(0, 0, 0, 10), 1, false);
        territory(&mut world, 2, &at(0, 0, 100, 10), 8, false);
        territory(&mut world, 1, &at(0, 1200, 30, 10), 2, false);
        territory(&mut world, 1, &at(0, 600, 15, 10), 3, false);
        territory(&mut world, 3, &at(900, 0, 0, 10), 9, false);
        assert_eq!(zones(&world).lists[0].len(), 5);
        sort_volumes_in_groups(&mut world);
        merge_overlapping_groups(&mut world);
        let lists = &zones(&world).lists[0];
        assert_eq!(lists.iter().map(|g| g.set).collect::<Vec<_>>(), [1, 2, 3]);
        // The first group takes the volume of the fourth (it touches), then, through it, the
        // volume of the third (the scan restarts behind the first group).
        assert_eq!(values(&run_of(&world, ZoneList::Territories, 0)), [1, 3, 2]);
        assert_eq!(values(&run_of(&world, ZoneList::Territories, 1)), [8]);
        assert_eq!(values(&run_of(&world, ZoneList::Territories, 2)), [9]);
        close_zone_groups(&mut world);
        // All five volumes lie behind the head, the free tail is given back.
        let bounds = zones(&world);
        let pool = bounds.volumes.as_ref().expect("a pool");
        assert_eq!(pool.capacity, 6);
        assert_eq!(values(&run_of(&world, ZoneList::Territories, 0)), [1, 3, 2]);
    }

    #[test]
    fn a_merge_that_grows_the_pool_copies_the_volumes_it_absorbs() {
        let mut world = world();
        for i in 0..12 {
            // Alternate two stacks 600 apart: two groups of one key.
            let y = if i % 2 == 0 { 0 } else { 600 };
            territory(&mut world, 1, &at(i, y, 0, 20), 100 + i as u32, false);
        }
        assert_eq!(zones(&world).lists[0].len(), 2);
        merge_overlapping_groups(&mut world);
        assert_eq!(zones(&world).lists[0].len(), 1);
        let run = run_of(&world, ZoneList::Territories, 0);
        assert_eq!(run.len(), 12);
        let mut found = values(&run);
        found.sort_unstable();
        assert_eq!(found, (100..112).collect::<Vec<u16>>());
    }

    #[test]
    fn the_owner_of_the_next_run_is_the_lowest_start_at_or_after_the_first() {
        let mut world = world();
        let starts = [7, 3, 12, 5];
        for (key, start) in starts.into_iter().enumerate() {
            let mut group = ZoneGroup {
                set: key as i32,
                ..ZoneGroup::default()
            };
            group.volumes.start = start;
            zones_mut(&mut world).lists[1].push(group);
        }
        let bounds = zones(&world);
        let mut best = 0;
        assert_eq!(
            next_run_owner(bounds, ZoneList::Regions, 4, &mut best),
            Some(3)
        );
        assert_eq!(best, 5);
        // The same `best` for the next list: only a lower start counts.
        assert_eq!(
            next_run_owner(bounds, ZoneList::Regions, 4, &mut best),
            None
        );
        let mut best = 0;
        assert_eq!(
            next_run_owner(bounds, ZoneList::Regions, 7, &mut best),
            Some(0)
        );
        assert_eq!(best, 7);
        // `first` equal to `best` answers none.
        assert_eq!(
            next_run_owner(bounds, ZoneList::Regions, 7, &mut best),
            None
        );
        let mut best = 0;
        assert_eq!(
            next_run_owner(bounds, ZoneList::Regions, 13, &mut best),
            None
        );
        assert_eq!(
            next_run_owner(bounds, ZoneList::Territories, 1, &mut best),
            None
        );
    }

    #[test]
    fn the_next_group_is_the_next_with_the_key_or_any() {
        let mut world = world();
        for key in [4, 5, 4, 6] {
            zones_mut(&mut world).lists[2].push(ZoneGroup {
                set: key,
                ..ZoneGroup::default()
            });
        }
        let bounds = zones(&world);
        let list = ZoneList::SoundAreas;
        assert_eq!(next_group(bounds, list, None, 4, false), Some(0));
        assert_eq!(next_group(bounds, list, Some(0), 4, false), Some(2));
        assert_eq!(next_group(bounds, list, Some(2), 4, false), None);
        assert_eq!(next_group(bounds, list, Some(0), 99, true), Some(1));
        assert_eq!(next_group(bounds, list, Some(3), 4, true), None);
    }

    fn node(kind: u8, radius: u32, high: u32, links: u32) -> NodeProp {
        let mut shape = NodeShape::default();
        shape.set_kind(NodeKind(kind));
        shape.set_radius(radius);
        NodeProp {
            position: ShortVec3 {
                x: 10,
                y: 20,
                z: 30,
            },
            shape,
            id: 0x1234,
            parameter: NodeParameter(high << 23),
            links: NodeLinks(links),
            ..NodeProp::default()
        }
    }

    #[test]
    fn a_cube_registers_its_zone_props_by_pass() {
        // Links: value << 21, walls 1 << 9, blocker 1 << 6, large 1 << 5, kind id in bits 1..0.
        let territory = node(7, 4, 0, 5 << 21 | 1 << 9 | 1 << 5);
        let blocker = node(7, 4, 3, 1 << 6);
        let region = node(9, 6, 2, 2);
        let sound = node(12, 8, 0, 1 << 9 | 3);
        let other = node(8, 9, 9, 0x7FF << 21 | 0x3FF);
        let mut world = world();
        world.nodes = vec![territory, blocker, region, sound, other];
        register_cube_zones(&mut world, CubeRef(0), 0);
        let bounds = zones(&world);
        assert_eq!(
            (
                bounds.lists[0].len(),
                bounds.lists[1].len(),
                bounds.lists[2].len()
            ),
            (1, 1, 1)
        );
        let t = run_of(&world, ZoneList::Territories, 0)[0];
        // The large bit makes the radius five times, no height makes 300.
        assert_eq!((t.whole_radius, t.half_height, t.value()), (20, 150, 5));
        assert!(t.has_walls() && !t.is_blocker());
        assert_eq!(bounds.lists[0][0].set, 0x1234);
        let r = run_of(&world, ZoneList::Regions, 0)[0];
        assert_eq!((r.whole_radius, r.half_height, r.kind()), (6, 5, 2));
        let s = run_of(&world, ZoneList::SoundAreas, 0)[0];
        assert_eq!((s.whole_radius, s.kind(), s.has_walls()), (8, 3, true));
        // Pass 1 registers the blockers only.
        register_cube_zones(&mut world, CubeRef(0), 1);
        let t = run_of(&world, ZoneList::Territories, 0);
        assert_eq!(t.len(), 2);
        assert!(t[1].is_blocker());
        assert_eq!((t[1].whole_radius, t[1].half_height), (4, 7));
        assert_eq!(
            zones(&world).lists[1].len() + zones(&world).lists[2].len(),
            2
        );
    }

    #[test]
    fn the_hooks_values_stand() {
        assert_eq!(HEIGHT_BAND_SQUARED, 500.0 * 500.0);
        assert_eq!((ZONE_POOL_START, ZONE_VOLUME_SIZE), (10, 24));
    }
}
