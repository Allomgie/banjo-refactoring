//! Colours as small vectors: the copies, conversions, scaling, clamping and
//! interpolations of RGB and RGBA colours in their byte and integer forms.
//!
//! Ported from `core2/1ECBCC0.c` (the original's `ml_mtx_color`): the 20
//! colour functions of its 32. The 11 matrix functions of the same TU are in
//! [`matrix`](crate::math::matrix), and `func_800F2984` (the look-at matrix)
//! is not ported here (the mapping gives it to `bt_render::camera`). The
//! callers are the render-state cache (`core2/1EC0F10.c`), the sprite
//! renderer (`core2/1EBB4F0.c`), the lighting and fading code of the actors
//! and many overlays.
//!
//! # Types
//!
//! The original has no colour type: it passes `u8 *` and `s32[3]` /
//! `s32[4]` arrays, in some places declared `u32[4]`, and some of its
//! signatures declare `s32` for a pointer. A colour is not a vector: its
//! channels have names, and it is scaled, blended and clamped, never used in
//! the vector operations (products, lengths, rotations). So the port does not
//! reuse [`IntVec3`]. Four small structs with named
//! channels model the original's four array shapes: [`Rgb8`] and [`Rgba8`]
//! (bytes) and [`IntRgb`] and [`IntRgba`] (`i32` channels, which hold
//! 0 to 255 in the game, but are not limited to it). The in-memory layout is
//! not modelled; the channels keep the order red, green, blue, alpha.
//!
//! # Shape of the functions
//!
//! The destination is a `&mut` argument and comes first, the sources are `&`
//! arguments, and the channels are written in the original's order, so a
//! trap in a later channel leaves the earlier ones written. The names say
//! what the functions do; the original names are `#[doc(alias)]`.
//!
//! # Equivalence decisions
//!
//! - **Stores into a byte from an `int`** (`func_800F2F20`, `func_800F2F3C`,
//!   `func_800F31EC`, `func_800F31FC`) keep the low eight bits (`as u8`); the
//!   original does not clamp (the clamping versions are `func_800F35AC` and
//!   `func_800F362C`).
//! - **Stores into a byte from a `float`** (`func_800F2FD0`,
//!   `func_800F3320`). IDO compiles `(u8) value` to the sequence for
//!   conversion to *unsigned*: the value is truncated to an `i32` (the
//!   console stops the game for a value outside the `i32` range, a NaN or a
//!   subnormal, as for any float-to-int conversion; here
//!   [`truncate_to_i32`] panics), and a **negative** result becomes
//!   `0xFFFFFFFF`, so its byte is **255**, where a plain cast would wrap
//!   (-1 would also give 255, but -2 would give 254). The other results keep
//!   their low eight bits. The port's `float_to_byte` is that sequence. The
//!   oracle test compares it (the first Qwen draft of the module wrapped the
//!   negative results; see the report).
//! - **Float-to-int conversions** (`func_800F2F60`, `func_800F3214`) convert
//!   the `f32` result with [`truncate_to_i32`] (R-4.5b). The integer
//!   difference `to - from` of `func_800F3214` wraps like the machine code
//!   (`wrapping_sub`) before it is converted to `f32`.
//! - **Missing return values.** `func_800F2EE0`, `func_800F2EFC`,
//!   `func_800F2F60`, `func_800F31DC`, `func_800F31EC` and `func_800F31FC` are
//!   declared `s32` and `func_800F2EA0`, `func_800F2EBC`, `func_800F2F20` and
//!   `func_800F2F3C` have the implicit `int` type, and none has a `return`;
//!   no caller reads a value, and the port returns nothing.
//!   `func_800F36D4` has no `return` on its unequal paths; the value it
//!   leaves in `$v0` there is 0 (the oracle compares the register), and the
//!   port returns `false`.
//! - **Copies and comparisons.** `func_800F2E60`, `func_800F2E7C` and
//!   `func_800F36D4` do what `func_800EE830` (`copy_int`) and
//!   `func_800EED58` (`equal_int`) of the vector library do for integer
//!   triples, and `func_800F371C` compares four words. They are kept as
//!   colour functions on the colour types, because the values are colours
//!   (the callers pass light colours, vertex colours and the render state's
//!   prim colour) and the vector library's types are not.
//!   `func_800F371C` compares `u32` words in the C; equality of the words is
//!   the same for the `i32` channels.
//! - **Pointers passed as `s32`.** `func_800F32D4` declares `dst`, `from` and
//!   `to` as `s32` and passes them to `func_800F3214`, which takes pointers:
//!   they are the colours.
//! - **Time interpolation.** `func_800F32D4` divides `elapsed` by
//!   `duration`. A zero duration gives infinity (limited to 1 by the compare)
//!   or, with a zero `elapsed`, NaN: the console stops at that invalid
//!   division, and the port computes the NaN and panics in the conversion of
//!   [`lerp_int_rgb`], before it has stored anything. The spec keeps the
//!   duration above zero, and the function has no caller.
//!
//! # Functions without a caller
//!
//! `func_800F32D4`, `func_800F35AC` and `func_800F362C` have no caller in the
//! game (decomp `dd255b2`); their docs say so.

