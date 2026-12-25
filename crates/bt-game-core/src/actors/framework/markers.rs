//! Markers: the fixed pool of 200 position records that props and actors
//! are known by (`D_80132ED0`, `core2/1EC4CC0.c`).
//!
//! A marker is the stable identity of an actor (decision A1 of stage F): the
//! actor array moves actors when one is removed, the marker stays in its
//! slot and holds the actor's current index. [`MarkerId`] is the slot.
//!
//! The pool ([`Markers`]) hands out slots in the original's order (the first
//! free slot, by a bitmap of used slots) and stamps each new marker with a
//! running number.
//!
//! Every marker in use has a prop in the cube grid
//! ([`CubePropRef`]), in the cube of its position
//! or in the cube of the markers kept out of the grid, and keeps the cube's
//! id. Making ([`create`]), moving ([`move_to`]) and freeing ([`free`]) a
//! marker keep the two in step: the props are group 2's of wave 4a (their
//! array is the framework's [`CubeProps`](super::props::CubeProps), read and
//! written directly since step bridge-B3; the push and the removal are
//! [`new_marker_prop`] and [`remove_prop`] since step bridge-B5, which replaced
//! the bridge's `PhysicsWorld::new_cube_prop` and `remove_cube_prop`), the
//! cubes `world::spatial`'s (`SpatialWorld`).
//!
//! A marker also knows its size: [`radius`] measures the model or the
//! sprite once and keeps the result in the marker (its centre too, for a
//! model), and [`bounds`] places that sphere in the world. The assets come
//! from `bt_assets` (`ModelWorld`). [`handlers`] gives the table of
//! collision handlers a marker's getter hands out (a
//! [`MarkerHandlers`] value, which the registry of `bt_game` hands out
//! through `HandlerWorld`; INTERFACE §15, F3), and [`draw_actor`] draws a
//! marker's actor ([`draw::draw_actor`](super::draw::draw_actor), since step
//! bridge-B2 of wave 4a; before it the bridge's method).
//!
//! The marker functions of `core2/1EC4CC0.c` are all here (stage F, C4);
//! the file's draw lists and prop search belong to `world::scene` and
//! `world::spatial`.
//!
//! **Step K0-g3 of wave 4a adds the accessors of an actor's marker and prop**
//! (`damage_targets.md`, §6): [`is_collidable`] (`func_8010A610`), the four
//! functions over the solid bit of the marker's prop ([`set_prop_flag`],
//! [`clear_prop_flag`], [`replace_prop_flag`], [`prop_flag`]:
//! `func_8010A63C`, `func_8010A624`, `func_8010A654`, `func_8010A698`) and
//! [`set_draw_layer`] (`func_8010A800`), with the views of the marker's
//! draw layers ([`MarkerPacked::draw_layers`]). The rest of the plan's
//! accessors (`func_8010A5B0` and its wrappers, `func_8010A828`,
//! `func_8010A848`) are K1's.
//!
//! - **\[E\]** The original's target class is the marker's draw layer
//!   (Q-g3-1). [`set_draw_layer`] keeps the original's arithmetic, in which a
//!   class from 8 to 31 (the class is the shift count modulo 32) stores an
//!   empty mask, since only eight bits are stored; it does not use
//!   `DrawLayerMask::only`, which panics from layer 8 (a provisional
//!   declaration of 4b).
//! - **\[A\]** Every actor these functions are asked for has a marker, and a
//!   marker in use has a prop; the original reads through the pointers
//!   without a test, the port panics.

use super::array::ActorIndex;
use super::components::BoneMatricesId;
use super::handlers::MarkerHandlers;
use super::kit::custom_hits::CustomHitsRef;
use super::model::model_of;
use super::props::CubePropRef;
use super::props::storage::{new_marker_prop, remove_prop};
use super::resources::ResourceWorld;
use super::world::{
    ActorWorld, AssetRef, CubeRef, EngineWorld, Framework, HandlerWorld, ModelWorld, SpatialWorld,
    TriggerWorld,
};
use crate::actors::player::PlayerSlot;
use crate::world::scene::{DrawLayer, DrawLayerMask};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{
    IntVec3, ShortVec3, Vec3, add_assign, float_to_int, float_to_short, scale_assign,
    short_to_float,
};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;

/// The number of markers the pool holds.
pub const MARKER_COUNT: usize = 200;

/// The first running number a marker gets, after a reset and after the
/// numbers wrap.
pub const FIRST_NUMBER: i32 = 0x6B7;

/// The last running number before the numbers wrap.
pub const LAST_NUMBER: i32 = 0x7FFF;

/// A marker's slot in the pool: the stable id of an actor or a prop.
///
/// It carries no generation. A stale id resolves to whatever the slot
/// holds now, as a stale marker pointer does in the original, which checks
/// nothing either.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MarkerId(pub u8);

/// One marker, 0x30 bytes in the original.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marker {
    /// The marker's prop in the cube grid (+0x00); `None` in a cleared
    /// marker.
    pub prop: Option<CubePropRef>,
    /// The point buffer of the marker's actor, its collision object (+0x04);
    /// `None` for the stored 0. Group 1 of wave 4a (`func_80103508` makes it
    /// for a kind with the point-buffer flag); `core2/1EC4CC0.c` does not
    /// touch it.
    pub points: Option<ModelPointsHandle>,
    /// The getter of the marker's collision handlers (+0x08); `None` in a
    /// cleared marker.
    pub handlers: Option<HandlersRef>,
    /// The marker's table of custom hits (+0x0C): the place of the table
    /// in the registry of `bt_game`, as [`HandlersRef`] is a getter's (O14;
    /// INTERFACE §15). `None` for the stored 0. The framework only stores
    /// it; `kit::custom_hits` (group 3 of wave 4a) and `subsystems::collision`
    /// read it.
    pub custom_hits: Option<CustomHitsRef>,
    /// The block of the actor's bone matrices, its skeleton (+0x10); `None`
    /// for the stored 0. Group 1 of wave 4a (`func_801040A8` hands out the
    /// skeleton behind it).
    pub bone_matrices: Option<BoneMatricesId>,
    /// The running number and the bit that keeps the marker out of the cube
    /// grid (+0x12).
    pub stamp: MarkerStamp,
    /// The marker's model asset (+0x14); 0 and 0xFFFF stand for none.
    pub model: u16,
    /// The marker's animation asset (+0x16).
    pub animation: u16,
    /// Bit 0: the marker belongs to an actor; bits 4 to 1: the contact kind
    /// ([`Marker::contact_kind`]); bits 15 to 5: the radius, measured once
    /// ([`Marker::cached_radius`]). The halfword is the high half of the
    /// word at +0x18.
    pub flags: u16,
    /// The index of the marker's actor in bits 15 to 5; bits 4 to 0 are
    /// not the actor array's.
    pub actor_slot: u16,
    /// The id of the cube the marker's prop lies in (+0x1C), as the cube
    /// grid gives it.
    pub cube: i16,
    /// The centre of the marker's model relative to its position (+0x1E),
    /// in whole units: set when a model's radius is measured; a sprite's
    /// radius goes into `y`.
    pub centre: ShortVec3,
    /// The two packed words at +0x24: kind, rotation and draw options.
    pub packed: MarkerPacked,
    /// The bytes 0x2C to 0x2F: no plan of wave 4a reads or writes them (the
    /// descriptor's +0x2C, which the interface plan thought the constructor
    /// copies here, is the getter at +0x08). The first unit that touches
    /// them names them (INTERFACE §4.1).
    pub unknown_2c: [u8; 4],
}

/// The marker's halfword at +0x12: the running number in bits 15 to 1, and
/// in bit 0 whether the marker stays out of the cube grid (its cube entry
/// then lies in the grid's list of markers without a cube).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerStamp(pub u16);

impl MarkerStamp {
    /// The running number (15 bits).
    pub fn number(self) -> u16 {
        self.0 >> 1
    }

    /// Stores a running number: its low 15 bits; bit 0 stays.
    pub fn set_number(&mut self, number: i32) {
        self.0 = (self.0 & 1) | ((number as u16) << 1);
    }

    /// Whether the marker stays out of the cube grid (bit 0).
    pub fn outside_cubes(self) -> bool {
        self.0 & 1 != 0
    }

    /// Sets whether the marker stays out of the cube grid.
    pub fn set_outside_cubes(&mut self, outside: bool) {
        self.0 = (self.0 & !1) | u16::from(outside);
    }
}

/// The getter of a marker's collision handlers: its place in the registry
/// of handler getters, as [`KindRef`](super::KindRef) is a kind's (O14). The
/// original holds the getter's address.
///
/// The registry is `bt_game`'s; the world hands out the table a getter
/// stands for as a [`MarkerHandlers`] value
/// ([`HandlerWorld::marker_handlers`]); group 3 of wave 4a registers the
/// getters other than [`HandlersRef::DEFAULT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HandlersRef(pub u16);

impl HandlersRef {
    /// The framework's own getter (`func_800EBB50`), which hands out the
    /// empty table; a new marker has it.
    pub const DEFAULT: HandlersRef = HandlersRef(0);

    /// The table of collision handlers every actor's marker has unless its
    /// kind names its own (the original's `D_80124580`, whose one hook is
    /// `func_80108F08`); `None` in a descriptor's handler field gives the
    /// marker this one (`g2/spawn_respawn.md` T4). The number is a place in
    /// the registry (O14), declared by step R-D; the unit that ports the
    /// registry's entries (group 3's combat table) registers it.
    pub const ACTOR: HandlersRef = HandlersRef(1);

