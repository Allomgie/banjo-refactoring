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
//! the TU is later steps'. Step K1 ports `func_80104544`
//! ([`FloorRecords::has_valid`]), `func_80104580` ([`invalidate_floor`]),
//! `func_801049B4` ([`FloorRecord::colour_at`]), `func_801045AC`
//! ([`store_floor_hit`]), `func_80104668` ([`floor_placement`]),
//! `func_8010518C` ([`floor_collision_flags`]) and the three probes
//! `func_80104E78` ([`probe_floor`]), `func_80104F2C` ([`probe_floor_if`])
//! and `func_80105010` ([`probe_floor_ahead`]). Step R-g1 ports the rest:
//! `func_80104350` ([`FloorRecords::init`]), `func_80104378`
//! ([`FloorRecords::free`]), `func_8010473C` ([`floor_height`]),
//! `func_80104780` ([`update_floor_tint`]), `func_80105138`
//! ([`floor_height_near`]) and `func_801051C8` ([`floor_normal`]).
//! `func_801043A0`, which defragments the pool, is dropped (D-20: nothing
//! in the port moves).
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
use super::kit::fade::{set_tint, set_tint_components};
use super::world::{ActorWorld, CollisionWorld, Framework, SpatialWorld};
use crate::world::spatial::SurfaceFlags;
use bt_core::collections::FreeListPool;
use bt_core::math::angle::{slope_pitch_and_roll, yaw_and_tilt_of_vector};
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign_xz_direction, clear_short, cross, dot, float_to_short, length,
    short_to_float, subtract,
};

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
    /// Makes the pool of floor records: room for [`FLOOR_RECORD_ROOM`]
    /// records, growing when it is full.
    #[doc(alias = "func_80104350")]
    pub fn init(&mut self) {
        self.pool = Some(FreeListPool::new(FLOOR_RECORD_ROOM));
    }

    /// Frees the pool of floor records. The actors' ids are not touched (the
    /// original does not either); freeing no pool passes the NULL pointer on
    /// to the heap's free, which the port takes as nothing to do (\[A\]).
    #[doc(alias = "func_80104378")]
    pub fn free(&mut self) {
        if let Some(pool) = self.pool.take() {
            pool.free();
        }
    }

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
#[doc(alias = "func_80103938")]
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

/// The collision flag of a floor that is lit white (the tint is not taken
/// from its vertices).
pub const FLOOR_WHITE: u32 = 0x20_0000;
/// The collision flag of a floor whose tint is grey.
pub const FLOOR_GREY: u32 = 0x400_0000;
/// The collision flags that keep the floor's own colour: white or grey.
pub const FLOOR_KEEPS_COLOUR: u32 = FLOOR_WHITE | FLOOR_GREY;
/// The collision flag of a floor that no actor is placed on.
pub const FLOOR_NO_PLACEMENT: u32 = 0x8000;

impl FloorRecord {
    /// The colour of the floor at a position over the triangle: white for
    /// the white flag; the colour of the vertices if all three are the same;
    /// else the colour interpolated from the vertices' (the position
    /// projected onto the edge from the second to the third vertex, then
    /// towards the first); grey for the grey flag. Each interpolated component
    /// is truncated to an integer.
    ///
    /// The divisions are guarded: a denominator of exactly 0 becomes 0.1,
    /// and the lengths they divide by get 0.01 added.
    ///
    /// # Panics
    ///
    /// If an interpolated component does not fit an `i32` (the console stops
    /// there); the vertices and the position are finite in the game.
    #[doc(alias = "func_801049B4")]
    pub fn colour_at(&self, position: &Vec3) -> IntRgb {
        let mut colour = IntRgb::default();
        self.colour_at_into(position, &mut colour);
        colour
    }

