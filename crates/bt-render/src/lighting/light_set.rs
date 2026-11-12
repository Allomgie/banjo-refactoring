//! The light set: the lights that reach one object, sorted by distance.
//!
//! Ported from `core2/1E8CC00.c` (decomp `dd255b2`): `func_800B3310` to
//! `func_800B38C8`, 13 functions. `func_800B38E8` (the defragmentation of the
//! block) is not ported: Rust ownership replaces the heap (D-20).
//!
//! # What the original does
//!
//! A light set is one heap block: the ambient colour (three `s32`), the
//! capacity the block was made for, a cursor and an end pointer, and then the
//! entries of 0x1C bytes (a direction of three `f32`, a colour of three `s32`
//! and a distance). The entries from the first to the cursor are in use and
//! sorted by distance, nearest first; the end pointer is the limit the set may
//! grow to, which is the capacity unless a caller lowers it
//! (`func_800B388C`). Three users build sets: the actor lighting
//! (`bt_render::model::actor_lighting`), the player's light query
//! ([`super::player`]) and the model renderer's directional vertex lighting
//! ([`super::directional`]). They gather the point lights of the map that
//! reach a position (`func_800B3494`), add the map's directional light
//! (`func_800B3748`), and read the entries (`func_800B37A4`) to light their
//! vertices.
//!
//! # Rust shape
//!
//! [`LightSet`] owns the block: the ambient colour, the capacity, the room for
//! all `capacity` entries ([`LightSet::slots`], also the ones behind the
//! cursor, as the heap block has them) and the cursor and end as entry
//! indices. The pointers of the original are entry indices; a pointer to the
//! first entry is index 0. The set makes no other allocation, so freeing it
//! is dropping it ([`LightSet::release`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B3310` | [`LightSet::new`] |
//! | `func_800B3370` | [`LightSet::release`] |
//! | `func_800B3390` | [`LightSet::reserve_slot`] |
//! | `func_800B3494` | [`LightSet::gather`] |
//! | `func_800B36C0` | [`LightSet::push`] |
//! | `func_800B3748` | [`LightSet::add_directional_light`] |
//! | `func_800B3784` | [`LightSet::len`] |
//! | `func_800B37A4` | [`LightSet::entries`], [`LightSet::entries_mut`] |
//! | `func_800B37B8` | [`LightSet::copy_ambient_to`] |
//! | `func_800B37E4` | [`LightSet::copy_from`] |
//! | `func_800B388C` | [`LightSet::set_limit`] |
//! | `func_800B38A8` | [`LightSet::set_ambient`] |
//! | `func_800B38C8` | [`LightSet::set_ambient_to_map_color`] |
//!
//! # Equivalence decisions
//!
//! - **The block is zeroed.** A fresh set from `heap_alloc` holds whatever
//!   the heap held; the port's entries start as zero. The only reader of
//!   entries behind the cursor is [`LightSet::reserve_slot`]'s caller, which
//!   writes every field of the slot it gets (`gather`, `push`). \[A\]
//! - **Missing returns.** `func_800B3494` is declared `void` and ends with a
//!   call of `func_800B3784`, so it leaves the number of entries in `$v0`;
//!   the player's lighting (`func_800A235C`) reads it. The port returns it.
//!   `func_800B3748` likewise ends with the call of `func_800B36C0`, and the
//!   port returns its result. `func_800B37A4`, `func_800B388C`,
//!   `func_800B37B8`, `func_800B38A8` and `func_800B38C8` return what their
//!   last call left (a leftover, not read by any caller): the port returns
//!   nothing.
//! - **`func_800B38A8` and `func_800B38C8` have no arguments in the C**: they
//!   forward their own arguments (the set, and the colour) to the vector
//!   copy and to `func_800C87B8`. The port passes them explicitly (category
//!   D).
//! - **The end pointer** is not checked against the capacity
//!   (`func_800B388C` takes any count, and `func_800B37E4` copies as many
//!   entries as the end pointer allows). A limit above the capacity writes
//!   past the heap block in the original; the port panics at the first slot
//!   that does not exist (category G, deviation: the callers pass the
//!   absolute value of a lighting limit; reachable only for a limit above the
//!   capacity of the set, 4 for the directional mode, 6 for the actors, 2 for
//!   the player).
//! - **A light exactly at the position** (distance 0) makes `1.0 / dist`
//!   infinite and the product with the zero offset an invalid operation: the
//!   console stops. The port panics there (the same rule as every float
//!   trap).