    /// The player's table of collision handlers (P2-12, Q-4c4-18),
    /// registered by 4c-4 through [`HandlerWorld`].
    /// The number is a place in the registry (O14), declared by step R-D.
    pub const PLAYER: HandlersRef = HandlersRef(2);
}

/// The marker's two packed words at +0x24 and +0x28, as one `u64` (the word
/// at +0x24 in the high half). The bits the framework does not name stay.
///
/// - bits 63 to 54: the marker's kind (the descriptor's marker kind);
/// - bits 47 to 39, 31 to 23 and 22 to 14: the rotation, three angles in
///   whole degrees (pitch, yaw, roll);
/// - bits 13 and 12: two bits that the kinds use for their own purposes,
///   named by their storage ([`marker_bit_12`](MarkerPacked::marker_bit_12),
///   [`marker_bit_13`](MarkerPacked::marker_bit_13); D-W5-9);
/// - bit 10: a move lets the marker set off triggers;
/// - bit 9: set when the marker is made; the marker-bit accessors of group
///   3 (`func_8010A590`, `func_8010A5B0`) set and clear it, and the actor's
///   constructor clears it for some kinds. Provisionally `collidable`
///   (named from what the code does, as Q-F8 of the stage F record);
/// - the others: draw and collision options of other modules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerPacked(pub u64);

impl MarkerPacked {
    /// The lowest bit of each angle (nine bits each).
    const ANGLES: [u32; 3] = [39, 23, 14];

    /// The marker's kind (bits 63 to 54).
    pub fn kind(self) -> u32 {
        (self.0 >> 54) as u32
    }

    /// Sets the marker's kind (its low ten bits).
    pub fn set_kind(&mut self, kind: u32) {
        self.0 = (self.0 & !(0x3FF << 54)) | u64::from(kind & 0x3FF) << 54;
    }

    /// Whether a move lets the marker set off triggers (bit 10).
    pub fn touches_triggers(self) -> bool {
        self.0 & 1 << 10 != 0
    }

    /// Bit 9 (see the type's documentation).
    pub fn collidable(self) -> bool {
        self.0 & 1 << 9 != 0
    }

    /// Sets bit 10: the marker's actor sets off the triggers (`touches_triggers`).
    pub fn set_touches_triggers(&mut self, touches: bool) {
        self.0 = (self.0 & !(1 << 10)) | u64::from(touches) << 10;
    }

    /// Sets bit 9.
    pub fn set_collidable(&mut self, collidable: bool) {
        self.0 = (self.0 & !(1 << 9)) | u64::from(collidable) << 9;
    }

    /// Bit 11 (bit 3 of the byte at +0x2A): a bit of the marker that the kinds use for their
    /// own purposes. It is named by its storage (D-W5-9, D-W5-74); each kind wraps it in a view
    /// named by its meaning.
    pub fn marker_bit_11(self) -> bool {
        self.0 & 1 << 11 != 0
    }

    /// Sets or clears [`marker_bit_11`](Self::marker_bit_11); the other bits stay.
    pub fn set_marker_bit_11(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 11)) | u64::from(on) << 11;
    }

    /// Bit 12 (bit 4 of the byte at +0x2A): a bit of the marker that the kinds use for their
    /// own purposes. It is named by its storage (D-W5-9); each kind wraps it in a view named
    /// by its meaning.
    pub fn marker_bit_12(self) -> bool {
        self.0 & 1 << 12 != 0
    }

    /// Sets or clears [`marker_bit_12`](Self::marker_bit_12); the other bits stay.
    pub fn set_marker_bit_12(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 12)) | u64::from(on) << 12;
    }

    /// Bit 13 (bit 5 of the byte at +0x2A): a bit of the marker that the kinds use for their
    /// own purposes (the twinkly's "demonstration", the stony's "awake"). It is named by its
    /// storage (D-W5-9); each kind wraps it in a view named by its meaning.
    pub fn marker_bit_13(self) -> bool {
        self.0 & 1 << 13 != 0
    }

    /// Sets or clears [`marker_bit_13`](Self::marker_bit_13); the other bits stay.
    pub fn set_marker_bit_13(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 13)) | u64::from(on) << 13;
    }

    /// The draw layers the marker's prop is drawn in (bits 8 to 1; eight
    /// bits are stored and seven are read).
    pub fn draw_layers(self) -> DrawLayerMask {
        DrawLayerMask((self.0 >> 1) as u8)
    }

    /// Replaces the draw layers (bits 8 to 1); the other bits stay.
    pub fn set_target_classes(&mut self, layers: DrawLayerMask) {
        self.0 = (self.0 & !(0xFF << 1)) | u64::from(layers.0) << 1;
    }

    /// The rotation: three angles in whole degrees.
    pub fn rotation(self) -> [u32; 3] {
        Self::ANGLES.map(|shift| ((self.0 >> shift) & 0x1FF) as u32)
    }

    /// Stores a rotation in degrees: each angle is wrapped into a turn and
    /// cut to whole degrees (nine bits).
    ///
    /// # Panics
    ///
    /// As `normalize_degrees`, for an angle of more than about 7.7e11
    /// degrees.
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        for (shift, angle) in Self::ANGLES
            .into_iter()
            .zip([rotation.x, rotation.y, rotation.z])
        {
            // A float to an unsigned bit field: truncated, low nine bits.
            let degrees = u64::from(normalize_degrees(angle) as u32 & 0x1FF);
            self.0 = (self.0 & !(0x1FF << shift)) | degrees << shift;
        }
    }
}

impl Marker {
    /// Whether the marker belongs to an actor (bit 0 of the flags).
    pub fn has_actor(&self) -> bool {
        self.flags & 1 != 0
    }

    /// The index of the marker's actor in the actor array.
    pub fn actor_index(&self) -> ActorIndex {
        ActorIndex(usize::from(self.actor_slot >> 5))
    }

    /// The player's slot of a player's marker: bits 15 to 5 of the halfword
    /// at +0x1A, the same bits that hold the actor's index for an actor's
    /// marker (4b interface plan 5.5; read by the path camera and the
    /// player's dialog, written by 4c).
    pub fn player(&self) -> PlayerSlot {
        PlayerSlot(i32::from(self.actor_slot >> 5))
    }

    /// Stores the index of the marker's actor in its 11 bits; the low five
    /// bits stay. An index of 2048 or more keeps its low 11 bits, as the
    /// original's bit field does.
    #[doc(alias = "func_800EC340")]
    pub fn set_actor_index(&mut self, index: ActorIndex) {
        let bits = (index.0 & 0x7FF) as u16;
        self.actor_slot = (self.actor_slot & 0x1F) | (bits << 5);
    }

    /// Stores the marker's table of custom hits (`None` clears it).
    #[doc(alias = "func_800EC358")]
    pub fn set_custom_hits(&mut self, custom_hits: Option<CustomHitsRef>) {
        self.custom_hits = custom_hits;
    }

    /// Sets or clears the bit that says the marker belongs to an actor (bit
    /// 0 of the flags; the other bits stay).
    pub fn set_has_actor(&mut self, has_actor: bool) {
        self.flags = (self.flags & !1) | u16::from(has_actor);
    }

    /// Bit 0 of the halfword at +0x1A ([`actor_slot`](Self::actor_slot)):
    /// the one bit of the slot word that the snapshot saves and restores
    /// (`g2/autospawn_snapshot.md` Q-g2-41, `MarkerRecord::slot_flag`). It is
    /// the same bit as [`handlers_muted`](Self::handlers_muted); each doc
    /// names the other (the precedent is Q-4a-10). Step R-D.
    pub fn slot_flag(&self) -> bool {
        self.actor_slot & 1 != 0
    }

    /// Sets or clears the bit that [`slot_flag`](Self::slot_flag) reads; the
    /// other bits of the halfword stay. Step R-D.
    pub fn set_slot_flag(&mut self, on: bool) {
        self.actor_slot = (self.actor_slot & !1) | u16::from(on);
    }

    /// Bits 4 to 1 of the halfword at +0x1A ([`actor_slot`](Self::actor_slot)): the parts a
    /// custom hit test of the marker is asked with (D-W5-72). A kind that keeps the parts it has
    /// lost there wraps it in a view of its own (D-W5-74).
    pub fn hit_test_parts(&self) -> u32 {
        u32::from((self.actor_slot >> 1) & 0xF)
    }

    /// Stores the [`hit_test_parts`](Self::hit_test_parts): the low four bits of `parts`; the
    /// other bits of the halfword stay.
    pub fn set_hit_test_parts(&mut self, parts: u32) {
        self.actor_slot = (self.actor_slot & !(0xF << 1)) | ((parts & 0xF) as u16) << 1;
    }

    /// Bit 0 of the halfword at +0x1A: the marker's handlers are muted, so
    /// the contact dispatch does nothing for it (`func_800EB15C`; set by
    /// `func_80109FE8`; `g3/damage_targets.md` 4, the mute of C1). It is the
    /// same bit as [`slot_flag`](Self::slot_flag); each doc names the other
    /// (the precedent is Q-4a-10). Step R-D.
    pub fn handlers_muted(&self) -> bool {
        self.slot_flag()
    }