    /// As [`colour_at`](Self::colour_at), with the result written through an
    /// output, component by component as the original does: a conversion that
    /// stops leaves the components stored before it (the oracle compares them;
    /// no caller of the port sees them, a stop ends the program).
    pub fn colour_at_into(&self, position: &Vec3, out: &mut IntRgb) {
        if self.collision_flags & FLOOR_WHITE != 0 {
            *out = IntRgb {
                r: 255,
                g: 255,
                b: 255,
            };
            return;
        }
        let vertex_colours = self.vertex_colours();
        if vertex_colours[0] == vertex_colours[1] && vertex_colours[0] == vertex_colours[2] {
            *out = vertex_colours[0];
            return;
        }
        let mut vertices = [Vec3::ZERO; 3];
        for (vertex, stored) in vertices.iter_mut().zip(&self.vertices) {
            short_to_float(vertex, stored);
        }
        interpolate(&vertices, &vertex_colours, position, out);
        if self.collision_flags & FLOOR_GREY != 0 {
            *out = grey(*out);
        }
    }

    /// The three vertex colours as integers (the red, green and blue of
    /// each; the fourth byte is not read).
    fn vertex_colours(&self) -> [IntRgb; 3] {
        self.colours.map(|c| IntRgb {
            r: i32::from(c[0]),
            g: i32::from(c[1]),
            b: i32::from(c[2]),
        })
    }
}

/// The colour at a position over a triangle with different vertex colours
/// (the geometry of [`FloorRecord::colour_at`]).
fn interpolate(vertices: &[Vec3; 3], colours: &[IntRgb; 3], position: &Vec3, out: &mut IntRgb) {
    let mut from_first = Vec3::ZERO;
    let mut first_from_second = Vec3::ZERO;
    let mut second_from_first = Vec3::ZERO;
    let mut third_from_first = Vec3::ZERO;
    let mut third_from_second = Vec3::ZERO;
    subtract(&mut from_first, position, &vertices[0]);
    subtract(&mut first_from_second, &vertices[0], &vertices[1]);
    subtract(&mut second_from_first, &vertices[1], &vertices[0]);
    subtract(&mut third_from_first, &vertices[2], &vertices[0]);
    subtract(&mut third_from_second, &vertices[2], &vertices[1]);
    let mut normal = Vec3::ZERO;
    let mut perpendicular = Vec3::ZERO;
    cross(&mut normal, &second_from_first, &third_from_first);
    cross(&mut perpendicular, &third_from_second, &normal);
    let mut denominator = dot(&from_first, &perpendicular);
    if denominator == 0.0 {
        denominator = 0.1;
    }
    let along = -dot(&first_from_second, &perpendicular) / denominator;
    let edge_point = Vec3 {
        x: vertices[0].x + from_first.x * along,
        y: 0.0,
        z: vertices[0].z + from_first.z * along,
    };
    let mut segment = Vec3::ZERO;
    subtract(&mut segment, &edge_point, &vertices[1]);
    let mut ratio = length(&segment) / (length(&perpendicular) + 0.01);
    let channel = |colour: &IntRgb, other: &IntRgb, index: usize| -> (f32, f32) {
        let pick = |c: &IntRgb| [c.r, c.g, c.b][index];
        (pick(colour) as f32, (pick(other) - pick(colour)) as f32)
    };
    for index in 0..3 {
        let (base, difference) = channel(&colours[1], &colours[2], index);
        set_component(out, index, truncate_to_i32(base + difference * ratio));
    }
    subtract(&mut segment, &edge_point, &vertices[0]);
    ratio = 1.0 - length(&from_first) / (length(&segment) + 0.01);
    let first = [colours[0].r, colours[0].g, colours[0].b];
    for (index, first) in first.into_iter().enumerate() {
        let current = component(out, index);
        set_component(
            out,
            index,
            truncate_to_i32(current as f32 + (first - current) as f32 * ratio),
        );
    }
}

/// A component of a colour by index (0 red, 1 green, 2 blue).
fn component(colour: &IntRgb, index: usize) -> i32 {
    [colour.r, colour.g, colour.b][index]
}

/// Sets a component of a colour by index.
fn set_component(colour: &mut IntRgb, index: usize, value: i32) {
    match index {
        0 => colour.r = value,
        1 => colour.g = value,
        _ => colour.b = value,
    }
}

impl FloorRecords {
    /// Whether the actor has a floor record that holds a floor.
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_80104544")]
    pub fn has_valid(&self, actor: &Actor) -> bool {
        self.of_actor(actor).is_some_and(|record| record.valid)
    }
}

