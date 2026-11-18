# Plan: `bt_game_core::world::spatial`, the zone bounds (from `core2/1EA5180.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The state `Spatial<W>` is declared in
`spatial_grid.md`; `ZoneBounds` is its field `zones`.

## 1. Summary

A map has three lists of groups of upright cylinders: the territories
(where an actor may go, with blockers that cut holes into a group), the
regions (groups with a set and a switch, which the camera's tracker and
two actor kinds ask) and the sound areas (which the sound sources and
the zone music ask). The unit answers "which group and which volume
holds this point" for each list, with a cursor that remembers the last
answer for the regions and the sound areas, hands out the territories'
volumes and counts, picks a random point of a territory, and passes the
set-up steps on to the leaf `zone_bounds`.

The shape: every query is a method on `ZoneBounds` (it reads nothing
else); the three per-list tests of a volume are three small predicates
on `ZoneVolume`; the six pointer helpers of the original become two
ranges of places in the volume pool.

## 2. Contract (ids C…)

All group and volume indices are the original's `int`s and index the
lists unchecked (the port panics outside a list, Q-4b1-6). "d²" is
`bt_core`'s squared horizontal distance; every radius test is `d² <
radius` (strict). No function of the unit can stop except where the
table says so.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800CB890`, `CB8F0`, `CB910`, `CB948`, `CB968`, `CB8BC` (in the TU: 2, 10, 7, 2, 1, 1) | r a group's run handle and packed word, the pool | `RunPool::first_element` (runs) | none | [D] four of them are K&R wrappers that pass the group on | 32-bit products | groups with and without blockers; an empty run | a place of the pool for the original's address | – |
| C2 | `func_800CB988`, `CB9B4`, `CB9D8` (lifecycle; the framework's set-up and tear-down) | – | `clear_zone_lists`; `allocate_zone_bounds`; `release_zone_bounds` | none | – | none | – | the block's address is the stub's argument | – |
| C3 | `func_800CB9AC` (lifecycle) | – | – | none | – | none | – | – | – |
| C4 | `func_800CB9FC`, `CBA20`, `CBA44` (1 each: the cube grid's leaf) | – | `sort_volumes_in_groups`; `merge_overlapping_groups`; `close_zone_groups` | none | – | none | – | as C2 | – |
| C5 | `func_800CBA68`, `CBAC8`, `CBB18` (1 each: the leaf itself) | – | the leaf's entry points 3, 4, 5 | – | – | – | – | – | merged with the leaf's functions (4d) |
| C6 | `func_800CBB70` (1: the camera) | w `set_enabled[set]` | – | none | stores what it gets [O1] | the low byte | set 0 to 199 | – | – |
| C7 | `func_800CBB80` (2: wave 5) | r/w a region group's packed word | – | none | the argument is only tested | none | enabled 0, 1, 2; the other bits of the word stay | – | – |
| C8 | `func_800CBBC0`, `CBBE0` (1: the camera; 3: `bt_audio`) | r a group's `set` | – | none | – | none | – | – | – |
| C9 | `func_800CBC00` (2: `bt_audio`) | r the first volume of a sound-area group | C1 | none | bit 16 of the flags | none | a group with volumes | – | – |
| C10 | `func_800CBC3C` (5: kit, kinds, C11) | r the territories | C1 | none | – | none | the point just inside and outside a volume's height on both sides (strict) and its radius; no group; two groups that hold it (the first) | – | – |
| C11 | `func_800CBD84` (3: one kind) | as C10 | C10, C18 | none | [D] K&R: the position passes on | none | in a volume and in a blocker of that group (-1); in a blocker of another group (the group) | – | – |
| C12 | `func_800CBDD4` (1: C20) | r the regions, `set_enabled` | C1 | none | – | none | the mask with and without bit 0; kinds 1 to 7; a group switched off; a set that is off (the group's circle is tested first); the centre's height at `top` (holds) and at `bottom` (does not); a kind with bit 1 (no height test); the low height end (holds) | – | – |
| C13 | `func_800CC078` (1: C21) | r the sound areas | C1 | none | – | none | the four kinds; kinds 4 to 7 (never) | – | – |
| C14 | `func_800CC338` (20: framework, kit, physics, kinds) | r the territories | C18, C1 | none | – | none | in a blocker (-1); `first_try` holding; another volume holding; none | – | – |
| C15 | – | | | | | | | | |
| C16 | – | | | | | | | | |
| C17 | – | | | | | | | | |
| C18 | `func_800CC4D4` (3: C11, C14, C24) | r a territory group's blockers | C1 | none | the index is the place's difference | none | no blockers (-1 without a look); the first, the second blocker | – | – |
| C19 | `func_800CC5E8`, `CC5F4`, `CC61C`, `CC63C`, `CC684`, `CC6CC` (0; 1; 2; 10; 2; 4) | r the territories | C1 | none | [D] `CC6CC` declares no parameters; the two volume getters hand out addresses | none | – | a copy for the address ([A]: no caller found that writes through it; ten callers are wave 5's) | – |
| C20 | `func_800CC6F4`, `func_800CCAB0` (1 each: C21, C20b) | r the sound areas / the regions, `set_enabled` | C1 | none | – | none | `first_try` holding; another; none; for the regions a group off or a set off (-1 before any volume) | – | – |
| C21 | `func_800CCDF4`, `func_800CCEF4` (1: the camera's tracker; 2: `bt_audio`) | w the cursor | C12 / C13 and C20b / C20a, in H5's order | none | – | none | cursor (-1, -1), (g, -1), (g, v) holding, (g, v) not holding with another volume of g holding, with another group holding, with none | the cursor's two words | – |
| C22 | `func_800CCFEC` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |
| C23 | – | | | | | | | | |
| C24 | `func_800CD08C` (1: C25) | r a territory group; the random numbers | per try: `next_int_in`, `next_float_in` three times, `add_assign_xz_direction` (runs), C18 | `next_int_in`'s own, with the volume count as its bound: before any store of the try [A: it cannot stop for a count the pool can hold] | – | the two halfword differences from a literal, as 32-bit `int`s | a group without blockers (one try); a first try that lands in a blocker | the seed is state; the point through the caller's pointer | – |
| C25 | `func_800CD1E0` (1: one kind) | – | C24 | C24's | [D] K&R: the point's pointer passes on | none | the point's height below, at and above the minimum | – | – |

Exceptions to O6 and O7: none. The cursor of C21 stays in-out (4b §4.4).
The three predicates H2 to H4 replace blocks that the original repeats
(the territory test five times, the regions' two tests three times each,
the sound areas' switch three times); they compute one comparison chain
each, in the original's order of comparisons, and store nothing (O7).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8012AE80` +0x00 to +0x17 (three counts and arrays of 0x1C-byte groups) | game state | `ZoneBounds::lists: [Vec<ZoneGroup>; 3]` (the count is the length; the adapter derives the count words) |
| `D_8012AE80` +0x18 to +0xDF (`D_8012AE98`) | game state | `ZoneBounds::set_enabled: [u8; 200]` (T5) |
| `D_8012AF60` (+0xE0) | game state | `ZoneBounds::volumes: Option<RunPool>` (elements of 0x18 bytes; a group's run holds its volumes, then its blockers) |
| the lists' heap blocks | owned (D-20); `func_800CCFEC` dropped | – |

The leaf `zone_bounds` (4d) builds the lists and the pool; it reaches
`ZoneBounds` through `SpatialState` (R-leaf).

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/spatial_zones.rs`):

```rust
//! `world::spatial`, unit "the zone bounds" (plan `spatial_zones.md`): the
//! three lists of groups of cylinders, `ZoneWorld`, the 40 functions of
//! `core2/1EA5180.c`. Port file: `world/spatial/zones.rs`; the trait in
//! `world/spatial.rs`.

use std::ops::Range;

use bt_core::collections::{RunHandle, RunPool};
use bt_core::math::vec3::Vec3;

use crate::spatial_grid::SpatialState;
use crate::standins::*;

// ---------------------------------------------------------------- records (4b T14-T17) [fixed]

/// T1 [fixed, 4b T14]. The three lists of `D_8012AE80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoneList {
    Territories = 0,
    Regions = 1,
    SoundAreas = 2,
}

/// T2 [fixed, 4b T15; the views: R-bit]. A cylinder (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneVolume {
    /// +0x00.
    pub centre: Vec3,
    /// +0x0C: the radius in whole units.
    pub whole_radius: i16,
    /// +0x0E.
    pub half_height: i16,
    /// +0x10: compared with squared horizontal distances (Q-4b1-11: the name).
    pub radius: f32,
    /// +0x14 [O3]: bits 31..21 the prop's value, bit 20 the blocker (L7's,
    /// P4-04: Q-4dL7-59), bits 19..17 the kind, bit 16 the walls
    /// (territories) or the reverb (sound areas).
    pub flags: u32,
}

impl ZoneVolume {
    /// [P4-04: Q-4dL7-59; R-bit] The views of `flags` the leaf `zone_bounds`
    /// reads and writes: bits 31..21, bit 20, and the setters of the four.
    pub fn value(&self) -> u16 { todo!() }
    pub fn is_blocker(&self) -> bool { todo!() }
    pub fn set_value(&mut self, value: u16) { todo!() }
    pub fn set_blocker(&mut self, blocker: bool) { todo!() }
    pub fn set_kind(&mut self, kind: u8) { todo!() }
    pub fn set_has_walls(&mut self, walls: bool) { todo!() }
    /// The only places with the volume's offsets (big-endian, as the pool holds it).
    pub fn from_bytes(bytes: &[u8; 0x18]) -> ZoneVolume { todo!() }
    pub fn to_bytes(&self) -> [u8; 0x18] { todo!() }

    /// Bits 19..17.
    pub fn kind(&self) -> u32 { todo!() }
    /// Bit 16 [fixed, 4b].
    pub fn has_walls(&self) -> bool { todo!() }

    /// H1 [preferred]. Whether the point lies within the squared radius, horizontally.
    fn within_radius(&self, point: &Vec3) -> bool { todo!() }
    /// H2 [preferred]. A territory's (and a blocker's) test: strictly inside the height on both sides, and within the radius.
    fn holds_territory_point(&self, point: &Vec3) -> bool { todo!() }
    /// H3 [preferred]. A region's test: the kind in the mask; with bit 0
    /// of the mask the centre's height within the asker's span
    /// (`bottom < y <= top`), else the height test unless the kind has bit
    /// 1 (low side inclusive); and within the radius.
    fn holds_region_point(&self, point: &Vec3, top: f32, bottom: f32, kinds: i32) -> bool { todo!() }
    /// H4 [preferred]. A sound area's test by kind: 0 the radius alone, 1
    /// both height sides, 2 the low side, 3 the high side; other kinds never.
    fn holds_sound_point(&self, point: &Vec3) -> bool { todo!() }
}

/// T3 [fixed, 4b T16; the views: R-bit]. A group (0x1C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZoneGroup {
    /// +0x00 [O3].
    pub packed: u32,
    /// +0x04.
    pub centre: Vec3,
    /// +0x10: compared with squared horizontal distances (Q-4b1-11).
    pub radius: f32,
    /// +0x14: the set of a region; the reverb kind of a sound area.
    pub set: i32,
    /// +0x18: the volumes, then the blockers, in the volume pool.
    pub volumes: RunHandle,
}

impl ZoneGroup {
    /// Bits 31..9.
    pub fn volume_count(&self) -> u32 { todo!() }
    /// Bit 8.
    pub fn enabled(&self) -> bool { todo!() }
    pub fn set_enabled(&mut self, enabled: bool) { todo!() }
    /// Bits 7..0.
    pub fn blocker_count(&self) -> u8 { todo!() }
}

/// T4 [fixed, 4b T17]. The group and volume a caller was last found in, -1 for none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneCursor {
    pub group: i32,
    pub volume: i32,
}

/// T5 [fixed]. R-4.11: the sets' table has 200 bytes; the original does not test the index.
pub const ZONE_SET_CAPACITY: usize = 200;

/// T6 [fixed, 4b]. The zone bounds of a map (`D_8012AE80`, `D_8012AF60`).
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneBounds {
    /// +0x00..+0x17: the three lists, by [`ZoneList`] (count and array each).
    pub lists: [Vec<ZoneGroup>; 3],
    /// +0x18 [O1: the setter stores the low byte]: per set, whether its regions count.
    pub set_enabled: [u8; ZONE_SET_CAPACITY],
    /// `D_8012AF60` (+0xE0): the volumes of all groups, 0x18 bytes each.
    pub volumes: Option<RunPool>,
}

impl Default for ZoneBounds {
    fn default() -> Self { todo!() }
}

/// F1 [fixed: the first thirteen are 4b's F22, the zones' part (Q-4b-4);
/// the rest added by R-up]. What the rest of the core asks of the zone bounds.
pub trait ZoneWorld {
    // 4b F22
    /// `func_800CB9B4`, `func_800CB9D8`.
    fn init_zone_bounds(&mut self);
    fn free_zone_bounds(&mut self);
    /// `func_800CC338`.
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;
    /// `func_800CBC3C`.
    fn territory_group_at(&mut self, position: &Vec3) -> i32;
    /// `func_800CC5E8`, `func_800CC5F4`, `func_800CC61C`.
    fn territory_group_count(&mut self) -> i32;
    fn territory_volume_count(&mut self, group: i32) -> u32;
    fn territory_blocker_count(&mut self, group: i32) -> u8;
    /// `func_800CC63C`, `func_800CC684`.
    fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume;
    fn territory_blocker(&mut self, group: i32, blocker: i32) -> ZoneVolume;
    /// `func_800CC6CC`.
    fn territory_volume_has_walls(&mut self, group: i32, volume: i32) -> bool;
    /// `func_800CCDF4`.
    fn in_region(&mut self, position: &Vec3, cursor: &mut ZoneCursor, height: i32, kinds: i32) -> bool;
    /// `func_800CBBC0`.
    fn region_set(&mut self, group: i32) -> i32;
    /// `func_800CBB70`.
    fn set_region_set_enabled(&mut self, set: i32, enabled: i32);
    // the root's functions that other modules call (R-up)
    /// `func_800CB988`, `func_800CB9AC`.
    fn reset_zone_bounds(&mut self);
    fn end_zone_bounds(&mut self);
    /// `func_800CB9FC`, `func_800CBA20`, `func_800CBA44`.
    fn sort_zone_volumes(&mut self);
    fn merge_zone_groups(&mut self);
    fn finish_zone_bounds(&mut self);
    /// `func_800CBB80`.
    fn set_region_group_enabled(&mut self, group: i32, enabled: bool);
    /// `func_800CBBE0`, `func_800CBC00`, `func_800CCEF4` (`bt_audio`'s zone lookups).
    fn sound_area_set(&mut self, group: i32) -> i32;
    fn sound_area_has_reverb(&mut self, group: i32) -> bool;
    fn in_sound_area(&mut self, position: &Vec3, cursor: &mut ZoneCursor) -> bool;
    /// `func_800CBD84`.
    fn open_territory_group_at(&mut self, position: &Vec3) -> i32;
    /// `func_800CD1E0`.
    fn random_point_in_territory_above(&mut self, group: i32, min_y: f32) -> Vec3;
    // the leaf `zone_bounds`' functions the root calls (R-leaf; named here by R-up)
    /// `_gcboundDll_entrypoint_0`, `_1`, `_2`.
    fn clear_zone_lists(&mut self);
    fn allocate_zone_bounds(&mut self);
    fn release_zone_bounds(&mut self);
    /// `_gcboundDll_entrypoint_6`, `_7`, `_8`.
    fn sort_volumes_in_groups(&mut self);
    fn merge_overlapping_groups(&mut self);
    fn close_zone_groups(&mut self);
}

// ---------------------------------------------------------------- the lists' readers (methods on the state)

impl ZoneBounds {
    pub fn list(&self, list: ZoneList) -> &[ZoneGroup] { todo!() }

    /// F2 [fixed]. The place of a group's first volume in the pool; `None` for a group without a run.
    #[doc(alias = "func_800CB890")]
    pub fn first_volume(&self, group: &ZoneGroup) -> Option<i32> { todo!() }

    /// F3 [fixed; begin and end become one range]. The pool places of a group's volumes.
    #[doc(alias = "func_800CB8F0")]
    #[doc(alias = "func_800CB910")]
    /// Shared with the leaf (P4-04: Q-4dL7-58): `func_808006A8_gcboundDll`,
    /// `func_808006E0_gcboundDll` compute the same span.
    #[doc(alias = "func_808006A8_gcboundDll")]
    #[doc(alias = "func_808006E0_gcboundDll")]
    pub fn volume_span(&self, group: &ZoneGroup) -> Range<i32> { todo!() }

    /// F4 [fixed]. The pool places of a group's blockers: from the end of
    /// its volumes to the end of its run.
    #[doc(alias = "func_800CB948")]
    #[doc(alias = "func_800CB968")]
    #[doc(alias = "func_800CB8BC")]
    pub fn blocker_span(&self, group: &ZoneGroup) -> Range<i32> { todo!() }

    /// The volume at a place of the pool (a copy).
    pub fn volume(&self, place: i32) -> ZoneVolume { todo!() }

    /// F5 [fixed]. Empty in the game: the zone bounds' part of a map's end.
    #[doc(alias = "func_800CB9AC")]
    pub fn end_map(&mut self) {}

    /// F15 [fixed, 4b]. Stores the low byte in the sets' table [O1]. Panics beyond the table.
    #[doc(alias = "func_800CBB70")]
    pub fn set_region_set_enabled(&mut self, set: i32, enabled: i32) { todo!() }

    /// F16 [fixed]. Sets or clears a region group's switch (the argument is only tested).
    #[doc(alias = "func_800CBB80")]
    pub fn set_region_group_enabled(&mut self, group: i32, enabled: bool) { todo!() }

    /// F17 [fixed, 4b]. The set of a region group.
    #[doc(alias = "func_800CBBC0")]
    pub fn region_set(&self, group: i32) -> i32 { todo!() }

    /// F18 [fixed]. The set of a sound-area group (its reverb kind).
    #[doc(alias = "func_800CBBE0")]
    pub fn sound_area_set(&self, group: i32) -> i32 { todo!() }

    /// F19 [fixed]. Bit 16 of the flags of a sound-area group's first volume. Panics for a group without volumes.
    #[doc(alias = "func_800CBC00")]
    pub fn sound_area_has_reverb(&self, group: i32) -> bool { todo!() }

    /// F20 [fixed, 4b]. The first territory group with a volume that holds the point; -1.
    #[doc(alias = "func_800CBC3C")]
    pub fn territory_group_at(&self, position: &Vec3) -> i32 { todo!() }

    /// F21 [fixed]. As F20, but -1 when a blocker of that group holds the point. [D]: K&R, the position passes through.
    #[doc(alias = "func_800CBD84")]
    pub fn open_territory_group_at(&self, position: &Vec3) -> i32 { todo!() }

    /// F22 [fixed]. The first switched-on region group whose circle holds
    /// the point, whose set is enabled and that has a volume of the kinds
    /// holding the point; -1. A group whose set is off is passed over after its circle test.
    #[doc(alias = "func_800CBDD4")]
    pub fn region_group_at(&self, position: &Vec3, height: i32, kinds: i32) -> i32 { todo!() }

    /// F23 [fixed]. The first sound-area group whose circle holds the point and that has a volume holding it; -1.
    #[doc(alias = "func_800CC078")]
    pub fn sound_area_group_at(&self, position: &Vec3) -> i32 { todo!() }

    /// F24 [fixed, 4b]. The contract of 4b §5.4.
    #[doc(alias = "func_800CC338")]
    pub fn territory_volume_at(&self, position: &Vec3, group: i32, first_try: i32) -> i32 { todo!() }

    /// F25 [fixed]. The index (among the group's blockers) of the first blocker that holds the point; -1, also for a group without blockers.
    #[doc(alias = "func_800CC4D4")]
    pub fn blocker_at(&self, position: &Vec3, group: i32) -> i32 { todo!() }

    /// F26 [fixed, 4b]. The number of territory groups.
    #[doc(alias = "func_800CC5E8")]
    pub fn territory_group_count(&self) -> i32 { todo!() }

    /// F27 [fixed, 4b]. The two counts of a territory group's packed word.
    #[doc(alias = "func_800CC5F4")]
    pub fn territory_volume_count(&self, group: i32) -> u32 { todo!() }
    #[doc(alias = "func_800CC61C")]
    pub fn territory_blocker_count(&self, group: i32) -> u8 { todo!() }

    /// F28 [fixed, 4b; O14: a copy for the original's address]. A volume, a blocker of a territory group, by index.
    #[doc(alias = "func_800CC63C")]
    pub fn territory_volume(&self, group: i32, volume: i32) -> ZoneVolume { todo!() }
    #[doc(alias = "func_800CC684")]
    pub fn territory_blocker(&self, group: i32, blocker: i32) -> ZoneVolume { todo!() }

    /// F29 [fixed, 4b]. Bit 16 of the volume's flags. [D]: declared without parameters.
    #[doc(alias = "func_800CC6CC")]
    pub fn territory_volume_has_walls(&self, group: i32, volume: i32) -> bool { todo!() }

    /// F30 [fixed]. The volume of a sound-area group that holds the point: `first_try` if it does, else the first; -1.
    #[doc(alias = "func_800CC6F4")]
    pub fn sound_area_volume_at(&self, position: &Vec3, group: i32, first_try: i32) -> i32 { todo!() }

    /// F31 [fixed]. The volume of a region group that holds the point: -1
    /// for a group switched off or of a set that is off; `first_try` if it
    /// holds, else the first; -1.
    #[doc(alias = "func_800CCAB0")]
    pub fn region_volume_at(&self, position: &Vec3, group: i32, first_try: i32, height: i32, kinds: i32) -> i32 { todo!() }

    /// F32 [fixed, 4b; the cursor stays in-out]. Whether a region holds the point; the cursor is written on every path.
    #[doc(alias = "func_800CCDF4")]
    pub fn in_region(&self, position: &Vec3, cursor: &mut ZoneCursor, height: i32, kinds: i32) -> bool { todo!() }

    /// F33 [fixed]. The same for the sound areas. The original's fourth parameter is not used and not ported.
    #[doc(alias = "func_800CCEF4")]
    pub fn in_sound_area(&self, position: &Vec3, cursor: &mut ZoneCursor) -> bool { todo!() }

    /// H5 [preferred; shared by F32 and F33]. The cursor's walk: find a
    /// group if none is known; try the known volume (0 for none); on a
    /// miss search the groups again and try from volume 0; clear the group
    /// when that misses too.
    fn follow_cursor(cursor: &mut ZoneCursor, find_group: impl Fn() -> i32, find_volume: impl Fn(i32, i32) -> i32) -> bool { todo!() }
}

// ---------------------------------------------------------------- the steps of the leaf (free functions)

/// F6 [fixed]. The leaf's steps with the zone bounds: reset, set-up, free.
#[doc(alias = "func_800CB988")]
pub fn reset_zone_bounds<W: ZoneWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800CB9B4")]
pub fn init_zone_bounds<W: ZoneWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800CB9D8")]
pub fn free_zone_bounds<W: ZoneWorld>(world: &mut W) { todo!() }

/// F7 [fixed]. The leaf's three closing steps, which the cube grid's leaf asks for.
#[doc(alias = "func_800CB9FC")]
pub fn sort_zone_volumes<W: ZoneWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800CBA20")]
pub fn merge_zone_groups<W: ZoneWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800CBA44")]
pub fn finish_zone_bounds<W: ZoneWorld>(world: &mut W) { todo!() }

// F8 to F10: `func_800CBA68`, `func_800CBAC8`, `func_800CBB18` add a volume
// to list 0, 1, 2 through the leaf's entry points 3, 4, 5; their one caller
// is the leaf itself. Merged with the leaf's functions (4d, L7): no item here.

/// F34 [fixed; O6: returned]. A random point of a territory group that no
/// blocker holds: per try four draws (the volume, the angle, the distance,
/// the height), repeated while a blocker holds the point.
#[doc(alias = "func_800CD08C")]
pub fn random_point_in_territory<W: SpatialState + EngineWorld>(world: &mut W, group: i32) -> Vec3 { todo!() }

/// F35 [fixed; O6: returned]. As F34, with the height raised to at least `min_y`.
#[doc(alias = "func_800CD1E0")]
pub fn random_point_in_territory_above<W: SpatialState + EngineWorld>(world: &mut W, group: i32, min_y: f32) -> Vec3 { todo!() }
```

Catalogue entries: new `ZoneList`, `ZoneVolume` (aliases `EntryCBC3C`,
`VolumeCB`), `ZoneGroup` (alias `GroupCB`), `ZoneCursor`, `ZoneBounds`
(origin `D_8012AE80`, alias `StateCB`).

Every function of the mapping, once: 36 originals in the items F2 to F7
and F15 to F35 (F3 carries two, F4 three, F6 three, F7 three, F27 two,
F28 two); merged with the leaf's functions: `func_800CBA68`,
`func_800CBAC8`, `func_800CBB18` (F8 to F10, Q-4b1-16); dropped:
`func_800CCFEC` (defragmentation). F11 to F14 are not used.

## 6. The cut

One file, `world/spatial/zones.rs`: the unit is one data structure and
its readers. Inside it: the records and their views; the ranges (F2 to
F4); the territories (F20, F21, F24 to F29, F34, F35); the regions (F15
to F17, F22, F31, F32); the sound areas (F18, F19, F23, F30, F33).

No function of the original has more than 80 lines (the longest,
`func_800CC6F4`, has 58, of which 40 are the repeated test).

## 7. Idioms

- **A group's volumes and blockers are two ranges of one run** (F3, F4):
  the volumes are the first `volume_count` places, the blockers the rest
  of the run. Every "pointer from begin to end" loop of the original is
  an iteration over one of the two ranges, ascending.
- **The three tests (H2 to H4) in the problem's terms:**
  - territory and blocker: the point's height strictly between the
    centre's height minus and plus the half height, and inside the
    radius;
  - region: the volume's kind must share a bit with the asked kinds.
    With bit 0 in the asked kinds the test is on the asker's span: the
    volume's centre height above `bottom` and at most `top` (the point's
    height plus and minus half the asker's height, computed once per
    query). Without it: a kind with bit 1 has no height test; else the
    point's height from the low end (included) to the high end
    (excluded);
  - sound area, by the volume's kind: 0 the radius alone; 1 both height
    ends, strict; 2 only above the low end; 3 only below the high end;
    any other kind holds nothing.
  The radius test comes last in each (it is the one call).
- **F22's order:** the group's switch, then its circle, then (after the
  volumes' end is fetched) the set's switch; a group of a set that is
  off is passed over.
- **F24:** the blockers decide first; then `first_try` is tested without
  a check of its range (it indexes the pool from the group's first
  place); then all volumes from the first.
- **H5, the cursor's walk** (F32, F33): no known group: search one, and
  on failure clear the volume and answer `false`; try the known volume
  (0 when none is known); on a miss search the groups again, on failure
  clear the volume; try from volume 0; on a miss clear the group (the
  volume keeps the miss's -1). The cursor is stored after each step, as
  the original stores it.
- **F34:** the loop is "draw until no blocker holds the point"; each try
  draws exactly four numbers, in the order volume, angle, distance,
  height; the distance's and the height's bounds are the volume's whole
  radius and half height less a literal margin, as floats.
- **F35** takes the point from F34 and raises its height; the original
  writes through the pointer its caller passed.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_8012AE80` | the **zone bounds**; list 0, 1, 2: **territories**, **regions**, **sound areas** (4b N10 to N13) |
| a group's first run part, second part | **volumes**, **blockers** |
| +0x00 of a group | `packed`: `volume_count`, `enabled` (the switch), `blocker_count` |
| +0x14 of a volume | `flags`: `kind`, `has_walls` |
| `D_8012AE98` | `set_enabled` (a region's **set**) |
| `func_800CBC3C`, `CBD84`, `CC338`, `CC4D4` | `territory_group_at`, `open_territory_group_at`, `territory_volume_at`, `blocker_at` |
| `func_800CBDD4`, `CCAB0`, `CCDF4` | `region_group_at`, `region_volume_at`, `in_region` |
| `func_800CC078`, `CC6F4`, `CCEF4`, `CBBE0`, `CBC00` | `sound_area_group_at`, `sound_area_volume_at`, `in_sound_area`, `sound_area_set`, `sound_area_has_reverb` (`bt_audio`'s trait calls the last two the group's kind and flag) |
| `func_800CD08C`, `CD1E0` | `random_point_in_territory`, `random_point_in_territory_above` |
| `gc/boundDll` entry points 0, 1, 2, 6, 7, 8 | `clear_zone_lists`, `allocate_zone_bounds`, `release_zone_bounds`, `sort_volumes_in_groups`, `merge_overlapping_groups`, `close_zone_groups` |

## 9. For the specification and the adapter

- **State:** `D_8012AE80` as a block (three count words, three pointers
  to group arrays of one to three groups, the 200 bytes); the pool as an
  object the test builds with `RunPool`'s layout, so that
  `func_800B42A0` runs (`allow`): two or three volumes and zero to two
  blockers per group. The groups' `packed` words consistent with their
  runs.
- **The bands:** for every volume test the point at the centre's height
  plus and minus the half height exactly (the strict and the inclusive
  ends differ per list: the table's domains), and at a horizontal
  distance whose square is the stored radius exactly and one float step
  below. Volumes with whole-number centres and a stored radius that is a
  square of a whole number make these exact; a file of its own
  (`zones_bands.toml`) with fixed volumes, since random volumes do not
  reach the bands.
- **C12, C20b:** the asked kinds 1, 2, 3, 4, 6; volumes' kinds 0 to 7;
  the asker's height 0 and 300.
- **C21:** the six cursor cases of the table as fixed inputs.
- **C24:** the seed as state; a group whose first drawn point lies in a
  blocker needs a fixed seed found by the porter's unit test, or a
  blocker that covers most of one volume.
- **Stubs:** only the leaf's six steps (C2, C4).
- **Unit tests only:** an index outside a list or the sets' table
  (panics); `ZoneVolume::from_bytes` and `to_bytes` round trip.

## 10. Considered and rejected

- **`radius_squared` as the field's name:** 4b fixes `radius`
  (Q-4b1-11).
- **`Option<usize>` for the group and the volume of a query, and an
  `Option` pair as the cursor:** the callers store the -1 into their own
  state (the camera's tracker, the actors' territory bits) and the
  cursor's two words are compared (4b T17; 4a group 3's §0.1).
- **`&ZoneVolume` handed out by the two getters:** 4b fixes the copy
  (O14).
- **An enum for a volume's kind:** the regions use the three bits as a
  mask, the sound areas as a number (O3: one field, two readings).
- **`bool` for the sets' switches:** the setter stores a byte (O1).
- **The volumes as `Vec<ZoneVolume>` per group:** the pool is the
  ported `RunPool` whose runs the leaf moves and sorts; the group keeps
  its handle (4b T16).
- **One generic "find" over a list with a closure for the test:** the
  three lists differ in what they test before the volumes (nothing; the
  switch, circle and set; the circle); three short functions over shared
  predicates.
- **The three "add a volume" wrappers ported here:** their one caller is
  the leaf they lead into.

## 11. Open questions

Q-4b1-6, Q-4b1-9 (`finish_zone_bounds`, `close_zone_groups`), Q-4b1-11,
Q-4b1-16 of `manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 40 functions was read in full; each appears once.
- [x] The contract table is complete (C15 to C17 and C23 are not used).
- [x] Thresholds: every comparison's band and specials in §9, in a file
      with fixed volumes.
- [x] Pointers into tables: volumes and groups by index; the two
      getters' copies (O14, with the assumption named).
- [x] Flags and sets cite O1, O2 or O3.
- [x] `&mut` outputs: the cursor (4b).
- [x] No duplicate type: grepped for `Zone`, `Volume`, `Territory`;
      `RunPool`, `RunHandle`, `distance_squared_xz` used.
- [x] No function over 80 lines; five parameters at most.
- [x] Repeated blocks: H1 to H5 (O7 in §2).
- [x] No value of initialised data.
- [x] The declarations compile.
- [ ] Not checked: whether a caller in wave 5 writes through the address
      `func_800CC63C` hands out; the leaf's entry point 8's meaning;
      `RunPool::first_element`'s answer for an empty run against the
      original's NULL arithmetic (the porter's first oracle run shows it).