    /// Sets or clears the bit that [`handlers_muted`](Self::handlers_muted)
    /// reads; the other bits of the halfword stay. Step R-D.
    pub fn set_handlers_muted(&mut self, muted: bool) {
        self.set_slot_flag(muted);
    }

    /// Sets the model asset: the low 16 bits of `model`.
    #[doc(alias = "func_800EC360")]
    pub fn set_model(&mut self, model: i32) {
        self.model = model as u16;
    }

    /// Sets the animation asset: the low 16 bits of `animation`.
    #[doc(alias = "func_800EC368")]
    pub fn set_animation(&mut self, animation: i32) {
        self.animation = animation as u16;
    }

    /// Whether the marker belongs to an actor and has a model (the model
    /// 0xFFFF counts as one).
    ///
    /// \[A\] For a marker without an actor the original returns whatever
    /// its result register holds, which is the zero of the test; `false`
    /// is that.
    #[doc(alias = "func_800EC800")]
    pub fn actor_has_model(&self) -> bool {
        self.has_actor() && self.model != 0
    }

    /// Whether the marker has a model asset (0 and 0xFFFF stand for none).
    pub fn has_model(&self) -> bool {
        self.model != 0 && self.model != 0xFFFF
    }

    /// Bits 4 to 1 of the flags (bits 20 to 17 of the word at +0x18): the contact kind, which
    /// the kinds that use it read as the part of the model that was touched or the struck hit
    /// volume. It is named by its storage (D-W5-9); each kind wraps it in a view named by its
    /// meaning.
    pub fn contact_kind(&self) -> u32 {
        u32::from((self.flags >> 1) & 0xF)
    }

    /// Stores the contact kind: the low four bits of `kind`; the other bits of the flags stay.
    pub fn set_contact_kind(&mut self, kind: u32) {
        self.flags = (self.flags & !(0xF << 1)) | ((kind & 0xF) as u16) << 1;
    }

    /// The radius measured once, in whole units (bits 15 to 5 of the
    /// flags); 0 until it is measured.
    pub fn cached_radius(&self) -> u16 {
        self.flags >> 5
    }

    /// Keeps a measured radius: its low 11 bits; bits 4 to 0 stay.
    pub fn set_cached_radius(&mut self, radius: u32) {
        self.flags = (self.flags & 0x1F) | ((radius & 0x7FF) as u16) << 5;
    }
}

/// The marker pool: 200 markers, the bitmap of the slots in use and the
/// running number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Markers {
    slots: Vec<Marker>,
    /// One bit per slot, slot 0 in bit 7 of the first byte.
    used: [u8; MARKER_COUNT / 8],
    /// The running number the next marker gets.
    next_number: i32,
}

impl Default for Markers {
    fn default() -> Self {
        Markers {
            slots: vec![Marker::default(); MARKER_COUNT],
            used: [0; MARKER_COUNT / 8],
            next_number: 0,
        }
    }
}

impl Markers {
    /// The marker in a slot.
    pub fn get(&self, id: MarkerId) -> &Marker {
        &self.slots[usize::from(id.0)]
    }

    /// The marker in a slot, to change it.
    pub fn get_mut(&mut self, id: MarkerId) -> &mut Marker {
        &mut self.slots[usize::from(id.0)]
    }

    /// The bitmap of the slots in use: slot `i` in bit `7 - i % 8` of byte
    /// `i / 8`.
    pub fn used(&self) -> &[u8; MARKER_COUNT / 8] {
        &self.used
    }

    /// The bitmap of the slots in use, to change it.
    pub fn used_mut(&mut self) -> &mut [u8; MARKER_COUNT / 8] {
        &mut self.used
    }

    /// The running number the next marker gets.
    pub fn next_number(&self) -> i32 {
        self.next_number
    }

    /// Sets the running number the next marker gets.
    pub fn set_next_number(&mut self, number: i32) {
        self.next_number = number;
    }

    /// Whether the pool exists: always, it is a static of the game.
    #[doc(alias = "func_800EBB74")]
    pub fn is_present(&self) -> bool {
        true
    }

    /// Starts the running numbers again.
    #[doc(alias = "func_800EBB5C")]
    pub fn reset_numbers(&mut self) {
        self.next_number = FIRST_NUMBER;
    }

    /// Frees every slot and clears the running number of every marker (the
    /// bit that keeps a marker out of the cube grid stays).
    #[doc(alias = "func_800EBB94")]
    pub fn free_all(&mut self) {
        self.used = [0; MARKER_COUNT / 8];
        for marker in &mut self.slots {
            marker.stamp.0 &= 1;
        }
    }

    /// Takes the first free slot (the lowest), or `None` when the pool is
    /// full. The marker in it is left as it is.
    #[doc(alias = "func_800EBD78")]
    pub fn alloc(&mut self) -> Option<MarkerId> {
        let byte = self.used.iter().position(|&bits| bits != 0xFF)?;
        let bit = (!self.used[byte]).leading_zeros() as usize;
        self.used[byte] |= 0x80 >> bit;
        Some(MarkerId((byte * 8 + bit) as u8))
    }

    /// Gives a slot back to the pool and clears the marker's running number
    /// (the bit that keeps it out of the cube grid stays).
    #[doc(alias = "func_800EBE24")]
    pub fn release(&mut self, id: MarkerId) {
        let slot = usize::from(id.0);
        self.slots[slot].stamp.0 &= 1;
        self.used[slot / 8] &= !(0x80 >> (slot % 8));
    }

    /// The running number for a new marker. The numbers count up from
    /// [`FIRST_NUMBER`] to [`LAST_NUMBER`] and wrap.
    #[doc(alias = "func_800EC854")]
    pub fn take_number(&mut self) -> i32 {
        let number = self.next_number;
        self.next_number = number.wrapping_add(1);
        if self.next_number > LAST_NUMBER {
            self.next_number = FIRST_NUMBER;
        }
        number
    }

    /// Steps the running number back by one, wrapping below
    /// [`FIRST_NUMBER`] to [`LAST_NUMBER`].
    #[doc(alias = "func_800EC828")]
    pub fn step_number_back(&mut self) {
        self.next_number = self.next_number.wrapping_sub(1);
        if self.next_number < FIRST_NUMBER {
            self.next_number = LAST_NUMBER;
        }
    }
}

/// The prop of a marker in the grid.
///
/// # Panics
///
/// If the marker has none (a cleared marker: the original reads through
/// the NULL pointer).
fn prop_of<W: ActorWorld>(world: &W, marker: MarkerId) -> CubePropRef {
    world
        .markers()
        .get(marker)
        .prop
        .expect("a marker in the grid has its prop")
}

/// A position in whole units as the prop keeps it: the low 16 bits of each
/// component.
fn short_position(position: &IntVec3) -> ShortVec3 {
    ShortVec3 {
        x: position.x as i16,
        y: position.y as i16,
        z: position.z as i16,
    }
}

/// Gives a marker a new prop in a cube. The prop holds the marker, the
/// position (the low 16 bits of each component) and the marker's bits
/// ([`CubePropFlags::set_for_marker`](super::props::CubePropFlags::set_for_marker),
/// with a random number of the secondary stream); the marker holds the
/// prop and the cube's id (its low 16 bits).
#[doc(alias = "func_800EBC0C")]
pub fn add_to_cube<W>(
    world: &mut W,
    cube: CubeRef,
    position: &IntVec3,
    marker: MarkerId,
    is_model: bool,
) where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let prop = new_marker_prop(world, cube);
    world.framework_mut().props.update_prop(prop, |entry| {
        entry.position = short_position(position);
        entry.set_marker(Some(marker));
    });
    let random = world.rng_mut().next_secondary_int_in(0, 0x20);
    world
        .framework_mut()
        .props
        .update_prop(prop, |entry| entry.flags.set_for_marker(is_model, random));
    world.markers_mut().get_mut(marker).prop = Some(prop);
    let cube_id = world.cube_id(cube);
    world.markers_mut().get_mut(marker).cube = cube_id as i16;
}

/// Moves a marker's prop from one cube to another: the old prop goes, a
/// new one in the other cube takes the position and keeps the old prop's
/// bits (its random number too).
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EBCD0")]
pub fn move_between_cubes<W>(
    world: &mut W,
    marker: MarkerId,
    position: &IntVec3,
    from: CubeRef,
    to: CubeRef,
) where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let old = prop_of(world, marker);
    let kept = world.framework().props.prop(old).flags;
    let is_model = remove_prop(world, from, old);
    add_to_cube(world, to, position, marker, is_model);
    let new = prop_of(world, marker);
    world
        .framework_mut()
        .props
        .update_prop(new, |entry| entry.flags = kept);
}

/// Moves a marker's prop from its cube to the cube of an id.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EBD2C")]
pub fn move_to_cube_id<W>(world: &mut W, marker: MarkerId, position: &IntVec3, cube_id: i32)
where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let from_id = i32::from(world.markers().get(marker).cube);
    let from = world.cube_by_id(from_id);
    let to = world.cube_by_id(cube_id);
    move_between_cubes(world, marker, position, from, to);
}

/// Puts a new marker into the grid: into the cube of its position, or into
/// the cube of the markers kept out of the grid.
#[doc(alias = "func_800EBE74")]
pub fn enter_grid<W>(world: &mut W, position: &IntVec3, marker: MarkerId, is_model: bool)
where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let cube = if world.markers().get(marker).stamp.outside_cubes() {
        world.outside_cube()
    } else {
        world.cube_at(position)
    };
    add_to_cube(world, cube, position, marker, is_model);
}