/// Marks the actor's floor record as holding no floor; an actor without a
/// record is left as it is.
///
/// # Panics
///
/// If the actor has a record and the pool does not exist or does not hold
/// the id.
#[doc(alias = "func_80104580")]
pub fn invalidate_floor(framework: &mut Framework, actor: ActorIndex) {
    if let Some(record) = framework.floors.of_actor_mut(framework.actors.get(actor)) {
        record.valid = false;
    }
}

/// The collision flags of the floor the actor's record holds; 0 without a
/// valid record.
///
/// # Panics
///
/// As [`FloorRecords::of_actor`].
#[doc(alias = "func_8010518C")]
pub fn floor_collision_flags(framework: &Framework, actor: ActorIndex) -> u32 {
    let this = framework.actors.get(actor);
    if !framework.floors.has_valid(this) {
        return 0;
    }
    framework
        .floors
        .of_actor(this)
        .map_or(0, |record| record.collision_flags)
}

/// The height of the floor under an actor, from its floor record (whole
/// units, the record's `height`). The original can hand out the record's
/// normal as well; callers that want it ask [`FloorRecord::normal`].
///
/// # Panics
///
/// If the actor has no floor record ("floor_height: the actor has no floor
/// record": the original reads through the NULL pointer), and as
/// [`FloorRecords::of_actor`].
#[doc(alias = "func_8010473C")]
pub fn floor_height(framework: &Framework, actor: ActorIndex) -> f32 {
    let record = framework
        .floors
        .of_actor(framework.actors.get(actor))
        .expect("floor_height: the actor has no floor record");
    f32::from(record.height)
}

/// The normal of the floor under an actor, from its floor record; `None`
/// without a valid record (the original then writes the up vector (0, 1, 0)
/// into the output and answers 0).
///
/// # Panics
///
/// As [`FloorRecords::of_actor`].
#[doc(alias = "func_801051C8")]
pub fn floor_normal(framework: &Framework, actor: ActorIndex) -> Option<Vec3> {
    let this = framework.actors.get(actor);
    if !framework.floors.has_valid(this) {
        return None;
    }
    framework.floors.of_actor(this).map(FloorRecord::normal)
}

/// Moves the actor's tint a quarter of the way to the tint of the floor
/// under it: for an actor that is tinted (presentation bit 1), whose marker
/// is not fixed (behaviour bit 5) and whose floor record is valid, the floor's
/// colour at the actor's position, brightened and clamped, and greyed for an
/// actor with the grey tint (territory bit 2) on a floor that does not keep
/// its colour ([`FLOOR_KEEPS_COLOUR`]). Each component of the actor's tint
/// becomes the old one times three plus the new, shifted right by two.
///
/// # Panics
///
/// If the actor meets the conditions and has no floor record ("update_floor_tint:
/// a tinted actor has no floor record": the original reads through the NULL
/// pointer); the colour's conversions stop before any component is stored.
/// As [`FloorRecords::of_actor`].
#[doc(alias = "func_80104780")]
pub fn update_floor_tint(framework: &mut Framework, actor: ActorIndex) {
    let this = framework.actors.get(actor);
    // The record is fetched first, as the original does: an id beyond the
    // pool stops here, an actor without a record only when it is read.
    let record = framework.floors.of_actor(this);
    if !this.presentation.is_tinted() || this.behaviour.marker_fixed() {
        return;
    }
    let record = record.expect("update_floor_tint: a tinted actor has no floor record");
    if !record.valid {
        return;
    }
    let mut floor = floor_tint(record.colour_at(&this.position));
    if this.territory.grey_tint() && record.collision_flags & FLOOR_KEEPS_COLOUR == 0 {
        floor = grey(floor);
    }
    let tint = &mut framework.actors.get_mut(actor).tint;
    // Each sum is at most (3 * 255 + 255) >> 2: it fits the byte.
    tint.r = ((i32::from(tint.r) * 3 + floor.r) >> 2) as u8;
    tint.g = ((i32::from(tint.g) * 3 + floor.g) >> 2) as u8;
    tint.b = ((i32::from(tint.b) * 3 + floor.b) >> 2) as u8;
}

