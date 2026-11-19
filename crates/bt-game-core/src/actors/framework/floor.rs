//! The floor records (`core2/1EDDC40.c`): what an actor knows of the floor
//! below it, for its tint and its shadow. Wave 4a, group 1
//! (`rotation_flags_floor.md`, T5 and T6). Step K0-D declares the records and
//! the pool.
//!
//! Step K0-g1 ports `func_801043D8` ([`FloorRecords::of_actor`]),
//! `func_80104410` ([`FloorRecords::of_actor_or_spare`]), `func_80104460`
//! ([`acquire_floor`]), `func_80104504` ([`release_floor`]), the record's
//! normal and vertices (`func_8010486C`, `func_801048E4`, `func_80104958`)
//! and the colour helpers `func_80104D80` ([`brightened`]), `func_80104E24`
//! ([`clamped`]) and `func_80105390` ([`grey`], which is also
//! `func_80800450_subaddiefade`: the two bodies are identical). The rest of
//! the TU is later steps'.
//!
//! - **\[E\]** The original keeps the free-list link of a slot in the first
//!   two bytes of its element, which are the first two bytes of the record's
//!   packed normal while the slot is in use. The port keeps the link beside
//!   the record ([`FreeListPool`]), so a slot that was just taken keeps its
//!   old packed normal where the original has the stale link. Nothing reads
//!   the packed normal of a record that is not valid, and every writer of a
//!   normal stores all three bytes before it marks the record valid.
//! - **\[A\]** The original reads and writes beyond its pool for an id that
//!   is not in it, and through the NULL pointer before the pool exists; the
//!   port panics.
//! - **\[E\]** The functions that take a colour in place (`func_80104D80`,
//!   `func_80104E24`, `func_80105390`) return the new colour. A float-to-int
//!   conversion that stops the console would leave the components before it
//!   stored; the callers pass colours of 0 to 255 (the tint's bytes and the
//!   floor's vertex colours), where nothing stops.

use super::array::{Actor, ActorIndex};
use super::components::FloorRecordId;
use super::world::Framework;
use bt_core::collections::FreeListPool;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{ShortVec3, Vec3, clear_short, float_to_short};

/// The stop of an id beyond the pool.
///
/// # Panics
///
/// If the id names a slot the pool does not have ("floor record N lies beyond
/// the pool"): the original reads behind its block.
fn check_in_pool(id: FloorRecordId, slots: usize) {
    assert!(
        usize::from(id.0.get()) < slots,
        "floor record {} lies beyond the pool of {slots} slots",
        id.0.get()
    );
}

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
/// [`FloorRecordId`]s into the pool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FloorRecords {
    /// The pool of records; `None` before `init` and after `free` (the
    /// original's NULL pointer).
    pub pool: Option<FreeListPool<FloorRecord>>,
    /// The record of an actor without one.
    pub spare: FloorRecord,
}

impl FloorRecord {
    /// Packs a unit normal into the record as signed bytes, each component
    /// times 127 and truncated.
    ///
    /// # Panics
    ///
    /// If a component times 127 does not fit an `i32` (the console stops
    /// there); the components before it are stored.
    #[doc(alias = "func_8010486C")]
    pub fn set_normal(&mut self, normal: &Vec3) {
        // The byte keeps the low 8 bits of the converted int (R-4.5b: the
        // conversion is truncate_to_i32).
        self.packed_normal[0] = truncate_to_i32(normal.x * 127.0) as i8; // lint: allow(float-as-int) int to byte
        self.packed_normal[1] = truncate_to_i32(normal.y * 127.0) as i8; // lint: allow(float-as-int) int to byte
        self.packed_normal[2] = truncate_to_i32(normal.z * 127.0) as i8; // lint: allow(float-as-int) int to byte
    }

    /// The record's normal back as floats: each packed byte times 1/127
    /// (`0.007874015`).
    #[doc(alias = "func_801048E4")]
    pub fn normal(&self) -> Vec3 {
        const ONE_OVER_127: f32 = 0.007_874_015;
        Vec3 {
            x: f32::from(self.packed_normal[0]) * ONE_OVER_127,
            y: f32::from(self.packed_normal[1]) * ONE_OVER_127,
            z: f32::from(self.packed_normal[2]) * ONE_OVER_127,
        }
    }