/// Makes a marker: the first free slot, cleared, with the next running
/// number, the kind (its low ten bits), whether it stays out of the grid,
/// the default collision handlers and bit 9 of its packed words set; then
/// its prop in the grid.
///
/// # Panics
///
/// If the pool is full. \[G\] The original goes on with a NULL marker and
/// clears 0x30 bytes at address 0.
#[doc(alias = "func_800EBED4")]
pub fn create<W>(
    world: &mut W,
    position: &IntVec3,
    is_model: bool,
    kind: u32,
    outside_cubes: bool,
) -> MarkerId
where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let markers = world.markers_mut();
    let id = markers.alloc().expect("the marker pool is full");
    let number = markers.take_number();
    let marker = markers.get_mut(id);
    *marker = Marker::default();
    marker.stamp.set_number(number);
    marker.packed.set_kind(kind);
    marker.stamp.set_outside_cubes(outside_cubes);
    marker.handlers = Some(HandlersRef::DEFAULT);
    marker.packed.set_collidable(true);
    enter_grid(world, position, id, is_model);
    id
}

/// [`create`] at a position of floats, truncated to whole units.
///
/// # Panics
///
/// As [`create`], and as `float_to_int` for a component that does not fit
/// an `i32` (the console stops there).
#[doc(alias = "func_800EBF8C")]
pub fn create_at<W>(
    world: &mut W,
    position: &Vec3,
    is_model: bool,
    kind: u32,
    outside_cubes: bool,
) -> MarkerId
where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, position);
    create(world, &whole, is_model, kind, outside_cubes)
}

/// [`create_at`] for a marker in the grid.
///
/// # Panics
///
/// As [`create_at`].
#[doc(alias = "func_800EBFD4")]
pub fn create_in_grid<W>(world: &mut W, position: &Vec3, is_model: bool, kind: u32) -> MarkerId
where
    W: ActorWorld + SpatialWorld + EngineWorld,
{
    create_at(world, position, is_model, kind, false)
}

/// Frees a marker: its prop leaves its cube, and its slot goes back to the
/// pool.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EBFF4")]
pub fn free<W>(world: &mut W, marker: MarkerId)
where
    W: ActorWorld + SpatialWorld,
{
    let cube_id = i32::from(world.markers().get(marker).cube);
    let cube = world.cube_by_id(cube_id);
    let prop = prop_of(world, marker);
    remove_prop(world, cube, prop);
    world.markers_mut().release(marker);
}

/// Sets the position of a marker's prop (the low 16 bits of each
/// component), without a change of cube.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EC030")]
pub fn set_prop_position<W>(world: &mut W, marker: MarkerId, position: &IntVec3)
where
    W: ActorWorld,
{
    let prop = prop_of(world, marker);
    world
        .framework_mut()
        .props
        .update_prop(prop, |entry| entry.position = short_position(position));
}

/// Moves a marker: its prop moves to the cube of the new position when the
/// cube's id differs from the marker's (a marker kept out of the grid asks
/// for the id -1), else only its position changes; then a marker with
/// [`MarkerPacked::touches_triggers`] sets off the triggers it touches.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EC058")]
pub fn move_to<W>(world: &mut W, marker: MarkerId, position: &IntVec3)
where
    W: ActorWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    let cube_id = if world.markers().get(marker).stamp.outside_cubes() {
        -1
    } else {
        world.cube_id_at(position)
    };
    if cube_id == i32::from(world.markers().get(marker).cube) {
        set_prop_position(world, marker, position);
    } else {
        move_to_cube_id(world, marker, position, cube_id);
    }
    if world.markers().get(marker).packed.touches_triggers() {
        world.touch_triggers(marker);
    }
}

/// [`move_to`] a position of floats, truncated to whole units.
///
/// # Panics
///
/// As [`move_to`], and as `float_to_int`.
#[doc(alias = "func_800EC0EC")]
pub fn move_to_float<W>(world: &mut W, marker: MarkerId, position: &Vec3)
where
    W: ActorWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, position);
    move_to(world, marker, &whole);
}

/// Turns a marker ([`MarkerPacked::set_rotation`]) and moves it
/// ([`move_to_float`]).
///
/// # Panics
///
/// As [`MarkerPacked::set_rotation`] and [`move_to_float`].
#[doc(alias = "func_800EC124")]
pub fn place<W>(world: &mut W, marker: MarkerId, position: &Vec3, rotation: &Vec3)
where
    W: ActorWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_rotation(rotation);
    move_to_float(world, marker, position);
}

/// The position of a marker's prop, in whole units.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EC370")]
pub fn prop_position<W>(world: &W, marker: MarkerId) -> ShortVec3
where
    W: ActorWorld,
{
    world
        .framework()
        .props
        .prop(prop_of(world, marker))
        .position
}

/// The position of a marker's prop, as floats.
///
/// # Panics
///
/// If the marker has no prop (it is not in the grid).
#[doc(alias = "func_800EC398")]
pub fn prop_position_f32<W>(world: &W, marker: MarkerId) -> Vec3
where
    W: ActorWorld,
{
    let mut position = Vec3::default();
    short_to_float(&mut position, &prop_position(world, marker));
    position
}

/// The table of collision handlers the marker's getter hands out. The
/// framework's own getter (`func_800EBB50`, [`HandlersRef::DEFAULT`]) runs
/// here and gives the empty table (five absent hooks, `D_80123540`); any
/// other getter is an up-call ([`HandlerWorld::marker_handlers`]).
///
/// # Panics
///
/// If the marker has no getter (a cleared marker: the original calls
/// address 0).
#[doc(alias = "func_800EC3C4")]
#[doc(alias = "func_800EBB50")]
pub fn handlers<W>(world: &mut W, marker: MarkerId) -> MarkerHandlers<W>
where
    W: ActorWorld + HandlerWorld,
{
    match world.markers().get(marker).handlers {
        Some(HandlersRef::DEFAULT) => MarkerHandlers::default(),
        Some(getter) => world.marker_handlers(getter),
        None => panic!("a marker in use has a getter of its handlers"),
    }
}

/// The marker's model asset from the cache, `None` without a model.
#[doc(alias = "func_800EC3E8")]
pub fn model_asset<W>(world: &mut W, marker: MarkerId) -> Option<AssetRef>
where
    W: ActorWorld + ModelWorld,
{
    let model = world.markers().get(marker);
    if !model.has_model() {
        return None;
    }
    let id = model.model;
    world.cached_asset(id)
}

/// The model of the marker's actor if it belongs to one, else its own
/// ([`model_asset`]).
#[doc(alias = "func_800EC428")]
pub fn marker_model<W>(world: &mut W, marker: MarkerId) -> Option<AssetRef>
where
    W: ResourceWorld,
{
    if world.markers().get(marker).has_actor() {
        model_of(world, marker)
    } else {
        model_asset(world, marker)
    }
}

/// Measures a sprite: half its extent, 0 without a model asset. The
/// radius, truncated, goes into the centre's `y`.
#[doc(alias = "func_800EC48C")]
pub fn sprite_radius<W>(world: &mut W, marker: MarkerId) -> f32
where
    W: ActorWorld + ModelWorld,
{
    if !world.markers().get(marker).has_model() {
        return 0.0;
    }
    let sprite = model_asset(world, marker);
    let radius = world.billboard_extent(sprite) as f32 * 0.5;
    // Half an i32 always fits an i32: the conversion cannot stop.
    world.markers_mut().get_mut(marker).centre.y = truncate_to_i32(radius) as i16;
    radius
}

/// Measures a model: the radius of its vertices, 1 without a model asset
/// or when the cache cannot give it. The centre of the vertices goes into
/// the marker. A model the cache did not hold before is freed again.
///
/// # Panics
///
/// As `float_to_short`, for a centre outside the `i32` range.
#[doc(alias = "func_800EC504")]
pub fn model_radius<W>(world: &mut W, marker: MarkerId) -> f32
where
    W: ActorWorld + ModelWorld,
{
    let model = world.markers().get(marker);
    if !model.has_model() {
        return 1.0;
    }
    let id = model.model;
    let was_cached = world.asset_in_cache(id);
    let Some(asset) = world.cached_asset(id) else {
        return 1.0;
    };
    world.end_asset_use(id);
    let (centre, radius) = world.model_bounds(asset);
    float_to_short(&mut world.markers_mut().get_mut(marker).centre, &centre);
    if !was_cached {
        world.free_asset(id);
    }
    radius
}

/// The radius of a prop's marker: measured by `measure` the first time (and
/// whenever the kept value is 0) and kept in the marker's 11 bits, then
/// scaled by the actor's scale if the marker belongs to an actor.
///
/// \[A\] What is kept and returned is the measured radius truncated to a
/// whole number, as the original's assignment through the bit field gives
/// it (Q-F17 of the stage F record): 2048 or more keeps its low 11 bits,
/// below 1 it is 0 and is measured again next time.
///
/// # Panics
///
/// If the prop holds no marker, and as `truncate_to_u32` for a measured
/// radius of 2^31 or more, NaN or infinity (the console stops there).
#[doc(alias = "func_800EC5C0")]
pub fn cached_radius<W, F>(world: &mut W, prop: CubePropRef, measure: F) -> f32
where
    W: ActorWorld,
    F: FnOnce(&mut W, MarkerId) -> f32,
{
    let marker = world
        .framework()
        .props
        .prop(prop)
        .marker()
        .expect("a marker's prop holds the marker");
    let mut radius = f32::from(world.markers().get(marker).cached_radius());
    if radius == 0.0 {
        let measured = truncate_to_u32(measure(world, marker)) & 0x7FF;
        world
            .markers_mut()
            .get_mut(marker)
            .set_cached_radius(measured);
        radius = measured as f32;
    }
    if world.markers().get(marker).has_actor() {
        let actor = world.actors().of_marker(world.markers(), marker);
        radius *= world.actors().get(actor).scale;
    }
    radius
}