/// Asks the map for the height of the floor around a position (the actor's
/// own without one), searching from `above` to `below` relative to it, with
/// the actor's collision filter: the height on a hit, `None` on a miss.
///
/// \[E\] The original stores the height through an output pointer, which a
/// miss leaves as it is. The C declares no result; the machine code passes
/// the collision query's result on (its callers in `ch/factory/robot.c` test
/// it).
#[doc(alias = "func_80105138")]
pub fn floor_height_near<W>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
    above: f32,
    below: f32,
) -> Option<f32>
where
    W: ActorWorld + CollisionWorld,
{
    let this = world.actors().get(actor);
    let filter = SurfaceFlags(this.collision_filter);
    let position = position.copied().unwrap_or(this.position);
    world.floor_height_between(&position, above, below, filter)
}

/// Where an actor is placed on the floor of its record: the point with the
/// floor's height, the height above it, and the floor's tilt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloorPlacement {
    /// The point, moved down to the record's height (y).
    pub position: Vec3,
    /// The floor's tilt and yaw (x and y) and 0 (z), as the slope's split of
    /// the normal gives them (the original's first output is the tilt).
    pub rotation: Vec3,
    /// How far the point is above the floor (0 at the least).
    pub height_above: f32,
}

/// The placement of an actor over its floor record's floor; `None` without
/// a valid record, and for a floor with the no-placement flag.
///
/// # Panics
///
/// As [`FloorRecords::of_actor`], and as `yaw_and_tilt_of_vector` for a
/// normal outside the arcsine table.
#[doc(alias = "func_80104668")]
pub fn floor_placement(
    framework: &Framework,
    actor: ActorIndex,
    point: &Vec3,
) -> Option<FloorPlacement> {
    let this = framework.actors.get(actor);
    if !framework.floors.has_valid(this) {
        return None;
    }
    let record = framework.floors.of_actor(this)?;
    if record.collision_flags & FLOOR_NO_PLACEMENT != 0 {
        return None;
    }
    let mut position = *point;
    position.y = f32::from(record.height);
    let height_above = max_f32(0.0, point.y - position.y);
    let split = yaw_and_tilt_of_vector(&record.normal()).unwrap_or_default();
    Some(FloorPlacement {
        position,
        rotation: Vec3 {
            x: split.tilt,
            y: split.yaw,
            z: 0.0,
        },
        height_above,
    })
}

/// The record the actor's floor is stored in, after
/// [`FloorRecords::of_actor_or_spare`] has fetched it (and reset the spare):
/// the actor's record, or the spare, unchanged.
fn stored_record<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut FloorRecord {
    let framework = world.framework_mut();
    let floor = framework.actors.get(actor).floor;
    match floor {
        Some(_) => framework
            .floors
            .of_actor_mut(framework.actors.get(actor))
            .expect("the actor has a record"),
        None => &mut framework.floors.spare,
    }
}

/// The tint the floor gives: the colour brightened by 40 and clamped.
fn floor_tint(colour: IntRgb) -> IntRgb {
    clamped(brightened(colour, 40))
}

/// Stores the floor the last query hit in the actor's record (its spare
/// record without one): the triangle's vertices and colours, the normal, the
/// height of the hit, the flags; the record then holds a floor. An actor
/// whose record is not tinted yet takes its tint from the floor at the hit
/// ([`FloorRecord::colour_at`]).
///
/// The stores go in the original's order (a conversion that stops leaves what
/// was stored before it).
///
/// # Panics
///
/// If a component of the triangle, the normal or the hit does not fit an
/// `i32` where it is converted (the console stops there); and as
/// [`FloorRecords::of_actor`].
#[doc(alias = "func_801045AC")]
pub fn store_floor_hit<W>(
    world: &mut W,
    actor: ActorIndex,
    normal: &Vec3,
    hit: &Vec3,
    collision_flags: u32,
) where
    W: ActorWorld + SpatialWorld,
{
    // The record (or the reset spare) is fetched before the vertices are
    // read, as the original does: a stop after it leaves the spare reset.
    let vertices = {
        let framework = world.framework_mut();
        framework
            .floors
            .of_actor_or_spare(framework.actors.get(actor));
        world.last_hit_vertices()
    };
    stored_record(world, actor).set_vertices(&vertices);
    let colours = world.last_hit_colours();
    let record = stored_record(world, actor);
    record.colours = colours;
    record.set_normal(normal);
    // The machine code stores the valid byte before the height's conversion
    // (which can stop), the flags after it.
    record.valid = true;
    record.height = truncate_to_i32(hit.y) as i16;
    record.collision_flags = collision_flags;
    if !record.tinted {
        let tint = floor_tint(record.colour_at(hit));
        record.tinted = true;
        set_tint(world, actor, &tint);
    }
}

