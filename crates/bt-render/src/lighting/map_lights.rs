//! The map's light set-up: the defaults of the light state, the lights block
//! of the map's set-up stream, and two queries on the light list.
//!
//! Ported from `overlays/gc/lightsDll.c` (decomp `dd255b2`, overlay
//! `gclightsDll`): `func_80800000_gclightsDll` and
//! `gclightsDll_entrypoint_0` to `_5`, and from the five wrappers of the
//! resident `core2/1EA1DA0.c` that call them with the address of the light
//! list (`func_800C90AC`, `func_800C90D0`, `func_800C90F4`, `func_800C911C`,
//! `func_800C9128`). The light list itself is
//! [`LightList`].
//!
//! # What the original does
//!
//! The overlay is the map set-up of the light list. `entrypoint_0` creates
//! the vector of lights (`vector_new(0x1C, 1)`) and gives the light state its
//! map defaults (ambient colour, second colour, the directional light);
//! `entrypoint_1` frees the vector; `func_80800000` does both.
//! `entrypoint_2` parses the lights block of the map's set-up stream: a
//! sequence of tagged records ends at the tag 0. A record is a point light
//! (tags 1 to 4 and an optional flag byte, tag 7), the ambient colour
//! (tag 5), the second colour (tag 6), a light that is only reserved (tag 8:
//! it is released again after the block, through the defaults of a reset
//! light), the directional light (tag 9) or a colour that is read and thrown
//! away (tag 10). `entrypoint_3` returns the id of the claimed, switched-on
//! light nearest to a point; `entrypoint_4` makes a new light and claims it;
//! `entrypoint_5` sets the second colour.
//!
//! # Rust shape
//!
//! The functions take the [`LightList`] (the vector and the four global words
//! of `D_8012AB00`); the wrappers of `core2/1EA1DA0.c` only pass its address
//! and become the same functions (their names are aliases), except
//! `func_800C911C`, which returns that address: [`light_list_handle`]. The
//! overlay's initialised data (`D_80800560`, `D_8080056C`, `D_80800578`) is
//! ROM content: [`MapLightDefaults`], an argument. The stream is the reader of
//! `bt_assets::level::stream` (`gsmaker_entrypoint_16/17/20/22`).
//!
//! # Equivalence decisions
//!
//! - **`entrypoint_1` has no argument in `func_80800000`.** The call
//!   `gclightsDll_entrypoint_1()` passes nothing; the register still holds
//!   `lights`, so it frees the vector that `lights` points to \[A\]. The port
//!   passes the list.
//! - **The temporary vector of reserved ids** (`vector_new(4, 0x10)`, grown by
//!   five when it is full, freed at the end of `entrypoint_2`) is a `Vec`.
//!   The heap blocks it takes are not observable.
//! - **Missing returns.** `entrypoint_1`, `entrypoint_5` and the wrappers
//!   `func_800C90D0`, `func_800C90F4` and `func_800C9128` (declared `int`,
//!   they have no `return` at all) leave a leftover in `$v0`; the port
//!   returns nothing for the first three and the nearest light's id for the
//!   last, which is the value of `entrypoint_3` (`func_800C9128` forwards
//!   through a call without `return`, so its `$v0` is the callee's: \[A\]).
//! - **Light positions.** `entrypoint_3` declares the position of a light as
//!   `s32[3]` and passes it to `func_800EE88C`, which reads three `s16`: the
//!   port reads the `s16` position (the view is wrong, a decomp artefact).
//! - **The unused local** `unused_slot0` and the empty `if (1)` blocks of the
//!   decomp are match scaffolding and do not appear.
//! - **Malformed streams.** A record whose tag matches but whose payload tag
//!   does not falls through to the next test of the chain, with the stream's
//!   one-tag look-ahead, exactly as the original's `else if` chain does.
//! - **Deferred comparison.** `parse_lights` (`gclightsDll_entrypoint_2`,
//!   `func_800C90F4`) is ported and unit-tested but not compared against the
//!   original: it calls the stream reader, an overlay (`gsmaker`) that cannot
//!   be loaded next to this one, and a stub could not give different answers
//!   for different tags in one call (VERIFICATION §3).

use crate::lighting::light_list::{LightDefaults, LightFlags, LightId, LightList};
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::{IntVec3, Vec3, distance, short_to_float};

