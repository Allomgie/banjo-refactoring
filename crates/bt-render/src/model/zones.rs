//! The zones of a model: boxes in model space that decide which sub-meshes
//! are drawn, the per-model set of the zones that are active, and the lookup
//! of the zone that contains a position.
//!
//! Ported from `overlays/db/zone.c` (the overlay `dbzone`, 6 functions) and
//! `overlays/gl/zone.c` (the overlay `glzone`, 7 functions, one of them a
//! K&R definition). The callers are the model renderer (`core2/1EB5E70.c`),
//! the player model (`core2/1E6B900.c`), the map (`gc/mapDll`) and the
//! enemies' zone tracking (`su/baddie/zone`).
//!
//! # The two halves
//!
//! * [`ZoneList`] is the model's zone section (`dbzone`): a count and that
//!   many 14-byte entries, each a box of six `s16` (the minimum, then the
//!   maximum, of x, y and z) and a result byte, the "inside" flag. Its
//!   functions test a point against the boxes.
//! * [`ZoneSet`] is the heap byte array of `glzone`: the zone count, then one
//!   flag byte per zone, that says which zones are active this frame.
//!
//! | Original | Rust |
//! |---|---|
//! | `dbzone_entrypoint_0` | [`ZoneList::any_inside`] |
//! | `func_8080010C_dbzone` | [`Zone::contains`] |
//! | `dbzone_entrypoint_1` | [`ZoneList::update_inside_flags`] |
//! | `dbzone_entrypoint_2` | [`ZoneList::zone_contains`] |
//! | `dbzone_entrypoint_3` | [`ZoneList::first_zone_containing`] |
//! | `dbzone_entrypoint_4` | [`ZoneList::zones_containing`] |
//! | `glzone_entrypoint_0` | [`ZoneSet::new`] |
//! | `glzone_entrypoint_1` | dropping the [`ZoneSet`] |
//! | `glzone_entrypoint_2` | [`ZoneSet::clear`] |
//! | `glzone_entrypoint_3` | [`ZoneSet::mark`] |
//! | `glzone_entrypoint_4` | [`ZoneSet::flag`] |
//! | `glzone_entrypoint_5` | [`locate_zone`], with [`ZoneList::locator`] |
//! | `glzone_entrypoint_6` | [`ZoneSet::any_active`] |
//!
//! # Equivalence decisions
//!
//! * **The lists are read from the model's bytes** ([`ZoneList::from_bytes`]):
//!   the boxes are ROM content (R-1.10). The flag byte of an entry is kept as
//!   a `bool` (the original only tests it for nonzero, and
//!   [`ZoneList::update_inside_flags`] overwrites it with 0 or 1).
//! * **The point is converted to `s16`** from `f32` through a truncation to
//!   `i32` that keeps the low 16 bits ([`float_to_short`] for the position,
//!   the same conversion for the scaled one). A value outside the `i32`
//!   range, an infinity or a NaN stops the console, and the port panics
//!   (R-4.5b). The conversion comes before the loop over the zones, so it
//!   also runs for a list without zones.
//! * **`dbzone_entrypoint_2` returns the test.** The C declares it `void`, but
//!   its last statement is the call of the point test, whose result is still
//!   in the return register, and `glzone_entrypoint_5` reads it through an
//!   `extern s32` declaration. The port returns it (category D of the
//!   report); the oracle compares the register.
//! * **`glzone_entrypoint_3` returns nothing.** The C declares an `s32` but
//!   has no `return`; no caller reads it.
//! * **The set keeps its original layout** (the count in byte 0, the flag of
//!   zone `n` in byte `n + 1`), because the callers disagree on the numbering:
//!   `glzone_entrypoint_3` and `glzone_entrypoint_4` index the byte array
//!   directly, so a caller that passes the 1-based zone number of
//!   [`locate_zone`] reaches the flag of that zone, and `glzone_entrypoint_6`
//!   takes 0-based ids and adds one. An index outside the array writes or
//!   reads past the block in the original; the port panics (category G,
//!   latent, in the report). Writing byte 0 (zone number 0) changes the count
//!   that [`ZoneSet::clear`] uses; the port keeps that.
//! * **A zone index past the list** (the test of a zone by index, the
//!   second argument of `dbzone_entrypoint_0`) reads whatever follows the list
//!   in the original; the port panics.
//! * **The lookup with hysteresis takes its two queries as a trait**
//!   ([`ZoneQueries`]), because the original asks the overlay `dbzone`
//!   through the loader; [`ZoneList::locator`] is the real pair.
//!
//! No caller in the game (decomp `dd255b2`): `glzone_entrypoint_1` (the
//! release of a set, which the game never calls: the map keeps its set).
//!
//! The findings are in `reports/porting/bt_render/model_zones.md`.