/// The ray of a probe: from 100 above the actor to 300 below.
fn cast_below<W>(world: &mut W, actor: ActorIndex) -> Option<(Vec3, Vec3, SurfaceFlags)>
where
    W: ActorWorld + SpatialWorld,
{
    let this = world.actors().get(actor);
    let (position, filter) = (this.position, this.collision_filter);
    let mut hit_position = position;
    let mut start = position;
    hit_position.y -= 300.0;
    start.y += 100.0;
    let mut normal = Vec3::ZERO;
    let hit =
        world.map_segment_hit(&start, &mut hit_position, &mut normal, SurfaceFlags(filter))?;
    Some((hit_position, normal, hit.triangle.flags))
}

/// Probes the floor below the actor: a ray from 100 above to 300 below. On a
/// hit the actor's floor record is stored ([`store_floor_hit`]) and the
/// function returns true; on a miss the actor's tint is set white.
///
/// # Panics
///
/// As [`store_floor_hit`].
#[doc(alias = "func_80104E78")]
pub fn probe_floor<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    match cast_below(world, actor) {
        Some((hit, normal, flags)) => {
            store_floor_hit(world, actor, &normal, &hit, flags.0);
            true
        }
        None => {
            set_tint_components(world, actor, 255, 255, 255);
            false
        }
    }
}

/// Probes the floor below the actor as asked: with `update_tint` the record
/// is stored on a hit ([`store_floor_hit`]); with `snap_to_floor` the actor's
/// height is set to the hit's, and its pitch and roll to the slope's (if the
/// slope has a direction). With neither no ray is cast. A miss changes
/// nothing.
///
/// # Panics
///
/// As [`store_floor_hit`], and for a yaw or a normal the slope's angles stop
/// at.
#[doc(alias = "func_80104F2C")]
pub fn probe_floor_if<W>(world: &mut W, actor: ActorIndex, update_tint: bool, snap_to_floor: bool)
where
    W: ActorWorld + SpatialWorld,
{
    if !update_tint && !snap_to_floor {
        return;
    }
    let Some((hit, normal, flags)) = cast_below(world, actor) else {
        return;
    };
    if update_tint {
        store_floor_hit(world, actor, &normal, &hit, flags.0);
    }
    if snap_to_floor {
        let this = world.actors_mut().get_mut(actor);
        this.position.y = hit.y;
        let mut angles = Vec3::ZERO;
        if slope_pitch_and_roll(&mut angles, &normal, this.rotation.y, 1.0) {
            this.rotation.x = angles.x;
            this.rotation.z = angles.z;
        }
    }
}

/// Probes the floor along the actor's facing: a ray from 80 ahead to 80
/// behind. On a hit the actor's floor record (or the spare) is stored with
/// the far point's height and the actor's tint is set from it (also when the
/// record was tinted already); on a miss the tint is set white. Returns
/// whether the ray hit.
///
/// # Panics
///
/// As [`store_floor_hit`].
#[doc(alias = "func_80105010")]
pub fn probe_floor_ahead<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    {
        // The record (or the reset spare) is fetched before the cast, as the
        // original does: a miss leaves the spare reset.
        let framework = world.framework_mut();
        framework
            .floors
            .of_actor_or_spare(framework.actors.get(actor));
    }
    let this = world.actors().get(actor);
    let (position, yaw, filter) = (this.position, this.rotation.y, this.collision_filter);
    let mut front = position;
    let mut back = position;
    add_assign_xz_direction(&mut front, yaw, 80.0);
    add_assign_xz_direction(&mut back, yaw, -80.0);
    let mut normal = Vec3::ZERO;
    let Some(hit) = world.map_segment_hit(&front, &mut back, &mut normal, SurfaceFlags(filter))
    else {
        set_tint_components(world, actor, 255, 255, 255);
        return false;
    };
    let vertices = world.last_hit_vertices();
    stored_record(world, actor).set_vertices(&vertices);
    let colours = world.last_hit_colours();
    let record = stored_record(world, actor);
    record.colours = colours;
    record.set_normal(&normal);
    record.valid = true;
    record.height = truncate_to_i32(back.y) as i16;
    record.collision_flags = hit.triangle.flags.0;
    let tint = floor_tint(record.colour_at(&back));
    record.tinted = true;
    set_tint(world, actor, &tint);
    true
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