use bt_core::math::color::IntRgb;
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::vec3::{IntVec3, Vec3, copy, copy_int, length, subtract};

use super::light_list::{LightId, LightList};

/// The bytes before the first entry of the block in the original (the
/// ambient colour, the capacity, the cursor and the end pointer).
pub const HEADER_SIZE: u32 = 0x18;

/// The bytes of one entry in the original.
pub const ENTRY_SIZE: u32 = 0x1C;

/// The distance the map's directional light is given when it is added to a
/// set: farther than any point light.
pub const DIRECTIONAL_LIGHT_DISTANCE: f32 = 500.0;

/// The mask of the light's flags byte that marks a light for the lighting of
/// objects (the first of the three predicates of the light list).
pub const OBJECT_LIGHT_FLAG: u32 = 1;

/// Reserves a slot in a sorted buffer of entries (the insertion that
/// `func_800B3390`, `func_8010E81C` and `func_8010F280` each have a copy of):
/// the slot is the first one in use for which `goes_before` is true, or the
/// one behind the last. The entries from there up move up by one, and when
/// the buffer is full (`cursor == limit`) the last one falls out first. If
/// there is no room behind the last entry, nothing changes and the result is
/// `None`.
///
/// # Panics
///
/// If the buffer ends before the slots the move needs (a `limit` beyond the
/// room the original has).
pub(super) fn reserve_sorted<T: Copy>(
    slots: &mut [T],
    cursor: &mut usize,
    limit: usize,
    goes_before: impl Fn(&T) -> bool,
) -> Option<usize> {
    let mut entry = 0;
    while entry < *cursor {
        if goes_before(&slots[entry]) {
            break;
        }
        entry += 1;
    }
    if entry == *cursor {
        if *cursor < limit {
            *cursor += 1;
            return Some(entry);
        }
        return None;
    }
    if *cursor == limit {
        *cursor -= 1;
    }
    slots.copy_within(entry..*cursor, entry + 1);
    *cursor += 1;
    Some(entry)
}

/// One light of a set: where it shines from, with what colour, and how far
/// away it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SceneLight {
    /// The unit direction from the lit position to the light (`+0x00`).
    pub direction: Vec3,
    /// The colour at the lit position, red, green and blue (`+0x0C`).
    pub color: IntVec3,
    /// The distance of the light, the key of the sort (`+0x18`).
    pub distance: f32,
}

/// A set of lights sorted by distance, with a fixed capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct LightSet {
    ambient: IntVec3,
    capacity: i32,
    slots: Vec<SceneLight>,
    cursor: usize,
    end: usize,
}

impl LightSet {
    /// Makes a set with room for `capacity` entries, empty, with the map's
    /// ambient colour (`func_800B3310`).
    ///
    /// # Panics
    ///
    /// For a negative capacity (the original asks the heap for a huge block
    /// and writes into NULL).
    #[doc(alias = "func_800B3310")]
    pub fn new(capacity: i32, lights: &LightList) -> LightSet {
        let room = usize::try_from(capacity).expect("a light set has a capacity of 0 or more");
        let mut set = LightSet {
            ambient: IntVec3::default(),
            capacity,
            slots: vec![SceneLight::default(); room],
            cursor: 0,
            end: room,
        };
        set.set_ambient_to_map_color(lights);
        set
    }

    /// A set from its parts, for code that restores a saved state. `cursor`
    /// and `end` are entry indices.
    pub fn from_parts(
        ambient: IntVec3,
        capacity: i32,
        slots: Vec<SceneLight>,
        cursor: usize,
        end: usize,
    ) -> LightSet {
        LightSet {
            ambient,
            capacity,
            slots,
            cursor,
            end,
        }
    }

    /// The ambient colour (`+0x00`).
    pub fn ambient(&self) -> &IntVec3 {
        &self.ambient
    }

    /// The capacity the set was made for (`+0x0C`).
    pub fn capacity(&self) -> i32 {
        self.capacity
    }

    /// All the room of the block, also behind the cursor.
    pub fn slots(&self) -> &[SceneLight] {
        &self.slots
    }

    /// The index of the first free entry (the cursor, `+0x10`).
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The index the cursor may not reach (the end pointer, `+0x14`).
    pub fn end(&self) -> usize {
        self.end
    }

    /// Frees the set (`func_800B3370`): the block goes with the value.
    #[doc(alias = "func_800B3370")]
    pub fn release(self) {}