use bt_assets::model::ModelError;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{ShortVec3, Vec3, float_to_short};

/// The size of an entry of the zone section in the model.
const ZONE_ENTRY_SIZE: usize = 14;

/// The size of the header of the zone section: the count and a padding byte.
const ZONE_HEADER_SIZE: usize = 2;

/// One zone: a box in model space and the flag "the last point was inside".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone {
    /// The lower corner of the box (x, y, z).
    pub min: [i16; 3],
    /// The upper corner of the box (x, y, z).
    pub max: [i16; 3],
    /// Whether the point of the last [`ZoneList::update_inside_flags`] was
    /// inside.
    pub inside: bool,
}

impl Zone {
    /// Whether `point` is inside the box, borders included.
    #[doc(alias = "func_8080010C_dbzone")]
    pub fn contains(&self, point: [i16; 3]) -> bool {
        (0..3).all(|axis| (self.min[axis]..=self.max[axis]).contains(&point[axis]))
    }
}

/// The zone section of a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneList {
    zones: Vec<Zone>,
}

impl ZoneList {
    /// Reads the section from the bytes that start at it: a count byte, a
    /// padding byte, and then the entries (six big-endian halfwords for the
    /// box, a flag byte and a padding byte). The bytes may continue past the
    /// section.
    ///
    /// # Errors
    ///
    /// If the bytes end before the last entry does.
    pub fn from_bytes(bytes: &[u8]) -> Result<ZoneList, ModelError> {
        let too_short = |needed| ModelError::TooShort {
            needed,
            available: bytes.len(),
        };
        let count = usize::from(*bytes.first().ok_or(too_short(1))?);
        let end = ZONE_HEADER_SIZE + count * ZONE_ENTRY_SIZE;
        if bytes.len() < end {
            return Err(too_short(end));
        }
        let zones = bytes[ZONE_HEADER_SIZE..end]
            .chunks_exact(ZONE_ENTRY_SIZE)
            .map(|entry| {
                let halfword = |i: usize| i16::from_be_bytes([entry[2 * i], entry[2 * i + 1]]);
                Zone {
                    min: std::array::from_fn(halfword),
                    max: std::array::from_fn(|i| halfword(3 + i)),
                    inside: entry[12] != 0,
                }
            })
            .collect();
        Ok(ZoneList { zones })
    }

    /// The zones, in the file's order.
    pub fn zones(&self) -> &[Zone] {
        &self.zones
    }

    /// Whether any of the zones listed in `ids` has its inside flag set.
    ///
    /// # Panics
    ///
    /// If an id is not a zone of the list (the original reads past it).
    #[doc(alias = "dbzone_entrypoint_0")]
    pub fn any_inside(&self, ids: &[u8]) -> bool {
        ids.iter().any(|&id| self.zones[usize::from(id)].inside)
    }

    /// Sets the inside flag of every zone for a position: the position is
    /// moved into model space (the origin is subtracted, then the result is
    /// divided by `scale`, as a multiplication by its reciprocal), converted
    /// to `s16`, and tested against each box.
    ///
    /// # Panics
    ///
    /// If a component of the moved position is NaN, infinite or outside the
    /// `i32` range (a `scale` of 0 gives an infinity), where the console
    /// stops.
    #[doc(alias = "dbzone_entrypoint_1")]
    pub fn update_inside_flags(&mut self, position: &Vec3, scale: f32, origin: &Vec3) {
        let scale = 1.0 / scale;
        let point = [
            truncate_to_i32((position.x - origin.x) * scale) as i16,
            truncate_to_i32((position.y - origin.y) * scale) as i16,
            truncate_to_i32((position.z - origin.z) * scale) as i16,
        ];
        for zone in &mut self.zones {
            zone.inside = zone.contains(point);
        }
    }

    /// Whether the position is inside the zone `index`.
    ///
    /// # Panics
    ///
    /// If `index` is not a zone of the list (the original reads past the
    /// list, or before it for a negative index), or on the conversion as
    /// [`ZoneList::update_inside_flags`].
    #[doc(alias = "dbzone_entrypoint_2")]
    pub fn zone_contains(&self, position: &Vec3, index: i32) -> bool {
        let point = short_point(position);
        let index = usize::try_from(index).expect("a zone index is not negative");
        self.zones[index].contains(point)
    }