/// The marker's radius ([`cached_radius`]): a model's prop measures the
/// model ([`model_radius`]), any other the sprite ([`sprite_radius`]).
///
/// # Panics
///
/// If the marker has no prop, and as [`cached_radius`].
#[doc(alias = "func_800EC708")]
pub fn radius<W>(world: &mut W, marker: MarkerId) -> f32
where
    W: ActorWorld + ModelWorld,
{
    let prop = prop_of(world, marker);
    if world.framework().props.prop(prop).flags.is_model() {
        cached_radius(world, prop, model_radius)
    } else {
        cached_radius(world, prop, sprite_radius)
    }
}

/// The sphere around a marker: its [`radius`], and its centre in the world
/// (the marker's centre, scaled by its actor's scale, plus the prop's
/// position).
///
/// # Panics
///
/// As [`radius`].
#[doc(alias = "func_800EC75C")]
pub fn bounds<W>(world: &mut W, marker: MarkerId) -> (f32, Vec3)
where
    W: ActorWorld + ModelWorld,
{
    let radius = radius(world, marker);
    let mut centre = Vec3::default();
    short_to_float(&mut centre, &world.markers().get(marker).centre);
    if world.markers().get(marker).has_actor() {
        let actor = world.actors().of_marker(world.markers(), marker);
        scale_assign(&mut centre, world.actors().get(actor).scale);
    }
    add_assign(&mut centre, &prop_position_f32(world, marker));
    (radius, centre)
}

/// Draws the marker's actor ([`draw::draw_actor`](super::draw::draw_actor)).
///
/// # Panics
///
/// If the actor array does not exist.
#[doc(alias = "func_800EC7D4")]
pub fn draw_actor<W>(world: &mut W, marker: MarkerId, list: &mut DisplayList)
where
    W: ActorWorld,
{
    let actor = world.actors().of_marker(world.markers(), marker);
    super::draw::draw_actor(world, actor, list);
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL
/// pointer).
#[track_caller]
fn marker_of_actor(framework: &Framework, actor: ActorIndex) -> MarkerId {
    framework
        .actors
        .get(actor)
        .marker
        .expect("the damage accessors need an actor with a marker")
}

/// The prop of an actor's marker.
///
/// # Panics
///
/// If the actor has no marker or the marker has no prop (the original reads
/// through the NULL pointer).
#[track_caller]
fn prop_of_actor<W: ActorWorld>(world: &W, actor: ActorIndex) -> CubePropRef {
    let marker = marker_of_actor(world.framework(), actor);
    world
        .markers()
        .get(marker)
        .prop
        .expect("the prop accessors need a marker with a prop")
}

/// Whether the actor's marker is collidable (bit 9 of the marker's packed
/// word; see [`MarkerPacked`]).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A610")]
pub fn is_collidable(framework: &Framework, actor: ActorIndex) -> bool {
    let marker = marker_of_actor(framework, actor);
    framework.markers.get(marker).packed.collidable()
}

/// Makes the actor's marker collidable (`on`) or not, and returns whether it
/// was ( [`is_collidable`] first). The original's `set` parameter is only
/// tested; `func_8010A570` is the call with `false` and `func_8010A590` the one
/// with `true`.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A5B0")]
#[doc(alias = "func_8010A570")]
#[doc(alias = "func_8010A590")]
pub fn set_collidable<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) -> bool {
    let was = is_collidable(world.framework(), actor);
    let marker = marker_of_actor(world.framework(), actor);
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_collidable(on);
    was
}

/// Sets the solid bit (bit 3) of the flags of the actor's marker's prop.
///
/// # Panics
///
/// If the actor has no marker or the marker has no prop.
#[doc(alias = "func_8010A63C")]
pub fn set_prop_flag<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let prop = prop_of_actor(world, actor);
    world
        .framework_mut()
        .props
        .update_prop(prop, |entry| entry.flags.set_solid(true));
}

/// Clears the solid bit (bit 3) of the flags of the actor's marker's prop.
///
/// # Panics
///
/// As [`set_prop_flag`].
#[doc(alias = "func_8010A624")]
pub fn clear_prop_flag<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let prop = prop_of_actor(world, actor);
    world
        .framework_mut()
        .props
        .update_prop(prop, |entry| entry.flags.set_solid(false));
}

/// Sets or clears the solid bit of the actor's marker's prop and returns
/// the bit it had (`on` is only tested by the original: any non-zero word
/// sets it).
///
/// # Panics
///
/// As [`set_prop_flag`].
#[doc(alias = "func_8010A654")]
pub fn replace_prop_flag<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) -> bool {
    let prop = prop_of_actor(world, actor);
    let mut old = false;
    world.framework_mut().props.update_prop(prop, |entry| {
        old = entry.flags.solid();
        entry.flags.set_solid(on);
    });
    old
}

/// The solid bit of the flags of the actor's marker's prop.
///
/// # Panics
///
/// As [`set_prop_flag`].
#[doc(alias = "func_8010A698")]
pub fn prop_flag<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let prop = prop_of_actor(world, actor);
    world.framework().props.prop(prop).flags.solid()
}