use crate::math::float::truncate_to_i32;
use crate::math::vec3::IntVec3;

/// A colour of three bytes: red, green and blue (catalogue entry `Rgb8`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rgb8 {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
}

impl Rgb8 {
    /// A colour from its channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Rgb8 {
        Rgb8 { r, g, b }
    }
}

/// A colour of four bytes: red, green, blue and alpha (catalogue entry
/// `Rgba8`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rgba8 {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha.
    pub a: u8,
}

impl Rgba8 {
    /// A colour from its channels.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Rgba8 {
        Rgba8 { r, g, b, a }
    }
}

/// A colour of three `i32` channels: red, green and blue (catalogue entry
/// `IntRgb`). The game keeps 0 to 255 in them, but intermediate colours
/// (a lerp, a scaled colour) can leave that range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IntRgb {
    /// Red.
    pub r: i32,
    /// Green.
    pub g: i32,
    /// Blue.
    pub b: i32,
}

impl IntRgb {
    /// A colour from its channels.
    pub const fn new(r: i32, g: i32, b: i32) -> IntRgb {
        IntRgb { r, g, b }
    }
}

impl From<IntRgb> for IntVec3 {
    /// The channels as the components x, y, z: the form of the structures
    /// that keep a colour in an `s32[3]` beside vectors (the light list and
    /// the light sets of `bt_render`).
    fn from(color: IntRgb) -> IntVec3 {
        IntVec3 {
            x: color.r,
            y: color.g,
            z: color.b,
        }
    }
}

impl From<IntRgb> for [i32; 3] {
    /// The channels in the order red, green, blue: the `s32[3]` of the
    /// original's colour arrays.
    fn from(color: IntRgb) -> [i32; 3] {
        [color.r, color.g, color.b]
    }
}

/// A colour of four `i32` channels: red, green, blue and alpha (catalogue
/// entry `IntRgba`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IntRgba {
    /// Red.
    pub r: i32,
    /// Green.
    pub g: i32,
    /// Blue.
    pub b: i32,
    /// Alpha.
    pub a: i32,
}

impl IntRgba {
    /// A colour from its channels.
    pub const fn new(r: i32, g: i32, b: i32, a: i32) -> IntRgba {
        IntRgba { r, g, b, a }
    }
}

/// The interpolation parameter at which a colour lerp reports that it has
/// reached its target.
const LERP_DONE: f32 = 1.0;

/// The largest value of a colour channel.
const CHANNEL_MAX: i32 = 255;

/// The byte that the original stores for a `float` cast to `u8`.
///
/// IDO converts through the cast to unsigned: the value is truncated to an
/// `i32` and a negative result is replaced by `0xFFFFFFFF`, so a value of -1
/// or below stores 255; any other result stores its low eight bits.
///
/// # Panics
///
/// As [`truncate_to_i32`].
fn float_to_byte(value: f32) -> u8 {
    let truncated = truncate_to_i32(value);
    if truncated < 0 {
        u8::MAX
    } else {
        truncated as u8
    }
}

/// Copies an integer RGB colour.
///
/// Called by the light and fader overlays (`overlays/ch/light/fader.c`,
/// `ch/factory/light.c`, `ch/starspinner/ctrl.c`, `ch/hot/waterpoolbits.c`).
/// The same as assigning the struct, and as `func_800EE830` for a vector.
#[doc(alias = "func_800F2E60")]
pub fn copy_int_rgb(dst: &mut IntRgb, src: &IntRgb) {
    *dst = *src;
}