    /// Reserves the slot for an entry at `distance`, keeping the entries
    /// sorted: the entries that are not nearer move up by one, and when the
    /// set is full the farthest one falls out. Returns the index of the slot,
    /// whose content is stale, or `None` if the set has no room
    /// (`func_800B3390`).
    ///
    /// # Panics
    ///
    /// If the end pointer is beyond the room of the block (see the module
    /// doc).
    #[doc(alias = "func_800B3390")]
    pub fn reserve_slot(&mut self, distance: f32) -> Option<usize> {
        reserve_sorted(
            &mut self.slots,
            &mut self.cursor,
            self.end,
            |entry: &SceneLight| distance < entry.distance,
        )
    }

    /// Replaces the set's entries by the lights of the light list that reach
    /// a sphere of radius `range` around `position`: each with the unit
    /// direction to it, and its colour faded between the inner and the outer
    /// radius. Returns the number of entries (`func_800B3494`).
    ///
    /// # Panics
    ///
    /// If a light lies exactly at `position` (the console stops at the
    /// product of the offset 0 with the infinite scale).
    #[doc(alias = "func_800B3494")]
    pub fn gather(&mut self, lights: &LightList, position: &Vec3, range: f32) -> i32 {
        self.cursor = 0;
        let predicate =
            |light: &super::light_list::PointLight, mask: i32| light.masked_flags(mask as u32) != 0;
        let mut id = lights.find_first(predicate, OBJECT_LIGHT_FLAG as i32);
        while id != 0 {
            self.gather_light(lights, LightId(id), position, range);
            id = lights.find_next(id, predicate, OBJECT_LIGHT_FLAG as i32);
        }
        self.len()
    }

    fn gather_light(&mut self, lights: &LightList, id: LightId, position: &Vec3, range: f32) {
        let mut light_position = Vec3::default();
        lights.position(id, &mut light_position);
        let mut radii = [0.0f32; 3];
        lights.radii_and_inverse_range(id, &mut radii);
        let mut delta = Vec3::default();
        subtract(&mut delta, &light_position, position);
        let mut distance = length(&delta);
        if distance >= radii[1] + range {
            return;
        }
        let Some(slot) = self.reserve_slot(distance) else {
            return;
        };
        let entry = &mut self.slots[slot];
        entry.distance = distance;
        if distance == 0.0 {
            float_trap(format_args!(
                "a light at the lit position: 0 * infinity is out of range"
            ));
        }
        let scale = 1.0f32 / distance;
        entry.direction.x = delta.x * scale;
        entry.direction.y = delta.y * scale;
        entry.direction.z = delta.z * scale;
        distance -= range;
        let mut light_color = IntRgb::default();
        lights.color_or_black(id, &mut light_color);
        let light_color = IntVec3 {
            x: light_color.r,
            y: light_color.g,
            z: light_color.b,
        };
        if distance <= radii[0] {
            copy_int(&mut entry.color, &light_color);
        } else {
            let scale = 1.0f32 - (distance - radii[0]) * radii[2];
            entry.color.x = truncate_to_i32(light_color.x as f32 * scale);
            entry.color.y = truncate_to_i32(light_color.y as f32 * scale);
            entry.color.z = truncate_to_i32(light_color.z as f32 * scale);
        }
    }