/// The tags of the lights block of the set-up stream.
mod tag {
    /// The end of the block.
    pub const END: u8 = 0;
    /// A point light (followed by position, radii and colour).
    pub const POINT_LIGHT: u8 = 1;
    /// The position of a light (three floats).
    pub const POSITION: u8 = 2;
    /// The radii of a light (two floats).
    pub const RADII: u8 = 3;
    /// A colour (three words).
    pub const COLOR: u8 = 4;
    /// The map's ambient colour.
    pub const AMBIENT: u8 = 5;
    /// The map's second colour.
    pub const SECOND_COLOR: u8 = 6;
    /// The flags of a point light.
    pub const FLAGS: u8 = 7;
    /// A light that is reserved and released after the block.
    pub const RESERVED_LIGHT: u8 = 8;
    /// The directional light.
    pub const DIRECTIONAL: u8 = 9;
    /// A colour that is read and thrown away.
    pub const IGNORED_COLOR: u8 = 10;
}

/// The defaults the map set-up gives the light state: the initialised data of
/// the overlay (`D_80800560`, `D_8080056C`, `D_80800578`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapLightDefaults {
    /// The map's ambient colour (`D_80800560`).
    pub ambient_color: IntVec3,
    /// The map's second colour, and the colour of the directional light
    /// (`D_8080056C`: both read the same three words).
    pub second_color: IntVec3,
    /// The direction of the directional light (`D_80800578`).
    pub direction: Vec3,
}

/// Creates the light vector and gives the light state its defaults.
///
/// The ambient colour is the first default, the second colour and the
/// colour of the directional light are the second, and the direction is
/// normalised by the light list.
#[doc(alias = "gclightsDll_entrypoint_0")]
#[doc(alias = "func_800C90AC")]
pub fn create_light_list(list: &mut LightList, defaults: &MapLightDefaults) {
    list.clear_lights();
    list.set_map_ambient_color(&defaults.ambient_color);
    set_map_secondary_color(list, &defaults.second_color);
    list.set_directional_light(Some(&defaults.second_color), Some(&defaults.direction));
}

/// Frees the light vector.
#[doc(alias = "gclightsDll_entrypoint_1")]
#[doc(alias = "func_800C90D0")]
pub fn free_light_list(list: &mut LightList) {
    list.clear_lights();
}

/// Frees the vector and creates it again with the defaults.
#[doc(alias = "func_80800000_gclightsDll")]
pub fn reset_light_list(list: &mut LightList, defaults: &MapLightDefaults) {
    free_light_list(list);
    create_light_list(list, defaults);
}

/// Sets the map's second colour.
#[doc(alias = "gclightsDll_entrypoint_5")]
pub fn set_map_secondary_color(list: &mut LightList, color: &IntVec3) {
    list.set_map_secondary_color(color);
}

/// The light list the wrappers of `core2/1EA1DA0.c` work on: the original
/// returns the address of `D_8012AB00`, the port the list itself.
#[doc(alias = "func_800C911C")]
pub fn light_list_handle(list: &mut LightList) -> &mut LightList {
    list
}

/// Makes a new light and claims it: the flags of every light that is not
/// claimed are cleared first (so its slot is free), then the first free slot
/// is allocated; the light is marked claimed with the flags 0xD.
#[doc(alias = "gclightsDll_entrypoint_4")]
pub fn new_light(list: &mut LightList, defaults: &LightDefaults) -> LightId {
    for light in list.lights_mut() {
        if !light.claimed {
            light.flags = LightFlags::FREE;
        }
    }
    let id = list.allocate(defaults);
    let light = list.light_mut(id);
    light.claimed = true;
    light.flags = LightFlags::NEW_CLAIMED;
    id
}

/// The id of the claimed, switched-on light with flags that is nearest to
/// `position` (the original returns 0 for none). Of two equally near lights
/// the first is returned.
#[doc(alias = "gclightsDll_entrypoint_3")]
#[doc(alias = "func_800C9128")]
pub fn nearest_light(list: &LightList, position: &Vec3) -> Option<LightId> {
    let mut nearest: Option<(LightId, f32)> = None;
    for (light, number) in list.lights().iter().zip(1..) {
        if !light.flags.is_free() && light.claimed && light.lit != 0 {
            let mut light_position = Vec3::ZERO;
            short_to_float(&mut light_position, &light.position);
            let dist = distance(position, &light_position);
            if nearest.is_none_or(|(_, nearest_distance)| dist < nearest_distance) {
                nearest = Some((LightId(number), dist));
            }
        }
    }
    nearest.map(|(id, _)| id)
}