    /// The index of the first zone that contains the position.
    ///
    /// # Panics
    ///
    /// On the conversion of the position, as above.
    #[doc(alias = "dbzone_entrypoint_3")]
    pub fn first_zone_containing(&self, position: &Vec3) -> Option<usize> {
        let point = short_point(position);
        self.zones.iter().position(|zone| zone.contains(point))
    }

    /// The indices of all zones that contain the position, in order (the
    /// original writes them into a buffer without a limit and returns how
    /// many there are).
    ///
    /// # Panics
    ///
    /// On the conversion of the position, as above (before the iterator is
    /// returned).
    #[doc(alias = "dbzone_entrypoint_4")]
    pub fn zones_containing(&self, position: &Vec3) -> impl Iterator<Item = u8> + '_ {
        let point = short_point(position);
        // A zone index fits a byte: the count of the section is one.
        (0u8..)
            .zip(&self.zones)
            .filter(move |(_, zone)| zone.contains(point))
            .map(|(index, _)| index)
    }

    /// The two queries of [`locate_zone`] on this list and a position.
    pub fn locator<'a>(&'a self, position: &'a Vec3) -> ListLocator<'a> {
        ListLocator {
            list: self,
            position,
        }
    }
}

/// The position as a point of `s16` (`func_800EE940`).
fn short_point(position: &Vec3) -> [i16; 3] {
    let mut point = ShortVec3::default();
    float_to_short(&mut point, position);
    [point.x, point.y, point.z]
}

/// The two questions the lookup of a zone asks the zone section.
pub trait ZoneQueries {
    /// Whether the position is inside the zone with this 0-based index: the
    /// original's `dbzone_entrypoint_2`, [`ZoneList::zone_contains`].
    fn zone_contains(&mut self, index: i32) -> bool;

    /// The 0-based index of the first zone that contains the position (the
    /// original returns -1 for none): the original's `dbzone_entrypoint_3`,
    /// [`ZoneList::first_zone_containing`].
    fn first_zone_containing(&mut self) -> Option<usize>;
}

/// A [`ZoneList`] and a position as [`ZoneQueries`].
#[derive(Debug, Clone, Copy)]
pub struct ListLocator<'a> {
    list: &'a ZoneList,
    position: &'a Vec3,
}

impl ZoneQueries for ListLocator<'_> {
    fn zone_contains(&mut self, index: i32) -> bool {
        self.list.zone_contains(self.position, index)
    }

    fn first_zone_containing(&mut self) -> Option<usize> {
        self.list.first_zone_containing(self.position)
    }
}

/// The zone (1-based, 0 for none) that contains a position, with
/// hysteresis: while the position is still inside the zone `previous` (also
/// 1-based, 0 for none), that zone is kept; otherwise the first zone that
/// contains it is the answer.
///
/// # Panics
///
/// As the queries do.
#[doc(alias = "glzone_entrypoint_5")]
pub fn locate_zone(queries: &mut impl ZoneQueries, previous: i32) -> i32 {
    if previous != 0 && queries.zone_contains(previous.wrapping_sub(1)) {
        return previous;
    }
    queries.first_zone_containing().map_or(0, |index| {
        i32::try_from(index).expect("a zone index fits a byte") + 1
    })
}

/// The set of the zones that are active this frame: the zone count in byte
/// 0, then one flag byte per zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneSet {
    bytes: Vec<u8>,
}

impl ZoneSet {
    /// A set with every flag clear, for `zone_count` zones (the first byte
    /// of the model's zone section).
    #[doc(alias = "glzone_entrypoint_0")]
    pub fn new(zone_count: u8) -> ZoneSet {
        let mut bytes = vec![0; usize::from(zone_count) + 1];
        bytes[0] = zone_count;
        ZoneSet { bytes }
    }

    /// A set read back from its bytes (the count, then the flags).
    ///
    /// # Panics
    ///
    /// If `bytes` is empty.
    pub fn from_bytes(bytes: &[u8]) -> ZoneSet {
        assert!(!bytes.is_empty(), "a zone set holds at least its count");
        ZoneSet {
            bytes: bytes.to_vec(),
        }
    }