    /// Stores the three vertices of the floor triangle in whole units, each
    /// component truncated. The original asks `last_hit_vertices`
    /// (`func_800AAD28`) first; the callers of the port do (the plan's F4).
    ///
    /// # Panics
    ///
    /// If a component does not fit an `i16` after the truncation (the console
    /// stops at a value outside the `i32` range); the components before it are
    /// stored.
    #[doc(alias = "func_80104958")]
    pub fn set_vertices(&mut self, vertices: &[Vec3; 3]) {
        for (stored, vertex) in self.vertices.iter_mut().zip(vertices) {
            float_to_short(stored, vertex);
        }
    }
}

impl FloorRecords {
    /// The floor record of an actor; `None` when the actor has none.
    ///
    /// # Panics
    ///
    /// If the actor has a record and the pool does not exist or does not hold
    /// the id.
    #[doc(alias = "func_801043D8")]
    pub fn of_actor(&self, actor: &Actor) -> Option<&FloorRecord> {
        let id = actor.floor?;
        let pool = self.pool.as_ref().expect("the floor pool exists");
        check_in_pool(id, pool.slots.len());
        Some(pool.at(i32::from(id.0.get())))
    }

    /// The floor record of an actor, to change it.
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    pub fn of_actor_mut(&mut self, actor: &Actor) -> Option<&mut FloorRecord> {
        let id = actor.floor?;
        let pool = self.pool.as_mut().expect("the floor pool exists");
        check_in_pool(id, pool.slots.len());
        Some(pool.at_mut(i32::from(id.0.get())))
    }

    /// The floor record of an actor, or the spare record for an actor
    /// without one. The spare is made invalid, untinted and without flags
    /// first (its other fields keep what the last user left: they survive
    /// between calls).
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_80104410")]
    pub fn of_actor_or_spare(&mut self, actor: &Actor) -> &mut FloorRecord {
        let Some(id) = actor.floor else {
            self.spare.valid = false;
            self.spare.collision_flags = 0;
            self.spare.tinted = false;
            return &mut self.spare;
        };
        let pool = self.pool.as_mut().expect("the floor pool exists");
        check_in_pool(id, pool.slots.len());
        pool.at_mut(i32::from(id.0.get()))
    }
}

/// Gives an actor a floor record from the pool (which grows if it is full):
/// the record is invalid and untinted, has no flags, its vertices are zero
/// and its colours white. The record keeps the height and normal of the
/// slot's last user.
///
/// # Panics
///
/// If the pool does not exist (the original reads through the NULL pointer).
#[doc(alias = "func_80104460")]
pub fn acquire_floor(framework: &mut Framework, actor: ActorIndex) {
    let pool = framework
        .floors
        .pool
        .as_mut()
        .expect("the floor pool exists");
    let (index, record) = pool.take_slot();
    framework.actors.get_mut(actor).floor = FloorRecordId::from_raw(index as u16);
    record.valid = false;
    record.collision_flags = 0;
    record.tinted = false;
    for (vertex, colour) in record.vertices.iter_mut().zip(&mut record.colours) {
        clear_short(vertex);
        *colour = [0xFF; 4];
    }
}

/// Gives an actor's floor record back to the pool, if it has one.
///
/// # Panics
///
/// If the actor has a record and the pool does not exist.
#[doc(alias = "func_80104504")]
pub fn release_floor(framework: &mut Framework, actor: ActorIndex) {
    let this = framework.actors.get_mut(actor);
    if let Some(id) = this.floor {
        let pool = framework
            .floors
            .pool
            .as_mut()
            .expect("the floor pool exists");
        check_in_pool(id, pool.slots.len());
        pool.erase(i32::from(id.0.get()));
        this.floor = None;
    }
}

/// Brightens a colour towards white by `amount` over 256: each component
/// times `1 - amount / 256`, plus `amount`, truncated.
///
/// # Panics
///
/// If a component does not fit an `i32` after the scaling (the console stops
/// there).
#[doc(alias = "func_80104D80")]
pub fn brightened(colour: IntRgb, amount: i32) -> IntRgb {
    let scale = 1.0 - amount as f32 * 0.003_906_25;
    let amount = amount as f32;
    IntRgb {
        r: truncate_to_i32(colour.r as f32 * scale + amount),
        g: truncate_to_i32(colour.g as f32 * scale + amount),
        b: truncate_to_i32(colour.b as f32 * scale + amount),
    }
}

