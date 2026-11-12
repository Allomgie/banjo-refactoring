//! The list of dynamic point lights and the global light state beside it.
//!
//! Ported from the light part of `core2/1EA1DA0.c` (decomp `dd255b2`):
//! `func_800C8560` to `func_800C9044` except the two searches with a
//! predicate (see below), 33 of the 37 functions the mapping gives to
//! `bt_render::lighting`. The rest of that TU belongs to other modules.
//!
//! # What the original does
//!
//! `D_8012AB00` points to a `core2/vector.c` vector of 0x1C-byte point lights.
//! Callers address a light by a 1-based id (the index plus one; 0 means no
//! light). A slot is free when its flags byte at 0x15 is 0; allocating a light
//! reuses the first free slot or pushes a new one. Next to the vector the TU
//! keeps four words of three entries: two colours of the map
//! (`D_8012AB04`, `D_8012AB10`), the colour of the directional light
//! (`D_8012AB1C`) and its direction (`D_8012AB28`, kept normalised).
//!
//! Setters compare the new value with the old one and mark the light
//! *changed* only when something differs; the change flags are read by the
//! lighting of the objects and cleared once per frame by
//! [`LightList::end_frame`].
//!
//! # Rust shape
//!
//! [`LightList`] owns the lights (a `Vec<PointLight>`, which is the vector
//! of the original; it grows as the original's `vector_push_back` does) and
//! the four words. A light id is a [`LightId`]; the flags byte is a
//! [`LightFlags`], the change byte a [`Change`], and the bytes that only hold
//! 0 or 1 are bools. The getters return their values where the original
//! writes through out-pointers. The default values that `func_800C8A98` and
//! `func_800C8B84` give a light are initialised data of the build
//! (`D_8011A9CC` to `D_8011AA00`): ROM content, passed in as
//! [`LightDefaults`].
//!
//! # Equivalence decisions
//!
//! - **Ids.** `LightId` holds the original's 1-based number. An id beyond the
//!   list (or 0) panics where the original reads beyond the vector.
//! - **Bytes the port does not model.** The bytes 0xD to 0xF and 0x1A to 0x1B
//!   of a light are not read or written by any function of this unit and are
//!   not fields.
//! - **Bools.** `claimed`, `switched_off` and `moved` are bytes the original
//!   only sets to 0 or 1; the port keeps them as bools.
//! - **A new light from `vector_push_back`** is uninitialised memory in the
//!   original (the slot is not cleared); `func_800C8A98` compares the
//!   default position, radii and colour against it. The port starts a pushed
//!   light from zero, so the *changed* flags of such a light follow from
//!   comparing the defaults with zero. \[A\]: the heap memory of the original
//!   was zero or the defaults differ from it in every field (the
//!   comparison cannot be seen otherwise); the oracle test zeroes the room.
//! - **Missing returns.** `func_800C8560` has no `return` on the path where
//!   the light is not changed and leaves its local (0) in `$v0`: the port
//!   returns false. `func_800C8960`, `func_800C8900`, `func_800C8800`,
//!   `func_800C8C90`, `func_800C8F08` and the setters return nothing in the
//!   port (their value is a leftover; no caller reads it \[A\]).
//! - **`vector_defrag`** (`func_800C9074`) only exists for the N64 heap and
//!   disappears; the four wrappers of the `gclightsDll` entrypoints
//!   (`func_800C90AC`, `func_800C90D0`, `func_800C90F4`, `func_800C9128`) and
//!   `func_800C911C` (the address of `D_8012AB00`) go with the map set-up
//!   of `map_lights` and are deferred with it.
//! - **Deferred:** `func_800C85A0`, `func_800C8678`, `func_800C8760` and
//!   `func_800C878C` search the list with a predicate chosen from a table of
//!   function pointers in the build's data (`D_8011A9C0`); the runner cannot
//!   take function pointers from case globals. They are ported
//!   ([`LightList::find_first`], [`LightList::find_next`]; the callers walk
//!   [`LightList::matching`]) and unit-tested but not yet compared with the
//!   original. The three predicates of the table are
//!   [`PointLight::changed_flags_match`], [`PointLight::is_claimed`] and
//!   [`PointLight::masked_flags`].

use std::ops::BitOr;