/// Reads three words after `tag`.
fn expect_words(stream: &mut Reader, tag: u8) -> Option<[u32; 3]> {
    let mut words = [0u32; 3];
    stream.expect_u32s(tag, &mut words).then_some(words)
}

/// Parses the lights block of the map's set-up stream into the light list:
/// resets the list to the map defaults, adds the lights and colours of the
/// block in order, and releases the reserved lights at the end.
///
/// # Panics
///
/// On a tag that no record kind reads: the original offers it to the kinds
/// again and again and never returns; the port stops.
#[doc(alias = "gclightsDll_entrypoint_2")]
#[doc(alias = "func_800C90F4")]
pub fn parse_lights(
    list: &mut LightList,
    stream: &mut Reader,
    light_defaults: &LightDefaults,
    map_defaults: &MapLightDefaults,
) {
    let mut reserved: Vec<LightId> = Vec::new();
    reset_light_list(list, map_defaults);
    while !stream.next_tag_is(tag::END) {
        let before = (stream.position(), stream.peeked());
        parse_record(list, stream, light_defaults, &mut reserved);
        assert!(
            (stream.position(), stream.peeked()) != before,
            "no record of the lights block reads the tag {:?}",
            before.1
        );
    }
    for id in reserved {
        list.reset_to_defaults(id, light_defaults);
    }
}

fn int3(words: [u32; 3]) -> IntVec3 {
    IntVec3 {
        x: words[0] as i32,
        y: words[1] as i32,
        z: words[2] as i32,
    }
}

fn float3(words: [u32; 3]) -> Vec3 {
    Vec3 {
        x: f32::from_bits(words[0]),
        y: f32::from_bits(words[1]),
        z: f32::from_bits(words[2]),
    }
}

/// One record of the block: the original tries the record kinds one after
/// the other, and a tag that matches but whose payload does not falls
/// through to the next kind.
fn parse_record(
    list: &mut LightList,
    stream: &mut Reader,
    light_defaults: &LightDefaults,
    reserved: &mut Vec<LightId>,
) {
    if point_light_record(list, stream, light_defaults) {
        return;
    }
    if stream.next_tag_is(tag::AMBIENT)
        && let Some(color) = expect_words(stream, tag::COLOR)
    {
        list.set_map_ambient_color(&int3(color));
        return;
    }
    if stream.next_tag_is(tag::SECOND_COLOR)
        && let Some(color) = expect_words(stream, tag::COLOR)
    {
        set_map_secondary_color(list, &int3(color));
        return;
    }
    if stream.next_tag_is(tag::RESERVED_LIGHT) {
        reserved.push(new_light(list, light_defaults));
        return;
    }
    if stream.next_tag_is(tag::DIRECTIONAL)
        && let Some(direction) = expect_words(stream, tag::POSITION)
        && let Some(color) = expect_words(stream, tag::COLOR)
    {
        list.set_directional_light(Some(&int3(color)), Some(&float3(direction)));
        return;
    }
    if stream.next_tag_is(tag::IGNORED_COLOR) {
        let _ = expect_words(stream, tag::COLOR);
    }
}