/// Clamps each component of a colour to 0 to 255.
#[doc(alias = "func_80104E24")]
pub fn clamped(colour: IntRgb) -> IntRgb {
    let clamp = |value: i32| {
        if value < 0 {
            0
        } else if value >= 0x100 {
            0xFF
        } else {
            value
        }
    };
    IntRgb {
        r: clamp(colour.r),
        g: clamp(colour.g),
        b: clamp(colour.b),
    }
}

/// The grey of a colour: its three components added (with the wrap of an
/// `int`), divided by 3 as a float and truncated, in every component.
#[doc(alias = "func_80105390")]
#[doc(alias = "func_80800450_subaddiefade")]
pub fn grey(colour: IntRgb) -> IntRgb {
    let sum = colour.r.wrapping_add(colour.g).wrapping_add(colour.b);
    let average = truncate_to_i32(sum as f32 / 3.0);
    IntRgb {
        r: average,
        g: average,
        b: average,
    }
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

    fn record_pool(capacity: usize) -> FloorRecords {
        FloorRecords {
            pool: Some(FreeListPool::new(capacity as i32)),
            spare: FloorRecord::default(),
        }
    }

    fn actor_with_floor(id: u16) -> Actor {
        Actor {
            floor: FloorRecordId::from_raw(id),
            ..Actor::default()
        }
    }

    #[test]
    fn an_actor_without_a_record_gets_the_reset_spare() {
        let mut records = record_pool(2);
        records.spare = FloorRecord {
            packed_normal: [1, 2, 3],
            valid: true,
            height: 77,
            collision_flags: 0xFFFF_FFFF,
            tinted: true,
            ..FloorRecord::default()
        };
        let actor = Actor::default();
        assert!(records.of_actor(&actor).is_none());
        let spare = *records.of_actor_or_spare(&actor);
        // Three fields are reset; the others stay.
        assert!(!spare.valid && !spare.tinted && spare.collision_flags == 0);
        assert_eq!((spare.packed_normal, spare.height), ([1, 2, 3], 77));
        assert_eq!(records.spare, spare);
    }

    #[test]
    fn an_actor_with_a_record_reads_its_slot() {
        let mut records = record_pool(3);
        records.pool.as_mut().unwrap().at_mut(2).height = 9;
        let actor = actor_with_floor(2);
        assert_eq!(records.of_actor(&actor).map(|r| r.height), Some(9));
        assert_eq!(records.of_actor_or_spare(&actor).height, 9);
        records.of_actor_mut(&actor).unwrap().height = 5;
        assert_eq!(records.pool.as_ref().unwrap().at(2).height, 5);
    }

    #[test]
    #[should_panic(expected = "the floor pool exists")]
    fn a_record_without_a_pool_stops() {
        let records = FloorRecords::default();
        let _ = records.of_actor(&actor_with_floor(1));
    }

    #[test]
    #[should_panic(expected = "floor record 9 lies beyond the pool of 3 slots")]
    fn a_record_beyond_the_pool_stops() {
        let records = record_pool(2);
        let _ = records.of_actor(&actor_with_floor(9));
    }

    #[test]
    fn a_taken_record_is_reset_and_keeps_the_height_and_the_normal() {
        let mut framework = Framework {
            floors: record_pool(2),
            ..Framework::default()
        };
        framework.actors.init();
        let actor = framework.actors.push();
        {
            let pool = framework.floors.pool.as_mut().unwrap();
            let slot = pool.at_mut(1);
            *slot = FloorRecord {
                packed_normal: [4, 5, 6],
                valid: true,
                vertices: [ShortVec3 { x: 1, y: 2, z: 3 }; 3],
                height: 40,
                colours: [[1, 2, 3, 4]; 3],
                collision_flags: 0x20_0000,
                tinted: true,
            };
        }
        acquire_floor(&mut framework, actor);
        let id = framework.actors.get(actor).floor.expect("a record");
        assert_eq!(id.0.get(), 1);
        let record = framework.floors.pool.as_ref().unwrap().at(1);
        assert!(!record.valid && !record.tinted && record.collision_flags == 0);
        assert_eq!(record.vertices, [ShortVec3::default(); 3]);
        assert_eq!(record.colours, [[0xFF; 4]; 3]);
        assert_eq!((record.packed_normal, record.height), ([4, 5, 6], 40));
        // The release gives the slot back; the next acquire takes it again.
        release_floor(&mut framework, actor);
        assert!(framework.actors.get(actor).floor.is_none());
        release_floor(&mut framework, actor);
        acquire_floor(&mut framework, actor);
        assert_eq!(
            framework.actors.get(actor).floor.map(|i| i.0.get()),
            Some(1)
        );
    }

    #[test]
    fn the_pool_grows_by_ten_when_it_is_full() {
        let mut framework = Framework {
            floors: record_pool(1),
            ..Framework::default()
        };
        framework.actors.init();
        let first = framework.actors.push();
        let second = framework.actors.push();
        acquire_floor(&mut framework, first);
        assert_eq!(framework.floors.pool.as_ref().unwrap().capacity(), 2);
        acquire_floor(&mut framework, second);
        assert_eq!(framework.floors.pool.as_ref().unwrap().capacity(), 12);
        assert_eq!(
            framework.actors.get(second).floor.map(|i| i.0.get()),
            Some(2)
        );
    }

    #[test]
    #[should_panic(expected = "the floor pool exists")]
    fn acquiring_without_a_pool_stops() {
        let mut framework = Framework::default();
        framework.actors.init();
        let actor = framework.actors.push();
        acquire_floor(&mut framework, actor);
    }

    #[test]
    fn the_normal_is_packed_times_127_and_unpacked_by_the_reciprocal() {
        let mut record = FloorRecord::default();
        record.set_normal(&Vec3 {
            x: 1.0,
            y: -1.0,
            z: 0.5,
        });
        assert_eq!(record.packed_normal, [127, -127, 63]);
        let normal = record.normal();
        assert_eq!(normal.x, 127.0 * 0.007_874_015);
        // The low byte of the converted value: 3 * 127 wraps.
        record.set_normal(&Vec3 {
            x: 3.0,
            y: 0.0,
            z: -3.0,
        });
        assert_eq!(record.packed_normal, [(381i32) as i8, 0, (-381i32) as i8]);
    }

    #[test]
    fn a_stop_in_the_second_component_keeps_the_first_byte() {
        let mut record = FloorRecord::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            record.set_normal(&Vec3 {
                x: 1.0,
                y: 1.0e10,
                z: 1.0,
            });
        }));
        assert!(result.is_err());
        assert_eq!(record.packed_normal, [127, 0, 0]);
    }

    #[test]
    fn the_vertices_are_truncated_to_whole_units() {
        let mut record = FloorRecord::default();
        let v = |x, y, z| Vec3 { x, y, z };
        record.set_vertices(&[
            v(1.9, -1.9, 0.0),
            v(32767.5, -32768.5, 70000.0),
            v(3.0, 4.0, 5.0),
        ]);
        assert_eq!(record.vertices[0], ShortVec3 { x: 1, y: -1, z: 0 });
        assert_eq!(
            record.vertices[1],
            ShortVec3 {
                x: 32767,
                y: -32768,
                z: 70000i32 as i16
            }
        );
    }

    #[test]
    fn the_colours_brighten_clamp_and_grey() {
        let colour = IntRgb::new(0, 100, 255);
        // amount 0: the scale is 1 and nothing is added.
        assert_eq!(brightened(colour, 0), colour);
        assert_eq!(brightened(colour, 256), IntRgb::new(256, 256, 256));
        assert_eq!(
            brightened(IntRgb::new(100, 100, 100), 40),
            IntRgb::new(124, 124, 124)
        );
        assert_eq!(
            clamped(IntRgb::new(-1, 0x100, 0xFF)),
            IntRgb::new(0, 0xFF, 0xFF)
        );
        assert_eq!(clamped(IntRgb::new(5, 255, 256)), IntRgb::new(5, 255, 255));
        assert_eq!(grey(IntRgb::new(1, 1, 2)), IntRgb::new(1, 1, 1));
        assert_eq!(grey(IntRgb::new(255, 255, 255)), IntRgb::new(255, 255, 255));
        // The sum wraps as an int.
        assert_eq!(
            grey(IntRgb::new(i32::MAX, 1, 0)),
            IntRgb::new(-715_827_904, -715_827_904, -715_827_904)
        );
    }
}