use bt_core::math::color::{IntRgb, Rgb8};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3, float_to_short, normalize, short_to_float};

/// The id of a point light: its index in the list plus one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightId(pub i32);

impl LightId {
    /// The id of the light at `index`.
    fn from_index(index: usize) -> LightId {
        LightId(index as i32 + 1)
    }

    /// The index of the light in the list. An id below 1 gives an index
    /// that is out of range (the original reads before the vector).
    fn index(self) -> usize {
        (self.0 as usize).wrapping_sub(1)
    }
}

/// The flags byte of a light (offset 0x15): which lightings use the light;
/// 0 marks a free slot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LightFlags(pub u8);

impl LightFlags {
    /// A free slot.
    pub const FREE: LightFlags = LightFlags(0);
    /// The light lights objects: the light sets
    /// ([`LightSet::gather`](super::light_set::LightSet::gather)) and the
    /// point lights of models
    /// ([`PointLights::gather`](super::point_lights::PointLights::gather)).
    pub const OBJECT: LightFlags = LightFlags(1);
    /// The light lights the map at run time: the vertex grid of
    /// [`map_point_lights`](super::map_point_lights) and the glow mode
    /// ([`glow`](super::glow)).
    pub const MAP: LightFlags = LightFlags(2);
    /// The light is baked into the map's vertex colours
    /// ([`vertex_prelight`](super::vertex_prelight)).
    pub const STATIC: LightFlags = LightFlags(4);
    /// The flags of a light from [`LightList::allocate`]: `OBJECT | MAP`
    /// and the bit 0x8, which no ported function reads.
    pub const NEW: LightFlags = LightFlags(0x0B);
    /// The flags the map set-up gives a light it claims
    /// ([`new_light`](super::map_lights::new_light)): `OBJECT | STATIC` and
    /// the bit 0x8.
    pub const NEW_CLAIMED: LightFlags = LightFlags(0x0D);

    /// Whether the slot is free (no flag is set).
    pub fn is_free(self) -> bool {
        self.0 == 0
    }

    /// Whether any flag of `other` is set.
    pub fn intersects(self, other: LightFlags) -> bool {
        self.0 & other.0 != 0
    }
}

impl BitOr for LightFlags {
    type Output = LightFlags;

    fn bitor(self, other: LightFlags) -> LightFlags {
        LightFlags(self.0 | other.0)
    }
}

/// The change byte of a light (offset 0x16).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Change {
    /// Nothing changed this frame.
    #[default]
    Unchanged = 0,
    /// A setter changed the light this frame.
    Changed = 1,
    /// The light is released at the end of the frame
    /// ([`LightList::reset_to_defaults`]).
    Released = 2,
}

impl Change {
    /// The change of a byte; `None` for a byte the original never stores.
    pub fn from_byte(byte: u8) -> Option<Change> {
        match byte {
            0 => Some(Change::Unchanged),
            1 => Some(Change::Changed),
            2 => Some(Change::Released),
            _ => None,
        }
    }
}

/// A point light of the list, 0x1C bytes in the original (catalogue entry
/// `PointLight`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PointLight {
    /// Position in world units (offset 0x0).
    pub position: ShortVec3,
    /// Radius inside which the light is at full strength (0x6).
    pub inner_radius: i16,
    /// Radius at which the light has faded out (0x8).
    pub outer_radius: i16,
    /// Colour (0xA).
    pub color: Rgb8,
    /// `1 / (outer_radius - inner_radius)` (0x10).
    pub inverse_range: f32,
    /// Set by the map set-up once the light is claimed; lights that were
    /// not claimed are released again (0x14).
    pub claimed: bool,
    /// Flags of the light; [`LightFlags::FREE`] marks a free slot (0x15).
    pub flags: LightFlags,
    /// What changed this frame (0x16).
    pub changed: Change,
    /// Whether the light is switched on (0x17). A byte: the setter stores
    /// its argument's low byte, and the lightings test it against 0.
    pub lit: u8,
    /// Set when the light was switched to 0 (0x18); cleared at the end of
    /// the frame.
    pub switched_off: bool,
    /// Set when the position or radii changed this frame (0x19).
    pub moved: bool,
}