    /// The bytes of the set: the count, then the flags.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Clears the flags of the zones that the count in byte 0 names.
    ///
    /// # Panics
    ///
    /// If byte 0 names more zones than the set holds (it was overwritten by
    /// [`ZoneSet::mark`] with the zone number 0); the original clears the
    /// bytes behind the block.
    #[doc(alias = "glzone_entrypoint_2")]
    pub fn clear(&mut self) {
        let end = usize::from(self.bytes[0]) + 1;
        self.bytes[1..end].fill(0);
    }

    /// Sets the byte `zone` to 1: the flag of the zone with this 1-based
    /// number (byte 0, the count, for the number 0).
    ///
    /// # Panics
    ///
    /// If `zone` is past the set (the original writes behind the block).
    #[doc(alias = "glzone_entrypoint_3")]
    pub fn mark(&mut self, zone: usize) {
        self.bytes[zone] = 1;
    }

    /// The byte `zone`: the flag of the zone with this 1-based number.
    ///
    /// # Panics
    ///
    /// If `zone` is past the set (the original reads behind the block).
    #[doc(alias = "glzone_entrypoint_4")]
    pub fn flag(&self, zone: usize) -> u8 {
        self.bytes[zone]
    }

    /// Whether any of the zones listed in `ids` (0-based) is active.
    ///
    /// # Panics
    ///
    /// If an id is not a zone of the set (the original reads behind the
    /// block).
    #[doc(alias = "glzone_entrypoint_6")]
    pub fn any_active(&self, ids: &[u8]) -> bool {
        ids.iter().any(|&id| self.bytes[usize::from(id) + 1] != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(bounds: [i16; 6], flag: u8) -> Vec<u8> {
        let mut bytes: Vec<u8> = bounds.iter().flat_map(|b| b.to_be_bytes()).collect();
        bytes.extend([flag, 0]);
        bytes
    }

    fn list() -> ZoneList {
        let mut bytes = vec![2, 0];
        bytes.extend(entry([0, 0, 0, 10, 10, 10], 0));
        bytes.extend(entry([5, 5, 5, 20, 20, 20], 7));
        ZoneList::from_bytes(&bytes).unwrap()
    }

    #[test]
    fn reads_the_section() {
        let list = list();
        assert_eq!(list.zones().len(), 2);
        assert!(!list.zones()[0].inside);
        assert!(list.zones()[1].inside);
        assert!(ZoneList::from_bytes(&[2, 0, 1]).is_err());
        assert!(ZoneList::from_bytes(&[]).is_err());
    }

    #[test]
    fn point_test_includes_the_borders() {
        let zone = list().zones()[0];
        assert!(zone.contains([0, 10, 5]));
        assert!(!zone.contains([11, 5, 5]));
        assert!(!zone.contains([5, -1, 5]));
    }

    #[test]
    fn first_and_all_zones() {
        let list = list();
        let position = Vec3::new(7.0, 7.0, 7.0);
        assert_eq!(list.first_zone_containing(&position), Some(0));
        assert_eq!(list.zones_containing(&position).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(list.first_zone_containing(&Vec3::new(30.0, 0.0, 0.0)), None);
    }

    #[test]
    fn flags_follow_the_scaled_position() {
        let mut list = list();
        list.update_inside_flags(&Vec3::new(14.0, 14.0, 14.0), 2.0, &Vec3::new(0.0, 0.0, 0.0));
        assert!(list.zones()[0].inside);
        assert!(list.zones()[1].inside);
        list.update_inside_flags(&Vec3::new(2.0, 2.0, 2.0), 1.0, &Vec3::ZERO);
        assert!(list.zones()[0].inside);
        assert!(!list.zones()[1].inside);
        assert!(list.any_inside(&[0]));
        assert!(!list.any_inside(&[1]));
    }

    #[test]
    fn lookup_keeps_the_previous_zone() {
        let list = list();
        let position = Vec3::new(7.0, 7.0, 7.0);
        assert_eq!(locate_zone(&mut list.locator(&position), 2), 2);
        assert_eq!(locate_zone(&mut list.locator(&position), 0), 1);
        let outside = Vec3::new(100.0, 0.0, 0.0);
        assert_eq!(locate_zone(&mut list.locator(&outside), 1), 0);
    }

    #[test]
    fn set_marks_and_clears() {
        let mut set = ZoneSet::new(3);
        assert_eq!(set.as_bytes(), &[3, 0, 0, 0]);
        set.mark(2);
        assert_eq!(set.flag(2), 1);
        assert!(set.any_active(&[1]));
        assert!(!set.any_active(&[0, 2]));
        set.clear();
        assert_eq!(set.as_bytes(), &[3, 0, 0, 0]);
    }
}