#[cfg(test)]
mod k1_tests {
    use super::*;

    use crate::actors::framework::array::Actors;

    fn record(colours: [[u8; 4]; 3]) -> FloorRecord {
        FloorRecord {
            vertices: [
                ShortVec3 { x: 0, y: 0, z: 0 },
                ShortVec3 { x: 100, y: 0, z: 0 },
                ShortVec3 { x: 0, y: 0, z: 100 },
            ],
            colours,
            ..FloorRecord::default()
        }
    }

    #[test]
    fn three_equal_colours_are_the_colour_even_with_the_grey_flag() {
        let mut floor = record([[10, 20, 30, 0xFF]; 3]);
        floor.collision_flags = FLOOR_GREY;
        let at = Vec3 {
            x: 20.0,
            y: 0.0,
            z: 20.0,
        };
        assert_eq!(
            floor.colour_at(&at),
            IntRgb {
                r: 10,
                g: 20,
                b: 30
            }
        );
    }

    #[test]
    fn the_white_flag_wins_over_everything() {
        let mut floor = record([[1, 2, 3, 0], [4, 5, 6, 0], [7, 8, 9, 0]]);
        floor.collision_flags = FLOOR_WHITE | FLOOR_GREY;
        let at = Vec3::ZERO;
        assert_eq!(
            floor.colour_at(&at),
            IntRgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
    }

    #[test]
    fn different_colours_are_interpolated_between_the_vertices() {
        let floor = record([[0, 0, 0, 0], [100, 100, 100, 0], [100, 100, 100, 0]]);
        // At the first vertex the colour is the first vertex's.
        let first = floor.colour_at(&Vec3::ZERO);
        assert_eq!(first, IntRgb { r: 0, g: 0, b: 0 });
        // At the second vertex it is the second's.
        let second = floor.colour_at(&Vec3 {
            x: 100.0,
            y: 0.0,
            z: 0.0,
        });
        assert!((95..=100).contains(&second.r), "{second:?}");
    }

    #[test]
    fn a_floor_without_a_valid_record_has_no_flags_and_no_placement() {
        let mut framework = Framework::default();
        framework.floors.pool = Some(FreeListPool::new(2));
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        let point = Vec3::ZERO;
        assert_eq!(floor_collision_flags(&framework, ActorIndex(0)), 0);
        assert!(floor_placement(&framework, ActorIndex(0), &point).is_none());
        invalidate_floor(&mut framework, ActorIndex(0));
    }

    #[test]
    fn a_valid_record_gives_flags_and_a_placement_unless_it_forbids_one() {
        let mut framework = Framework::default();
        framework.floors.pool = Some(FreeListPool::new(2));
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        acquire_floor(&mut framework, ActorIndex(0));
        let this = framework.actors.get(ActorIndex(0));
        let id = this.floor.expect("a record");
        let record = framework
            .floors
            .pool
            .as_mut()
            .unwrap()
            .at_mut(i32::from(id.0.get()));
        record.valid = true;
        record.height = 7;
        record.collision_flags = 0x4;
        record.packed_normal = [0, 127, 0];
        assert_eq!(floor_collision_flags(&framework, ActorIndex(0)), 0x4);
        let point = Vec3 {
            x: 1.0,
            y: 10.0,
            z: 2.0,
        };
        let placement = floor_placement(&framework, ActorIndex(0), &point).expect("a placement");
        assert_eq!(
            placement.position,
            Vec3 {
                x: 1.0,
                y: 7.0,
                z: 2.0
            }
        );
        assert_eq!(placement.height_above, 3.0);
        let record = framework
            .floors
            .pool
            .as_mut()
            .unwrap()
            .at_mut(i32::from(id.0.get()));
        record.collision_flags = FLOOR_NO_PLACEMENT;
        assert!(floor_placement(&framework, ActorIndex(0), &point).is_none());
        invalidate_floor(&mut framework, ActorIndex(0));
        assert_eq!(floor_collision_flags(&framework, ActorIndex(0)), 0);
    }
}

#[cfg(test)]
mod rg_tests {
    use super::*;
    use crate::actors::framework::Actors;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use bt_core::math::color::Rgb8;