impl PointLight {
    /// Whether the light is marked as changed and has a flag of `mask` (the
    /// mask is compared as a word).
    #[doc(alias = "func_800C8560")]
    pub fn changed_flags_match(&self, mask: i32) -> bool {
        self.changed != Change::Unchanged && (i32::from(self.flags.0) & mask) != 0
    }

    /// Whether the light is claimed.
    #[doc(alias = "func_800C8588")]
    pub fn is_claimed(&self) -> bool {
        self.claimed
    }

    /// The flags masked (`mask` is converted to a byte-sized AND on the
    /// flags as an unsigned word).
    #[doc(alias = "func_800C8594")]
    pub fn masked_flags(&self, mask: u32) -> i32 {
        (u32::from(self.flags.0) & mask) as i32
    }
}

/// Initialised data of the build that gives a light its defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightDefaults {
    /// Position of a new light (`D_8011A9CC`).
    pub new_position: Vec3,
    /// Inner and outer radius of a new light (`D_8011A9D8`).
    pub new_radii: [f32; 2],
    /// Colour of a new light (`D_8011A9E0`).
    pub new_color: [u32; 3],
    /// Position of a light that is reset (`D_8011A9EC`).
    pub reset_position: Vec3,
    /// Radii of a light that is reset (`D_8011A9F8`).
    pub reset_radii: [f32; 2],
    /// Colour of a light that is reset (`D_8011AA00`).
    pub reset_color: [u32; 3],
}

/// The map's directional light: its colour and its direction.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DirectionalLight {
    /// `D_8012AB1C`: the colour.
    pub color: IntVec3,
    /// `D_8012AB28`: the direction (unit length once set).
    pub direction: Vec3,
}

/// The light list and the global light state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightList {
    lights: Vec<PointLight>,
    /// `D_8012AB04`: the map's ambient colour (set from the map set-up).
    map_ambient_color: IntVec3,
    /// `D_8012AB10`: the map's second colour (set from the map set-up).
    map_secondary_color: IntVec3,
    /// `D_8012AB1C` and `D_8012AB28`.
    directional: DirectionalLight,
}

/// The fields of a [`LightList`], for code that restores a saved state
/// ([`LightList::from_parts`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LightListParts {
    /// The lights; light `n` is entry `n - 1`.
    pub lights: Vec<PointLight>,
    /// The map's ambient colour.
    pub map_ambient_color: IntVec3,
    /// The map's second colour (the tint).
    pub map_secondary_color: IntVec3,
    /// The map's directional light.
    pub directional: DirectionalLight,
}

impl LightList {
    /// An empty list with zeroed light state (the globals before the map
    /// set-up has run).
    pub fn new() -> LightList {
        LightList::default()
    }

    /// A list over existing lights (for the adapter and tests).
    pub fn from_parts(parts: LightListParts) -> LightList {
        let LightListParts {
            lights,
            map_ambient_color,
            map_secondary_color,
            directional,
        } = parts;
        LightList {
            lights,
            map_ambient_color,
            map_secondary_color,
            directional,
        }
    }

    /// Empties the vector of lights (the map set-up frees the vector and
    /// creates a new, empty one); the four global words are not touched.
    /// Added for `map_lights`.
    pub fn clear_lights(&mut self) {
        self.lights.clear();
    }

    /// The lights in slot order.
    pub fn lights(&self) -> &[PointLight] {
        &self.lights
    }

    /// The lights in slot order, mutable.
    pub fn lights_mut(&mut self) -> &mut [PointLight] {
        &mut self.lights
    }

    /// The light of an id.
    pub fn light(&self, id: LightId) -> &PointLight {
        &self.lights[id.index()]
    }

    /// The light of an id, mutable.
    pub fn light_mut(&mut self, id: LightId) -> &mut PointLight {
        &mut self.lights[id.index()]
    }

    /// The first light at or after the slot `first` that is in use, accepted
    /// by `accept`, and lit or switched off this frame.
    fn search_from(&self, first: usize, accept: impl Fn(&PointLight) -> bool) -> Option<LightId> {
        self.lights
            .iter()
            .enumerate()
            .skip(first)
            .find(|(_, light)| {
                !light.flags.is_free() && accept(light) && (light.lit != 0 || light.switched_off)
            })
            .map(|(index, _)| LightId::from_index(index))
    }