/// Copies an integer RGBA colour.
///
/// The one caller (`core2/1EC0F10.c`) caches the render state's prim colour
/// with it, declaring the words `u32`.
#[doc(alias = "func_800F2E7C")]
pub fn copy_int_rgba(dst: &mut IntRgba, src: &IntRgba) {
    *dst = *src;
}

/// Copies a byte RGB colour. The C returns nothing meaningful (implicit
/// `int` type).
#[doc(alias = "func_800F2EA0")]
pub fn copy_rgb8(dst: &mut Rgb8, src: &Rgb8) {
    *dst = *src;
}

/// Copies a byte RGBA colour. The C returns nothing meaningful (implicit
/// `int` type).
#[doc(alias = "func_800F2EBC")]
pub fn copy_rgba8(dst: &mut Rgba8, src: &Rgba8) {
    *dst = *src;
}

/// Widens a byte RGB colour to an integer one: each channel is zero-extended,
/// so `0..=255`.
#[doc(alias = "func_800F2EE0")]
pub fn rgb8_to_int_rgb(dst: &mut IntRgb, src: &Rgb8) {
    dst.r = i32::from(src.r);
    dst.g = i32::from(src.g);
    dst.b = i32::from(src.b);
}

/// Widens a byte RGBA colour to an integer one: each channel is
/// zero-extended, so `0..=255`.
///
/// The render-state cache (`core2/1EC0F10.c`) uses it to compare a new prim
/// colour with the cached one.
#[doc(alias = "func_800F2EFC")]
pub fn rgba8_to_int_rgba(dst: &mut IntRgba, src: &Rgba8) {
    dst.r = i32::from(src.r);
    dst.g = i32::from(src.g);
    dst.b = i32::from(src.b);
    dst.a = i32::from(src.a);
}

/// Narrows an integer RGB colour to bytes: each channel keeps its low eight
/// bits, so a channel outside `0..=255` wraps. See [`clamp_int_rgb_to_rgb8`]
/// for the version that clamps.
#[doc(alias = "func_800F2F20")]
pub fn int_rgb_to_rgb8(dst: &mut Rgb8, src: &IntRgb) {
    dst.r = src.r as u8;
    dst.g = src.g as u8;
    dst.b = src.b as u8;
}

/// Narrows an integer RGBA colour to bytes: each channel keeps its low eight
/// bits, so a channel outside `0..=255` wraps. See
/// [`clamp_int_rgba_to_rgba8`] for the version that clamps.
#[doc(alias = "func_800F2F3C")]
pub fn int_rgba_to_rgba8(dst: &mut Rgba8, src: &IntRgba) {
    dst.r = src.r as u8;
    dst.g = src.g as u8;
    dst.b = src.b as u8;
    dst.a = src.a as u8;
}

/// Scales an integer RGB colour: each channel is converted to `f32`,
/// multiplied by `scale` and truncated to an `i32`. A channel is written
/// before the next one is converted.
///
/// The callers (`overlays/ch/volcanobits.c`, `anglerboss.c`, `fire/fx.c`,
/// `flamer.c`, `light/fader.c`) scale light colours of `0..=255` by a random
/// factor or a fade. The C returns nothing meaningful (declared `s32`).
///
/// # Panics
///
/// If a product is NaN, infinite, subnormal or beyond the `i32` range (see
/// [`truncate_to_i32`]); the channels before it are written.
#[doc(alias = "func_800F2F60")]
pub fn scale_int_rgb(dst: &mut IntRgb, src: &IntRgb, scale: f32) {
    dst.r = truncate_to_i32(src.r as f32 * scale);
    dst.g = truncate_to_i32(src.g as f32 * scale);
    dst.b = truncate_to_i32(src.b as f32 * scale);
}

/// Scales a byte RGB colour: each channel is converted to `f32`, multiplied by
/// `scale` and stored as a byte by the original's conversion
/// (`float_to_byte`): a negative product gives 255, a product of 256 or more
/// keeps its low eight bits.
///
/// The callers (`overlays/ch/boiler/id.c`, `powerhutwity.c`,
/// `starspinner/ctrl.c`) scale by a pulse or progress in `0.0..=1.0`.
///
/// # Panics
///
/// If a product is NaN, infinite, subnormal or beyond the `i32` range; the
/// channels before it are written.
#[doc(alias = "func_800F2FD0")]
pub fn scale_rgb8(dst: &mut Rgb8, src: &Rgb8, scale: f32) {
    dst.r = float_to_byte(f32::from(src.r) * scale);
    dst.g = float_to_byte(f32::from(src.g) * scale);
    dst.b = float_to_byte(f32::from(src.b) * scale);
}