/// Replaces the draw layers of the actor's marker by the one layer
/// (`DrawLayerMask::only`, but for the original's wrap: the layer is
/// the original's `int`, the bit is `1 << layer` with the shift taken
/// modulo 32, kept to 16 bits, and only the first eight bits of the
/// marker's field can hold it: a layer from 8 to 31 (modulo 32) stores an
/// empty mask).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A800")]
pub fn set_draw_layer(framework: &mut Framework, actor: ActorIndex, class: DrawLayer) {
    let marker = marker_of_actor(framework, actor);
    let bit = (1u32 << (u32::from(class.0) & 31)) as u16;
    let field = (u32::from(bit) * 2) & 0x1FE;
    framework
        .markers
        .get_mut(marker)
        .packed
        .set_target_classes(DrawLayerMask((field >> 1) as u8));
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_players_marker_holds_the_slot_in_bits_15_to_5_of_the_halfword_at_0x1a() {
        let mut marker = Marker::default();
        for slot in [0, 1, 7, 0x7FF] {
            marker.actor_slot = (slot as u16) << 5;
            assert_eq!(marker.player(), PlayerSlot(slot));
        }
        // bit 0 (the muted handlers) and bits 4 to 1 are not part of the slot
        marker.actor_slot = 0x001F | (3 << 5);
        assert_eq!(marker.player(), PlayerSlot(3));
        marker.actor_slot = 0xFFE0;
        assert_eq!(marker.player(), PlayerSlot(0x7FF));
    }

    use super::*;
    use crate::actors::framework::Framework;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::props::PropRange;
    use crate::actors::framework::world::PropChange;
    use bt_core::math::rng::Rng;
    use bt_render::model::actor_lighting::ActorLighting;
    use std::collections::BTreeMap;

    #[test]
    fn the_has_actor_bit_is_bit_zero_of_the_flags() {
        let mut marker = Marker::default();
        marker.set_has_actor(true);
        assert_eq!(marker.flags, 1);
        assert!(marker.has_actor());
        marker.flags = 0xFFFF;
        marker.set_has_actor(false);
        assert_eq!(marker.flags, 0xFFFE);
        assert!(!marker.has_actor());
        marker.set_has_actor(true);
        assert_eq!(marker.flags, 0xFFFF);
    }

    #[test]
    fn the_contact_kind_is_bits_four_to_one_of_the_flags() {
        let mut marker = Marker {
            flags: 0xF << 1,
            ..Marker::default()
        };
        assert_eq!(marker.contact_kind(), 0xF);
        marker.flags = !(0xF << 1);
        assert_eq!(marker.contact_kind(), 0, "the other bits are not read");
        marker.flags = 0xFFFF;
        marker.set_contact_kind(0x5);
        assert_eq!(marker.flags, !(0xF << 1) | 0x5 << 1);
        assert_eq!(marker.contact_kind(), 5);
        marker.set_contact_kind(0xFFFF_FFFA);
        assert_eq!(marker.contact_kind(), 0xA, "the low four bits");
        assert_eq!(marker.flags, !(0xF << 1) | 0xA << 1, "the other bits stay");
        marker.flags = 0;
        marker.set_contact_kind(0xF);
        assert_eq!(marker.flags, 0x1E);
        marker.flags = 0;
        marker.set_contact_kind(0xFFFF_FFFA);
        assert_eq!(marker.flags, 0xA << 1, "the value is cut to four bits");
        assert!(!marker.has_actor());
        assert_eq!(marker.cached_radius(), 0);
    }

    #[test]
    fn the_marker_bits_are_bits_twelve_and_thirteen_of_the_second_word() {
        let mut packed = MarkerPacked(1 << 12);
        assert!(packed.marker_bit_12() && !packed.marker_bit_13());
        packed = MarkerPacked(1 << 13);
        assert!(!packed.marker_bit_12() && packed.marker_bit_13());
        assert!(!MarkerPacked(!(3u64 << 12)).marker_bit_12());
        assert!(!MarkerPacked(!(3u64 << 12)).marker_bit_13());
        let mut packed = MarkerPacked(0);
        packed.set_marker_bit_12(true);
        assert_eq!(packed.0, 1 << 12);
        packed.set_marker_bit_13(true);
        assert_eq!(packed.0, 3 << 12);
        let mut packed = MarkerPacked(u64::MAX);
        packed.set_marker_bit_12(false);
        assert_eq!(packed.0, !(1u64 << 12));
        packed.set_marker_bit_13(false);
        assert_eq!(packed.0, !(3u64 << 12));
        packed.set_marker_bit_13(true);
        assert_eq!(packed.0, !(1u64 << 12));
    }

    #[test]
    fn marker_bit_eleven_is_bit_eleven_of_the_second_word() {
        assert!(MarkerPacked(1 << 11).marker_bit_11());
        assert!(!MarkerPacked(!(1u64 << 11)).marker_bit_11());
        let mut packed = MarkerPacked(0);
        packed.set_marker_bit_11(true);
        assert_eq!(packed.0, 1 << 11);
        packed = MarkerPacked(u64::MAX);
        packed.set_marker_bit_11(true);
        assert_eq!(packed.0, u64::MAX);
        packed.set_marker_bit_11(false);
        assert_eq!(packed.0, !(1u64 << 11), "the other bits stay");
    }

    #[test]
    fn the_hit_test_parts_are_bits_four_to_one_of_the_slot_word() {
        let mut marker = Marker {
            actor_slot: 0b1010 << 1,
            ..Marker::default()
        };
        assert_eq!(marker.hit_test_parts(), 0b1010);
        marker.actor_slot = !(0xF << 1);
        assert_eq!(marker.hit_test_parts(), 0);
        marker.set_hit_test_parts(0b0110);
        assert_eq!(
            marker.actor_slot,
            !(0xF << 1) | 0b0110 << 1,
            "the other bits stay"
        );
        marker.actor_slot = 0;
        marker.set_hit_test_parts(0xFFFF_FFF5);
        assert_eq!(
            marker.actor_slot,
            0b0101 << 1,
            "the value is cut to four bits"
        );
        marker.set_hit_test_parts(0b1000);
        assert_eq!(marker.actor_slot, 0b1000 << 1, "the old parts go");
    }

    #[test]
    fn the_slot_flag_and_the_mute_are_bit_zero_of_the_slot_word() {
        let mut marker = Marker::default();
        marker.set_slot_flag(true);
        assert_eq!(marker.actor_slot, 1);
        assert!(marker.slot_flag() && marker.handlers_muted());
        marker.actor_slot = 0xFFFF;
        marker.set_handlers_muted(false);
        assert_eq!(marker.actor_slot, 0xFFFE);
        assert!(!marker.slot_flag() && !marker.handlers_muted());
        marker.set_handlers_muted(true);
        assert_eq!(marker.actor_slot, 0xFFFF);
        // The actor index (bits 15 to 5) is untouched by the flag.
        marker.actor_slot = 0x7E0;
        marker.set_slot_flag(true);
        assert_eq!(marker.actor_index(), ActorIndex(0x3F));
    }

    #[test]
    fn the_actor_and_player_handler_tables_are_places_after_the_default() {
        assert_eq!(HandlersRef::DEFAULT.0, 0);
        assert_eq!(HandlersRef::ACTOR.0, 1);
        assert_eq!(HandlersRef::PLAYER.0, 2);
    }

    #[test]
    fn a_marker_holds_a_table_of_custom_hits_or_none() {
        let mut marker = Marker::default();
        assert_eq!(marker.custom_hits, None);
        marker.set_custom_hits(Some(CustomHitsRef::MODEL));
        assert_eq!(marker.custom_hits, Some(CustomHitsRef::MODEL));
        marker.set_custom_hits(None);
        assert_eq!(marker.custom_hits, None);
    }

    #[test]
    fn slots_are_taken_lowest_first_until_the_pool_is_full() {
        let mut markers = Markers::default();
        for i in 0..MARKER_COUNT {
            assert_eq!(markers.alloc(), Some(MarkerId(i as u8)));
        }
        assert_eq!(markers.used(), &[0xFF; 25]);
        assert_eq!(markers.alloc(), None);
        markers.release(MarkerId(9));
        assert_eq!(markers.used()[1], 0b1011_1111);
        assert_eq!(markers.alloc(), Some(MarkerId(9)));
    }

    #[test]
    fn a_release_keeps_only_the_bit_outside_the_cubes() {
        let mut markers = Markers::default();
        let id = markers.alloc().unwrap();
        markers.get_mut(id).stamp = MarkerStamp(0xABCD);
        markers.release(id);
        assert_eq!(markers.get(id).stamp, MarkerStamp(1));
        assert_eq!(markers.used(), &[0; 25]);
    }

    #[test]
    fn the_running_numbers_wrap_both_ways() {
        let mut markers = Markers::default();
        markers.reset_numbers();
        assert_eq!(markers.take_number(), FIRST_NUMBER);
        markers.set_next_number(LAST_NUMBER);
        assert_eq!(markers.take_number(), LAST_NUMBER);
        assert_eq!(markers.next_number(), FIRST_NUMBER);
        markers.step_number_back();
        assert_eq!(markers.next_number(), LAST_NUMBER);
        // Far outside the range, as random state can be: no overflow.
        markers.set_next_number(i32::MAX);
        assert_eq!(markers.take_number(), i32::MAX);
        assert_eq!(markers.next_number(), i32::MIN);
        markers.step_number_back();
        assert_eq!(markers.next_number(), i32::MAX);
    }

    #[test]
    fn the_stamp_holds_the_number_above_the_cube_bit() {
        let mut stamp = MarkerStamp(1);
        stamp.set_number(0x8123);
        assert_eq!((stamp.number(), stamp.outside_cubes()), (0x123, true));
        stamp.set_outside_cubes(false);
        assert_eq!(stamp, MarkerStamp(0x246));
    }

    /// A world of the grid: cube `c` has id `c`, the position's cube is
    /// `at`, the outside cube is 99; the props are the framework's real
    /// array of cube props, a cube's range of it is kept in `ranges`; the
    /// grid's up-calls are logged.
    struct GridWorld {
        framework: Framework,
        ranges: BTreeMap<i32, PropRange>,
        rng: Rng,
        at: i32,
        log: Vec<String>,
        /// What the asset services answer.
        in_cache: bool,
        loads: bool,
        extent: i32,
        model_bounds: (Vec3, f32),
    }

    impl Default for GridWorld {
        fn default() -> Self {
            let mut framework = Framework::default();
            framework.props.init();
            GridWorld {
                framework,
                ranges: BTreeMap::new(),
                rng: Rng::default(),
                at: 0,
                log: Vec::new(),
                in_cache: false,
                loads: false,
                extent: 0,
                model_bounds: (Vec3::default(), 0.0),
            }
        }
    }

    impl ActorWorld for GridWorld {
        unreached_actor_world!("the unit-test world of markers");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the grid asks no kind")
        }
    }

    impl EngineWorld for GridWorld {
        unreached_engine_world!("the unit-test world of markers");
        fn actor_lighting(&self) -> &ActorLighting {
            unreachable!("the grid lights nothing")
        }
        fn actor_lighting_mut(&mut self) -> &mut ActorLighting {
            unreachable!("the grid lights nothing")
        }
        fn rng_mut(&mut self) -> &mut Rng {
            &mut self.rng
        }
    }

    macro_rules! never {
        ($($name:ident),*) => {
            $(fn $name(&mut self) {
                unreachable!(stringify!($name))
            })*
        };
    }

    macro_rules! never_actor {
        ($($name:ident),*) => {
            $(fn $name(&mut self, _: ActorIndex) {
                unreachable!(stringify!($name))
            })*
        };
    }

    fn test_hit(
        _: &mut GridWorld,
        _: MarkerId,
        _: Option<MarkerId>,
        _: crate::actors::framework::handlers::HitMatch,
    ) {
    }

    impl HandlerWorld for GridWorld {
        fn marker_handlers(&mut self, getter: HandlersRef) -> MarkerHandlers<Self> {
            self.log.push(format!("marker_handlers {}", getter.0));
            MarkerHandlers {
                hit: Some(test_hit),
                ..MarkerHandlers::default()
            }
        }
        fn custom_hits(
            &mut self,
            _: CustomHitsRef,
        ) -> crate::actors::framework::kit::custom_hits::CustomHits<Self> {
            unreachable!("custom hits are not asked")
        }
    }

    // The resource functions run for real (step K1-B); the grid's tests reach
    // none of their up-calls.
    unreached_resource_world!(GridWorld, "the unit-test world of markers");

    impl crate::actors::framework::world::MeshFxWorld for GridWorld {
        k0d_mesh_fx_world_stubs!("the K0-D additions");
        unreached_mesh_fx_world!("the unit-test world of markers");
        never!(init_mesh_fx, free_mesh_fx);
        never_actor!(update_mesh_fx);
    }

    impl ModelWorld for GridWorld {
        unreached_model_world!("the unit-test world of markers");
        fn release_deferred_assets(&mut self) {
            unreachable!("ModelWorld::release_deferred_assets is not called by this test world")
        }
        fn collect_unused_assets(&mut self, _pass: i32) {
            unreachable!("ModelWorld::collect_unused_assets is not called by this test world")
        }
        fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
            self.log.push(format!("cached_asset {id}"));
            self.loads.then_some(AssetRef(u32::from(id)))
        }
        fn asset_in_cache(&mut self, id: u16) -> bool {
            self.log.push(format!("asset_in_cache {id}"));
            self.in_cache
        }
        fn end_asset_use(&mut self, id: u16) {
            self.log.push(format!("end_asset_use {id}"));
        }
        fn free_asset(&mut self, id: u16) {
            self.log.push(format!("free_asset {id}"));
        }
        fn model_bounds(&mut self, model: AssetRef) -> (Vec3, f32) {
            self.log.push(format!("model_bounds {}", model.0));
            self.model_bounds
        }
        fn billboard_extent(&mut self, sprite: Option<AssetRef>) -> i32 {
            self.log.push(format!("billboard_extent {sprite:?}"));
            self.extent
        }

        #[allow(unused_variables)]
        fn evict_assets(&mut self) {
            unreachable!("ModelWorld::evict_assets is not called by this test world")
        }

        #[allow(unused_variables)]
        fn vertex_effect_record_exists(
            &mut self,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
        ) -> bool {
            unreachable!("ModelWorld::vertex_effect_record_exists is not called by this test world")
        }
    }

    impl crate::actors::framework::world::GridWorld for GridWorld {
        k0d_grid_world_stubs!("the K0-D additions");

        unreached_spatial_world_grid!("the unit-test world of markers");

        fn prop_range(&self, cube: CubeRef) -> PropRange {
            self.ranges.get(&cube.0).copied().unwrap_or_default()
        }

        fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange {
            self.ranges.entry(cube.0).or_default()
        }

        fn prop_range_change(&mut self, cube: CubeRef, change: PropChange) {
            self.log.push(match change {
                PropChange::Push => format!("new_cube_prop {}", cube.0),
                PropChange::Take(prop) => format!("remove_cube_prop {} {}", cube.0, prop.0),
            });
        }

        fn cube_id(&mut self, cube: CubeRef) -> i32 {
            cube.0
        }

        fn cube_by_id(&mut self, id: i32) -> CubeRef {
            self.log.push(format!("cube_by_id {id}"));
            CubeRef(id)
        }

        fn cube_at(&mut self, _: &IntVec3) -> CubeRef {
            self.log.push("cube_at".to_string());
            CubeRef(self.at)
        }

        fn cube_id_at(&mut self, _: &IntVec3) -> i32 {
            self.at
        }

        fn outside_cube(&mut self) -> CubeRef {
            self.log.push("outside_cube".to_string());
            CubeRef(99)
        }
    }

    impl crate::actors::framework::world::GeometryWorld for GridWorld {
        k0d_geometry_world_stubs!("the K0-D additions");

        unreached_spatial_world_geo!("the unit-test world of markers");
    }

    impl crate::actors::framework::world::ZoneWorld for GridWorld {
        k0d_zone_world_stubs!("the K0-D additions");

        unreached_spatial_world_zone!("the unit-test world of markers");
    }

    impl TriggerWorld for GridWorld {
        k0d_trigger_world_stubs!("the K0-D additions");
        fn touch_triggers(&mut self, marker: MarkerId) {
            self.log.push(format!("touch_triggers {}", marker.0));
        }
    }

    const AT: IntVec3 = IntVec3 {
        x: 0x1_2345,
        y: -1,
        z: 40000,
    };

    /// A marker with a prop, its model `model` and the prop's model bit.
    fn sized(world: &mut GridWorld, model: u16, is_model: bool) -> MarkerId {
        let marker = create(world, &AT, is_model, 1, false);
        world.markers_mut().get_mut(marker).model = model;
        world.loads = true;
        world.log.clear();
        marker
    }

    #[test]
    fn a_sprite_is_measured_once_and_its_radius_kept_whole() {
        let mut world = GridWorld {
            extent: 25,
            ..GridWorld::default()
        };
        let marker = sized(&mut world, 5, false);
        // Half of 25: 12.5 is kept and returned as 12.
        assert_eq!(radius(&mut world, marker), 12.0);
        assert_eq!(world.markers().get(marker).cached_radius(), 12);
        assert_eq!(world.markers().get(marker).centre.y, 12);
        assert_eq!(
            world.log,
            ["cached_asset 5", "billboard_extent Some(AssetRef(5))"]
        );
        world.log.clear();
        world.extent = 1000;
        assert_eq!(radius(&mut world, marker), 12.0);
        assert!(world.log.is_empty(), "kept: not measured again");
    }

    #[test]
    fn a_radius_below_one_is_measured_again_and_one_of_2048_wraps() {
        let mut world = GridWorld {
            extent: 1,
            ..GridWorld::default()
        };
        let marker = sized(&mut world, 5, false);
        assert_eq!(radius(&mut world, marker), 0.0);
        assert_eq!(radius(&mut world, marker), 0.0);
        assert_eq!(world.log.len(), 4, "measured twice");
        world.extent = 2 * 2050;
        assert_eq!(radius(&mut world, marker), 2.0);
    }

    #[test]
    fn a_model_is_measured_from_its_vertices_and_freed_if_it_was_loaded() {
        let mut world = GridWorld {
            model_bounds: (
                Vec3 {
                    x: 1.9,
                    y: -2.5,
                    z: 40000.0,
                },
                33.7,
            ),
            ..GridWorld::default()
        };
        let marker = sized(&mut world, 9, true);
        assert_eq!(radius(&mut world, marker), 33.0);
        let centre = world.markers().get(marker).centre;
        assert_eq!((centre.x, centre.y, centre.z), (1, -2, 40000_i32 as i16));
        assert_eq!(
            world.log,
            [
                "asset_in_cache 9",
                "cached_asset 9",
                "end_asset_use 9",
                "model_bounds 9",
                "free_asset 9"
            ]
        );
        // A model the cache held stays; one it cannot give is radius 1.
        let mut world = GridWorld {
            in_cache: true,
            ..GridWorld::default()
        };
        let marker = sized(&mut world, 9, true);
        model_radius(&mut world, marker);
        assert!(!world.log.iter().any(|l| l.starts_with("free_asset")));
        world.loads = false;
        assert_eq!(model_radius(&mut world, marker), 1.0);
        world.markers_mut().get_mut(marker).model = 0xFFFF;
        assert_eq!(model_radius(&mut world, marker), 1.0);
        assert_eq!(sprite_radius(&mut world, marker), 0.0);
    }

    #[test]
    fn an_actor_s_radius_and_centre_grow_with_its_scale() {
        let mut world = GridWorld {
            extent: 20,
            ..GridWorld::default()
        };
        let marker = sized(&mut world, 5, false);
        world.actors_mut().init();
        let actor = world.actors_mut().push();
        world.actors_mut().get_mut(actor).scale = 1.5;
        let m = world.markers_mut().get_mut(marker);
        m.flags |= 1;
        m.set_actor_index(actor);
        m.centre = ShortVec3 { x: 2, y: 0, z: -4 };
        let prop = m.prop.unwrap();
        world.framework.props.update_prop(prop, |entry| {
            entry.position = ShortVec3 { x: 100, y: 0, z: 0 }
        });
        // The sprite writes its radius (10) into the centre's y first.
        let (r, centre) = bounds(&mut world, marker);
        assert_eq!(r, 15.0);
        assert_eq!(
            centre,
            Vec3 {
                x: 103.0,
                y: 15.0,
                z: -6.0
            }
        );
        // An actor's own model is the actor's (`model_of`, which runs for
        // real over a resource world: the oracle of `func_800EC428` compares
        // it); a marker without a model has none, and asks nothing.
        world.markers_mut().get_mut(marker).model = 0;
        let asked = world.log.len();
        assert_eq!(marker_model(&mut world, marker), None);
        assert_eq!(world.log.len(), asked);
        let mut list = DisplayList::default();
        let asked = world.log.len();
        // The marker's actor is not activated: it is looked up and the draw
        // of `draw::draw_actor` stops (no kind is asked; the oracle of
        // `func_800EC7D4` compares the activated case).
        draw_actor(&mut world, marker, &mut list);
        assert_eq!(world.log.len(), asked);
    }

    #[test]
    fn the_default_getter_hands_out_the_empty_table_without_an_up_call() {
        let mut world = GridWorld::default();
        let marker = sized(&mut world, 5, false);
        let table = handlers(&mut world, marker);
        assert!(table.contact.iter().all(Option::is_none));
        assert!(table.hit.is_none() && table.accepts_hit.is_none());
        world.markers_mut().get_mut(marker).handlers = Some(HandlersRef(3));
        assert!(handlers(&mut world, marker).hit.is_some());
        assert_eq!(world.log, ["marker_handlers 3"]);
    }

    #[test]
    fn a_new_marker_enters_the_cube_of_its_position() {
        let mut world = GridWorld {
            at: 7,
            ..GridWorld::default()
        };
        world.framework.markers.reset_numbers();
        let id = create(&mut world, &AT, true, 0x123, false);
        assert_eq!(id, MarkerId(0));
        assert_eq!(world.log, ["cube_at", "new_cube_prop 7"]);
        let marker = world.framework.markers.get(id);
        assert_eq!(world.ranges[&7].count, 1, "the prop is in cube 7");
        assert_eq!(marker.cube, 7);
        assert_eq!(marker.handlers, Some(HandlersRef::DEFAULT));
        assert_eq!(marker.packed.kind(), 0x123);
        assert!(marker.packed.collidable());
        assert_eq!(i32::from(marker.stamp.number()), FIRST_NUMBER);
        assert!(!marker.stamp.outside_cubes());
        let prop = world.framework.props.prop(marker.prop.unwrap());
        assert_eq!(prop.marker(), Some(id));
        // The low 16 bits of each component.
        assert_eq!(
            prop.position,
            ShortVec3 {
                x: 0x2345,
                y: -1,
                z: 40000u16 as i16
            }
        );
        assert!(prop.flags.is_model());
        assert!(prop.flags.phase() < 0x20);
    }

    #[test]
    fn a_marker_outside_the_cubes_enters_the_outside_cube() {
        let mut world = GridWorld::default();
        let id = create(&mut world, &AT, false, 0, true);
        assert_eq!(world.log, ["outside_cube", "new_cube_prop 99"]);
        assert_eq!(world.ranges[&99].count, 1, "the prop is in cube 99");
        let marker = world.framework.markers.get(id);
        assert!(marker.stamp.outside_cubes());
        assert!(
            !world
                .framework
                .props
                .prop(marker.prop.unwrap())
                .flags
                .is_model()
        );
    }

    #[test]
    #[should_panic(expected = "the marker pool is full")]
    fn a_creation_in_a_full_pool_panics() {
        // The original clears 0x30 bytes at address 0 there (a finding).
        let mut world = GridWorld::default();
        world.framework.markers.used_mut().fill(0xFF);
        create(&mut world, &AT, false, 0, false);
    }

    #[test]
    fn a_move_within_the_cube_keeps_the_prop() {
        let mut world = GridWorld {
            at: 7,
            ..GridWorld::default()
        };
        let id = create(&mut world, &AT, false, 0, false);
        world.log.clear();
        let to = IntVec3 { x: 1, y: 2, z: 3 };
        move_to(&mut world, id, &to);
        assert!(world.log.is_empty());
        assert_eq!(prop_position(&world, id), ShortVec3 { x: 1, y: 2, z: 3 });
    }

    #[test]
    fn a_move_to_another_cube_takes_a_new_prop_with_the_old_bits() {
        let mut world = GridWorld {
            at: 7,
            ..GridWorld::default()
        };
        let id = create(&mut world, &AT, true, 0, false);
        let old = world.framework.markers.get(id).prop.unwrap();
        let bits = world.framework.props.prop(old).flags;
        world.framework.markers.get_mut(id).packed.0 |= 1 << 10;
        world.log.clear();
        world.at = 8;
        move_to(&mut world, id, &AT);
        assert_eq!(
            world.log,
            [
                "cube_by_id 7",
                "cube_by_id 8",
                "remove_cube_prop 7 1",
                "new_cube_prop 8",
                "touch_triggers 0"
            ]
        );
        assert_eq!(
            (world.ranges[&7].count, world.ranges[&8].count),
            (0, 1),
            "the prop left cube 7 for cube 8"
        );
        let marker = world.framework.markers.get(id);
        assert_eq!(marker.cube, 8);
        let new = marker.prop.unwrap();
        assert_eq!(world.framework.props.prop(new).flags, bits);
    }

    #[test]
    fn a_move_keeps_the_old_bits_although_the_removal_shifts_the_cubes_props() {
        let mut world = GridWorld {
            at: 7,
            ..GridWorld::default()
        };
        let first = create(&mut world, &AT, true, 0, false);
        let second = create(&mut world, &AT, false, 0, false);
        let old = world.framework.markers.get(first).prop.unwrap();
        let bits = world.framework.props.prop(old).flags;
        let others = world
            .framework
            .props
            .prop(world.framework.markers.get(second).prop.unwrap())
            .flags;
        assert_ne!(bits, others, "the two props differ in their bits");
        world.at = 8;
        move_to(&mut world, first, &AT);
        // The removal moved the second prop down into the first one's element.
        let new = world.framework.markers.get(first).prop.unwrap();
        assert_eq!(world.framework.props.prop(new).flags, bits);
        let moved = world.framework.markers.get(second).prop.unwrap();
        assert_eq!(moved, old, "the second prop took the first one's element");
        assert_eq!(world.framework.props.prop(moved).marker(), Some(second));
        assert_eq!(world.framework.props.prop(moved).flags, others);
    }

    #[test]
    fn a_marker_outside_the_cubes_moves_from_its_cube_to_cube_id_minus_one() {
        let mut world = GridWorld::default();
        let id = create(&mut world, &AT, false, 0, true);
        world.log.clear();
        move_to(&mut world, id, &AT);
        assert_eq!(world.log[..2], ["cube_by_id 99", "cube_by_id -1"]);
    }

    #[test]
    fn a_free_removes_the_prop_and_releases_the_slot() {
        let mut world = GridWorld {
            at: 7,
            ..GridWorld::default()
        };
        let id = create(&mut world, &AT, false, 0, false);
        world.log.clear();
        free(&mut world, id);
        assert_eq!(world.log, ["cube_by_id 7", "remove_cube_prop 7 1"]);
        assert_eq!(world.ranges[&7].count, 0, "the prop left cube 7");
        assert_eq!(world.framework.markers.used(), &[0; 25]);
    }

    #[test]
    #[should_panic(expected = "a marker in the grid has its prop")]
    fn a_marker_without_a_prop_panics() {
        let mut world = GridWorld::default();
        let id = world.framework.markers.alloc().unwrap();
        free(&mut world, id);
    }

    /// A world with one actor (index 0) whose marker has a prop.
    fn actor_with_prop() -> (GridWorld, ActorIndex) {
        let mut world = GridWorld::default();
        let id = create_in_grid(&mut world, &Vec3::default(), false, 0);
        world.framework.actors = crate::actors::framework::array::Actors::from_actors(vec![
            crate::actors::framework::array::Actor {
                marker: Some(id),
                ..Default::default()
            },
        ]);
        (world, ActorIndex(0))
    }

    #[test]
    fn the_prop_flag_is_bit_three_of_the_props_flags() {
        let (mut world, actor) = actor_with_prop();
        let prop = world.framework.markers.get(MarkerId(0)).prop.unwrap();
        world
            .framework
            .props
            .update_prop(prop, |entry| entry.flags.0 = 0xFFF7);
        assert!(!prop_flag(&world, actor));
        set_prop_flag(&mut world, actor);
        assert_eq!(world.framework.props.prop(prop).flags.0, 0xFFFF);
        assert!(prop_flag(&world, actor));
        clear_prop_flag(&mut world, actor);
        assert_eq!(world.framework.props.prop(prop).flags.0, 0xFFF7);
    }

    #[test]
    fn replacing_the_prop_flag_returns_the_old_one_and_sets_or_clears() {
        let (mut world, actor) = actor_with_prop();
        let prop = world.framework.markers.get(MarkerId(0)).prop.unwrap();
        world
            .framework
            .props
            .update_prop(prop, |entry| entry.flags.0 = 0);
        assert!(!replace_prop_flag(&mut world, actor, true));
        assert_eq!(world.framework.props.prop(prop).flags.0, 8);
        assert!(replace_prop_flag(&mut world, actor, true));
        assert!(replace_prop_flag(&mut world, actor, false));
        assert_eq!(world.framework.props.prop(prop).flags.0, 0);
        assert!(!replace_prop_flag(&mut world, actor, false));
    }

    #[test]
    #[should_panic(expected = "need an actor with a marker")]
    fn the_prop_flag_of_an_actor_without_a_marker_panics() {
        let (mut world, actor) = actor_with_prop();
        world.framework.actors.get_mut(actor).marker = None;
        set_prop_flag(&mut world, actor);
    }

    #[test]
    fn collidable_is_bit_nine_of_the_packed_word() {
        let (mut world, actor) = actor_with_prop();
        world.framework.markers.get_mut(MarkerId(0)).packed.0 = 1 << 9;
        assert!(is_collidable(&world.framework, actor));
        world.framework.markers.get_mut(MarkerId(0)).packed.0 = !(1 << 9);
        assert!(!is_collidable(&world.framework, actor));
    }

    #[test]
    fn a_target_class_is_one_of_bits_eight_to_one_and_the_original_wraps() {
        let (mut world, actor) = actor_with_prop();
        let framework = &mut world.framework;
        framework.markers.get_mut(MarkerId(0)).packed.0 = u64::MAX;
        for class in 0..=255u8 {
            set_draw_layer(framework, actor, DrawLayer(class));
            let packed = framework.markers.get(MarkerId(0)).packed.0;
            // Only bits 8 to 1 changed; the shift count is taken modulo 32,
            // and a bit beyond the eight stores an empty mask.
            let expected = match class & 31 {
                shift @ 0..=7 => 1u64 << (shift + 1),
                _ => 0,
            };
            assert_eq!(packed, !(0xFFu64 << 1) | expected, "class {class}");
            assert_eq!(
                framework.markers.get(MarkerId(0)).packed.draw_layers().0 as u64,
                expected >> 1
            );
        }
    }

    #[test]
    fn the_float_position_of_a_prop_is_its_whole_units() {
        let mut world = GridWorld::default();
        let id = create_in_grid(&mut world, &Vec3::new(-2.75, 3.5, 0.0), false, 0);
        assert_eq!(prop_position_f32(&world, id), Vec3::new(-2.0, 3.0, 0.0));
    }
}