    #[test]
    fn the_pool_is_made_with_room_for_eight_and_freed() {
        let mut records = FloorRecords::default();
        records.init();
        let pool = records.pool.as_ref().expect("the pool");
        assert_eq!(pool.capacity(), 9);
        assert_eq!(pool.slots[0].next_free, 1);
        records.free();
        assert!(records.pool.is_none());
        // Freeing no pool is nothing to do.
        records.free();
        assert!(records.pool.is_none());
    }

    fn framework_with_record(record: FloorRecord, actor: Actor) -> Framework {
        let mut framework = Framework::default();
        framework.floors.init();
        framework.actors = Actors::from_actors(vec![actor]);
        acquire_floor(&mut framework, ActorIndex(0));
        let id = framework.actors.get(ActorIndex(0)).floor.expect("a record");
        *framework
            .floors
            .pool
            .as_mut()
            .unwrap()
            .at_mut(i32::from(id.0.get())) = record;
        framework
    }

    #[test]
    fn the_floor_height_and_normal_come_from_the_record() {
        let record = FloorRecord {
            packed_normal: [127, 0, -127],
            valid: true,
            height: -300,
            ..FloorRecord::default()
        };
        let framework = framework_with_record(record, Actor::default());
        assert_eq!(floor_height(&framework, ActorIndex(0)), -300.0);
        assert_eq!(
            floor_normal(&framework, ActorIndex(0)),
            Some(record.normal())
        );
        let framework = framework_with_record(
            FloorRecord {
                valid: false,
                ..record
            },
            Actor::default(),
        );
        assert_eq!(floor_normal(&framework, ActorIndex(0)), None);
        // The height does not ask for validity.
        assert_eq!(floor_height(&framework, ActorIndex(0)), -300.0);
    }

    #[test]
    #[should_panic(expected = "floor_height: the actor has no floor record")]
    fn the_floor_height_of_an_actor_without_a_record_stops() {
        let mut framework = Framework::default();
        framework.floors.init();
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        let _ = floor_height(&framework, ActorIndex(0));
    }

    fn tinted_actor(tint: Rgb8) -> Actor {
        let mut actor = Actor {
            tint,
            ..Actor::default()
        };
        actor.presentation.set_drawn_in_colour(true);
        actor
    }

    fn white_floor() -> FloorRecord {
        FloorRecord {
            valid: true,
            collision_flags: FLOOR_WHITE,
            ..FloorRecord::default()
        }
    }

    #[test]
    fn the_tint_moves_a_quarter_of_the_way_to_the_floors() {
        // The white flag: the colour is white (255) whatever the vertices.
        let mut framework =
            framework_with_record(white_floor(), tinted_actor(Rgb8::new(0, 100, 255)));
        update_floor_tint(&mut framework, ActorIndex(0));
        assert_eq!(
            framework.actors.get(ActorIndex(0)).tint,
            Rgb8::new(63, 138, 255)
        );
    }

    #[test]
    fn the_conditions_of_the_tint_update() {
        let start = Rgb8::new(8, 8, 8);
        let cases: [(&str, Actor, FloorRecord); 3] = [
            (
                "not tinted",
                Actor {
                    tint: start,
                    ..Actor::default()
                },
                white_floor(),
            ),
            (
                "marker fixed",
                {
                    let mut actor = tinted_actor(start);
                    actor.behaviour.set_marker_fixed(true);
                    actor
                },
                white_floor(),
            ),
            (
                "invalid record",
                tinted_actor(start),
                FloorRecord {
                    valid: false,
                    ..white_floor()
                },
            ),
        ];
        for (what, actor, record) in cases {
            let mut framework = framework_with_record(record, actor);
            update_floor_tint(&mut framework, ActorIndex(0));
            assert_eq!(framework.actors.get(ActorIndex(0)).tint, start, "{what}");
        }
    }