/// Sets an integer RGB colour.
///
/// The one caller (`core2/1EBB4F0.c`) stores two of the sprite renderer's
/// current colours with it.
#[doc(alias = "func_800F31DC")]
pub fn set_int_rgb(dst: &mut IntRgb, r: i32, g: i32, b: i32) {
    dst.r = r;
    dst.g = g;
    dst.b = b;
}

/// Sets a byte RGB colour from `i32` channels: each keeps its low eight bits.
#[doc(alias = "func_800F31EC")]
pub fn set_rgb8(dst: &mut Rgb8, r: i32, g: i32, b: i32) {
    dst.r = r as u8;
    dst.g = g as u8;
    dst.b = b as u8;
}

/// Sets a byte RGBA colour from `i32` channels: each keeps its low eight
/// bits.
#[doc(alias = "func_800F31FC")]
pub fn set_rgba8(dst: &mut Rgba8, r: i32, g: i32, b: i32, a: i32) {
    dst.r = r as u8;
    dst.g = g as u8;
    dst.b = b as u8;
    dst.a = a as u8;
}

/// Blends an integer RGB colour from `from` to `to` by `t`: each channel is
/// `from + (to - from) * t` in single precision (the integer difference wraps
/// before it is converted), truncated to an `i32`. Returns whether `t` is
/// exactly 1, which is how the callers know that the blend has arrived.
///
/// `t` is not clamped. Sixteen overlays call it with colours of `0..=255`
/// and a blend of `0.0..=1.0`.
///
/// # Panics
///
/// If a channel is NaN, infinite, subnormal or beyond the `i32` range (see
/// [`truncate_to_i32`]); the channels before it are written.
#[doc(alias = "func_800F3214")]
pub fn lerp_int_rgb(dst: &mut IntRgb, from: &IntRgb, to: &IntRgb, t: f32) -> bool {
    dst.r = truncate_to_i32(from.r as f32 + (to.r.wrapping_sub(from.r) as f32) * t);
    dst.g = truncate_to_i32(from.g as f32 + (to.g.wrapping_sub(from.g) as f32) * t);
    dst.b = truncate_to_i32(from.b as f32 + (to.b.wrapping_sub(from.b) as f32) * t);
    t == LERP_DONE
}

/// Blends an integer RGB colour by the time elapsed: `t` is
/// `elapsed / duration`, limited to 1 from above (a negative or NaN `t` is
/// passed on), then [`lerp_int_rgb`]. Returns whether `t` is exactly 1.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`lerp_int_rgb`].
#[doc(alias = "func_800F32D4")]
pub fn lerp_int_rgb_over_time(
    dst: &mut IntRgb,
    from: &IntRgb,
    to: &IntRgb,
    elapsed: f32,
    duration: f32,
) -> bool {
    let mut t = elapsed / duration;
    if t > LERP_DONE {
        t = LERP_DONE;
    }
    lerp_int_rgb(dst, from, to, t)
}

/// Blends a byte RGB colour from `from` to `to` by `t`, limited to 1 from
/// above: each channel is `(to - from) * t + from` in single precision,
/// stored as a byte by the original's conversion (`float_to_byte`). A `t`
/// below 0 can take a channel below 0, which stores 255. Returns whether the
/// limited `t` is exactly 1.
///
/// The callers are `overlays/ch/boiler/id.c`, `coderoombits.c` and
/// `powerhutwity.c`, with a blend of `0.0..=1.0` or more.
///
/// # Panics
///
/// If a channel is NaN, infinite, subnormal or beyond the `i32` range (see
/// [`truncate_to_i32`]); the channels before it are written.
#[doc(alias = "func_800F3320")]
pub fn lerp_rgb8(dst: &mut Rgb8, from: &Rgb8, to: &Rgb8, t: f32) -> bool {
    let t = if t > LERP_DONE { LERP_DONE } else { t };
    let (from_r, from_g, from_b) = (i32::from(from.r), i32::from(from.g), i32::from(from.b));
    dst.r = float_to_byte((i32::from(to.r) - from_r) as f32 * t + from_r as f32);
    dst.g = float_to_byte((i32::from(to.g) - from_g) as f32 * t + from_g as f32);
    dst.b = float_to_byte((i32::from(to.b) - from_b) as f32 * t + from_b as f32);
    t == LERP_DONE
}