    /// The first light that is in use, accepted by `accept`, and lit or
    /// switched off this frame.
    #[doc(alias = "func_800C85A0")]
    #[doc(alias = "func_800C8760")]
    pub fn find_first(&self, accept: impl Fn(&PointLight) -> bool) -> Option<LightId> {
        self.search_from(0, accept)
    }

    /// As [`LightList::find_first`], starting with the light after `after`
    /// (the search is empty for an id at or beyond the end, and starts at
    /// the first light for the id 0, as the pointer arithmetic of the
    /// original does).
    #[doc(alias = "func_800C8678")]
    #[doc(alias = "func_800C878C")]
    pub fn find_next(
        &self,
        after: LightId,
        accept: impl Fn(&PointLight) -> bool,
    ) -> Option<LightId> {
        self.search_from(after.index().wrapping_add(1), accept)
    }

    /// Every light that [`LightList::find_first`] and
    /// [`LightList::find_next`] visit with `accept`, in slot order (the
    /// loop the callers of the original write with the two).
    pub fn matching<'a>(
        &'a self,
        accept: impl Fn(&PointLight) -> bool + 'a,
    ) -> impl Iterator<Item = LightId> + 'a {
        std::iter::successors(self.find_first(&accept), move |&id| {
            self.find_next(id, &accept)
        })
    }

    /// The map's ambient colour.
    #[doc(alias = "func_800C87B8")]
    pub fn map_ambient_color(&self) -> IntVec3 {
        self.map_ambient_color
    }

    /// The map's second colour.
    #[doc(alias = "func_800C87DC")]
    pub fn map_secondary_color(&self) -> IntVec3 {
        self.map_secondary_color
    }

    /// The position of a light as floats.
    ///
    /// The original declares its output as `Actor **`; it is a `f32[3]`.
    #[doc(alias = "func_800C8800")]
    pub fn position(&self, id: LightId) -> Vec3 {
        let mut position = Vec3::ZERO;
        short_to_float(&mut position, &self.light(id).position);
        position
    }

    /// The inner and the outer radius of a light.
    #[doc(alias = "func_800C883C")]
    pub fn radii(&self, id: LightId) -> [f32; 2] {
        let light = self.light(id);
        [f32::from(light.inner_radius), f32::from(light.outer_radius)]
    }

    /// The inner and outer radius of a light, and `1 / (outer - inner)`.
    #[doc(alias = "func_800C8898")]
    pub fn radii_and_inverse_range(&self, id: LightId) -> ([f32; 2], f32) {
        (self.radii(id), self.light(id).inverse_range)
    }

    /// The colour of a light, or black when it is switched off.
    #[doc(alias = "func_800C8900")]
    pub fn color_or_black(&self, id: LightId) -> IntRgb {
        let light = self.light(id);
        if light.lit == 0 {
            IntRgb::default()
        } else {
            IntRgb {
                r: i32::from(light.color.r),
                g: i32::from(light.color.g),
                b: i32::from(light.color.b),
            }
        }
    }

    /// The colour and the direction of the directional light (the original
    /// writes them through two pointers, either of which may be NULL).
    #[doc(alias = "func_800C8960")]
    pub fn directional_light(&self) -> DirectionalLight {
        self.directional
    }

    /// The flags of a light.
    #[doc(alias = "func_800C89A8")]
    pub fn flags(&self, id: LightId) -> LightFlags {
        self.light(id).flags
    }

    /// Whether the light moved this frame.
    #[doc(alias = "func_800C89D8")]
    pub fn moved(&self, id: LightId) -> bool {
        self.light(id).moved
    }

    /// Ends the frame for every light in use: a light marked
    /// [`Change::Released`] is released, any other has its change cleared;
    /// the switched-off and moved flags are cleared.
    #[doc(alias = "func_800C8A08")]
    pub fn end_frame(&mut self) {
        for light in self
            .lights
            .iter_mut()
            .filter(|light| !light.flags.is_free())
        {
            if light.changed == Change::Released {
                light.flags = LightFlags::FREE;
            } else {
                light.changed = Change::Unchanged;
            }
            light.switched_off = false;
            light.moved = false;
        }
    }

    /// Allocates a light: the first free slot, or a new one at the end, set
    /// to the defaults for a new light. Returns its id.
    #[doc(alias = "func_800C8A98")]
    pub fn allocate(&mut self, defaults: &LightDefaults) -> LightId {
        let index = match self.lights.iter().position(|light| light.flags.is_free()) {
            Some(index) => index,
            None => {
                self.lights.push(PointLight::default());
                self.lights.len() - 1
            }
        };
        let light = &mut self.lights[index];
        light.flags = LightFlags::NEW;
        light.changed = Change::Changed;
        light.lit = 1;
        light.claimed = false;
        light.switched_off = false;
        light.moved = false;
        let id = LightId::from_index(index);
        self.set_position(id, &defaults.new_position);
        self.set_radii(id, &defaults.new_radii);
        self.set_color(id, &defaults.new_color);
        id
    }

    /// Resets a light to the defaults for a reset light and marks it to be
    /// released at the end of the frame.
    #[doc(alias = "func_800C8B84")]
    pub fn reset_to_defaults(&mut self, id: LightId, defaults: &LightDefaults) {
        self.set_position(id, &defaults.reset_position);
        self.set_radii(id, &defaults.reset_radii);
        self.set_color(id, &defaults.reset_color);
        self.light_mut(id).changed = Change::Released;
    }

    /// The number of slots, used or free.
    #[doc(alias = "func_800C8BF4")]
    pub fn slot_count(&self) -> i32 {
        self.lights.len() as i32
    }

    /// The number of lights that are in use and claimed.
    #[doc(alias = "func_800C8C18")]
    pub fn claimed_count(&self) -> i32 {
        self.lights
            .iter()
            .filter(|light| !light.flags.is_free() && light.claimed)
            .count() as i32
    }

    /// Sets the map's ambient colour.
    #[doc(alias = "func_800C8C90")]
    pub fn set_map_ambient_color(&mut self, color: &IntVec3) {
        self.map_ambient_color = *color;
    }

    /// Sets the map's second colour (the map set-up writes `D_8012AB10`
    /// directly). Added for `map_lights`.
    pub fn set_map_secondary_color(&mut self, color: &IntVec3) {
        self.map_secondary_color = *color;
    }

    /// Sets the position of a light; marks it changed and moved when the
    /// position (truncated to whole units) differs.
    #[doc(alias = "func_800C8CB8")]
    pub fn set_position(&mut self, id: LightId, position: &Vec3) {
        let light = self.light_mut(id);
        let mut new_position = ShortVec3::default();
        float_to_short(&mut new_position, position);
        if light.position != new_position {
            light.position = new_position;
            light.changed = Change::Changed;
            light.moved = true;
        }
    }

    /// Sets the inner and outer radius of a light and the inverse of their
    /// difference. The outer radius is raised to the inner one, and made one
    /// larger when they are equal. Marks the light changed and moved when a
    /// radius differs.
    ///
    /// The original then lowers the inner radius to the outer one when the
    /// outer is smaller, which can no longer hold; the port leaves that test
    /// out.
    #[doc(alias = "func_800C8D4C")]
    pub fn set_radii(&mut self, id: LightId, radii: &[f32; 2]) {
        let light = self.light_mut(id);
        let inner = truncate_to_i32(radii[0]) as i16;
        let mut outer = truncate_to_i32(radii[1]) as i16;
        if outer < inner {
            outer = inner;
        }
        if inner == outer {
            outer = outer.wrapping_add(1);
        }
        if light.inner_radius != inner || light.outer_radius != outer {
            light.inner_radius = inner;
            light.outer_radius = outer;
            light.inverse_range = 1.0f32 / (i32::from(outer) - i32::from(inner)) as f32;
            light.changed = Change::Changed;
            light.moved = true;
        }
    }

    /// As [`LightList::set_radii`] with the two radii as arguments.
    #[doc(alias = "func_800C8E54")]
    pub fn set_radii_pair(&mut self, id: LightId, inner: f32, outer: f32) {
        self.set_radii(id, &[inner, outer]);
    }

    /// Sets the colour of a light from three words (each compared with, and
    /// stored in, a byte); marks it changed when a channel differs.
    #[doc(alias = "func_800C8E84")]
    #[doc(alias = "func_800C8FB0")]
    pub fn set_color(&mut self, id: LightId, rgb: &[u32; 3]) {
        let light = self.light_mut(id);
        if u32::from(light.color.r) != rgb[0]
            || u32::from(light.color.g) != rgb[1]
            || u32::from(light.color.b) != rgb[2]
        {
            light.color = Rgb8 {
                r: rgb[0] as u8,
                g: rgb[1] as u8,
                b: rgb[2] as u8,
            };
            light.changed = Change::Changed;
        }
    }

    /// Sets the colour and direction of the directional light; a `None`
    /// (NULL) part is left alone. The direction is normalised.
    #[doc(alias = "func_800C8F08")]
    pub fn set_directional_light(&mut self, color: Option<&IntVec3>, direction: Option<&Vec3>) {
        if let Some(color) = color {
            self.directional.color = *color;
        }
        if let Some(direction) = direction {
            self.directional.direction = *direction;
            normalize(&mut self.directional.direction);
        }
    }

    /// Sets the flags of a light; marks it changed when they differ. The
    /// flags are stored as a byte (the argument is compared as a word).
    #[doc(alias = "func_800C8F64")]
    pub fn set_flags(&mut self, id: LightId, flags: i32) {
        let light = self.light_mut(id);
        if flags != i32::from(light.flags.0) {
            light.flags = LightFlags(flags as u8);
            light.changed = Change::Changed;
        }
    }

    /// Switches a light on or off (`value` is stored as a byte). An
    /// unchanged light is marked changed when the stored byte differs from
    /// `value` (compared as a word); switching to 0 marks the light as
    /// switched off.
    #[doc(alias = "func_800C8FE0")]
    pub fn set_lit(&mut self, id: LightId, value: i32) {
        let light = self.light_mut(id);
        if light.changed == Change::Unchanged && i32::from(light.lit) != value {
            light.changed = Change::Changed;
        }
        light.lit = value as u8;
        if value == 0 {
            light.switched_off = true;
        }
    }

    /// Whether the light is switched on (the byte).
    #[doc(alias = "func_800C9044")]
    pub fn lit(&self, id: LightId) -> u8 {
        self.light(id).lit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> LightDefaults {
        LightDefaults {
            new_position: Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            new_radii: [10.0, 20.0],
            new_color: [255, 128, 0],
            reset_position: Vec3::default(),
            reset_radii: [0.0, 0.0],
            reset_color: [0, 0, 0],
        }
    }

    #[test]
    fn allocate_reuses_the_first_free_slot() {
        let mut list = LightList::new();
        let a = list.allocate(&defaults());
        let b = list.allocate(&defaults());
        assert_eq!((a, b), (LightId(1), LightId(2)));
        list.lights_mut()[0].flags = LightFlags::FREE;
        assert_eq!(list.allocate(&defaults()), LightId(1));
        assert_eq!(list.slot_count(), 2);
    }

    #[test]
    fn radii_are_ordered_and_never_equal() {
        let mut list = LightList::new();
        let id = list.allocate(&defaults());
        list.set_radii(id, &[50.0, 10.0]);
        assert_eq!(list.light(id).outer_radius, 51);
        assert_eq!(list.light(id).inner_radius, 50);
        assert_eq!(list.light(id).inverse_range, 1.0);
    }

    #[test]
    fn end_frame_releases_marked_lights() {
        let mut list = LightList::new();
        let id = list.allocate(&defaults());
        list.reset_to_defaults(id, &defaults());
        assert_eq!(list.light(id).changed, Change::Released);
        list.end_frame();
        assert!(list.light(id).flags.is_free());
    }

    #[test]
    fn the_searches_skip_free_dark_and_rejected_lights() {
        let mut list = LightList::new();
        for _ in 0..5 {
            list.allocate(&defaults());
        }
        let lights = list.lights_mut();
        lights[0].flags = LightFlags::FREE;
        lights[1].flags = LightFlags::STATIC;
        lights[2].lit = 0;
        lights[3].lit = 0;
        lights[3].switched_off = true;
        let object = |light: &PointLight| light.flags.intersects(LightFlags::OBJECT);
        let found: Vec<LightId> = list.matching(object).collect();
        assert_eq!(found, [LightId(4), LightId(5)]);
        assert_eq!(list.find_first(object), Some(LightId(4)));
        assert_eq!(list.find_next(LightId(0), object), Some(LightId(4)));
        assert_eq!(list.find_next(LightId(5), object), None);
    }
}