    /// Appends an entry; false if the set is full (`func_800B36C0`).
    ///
    /// # Panics
    ///
    /// If the cursor is below the end pointer but beyond the room of the
    /// block (see the module doc).
    #[doc(alias = "func_800B36C0")]
    pub fn push(&mut self, direction: &Vec3, color: &IntVec3, distance: f32) -> bool {
        if self.cursor < self.end {
            let entry = &mut self.slots[self.cursor];
            copy(&mut entry.direction, direction);
            copy_int(&mut entry.color, color);
            entry.distance = distance;
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    /// Adds the map's directional light with the distance
    /// [`DIRECTIONAL_LIGHT_DISTANCE`]; false if the set is full
    /// (`func_800B3748`).
    #[doc(alias = "func_800B3748")]
    pub fn add_directional_light(&mut self, lights: &LightList) -> bool {
        let mut color = IntVec3::default();
        let mut direction = Vec3::default();
        lights.directional_light(Some(&mut color), Some(&mut direction));
        self.push(&direction, &color, DIRECTIONAL_LIGHT_DISTANCE)
    }

    /// The number of entries in use (`func_800B3784`).
    #[doc(alias = "func_800B3784")]
    pub fn len(&self) -> i32 {
        self.cursor as i32
    }

    /// Whether the set has no entry.
    pub fn is_empty(&self) -> bool {
        self.cursor == 0
    }

    /// The entries in use: from the first to the cursor (`func_800B37A4`,
    /// which hands out both pointers).
    #[doc(alias = "func_800B37A4")]
    pub fn entries(&self) -> &[SceneLight] {
        &self.slots[..self.cursor]
    }

    /// The entries in use, to change them (the callers of `func_800B37A4`
    /// write through the pointers).
    #[doc(alias = "func_800B37A4")]
    pub fn entries_mut(&mut self) -> &mut [SceneLight] {
        &mut self.slots[..self.cursor]
    }

    /// Copies the set's ambient colour to `dst` (`func_800B37B8`).
    #[doc(alias = "func_800B37B8")]
    pub fn copy_ambient_to(&self, dst: &mut IntVec3) {
        copy_int(dst, &self.ambient);
    }

    /// Makes this set a copy of `src`, as far as the entries fit: the entries
    /// of `src`, up to this set's end pointer, and the ambient colour
    /// (`func_800B37E4`).
    ///
    /// # Panics
    ///
    /// If this set's end pointer is beyond the room of its block (see the
    /// module doc).
    #[doc(alias = "func_800B37E4")]
    pub fn copy_from(&mut self, src: &LightSet) {
        self.cursor = 0;
        while self.cursor < src.cursor && self.cursor < self.end {
            self.slots[self.cursor] = src.slots[self.cursor];
            self.cursor += 1;
        }
        copy_int(&mut self.ambient, &src.ambient);
    }

    /// Limits the set to `count` entries by moving the end pointer
    /// (`func_800B388C`). The capacity stays.
    ///
    /// # Panics
    ///
    /// For a negative count (the callers pass an absolute value).
    #[doc(alias = "func_800B388C")]
    pub fn set_limit(&mut self, count: i32) {
        self.end = usize::try_from(count).expect("the limit of a light set is 0 or more");
    }

    /// Sets the ambient colour (`func_800B38A8`).
    #[doc(alias = "func_800B38A8")]
    pub fn set_ambient(&mut self, color: &IntVec3) {
        copy_int(&mut self.ambient, color);
    }

    /// Sets the ambient colour to the map's (`func_800B38C8`).
    #[doc(alias = "func_800B38C8")]
    pub fn set_ambient_to_map_color(&mut self, lights: &LightList) {
        lights.copy_map_ambient_color(&mut self.ambient);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_of(capacity: i32) -> LightSet {
        LightSet::new(capacity, &LightList::new())
    }

    fn fill(set: &mut LightSet, distances: &[f32]) {
        for &distance in distances {
            let slot = set.reserve_slot(distance).expect("room");
            set.slots[slot].distance = distance;
        }
    }

    fn distances(set: &LightSet) -> Vec<f32> {
        set.entries().iter().map(|e| e.distance).collect()
    }

    #[test]
    fn slots_keep_the_entries_sorted() {
        let mut set = set_of(4);
        fill(&mut set, &[5.0, 1.0, 3.0, 2.0]);
        assert_eq!(distances(&set), vec![1.0, 2.0, 3.0, 5.0]);
        assert_eq!(set.len(), 4);
    }

    #[test]
    fn a_full_set_drops_the_farthest_or_refuses() {
        let mut set = set_of(3);
        fill(&mut set, &[1.0, 2.0, 3.0]);
        assert_eq!(set.reserve_slot(4.0), None);
        let slot = set.reserve_slot(1.5).expect("a nearer light fits");
        set.slots[slot].distance = 1.5;
        assert_eq!(distances(&set), vec![1.0, 1.5, 2.0]);
    }

    #[test]
    fn an_equal_distance_goes_behind() {
        let mut set = set_of(4);
        fill(&mut set, &[2.0, 2.0]);
        let slot = set.reserve_slot(2.0).unwrap();
        assert_eq!(slot, 2);
    }

    #[test]
    fn push_stops_at_the_end_pointer() {
        let mut set = set_of(3);
        set.set_limit(1);
        let v = Vec3::default();
        let c = IntVec3::default();
        assert!(set.push(&v, &c, 1.0));
        assert!(!set.push(&v, &c, 2.0));
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn copy_takes_what_fits() {
        let mut src = set_of(4);
        fill(&mut src, &[1.0, 2.0, 3.0]);
        src.set_ambient(&IntVec3 { x: 1, y: 2, z: 3 });
        let mut dst = set_of(2);
        dst.copy_from(&src);
        assert_eq!(distances(&dst), vec![1.0, 2.0]);
        assert_eq!(dst.ambient(), &IntVec3 { x: 1, y: 2, z: 3 });
    }
}