/// Clamps one channel to `0..=255`: below 0 gives 0, above 255 gives 255.
fn clamp_channel(value: i32) -> u8 {
    value.clamp(0, CHANNEL_MAX) as u8
}

/// Clamps an integer RGB colour to bytes: each channel below 0 becomes 0, one
/// above 255 becomes 255.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F35AC")]
pub fn clamp_int_rgb_to_rgb8(dst: &mut Rgb8, src: &IntRgb) {
    dst.r = clamp_channel(src.r);
    dst.g = clamp_channel(src.g);
    dst.b = clamp_channel(src.b);
}

/// Clamps an integer RGBA colour to bytes: each channel below 0 becomes 0,
/// one above 255 becomes 255.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F362C")]
pub fn clamp_int_rgba_to_rgba8(dst: &mut Rgba8, src: &IntRgba) {
    dst.r = clamp_channel(src.r);
    dst.g = clamp_channel(src.g);
    dst.b = clamp_channel(src.b);
    dst.a = clamp_channel(src.a);
}

/// Whether two integer RGB colours are equal in all three channels.
///
/// The callers (`core2/1E7B250.c`, `core2/1EDDC40.c`, `overlays/bs/firstp.c`)
/// test whether the three vertex colours of a triangle are the same. The C
/// has no `return` where the first or second channel differs and leaves 0
/// in `$v0` there; the port returns `false`.
#[doc(alias = "func_800F36D4")]
pub fn int_rgb_equal(a: &IntRgb, b: &IntRgb) -> bool {
    a == b
}