/// A point light: its tag, position, radii and colour, and an optional flag
/// byte. Whether the record was complete.
fn point_light_record(
    list: &mut LightList,
    stream: &mut Reader,
    light_defaults: &LightDefaults,
) -> bool {
    if !stream.next_tag_is(tag::POINT_LIGHT) {
        return false;
    }
    let Some(position) = expect_words(stream, tag::POSITION) else {
        return false;
    };
    let mut radii = [0u32; 2];
    if !stream.expect_u32s(tag::RADII, &mut radii) {
        return false;
    }
    let Some(color) = expect_words(stream, tag::COLOR) else {
        return false;
    };
    let id = new_light(list, light_defaults);
    list.set_position(id, &float3(position));
    list.set_radii(id, &[f32::from_bits(radii[0]), f32::from_bits(radii[1])]);
    list.set_color(id, &color);
    if let Some(flags) = stream.expect_u8(tag::FLAGS) {
        list.set_flags(id, i32::from(flags));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lighting::light_list::Change;
    use bt_assets::level::stream::Writer;

    fn light_defaults() -> LightDefaults {
        LightDefaults {
            new_position: Vec3::ZERO,
            new_radii: [1.0, 2.0],
            new_color: [9, 9, 9],
            reset_position: Vec3::ZERO,
            reset_radii: [0.0, 0.0],
            reset_color: [0, 0, 0],
        }
    }

    fn map_defaults() -> MapLightDefaults {
        MapLightDefaults {
            ambient_color: IntVec3 { x: 1, y: 2, z: 3 },
            second_color: IntVec3 {
                x: 255,
                y: 255,
                z: 255,
            },
            direction: Vec3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        }
    }

    fn words(values: [f32; 3]) -> [u32; 3] {
        values.map(f32::to_bits)
    }

    #[test]
    fn the_block_is_parsed_in_order() {
        let mut out = Writer::new();
        out.write_tag(tag::POINT_LIGHT);
        out.write_tagged_u32s(tag::POSITION, &words([10.0, 20.0, 30.0]));
        out.write_tagged_u32s(tag::RADII, &[5.0f32.to_bits(), 50.0f32.to_bits()]);
        out.write_tagged_u32s(tag::COLOR, &[200, 100, 50]);
        out.write_tagged_u8(tag::FLAGS, 3);
        out.write_tag(tag::AMBIENT);
        out.write_tagged_u32s(tag::COLOR, &[7, 8, 9]);
        out.write_tag(tag::RESERVED_LIGHT);
        out.write_tag(tag::IGNORED_COLOR);
        out.write_tagged_u32s(tag::COLOR, &[1, 1, 1]);
        out.write_tag(tag::END);
        let mut stream = Reader::from_memory(out.finish());
        let mut list = LightList::new();
        parse_lights(&mut list, &mut stream, &light_defaults(), &map_defaults());
        assert_eq!(list.lights().len(), 2);
        let first = list.light(LightId(1));
        assert_eq!((first.position.x, first.position.z), (10, 30));
        assert_eq!((first.inner_radius, first.outer_radius), (5, 50));
        assert_eq!(first.color.g, 100);
        assert_eq!((first.claimed, first.flags), (true, LightFlags(3)));
        assert_eq!(list.map_ambient_color(), IntVec3 { x: 7, y: 8, z: 9 });
        // The reserved light is released again at the end of the block.
        let reserved = list.light(LightId(2));
        assert_eq!(
            (reserved.claimed, reserved.flags, reserved.changed),
            (true, LightFlags::NEW_CLAIMED, Change::Released)
        );
        assert_eq!(list.directional_light().direction.x, 1.0);
    }

    #[test]
    fn a_record_with_a_wrong_payload_falls_through() {
        // A point light without its colour: the tag that follows (the
        // ambient colour) is taken by the next test of the chain, and no light
        // is made.
        let mut out = Writer::new();
        out.write_tag(tag::POINT_LIGHT);
        out.write_tagged_u32s(tag::POSITION, &words([1.0, 2.0, 3.0]));
        out.write_tagged_u32s(tag::RADII, &[1, 2]);
        out.write_tag(tag::AMBIENT);
        out.write_tagged_u32s(tag::COLOR, &[4, 5, 6]);
        out.write_tag(tag::END);
        let mut stream = Reader::from_memory(out.finish());
        let mut list = LightList::new();
        parse_lights(&mut list, &mut stream, &light_defaults(), &map_defaults());
        assert!(list.lights().is_empty());
        assert_eq!(list.map_ambient_color(), IntVec3 { x: 4, y: 5, z: 6 });
    }

    #[test]
    fn new_light_clears_unclaimed_slots_first() {
        let mut list = LightList::new();
        let a = new_light(&mut list, &light_defaults());
        list.lights_mut()[0].claimed = false;
        let b = new_light(&mut list, &light_defaults());
        assert_eq!((a, b), (LightId(1), LightId(1)));
        assert_eq!(list.light(b).flags, LightFlags::NEW_CLAIMED);
    }

    #[test]
    fn the_nearest_light_wins_and_the_first_of_equals() {
        let mut list = LightList::new();
        for x in [100, 10, 10] {
            let id = new_light(&mut list, &light_defaults());
            list.light_mut(id).position.x = x;
        }
        assert_eq!(nearest_light(&list, &Vec3::ZERO), Some(LightId(2)));
        list.lights_mut()[1].lit = 0;
        assert_eq!(nearest_light(&list, &Vec3::ZERO), Some(LightId(3)));
        list.lights_mut()[2].flags = LightFlags::FREE;
        assert_eq!(nearest_light(&list, &Vec3::ZERO), Some(LightId(1)));
    }
}