    #[test]
    fn a_grey_actor_greys_the_floor_unless_the_floor_keeps_its_colour() {
        // Vertex colours (255, 0, 0): the floor tint is (255, 40, 40) clamped
        // after the brightening; its grey is 111.
        let red = |flags: u32| FloorRecord {
            valid: true,
            colours: [[255, 0, 0, 255]; 3],
            collision_flags: flags,
            ..FloorRecord::default()
        };
        let grey_actor = || {
            let mut actor = tinted_actor(Rgb8::new(0, 0, 0));
            actor.territory.set_grey_tint(true);
            actor
        };
        let mut framework = framework_with_record(red(0), grey_actor());
        update_floor_tint(&mut framework, ActorIndex(0));
        let tint = framework.actors.get(ActorIndex(0)).tint;
        assert_eq!((tint.r, tint.g, tint.b), (tint.r, tint.r, tint.r));
        let mut framework = framework_with_record(red(FLOOR_GREY), grey_actor());
        update_floor_tint(&mut framework, ActorIndex(0));
        let tint = framework.actors.get(ActorIndex(0)).tint;
        assert!(tint.r > tint.g);
        // The white flag cannot be told from "greyed": the floor's colour is
        // then white, three equal components, and the grey of them is the
        // same white.
        let mut framework = framework_with_record(red(FLOOR_WHITE), grey_actor());
        update_floor_tint(&mut framework, ActorIndex(0));
        let tint = framework.actors.get(ActorIndex(0)).tint;
        assert_eq!((tint.r, tint.g), (tint.g, tint.b));
    }

    #[test]
    #[should_panic(expected = "update_floor_tint: a tinted actor has no floor record")]
    fn the_tint_update_of_a_tinted_actor_without_a_record_stops() {
        let mut framework = Framework::default();
        framework.floors.init();
        framework.actors = Actors::from_actors(vec![tinted_actor(Rgb8::default())]);
        update_floor_tint(&mut framework, ActorIndex(0));
    }

    #[test]
    fn the_tint_update_of_an_untinted_actor_without_a_record_does_nothing() {
        let mut framework = Framework::default();
        framework.floors.init();
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        update_floor_tint(&mut framework, ActorIndex(0));
        assert_eq!(framework.actors.get(ActorIndex(0)).tint, Rgb8::default());
    }

    struct CastWorld {
        framework: Framework,
        answer: Option<f32>,
        asked: Vec<(Vec3, f32, f32, u32)>,
    }

    impl ActorWorld for CastWorld {
        unreached_actor_world!("the unit tests of floor");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    impl CollisionWorld for CastWorld {
        k0d_collision_world_stubs!("the K0-D additions");
        fn segment_hit(
            &mut self,
            _: &Vec3,
            _: &mut Vec3,
            _: &mut Vec3,
            _: SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!("no segment is cast")
        }
        fn floor_height_between(
            &mut self,
            position: &Vec3,
            above: f32,
            below: f32,
            skip: SurfaceFlags,
        ) -> Option<f32> {
            self.asked.push((*position, above, below, skip.0));
            self.answer
        }
        fn sphere_hits_model(
            &mut self,
            _: &crate::subsystems::collision::PosedModel<'_>,
            _: &Vec3,
            _: f32,
            _: &mut Vec3,
            _: u32,
        ) -> i32 {
            unreachable!("no sphere is tested")
        }
    }

    #[test]
    fn the_floor_height_near_a_point_uses_the_actors_position_and_filter() {
        let position = Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };
        let actor = Actor {
            position,
            collision_filter: 0x8000,
            ..Actor::default()
        };
        let mut world = CastWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            answer: Some(-5.5),
            asked: Vec::new(),
        };
        assert_eq!(
            floor_height_near(&mut world, ActorIndex(0), None, 10.0, -20.0),
            Some(-5.5)
        );
        let elsewhere = Vec3 {
            x: 9.0,
            y: 8.0,
            z: 7.0,
        };
        world.answer = None;
        assert_eq!(
            floor_height_near(&mut world, ActorIndex(0), Some(&elsewhere), 1.0, -2.0),
            None
        );
        assert_eq!(world.asked[0], (position, 10.0, -20.0, 0x8000));
        assert_eq!(world.asked[1], (elsewhere, 1.0, -2.0, 0x8000));
    }
}