/// Whether two integer RGBA colours are equal in all four channels.
///
/// The one caller (`core2/1EC0F10.c`) compares the render state's cached prim
/// colour with a new one. The C compares the words as `u32`.
#[doc(alias = "func_800F371C")]
pub fn int_rgba_equal(a: &IntRgba, b: &IntRgba) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_and_widening_keep_the_channels() {
        let mut int = IntRgb::default();
        rgb8_to_int_rgb(&mut int, &Rgb8::new(255, 0, 7));
        assert_eq!(int, IntRgb::new(255, 0, 7));
        let mut int4 = IntRgba::default();
        rgba8_to_int_rgba(&mut int4, &Rgba8::new(1, 2, 3, 255));
        assert_eq!(int4, IntRgba::new(1, 2, 3, 255));
        let mut copy = IntRgb::default();
        copy_int_rgb(&mut copy, &int);
        assert_eq!(copy, int);
        let mut copy4 = IntRgba::default();
        copy_int_rgba(&mut copy4, &int4);
        assert_eq!(copy4, int4);
        let mut bytes = Rgb8::default();
        copy_rgb8(&mut bytes, &Rgb8::new(9, 8, 7));
        assert_eq!(bytes, Rgb8::new(9, 8, 7));
        let mut bytes4 = Rgba8::default();
        copy_rgba8(&mut bytes4, &Rgba8::new(9, 8, 7, 6));
        assert_eq!(bytes4, Rgba8::new(9, 8, 7, 6));
    }

    #[test]
    fn narrowing_wraps_and_clamping_saturates() {
        let mut bytes = Rgb8::default();
        int_rgb_to_rgb8(&mut bytes, &IntRgb::new(256, -1, 300));
        assert_eq!(bytes, Rgb8::new(0, 255, 44));
        clamp_int_rgb_to_rgb8(&mut bytes, &IntRgb::new(256, -1, 300));
        assert_eq!(bytes, Rgb8::new(255, 0, 255));
        clamp_int_rgb_to_rgb8(&mut bytes, &IntRgb::new(255, 0, 128));
        assert_eq!(bytes, Rgb8::new(255, 0, 128));
        let mut bytes4 = Rgba8::default();
        int_rgba_to_rgba8(&mut bytes4, &IntRgba::new(256, -2, 7, 511));
        assert_eq!(bytes4, Rgba8::new(0, 254, 7, 255));
        clamp_int_rgba_to_rgba8(&mut bytes4, &IntRgba::new(256, -2, 7, 511));
        assert_eq!(bytes4, Rgba8::new(255, 0, 7, 255));
        set_rgb8(&mut bytes, 257, -2, 3);
        assert_eq!(bytes, Rgb8::new(1, 254, 3));
        set_rgba8(&mut bytes4, 1, 2, 3, 260);
        assert_eq!(bytes4, Rgba8::new(1, 2, 3, 4));
        let mut int = IntRgb::default();
        set_int_rgb(&mut int, -1, 2, i32::MAX);
        assert_eq!(int, IntRgb::new(-1, 2, i32::MAX));
    }

    #[test]
    fn a_float_stored_into_a_byte_saturates_below_zero() {
        assert_eq!(float_to_byte(0.99), 0);
        assert_eq!(float_to_byte(-0.99), 0);
        assert_eq!(float_to_byte(-1.0), 255);
        assert_eq!(float_to_byte(-2.5), 255);
        assert_eq!(float_to_byte(255.9), 255);
        assert_eq!(float_to_byte(256.0), 0);
        assert_eq!(float_to_byte(300.0), 44);
        let mut bytes = Rgb8::default();
        scale_rgb8(&mut bytes, &Rgb8::new(100, 200, 255), -1.0);
        assert_eq!(bytes, Rgb8::new(255, 255, 255));
        scale_rgb8(&mut bytes, &Rgb8::new(100, 200, 255), 0.5);
        assert_eq!(bytes, Rgb8::new(50, 100, 127));
    }

    #[test]
    fn scaling_truncates_towards_zero() {
        let mut int = IntRgb::default();
        scale_int_rgb(&mut int, &IntRgb::new(255, -255, 3), 0.5);
        assert_eq!(int, IntRgb::new(127, -127, 1));
        let result = std::panic::catch_unwind(|| {
            let mut int = IntRgb::default();
            scale_int_rgb(&mut int, &IntRgb::new(1, i32::MAX, 1), 1.0);
        });
        assert!(result.is_err());
    }

    #[test]
    fn the_lerps_report_the_end() {
        let from = IntRgb::new(0, 100, 255);
        let to = IntRgb::new(255, 100, 0);
        let mut out = IntRgb::default();
        assert!(!lerp_int_rgb(&mut out, &from, &to, 0.5));
        assert_eq!(out, IntRgb::new(127, 100, 127));
        assert!(lerp_int_rgb(&mut out, &from, &to, 1.0));
        assert_eq!(out, to);
        // t is not limited in the plain lerp, and is limited from above over time.
        assert!(!lerp_int_rgb(&mut out, &from, &to, 2.0));
        assert_eq!(out, IntRgb::new(510, 100, -255));
        assert!(lerp_int_rgb_over_time(&mut out, &from, &to, 5.0, 2.0));
        assert_eq!(out, to);
        assert!(!lerp_int_rgb_over_time(&mut out, &from, &to, 1.0, 4.0));
        assert_eq!(out, IntRgb::new(63, 100, 191));
        let mut bytes = Rgb8::default();
        let (low, high) = (Rgb8::new(0, 100, 255), Rgb8::new(255, 100, 0));
        assert!(lerp_rgb8(&mut bytes, &low, &high, 3.0));
        assert_eq!(bytes, high);
        assert!(!lerp_rgb8(&mut bytes, &low, &high, 0.5));
        assert_eq!(bytes, Rgb8::new(127, 100, 127));
        // A negative t takes the first channel below 0 (stores 255, as the original
        // does) and the third one to 510 (low eight bits: 254).
        assert!(!lerp_rgb8(&mut bytes, &low, &high, -1.0));
        assert_eq!(bytes, Rgb8::new(255, 100, 254));
    }

    #[test]
    fn comparisons_look_at_every_channel() {
        let a = IntRgb::new(1, 2, 3);
        assert!(int_rgb_equal(&a, &a));
        assert!(!int_rgb_equal(&a, &IntRgb::new(1, 2, 4)));
        assert!(!int_rgb_equal(&a, &IntRgb::new(0, 2, 3)));
        let b = IntRgba::new(1, 2, 3, 4);
        assert!(int_rgba_equal(&b, &b));
        assert!(!int_rgba_equal(&b, &IntRgba::new(1, 2, 3, 5)));
        assert!(!int_rgba_equal(&b, &IntRgba::new(1, 2, 0, 4)));
    }
}
